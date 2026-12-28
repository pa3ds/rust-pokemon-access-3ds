//! Client for Azahar's RPC server.
//!
//! Written from the wire format in the emulator's own `src/core/rpc/packet.h`, not from the
//! `citra.py` client that ships alongside it. pa3ds only ever reads, but for a touch (`Rpc.touch`);
//! `WriteMemory` exists in the protocol and is deliberately not implemented here.
//!
//! ```text
//! header  16 bytes little-endian: version, id, packet type, data size
//! data    up to LONGEST bytes
//! ```
//!
//! Azahar runs every request on the emulation thread, in the order it came, and answers none while
//! emulation is paused (azahar-emu/azahar#2631, its protocol's version 2).
//!
//! Packet count is the cost, not bytes: a read of 32 KiB takes 76 to 100 us alone, as one of 1 KiB
//! does. A read asks for a page at most (`MAX_READ`); `read_many` and `read_each` pipeline a whole
//! batch, matching replies by the header id, and ask for the reads that lie near one another in
//! memory in one packet (`runs`): 8 MiB in 12 ms, where a page a packet took 235 (spike 358).
//!
//! Bound by:
//! - ADR-0001: the game is read over Azahar's RPC, and nothing patches the ROM.
//! - ADR-0009: a touch is the one input ever sent, and no button.

use crate::core::{RLock, SyncCell, SyncRefCell};
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use indexmap::IndexMap;

use crate::py::{Error, Kind, Result, time};

pub const HEADER_SIZE: usize = 16;
pub const ARGS_SIZE: usize = 8;
pub const PROCESS_INFO_SIZE: usize = 20;
/// An input request: the buttons, what else is in it (`TOUCHED`), the touch's x and y in the touch
/// screen's pixels, the Circle Pad's x and y. Azahar holds it until the next one.
pub const INPUT_SIZE: usize = 16;
/// An input request's touch is down.
pub const TOUCHED: u32 = 1 << 2;

/// Azahar's since 2126.2. A server of another answers every packet with nothing (`RpcOldError`).
pub const PROTOCOL_VERSION: u32 = 2;
/// Most bytes one read asks for, a page.
pub const MAX_READ: i64 = 1024;
/// Largest payload the server returns in one packet.
pub const LONGEST: i64 = 32 * MAX_READ;
/// Most bytes between two reads that share a packet: they cost about 1.5 us to fetch, a packet of
/// its own 40. Less than a page of the console's memory, 4 KB, so nothing between two reads of
/// mapped memory is unmapped (spike 361).
pub const NEAR: i64 = MAX_READ;
/// Where addresses end. **A read that runs past it takes Azahar down**: it goes on through its page
/// table's end and stops itself at what it finds there (`Unreachable code!`, spike 368). `Rpc`
/// sends none, so no reader has to check a pointer for it.
pub const ADDRESS_SPACE: i64 = 1 << 32;
pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 45987;
/// The environment variable an `Rpc` given no port takes its port from, before `DEFAULT_PORT`.
/// The replay rig sets it to its own port as it is imported (`spikes/rig.py`), so a spike that boots
/// the rig reads the rig and never the player's own Azahar beside it. The runtime always names its
/// port (`--rpc-port`), so this never reaches a player.
pub const PORT_VARIABLE: &str = "PA3DS_RPC_PORT";
pub const MAX_PROCESSES: i64 = (MAX_READ - 4) / PROCESS_INFO_SIZE as i64;
/// Windows in a row that may go unanswered before `read_many` gives up on the emulator.
pub const MAX_STALLS: i64 = 6;
/// Seconds to wait per consecutive stall before resending, so a server that has fallen behind is
/// given room to catch up instead of being handed the same backlog again.
pub const BACKOFF: f64 = 0.25;
/// Bounced datagrams tolerated in one `read_many`. High because they cost nothing and come in
/// bursts; finite so a socket refusing everything cannot spin forever.
pub const MAX_RESETS: i64 = 10_000;
/// Seconds without a reply after which the next read first asks whether the game is still the one
/// selected. Restarting the game replaces the RPC server, and the new one serves a read with nothing
/// selected from no process at all, which crashes Azahar (movie13, 2026-09-29). The old server is
/// gone for at least 0.15 s before the new one answers, so a read that follows closer than this on a
/// reply cannot have crossed a restart.
pub const QUIET: f64 = 0.05;

