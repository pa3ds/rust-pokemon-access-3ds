//! The PC Box in Sun and the Ultra games: the slot under the cursor and who is in it.
//!
//! The Box draws its slots as icons with no words, and the generic reader said nothing as the
//! cursor crossed them. The Box's own objects know the slot (Sun's Route 1 Pokémon Center, a
//! Slowpoke put in Box 1's sixth slot, driven live), and its process who is in each (both
//! decompiles, then live over us_pc, a sample every 0.05 s, 2026-12-02):
//!
//! ```text
//! App::Box::BoxLowBgFrame  +0x04 u8 its state: 9 while a Pokémon is carried
//!                          +0x108 u32 the slot under the cursor: 0 to 29 the box's, six to a
//!                          row from the top left, 30 to 35 the party's in order
//! App::Box::Proc           +0x34 -> its work, no class of its own: +0x00 -> the settings,
//!                                   +0x1c six PokemonParams, the party as the Box shows it
//!                          +0x48 -> its settings: +0x04 -> Savedata::BoxPokemon, the save's
//!                                   boxes; u16 +0x60 the box shown
//! Savedata::BoxPokemon     +0x04 the boxes' records, 30 of 0xE8 bytes a box
//!                          (`common.pokemon`)
//! ```
//!
//! The Box writes a box's records into the save as a Pokémon is put down, and keeps the party in
//! its work until it closes, closed up as one leaves it: Dart put in the box left "Nyah Spark Grim
//! Joey Puka" and the box "Dart", in the poll the cursor put it down. A Pokémon carried stays in
//! its slot until then.
//!
//! pa3ds once named a slot by the top screen's panel, which shows the Pokémon carried while one is,
//! and said what a slot held when last passed: the party closing up and the swaps left that stale,
//! a Pokémon said in the box that was in the party (us_pc, heard in play, 2026-12-02).
//!
//! The box itself is the screen's title, which the screen reader says as it turns. The top screen's
//! panel, the Pokémon under the cursor, is the slot's details, said once written whole (`details`).
//!
//! Bound by:
//! - ADR-0035: as amended for the save, reads to the byte, along the game's own pointers, of an
//!   object its RTTI names.
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::rc::Rc;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::announce::Focus;
use crate::games::common::{pokemon, slots};
use crate::py::Result;

pub const FRAME: &str = "N3App3Box13BoxLowBgFrameE";
pub const CLASSES: [&str; 1] = [FRAME];
pub const PROCESS: &str = "N3App3Box4ProcE";
pub const STORAGE: &str = "N8Savedata10BoxPokemonE";
pub const SLOT: i64 = 0x108;
pub const WORK: i64 = 0x34;
pub const SETTINGS: i64 = 0x48;
/// The work's six PokemonParams, the party's slots in order.
pub const PARTY: i64 = 0x1C;
/// The settings' `Savedata::BoxPokemon`, and the box shown, a u16.
pub const STORED: i64 = 0x04;
pub const SHOWN: i64 = 0x60;
pub const RECORDS: i64 = 0x04;
pub const BOXES: i64 = 32;
pub const BOX_SLOTS: i64 = 30;
pub const COLUMNS: i64 = 6;
/// Polls running that must read the same slot and Pokémon before it is said.
pub const STEADY: i64 = 3;
/// The Ultra games' last species.
pub const SPECIES_MAX: i64 = 809;
/// A slot whose Pokémon the Box's objects did not give.
pub const UNREAD: &str = "\0unread";

/// (the frame, the slot, the Pokémon's nickname or None for an empty slot).
type Key = (i64, i64, Option<String>);

/// The slot under the PC Box's cursor, said with the Pokémon in it as either changes.
pub struct BoxReader {
    memory: Rc<dyn Memory>,
    names: Rc<ClassNames>,
    process: Rc<dyn Fn() -> Option<i64>>,
    found: Vec<i64>,
    said: Option<Key>,
    /// What the last poll read, and how many polls running have read it.
    seen: Option<Key>,
    steady: i64,
    /// Slots said: coming back to one is saying it again.
    times_said: i64,
    panel_seen: Vec<String>,
    /// The panel's words as the last poll read them, and as last said with the saying of
    /// the slot they followed (`details`).
    panel_said: Option<(i64, Vec<String>)>,
}

impl BoxReader {
    /// `process` is the process running, once named (`apps.RunningApp.process`).
    pub fn new(
        memory: Rc<dyn Memory>,
        names: Rc<ClassNames>,
        process: Rc<dyn Fn() -> Option<i64>>,
    ) -> Self {
        BoxReader {
            memory,
            names,
            process,
            found: Vec::new(),
            said: None,
            seen: None,
            steady: 0,
            times_said: 0,
            panel_seen: Vec::new(),
            panel_said: None,
        }
    }

