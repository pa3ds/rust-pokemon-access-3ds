//! Pawn, the compiled scripts both engines' zones run: a program's header, its code out of Pawn's
//! compact encoding, and its instructions, written from Pawn's own documentation of its format and
//! nobody's code (spikes 107 and 291). What a script does is each game's: `gen6.rom.script` reads a
//! sign's lines and a case's natives, `sm.rom.script` a thing's line and where a crossing puts the
//! player.
//!
//! ```text
//! header  +0x00 u32 the image's size    +0x04 u16 0xf1e0    +0x08 u16 flags, 0x04 compact
//!         +0x0c u32 cod, the code's start    +0x10 u32 dat, the data's    +0x1c u32 cip, the
//!         entry point, in bytes from the code's start    +0x24 the natives' table, a record
//!         of (u32 0, u32 a hash of the name) a native, up to +0x28's table
//! code    32-bit cells; compact, 7 bits a byte, the most significant first, the top bit set on
//!         every byte but a cell's last and bit 6 of its first byte its sign
//! ```
//!
//! Jumps and calls give their target in bytes from the instruction. Opcodes from 160 up are packed:
//! the opcode in the low half of a cell and its one operand in the high half (`PUSH_P_C`, 0xbc,
//! pushes a constant).

use indexmap::IndexMap;

use crate::core::binary;
use crate::py::{self, Error, Result};

pub const MAGIC: i64 = 0xF1E0;
pub const COMPACT: i64 = 0x04;

/// `struct.Struct("<IHBBHHIIIIIIII")`: the header up to the libraries' table: size, magic, file
/// and AMX versions, flags, a record's size, cod, dat, hea, stp, cip, and the publics', natives'
/// and libraries' tables.
pub struct Header;

pub const HEADER: Header = Header;

/// The header's fields: each one's `struct` code, its width and its largest value.
const FIELDS: [(char, usize, i64); 14] = [
    ('I', 4, 0xFFFF_FFFF),
    ('H', 2, 0xFFFF),
    ('B', 1, 0xFF),
    ('B', 1, 0xFF),
    ('H', 2, 0xFFFF),
    ('H', 2, 0xFFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
    ('I', 4, 0xFFFF_FFFF),
];

impl Header {
    /// `HEADER.size`.
    pub fn size(&self) -> i64 {
        44
    }

    /// `HEADER.unpack_from(blob)`.
    pub fn unpack_from(&self, blob: &[u8]) -> Result<[i64; 14]> {
        if (blob.len() as i64) < self.size() {
            return Err(Error::unpack(format!(
                "unpack_from requires a buffer of at least {} bytes for unpacking {} bytes at \
                 offset 0 (actual buffer size is {})",
                self.size(),
                self.size(),
                blob.len()
            )));
        }
        let mut out = [0_i64; 14];
        let mut at = 0_usize;
        for (field, (_code, width, _max)) in out.iter_mut().zip(FIELDS) {
            let mut bytes = [0_u8; 8];
            bytes[..width].copy_from_slice(&blob[at..at + width]);
            *field = i64::from_le_bytes(bytes);
            at += width;
        }
        Ok(out)
    }

    /// `HEADER.pack(*values)`: a value out of its field's range is `struct.error`.
    pub fn pack(&self, values: [i64; 14]) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        for (value, (code, width, max)) in values.into_iter().zip(FIELDS) {
            if !(0..=max).contains(&value) {
                return Err(Error::unpack(format!(
                    "'{code}' format requires 0 <= number <= {max}"
                )));
            }
            out.extend_from_slice(&value.to_le_bytes()[..width]);
        }
        Ok(out)
    }
}

/// `NATIVE.size`, of `struct.Struct("<II")`: a native's record, its address, 0 in a file, and the
/// hash of its name.
pub const NATIVE: i64 = 8;

pub const PUSH_C: i64 = 39;
pub const PROC: i64 = 46;
pub const RET: i64 = 47;
pub const RETN: i64 = 48;
pub const CALL: i64 = 49;
pub const JUMP: i64 = 51;
pub const JSGEQ: i64 = 64;
pub const SWITCH: i64 = 129;
pub const CASETBL: i64 = 130;
/// A switch's case table, its count, default and pairs of a value and an offset its operands;
/// and a call of a native: the native's number and its arguments' size in bytes.
pub const SYSREQ_N: i64 = 135;
/// Opcodes from here take their operand in the cell's high half.
pub const PACKED: i64 = 0xA0;
pub const CONST_P_ALT: i64 = 0xAC;
/// Push the constant in the top half. A call's arguments are pushed so, the last first, and then
/// their size in bytes.
pub const PUSH_P_C: i64 = 0xBC;
/// Pawn's PUSH2_C to PUSH5_C, each pushing its operands in order.
pub const PUSH_N_C: [(i64, i64); 4] = [(138, 2), (142, 3), (146, 4), (150, 5)];
/// Every opcode under `PACKED` that takes no operand. FILE (124) and SYMBOL (126) take as many
/// as their own first says, debugging's, in no script read. A `frozenset` only tested.
pub const NO_OPERAND: [i64; 62] = [
    0, 9, 23, 25, 27, 33, 34, 35, 36, 37, 42, 43, 46, 47, 48, 50, 65, 66, 67, 72, 73, 74, 75, 76,
    77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 89, 90, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103,
    104, 107, 108, 111, 112, 113, 116, 122, 124, 126, 128, 131, 132, 134, 137,
];
/// LINE, SRANGE, SYSREQ_N, LOAD_BOTH, LOAD_S_BOTH, CONST, CONST_S and SYSREQ_ND; the macro pushes
/// from 138 to 153 take from two to five, and the rest one. A `frozenset` only tested.
pub const TWO_OPERANDS: [i64; 8] = [125, 127, 135, 154, 155, 156, 157, 159];

