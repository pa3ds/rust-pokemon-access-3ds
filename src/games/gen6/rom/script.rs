//! A zone's script: the compiled Pawn in section 2 of its zone file (`common.pawn`), read only
//! as far as what a sign shows (spike 107).
//!
//! The entry point switches on the number of what the player spoke to or read, a furniture
//! record's +0x00 among them. A sign's case calls a function of its own, which shows the sign's
//! message by one call with two constants: the message's line in the zone's text file, and its
//! style, 5 a town's or a street's sign, 6 a building's plate, 7 and 8 tips, 9 a route's name. A
//! number from 2000 up is one of the game's shared scripts, not the zone's.

use indexmap::IndexMap;

use crate::games::common::pawn::{
    self, CALL, CASETBL, JUMP, PROC, PUSH_P_C, RET, RETN, SWITCH, SYSREQ_N,
};
use crate::py::{self, Error, Result};

/// The first number of the game's shared scripts (`Script.runs`).
pub const SHARED: i64 = 2000;
/// The style a building's plate is shown in (`sign_lines`).
pub const PLATE: i64 = 6;
/// How far into the entry point its switch is looked for, and a case's first call.
pub const SEARCH: i64 = 20;

/// A zone script's code, each instruction by the cell it starts at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    pub entry: i64,
    pub instructions: IndexMap<i64, (i64, Vec<i64>)>,
    pub order: Vec<i64>,
}

/// `tuple[list[tuple[int, ...]], list[tuple[int, ...]]]`: a switch's constant calls where the
/// native gives 0, and where it gives anything else (`Script.switched`).
pub type Switched = (Vec<Vec<i64>>, Vec<Vec<i64>>);

// `tuple.index(x)` raises where `x` is absent; a `Script` from `read` always has it.
#[track_caller]
fn index_of(order: &[i64], start: i64) -> Result<usize> {
    match order.iter().position(|&cell| cell == start) {
        Some(at) => Ok(at),
        None => Err(Error::value("tuple.index(x): x not in tuple")),
    }
}

impl Script {
    /// The entry point's cases: the number it is run for -> the cell its case starts at.
    pub fn cases(&self) -> Result<IndexMap<i64, i64>> {
        let Some(found) = self.first(self.entry, SWITCH)? else {
            return Ok(IndexMap::new());
        };
        let table = self.target(found)?;
        let (op, operands) = match self.instructions.get(&table) {
            Some((op, operands)) => (Some(*op), operands.as_slice()),
            None => (None, &[][..]),
        };
        if op != Some(CASETBL) || operands.is_empty() {
            return Ok(IndexMap::new());
        }
        let count = operands[0];
        let mut cases = IndexMap::new();
        for j in 0..count {
            if 3 + 2 * j < operands.len() as i64 {
                cases.insert(
                    operands[(2 + 2 * j) as usize],
                    table + 3 + 2 * j + py::floordiv(operands[(3 + 2 * j) as usize], 4),
                );
            }
        }
        Ok(cases)
    }

    /// The function a case at `start` calls before it jumps anywhere, or None.
    pub fn called(&self, start: i64) -> Result<Option<i64>> {
        let at = if self.instructions.contains_key(&start) {
            index_of(&self.order, start)? as i64
        } else {
            self.order.len() as i64
        };
        for &cell in py::slice(&self.order, at, at + SEARCH / 3) {
            let (op, _) = &self.instructions[&cell];
            if *op == CALL {
                return Ok(Some(self.target(cell)?));
            }
            if *op == JUMP {
                return Ok(None);
            }
        }
        Ok(None)
    }

    /// The constants each call in the function at `start` is made with, for every call whose
    /// arguments are all pushed as constants, the first argument first.
    ///
    /// A Python generator there; every call is found at once here, which only a reader that stops
    /// early could tell apart.
    pub fn constant_calls(&self, start: i64) -> Result<Vec<Vec<i64>>> {
        Ok(self
            ._constant_calls(start)?
            .into_iter()
            .map(|(_cell, constants)| constants)
            .collect())
    }

