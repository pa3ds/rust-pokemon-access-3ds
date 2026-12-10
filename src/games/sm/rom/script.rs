//! Sun's zone scripts: which line of text a thing or a sign shows, and where a crossing puts the
//! player (spikes 291 and 334).
//!
//! An area's eighth file in the event archive ('ZS', `zones.AREA_FILES`) is a pack of one script a
//! zone, in the area's order. Each is a Pawn program (`common.pawn`), its flags 0x1c, compact, and
//! its entry point `main`.
//!
//! `main` switches on a number the game hands it, a **case**: a thing's +0x30 (`zones.THING_CODE`)
//! or a person's +0x38 (`zones.PERSON_TALK`), 1 to 15 on Route 1. Each case calls one function, and
//! that function shows its words by calling a helper with the line first, of the zone's own story
//! text file for a thing or a person and of story file 21 for a sign: `(5, 0, 1)` is the bedroom's
//! "It's a Wii U!", `(4)` the sign of Route 1's "Pokémon Research Lab". Every such helper comes to
//! the native `MESSAGE`, the message window, within a few calls, so the line is the first constant
//! passed to the first call in the case's function that does. A case whose words are chosen as the
//! story goes, or that shows none, has no line here.
//!
//! A person's case past 0xff names a script of the global archive (`a/0/9/2`), not the zone's, and
//! is not read.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::games::common::pawn::{
    self, CALL, CASETBL, CONST_P_ALT, JSGEQ, PROC, PUSH_C, PUSH_N_C, PUSH_P_C, SWITCH, SYSREQ_N,
};
use crate::py::{self, Error, Kind, Result};

/// The hash a script names the message window's native by: every helper that shows a line of
/// text comes to it, in every zone measured (spike 291).
pub const MESSAGE: i64 = 0xFD1CF919;
/// The hash Sun's scripts name the native by that puts the player at a place, facing an angle:
/// x, y, z and the angle. Two things of Sun hand it a place themselves, the ends of Verdant
/// Cavern's tunnel (spike 334).
pub const PUT: i64 = 0x33636F3B;

/// Calls followed down to find the message window: the bedroom's are three deep.
pub const DEPTH: i64 = 6;

/// (address, opcode, operands).
pub type Instruction = (i64, i64, Vec<i64>);

/// `PUSH_N_C[op]`, or None for an opcode not in it.
fn push_n_c(op: i64) -> Option<i64> {
    PUSH_N_C
        .iter()
        .find(|(code, _)| *code == op)
        .map(|(_, count)| *count)
}

/// `args[i]`, or the IndexError Python raises past its end.
#[track_caller]
fn arg(args: &[i64], i: usize) -> Result<i64> {
    args.get(i)
        .copied()
        .ok_or_else(|| Error::index("tuple index out of range"))
}

/// One zone's script: the case `main` runs for each thing, the line it shows first, and where
/// a crossing's puts the player.
pub struct ZoneScript {
    natives: Vec<i64>,
    code: Vec<Instruction>,
    at: HashMap<i64, usize>,
    cases: IndexMap<i64, i64>,
    reaches: RefCell<HashMap<(i64, i64), bool>>,
}

impl ZoneScript {
    /// Python's `ScriptError` is a ValueError here, which `py::Kind` has no class of its own for:
    /// nothing else in reading a script raises one, so `scripts` catches it as Python's does.
    pub fn new(data: &[u8]) -> Result<ZoneScript> {
        let Some(program) = pawn::read(data) else {
            return Err(Error::new(
                Kind::ValueError,
                "not a Pawn program, or one whose tables run past it",
            ));
        };
        let code: Vec<Instruction> = program
            .instructions
            .into_iter()
            .map(|(cell, (op, args))| (cell * 4, op, args))
            .collect();
        let at = code
            .iter()
            .enumerate()
            .map(|(index, (address, _op, _args))| (*address, index))
            .collect();
        let mut script = ZoneScript {
            natives: program.natives,
            code,
            at,
            cases: IndexMap::new(),
            reaches: RefCell::new(HashMap::new()),
        };
        script.cases = script.switch(program.entry)?;
        Ok(script)
    }

    /// A `frozenset` only compared.
    pub fn cases(&self) -> HashSet<i64> {
        self.cases.keys().copied().collect()
    }

    /// The line the case shows first, or None where it shows none read here. `count` keeps
    /// to a call of that many arguments: 1 for a sign's helper.
    pub fn line(&self, case: i64, count: Option<usize>) -> Result<Option<i64>> {
        for found in self.calls(case)? {
            let ((address, op, args), pushed) = found?;
            if *op != CALL {
                continue;
            }
            let Some(arguments) = self::arguments(&pushed) else {
                continue;
            };
            if !self.shows((address + arg(args, 0)?) & 0xFFFFFFFF, DEPTH)? {
                continue;
            }
            if count.is_none_or(|count| arguments.len() == count)
                && let Some(Some(first)) = arguments.first()
            {
                return Ok(Some(*first));
            }
            return Ok(None);
        }
        Ok(None)
    }

