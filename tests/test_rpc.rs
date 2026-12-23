//! Transport tests, against a fake emulator speaking the real wire format.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use super::fake_emulator::{FakeEmulator, sango};
use crate::core::rpc::{DEFAULT_HOST, MAX_READ, PORT_VARIABLE, QUIET, Rpc, UdpRpc, runs};
use crate::py::{Kind, time};

fn page(base: i64, fill: &[u8]) -> HashMap<i64, Vec<u8>> {
    let mut data = fill.to_vec();
    data.resize(MAX_READ as usize, 0);
    HashMap::from([(base, data)])
}

fn rpc(emu: &FakeEmulator) -> UdpRpc {
    UdpRpc::connect(emu.port()).unwrap()
}

fn quick(emu: &FakeEmulator) -> UdpRpc {
    UdpRpc::new("127.0.0.1", Some(emu.port()), 0.05, 16).unwrap()
}

#[test]
fn test_no_port_given_is_the_one_the_environment_names() {
    let emu = FakeEmulator::new(page(0x08608800, b"rig"));
    // Python's `monkeypatch.setenv`: set for this test, and taken off after it.
    unsafe { std::env::set_var(PORT_VARIABLE, emu.port().to_string()) };
    let rpc = UdpRpc::new(DEFAULT_HOST, None, 0.25, 16);
    unsafe { std::env::remove_var(PORT_VARIABLE) };
    assert_eq!(rpc.unwrap().read(0x08608800, 3).unwrap(), b"rig");
}

#[test]
fn test_read_returns_the_bytes_at_that_address() {
    let emu = FakeEmulator::new(page(0x08608800, b"hello"));
    assert_eq!(rpc(&emu).read(0x08608800, 5).unwrap(), b"hello");
}

#[test]
fn test_read_crosses_no_pages_and_reads_zeros_where_nothing_is_mapped() {
    let emu = FakeEmulator::new(HashMap::new());
    assert_eq!(rpc(&emu).read(0x20000000, 16).unwrap(), vec![0; 16]);
}

#[test]
fn test_read_refuses_sizes_the_server_would_reject() {
    for size in [0, -1, MAX_READ + 1, 4096] {
        let emu = FakeEmulator::new(HashMap::new());
        let error = rpc(&emu).read(0x08000000, size).unwrap_err();
        assert!(error.is(Kind::ValueError), "{size}: {error:?}");
    }
}

#[test]
fn test_read_at_exactly_the_cap_is_allowed() {
    let emu = FakeEmulator::new(page(0x08000000, &[0xab; MAX_READ as usize]));
    assert_eq!(
        rpc(&emu).read(0x08000000, MAX_READ).unwrap(),
        vec![0xab; MAX_READ as usize]
    );
}

#[test]
fn test_pages_one_after_another_cost_a_packet_for_each_32_kib() {
    let memory: HashMap<i64, Vec<u8>> = (0x100000..0x110000)
        .step_by(MAX_READ as usize)
        .chain([0x200000])
        .map(|base: i64| (base, vec![(base >> 10 & 0xFF) as u8; MAX_READ as usize]))
        .collect();
    let emu = FakeEmulator::new(memory.clone());
    let rpc = rpc(&emu);
    rpc.attach().unwrap();
    let bases: Vec<i64> = memory.keys().copied().collect();
    let got = rpc.read_many(&bases, MAX_READ).unwrap();
    assert_eq!(got.into_iter().collect::<HashMap<_, _>>(), memory);
    assert_eq!(emu.reads(), 3);
}

