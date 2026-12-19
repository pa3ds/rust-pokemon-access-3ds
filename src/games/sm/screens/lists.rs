//! Where Sun's lists are: the row each one's cursor is on and how far it has scrolled, from the
//! list's own `app::tool::PaneList`, which most of Sun's and the Ultra games' lists are (each
//! decompile):
//!
//! ```text
//! app::tool::PaneListView  +0x88 -> app::tool::PaneList
//! app::tool::PaneList      +0x18 u32 the cursor's row on screen, +0x6c f32 the rows scrolled
//!                          (`GetCursorData`); the entry is their sum (`GetItemPos`)
//!                          +0x40 its `MenuCursor`, +0x08 its rows' panes, 0x20 bytes a row
//! ```
//!
//! Every list on screen is a view on the GameManager's view list (`anchors`): the Bag's, a battle's
//! Bag's, the Pokédex's, Box Search's two and the boutiques' (their tapes). Until 2026-12-17 the
//! last three were reached from their own processes, and the Bag's was read by where its cursor was
//! drawn: as it scrolled with a direction held, its rows reused, "Yellow Nectar" was said with the
//! Thunder Stone under the cursor (sun_volcano_park_pathfinding).
//!
//! Bound by:
//! - ADR-0035: every read is to the byte.
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::screen::ScreenText;
use crate::games::sm::screens::moved::{Word, Words};
use crate::py::{self, Log, Result};

pub const LIST_VIEW: &str = "N3app4tool12PaneListViewE";
/// The Pokédex's app, whose list's rows are held till they settle (`Settle`).
pub const DEX: &str = "N3app5zukan9ZukanProcE";
pub const VIEW_LIST: i64 = 0x88;
pub const LIST_ROW: i64 = 0x18;
pub const LIST_CURSOR: i64 = 0x40;
pub const LIST_SCROLL: i64 = 0x6C;
/// A `PaneList`'s table of its rows' panes and how many, the place of its top row in its layout,
/// and a row's height (`GetPosPaneIndex`).
pub const LIST_PANES: i64 = 0x08;
pub const LIST_COUNT: i64 = 0x0C;
pub const LIST_TOP: i64 = 0x20;
pub const LIST_HEIGHT: i64 = 0x28;
pub const LIST_HEAD: i64 = LIST_SCROLL + 4;
/// Bytes a row takes in the table, its pane's address first.
pub const PANE_ENTRY: i64 = 0x20;
pub const MOST_PANES: i64 = 32;
/// A pane's own place up and down within its parent, which `GetPosPaneIndex` adds up.
pub const PANE_Y: i64 = 0x20;
/// Units a row's pane may stand off its place and be the row's.
pub const ROW_SLACK: f64 = 0.5;
/// Polls a row of the Pokédex's list must stand with no newer one before it is said, where the
/// list's place does not name it.
pub const SETTLE: i64 = 3;
/// Polls a list is taken to be scrolling after its scroll changes: the poll it is seen, and
/// the next, as its rows are redrawn a poll later (Box Search's types, us_pc).
pub const SCROLL_POLLS: i64 = 2;
/// Digits a Pokédex number is written in, "007".
pub const NUMBER: usize = 3;

/// A list's cursor row on screen and the rows scrolled.
pub type Place = (i64, f64);

/// The lists on screen, the place of each one's cursor and the row it is on.
pub struct ListPlaces {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    views: Rc<dyn Fn() -> Vec<i64>>,
    /// Each list's place by its view, as the last poll read it.
    pub places: RefCell<IndexMap<i64, Place>>,
    /// The `PaneList` of each view then.
    placed: RefCell<IndexMap<i64, i64>>,
}