    /// Where the case puts the player, the world's (x, y, z): the first place its function
    /// hands on within `reach` of `near`, the thing's own x and z. A crossing's
    /// (`zones.CROSSINGS`), handed three ways: to a helper after an angle, the Trainers'
    /// School's fence `(270.0, 896.1, 0.0, 725.36)`, the player put west of it facing west; to
    /// a helper after who is moved, Ultra Sun's tunnel in Verdant Cavern `(-1, 3043.56, 440.0,
    /// 1492.24)`; and to the native `PUT` before an angle, Sun's tunnel `(3122.35, 440.0,
    /// 1107.4, 180.0)`. A case hands other numbers on first, the tunnel's `(-1, 64, 500.0, 0)`,
    /// which read as a place lie nowhere near the thing. None for anything else.
    pub fn moves_to(
        &self,
        case: i64,
        near: (f64, f64),
        reach: f64,
    ) -> Result<Option<(f64, f64, f64)>> {
        for found in self.calls(case)? {
            let ((_address, op, args), pushed) = found?;
            let handed: Vec<Option<i64>> = if *op == CALL {
                py::slice(&self::arguments(&pushed).unwrap_or_default(), 1, 4).to_vec()
            } else if arg(args, 0)? < self.natives.len() as i64
                && self.natives[arg(args, 0)? as usize] == PUT
            {
                let mut with = pushed.clone();
                with.push(Some(arg(args, 1)?));
                py::slice(&self::arguments(&with).unwrap_or_default(), 0, 3).to_vec()
            } else {
                Vec::new()
            };
            if handed.len() == 3 && !handed.contains(&None) {
                let [x, y, z] = [0, 1, 2].map(|i| float(handed[i].unwrap_or(0)));
                // A number that is no float reads as NaN, which is within reach of nothing.
                if y.is_finite() && py::hypot(near.0 - x, near.1 - z) <= reach {
                    return Ok(Some((x, y, z)));
                }
            }
        }
        Ok(None)
    }

    /// For a case `moves_to` reads, the event work and the least it must hold for the case to
    /// move the player, or None where it moves them whatever the story. Hau'oli City's gates hand
    /// their helper a fifth number after the place, 1 where the paint is still wet; given it, the
    /// helper reads a work and shows "Caution! Wet paint!" in place of moving the player while it
    /// holds less than a constant, work 0x4143 under 5 in Sun and Ultra Sun alike.
    pub fn opens(&self, case: i64) -> Result<Option<(i64, i64)>> {
        for found in self.calls(case)? {
            let ((address, op, args), pushed) = found?;
            if *op == CALL {
                let arguments = self::arguments(&pushed).unwrap_or_default();
                if arguments.len() < 5 || arguments[4].is_none_or(|fifth| fifth == 0) {
                    return Ok(None);
                }
                return self.tested((address + arg(args, 0)?) & 0xFFFFFFFF);
            }
        }
        Ok(None)
    }