    /// The constant calls the case `number`'s function makes where the native it calls first
    /// gives 0, and where it gives anything else, or None for a function that does not switch
    /// on a native so: Littleroot's two house plates each show "Professor Birch's House" on one
    /// side and the player's own house on the other.
    pub fn switched(&self, number: i64) -> Result<Option<Switched>> {
        let case = self.cases()?.get(&number).copied();
        let function = match case {
            None => None,
            Some(case) => self.called(case)?,
        };
        let body = match function {
            None => Vec::new(),
            Some(function) => self.body(function)?,
        };
        let ops: Vec<i64> = body.iter().map(|cell| self.instructions[cell].0).collect();
        let Some(switch) = ops.iter().position(|&op| op == SWITCH) else {
            return Ok(None);
        };
        if !ops[..switch].contains(&SYSREQ_N) {
            return Ok(None);
        }
        let table = self.target(body[switch])?;
        let (op, operands) = match self.instructions.get(&table) {
            Some((op, operands)) => (Some(*op), operands.as_slice()),
            None => (None, &[][..]),
        };
        if op != Some(CASETBL) || operands.len() != 4 || operands[0] != 1 || operands[2] != 0 {
            return Ok(None);
        }
        let (zero, other) = (
            table + 3 + py::floordiv(operands[3], 4),
            table + 1 + py::floordiv(operands[1], 4),
        );
        let (first, second) = (zero.min(other), zero.max(other));
        let mut sides: Switched = (Vec::new(), Vec::new());
        for (cell, constants) in self._constant_calls(body[0])? {
            if cell >= first {
                let side = if cell >= second { second } else { first };
                if side == zero {
                    sides.0.push(constants);
                } else {
                    sides.1.push(constants);
                }
            }
        }
        Ok(Some(sides))
    }

    // Python's `_constant_calls` sits beside a public `constant_calls`, so it keeps its
    // underscore.
    fn _constant_calls(&self, start: i64) -> Result<Vec<(i64, Vec<i64>)>> {
        let body = self.body(start)?;
        let mut calls = Vec::new();
        for (n, &cell) in body.iter().enumerate() {
            if self.instructions[&cell].0 != CALL || n == 0 {
                continue;
            }
            let (op, size) = &self.instructions[&body[n - 1]];
            if *op != PUSH_P_C {
                continue;
            }
            let Some(size) = size.first() else {
                return Err(Error::index("tuple index out of range"));
            };
            let count = py::floordiv(*size, 4);
            let pushed: Vec<&(i64, Vec<i64>)> = (0..count)
                .filter(|m| n as i64 - 2 - m >= 0)
                .map(|m| &self.instructions[&body[(n as i64 - 2 - m) as usize]])
                .collect();
            if pushed.len() as i64 == count && pushed.iter().all(|(op, _)| *op == PUSH_P_C) {
                let mut constants = Vec::new();
                for (_, operands) in pushed {
                    let Some(constant) = operands.first() else {
                        return Err(Error::index("tuple index out of range"));
                    };
                    constants.push(*constant);
                }
                calls.push((cell, constants));
            }
        }
        Ok(calls)
    }

    /// The shared script the case `number` runs, or None: its first call is to a function
    /// that pushes one constant from `SHARED` up and hands it to a native, as every vending
    /// machine's case does, 0x28f0 to 0x28f4 by where it stands (spike 210).
    pub fn runs(&self, number: i64) -> Result<Option<i64>> {
        let found = self.native(number)?;
        Ok(found
            .filter(|&(_, constant)| constant >= SHARED)
            .map(|(_, constant)| constant))
    }

    /// The native the case `number` hands one constant to, and the constant, or None
    /// (`call`): as a vending machine's does (`runs`) and each of Coumarine Gym's vines, 56 to
    /// swing on one and 57 to climb one, with the end's number among its kind (spike 250).
    pub fn native(&self, number: i64) -> Result<Option<(i64, i64)>> {
        Ok(match self.call(number)? {
            Some((native, constants)) if constants.len() == 1 => Some((native, constants[0])),
            _ => None,
        })
    }