/// A packet costs some 40 us and the bytes between two reads next to nothing (spike 361). One
/// read inside another, or of the same place, is of the same run.
#[test]
fn test_reads_near_one_another_share_a_packet() {
    let reads = [
        (0x1010, 8),
        (0x1000, 4),
        (0x1000, 0x10),
        (0x1040, 4),
        (0x1414, 2),
        (0x1817, 4),
    ];
    let spans = |longest: i64| -> Vec<(i64, i64)> {
        runs(&reads, longest, 0x28)
            .iter()
            .map(|run| (run.start, run.size))
            .collect()
    };
    assert_eq!(spans(0x8000), [(0x1000, 0x44), (0x1414, 2), (0x1817, 4)]);
    assert_eq!(
        spans(0x10),
        [
            (0x1000, 0x10),
            (0x1010, 8),
            (0x1040, 4),
            (0x1414, 2),
            (0x1817, 4)
        ]
    );
    let counted: Vec<u8> = (0..=255).collect();
    let mut memory = page(0x1000, &counted.repeat(4));
    memory.extend(page(0x1400, &b"next".repeat(256)));
    let emu = FakeEmulator::new(memory);
    let rpc = rpc(&emu);
    rpc.attach().unwrap();
    let got = rpc.read_each(&reads).unwrap();
    assert_eq!(
        got,
        IndexMap::from([
            (0x1000, counted[..16].to_vec()),
            (0x1010, counted[16..24].to_vec()),
            (0x1040, counted[64..68].to_vec()),
            (0x1414, b"ne".to_vec()),
            (0x1817, vec![0; 4]),
        ])
    );
    assert_eq!(emu.reads(), 2); // the last is a byte over `NEAR` from the one before
}

/// One ends Azahar. A heap's list that led to 0xffffffff had the 16 pages from there asked for in
/// one packet, as Ultra Sun's Totem Togedemaru appeared (spike 368).
#[test]
fn test_no_read_past_the_end_of_the_address_space_is_sent() {
    let emu = FakeEmulator::new(HashMap::new());
    let rpc = rpc(&emu);
    rpc.attach().unwrap();
    let pages: Vec<(i64, i64)> = (-2..14)
        .map(|page| (0xFFFFFC00 + page * MAX_READ, MAX_READ))
        .collect();
    let blank = vec![0; MAX_READ as usize];
    assert_eq!(
        rpc.read_each(&pages).unwrap(),
        IndexMap::from([0xFFFFF400, 0xFFFFF800, 0xFFFFFC00].map(|at| (at, blank.clone())))
    );
    assert_eq!(emu.reads(), 1);
    let before_it = rpc.read_each(&[(-MAX_READ, MAX_READ)]).unwrap();
    assert!(before_it.is_empty());
    assert_eq!(rpc.read(0xFFFFFFFC, 16).unwrap(), vec![0; 16]);
    assert_eq!(emu.reads(), 1);
}

#[test]
fn test_read_many_retries_dropped_replies() {
    let memory: HashMap<i64, Vec<u8>> = (0x100000..0x108000)
        .step_by(4 * MAX_READ as usize)
        .map(|base: i64| (base, vec![1; MAX_READ as usize]))
        .collect();
    let emu = FakeEmulator::with(memory.clone(), sango(), 3, 0);
    let bases: Vec<i64> = memory.keys().copied().collect();
    let got = rpc(&emu).read_many(&bases, MAX_READ).unwrap();
    assert_eq!(
        got.keys().copied().collect::<HashSet<_>>(),
        memory.keys().copied().collect()
    );
    assert!(emu.reads() > memory.len() as i64);
}

/// Stalls were counted in total, so a sweep big enough to drop four packets always died.
#[test]
fn test_read_many_survives_drops_spread_through_a_long_run() {
    let memory: HashMap<i64, Vec<u8>> = (0x100000..0x180000)
        .step_by(4 * MAX_READ as usize)
        .map(|base: i64| (base, Vec::new()))
        .collect();
    let emu = FakeEmulator::with(HashMap::new(), sango(), 0, 7);
    let bases: Vec<i64> = memory.keys().copied().collect();
    let got = quick(&emu).read_many(&bases, MAX_READ).unwrap();
    assert_eq!(
        got.keys().copied().collect::<HashSet<_>>(),
        memory.keys().copied().collect()
    );
    assert!(emu.reads() > memory.len() as i64);
}

/// Windows reports a bounced UDP packet as a reset; it means one loss, not silence.
#[test]
fn test_a_refused_datagram_is_its_own_kind_of_timeout() {
    assert_eq!(Kind::RpcRefusedError.base(), Some(Kind::RpcTimeoutError));
}

#[test]
fn test_read_many_gives_up_rather_than_hanging_when_nothing_answers() {
    let emu = FakeEmulator::with(HashMap::new(), sango(), 10_000, 0);
    let error = quick(&emu)
        .read_many(&[0x08000000, 0x08000400], MAX_READ)
        .unwrap_err();
    assert!(error.is(Kind::RpcTimeoutError), "{error:?}");
}