impl ListPlaces {
    /// `views` are the list views on screen, as the view list was last followed.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        views: Rc<dyn Fn() -> Vec<i64>>,
    ) -> Self {
        ListPlaces {
            memory,
            names,
            layouts,
            views,
            places: RefCell::default(),
            placed: RefCell::default(),
        }
    }

    /// Read every list, and return each one's cursor and the pane of the row it is on, 0 while
    /// none stands there, as while it slides, or where the list has moved on since the screen's
    /// words were read: Box Search's wrapping from its first row to its last said "TMs Raichu", a
    /// row half written over (us_pc). Of the views still lists with a list: Box Search's
    /// choices have none while the conditions are up. A list two views hold is the first's:
    /// closing a choice list with B, the conditions' view takes back the list the choices' held,
    /// which still holds it a poll, and the choices' cursor said the conditions' row, "Team 6",
    /// where Team 1 was left (us_pc).
    pub fn poll(&self) -> Result<Vec<(i64, i64)>> {
        self.places.borrow_mut().clear();
        self.placed.borrow_mut().clear();
        let mut out: Vec<(i64, i64)> = Vec::new();
        let mut views = (self.views)();
        views.sort();
        for view in views {
            if self.names.of_object(view)?.as_deref() != Some(LIST_VIEW) {
                continue;
            }
            let listed = u32(&self.memory.read(view + VIEW_LIST, 4)?, 0)?;
            if listed == 0
                || self
                    .placed
                    .borrow()
                    .values()
                    .any(|&placed| placed == listed)
            {
                continue;
            }
            let head = self.memory.read(listed, LIST_HEAD)?;
            let place = place(&head)?;
            self.placed.borrow_mut().insert(view, listed);
            self.places.borrow_mut().insert(view, place);
            let still = self::place(&self.memory.fresh(listed, LIST_HEAD)?)? == place;
            let cursor = u32(&head, LIST_CURSOR)?;
            out.push((cursor, if still { self.row(&head, place.0)? } else { 0 }));
        }
        Ok(out)
    }

    /// Every tick: each list the last poll found, its row and, standing on a whole row, the
    /// rows scrolled (`moved.Moved`); a list sliding is one move as it sets off and one as it
    /// stops.
    pub fn words(&self) -> Result<Words> {
        let mut out = Words::new();
        for (&view, &listed) in &*self.placed.borrow() {
            let row = u32(&self.memory.read(listed + LIST_ROW, 4)?, 0)?;
            let scroll = f32(&self.memory.read(listed + LIST_SCROLL, 4)?, 0)?;
            out.insert(view, Word::Row(row, whole(scroll).then_some(scroll)));
        }
        Ok(out)
    }

    /// The pane showing a list's `row` on screen, as the list finds it (`GetPosPaneIndex`):
    /// of its panes, the one whose place in its layout, its own and its parents' but the root's
    /// added up, is the list's top less a row's height a row. The list reuses its rows' panes as
    /// it scrolls. 0 where no pane stands there.
    fn row(&self, head: &[u8], row: i64) -> Result<i64> {
        let (table, count) = (u32(head, LIST_PANES)?, u32(head, LIST_COUNT)?);
        if table == 0 || !(0 < count && count <= MOST_PANES) {
            return Ok(0);
        }
        let entries = self.memory.read(table, count * PANE_ENTRY)?;
        let at = f32(head, LIST_TOP)? - f32(head, LIST_HEIGHT)? * row as f64;
        for index in 0..count {
            let pane = u32(&entries, index * PANE_ENTRY)?;
            let y = if pane != 0 { self.pane_y(pane)? } else { None };
            if y.is_some_and(|y| (y - at).abs() < ROW_SLACK) {
                return Ok(pane);
            }
        }
        Ok(0)
    }

    /// Where a pane stands up and down in its layout: its own place and its parents' but the
    /// root's, added up; None where no root is found.
    fn pane_y(&self, pane: i64) -> Result<Option<f64>> {
        let mut chain = vec![pane];
        for at in self.layouts.parents(pane, MAX_DEPTH) {
            chain.push(at?);
        }
        if self.layouts.parent(chain[chain.len() - 1])? != 0 {
            return Ok(None);
        }
        let mut total = 0.0;
        for &at in &chain[..chain.len() - 1] {
            total += f32(&self.layouts.pane(at)?, PANE_Y)?;
        }
        Ok(Some(total))
    }
}

/// `_place(head)`.
fn place(head: &[u8]) -> Result<Place> {
    Ok((u32(head, LIST_ROW)?, f32(head, LIST_SCROLL)?))
}

/// `scroll.is_integer()`.
fn whole(scroll: f64) -> bool {
    scroll.fract() == 0.0
}

