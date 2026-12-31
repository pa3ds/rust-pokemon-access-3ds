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
//! App::Shop::ShopFrame +0x6c -> the items, 12 bytes each: u32 the item, u32 its price
//!                      +0x70 u32 how many
//!                      +0x7c u16 the row on screen, from 0   +0x7e u16 the rows scrolled past
//! ```
//!
//! Past the last item is Quit, where the row and the rows scrolled past add up to the items (the
//! frame's own test, `App::Shop::ShopFrame` in both decompiles), and `ShopDraw` keeps the last item:
//! Quit was said only by its description (us_pokemart). The word on its row is said there.
//!
//! The item is said with its price, "Potion $200", as a cursor's item is, the count in the bag and
//! the description its details, queued behind it on one line as ORAS's are (`in_bag`): said as
//! screen text of their own, the count came as a screen rewritten, whose first row interrupts under
//! `interrupt`, and cut off the item 30 ms after it, "Potion $200", "In Bag: 9" (us_pokemart, heard
//! in play). Before that the cursor over the list stood over the whole layout, and none of them was
//! said (spike 318). The words of the price are the screen's, and which of the rows' prices is the
//! item's is the frame's to say: by its place beside the name, a list scrolling read the next row's,
//! "Ice Heal $1,000" for Escape Rope's (us_pokemart).
//! The item is known the tick the cursor moves and the rows a screen poll later, so an item whose
//! price is on no row yet waits for it: the list's first, and Poké Ball on coming round from Quit,
//! were said with no price (us_pokemart).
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
use crate::games::common::cursors::shared::CursorItem;
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::games::sm::heaps::readable;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::moved::{CHASE, Word, Words};
use crate::py::{self, Result};

pub const CLASS: &str = "N3App4Shop8ShopDrawE";
pub const FRAME: &str = "N3App4Shop9ShopFrameE";
pub const FRAME_ITEMS: i64 = 0x6C;
pub const FRAME_COUNT: i64 = 0x70;
pub const FRAME_ROW: i64 = 0x7C;
pub const FRAME_SCROLL: i64 = 0x7E;
/// Bytes an item takes in the frame's table, its number and then its price.
pub const ITEM_ENTRY: i64 = 12;
/// Reads of the rows an item waits for its price, before it is said without one: as long as its
/// move is chased, a read a tick.
pub const PRICE_READS: i64 = CHASE;
/// System text file 36, the items' names by number, in Sun's numbering.
pub const ITEM_NAMES: i64 = 36;
/// System text files, in Sun's numbering, and the lines of each that name what the player has to
/// spend, on the screens that draw it (`games.common.purse`): a shop's Money, Battle Points or
/// Festival Coins, a clothes shop's Money, the Bag's MONEY, the Trainer Passport's two.
pub const PURSE: [(i64, &[i64]); 4] = [(90, &[0, 2, 3]), (48, &[1]), (1, &[17]), (102, &[7, 11])];
/// The pane of the field's talk window the player's money hangs from alone, with no word, while
/// something is sold there, as at a vending machine.
pub const MONEY_WINDOW: &str = "MoneyWindow";
/// The start of the names of the list's rows' TextBoxes, `Text_ItemName_00` on: while they are on
/// screen the list is up, and `ShopDraw`, which only a sweep finds, is wanted.
pub const LIST_PANE: &[u8] = b"Text_ItemName";
/// The start of the names of the rows' prices, each beside its name under the row's own pane.
pub const PRICE_PANE: &[u8] = b"Text_ItemPrice";
/// The start of the names of the panes "In Bag:" and its number each hang from, two of one pane.
pub const COUNT_PANE: &[u8] = b"TextAlpha_";