/// These (low, high) spans as (address, size) reads of `MAX_READ` or less.
pub fn reads_of(spans: &[(i64, i64)]) -> Vec<(i64, i64)> {
    spans
        .iter()
        .flat_map(|&(low, high)| {
            (low..high)
                .step_by(MAX_READ as usize)
                .map(move |at| (at, MAX_READ.min(high - at)))
        })
        .collect()
}

/// Whether a read runs out of the address space, at either end.
pub fn past_the_end(address: i64, size: i64) -> bool {
    address < 0 || address + size > ADDRESS_SPACE
}

/// Reads near one another in memory, asked for as one.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub start: i64,
    pub size: i64,
    pub reads: Vec<(i64, i64)>,
}

/// These (address, size) reads by address, each joined to the run before it where it starts
/// inside that run or within `near` bytes of its end and the two hold `longest` bytes at most.
///
/// Python's default is a `near` of `NEAR`.
pub fn runs(reads: &[(i64, i64)], longest: i64, near: i64) -> Vec<Run> {
    let mut reads = reads.to_vec();
    reads.sort();
    let mut out: Vec<Run> = Vec::new();
    for (at, size) in reads {
        match out.last_mut() {
            Some(last)
                if at <= last.start + last.size + near && at + size - last.start <= longest =>
            {
                last.size = last.size.max(at + size - last.start);
                last.reads.push((at, size));
            }
            _ => out.push(Run {
                start: at,
                size,
                reads: vec![(at, size)],
            }),
        }
    }
    out
}

/// The span's bytes out of the replies to `reads_of` it, or None where a read of it failed.
pub fn joined(replies: &IndexMap<i64, Vec<u8>>, low: i64, high: i64) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    for at in (low..high).step_by(MAX_READ as usize) {
        if let Some(reply) = replies.get(&at) {
            data.extend_from_slice(reply);
        }
    }
    (data.len() as i64 == high - low).then_some(data)
}

const NO_PROCESS: u32 = 0xFFFF_FFFF;
/// A title id's high word for an application, a game among them; the console's own titles,
/// its modules and applets, have others (00040010, 00040030, 00040130).
pub const APPLICATION: i64 = 0x00040000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PacketType {
    ReadMemory = 1,
    WriteMemory = 2,
    ProcessList = 3,
    SetGetProcess = 4,
    SetInput = 11,
}

/// One entry from the emulator's process list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub pid: i64,
    pub title_id: i64,
    pub name: String,
}

/// What the runtime asks of the emulator: the public side of the Python `Rpc` class.
///
/// [`UdpRpc`] asks a running Azahar; a tape (`crate::tape`) answers from a recorded run; a test
/// may answer from memory. Methods take `&self` because readers share one connection, as every
/// Python reader held the same `Rpc`.
///
/// A tape or a test's stand-in has no `port` and no `touch`, as Python duck-types it: neither is
/// asked of one.
pub trait Rpc: Send + Sync {
    /// The port of the emulator read.
    fn port(&self) -> u16 {
        unimplemented!("a stand-in for the emulator has no port")
    }

    /// Read `size` bytes, `MAX_READ` at most; zeros past the end of the address space, as memory
    /// not mapped reads.
    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>>;

    /// Read many equal-sized blocks, pipelined. Missing replies are retried.
    ///
    /// Returns only the addresses that answered; a caller that needs every one should check.
    fn read_many(&self, addresses: &[i64], size: i64) -> Result<IndexMap<i64, Vec<u8>>> {
        let reads: Vec<(i64, i64)> = addresses.iter().map(|&address| (address, size)).collect();
        self.read_each(&reads)
    }

    /// Read each (address, size), pipelined, keyed by address, the longer reply where one is
    /// asked for at two sizes. One past the end of the address space is left out, as one that
    /// went unanswered is.
    fn read_each(&self, reads: &[(i64, i64)]) -> Result<IndexMap<i64, Vec<u8>>>;

