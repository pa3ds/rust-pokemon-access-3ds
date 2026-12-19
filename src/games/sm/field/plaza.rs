//! Who is who in the Festival Plaza: each facility's staff by the facility, and each guest by what
//! they wear.
//!
//! The field names neither. Several facilities are run by people drawn as the same model, and every
//! guest is drawn as a player is, in clothes of their own, with a name the game says only once they
//! are talked to: five of them at once were five of "person".
//!
//! ```text
//! Field::Fieldmap  +0xdc -> the Plaza's gimmick, `Field::FieldGimmickJoinFesta`, on it alone
//! gimmick          +0x10 -> +0x14 -> `NetApp::JoinFesta::JFModelManager`
//!                  +0x1c -> `NetApp::JoinFesta::JoinFestaFacilitiesSystem`
//! manager          +0x08 -> five `NetApp::JoinFesta::JFModel`, the guests, 0 for none
//! guest            `VersionLayout.plaza_guest` -> their move model, and 0x38 on what they wear,
//!                  an `App::Kisekae::DressUpParam`: u16 their sex, and from +0x0a s16 the
//!                  garment worn of each part (`WORN`), -1 for none
//! system           `VersionLayout.plaza_staff` -> each of its seven facilities, 0x0c apart
//! facility         +0x04 -> its row of the game's table: +0x04 u8 its kind, +0x08 u32 its name's
//!                  line of the Plaza's words (`WORDS`), as each kind has one (`KINDS`)
//! ```
//!
//! A facility's staff is the model numbered `VersionLayout.plaza_model` and its place in the list. Read
//! in both decompiles, at one place in each but the three `VersionLayout` keeps, and seen live in both.
//!
//! Bound by:
//! - ADR-0023: what they run and wear is said after the name they have, the player's or the game's.
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.

use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::binary::{s16, u16, u32};
use crate::core::words::own;
use crate::games::sm::VersionLayout;
use crate::games::sm::field::props::{ClassOf, Fetch, Read};
use crate::games::sm::field::reader::Fieldmap;
use crate::games::sm::rom::clothes::{Clothes, HAT, TOP};
use crate::games::sm::rom::text::SunText;
use crate::py::Result;

pub const GIMMICK: &str = "N5Field21FieldGimmickJoinFestaE";
pub const GIMMICK_AT: i64 = 0xDC;
pub const MODELS: i64 = 0x10;
pub const MANAGER: i64 = 0x14;
pub const SYSTEM: i64 = 0x1C;
pub const GUESTS: i64 = 0x08;
pub const MOST_GUESTS: i64 = 5;
pub const CLOTHES: i64 = 0x38;
/// What tells a guest from another, the part that shows from furthest off first: each category of
/// the clothes' table and where what is worn of it is kept.
pub const WORN: [(i64, i64); 2] = [(HAT, 0x1C), (TOP, 0x22)];
pub const CLOTHES_SIZE: i64 = 0x24;
pub const FACILITIES: i64 = 7;
pub const FACILITY: i64 = 0x0C;
pub const ROW: i64 = 0x04;
/// The system text file of the Plaza's words.
pub const WORDS: i64 = 46;
/// Each kind of facility's line there: "lottery shop", "haunted house" ... and "exchange center",
/// which the Ultra games alone have.
pub const KINDS: [i64; 8] = [0, 1, 2, 3, 4, 5, 6, 214];

/// What is said of somebody beside their name: the message it is said in, and what.
pub type About = (String, String);

/// Who the Plaza's people are, while the player is in it.
pub struct Plaza {
    read: Read,
    fetch: Fetch,
    class: ClassOf,
    fieldmap: Fieldmap,
    text: Rc<SunText>,
    clothes: Rc<Clothes>,
    guest: i64,
    staff: i64,
    first: i64,
}

impl Plaza {
    /// `read`, `fetch` and `class_of` are the field's own (`SunFieldReader`), and `fieldmap`
    /// the field the GameManager holds.
    pub fn new(
        read: Read,
        fetch: Fetch,
        class_of: ClassOf,
        fieldmap: Fieldmap,
        text: Rc<SunText>,
        clothes: Rc<Clothes>,
        layout: VersionLayout,
    ) -> Plaza {
        Plaza {
            read,
            fetch,
            class: class_of,
            fieldmap,
            text,
            clothes,
            guest: layout.plaza_guest,
            staff: layout.plaza_staff,
            first: layout.plaza_model,
        }
    }