/// A Pawn program's instructions, by the cell each starts at, in order, each its opcode and its
/// operands, signed; its entry point, in bytes from the code's start; its natives' names'
/// hashes, by number; and its data's cells, signed, the tables its code reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub instructions: IndexMap<i64, (i64, Vec<i64>)>,
    pub entry: i64,
    pub natives: Vec<i64>,
    pub data: Vec<i64>,
}

/// The program a script's image holds, or None for one that is not a program read here.
pub fn read(blob: &[u8]) -> Option<Program> {
    if (blob.len() as i64) < HEADER.size() {
        return None;
    }
    let [
        size,
        magic,
        _file,
        _version,
        flags,
        _record,
        code,
        data,
        _heap,
        _stack,
        entry,
        _publics,
        natives,
        libraries,
    ] = HEADER
        .unpack_from(blob)
        .expect("a blob of at least HEADER.size bytes unpacks");
    // The data's offset is into the code as it expands, so past the end of a compact one.
    if magic != MAGIC
        || data < code
        || !(HEADER.size() <= natives
            && natives <= libraries
            && libraries <= code
            && code <= size
            && size <= blob.len() as i64)
    {
        return None;
    }
    let table = py::slice(blob, natives, libraries);
    let whole = table.len() - table.len() % NATIVE as usize;
    let names: Vec<i64> = table[..whole]
        .as_chunks::<{ NATIVE as usize }>()
        .0
        .iter()
        .map(|record| binary::u32(record, 4).expect("a record of NATIVE.size bytes"))
        .collect();
    let body = py::slice(blob, code, size);
    let cells = if flags & COMPACT != 0 {
        expand(body)
    } else {
        body.as_chunks::<4>()
            .0
            .iter()
            .map(|cell| i64::from(i32::from_le_bytes(*cell)))
            .collect()
    };
    let split = py::floordiv(data - code, 4);
    Some(Program {
        instructions: decode(py::slice(&cells, 0, split)).into_iter().collect(),
        entry,
        natives: names,
        data: py::slice_from(&cells, split).to_vec(),
    })
}

/// The cells of code in Pawn's compact encoding, signed; a last cell cut short is left out.
pub fn expand(body: &[u8]) -> Vec<i64> {
    let mut cells: Vec<i64> = Vec::new();
    let mut value: Option<i64> = None;
    for &byte in body {
        let byte = i64::from(byte);
        let start = value.unwrap_or(if byte & 0x40 != 0 { -1 } else { 0 });
        // Bits shifted out of the top are lost, where Python's int grows; only the low 32 bits
        // are kept below, and shifting left never changes those.
        let next = start << 7 | byte & 0x7F;
        if byte & 0x80 == 0 {
            cells.push(signed(next & 0xFFFF_FFFF));
            value = None;
        } else {
            value = Some(next);
        }
    }
    cells
}

/// (cell, (opcode, operands)) for each instruction, a case table's count, default and pairs
/// as its operands.
///
/// A Python generator there; every instruction is decoded at once here, which only a reader
/// that stops early could tell apart, and `read` reads them all.
pub fn decode(cells: &[i64]) -> Vec<(i64, (i64, Vec<i64>))> {
    let mut out = Vec::new();
    let mut cell = 0_i64;
    let len = cells.len() as i64;
    while cell < len {
        let word = cells[cell as usize] & 0xFFFF_FFFF;
        let op = word & 0xFFFF;
        if op >= PACKED {
            let top = word >> 16;
            out.push((
                cell,
                (
                    op,
                    vec![if top & 0x8000 != 0 {
                        top - 0x10000
                    } else {
                        top
                    }],
                ),
            ));
            cell += 1;
            continue;
        }
        let size = if op == CASETBL {
            // A count read unsigned: one read as less than nothing would step back for ever.
            if cell + 1 < len {
                2 + 2 * (cells[(cell + 1) as usize] & 0xFFFF_FFFF)
            } else {
                0
            }
        } else if NO_OPERAND.contains(&op) {
            0
        } else if TWO_OPERANDS.contains(&op) {
            2
        } else if (138..=153).contains(&op) {
            2 + py::floordiv(op - 138, 4)
        } else {
            1
        };
        out.push((
            cell,
            (op, py::slice(cells, cell + 1, cell + 1 + size).to_vec()),
        ));
        cell += 1 + size;
    }
    out
}

/// A cell's 32 bits as the signed number Pawn takes them for.
pub fn signed(value: i64) -> i64 {
    if value & 0x8000_0000 != 0 {
        value - (1 << 32)
    } else {
        value
    }
}