    /// Put the finger down on the touch screen at this pixel of it, or with None lift it: all
    /// pa3ds ever sends the game, no button in it (ADR-0009). `core.touch.Finger` alone asks.
    fn touch(&self, _at: Option<(i64, i64)>) -> Result<()> {
        unimplemented!("a stand-in for the emulator takes no touch")
    }

    /// How long the emulator took to answer the last request, or each packet of the last
    /// burst: 0.01 to 0.05 ms, and 2 to 20 ms while it loads an area (sun_10.ctm, 2026-09-27).
    fn reply_seconds(&self) -> f64;

    /// Whether the emulator may have lost our selection since it last answered: it stalled,
    /// or has been quiet for `QUIET`. Never, before a process is selected.
    fn unsure(&self) -> bool;

    /// Whether the emulator still has our process selected. Asking is safe with no game
    /// running, which a read is not.
    fn confirm(&self) -> Result<bool>;

    /// Select the game running and return it: the one application among the processes, or
    /// the one process where there is no application.
    ///
    /// Beside the game Azahar can run titles of the console's own, its HOME Menu or a system
    /// module, once it has a 3DS's system files; attaching to a single process alone, pa3ds would
    /// wait for the game for good. A player's Azahar with their 3DS's system files and NetPass
    /// ran five system modules beside Omega Ruby, every LLE setting off: act, boss, cecd,
    /// friends and nim, boss's and cecd's patched by NetPass, and pa3ds waited. An
    /// application's title id is 00040000 and its own number; the console's are 00040010 and up
    /// (`APPLICATION`).
    fn attach(&self) -> Result<Process>;
}

/// A UDP connection to one running emulator.
pub struct UdpRpc {
    addr: SocketAddr,
    window: usize,
    reply_seconds: SyncCell<f64>,
    next_id: SyncCell<u32>,
    pid: SyncCell<Option<i64>>,
    stalled: SyncCell<bool>,
    last_reply: SyncCell<f64>,
    sock: UdpSocket,
    buffer: SyncRefCell<Vec<u8>>,
    /// Held through each request and its replies: P's thread reads too, and a reply taken by
    /// the other thread's wait is dropped there, its own read timing out.
    lock: RLock,
}

#[track_caller]
fn wire_u32(value: i64) -> Result<u32> {
    u32::try_from(value).map_err(|_| Error::unpack("'I' format requires 0 <= number <= 4294967295"))
}

fn args(first: i64, second: i64) -> Result<[u8; ARGS_SIZE]> {
    let mut out = [0u8; ARGS_SIZE];
    out[..4].copy_from_slice(&wire_u32(first)?.to_le_bytes());
    out[4..].copy_from_slice(&wire_u32(second)?.to_le_bytes());
    Ok(out)
}

/// `INPUT.pack(...)`: the buttons, the flags, the touch's x and y, the Circle Pad's x and y.
fn input(
    buttons: u32,
    flags: u32,
    x: i64,
    y: i64,
    across: i16,
    up: i16,
) -> Result<[u8; INPUT_SIZE]> {
    let half = |value: i64| {
        u16::try_from(value).map_err(|_| Error::unpack("'H' format requires 0 <= number <= 65535"))
    };
    let mut out = [0u8; INPUT_SIZE];
    out[..4].copy_from_slice(&buttons.to_le_bytes());
    out[4..8].copy_from_slice(&flags.to_le_bytes());
    out[8..10].copy_from_slice(&half(x)?.to_le_bytes());
    out[10..12].copy_from_slice(&half(y)?.to_le_bytes());
    out[12..14].copy_from_slice(&across.to_le_bytes());
    out[14..].copy_from_slice(&up.to_le_bytes());
    Ok(out)
}