    /// The native the case `number` hands constants to, and the constants, the first
    /// argument first, or None: its first call is to a function that pushes only constants,
    /// the last argument first, and calls the native with their size. Each of Laverre Gym's
    /// panels hands native 56 three, x, the floor in squares of height and z (spike 258).
    pub fn call(&self, number: i64) -> Result<Option<(i64, Vec<i64>)>> {
        let case = self.cases()?.get(&number).copied();
        let function = match case {
            None => None,
            Some(case) => self.called(case)?,
        };
        let ops: Vec<&(i64, Vec<i64>)> = match function {
            None => Vec::new(),
            Some(function) => self
                .body(function)?
                .iter()
                .map(|cell| &self.instructions[cell])
                .collect(),
        };
        if ops.is_empty() || ops[0].0 != PROC {
            return Ok(None);
        }
        let pushed: Vec<&(i64, Vec<i64>)> = ops[1..]
            .iter()
            .copied()
            .take_while(|one| one.0 == PUSH_P_C)
            .collect();
        let native = ops.get(1 + pushed.len()).copied();
        let Some(native) = native.filter(|native| {
            native.0 == SYSREQ_N && py::slice_from(&native.1, 1) == [4 * pushed.len() as i64]
        }) else {
            return Ok(None);
        };
        let Some(&called) = native.1.first() else {
            return Err(Error::index("tuple index out of range"));
        };
        let mut constants: Vec<i64> = Vec::new();
        for (_, operands) in pushed.iter().rev() {
            let Some(&constant) = operands.first() else {
                return Err(Error::index("tuple index out of range"));
            };
            constants.push(constant);
        }
        Ok(Some((called, constants)))
    }

    /// The cells of the function at `start`, up to its first return.
    fn body(&self, start: i64) -> Result<Vec<i64>> {
        if !self.instructions.contains_key(&start) {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let at = index_of(&self.order, start)?;
        for &cell in &self.order[at..] {
            out.push(cell);
            let op = self.instructions[&cell].0;
            if op == RET || op == RETN {
                break;
            }
        }
        Ok(out)
    }

    fn first(&self, start: i64, wanted: i64) -> Result<Option<i64>> {
        if !self.instructions.contains_key(&start) {
            return Ok(None);
        }
        let at = index_of(&self.order, start)? as i64;
        Ok(py::slice(&self.order, at, at + SEARCH)
            .iter()
            .copied()
            .find(|cell| self.instructions[cell].0 == wanted))
    }

    fn target(&self, cell: i64) -> Result<i64> {
        let Some((_, operands)) = self.instructions.get(&cell) else {
            return Err(Error::key(cell.to_string()));
        };
        let Some(first) = operands.first() else {
            return Err(Error::index("tuple index out of range"));
        };
        Ok(cell + py::floordiv(*first, 4))
    }
}

/// A zone's script from its zone file's section 2, or None for one that is not a script.
pub fn read(blob: &[u8]) -> Option<Script> {
    let program = pawn::read(blob)?;
    let order = program.instructions.keys().copied().collect();
    Some(Script {
        entry: py::floordiv(program.entry, 4),
        instructions: program.instructions,
        order,
    })
}

/// (line, style) of each message the sign `number` shows by the two constants a sign's are
/// shown by, or none for a number the script has no case for.
pub fn sign_lines(script: &Script, number: i64) -> Result<Vec<(i64, i64)>> {
    let cases = script.cases()?;
    let case = cases.get(&number);
    let function = match case {
        None => None,
        Some(&case) => script.called(case)?,
    };
    let Some(function) = function else {
        return Ok(Vec::new());
    };
    Ok(script
        .constant_calls(function)?
        .iter()
        .filter(|pair| pair.len() == 2)
        .map(|pair| (pair[0], pair[1]))
        .collect())
}
