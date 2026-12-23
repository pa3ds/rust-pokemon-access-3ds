//! The save's trainer record in Sun, `Savedata::MyStatus`: which language the game is in; and its
//! event works, `Field::EventWork`; each reached as the game reaches it, from its GameManager.
//!
//! Gen 6's record is found by a sweep (`gen6.mystatus`). Sun's is inside the save, one large block
//! no sweep reads (ADR-0035), so it is followed down the game's own pointers from the
//! GameManager's singleton, whose address the executable exports by name in the ROM's `static.crs`
//! (`pa3ds.core.cro`), and from nothing else:
//!
//! ```text
//! gfl2::base::Singleton<GameSys::GameManager>::m_instance   -> the GameManager
//! GameManager  +0x24 -> the game's data      +0x04 -> the save      +0xea0 its MyStatus
//!                                                                (+0xee8 in Ultra Sun)
//! MyStatus     +0x00 its vtable              +0x3d u8 the language (gen 6's numbers)
//! ```
//!
//! The chain is the one 68 of Sun's functions take in its decompile (`GetNexUniqueID`, `GetCountry`
//! and others are called on `*(*(GameManager + 0x24) + 4) + 0xea0`). The language's offset is read
//! from the game's own `MyStatus::GetPokeLanguageId()`, which the CRS also names: its first
//! instruction is `ldrb r0, [r0, #0x3d]`. Before anything else of it is read the record's vtable is
//! checked to be `Savedata::MyStatus`'s, so a chain that leads elsewhere reads nothing more.
//!
//! The event works are the save's +0x1590 (+0x15d8 in Ultra Sun), where the camera's own code asks
//! `Field::EventWork::GetEventWorkAdrs` for a region's work (FieldRo's `FUN_107464c0`); read live
//! there, its vtable `Field::EventWork`'s, on sun_route_1_zone_line (spike 325, `works`). Work `w`,
//! from 0x4000, is a u16 at its +4 + (w - 0x4000) * 2, and its flags, numbered below 0x4000 as the
//! game numbers them in one run with the works, are bits from its +0x7d4 (`CheckEventFlag`, the same
//! in both decompiles).
//!
//! Bound by:
//! - ADR-0035: as amended for the save, reads to the byte, along the game's own pointers, of an
//!   object its RTTI names.
//! - ADR-0040: the language is the save's.

use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::SyncCell;
use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::text::LANGUAGES;
use crate::games::sm::VersionLayout;
use crate::py::{self, Kind, Result};

pub const INSTANCE: &str = "_ZN4gfl24base9SingletonIN7GameSys11GameManagerEE10m_instanceE";
pub const LANGUAGE_GETTER: &str = "_ZNK8Savedata8MyStatus17GetPokeLanguageIdEv";
pub const CLASS: &str = "N8Savedata8MyStatusE";
pub const EVENT_WORK: &str = "N5Field9EventWorkE";
/// The first event work, how many there are, and where in `Field::EventWork` they start: work `w`
/// is a u16 at +4 + (w - 0x4000) * 2 (`Field::EventWork::GetEventWork`).
pub const FIRST_WORK: i64 = 0x4000;
pub const WORK_COUNT: i64 = 1000;
pub const WORKS_FROM: i64 = 4;
pub const FLAGS_FROM: i64 = WORKS_FROM + WORK_COUNT * 2;
/// The event flags after the works, a bit each from flag 0: Ultra Sun has this many and Sun 0xF80.
/// Only Mantine Surf's moves are asked for past those (`surf.BOLD`), and none the ROM's warps wait on
/// (`zones.WARP_HIDDEN`).
pub const FLAG_COUNT: i64 = 0x1340;
pub const GAME_DATA: i64 = 0x24;
pub const SAVE: i64 = 0x04;
/// `ldrb r0, [r0, #imm12]`, the getter's first instruction, with its offset in the low 12 bits.
pub const LDRB_R0_R0: i64 = 0xE5D00000;

/// The save, down the GameManager's chain: the language its trainer record says
/// (`language`), and the story's event works, `Field::EventWork`, a work at a time as asked
/// (`work`). None from either where the chain or the object is not there yet.
pub struct Save {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    instance: Option<i64>,
    getter: Option<i64>,
    my_status: i64,
    works: i64,
    /// A `SyncCell`: the camera's regions read the works on P's thread.
    offset: SyncCell<Option<i64>>,
}

