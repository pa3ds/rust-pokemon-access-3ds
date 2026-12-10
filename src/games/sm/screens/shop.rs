//! A Poké Mart's list in Sun and the Ultra games: the item under the cursor, by its own number.
//!
//! The list is one layout whose rows the generic cursor reader reads whole, "Poké Ball Potion
//! Antidote ... $200 $200 ... In Bag: 10", moving through it unsaid. The shop's own object knows
//! the item chosen (spike 317, a Pokémon Center's Mart on Route 1, moved down and up a row at a
//! time):
//!
//! ```text
//! App::Shop::ShopDraw  +0xc4 u16 the item under the cursor, its number in the item names (system
//!                      text file 36, Sun's numbering): 4 Poké Ball, 17 Potion, 18 Antidote,
//!                      22 Paralyze Heal
//! App::Shop::ShopFrame +0x70 u32 the items in the list
//!                      +0x7c u16 the row on screen, from 0   +0x7e u16 the rows scrolled past
//! ```
//!
//! Past the last item is Quit, where the row and the rows scrolled past add up to the items (the
//! frame's own test, `App::Shop::ShopFrame` in both decompiles), and `ShopDraw` keeps the last item:
//! Quit was said only by its description (us_pokemart). The word on its row is said there.
//!
//! The item is said with the price on its row, "Potion $200", and the money, the count in the bag
//! and the description are screen text, said as they change, as ORAS's are (`priced`, spike 318):
//! the cursor over the list stood over the whole layout, and none of them was said.
//!
//! Sun's keeps the item at the same +0xc4 (Sun's Route 1 Mart, driven live to it through Iki
//! Town's festival: 4, 17, 18, 22 down the list and 18 back up). The version layout says where
//! (`sm.VersionLayout`), and a version whose field is not measured is not read.
//!
//! Bound by:
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::announce::Focus;
use crate::games::common::screen::ScreenText;
use crate::games::sm::rom::text::SunText;
use crate::py::{self, Result};

pub const CLASS: &str = "N3App4Shop8ShopDrawE";
pub const FRAME: &str = "N3App4Shop9ShopFrameE";
pub const FRAME_COUNT: i64 = 0x70;
pub const FRAME_ROW: i64 = 0x7C;
pub const FRAME_SCROLL: i64 = 0x7E;
/// System text file 36, the items' names by number, in Sun's numbering.
pub const ITEM_NAMES: i64 = 36;
/// The start of the names of the list's rows' TextBoxes, `Text_ItemName_00` on: while they are on
/// screen the list is up, and `ShopDraw`, which only a sweep finds, is wanted.
pub const LIST_PANE: &[u8] = b"Text_ItemName";
/// The start of the names of the rows' prices, each beside its name under the row's own pane.
pub const PRICE_PANE: &[u8] = b"Text_ItemPrice";

/// Each row's item -> its price, said with it as ORAS says a Mart's row, "Potion $200". Every
/// row's words hang from one pane, so a price is its name's by the row they share on screen: by
/// the pane, every item read the last row's $100 (spike 318, Route 1's Mart). Each price goes to
/// the name nearest it, so Quit, the one row with no price, was said with none, where taking
/// each name's nearest price said "Quit $400", the row above's (us_pokemart).
pub fn priced(names: &[ScreenText], prices: &[ScreenText]) -> IndexMap<String, String> {
    let mut rows: IndexMap<String, String> = IndexMap::new();
    for price in prices {
        // `min(..., key=..., default=None)`: the first of equals, a later one only where
        // strictly nearer.
        let mut best: Option<&ScreenText> = None;
        for name in names {
            if best.is_none_or(|best| (name.row - price.row).abs() < (best.row - price.row).abs()) {
                best = Some(name);
            }
        }
        if let Some(name) = best {
            rows.insert(name.text.clone(), price.text.clone());
        }
    }
    rows
}

/// The item under a Poké Mart list's cursor, said as it changes.
pub struct ShopReader {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    text: Option<Rc<SunText>>,
    item: i64,
    /// The `ShopDraw`s and `ShopFrame`s found.
    objects: Vec<i64>,
    /// The draw and the item said last.
    shown: Option<(i64, String)>,
    /// The TextBoxes of the list's rows on screen, its names and prices, this reader's to
    /// say, as the last screen poll read them (`read_rows`).
    pub rows: HashSet<i64>,
    /// The rows' prices by the item on their row (`priced`).
    prices: IndexMap<String, String>,
    /// The TextBoxes of the list's names, top row first. They stay put as the list scrolls,
    /// their words moving through them, so one is read afresh as Quit is reached.
    row_names: Vec<i64>,
    /// A Mart's list is on screen with its `ShopDraw` not found yet (`sweep_wanted`).
    wanted: bool,
    asked: bool,
}