    /// What tells each of the Plaza's people apart: a guest by their model's address, and a
    /// facility's staff by their model's number.
    pub fn people(&self) -> Result<IndexMap<i64, About>> {
        let field = (self.fieldmap)()?;
        let gimmick = match field {
            0 => 0,
            _ => self.word(field + GIMMICK_AT)?,
        };
        if gimmick == 0 || (self.class)(gimmick)?.as_deref() != Some(GIMMICK) {
            return Ok(IndexMap::new());
        }
        let mut out = self.run(self.word(gimmick + SYSTEM)?)?;
        let manager = self.word(self.word(gimmick + MODELS)? + MANAGER)?;
        out.extend(self.dressed(manager)?);
        Ok(out)
    }

    fn run(&self, system: i64) -> Result<IndexMap<i64, About>> {
        let mut out: IndexMap<i64, About> = IndexMap::new();
        let listed = match system {
            0 => None,
            _ => (self.read)(system + self.staff, FACILITY * FACILITIES)?,
        };
        let Some(listed) = listed else {
            return Ok(out);
        };
        let facilities = (0..FACILITIES)
            .map(|i| u32(&listed, FACILITY * i))
            .collect::<Result<Vec<i64>>>()?;
        let heads: Vec<i64> = facilities
            .iter()
            .filter(|&&at| at != 0)
            .map(|at| at + ROW)
            .collect();
        (self.fetch)(&heads, 4)?;
        let mut rows: Vec<i64> = Vec::new();
        for at in facilities {
            rows.push(match at {
                0 => 0,
                _ => self.word(at + ROW)?,
            });
        }
        let set: Vec<i64> = rows.iter().copied().filter(|&at| at != 0).collect();
        (self.fetch)(&set, 0x0C)?;
        for (i, at) in (0..).zip(rows) {
            let row = match at {
                0 => None,
                _ => (self.read)(at, 0x0C)?,
            };
            let Some(row) = row else {
                continue;
            };
            let Some(&kind) = KINDS.get(row[4] as usize) else {
                continue;
            };
            let kind = self.text.line(WORDS, kind);
            let name = self.text.line(WORDS, u32(&row, 8)?);
            if let (Some(kind), Some(name)) = (kind, name) {
                let facility = own("plaza-facility", &[("kind", &kind), ("name", &name)]);
                out.insert(self.first + i, ("plaza-staff".to_string(), facility));
            }
        }
        Ok(out)
    }

    fn dressed(&self, manager: i64) -> Result<IndexMap<i64, About>> {
        let mut out: IndexMap<i64, About> = IndexMap::new();
        let listed = match manager {
            0 => None,
            _ => (self.read)(manager + GUESTS, 4 * MOST_GUESTS)?,
        };
        let Some(listed) = listed else {
            return Ok(out);
        };
        let mut guests: Vec<i64> = Vec::new();
        for i in 0..MOST_GUESTS {
            let at = u32(&listed, 4 * i)?;
            if at != 0 {
                guests.push(at + self.guest);
            }
        }
        (self.fetch)(&guests, CLOTHES + CLOTHES_SIZE)?;
        for at in guests {
            let Some(head) = (self.read)(at, CLOTHES + CLOTHES_SIZE)? else {
                continue;
            };
            let model = u32(&head, 0)?;
            if model == 0 {
                continue;
            }
            let mut worn: Vec<&str> = Vec::new();
            for (category, part) in WORN {
                let (sex, index) = (u16(&head, CLOTHES)?, s16(&head, CLOTHES + part)?);
                worn.extend(self.clothes.name(category, sex, index));
            }
            if !worn.is_empty() {
                out.insert(model, ("plaza-guest".to_string(), worn.join(", ")));
            }
        }
        Ok(out)
    }

    fn word(&self, address: i64) -> Result<i64> {
        match (self.read)(address, 4)? {
            None => Ok(0),
            Some(head) => u32(&head, 0),
        }
    }
}