    /// Each call and each call of a native in the function the case calls, with what was
    /// pushed for it: what `line`, `moves_to` and `opens` read. Python's generator: an
    /// instruction's pushes are read as the walk reaches it, and no further than its reader goes.
    #[allow(clippy::type_complexity)]
    fn calls(
        &self,
        case: i64,
    ) -> Result<impl Iterator<Item = Result<(&Instruction, Vec<Option<i64>>)>> + '_> {
        let start = self.cases.get(&case).copied();
        let function = match start {
            None => None,
            Some(start) => self.first_call(start)?,
        };
        let mut walk = match function {
            None => [].iter(),
            Some(function) => self.function(function).iter(),
        };
        let mut pushed: Vec<Option<i64>> = Vec::new();
        Ok(std::iter::from_fn(move || {
            for instruction in walk.by_ref() {
                let (_address, op, args) = instruction;
                if *op == CALL || *op == SYSREQ_N {
                    return Some(Ok((instruction, std::mem::take(&mut pushed))));
                }
                match pushes(*op, args) {
                    Ok(found) => pushed.extend(found),
                    Err(error) => return Some(Err(error)),
                }
            }
            None
        }))
    }

    /// The first work the function reads through a native and goes on past where it holds a
    /// constant or more: `push work, sysreq.n, const.alt least, jsgeq`.
    fn tested(&self, function: i64) -> Result<Option<(i64, i64)>> {
        for window in self.function(function).windows(4) {
            let [push, sysreq, constant, jump] = window else {
                continue;
            };
            if (push.1, sysreq.1, constant.1, jump.1) == (PUSH_P_C, SYSREQ_N, CONST_P_ALT, JSGEQ) {
                return Ok(Some((arg(&push.2, 0)?, arg(&constant.2, 0)?)));
            }
        }
        Ok(None)
    }

    /// `main`'s case table: each case's first instruction.
    fn switch(&self, entry: i64) -> Result<IndexMap<i64, i64>> {
        for (address, op, args) in self.function(entry) {
            if *op != SWITCH {
                continue;
            }
            let index = self.at.get(&(address + arg(args, 0)?)).copied();
            let Some(index) = index.filter(|&index| self.code[index].1 == CASETBL) else {
                return Ok(IndexMap::new());
            };
            let (table, _op, cells) = &self.code[index];
            let mut out: IndexMap<i64, i64> = IndexMap::new();
            for pair in 0..arg(cells, 0)? {
                // An offset is from the cell before it, the case's value.
                let value_at = table + 4 * (3 + 2 * pair);
                out.insert(
                    arg(cells, (2 + 2 * pair) as usize)?,
                    value_at + arg(cells, (3 + 2 * pair) as usize)?,
                );
            }
            return Ok(out);
        }
        Ok(IndexMap::new())
    }

    /// The function a case calls: `push 0, call`, then the jump out of the switch.
    fn first_call(&self, address: i64) -> Result<Option<i64>> {
        let mut index = self.at.get(&address).copied();
        while let Some(at_index) = index
            && at_index < self.code.len()
        {
            let (at, op, args) = &self.code[at_index];
            if *op == CALL {
                return Ok(Some((at + arg(args, 0)?) & 0xFFFFFFFF));
            }
            if *op != PUSH_P_C {
                return Ok(None);
            }
            index = Some(at_index + 1);
        }
        Ok(None)
    }

    /// A function's instructions, from its start to the next function's.
    fn function(&self, address: i64) -> &[Instruction] {
        let Some(&index) = self.at.get(&address) else {
            return &[];
        };
        let end = self.code[index..]
            .iter()
            .enumerate()
            .position(|(offset, (_address, op, _args))| *op == PROC && offset != 0)
            .map_or(self.code.len(), |offset| index + offset);
        &self.code[index..end]
    }

    /// Whether a function comes to the message window within `depth` calls, kept by both: a
    /// helper met at the bottom of one search, with no call left to follow, may show text called
    /// nearer.
    fn shows(&self, function: i64, depth: i64) -> Result<bool> {
        if let Some(&known) = self.reaches.borrow().get(&(function, depth)) {
            return Ok(known);
        }
        self.reaches.borrow_mut().insert((function, depth), false);
        let mut found = false;
        for (address, op, args) in self.function(function) {
            if *op == SYSREQ_N {
                let native = arg(args, 0)?;
                if native < self.natives.len() as i64 && self.natives[native as usize] == MESSAGE {
                    found = true;
                    break;
                }
            }
            if *op == CALL
                && depth > 1
                && self.shows((address + arg(args, 0)?) & 0xFFFFFFFF, depth - 1)?
            {
                found = true;
                break;
            }
        }
        self.reaches.borrow_mut().insert((function, depth), found);
        Ok(found)
    }
}

/// A call's arguments in order from what was pushed for it, the last push their size in
/// bytes, or None where that is not known.
fn arguments(pushed: &[Option<i64>]) -> Option<Vec<Option<i64>>> {
    let size = (*pushed.last()?)?;
    if py::modulo(size, 4) != 0 {
        return None;
    }
    let count = py::floordiv(size, 4);
    let len = pushed.len() as i64;
    if count > len - 1 {
        return None;
    }
    let mut out = py::slice(pushed, len - 1 - count, -1).to_vec();
    out.reverse();
    Some(out)
}

/// What an instruction pushes, a constant or None for anything else; nothing for an
/// instruction that pushes nothing.
fn pushes(op: i64, args: &[i64]) -> Result<Vec<Option<i64>>> {
    if op == PUSH_P_C {
        return Ok(vec![Some(arg(args, 0)?)]);
    }
    if op == PUSH_C {
        return Ok(vec![Some(arg(args, 0)?)]);
    }
    if push_n_c(op).is_some() {
        return Ok(args.iter().map(|&arg| Some(arg)).collect());
    }
    if [36, 37, 40, 41, 133, 0xBD, 0xBE].contains(&op) || (139..=153).contains(&op) {
        return Ok(vec![None; args.len().max(1)]);
    }
    Ok(Vec::new())
}

/// A cell pushed as a constant read as the float it holds: Pawn has no type but the cell.
fn float(value: i64) -> f64 {
    f32::from_bits((value & 0xFFFFFFFF) as u32) as f64
}

/// An area's 'ZS' pack, a script a zone in the area's order, None where one is not read.
pub fn scripts(pack: &[u8]) -> Result<Vec<Option<ZoneScript>>> {
    if py::slice(pack, 0, 2) != b"ZS" || pack.len() < 8 {
        return Ok(Vec::new());
    }
    let count = u16(pack, 2)?;
    let mut offsets: Vec<i64> = Vec::new();
    if 8 + count * 4 <= pack.len() as i64 {
        for i in 0..=count {
            offsets.push(u32(pack, 4 + 4 * i)?);
        }
    }
    let mut out: Vec<Option<ZoneScript>> = Vec::new();
    for pair in offsets.windows(2) {
        match ZoneScript::new(py::slice(pack, pair[0], pair[1])) {
            Ok(script) => out.push(Some(script)),
            Err(error)
                if error.is(Kind::ValueError)
                    || error.is(Kind::IndexError)
                    || error.is(Kind::StructError) =>
            {
                out.push(None);
            }
            Err(error) => return Err(error),
        }
    }
    Ok(out)
}
