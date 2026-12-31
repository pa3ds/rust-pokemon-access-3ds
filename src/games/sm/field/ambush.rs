//! The spots a wild Pokémon leaps out at in Alola, while the game shows them: shaking trees, bushes
//! and grass, clouds of sand and dust, shadows, splashes, and the Wimpod that run away.
//!
//! ```text
//! Field::Fieldmap  +0x120 -> `Field::GimmickEncount::Manager`, 0 where the area has none
//! manager          +0x14  sixteen slots, 0x34 apart
//! slot             +0x04 u8 in use, +0x05 u8 whether the player is in its reach now, +0x06 u8
//!                  whether they were a frame ago
//!                  +0x0c u8 how it goes: 0 stands still, 1 chases, 2 patrols, 3 runs away
//!                  +0x1c f32 x, y, z: where it is now, written as it moves, 0 until it is placed
//!                  +0x28 -> a part of its actor, whose +0x04 -> its record in the ROM's area
//! actor            the part is at +0xcc of one that goes: +0x10 u8 put in the field, +0xc4 u32
//!                  held back
//! record           +0x28 u32 its number in the area, +0x30 u32 the model it is drawn as
//! ```
//!
//! One that stands still is a tree or a bush like any other until the player is in its reach, when it
//! shakes and sounds. Each frame the game moves that byte to the next and clears it before the spot's
//! own code sets it again, so either says it. One that goes is there to see all along, and the
//! player's coming only sets it off: a Wimpod stands on Route 8 before it runs. The game shows it
//! by its actor's two marks. One that stands still is drawn as a static model and one that goes as a
//! field model, two lists of numbers: 0x70 is a bush that stands in Sun and a person that walks. Read
//! in both decompiles, at one place in each.
//!
//! Bound by:
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.

use crate::core::binary::{f32, u32};
use crate::games::sm::field::props::{ClassOf, Read};
use crate::games::sm::field::reader::Fieldmap;
use crate::py::Result;

pub const MANAGER: &str = "N5Field14GimmickEncount7ManagerE";
pub const MANAGER_AT: i64 = 0x120;
pub const SLOTS: i64 = 0x14;
pub const SLOT: i64 = 0x34;
pub const MOST: i64 = 16;
pub const IN_USE: i64 = 0x04;
pub const REACHED: i64 = 0x05;
pub const WAS_REACHED: i64 = 0x06;
pub const GOES: i64 = 0x0C;
pub const PLACE: i64 = 0x1C;
pub const PART: i64 = 0x28;
pub const SET_OFF: u8 = 1;
pub const STANDS: u8 = 0;
pub const PART_OF: i64 = 0xCC;
pub const PUT: i64 = 0x10;
pub const HELD: i64 = 0xC4;
pub const RECORD: i64 = 0x04;
pub const NUMBER: i64 = 0x28;
pub const MODEL: i64 = 0x30;
pub const RECORD_SIZE: i64 = 0x34;
/// The field's models drawn as a spot that goes, the same in Sun and Ultra Sun: `it0001_00_grass`,
/// `it0002_00_sand`, `it0003_00_soil`, `it0004_00_shadow`, `it0005_00_water`, and Wimpod's.
pub const MODELS: [i64; 6] = [0x72, 0x73, 0x74, 0x75, 0x76, 0x78];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub number: i64,
    pub model: i64,
    /// Whether it stands still, its `model` a static one.
    pub stands: bool,
    pub place: (f64, f64, f64),
}

/// The spots shown in the area the player is in.
pub struct Ambushes {
    read: Read,
    class: ClassOf,
    fieldmap: Fieldmap,
}

impl Ambushes {
    /// `read` and `class_of` are the field's own (`SunFieldReader`), and `fieldmap` the field
    /// the GameManager holds.
    pub fn new(read: Read, class_of: ClassOf, fieldmap: Fieldmap) -> Self {
        Ambushes {
            read,
            class: class_of,
            fieldmap,
        }
    }

    pub fn shown(&self) -> Result<Vec<Spot>> {
        let mut spots = Vec::new();
        let field = (self.fieldmap)()?;
        let manager = if field != 0 {
            self.word(field + MANAGER_AT)?
        } else {
            0
        };
        let slots = if manager != 0 && (self.class)(manager)?.as_deref() == Some(MANAGER) {
            (self.read)(manager + SLOTS, SLOT * MOST)?
        } else {
            None
        };
        let Some(slots) = slots else {
            return Ok(spots);
        };
        for at in (0..SLOT * MOST).step_by(SLOT as usize) {
            let byte = |offset: i64| slots[(at + offset) as usize];
            let part = u32(&slots, at + PART)?;
            if byte(IN_USE) == 0 || part == 0 {
                continue;
            }
            let stands = byte(GOES) == STANDS;
            let shown = if stands {
                [byte(REACHED), byte(WAS_REACHED)].contains(&SET_OFF)
            } else {
                self.put(part - PART_OF)?
            };
            if !shown {
                continue;
            }
            let place = (
                f32(&slots, at + PLACE)?,
                f32(&slots, at + PLACE + 4)?,
                f32(&slots, at + PLACE + 8)?,
            );
            let record = self.word(part + RECORD)?;
            let raw = if record != 0 {
                (self.read)(record, RECORD_SIZE)?
            } else {
                None
            };
            let axes = [place.0, place.1, place.2];
            if let Some(raw) = raw
                && axes.iter().any(|&axis| axis != 0.0)
                && axes.iter().all(|axis| axis.is_finite())
            {
                spots.push(Spot {
                    number: u32(&raw, NUMBER)?,
                    model: u32(&raw, MODEL)?,
                    stands,
                    place,
                });
            }
        }
        Ok(spots)
    }

    /// Whether the game has one that goes in the field, to be seen.
    fn put(&self, actor: i64) -> Result<bool> {
        Ok(match (self.read)(actor + PUT, HELD + 4 - PUT)? {
            None => false,
            Some(raw) => raw[0] != 0 && u32(&raw, HELD - PUT)? == 0,
        })
    }

    fn word(&self, address: i64) -> Result<i64> {
        match (self.read)(address, 4)? {
            None => Ok(0),
            Some(head) => u32(&head, 0),
        }
    }
}
