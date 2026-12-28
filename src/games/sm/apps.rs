//! Sun's running app: the moment another of the game's screens starts (spike 123).
//!
//! `GameSys::GameProcManager` lives all session, as ORAS's `gamesystem::GameProcManager` does
//! (`games.gen6.apps`), and its +0x10 points at a record of the process running now: zero between
//! two, and somewhere else once another has started. Over sun_4.ctm it moved at 1.9 s, 8.4 s and
//! 20.4 s, the last as the field came up. The record and the process are both in heap 6, two small
//! blocks on Route 1 and in Iki Town, which the walk reads for this (`HEAP`); each object sits 0x20
//! into its block, after gfl2's own header (spike 116, `processes`). A pointer out of Sun's memory
//! names nothing (`heaps.readable`).
//!
//! ```text
//! manager  +0x00 vtable    +0x10 -> the top record, the running process's, or 0 between two
//! record   +0x00 u8 2 while it runs    +0x04 -> the record under it, its caller's
//!          +0x0c -> the process, whose vtable names it: `Field::FieldProc`
//! process  +0x00 vtable    +0x1c -> the manager
//! ```

use std::sync::Arc;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::sm::heaps::readable;
use crate::py::Result;

pub const MANAGER_CLASS: &str = "N7GameSys15GameProcManagerE";
pub const RUNNING: i64 = 0x10;
/// The heap the processes and their records are made in (spike 116).
pub const HEAP: i64 = 0x06;
pub const RECORD_PROCESS: i64 = 0x0C;
/// Polls a process started unnamed is looked at again, should the record point at it before its
/// vtable is set. Read only through the small blocks the heaps' watch had handed over, as it was
/// until 2026-11-29, three of five went unnamed as the pointer moved over sun_3.ctm.
pub const NAME_POLLS: i64 = 300;
/// Every cutscene of Sun's, Kukui's call among them (sun_1.ctm).
pub const DEMO: &str = "N3App7AppDemo11AppDemoProcE";
/// Which demo the process plays, a u32 the same all through it: 55 Kukui's call, 6 the chase
/// after it. The rest of the process read the same in both.
pub const DEMO_NUMBER: i64 = 0x24;
/// The cutscenes played on the field, 7 the Spearow on Mahalo Trail's bridge, 8 Tapu Koko's
/// rescue (sun_tapu-scene.ctm): files of the one archive `DEMO`'s are, each by its place in it
/// (spike 354).
pub const FIELD_DEMO: &str = "N5Field4Demo13FieldDemoProcE";
/// Which field demo the process plays: the one word of its first 0x400 bytes that held through
/// each of the two and told them apart.
pub const FIELD_DEMO_NUMBER: i64 = 0x38;

/// Where each kind of demo keeps its number. `NUMBERS`, a dict in the Python.
pub fn numbers(running: &str) -> Option<i64> {
    match running {
        DEMO => Some(DEMO_NUMBER),
        FIELD_DEMO => Some(FIELD_DEMO_NUMBER),
        _ => None,
    }
}

/// The battle's app: the moment a trainer's tray is looked for from. A screen's own app is its
/// module's: `box.PROCESS`, `summary.PROCESS`, `party.PROCESS`, `lists.DEX`.
pub const BATTLE: &str = "N3btl10BattleProcE";
/// Kukui's catching tutorial on Route 1, a battle the game plays itself, not as `BATTLE`.
pub const CAPTURE_TUTORIAL: &str = "N3app7capture19CaptureTutorialProcE";
/// The credits, the Ultra games' under the same name.
pub const CREDITS: &str = "N3App9Staffroll13StaffrollProcE";
/// The Ultra games' staff roll over their festival, a view of the field's from a module of its own
/// (`StaffList.cro`): the first of the credits' names, before the credits' own app
/// (us_champion's_chamber).
pub const STAFF_VIEW: &str = "N3App9StaffList18FieldStaffListViewE";
/// The options, which retype a setting's description at each turn of its value.
pub const OPTIONS: &str = "N3app6config10ConfigProcE";

