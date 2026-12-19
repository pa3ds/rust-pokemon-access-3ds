//! The clothes a boutique or a fitting room lists, by category: the category turned to, read from
//! the list's own object (Sun's and Ultra Sun's decompile alike).
//!
//! ```text
//! App::Kisekae::Proc          +0x24 +0x40 +0x8 +0xc -> its `LowerItemSelectView`
//! LowerItemSelectView         +0xb0 -> its `ItemList`
//! App::Kisekae::System::ItemList
//!                             +0x4068 u32 the category, as its tabs stand; each category
//!                             0x80c bytes on from the last, its +0x80c u32 how many it holds
//! ```
//!
//! The tabs are pictures with no words, and turning one said only the item it came to. The name is a
//! message of pa3ds's own, `clothes-0` to `clothes-7`: Ultra Sun's ROM has the names, unshown, and
//! Sun's has them in Japanese whatever the language.
//!
//! A fitting room's top screen names what is worn in the category, its name and its colour (`WORN`),
//! with no word that it is worn: after "Tank Top White", the row come to, "Tropical Tee" was said.
//!
//! Bound by:
//! - ADR-0043: a screen's cursor is read from its own objects, a title said before its item.

use std::sync::Arc;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::join;
use crate::games::sm::heaps::readable;
use crate::py::Result;

pub const PROCESS: &str = "N3App7Kisekae4ProcE";
/// The process to its `LowerItemSelectView`.
pub const VIEW: [i64; 4] = [0x24, 0x40, 0x8, 0xC];
pub const VIEW_CLASS: &str = "N3App7Kisekae4View19LowerItemSelectViewE";
pub const ITEMS: i64 = 0xB0;
pub const CATEGORY: i64 = 0x4068;
pub const EACH: i64 = 0x80C;
pub const HOLDS: i64 = 0x80C;
pub const CATEGORIES: i64 = 8;
pub const CLOTHES: &str = "clothes-";
/// The top screen's words for what is worn in the category, its name and its colour; a shop has
/// the player's money there instead, in others.
pub const WORN: [&str; 2] = ["TextBox_03", "TextBox_02"];

/// The category a boutique's list is turned to, said as it turns.
pub struct Categories {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    category: Option<i64>,
    /// The items of the poll a category turned, said at the next (`poll`).
    pub held: Vec<CursorItem>,
    turned: bool,
    /// What is worn in the category, said once as it turns, after its first item.
    pub page: Vec<ScreenText>,
}

impl Categories {
    pub fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>) -> Self {
        Categories {
            memory,
            names,
            category: None,
            held: Vec::new(),
            turned: false,
            page: Vec::new(),
        }
    }

    /// The category's name where it has changed, the first among them, and the cursors. One
    /// with nothing in it is named too: its own line names it only in some languages, "No shoes
    /// available." in English and "No hay artículos de este tipo." in Spanish.
    ///
    /// As a category turns the list is built again under its cursor, which comes to the first
    /// item and then opens on it, "Capri Pants White" twice, and the last category's rows stand
    /// a moment in one with nothing in it, "Eyewear", "Trilby Hat White" (sun_boutique): its
    /// items wait a poll, and an empty one has none.
    ///
    /// `worn` is what the top screen says is worn (`WORN`), said with the items, "Wearing Tank
    /// Top White", unless the row they come to says so itself.
    pub fn poll(
        &mut self,
        process: Option<i64>,
        cursors: CursorPoll,
        worn: &[ScreenText],
    ) -> Result<(Option<String>, CursorPoll)> {
        let mut cursors = cursors;
        let mut waiting = std::mem::take(&mut self.held);
        let turned = std::mem::take(&mut self.turned);
        self.page.clear();
        let mut at = process.unwrap_or(0);
        for hop in VIEW {
            at = if at != 0 { self.word(at + hop)? } else { 0 };
        }
        let items = if at != 0 && self.names.of_object(at)?.as_deref() == Some(VIEW_CLASS) {
            self.word(at + ITEMS)?
        } else {
            0
        };
        let category = if items != 0 {
            self.word(items + CATEGORY)?
        } else {
            CATEGORIES
        };
        if category >= CATEGORIES {
            self.category = None;
            return Ok((None, cursors));
        }
        if self.word(items + EACH * category + HOLDS)? == 0 {
            waiting.clear();
            cursors.items.clear();
        }
        if Some(category) == self.category {
            if cursors.items.is_empty() {
                cursors.items = waiting;
            }
            let ticked = cursors
                .items
                .iter()
                .any(|item| item.pieces.iter().any(|piece| piece.picture));
            if turned
                && let Some(first) = worn.first()
                && !ticked
            {
                self.page = vec![ScreenText {
                    text: format!("{} {}", own("clothes-worn", &[]), join(worn, false)),
                    ..first.clone()
                }];
            }
            return Ok((None, cursors));
        }
        self.category = Some(category);
        self.turned = true;
        self.held = std::mem::take(&mut cursors.items);
        cursors
            .moving
            .extend(self.held.iter().map(|item| item.cursor));
        Ok((Some(own(&format!("{CLOTHES}{category}"), &[])), cursors))
    }

    fn word(&self, at: i64) -> Result<i64> {
        if readable(at, 4) {
            u32(&self.memory.read(at, 4)?, 0)
        } else {
            Ok(0)
        }
    }
}