/// The words on screen, with a Mart's "In Bag:" and its number one group: each hung from a pane
/// of its own, the label never changed and was left out of the item's details, "9, A spray-type
/// medicine…". On Quit the label stands alone, and is left out of its (us_pokemart).
pub fn in_bag(
    layouts: &Layouts,
    found: IndexMap<i64, ScreenText>,
) -> Result<IndexMap<i64, ScreenText>> {
    let mut roots: HashSet<i64> = HashSet::new();
    for (&r#box, piece) in &found {
        if layouts.name(r#box)?.starts_with(LIST_PANE) {
            roots.insert(piece.root);
        }
    }
    let mut counted: Vec<(i64, i64)> = Vec::new();
    for (&r#box, piece) in &found {
        if roots.contains(&piece.root) && layouts.name(piece.parent)?.starts_with(COUNT_PANE) {
            counted.push((r#box, piece.parent));
        }
    }
    if counted.len() < 2 {
        return Ok(found);
    }
    let mut found = found;
    for (r#box, hung) in counted {
        let above = layouts.parent(hung)?;
        found[&r#box].parent = if above != 0 { above } else { hung };
    }
    Ok(found)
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
    /// The rows' prices on screen, by their number.
    prices: IndexMap<i64, String>,
    /// The list's names, top row first. They stay put as the list scrolls,
    /// their words moving through them, so one is read afresh as Quit is reached.
    row_names: Vec<ScreenText>,
    /// The item come to, its price on no row read yet (`said`).
    waiting: Option<Focus>,
    /// How often the rows have been read since it was come to: Python's `_reads`, beside the
    /// public `reads`.
    rows_read: i64,
    /// Whether the item come to last is Quit, which has no price.
    quit: bool,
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
            waiting: None,
            rows_read: 0,
            quit: false,
            wanted: false,
            asked: false,
        }
    }

    /// Python's `adding` defaults to False.
    pub fn track(&mut self, objects: impl IntoIterator<Item = i64>, adding: bool) {
        // A whole sweep of the heaps passes over the shop's: the two were lost while a count was
        // chosen, and "Potion $200" said again amid the counts as the next found them
        // (us_pokemart). While the list is on screen they are kept.
        self.objects = if adding || !self.rows.is_empty() {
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
        self.prices = IndexMap::new();
        for piece in &prices {
            let number: String = piece.text.chars().filter(|&c| py::is_digit(c)).collect();
            if !number.is_empty() {
                self.prices
                    .insert(py::int_base10(&number)?, piece.text.clone());
            }
        }
        self.rows = names.iter().chain(&prices).map(|p| p.r#box).collect();
        self.row_names = py::sorted_by_lt(names, |a, b| -a.row < -b.row);
        self.wanted = !self.rows.is_empty() && self.shown.is_none();
        self.rows_read += i64::from(!self.rows.is_empty());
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

    /// The frame's cursor, its row on screen and the rows scrolled past, read every tick
    /// (`moved.Moved`).
    pub fn words(&self) -> Result<Words> {
        let Some(frame) = self.of(FRAME)? else {
            return Ok(Words::new());
        };
        let data = self
            .memory
            .read(frame + FRAME_COUNT, FRAME_SCROLL + 2 - FRAME_COUNT)?;
        let row = u16(&data, FRAME_ROW - FRAME_COUNT)?;
        let scrolled = u16(&data, FRAME_SCROLL - FRAME_COUNT)?;
        Ok(Words::from([(frame, Word::Mart(row, scrolled))]))
    }

    /// What `said` says, as the item of a cursor over the list's layout.
    pub fn item(&mut self, text_of: impl Fn(i64) -> Result<String>) -> Result<Option<CursorItem>> {
        let (Some(focus), Some(first)) = (self.said(text_of)?, self.row_names.first()) else {
            return Ok(None);
        };
        let piece = ScreenText {
            text: focus.label,
            ..first.clone()
        };
        Ok(Some(CursorItem::new(
            focus.source,
            vec![piece],
            focus.opened,
        )))
    }

    /// What `poll` says, with the item's price as a row on screen has it, "Potion $200", as
    /// ORAS says a Mart's row, once one read shows it; on Quit, the word its row shows now
    /// (`text_of`).
    pub fn said(&mut self, text_of: impl Fn(i64) -> Result<String>) -> Result<Option<Focus>> {
        let row_names: Vec<i64> = self.row_names.iter().map(|piece| piece.r#box).collect();
        let item = self.poll(|row| {
            if row < row_names.len() as i64 {
                text_of(row_names[row as usize])
            } else {
                Ok(String::new())
            }
        })?;
        if let Some(item) = item {
            let opened = item.opened || self.waiting.as_ref().is_some_and(|was| was.opened);
            self.waiting = Some(Focus { opened, ..item });
            self.rows_read = 0;
        }
        let Some(item) = self.waiting.clone() else {
            return Ok(None);
        };
        let price = if self.quit {
            None
        } else {
            let price = self.price()?.unwrap_or(0);
            self.prices.get(&price)
        };
        if price.is_none() && !self.quit && self.rows_read < PRICE_READS {
            return Ok(None);
        }
        self.waiting = None;
        Ok(Some(match price {
            None => item,
            Some(price) => Focus {
                label: format!("{} {price}", item.label),
                ..item
            },
        }))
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
            self.waiting = None;
            return Ok(None);
        };
        let row = self.quit_row()?;
        self.quit = row.is_some();
        let name = match row {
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

    /// The price of the item under the cursor, by the frame's own table.
    fn price(&self) -> Result<Option<i64>> {
        let Some(frame) = self.of(FRAME)? else {
            return Ok(None);
        };
        let data = self
            .memory
            .read(frame + FRAME_ITEMS, FRAME_SCROLL + 2 - FRAME_ITEMS)?;
        let chosen = u16(&data, FRAME_ROW - FRAME_ITEMS)? + u16(&data, FRAME_SCROLL - FRAME_ITEMS)?;
        let at = u32(&data, 0)? + ITEM_ENTRY * chosen + 4;
        if readable(at, 4) {
            Ok(Some(u32(&self.memory.read(at, 4)?, 0)?))
        } else {
            Ok(None)
        }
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