impl UdpRpc {
    /// `Rpc(host, port, timeout, window)`: a `port` of None is the one `PORT_VARIABLE` names, or
    /// `DEFAULT_PORT`.
    pub fn new(host: &str, port: Option<u16>, timeout: f64, window: usize) -> Result<Self> {
        let port = match port {
            Some(port) => port,
            None => match std::env::var(PORT_VARIABLE) {
                Ok(text) => {
                    // Python's socket raises at the first packet sent to a port past 65535;
                    // here the client cannot be made with one.
                    u16::try_from(crate::py::int_base10(&text)?).map_err(|_| {
                        Error::new(Kind::OverflowError, "sendto(): port must be 0-65535.")
                    })?
                }
                Err(_) => DEFAULT_PORT,
            },
        };
        let addr: SocketAddr = format!("{host}:{port}")
            .parse()
            .map_err(|_| Error::value(format!("not an address: {host}:{port}")))?;
        let socket = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None)?;
        socket.set_recv_buffer_size(1 << 20)?;
        socket.bind(&SocketAddr::from(([0, 0, 0, 0], 0)).into())?;
        let sock: UdpSocket = socket.into();
        sock.set_read_timeout(Some(Duration::from_secs_f64(timeout)))?;
        Ok(UdpRpc {
            addr,
            window,
            reply_seconds: SyncCell::new(0.0),
            next_id: SyncCell::new(1),
            pid: SyncCell::new(None),
            stalled: SyncCell::new(false),
            last_reply: SyncCell::new(0.0),
            sock,
            buffer: SyncRefCell::new(vec![0; HEADER_SIZE + LONGEST as usize]),
            lock: RLock::default(),
        })
    }

    /// The emulator on this machine, at `port`, with the default timeout and window.
    pub fn connect(port: u16) -> Result<Self> {
        UdpRpc::new(DEFAULT_HOST, Some(port), 0.25, 16)
    }

    // -- packets ----------------------------------------------------------------

    fn send(&self, packet_type: PacketType, payload: &[u8]) -> Result<u32> {
        let request_id = self.next_id.get();
        self.next_id.set(request_id.wrapping_add(1));
        let mut packet = Vec::with_capacity(HEADER_SIZE + payload.len());
        for word in [
            PROTOCOL_VERSION,
            request_id,
            packet_type as u32,
            payload.len() as u32,
        ] {
            packet.extend_from_slice(&word.to_le_bytes());
        }
        packet.extend_from_slice(payload);
        self.sock.send_to(&packet, self.addr)?;
        Ok(request_id)
    }

    fn recv(&self) -> Result<(u32, Vec<u8>)> {
        let mut buffer = self.buffer.borrow_mut();
        let got = match self.sock.recv(&mut buffer) {
            Ok(got) => got,
            Err(error) => {
                return Err(match error.kind() {
                    // Windows reports an ICMP port-unreachable for an *earlier* datagram as a
                    // reset on the next receive, even though UDP has no connection to reset. It
                    // means one packet went nowhere, not that the emulator has gone, and they
                    // arrive in bursts: counting them as silence made a long sweep give up three
                    // packets into the first burst.
                    std::io::ErrorKind::ConnectionReset => {
                        Error::new(Kind::RpcRefusedError, "a datagram was refused")
                    }
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => {
                        self.stalled.set(true);
                        Error::new(Kind::RpcTimeoutError, "no reply from the emulator")
                    }
                    _ => Error::from(error),
                });
            }
        };
        self.last_reply.set(time::perf_counter());
        if got < HEADER_SIZE {
            return Err(Error::new(
                Kind::RpcError,
                format!("short packet: {got} bytes"),
            ));
        }
        let word = |at: usize| u32::from_le_bytes(buffer[at..at + 4].try_into().expect("4 bytes"));
        let (request_id, size) = (word(4), word(12) as usize);
        let end = (HEADER_SIZE + size).min(got);
        Ok((request_id, buffer[HEADER_SIZE..end].to_vec()))
    }

    fn call(&self, packet_type: PacketType, payload: &[u8]) -> Result<Vec<u8>> {
        let _held = self.lock.hold();
        let began = time::perf_counter();
        let sent = self.send(packet_type, payload)?;
        loop {
            let (request_id, data) = self.recv()?;
            if request_id == sent {
                self.reply_seconds.set(time::perf_counter() - began);
                return Ok(data);
            }
        }
    }

    // -- processes --------------------------------------------------------------

    pub fn processes(&self) -> Result<Vec<Process>> {
        let data = self.call(PacketType::ProcessList, &args(0, MAX_PROCESSES)?)?;
        if data.is_empty() {
            // A list holds its count even when empty: nothing at all is a server of another
            // version refusing the packet.
            return Err(Error::new(
                Kind::RpcOldError,
                "the emulator speaks an older RPC protocol than pa3ds",
            ));
        }
        if data.len() < 4 {
            return Err(Error::new(Kind::RpcError, "process list reply too short"));
        }
        let count = u32::from_le_bytes(data[..4].try_into().expect("4 bytes")) as usize;
        let mut out = Vec::new();
        for i in 0..count {
            let at = 4 + i * PROCESS_INFO_SIZE;
            let Some(entry) = data.get(at..at + PROCESS_INFO_SIZE) else {
                return Err(Error::unpack(format!(
                    "unpack_from requires a buffer of at least {} bytes for unpacking \
                     {PROCESS_INFO_SIZE} bytes at offset {at} (actual buffer size is {})",
                    at + PROCESS_INFO_SIZE,
                    data.len()
                )));
            };
            let pid = u32::from_le_bytes(entry[..4].try_into().expect("4 bytes"));
            let title_id = u64::from_le_bytes(entry[4..12].try_into().expect("8 bytes"));
            let name = &entry[12..20];
            let name = &name[..name.iter().rposition(|&b| b != 0).map_or(0, |end| end + 1)];
            out.push(Process {
                pid: pid as i64,
                title_id: title_id as i64,
                name: crate::py::decode_latin1(name),
            });
        }
        Ok(out)
    }

    /// The pid reads are served from, or None when the emulator has not been told.
    pub fn selected_process(&self) -> Result<Option<i64>> {
        let data = self.call(PacketType::SetGetProcess, &args(0, 0)?)?;
        if data.len() < 4 {
            return Err(Error::new(Kind::RpcError, "process reply too short"));
        }
        let pid = u32::from_le_bytes(data[..4].try_into().expect("4 bytes"));
        Ok(if pid == NO_PROCESS {
            None
        } else {
            Some(pid as i64)
        })
    }

    pub fn select_process(&self, pid: i64) -> Result<()> {
        self.call(PacketType::SetGetProcess, &args(1, pid)?)?;
        self.pid.set(Some(pid));
        self.stalled.set(false);
        Ok(())
    }

    fn check(&self) -> Result<()> {
        if self.unsure() && !self.confirm()? {
            return Err(Error::new(
                Kind::RpcLostError,
                "the emulator no longer has the game selected",
            ));
        }
        Ok(())
    }
}