/// What a list does to its cursor's items: the Pokédex's are held till they settle, its entry
/// by its list's place, and any other's rows coming into view go unsaid as it scrolls.
pub struct ListSource {
    places: Rc<ListPlaces>,
    log: Log,
    settle: Settle,
    /// The running screen's lists' places at the last screen poll.
    placed: IndexMap<i64, Place>,
    /// Screen polls since a list's scroll last changed.
    since_scroll: i64,
}

impl ListSource {
    /// `places` are read as the cursors are, ahead of `poll` (`chosen.ChosenButtons`).
    pub fn new(places: Rc<ListPlaces>, log: Log) -> Self {
        ListSource {
            places,
            log,
            settle: Settle::new(),
            placed: IndexMap::new(),
            since_scroll: SCROLL_POLLS,
        }
    }

    /// The cursors as the lists have them while `app` runs, and the layout roots of the rows
    /// coming into view as a list scrolls, unsaid. `naming` is whether a name entry is up, and
    /// `chased` whether a chase polls the screen now (`moved`).
    pub fn poll(
        &mut self,
        app: Option<&str>,
        cursors: CursorPoll,
        naming: bool,
        chased: bool,
    ) -> Result<(CursorPoll, HashSet<i64>)> {
        let mut cursors = cursors;
        let places = self.places.places.borrow().clone();
        // A list scrolled since the last poll, by its own view: another list come or gone is
        // no scroll, as Box Search's choices come with a condition and go back to it.
        let scrolled = places.iter().any(|(view, &(_row, scroll))| {
            !whole(scroll)
                || self
                    .placed
                    .get(view)
                    .is_some_and(|&(_row, before)| scroll != before)
        });
        if places != self.placed {
            self.placed = places.clone();
            (self.log)(&format!("lists: {}", places_repr(&places)));
        }
        if app == Some(DEX) && !naming {
            // The list's place names its entry, its number the rows scrolled and the cursor's row
            // past the first, while its scroll stands on a row. A nickname's keys, typed as the
            // Pokédex registers the Pokémon, are no entry: they waited its three polls, and a key
            // passed quickly, "q", went unsaid (us_getting_starter).
            let entry = match places.values().next() {
                Some(&(row, scroll)) if whole(scroll) => Some(row + py::int(scroll)? + 1),
                _ => None,
            };
            let items = std::mem::take(&mut cursors.items);
            cursors.items = self.settle.settled(items, entry, chased)?;
        } else {
            self.settle.away();
        }
        // A list scrolling under its cursor brings rows on screen that are no item of the
        // cursor's: Box Search's said "Steel" as its types scrolled, and "F" as its letters jumped
        // to H (us_pc). Its layout's words coming on screen go unsaid while it scrolls.
        self.since_scroll = if scrolled {
            0
        } else {
            self.since_scroll + i64::from(!chased)
        };
        let scrolling: HashSet<i64> =
            if !places.is_empty() && app != Some(DEX) && self.since_scroll < SCROLL_POLLS {
                cursors
                    .under
                    .iter()
                    .flat_map(|under| under.iter().map(|piece| piece.root))
                    .collect()
            } else {
                HashSet::new()
            };
        Ok((cursors, scrolling))
    }
}

/// The rows of the Pokédex's list, each held till it settles.
#[derive(Default)]
pub struct Settle {
    /// The list's cursors' latest rows and the polls each has stood.
    held: IndexMap<i64, (CursorItem, i64)>,
}

impl Settle {
    pub fn new() -> Self {
        Settle::default()
    }

    /// A poll the Pokédex's list is not read: a name entry over it, or another app.
    pub fn away(&mut self) {
        self.held.clear();
    }