impl ShopReader {
    /// `item` is where `ShopDraw` keeps the item under the cursor; `text` holds the item
    /// names, without which nothing is said.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        text: Option<Rc<SunText>>,
        item: i64,
    ) -> Self {
        ShopReader {
            memory,
            names,
            text,
            item,
            objects: Vec::new(),
            shown: None,
            rows: HashSet::new(),
            prices: IndexMap::new(),
            row_names: Vec::new(),
            wanted: false,
            asked: false,
        }
    }

    /// Python's `adding` defaults to False.
    pub fn track(&mut self, objects: impl IntoIterator<Item = i64>, adding: bool) {
        self.objects = if adding {
            let mut kept = self.objects.clone();
            kept.extend(objects.into_iter().filter(|o| !self.objects.contains(o)));
            kept
        } else {
            objects.into_iter().collect()
        };
    }

    /// Whether the shop is read here at all: its items are named by the ROM's text.
    pub fn reads(&self) -> bool {
        self.text.is_some()
    }

    /// Take in the list's rows on screen, each TextBox named by `name_of`, and give them:
    /// the money, the count in the bag and the description are the screen's, said as they
    /// change, as ORAS's are.
    pub fn read_rows(
        &mut self,
        on_screen: &[ScreenText],
        name_of: impl Fn(i64) -> Result<Vec<u8>>,
    ) -> Result<HashSet<i64>> {
        let mut names: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            if name_of(piece.r#box)?.starts_with(LIST_PANE) {
                names.push(piece.clone());
            }
        }
        let mut prices: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            if name_of(piece.r#box)?.starts_with(PRICE_PANE) {
                prices.push(piece.clone());
            }
        }
        self.prices = priced(&names, &prices);
        self.row_names = py::sorted_by_lt(names.iter().collect(), |a, b| -a.row < -b.row)
            .into_iter()
            .map(|piece| piece.r#box)
            .collect();
        self.rows = names.iter().chain(&prices).map(|p| p.r#box).collect();
        self.wanted = !self.rows.is_empty() && self.shown.is_none();
        Ok(self.rows.clone())
    }

    /// Whether `ShopDraw`, behind a Mart's list on screen, is wanted from a sweep, asked once
    /// a list. The chains do not reach it: left to the next timed sweep, the list's first item
    /// was said 0.75 s late (sun_pokemart).
    pub fn sweep_wanted(&mut self) -> bool {
        if self.wanted && !self.asked {
            self.asked = true;
            return true;
        }
        if !self.wanted {
            self.asked = false;
        }
        false
    }

    /// What `poll` says, with the price on the item's row, "Potion $200", as ORAS says a
    /// Mart's row; on Quit, the word its row shows now (`text_of`).
    pub fn said(&mut self, text_of: impl Fn(i64) -> Result<String>) -> Result<Option<Focus>> {
        let row_names = self.row_names.clone();
        let item = self.poll(|row| {
            if row < row_names.len() as i64 {
                text_of(row_names[row as usize])
            } else {
                Ok(String::new())
            }
        })?;
        let Some(item) = item else {
            return Ok(None);
        };
        Ok(Some(
            match self
                .prices
                .get(&item.label)
                .filter(|price| !price.is_empty())
            {
                None => item,
                Some(price) => Focus {
                    label: format!("{} {price}", item.label),
                    ..item
                },
            },
        ))
    }

    /// The item the cursor has come to, if it has moved or the list just opened. On Quit,
    /// `row_word` gives the word on that row of the list as it is now (Python's default, ""
    /// for every row, is `|_row| Ok(String::new())`).
    pub fn poll(&mut self, row_word: impl Fn(i64) -> Result<String>) -> Result<Option<Focus>> {
        let Some(text) = self.text.clone() else {
            return Ok(None);
        };
        let Some(draw) = self.of(CLASS)? else {
            self.shown = None;
            return Ok(None);
        };
        let name = match self.quit_row()? {
            Some(row) => Some(row_word(row)?),
            None => text.line(ITEM_NAMES, u16(&self.memory.read(draw + self.item, 2)?, 0)?),
        };
        let Some(name) = name.filter(|name| !name.is_empty()) else {
            return Ok(None);
        };
        let opened = self.shown.as_ref().is_none_or(|(shown, _)| *shown != draw);
        if !opened && self.shown.as_ref() == Some(&(draw, name.clone())) {
            return Ok(None);
        }
        self.shown = Some((draw, name.clone()));
        // Its place in the list is only logged (`Announcements.focus`), so it is not read.
        Ok(Some(Focus {
            source: draw,
            label: name,
            index: 0,
            count: 0,
            opened,
        }))
    }

    /// The cursor's row on screen while it is on Quit, past the last item.
    fn quit_row(&self) -> Result<Option<i64>> {
        let Some(frame) = self.of(FRAME)? else {
            return Ok(None);
        };
        let data = self
            .memory
            .read(frame + FRAME_COUNT, FRAME_SCROLL + 2 - FRAME_COUNT)?;
        let (row, count) = (u16(&data, FRAME_ROW - FRAME_COUNT)?, u32(&data, 0)?);
        // A frame whose list is not built yet counts no items, and is not on Quit.
        Ok(
            if count != 0 && row + u16(&data, FRAME_SCROLL - FRAME_COUNT)? == count {
                Some(row)
            } else {
                None
            },
        )
    }

    fn of(&self, name: &str) -> Result<Option<i64>> {
        for &o in &self.objects {
            if self.names.of_object(o)?.as_deref() == Some(name) {
                return Ok(Some(o));
            }
        }
        Ok(None)
    }
}