impl Save {
    /// `memory` reads exactly what it is asked for; `exports` is the CRS's (`cro.exports`);
    /// `layout` says where the version's save keeps its record and its works (`SUN_LAYOUT` in
    /// Python's default).
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        exports: &IndexMap<String, i64>,
        layout: VersionLayout,
    ) -> Save {
        Save {
            memory,
            names,
            instance: exports.get(INSTANCE).copied(),
            getter: exports.get(LANGUAGE_GETTER).copied(),
            my_status: layout.my_status,
            works: layout.event_works,
            offset: SyncCell::new(None),
        }
    }

    pub fn language(&self) -> Result<Option<String>> {
        if self.instance.is_none() || self.getter.is_none() {
            return Ok(None);
        }
        match self.read_language() {
            Err(error) if error.is(Kind::RpcError) => Ok(None),
            other => other,
        }
    }

    /// The work's value, or a flag's, 1 where it is set, or None where `number` is neither: a
    /// camera region may count only while one holds a value (`camera_regions`).
    pub fn work(&self, number: i64) -> Result<Option<i64>> {
        let flag = 0 < number && number < FLAG_COUNT;
        if self.instance.is_none()
            || !(flag || (0 <= number - FIRST_WORK && number - FIRST_WORK < WORK_COUNT))
        {
            return Ok(None);
        }
        let at = if flag {
            FLAGS_FROM + py::floordiv(number, 8)
        } else {
            WORKS_FROM + (number - FIRST_WORK) * 2
        };
        let read = || -> Result<Option<Vec<u8>>> {
            let save = self.save()?;
            let Some(save) = save else {
                return Ok(None);
            };
            if self.names.of_object(save + self.works)?.as_deref() != Some(EVENT_WORK) {
                return Ok(None);
            }
            Ok(Some(
                self.memory
                    .read(save + self.works + at, if flag { 1 } else { 2 })?,
            ))
        };
        let data = match read() {
            Ok(Some(data)) => data,
            Ok(None) => return Ok(None),
            Err(error) if error.is(Kind::RpcError) => return Ok(None),
            Err(error) => return Err(error),
        };
        if flag {
            return Ok(data
                .first()
                .map(|&byte| byte as i64 >> py::modulo(number, 8) & 1));
        }
        Ok(if data.len() == 2 {
            Some(u16(&data, 0)?)
        } else {
            None
        })
    }

    /// Python's `_language`.
    fn read_language(&self) -> Result<Option<String>> {
        let getter = self.getter.expect("the getter is known");
        let offset = match self.offset.get() {
            Some(offset) => offset,
            None => {
                let code = self.word(getter)?;
                let Some(code) = code.filter(|code| code & 0xFFFFF000 == LDRB_R0_R0) else {
                    return Ok(None);
                };
                self.offset.set(Some(code & 0xFFF));
                code & 0xFFF
            }
        };
        let Some(at) = self.save()? else {
            return Ok(None);
        };
        let record = at + self.my_status;
        if self.names.of_object(record)?.as_deref() != Some(CLASS) {
            return Ok(None);
        }
        let byte = self.memory.read(record + offset, 1)?;
        Ok(match byte.first() {
            None => None,
            Some(&byte) => LANGUAGES
                .iter()
                .find(|(number, _)| *number == byte)
                .map(|(_, code)| code.to_string()),
        })
    }

    /// The save, down the GameManager's chain, or None before it is there.
    fn save(&self) -> Result<Option<i64>> {
        let instance = self.instance.expect("the instance is known");
        let mut at = self.word(instance)?;
        for step in [GAME_DATA, SAVE] {
            at = match at {
                None | Some(0) => None,
                Some(at) => self.word(at + step)?,
            };
        }
        Ok(at.filter(|&at| at != 0))
    }

    fn word(&self, address: i64) -> Result<Option<i64>> {
        let data = self.memory.read(address, 4)?;
        Ok(if data.len() == 4 {
            Some(u32(&data, 0)?)
        } else {
            None
        })
    }
}