/// Tracks the process manager and says when another process has started.
pub struct RunningApp {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    manager: Option<i64>,
    /// Where the manager points to the process last seen starting, None once it has ended.
    pointer: Option<i64>,
    /// Polls left to name the process running now, which started unnamed.
    unnamed: i64,
    /// The process running now, once it has been named.
    process: Option<i64>,
}

impl RunningApp {
    pub fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>) -> Self {
        RunningApp {
            memory,
            names,
            manager: None,
            pointer: None,
            unnamed: 0,
            process: None,
        }
    }

    /// Take the manager among these, once one is found: it lives as long as the game does.
    pub fn track(&mut self, managers: impl IntoIterator<Item = i64>) -> Result<()> {
        if self.manager.is_none() {
            for manager in managers {
                if self.names.of_object(manager)?.as_deref() == Some(MANAGER_CLASS) {
                    self.manager = Some(manager);
                    break;
                }
            }
        }
        Ok(())
    }

    /// Where the manager points and the class of the process there, when another process
    /// has started since the last poll; else None. The zero between two processes is waited out,
    /// and says the one before it has ended: the next is another wherever it is, and of two demos
    /// in a row the second's record was made where the first's had been, so its scene was never
    /// described (sun_nebby_story_finale_2's 26 and 21). A process out of Sun's memory is
    /// unnamed.
    pub fn poll(&mut self) -> Result<Option<(i64, Option<String>)>> {
        let Some(manager) = self.manager else {
            return Ok(None);
        };
        let head = self.memory.read(manager, RUNNING + 4)?;
        if self.names.of_vtable(u32(&head, 0)?)?.as_deref() != Some(MANAGER_CLASS) {
            self.manager = None;
            return Ok(None);
        }
        let pointer = u32(&head, RUNNING)?;
        if pointer == 0 {
            (self.pointer, self.unnamed) = (None, 0);
            return Ok(None);
        }
        if Some(pointer) == self.pointer {
            return Ok(None);
        }
        self.pointer = Some(pointer);
        self.process = None;
        let name = self.name(pointer)?;
        self.unnamed = if name.as_deref().is_some_and(|name| !name.is_empty()) {
            0
        } else {
            NAME_POLLS
        };
        Ok(Some((pointer, name)))
    }

    /// The process running now, once it has been named.
    pub fn process(&self) -> Option<i64> {
        self.process
    }

    /// The class of the process running now, the poll it can first be read, where it started
    /// unnamed; else None.
    pub fn late_name(&mut self) -> Result<Option<String>> {
        let (Some(manager), Some(pointer)) = (self.manager, self.pointer) else {
            return Ok(None);
        };
        if self.unnamed == 0 {
            return Ok(None);
        }
        self.unnamed -= 1;
        if u32(&self.memory.read(manager + RUNNING, 4)?, 0)? != pointer {
            self.unnamed = 0;
            return Ok(None);
        }
        let name = self.name(pointer)?;
        if name.is_some() {
            self.unnamed = 0;
        }
        Ok(name)
    }

    /// `demo()`: its word at `DEMO_NUMBER`.
    pub fn demo(&self) -> Result<Option<i64>> {
        self.demo_at(DEMO_NUMBER)
    }

    /// Which demo the process running now plays, its word `at` (`NUMBERS`), once it has been
    /// named; else None. Asked only of a process named in `NUMBERS`.
    pub fn demo_at(&self, at: i64) -> Result<Option<i64>> {
        let Some(process) = self.process else {
            return Ok(None);
        };
        if !readable(process + at, 4) {
            return Ok(None);
        }
        Ok(Some(u32(&self.memory.read(process + at, 4)?, 0)?))
    }

    fn name(&mut self, record: i64) -> Result<Option<String>> {
        if !readable(record + RECORD_PROCESS, 4) {
            return Ok(None);
        }
        let process = u32(&self.memory.read(record + RECORD_PROCESS, 4)?, 0)?;
        if !readable(process, 4) {
            return Ok(None);
        }
        let name = self.names.of_object(process)?;
        if name.is_some() {
            self.process = Some(process);
        }
        Ok(name)
    }
}
