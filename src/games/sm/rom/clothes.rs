//! What each garment is called, "Tank Top White", out of the player's ROM: the table the fitting
//! rooms and the boutiques name them by, in a code module of its own, `KisekaeData.cro`.
//!
//! The module's file holds eight rows of 12 bytes, one a category: u8 the category, u32 where its
//! garments are and u32 how many. A garment is 28 bytes:
//!
//! ```text
//! +0x00 u32 its number in the category, from 1    +0x08 s16 its number among its sex's
//! +0x0a u8 whose it is    +0x0c s16 its name's line in the system text (`NAMES`)
//! +0x0e s16 its colour's (`COLOURS`), -1 for none
//! ```
//!
//! What somebody wears is kept as each part's number among their sex's. Sun's and Ultra Sun's tables
//! are laid out alike, the Ultra games' longer and their text four files on. The rows are found by
//! their shape, so a module rebuilt would be read too.

use std::collections::{HashMap, HashSet};

use crate::core::binary::{s16, u32};
use crate::core::cro;
use crate::core::rom::Rom;
use crate::games::sm::rom::text::SunText;
use crate::py::{self, Error, Kind, Result};

pub const MODULE: &str = "KisekaeData.cro";
pub const CATEGORIES: i64 = 8;
pub const TOP: i64 = 0;
pub const HAT: i64 = 5;
/// The size of `struct.Struct("<III")`.
pub const ROW: i64 = 12;
/// The size of `struct.Struct("<IIhBxhh12x")`.
pub const GARMENT: i64 = 28;
pub const MOST: i64 = 5000;
pub const COLOURS: i64 = 49;
pub const NAMES: i64 = 50;

/// The garments' names.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Clothes {
    /// (category, sex, its number among its sex's) -> what it is called. A `Mapping` only looked
    /// up.
    pub names: HashMap<(i64, i64, i64), String>,
}

impl Clothes {
    /// The table out of `rom`, its words out of `text`. A RomError where it has none.
    pub fn load(rom: &Rom, text: &SunText) -> Result<Clothes> {
        Clothes::of(&rom.read(MODULE)?, text)
    }

    /// `load`, out of the module's file.
    pub(crate) fn of(module: &[u8], text: &SunText) -> Result<Clothes> {
        let mut names: HashMap<(i64, i64, i64), String> = HashMap::new();
        for (category, sex, index, name, colour) in garments(&cro::placed(module)?)? {
            if let Some(called) = text.line(NAMES, name) {
                let named = match text.line(COLOURS, colour) {
                    Some(shade) => format!("{called} {shade}"),
                    None => called,
                };
                names.insert((category, sex, index), named);
            }
        }
        Ok(Clothes { names })
    }

    /// What a garment somebody wears is called, or None for none.
    pub fn name(&self, category: i64, sex: i64, index: i64) -> Option<&str> {
        self.names.get(&(category, sex, index)).map(String::as_str)
    }
}

/// Each garment of a module's file, its pointers placed (`cro.placed`): its category, sex,
/// number among its sex's, and its name's and colour's lines.
pub fn garments(module: &[u8]) -> Result<Vec<(i64, i64, i64, i64, i64)>> {
    let length = module.len() as i64;
    let mut table: Option<Vec<(i64, i64, i64)>> = None;
    for at in (0..(length - ROW * CATEGORIES).max(0)).step_by(4) {
        let mut rows: Vec<(i64, i64, i64)> = Vec::new();
        for row in 0..CATEGORIES {
            let row = at + ROW * row;
            rows.push((
                u32(module, row)?,
                u32(module, row + 4)?,
                u32(module, row + 8)?,
            ));
        }
        let kinds: HashSet<i64> = rows.iter().map(|row| row.0 & 0xFF).collect();
        if kinds.len() as i64 == CATEGORIES
            && kinds.iter().all(|&kind| kind < CATEGORIES)
            && rows.iter().all(|&(_, first, count)| {
                0 < count
                    && count < MOST
                    && first + GARMENT * count <= length
                    && py::slice(module, first, first + 4) == [1, 0, 0, 0]
            })
        {
            table = Some(rows);
            break;
        }
    }
    let Some(table) = table else {
        let error = format!("{MODULE} has no table of garments");
        return Err(Error::new(Kind::RomError, error));
    };
    let mut out: Vec<(i64, i64, i64, i64, i64)> = Vec::new();
    for (category, first, count) in table {
        for i in 0..count {
            let at = first + GARMENT * i;
            out.push((
                category & 0xFF,
                module[at as usize + 0x0A] as i64,
                s16(module, at + 0x08)?,
                s16(module, at + 0x0C)?,
                s16(module, at + 0x0E)?,
            ));
        }
    }
    Ok(out)
}
