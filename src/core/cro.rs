//! The names the executable exports, out of the ROM's `static.crs`: an anchor read from the
//! player's own ROM, so a variable the game reaches by name is found as the game finds it.
//!
//! A 3DS game loads code modules (CROs, `pa3ds.core.modules`), and the executable describes itself
//! to them in the same format, `static.crs` in the RomFS, whose named exports give the addresses of
//! functions and variables the modules use. Sun's and Ultra Sun's name thousands, among them the
//! singletons' instance pointers, `gfl2::base::Singleton<GameSys::GameManager>::m_instance`. The
//! executable sits at its own fixed addresses, and the CRS's segment table holds them as they are:
//!
//! ```text
//! +0x80  'CRO0'
//! +0xc8  u32 the segment table's offset    +0xcc  u32 its count, 12 bytes each:
//!        u32 the segment's address, u32 its size, u32 its kind
//! +0xd0  u32 the named exports' offset     +0xd4  u32 their count, 8 bytes each:
//!        u32 the name's offset in the file, u32 where it is: the segment's index in the low
//!        4 bits, the offset into the segment above them
//! ```
//!
//! A module's own file, `KisekaeData.cro`, is the same format, its segments' addresses places in the
//! file, and its pointers zero until it is loaded: each is a row of a table (`placed`):
//!
//! ```text
//! +0x128 u32 the pointers' offset    +0x12c  u32 their count, 12 bytes each:
//!        u32 where the pointer is, a segment and an offset as an export's, u8 its kind, 2 an
//!        address, u8 the segment it leads into, 2 bytes, u32 the offset into that
//! ```
//!
//! The format is read from Azahar's loader (`ldr_ro/cro_helper.h`), not its code.

use indexmap::IndexMap;

use crate::core::binary::{self, u32};
use crate::py::{self, Error, Kind, Result};

pub const MAGIC: &[u8] = b"CRO0";
pub const HEADER: i64 = 0x80;
pub const SEGMENTS: i64 = 0xC8;
pub const NAMED: i64 = 0xD0;
pub const POINTERS: i64 = 0x128;
/// The kind of a pointer that is an address, all a table of data has.
pub const ADDRESS: i64 = 2;

/// A module's file with each of its pointers to itself written as where in the file it leads;
/// as it is for a file that is not one.
pub fn placed(cro: &[u8]) -> Result<Vec<u8>> {
    let mut out = cro.to_vec();
    if py::slice(cro, HEADER, HEADER + 4) != MAGIC {
        return Ok(out);
    }
    let (segments_at, segments) = (u32(cro, SEGMENTS)?, u32(cro, SEGMENTS + 4)?);
    let mut starts: Vec<i64> = Vec::new();
    for i in 0..segments {
        starts.push(u32(cro, segments_at + 12 * i)?);
    }
    let (pointers_at, count) = (u32(cro, POINTERS)?, u32(cro, POINTERS + 4)?);
    for i in 0..count {
        let raw = binary::take::<12>(cro, pointers_at + 12 * i)?;
        let (tag, offset) = (u32(&raw, 0)?, u32(&raw, 8)?);
        let (kind, into) = (raw[4] as i64, raw[5] as i64);
        if kind == ADDRESS && (tag & 0xF).max(into) < segments {
            let at = (starts[(tag & 0xF) as usize] + (tag >> 4)) as usize;
            // `struct.pack_into("<I", ...)`.
            let value = u32::try_from(starts[into as usize] + offset)
                .map_err(|_| Error::unpack("argument out of range"))?;
            out.get_mut(at..at + 4)
                .ok_or_else(|| Error::unpack("pack_into requires a buffer of more bytes"))?
                .copy_from_slice(&value.to_le_bytes());
        }
    }
    Ok(out)
}

/// Every named export of a `static.crs`, by its mangled name, at its address; empty for a file
/// that is not one.
pub fn exports(crs: &[u8]) -> Result<IndexMap<String, i64>> {
    if py::slice(crs, HEADER, HEADER + 4) != MAGIC {
        return Ok(IndexMap::new());
    }
    match named(crs) {
        Err(error) if error.is(Kind::StructError) => Ok(IndexMap::new()),
        other => other,
    }
}

/// `exports`' `try` block, whose `struct.error` it catches.
fn named(crs: &[u8]) -> Result<IndexMap<String, i64>> {
    let (segments_at, segments) = (u32(crs, SEGMENTS)?, u32(crs, SEGMENTS + 4)?);
    let (named_at, named) = (u32(crs, NAMED)?, u32(crs, NAMED + 4)?);
    let mut table: Vec<(i64, i64)> = Vec::new();
    for i in 0..segments {
        let at = segments_at + 12 * i;
        table.push((u32(crs, at)?, u32(crs, at + 4)?));
    }
    let mut out: IndexMap<String, i64> = IndexMap::new();
    for i in 0..named {
        let at = named_at + 8 * i;
        let (name_at, tag) = (u32(crs, at)?, u32(crs, at + 4)?);
        let (index, offset) = (tag & 0xF, tag >> 4);
        // `crs.find(b"\0", name_at)`: -1 where none follows.
        let end = py::slice_from(crs, name_at)
            .iter()
            .position(|&byte| byte == 0)
            .map(|found| name_at + found as i64);
        let Some(end) = end else {
            continue;
        };
        if index >= table.len() as i64 || offset >= table[index as usize].1 {
            continue;
        }
        out.insert(
            py::decode_ascii(py::slice(crs, name_at, end)),
            table[index as usize].0 + offset,
        );
    }
    Ok(out)
}
