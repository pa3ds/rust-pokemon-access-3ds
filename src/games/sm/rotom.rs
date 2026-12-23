//! Rotom's eyes on the Rotom Dex, which in Ultra Sun and Ultra Moon say without a word when a touch
//! on them does something: they flash yellow while the Roto Loto is ready, and droop, sad, when Rotom
//! wants attention, and a touch then brings the next Roto Loto nearer (the decompile, and live over
//! us_trying_roto_loto, 2026-12-19).
//!
//! They are drawn by the field menu's view, `App::FieldMenu::MenuBase`:
//!
//! ```text
//! +0x6c u8 visible
//! +0x98 -> its part of the save, `Savedata::FieldMenu`, whose +0x2e has bit 0 set by a request of
//!          Rotom's done and bit 1 by its friendship, either a Roto Loto ready
//! +0xd8 u32 0 while Rotom is neither speaking nor wincing
//! +0xf0 u32 the animation its face is in, 0x5c the drooping one
//! +0x100 u8 how far on the Roto Loto is, 0 while there is none
//! ```
//!
//! The game flashes them only while Rotom is still and the Roto Loto is not running, whatever the
//! save says, so that is when they are said to. They droop ten minutes of play after they last did,
//! each touch then worth 20 points, and 20 to 50 of those make a Roto Loto. Through the Roto Loto a
//! touch anywhere goes on, as A does, and the buttons answer nothing.
//!
//! Sun and Moon have none of this: their Rotom only winces (`VersionLayout.roto_loto`).
//!
//! Bound by:
//! - ADR-0025: the game's own sound for Rotom plays beside the words.
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.
//! - ADR-0036: what is drawn and never named is said in a word of pa3ds's own, out of a data file.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::sm::talk::MENU_CLASS;
use crate::py::Result;

pub const VISIBLE: i64 = 0x6C;
pub const SAVE: i64 = 0x98;
pub const SPEAKING: i64 = 0xD8;
pub const FACE: i64 = 0xF0;
pub const LOTO: i64 = 0x100;
pub const SAVE_READY: i64 = 0x2E;
pub const READY: u8 = 0b11;
pub const SAD: i64 = 0x5C;
/// The left eye, the one offered: either does the same.
pub const EYE: (&str, &str) = ("MenuBase", "Bound_01");
/// The sound played beside what the eyes are said to show, by its name in the game's archive: the
/// one Rotom makes as it opens the Poké Finder, the map or the Pokédex, 392 in Ultra Sun, 1.24 s.
pub const SOUND: &str = "ROTOM_WAKE_L";

/// What Rotom's eyes show, and each change of it said once.
pub struct RotomEyes {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    menu: Rc<dyn Fn() -> i64>,
    rotom: String,
    said: Cell<Option<&'static str>>,
}

impl RotomEyes {
    /// `menu` is where the field menu's view is, or 0, and `rotom` the game's name for
    /// Rotom.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        menu: Rc<dyn Fn() -> i64>,
        rotom: String,
    ) -> Self {
        RotomEyes {
            memory,
            names,
            menu,
            rotom,
            said: Cell::new(None),
        }
    }

    /// Whether the Roto Loto is running in this field menu.
    pub fn playing(&self, menu: i64) -> Result<bool> {
        Ok(self.memory.read(menu + LOTO, 1)? != b"\0")
    }

    /// What to call the eyes while a touch on them does something, or None.
    pub fn name(&self, menu: i64) -> Result<Option<String>> {
        Ok(self
            .shows(menu)?
            .filter(|shows| !shows.is_empty())
            .map(|_| own("rotom-eyes", &[("rotom", &self.rotom)])))
    }

    /// What the eyes have just begun to show, or None. The view goes with each zone, and
    /// with every screen over the field: what they showed before it is not said again after.
    pub fn poll(&self) -> Result<Option<String>> {
        let menu = (self.menu)();
        if menu == 0 || self.names.of_object(menu)?.as_deref() != Some(MENU_CLASS) {
            return Ok(None);
        }
        let shows = self.shows(menu)?;
        if shows.is_none() || shows == self.said.get() {
            return Ok(None);
        }
        self.said.set(shows);
        Ok(shows
            .filter(|shows| !shows.is_empty())
            .map(|shows| own(shows, &[("rotom", &self.rotom)])))
    }

    /// The message for what the eyes show, "" for nothing, or None while Rotom is busy and
    /// they show neither.
    fn shows(&self, menu: i64) -> Result<Option<&'static str>> {
        let head = self.memory.read(menu, LOTO + 1)?;
        let save = u32(&head, SAVE)?;
        if !(head[VISIBLE as usize] != 0 && save != 0)
            || head[LOTO as usize] != 0
            || u32(&head, SPEAKING)? != 0
        {
            return Ok(None);
        }
        if self.memory.read(save + SAVE_READY, 1)?[0] & READY != 0 {
            return Ok(Some("rotom-flashing"));
        }
        Ok(Some(if u32(&head, FACE)? == SAD {
            "rotom-sad"
        } else {
            ""
        }))
    }
}