    /// The Pokédex's cursor items, a row of its list once it is the `entry` the list's own
    /// place names, or has stood `SETTLE` polls with no newer one. As the list scrolls under a
    /// cursor that stays put, the rows are redrawn a frame or two late, and a press said "012"
    /// and then "????? 012", "?????021" and then "????? 020" (spike 317). Waiting for the place
    /// to hold still a poll as well was heard as lag, and said nothing while a direction was held
    /// (us_pokedex). Every other item, which no number names, is said at once: a cursor was
    /// thought to stand over an entry's page and the first menu, which was the background's
    /// pane (`common.cursors.pane.CURSOR`), and they waited for it to settle, said 0.5 s after
    /// the X menu's would have been (sun_pokedex). `chased` is whether a chase polls the screen
    /// now.
    ///
    /// Python's `entry` defaults to None and `chased` to False.
    pub fn settled(
        &mut self,
        items: Vec<CursorItem>,
        entry: Option<i64>,
        chased: bool,
    ) -> Result<Vec<CursorItem>> {
        let number = entry.map(|entry| format!("{entry:03}"));
        let new: HashSet<i64> = items.iter().map(|item| item.cursor).collect();
        let mut out: Vec<CursorItem> = Vec::new();
        for item in items {
            let item = counted_item(item)?;
            if item
                .pieces
                .iter()
                .any(|p| p.text.chars().count() == NUMBER && py::isdigit(&p.text))
                && !item.pieces.iter().any(|p| Some(&p.text) == number.as_ref())
            {
                self.held.insert(item.cursor, (item, 0));
            } else {
                self.held.shift_remove(&item.cursor);
                out.push(item);
            }
        }
        // A chase polls each tick until an item comes: the item it stops on has stood its first
        // poll, and one held from before has stood none, so is not said mid-move as settled.
        let mut ready: Vec<CursorItem> = Vec::new();
        for (cursor, (item, polls)) in std::mem::take(&mut self.held) {
            if polls >= SETTLE {
                ready.push(item);
            } else {
                let aged = !chased || new.contains(&cursor);
                self.held.insert(cursor, (item, polls + i64::from(aged)));
            }
        }
        out.extend(ready);
        Ok(out)
    }
}

/// A Pokédex's item with its two counts said as caught and seen: "Alola Pokédex 3 9" has a
/// Poké Ball before the 3 and a mark before the 9, which no words name.
pub fn counted_item(item: CursorItem) -> Result<CursorItem> {
    if item.pieces.len() != 3
        || !item.pieces[1..]
            .iter()
            .all(|piece| py::isdigit(&piece.text))
    {
        return Ok(item);
    }
    let (caught, seen) = counts(&item.pieces[1], &item.pieces[2])?;
    let pieces = vec![item.pieces[0].clone(), caught, seen];
    Ok(CursorItem { pieces, ..item })
}

/// The Pokédex's rows of a name and two counts with the counts said as the cursor says them
/// (`counted_item`): the menu as it opened read "Alola Pokédex 1 10 Melemele Pokédex 1 10"
/// (spike 318), and on its cursor "Alola Pokédex 1 caught 10 seen".
pub fn counted_rows(texts: &[ScreenText]) -> Result<Vec<ScreenText>> {
    let mut rows: IndexMap<(i64, i64), Vec<&ScreenText>> = IndexMap::new();
    for piece in texts {
        rows.entry((piece.root, piece.parent))
            .or_default()
            .push(piece);
    }
    let mut out: IndexMap<i64, ScreenText> = texts
        .iter()
        .map(|piece| (piece.r#box, piece.clone()))
        .collect();
    for row in rows.into_values() {
        if row.len() != 3 {
            continue;
        }
        let sorted = py::sorted_by_lt(row, |a, b| a.left < b.left);
        let (name, caught, seen) = (sorted[0], sorted[1], sorted[2]);
        if py::isdigit(&name.text) || !(py::isdigit(&caught.text) && py::isdigit(&seen.text)) {
            continue;
        }
        let (caught_said, seen_said) = counts(caught, seen)?;
        out.insert(caught.r#box, caught_said);
        out.insert(seen.r#box, seen_said);
    }
    Ok(texts
        .iter()
        .map(|piece| out[&piece.r#box].clone())
        .collect())
}

fn counts(caught: &ScreenText, seen: &ScreenText) -> Result<(ScreenText, ScreenText)> {
    Ok((
        ScreenText {
            text: own("dex-caught", &[("count", &py::int_base10(&caught.text)?)]),
            ..caught.clone()
        },
        ScreenText {
            text: own("dex-seen", &[("count", &py::int_base10(&seen.text)?)]),
            ..seen.clone()
        },
    ))
}

/// `f"{list(places.values())}"`: Python's repr of the places, `[(3, 2.0)]`.
pub fn places_repr(places: &IndexMap<i64, Place>) -> String {
    let each: Vec<String> = places
        .values()
        .map(|&(row, scrolled)| format!("({row}, {})", crate::py::float_repr(scrolled)))
        .collect();
    format!("[{}]", each.join(", "))
}
