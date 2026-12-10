//! Where Sun's lists are: the row each one's cursor is on and how far it has scrolled, from the
//! list's own `app::tool::PaneList`, which most of Sun's and the Ultra games' lists are (each
//! decompile):
//!
//! ```text
//! app::tool::PaneListView  +0x88 -> app::tool::PaneList
//! app::tool::PaneList      +0x18 u32 the cursor's row on screen, +0x6c f32 the rows scrolled
//!                          (`GetCursorData`); the entry is their sum (`GetItemPos`)
//! ```
//!
//! Each screen's lists are reached from its process, and followed only while it runs:
//!
//! ```text
//! the Pokédex   +0x30 +0x64 its frame manager, +0x10 its top record, +0x10 the cell on top;
//!               `app::zukan::ZukanFrameAlolaTopCell` +0x74 its view (Sun +0x70), whose +0x114
//!               (Sun +0x110) is its list's view
//! Box Search    +0x34 `App::BoxSearch::BoxSearchFrame` +0x8c its `BoxSearchLowerDraw`, whose
//!               +0xa8 is the list of a condition's choices and +0xac the conditions; each a
//!               `ListBase`, its list's view at +0x10, in Sun and Ultra Sun alike
//! ```
//!
//! A process is 4 bytes into its object as the process manager's record points at it: the
//! decompile's +0x38 (spike 325's objects over us_pc, the frame and the lists by their classes).
//!
//! Bound by:
//! - ADR-0035: every read is to the byte.
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::{f32, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::cursors::shared::CursorItem;
use crate::games::common::screen::ScreenText;
use crate::games::sm::screens::moved::{Word, Words};
use crate::py::{self, Result};

pub const LIST_VIEW: &str = "N3app4tool12PaneListViewE";
/// The Pokédex's app, whose cursors' items are held till they settle (`CursorSources._settled`).
pub const DEX: &str = "N3app5zukan9ZukanProcE";
/// The Pokédex's process to the cell on top of its frame manager, as the name entry is reached;
/// the cell's view and its list's view are the version's (`VersionLayout.dex_list`).
pub const DEX_CELL: [i64; 4] = [0x30, 0x64, 0x10, 0x10];
pub const BOX_SEARCH: &str = "N3App9BoxSearch4ProcE";
/// Box Search's process to its two lists' views: a condition's choices, and the conditions.
pub const BOX_SEARCH_LISTS: [[i64; 4]; 2] = [[0x34, 0x8C, 0xA8, 0x10], [0x34, 0x8C, 0xAC, 0x10]];
pub const VIEW_LIST: i64 = 0x88;
pub const LIST_ROW: i64 = 0x18;
pub const LIST_SCROLL: i64 = 0x6C;
/// A `PaneList`'s table of its rows' panes (+0x0c how many), the place of its top row in its
/// layout, and a row's height (`GetPosPaneIndex`).
pub const LIST_PANES: i64 = 0x08;
pub const LIST_TOP: i64 = 0x20;
pub const LIST_HEIGHT: i64 = 0x28;
/// Bytes a row takes in the table, its pane's address first.
pub const PANE_ENTRY: i64 = 0x20;
pub const MOST_PANES: i64 = 32;
/// A pane's own place up and down within its parent, which `GetPosPaneIndex` adds up.
pub const PANE_Y: i64 = 0x20;
/// Units a row's pane may stand off its place and be the row's.
pub const ROW_SLACK: f64 = 0.5;
/// List views kept, each checked by its class before it is read.
pub const KEPT: usize = 4;

/// A list's cursor row on screen and the rows scrolled.
pub type Place = (i64, f64);

/// Where the running screen's lists are, by the list views its chains led to.
pub struct ListPlaces {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    views: Vec<i64>,
    /// The `PaneList` of each view `places` last found a list on.
    placed: IndexMap<i64, i64>,
    panes: IndexMap<i64, Vec<i64>>,
}

impl ListPlaces {
    pub fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>) -> Self {
        ListPlaces {
            memory,
            names,
            views: Vec::new(),
            placed: IndexMap::new(),
            panes: IndexMap::new(),
        }
    }

    /// Take in the list views the chains have led to, the newest first. A whole sweep, which
    /// looks for none, leaves them known: a sweep mid-list emptied them, and the chains, handing
    /// over only what changed, never gave them back (us_pokedex, 22 s).
    pub fn track(&mut self, views: impl IntoIterator<Item = i64>) {
        let kept: IndexSet<i64> = views.into_iter().chain(self.views.clone()).collect();
        self.views = kept.into_iter().take(KEPT).collect();
    }

    /// Another app has started: its lists are its own, and the last one's are gone.
    pub fn forget(&mut self) {
        self.views.clear();
        self.placed.clear();
        self.panes.clear();
    }

    /// Each list's place by its view, the newest view's first, of the views still lists
    /// with a list: Box Search's choices have none while the conditions are up. A list two
    /// views hold is the first's: closing a choice list with B, the conditions' view takes back
    /// the list the choices' held, which still holds it a poll, and the choices' cursor said
    /// the conditions' row, "Team 6", where Team 1 was left (us_pc).
    pub fn places(&mut self) -> Result<IndexMap<i64, Place>> {
        let mut out: IndexMap<i64, Place> = IndexMap::new();
        self.placed.clear();
        for view in self.views.clone() {
            if self.names.of_object(view)?.as_deref() != Some(LIST_VIEW) {
                continue;
            }
            let listed = u32(&self.memory.read(view + VIEW_LIST, 4)?, 0)?;
            if listed != 0 && !self.placed.values().any(|&placed| placed == listed) {
                self.placed.insert(view, listed);
                out.insert(
                    view,
                    (
                        u32(&self.memory.read(listed + LIST_ROW, 4)?, 0)?,
                        f32(&self.memory.read(listed + LIST_SCROLL, 4)?, 0)?,
                    ),
                );
            }
        }
        Ok(out)
    }

    /// Every tick: each list `places` last found, its row and, standing on a whole row, the
    /// rows scrolled (`moved.Moved`); a list sliding is one move as it sets off and one as it
    /// stops.
    pub fn words(&self) -> Result<Words> {
        let mut out = Words::new();
        for (&view, &listed) in &self.placed {
            let row = u32(&self.memory.read(listed + LIST_ROW, 4)?, 0)?;
            let scroll = f32(&self.memory.read(listed + LIST_SCROLL, 4)?, 0)?;
            let whole = if scroll.fract() == 0.0 {
                Some(scroll)
            } else {
                None
            };
            out.insert(view, Word::Row(row, whole));
        }
        Ok(out)
    }

    /// The pane showing the list's `row` on screen, as the list finds it (`GetPosPaneIndex`):
    /// of its panes, the one whose place in its layout, its own and its parents' but the root's
    /// added up (`y_of`), is the list's top less a row's height a row. None where the list is
    /// not read this poll, or no pane stands there, as while it slides.
    pub fn row_pane(
        &mut self,
        view: i64,
        row: i64,
        y_of: impl Fn(i64) -> Result<Option<f64>>,
    ) -> Result<Option<i64>> {
        let listed = self.placed.get(&view).copied().unwrap_or(0);
        if listed == 0 {
            return Ok(None);
        }
        let head = self
            .memory
            .read(listed + LIST_PANES, LIST_HEIGHT + 4 - LIST_PANES)?;
        let (table, count) = (u32(&head, 0)?, u32(&head, 4)?);
        let top = f32(&head, LIST_TOP - LIST_PANES)?;
        let height = f32(&head, LIST_HEIGHT - LIST_PANES)?;
        if table == 0 || !(0 < count && count <= MOST_PANES) {
            return Ok(None);
        }
        let entries = self.memory.read(table, count * PANE_ENTRY)?;
        let panes: Vec<i64> = (0..count)
            .map(|index| u32(&entries, index * PANE_ENTRY))
            .collect::<Result<_>>()?;
        self.panes.insert(view, panes.clone());
        let at = top - height * row as f64;
        for pane in panes {
            let y = if pane != 0 { y_of(pane)? } else { None };
            if let Some(y) = y
                && (y - at).abs() < ROW_SLACK
            {
                return Ok(Some(pane));
            }
        }
        Ok(None)
    }

    /// The panes of the list's rows, as `row_pane` last read them.
    pub fn panes(&self, view: i64) -> Vec<i64> {
        self.panes.get(&view).cloned().unwrap_or_default()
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