impl Rpc for UdpRpc {
    fn port(&self) -> u16 {
        self.addr.port()
    }

    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        if !(0 < size && size <= MAX_READ) {
            return Err(Error::value(format!(
                "size must be 1..{MAX_READ}, got {size}"
            )));
        }
        if past_the_end(address, size) {
            return Ok(vec![0; size as usize]);
        }
        self.check()?;
        self.call(PacketType::ReadMemory, &args(address, size)?)
    }

    fn read_each(&self, reads: &[(i64, i64)]) -> Result<IndexMap<i64, Vec<u8>>> {
        // Python's `_read_each`, inside `with self._lock`.
        let _held = self.lock.hold();
        for &(_address, size) in reads {
            if !(0 < size && size <= MAX_READ) {
                return Err(Error::value(format!(
                    "size must be 1..{MAX_READ}, got {size}"
                )));
            }
        }
        let reads: Vec<(i64, i64)> = reads
            .iter()
            .copied()
            .filter(|&(address, size)| !past_the_end(address, size))
            .collect();
        let mut todo = runs(&reads, LONGEST, NEAR);
        let (began, count) = (time::perf_counter(), todo.len());
        let mut out: IndexMap<i64, Vec<u8>> = IndexMap::new();
        let mut in_flight: IndexMap<u32, Run> = IndexMap::new();
        let (mut stalls, mut resets) = (0, 0);
        while !todo.is_empty() || !in_flight.is_empty() {
            let step = (|| -> Result<(u32, Vec<u8>)> {
                if in_flight.is_empty() {
                    self.check()?;
                }
                while !todo.is_empty() && in_flight.len() < self.window {
                    let run = todo.pop().expect("not empty");
                    let id = self.send(PacketType::ReadMemory, &args(run.start, run.size)?)?;
                    in_flight.insert(id, run);
                }
                self.recv()
            })();
            let (request_id, data) = match step {
                Ok(reply) => reply,
                Err(error) if error.kind == Kind::RpcLostError => return Err(error),
                Err(error) if error.kind == Kind::RpcRefusedError => {
                    // That one datagram is gone; its reply never comes. Say nothing and carry
                    // on — the window's other replies are still on their way, and if the whole
                    // window was lost the timeout below picks it up and resends.
                    resets += 1;
                    if resets > MAX_RESETS {
                        return Err(error);
                    }
                    continue;
                }
                Err(error) if error.is(Kind::RpcTimeoutError) => {
                    // A stall usually means the server is behind, not gone: it queues requests
                    // and drains them on its own thread, and a long sweep can outrun it.
                    // Resending at once makes that worse — the queue it could not keep up with
                    // gets longer — so back off first and give it room. Stalls are counted in a
                    // row rather than in total, because any sweep this size loses a packet
                    // eventually.
                    stalls += 1;
                    if stalls > MAX_STALLS {
                        return Err(error);
                    }
                    // The real clock: the client's own waits are inside the calls a tape answers
                    // whole, so a tape never sees them.
                    std::thread::sleep(Duration::from_secs_f64(BACKOFF * stalls as f64));
                    todo.extend(std::mem::take(&mut in_flight).into_values());
                    continue;
                }
                Err(error) => return Err(error),
            };
            stalls = 0;
            if let Some(run) = in_flight.shift_remove(&request_id) {
                for &(at, size) in &run.reads {
                    let from = at - run.start;
                    let reply = crate::py::slice(&data, from, from + size);
                    if reply.len() >= out.get(&at).map_or(0, Vec::len) {
                        out.insert(at, reply.to_vec());
                    }
                }
            }
        }
        if count > 0 {
            self.reply_seconds
                .set((time::perf_counter() - began) / count as f64);
        }
        Ok(out)
    }

    fn touch(&self, at: Option<(i64, i64)>) -> Result<()> {
        let (x, y) = at.unwrap_or((0, 0));
        self.call(
            PacketType::SetInput,
            &input(0, if at.is_some() { TOUCHED } else { 0 }, x, y, 0, 0)?,
        )?;
        Ok(())
    }

    fn reply_seconds(&self) -> f64 {
        self.reply_seconds.get()
    }

    fn unsure(&self) -> bool {
        self.pid.get().is_some()
            && (self.stalled.get() || time::perf_counter() - self.last_reply.get() > QUIET)
    }

    fn confirm(&self) -> Result<bool> {
        if self.selected_process()? != self.pid.get() {
            return Ok(false);
        }
        self.stalled.set(false);
        Ok(true)
    }

    /// Reads happen to work with nothing selected, but that is undefined behaviour we do not
    /// lean on.
    fn attach(&self) -> Result<Process> {
        let running = self.processes()?;
        if running.is_empty() {
            return Err(Error::new(
                Kind::RpcError,
                "no process is running in the emulator",
            ));
        }
        let applications: Vec<&Process> = running
            .iter()
            .filter(|p| p.title_id >> 32 == APPLICATION)
            .collect();
        let games: Vec<&Process> = if applications.is_empty() {
            running.iter().collect()
        } else {
            applications
        };
        if games.len() > 1 {
            let names: Vec<String> = games
                .iter()
                .map(|p| format!("{} ({:016x})", p.name, p.title_id))
                .collect();
            return Err(Error::new(
                Kind::RpcError,
                format!(
                    "expected one game, found {}: {}",
                    games.len(),
                    names.join(", ")
                ),
            ));
        }
        self.select_process(games[0].pid)?;
        Ok(games[0].clone())
    }
}