#[test]
fn test_processes_decodes_pid_title_id_and_name() {
    let emu = FakeEmulator::new(HashMap::new());
    let processes = rpc(&emu).processes().unwrap();
    let [proc] = processes.as_slice() else {
        panic!("{processes:?}")
    };
    assert_eq!(proc.pid, 11);
    assert_eq!(proc.title_id, 0x000400000011C400);
    assert_eq!(proc.name, "sango-1");
}

#[test]
fn test_selected_process_is_none_until_told() {
    let emu = FakeEmulator::new(HashMap::new());
    let rpc = rpc(&emu);
    assert_eq!(rpc.selected_process().unwrap(), None);
    rpc.select_process(11).unwrap();
    assert_eq!(rpc.selected_process().unwrap(), Some(11));
}

#[test]
fn test_attach_selects_the_only_process() {
    let emu = FakeEmulator::new(HashMap::new());
    let rpc = rpc(&emu);
    assert_eq!(rpc.attach().unwrap().name, "sango-1");
    assert_eq!(rpc.selected_process().unwrap(), Some(11));
}

/// Azahar's RPC went from version 1 to 2 (azahar-emu/azahar#2631), and each answers the
/// other's packets with nothing.
#[test]
fn test_an_emulator_of_an_older_protocol_is_told_apart_from_one_with_no_game() {
    let emu = FakeEmulator::with_version(HashMap::new(), sango(), 0, 0, 1);
    let error = rpc(&emu).attach().unwrap_err();
    assert!(error.is(Kind::RpcOldError), "{error:?}");
}

#[test]
fn test_attach_refuses_to_guess_between_several_processes() {
    let two = vec![(11, 1, "sango-1".to_string()), (12, 2, "other".to_string())];
    let emu = FakeEmulator::with(HashMap::new(), two, 0, 0);
    let error = rpc(&emu).attach().unwrap_err();
    assert!(
        error.is(Kind::RpcError) && error.message.contains("found 2"),
        "{error:?}"
    );
}

#[test]
fn test_attach_reports_an_empty_emulator() {
    let emu = FakeEmulator::with(HashMap::new(), Vec::new(), 0, 0);
    let error = rpc(&emu).attach().unwrap_err();
    assert!(
        error.is(Kind::RpcError) && error.message.contains("no process"),
        "{error:?}"
    );
}

/// Request ids must not let one reply satisfy the next read.
#[test]
fn test_consecutive_reads_each_get_their_own_answer() {
    let emu = FakeEmulator::new(page(0x08000000, b"right"));
    let rpc = rpc(&emu);
    assert_eq!(rpc.read(0x08000000, 5).unwrap(), b"right");
    assert_eq!(rpc.read(0x08000000, 5).unwrap(), b"right");
    assert_eq!(emu.reads(), 2);
}

/// Leaving Mystery Gift or Live Competition restarts the game, and Azahar starts a new RPC
/// server with no process selected; a read reaching it before the game's process exists crashed
/// the emulator (movie13, 2026-09-29). `read_many` resent its stalled reads to it.
#[test]
fn test_a_retry_is_not_sent_to_an_emulator_that_restarted_the_game() {
    let emu = FakeEmulator::new(HashMap::new());
    let rpc = quick(&emu);
    rpc.attach().unwrap();
    rpc.read_many(&[0x08000000], MAX_READ).unwrap();
    emu.restart(1);
    let error = rpc.read_many(&[0x08000000], MAX_READ).unwrap_err();
    assert!(error.is(Kind::RpcTimeoutError), "{error:?}");
    assert_eq!(emu.unselected_reads(), 0);
}

/// A restart between two reads leaves no timeout behind to warn of it.
#[test]
fn test_no_read_is_sent_after_a_quiet_spell_without_asking_first() {
    let emu = FakeEmulator::new(HashMap::new());
    let rpc = rpc(&emu);
    rpc.attach().unwrap();
    rpc.read(0x08000000, 4).unwrap();
    emu.restart(0);
    time::sleep(QUIET * 2.0);
    let error = rpc.read(0x08000000, 4).unwrap_err();
    assert!(error.is(Kind::RpcTimeoutError), "{error:?}");
    assert_eq!(emu.unselected_reads(), 0);
}