    /// Whether the top screen's panel, its words as this poll reads them, is to be said now
    /// as the details of the slot last said: once it names the Pokémon the slot holds and has
    /// read the same two polls running, once each time a slot is said, and again as it changes.
    /// As gen 6 says an item's details once they name the item its screen's own objects say it
    /// is on and are no longer being written (ADR-0013's cursor source).
    ///
    /// The game writes the panel over a few frames, and read as the screen's changes it was said
    /// half written: "Name Type OT Brendan HP /36 Attack 7Sp. Def 15", one Pokémon's number with
    /// the last one's name, "001 Name Magnemite", or its values after its labels, "Sp. Atk Sp.
    /// Def Speed 13 12 16" (us_pc, sun_pc). Nothing of it for an empty slot, nor for a Pokémon
    /// carried over another's slot, which it shows in place of the slot's.
    pub fn details(&mut self, panel: &[String]) -> bool {
        let steady = panel == self.panel_seen.as_slice();
        self.panel_seen = panel.to_vec();
        let said = (self.times_said, panel.to_vec());
        let Some((_, _, Some(name))) = &self.said else {
            return false;
        };
        if !steady || !panel.contains(name) || self.panel_said.as_ref() == Some(&said) {
            return false;
        }
        self.panel_said = Some(said);
        true
    }

    /// Python's `adding` defaults to False.
    pub fn track(&mut self, found: impl IntoIterator<Item = i64>, adding: bool) {
        self.found = if adding {
            let mut kept = self.found.clone();
            kept.extend(found.into_iter().filter(|f| !self.found.contains(f)));
            kept
        } else {
            found.into_iter().collect()
        };
    }

    /// What the cursor has come to, if it has moved or the Pokémon under it changed.
    pub fn poll(&mut self) -> Result<Option<Focus>> {
        let mut frame: Option<i64> = None;
        for &f in &self.found {
            if self.names.of_object(f)?.as_deref() == Some(FRAME) {
                frame = Some(f);
                break;
            }
        }
        let process = (self.process)();
        let (Some(frame), Some(process)) = (frame, process) else {
            self.said = None;
            return Ok(None);
        };
        if self.names.of_object(process)?.as_deref() != Some(PROCESS) {
            self.said = None;
            return Ok(None);
        }
        let slot = u32(&self.memory.read(frame + SLOT, 4)?, 0)?;
        if slot >= BOX_SLOTS + slots::PARTY_SLOTS {
            return Ok(None);
        }
        let name = self.held(process, slot)?;
        if name.as_deref() == Some(UNREAD) {
            return Ok(None);
        }
        let key = (frame, slot, name.clone());
        // The cursor and what a slot holds can each move a poll before the other, the party
        // closing up as a Pokémon is put down: a slot is said once `STEADY` polls agree on it.
        if self.said.as_ref() == Some(&key) {
            self.steady = 0;
            return Ok(None);
        }
        self.steady = if self.seen.as_ref() == Some(&key) {
            self.steady + 1
        } else {
            1
        };
        self.seen = Some(key.clone());
        if self.steady < STEADY {
            return Ok(None);
        }
        let opened = self.said.as_ref().is_none_or(|said| said.0 != frame);
        self.said = Some(key);
        self.times_said += 1;
        let r#where = if slot < BOX_SLOTS {
            own(
                slots::GRID,
                &[
                    ("row", &(slot / COLUMNS + 1)),
                    ("column", &(slot % COLUMNS + 1)),
                ],
            )
        } else {
            own(slots::PARTY, &[("number", &(slot - BOX_SLOTS + 1))])
        };
        let label = match name {
            None => own(slots::EMPTY_SLOT, &[("slot", &r#where)]),
            Some(name) => format!("{}, {name}", r#where),
        };
        Ok(Some(Focus {
            source: frame,
            label,
            index: slot,
            count: BOX_SLOTS + slots::PARTY_SLOTS,
            opened,
        }))
    }

    /// The nickname of the Pokémon in the slot, None for none, or `UNREAD`.
    fn held(&self, process: i64, slot: i64) -> Result<Option<String>> {
        let unread = Ok(Some(UNREAD.to_string()));
        let settings = u32(&self.memory.read(process + SETTINGS, 4)?, 0)?;
        if settings == 0 {
            return unread;
        }
        if slot >= BOX_SLOTS {
            let work = u32(&self.memory.read(process + WORK, 4)?, 0)?;
            if work == 0 || u32(&self.memory.read(work, 4)?, 0)? != settings {
                return unread;
            }
            let param = u32(
                &self
                    .memory
                    .read(work + PARTY + 4 * (slot - BOX_SLOTS), 4)?,
                0,
            )?;
            let held = if param != 0 {
                pokemon::read(&*self.memory, &self.names, param, SPECIES_MAX)?
            } else {
                None
            };
            return Ok(held.map(|held| held.nickname));
        }
        let head = self.memory.read(settings, SHOWN + 2)?;
        let (storage, shown) = (u32(&head, STORED)?, u16(&head, SHOWN)?);
        if self.names.of_object(storage)?.as_deref() != Some(STORAGE) || shown >= BOXES {
            return unread;
        }
        let record = storage + RECORDS + (shown * BOX_SLOTS + slot) * pokemon::RECORD_SIZE;
        let held = pokemon::stored(&*self.memory, record, SPECIES_MAX)?;
        Ok(held.map(|held| held.nickname))
    }
}
