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

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::{f32, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::pictures::EMPTY;
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::by_rows;
use crate::games::sm::screens::moved::{Word, Words};
use crate::py::{self, Log, Result};

pub const LIST_VIEW: &str = "N3app4tool12PaneListViewE";
/// The Pokédex's app, whose cursors' items are held till they settle (`Settle`).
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
/// Polls a Pokédex cursor's item must stand with no newer one before it is said.
pub const SETTLE: i64 = 3;
/// Polls a list is taken to be scrolling after its scroll changes: the poll it is seen, and
/// the next, as its rows are redrawn a poll later (Box Search's types, us_pc).
pub const SCROLL_POLLS: i64 = 2;
/// The most pieces one Pokédex item holds: its first menu's, "Alola Pokédex 3 9", three.
pub const WHOLE_LIST: usize = 4;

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

/// The lists' cursor source: where the running screen's lists are (`ListPlaces`), the
/// Pokédex's items held till they settle, its entry by its list's place, and Box Search's
/// cursors said by the rows under them, its rows coming into view unsaid as it scrolls.
pub struct ListSource {
    pub places: Rc<RefCell<ListPlaces>>,
    log: Log,
    settle: Settle,
    rows: RowCursors,
    /// The running screen's lists' places at the last screen poll.
    placed: IndexMap<i64, Place>,
    /// Screen polls since a list's scroll last changed.
    since_scroll: i64,
}

impl ListSource {
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        log: Log,
    ) -> Self {
        let places = Rc::new(RefCell::new(ListPlaces::new(memory, names)));
        let rows = RowCursors::new(layouts, places.clone());
        ListSource {
            places,
            log,
            settle: Settle::new(),
            rows,
            placed: IndexMap::new(),
            since_scroll: SCROLL_POLLS,
        }
    }

    /// `ListPlaces.track`.
    pub fn track(&mut self, views: impl IntoIterator<Item = i64>) {
        self.places.borrow_mut().track(views);
    }

    /// `ListPlaces.forget`.
    pub fn forget(&mut self) {
        self.places.borrow_mut().forget();
    }

    /// `ListPlaces.words`, every tick.
    pub fn words(&self) -> Result<Words> {
        self.places.borrow().words()
    }

    /// The cursors as the lists have them while `app` runs, and the layout roots of the rows
    /// coming into view as Box Search's list scrolls, unsaid. `naming` is whether a name entry
    /// is up, `steady` whether the layouts drawn are the poll before's, and `chased` whether a
    /// chase polls the screen now (`moved`).
    pub fn poll(
        &mut self,
        app: Option<&str>,
        cursors: CursorPoll,
        on_screen: &[ScreenText],
        naming: bool,
        steady: bool,
        chased: bool,
    ) -> Result<(CursorPoll, HashSet<i64>)> {
        let mut cursors = cursors;
        let places = if matches!(app, Some(DEX | BOX_SEARCH)) {
            self.places.borrow_mut().places()?
        } else {
            IndexMap::new()
        };
        // A list scrolled since the last poll, by its own view: another list come or gone is
        // no scroll, as Box Search's choices come with a condition and go back to it.
        let scrolled = places.iter().any(|(view, &(_row, scroll))| {
            scroll.fract() != 0.0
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
                Some(&(row, scroll)) if scroll.fract() == 0.0 => Some(row + py::int(scroll)? + 1),
                _ => None,
            };
            // A cursor over more pieces than an item holds is over the list at once, the rows'
            // numbers among them, which the row cursor says, or over an entry's page, one number
            // on it, which it would keep from being said as a screen ("rootpane").
            let items = std::mem::take(&mut cursors.items);
            cursors.items =
                self.settle
                    .settled(items, entry, steady && places.is_empty(), chased)?;
            cursors.under.retain(|under| {
                under.len() <= WHOLE_LIST
                    || under.iter().filter(|p| py::isdigit(&p.text)).count() > 1
            });
        } else {
            self.settle.away(&cursors.items, app == Some(DEX));
        }
        if app == Some(BOX_SEARCH) {
            cursors = self.rows.rowed(cursors, &places, on_screen)?;
        } else {
            self.rows.forget();
        }
        // A list scrolling under its cursor brings rows on screen that are no item of the
        // cursor's: Box Search's said "Steel" as its types scrolled, and "F" as its letters jumped
        // to H (us_pc). Its layout's words coming on screen go unsaid while it scrolls.
        self.since_scroll = if scrolled {
            0
        } else {
            self.since_scroll + i64::from(!chased)
        };
        let scrolling: HashSet<i64> = if app == Some(BOX_SEARCH) && self.since_scroll < SCROLL_POLLS
        {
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

/// The Pokédex's cursor items, each held till it settles.
#[derive(Default)]
pub struct Settle {
    /// The Pokédex's cursors' latest items and the polls each has stood.
    held: IndexMap<i64, (CursorItem, i64)>,
    /// The layout, by its root, of each Pokédex cursor's item last said.
    pages: IndexMap<i64, i64>,
    /// The layout, by its root, of each cursor's item last said since the Pokédex last
    /// closed and before it opens: such a cursor is not the Pokédex's.
    pub(crate) before: IndexMap<i64, i64>,
}

impl Settle {
    pub fn new() -> Self {
        Settle::default()
    }

    /// A poll the Pokédex's list is not read: a name entry over it, while `dex` runs, or
    /// another app, whose cursors' `items` are kept as said before the Pokédex opens.
    pub fn away(&mut self, items: &[CursorItem], dex: bool) {
        if !dex {
            if !self.held.is_empty() || !self.pages.is_empty() {
                self.before.clear();
            }
            for item in items {
                if let Some(first) = item.pieces.first() {
                    self.before.insert(item.cursor, first.root);
                }
            }
        }
        self.held.clear();
        self.pages.clear();
    }

    /// The Pokédex's cursor items once each has stood `SETTLE` polls with no newer one: as
    /// its list scrolls under a cursor that stays put, the rows are redrawn a frame or two late,
    /// and a press said "012" and then "????? 012", "?????021" and then "????? 020" (spike 317). An
    /// item over more than `WHOLE_LIST` pieces is the list read at once and is dropped. One whose
    /// number is the `entry` the list's own place names is ready at once, on the poll that sees
    /// the list move: waiting for the place to hold still a poll as well was heard as lag, and
    /// said nothing while a direction was held (us_pokedex). On a screen `steady`, no list on it
    /// and the same layouts drawn as the poll before, an item on the page its cursor's last was
    /// said on is ready once it has stood a poll: the first menu and the Habitat page's islands
    /// waited three, said 0.5 s after the X menu's would have been (sun_pokedex). A page coming
    /// or going waits them still: the cursor passes over its words as it slides, "There is no
    /// QR Code ..." again as it closed, "Pikipek010" (us_pokedex). `chased` is whether a chase
    /// polls the screen now.
    ///
    /// A cursor said over the same layout before the Pokédex opened is not the Pokédex's, and is
    /// said at once: the X menu comes back as the Pokédex closes, the Pokédex still the app
    /// running, and its "POKÉDEX" was held, and lost to a move within those polls in one
    /// recording of sun_getting_starter in three.
    ///
    /// Python's `entry` defaults to None, `steady` and `chased` to False.
    pub fn settled(
        &mut self,
        items: Vec<CursorItem>,
        entry: Option<i64>,
        steady: bool,
        chased: bool,
    ) -> Result<Vec<CursorItem>> {
        let back: Vec<CursorItem> = items
            .iter()
            .filter(|item| {
                !item.pieces.is_empty()
                    && self.before.get(&item.cursor) == Some(&item.pieces[0].root)
            })
            .cloned()
            .collect();
        let new: HashSet<i64> = items.iter().map(|item| item.cursor).collect();
        for item in items {
            if item.pieces.len() <= WHOLE_LIST && !back.contains(&item) {
                self.held.insert(item.cursor, (counted_item(item)?, 0));
            }
        }
        let number = entry.map(|entry| format!("{entry:03}"));
        let ready: IndexMap<i64, CursorItem> = self
            .held
            .iter()
            .filter(|(cursor, (item, polls))| {
                *polls >= SETTLE
                    || item
                        .pieces
                        .iter()
                        .any(|piece| Some(&piece.text) == number.as_ref())
                    || (steady
                        && *polls >= 1
                        && !item.pieces.is_empty()
                        && self.pages.get(*cursor) == Some(&item.pieces[0].root))
            })
            .map(|(&cursor, (item, _polls))| (cursor, item.clone()))
            .collect();
        for (&cursor, item) in &ready {
            if let Some(first) = item.pieces.first() {
                self.pages.insert(cursor, first.root);
            }
        }
        // A chase polls each tick until an item comes: the item it stops on has stood its first
        // poll, and one held from before has stood none, so is not said mid-move as settled.
        self.held = std::mem::take(&mut self.held)
            .into_iter()
            .filter(|(cursor, _)| !ready.contains_key(cursor))
            .map(|(cursor, (item, polls))| {
                let aged = !chased || new.contains(&cursor);
                (cursor, (item, polls + i64::from(aged)))
            })
            .collect();
        let mut out = back;
        out.extend(ready.into_values());
        Ok(out)
    }
}

/// What `RowCursors` asks of the lists (`ListPlaces`): a trait, so a test gives lists of its own,
/// as Python's casts one in.
pub trait RowLists {
    /// `ListPlaces.row_pane`.
    fn row_pane(
        &mut self,
        view: i64,
        row: i64,
        y_of: &dyn Fn(i64) -> Result<Option<f64>>,
    ) -> Result<Option<i64>>;

    /// `ListPlaces.panes`.
    fn panes(&self, view: i64) -> Vec<i64>;
}

impl RowLists for ListPlaces {
    fn row_pane(
        &mut self,
        view: i64,
        row: i64,
        y_of: &dyn Fn(i64) -> Result<Option<f64>>,
    ) -> Result<Option<i64>> {
        ListPlaces::row_pane(self, view, row, y_of)
    }

    fn panes(&self, view: i64) -> Vec<i64> {
        ListPlaces::panes(self, view)
    }
}

/// Each list's cursor said by the row the list itself shows under it, as Box Search's are.
pub struct RowCursors {
    layouts: Rc<Layouts>,
    places: Rc<RefCell<dyn RowLists>>,
    /// Each list's cursor, by the list's view, as its items were over its rows.
    cursors: IndexMap<i64, i64>,
    /// The words of the row each list's cursor last said.
    said: IndexMap<i64, Vec<String>>,
}

impl RowCursors {
    pub fn new(layouts: Rc<Layouts>, places: Rc<RefCell<dyn RowLists>>) -> Self {
        RowCursors {
            layouts,
            places,
            cursors: IndexMap::new(),
            said: IndexMap::new(),
        }
    }

    /// No list is read for its rows this poll.
    pub fn forget(&mut self) {
        self.cursors.clear();
        self.said.clear();
    }

    /// The cursors, each over a list said by the row the list itself shows under it
    /// (`ListPlaces.row_pane`), once: a row passing under a cursor that does not move is
    /// said as the cursor's move, and a row the cursor seems over that is not the list's, put
    /// right. Box Search's types scrolled under a cursor that stood over "Poison" and then over
    /// "Psychic" while the list went from Ground to Fire, its top screen naming each (us_pc).
    pub fn rowed(
        &mut self,
        cursors: CursorPoll,
        places: &IndexMap<i64, Place>,
        on_screen: &[ScreenText],
    ) -> Result<CursorPoll> {
        let layouts = &self.layouts;
        let mut items = cursors.items.clone();
        for (&view, &(row, _scroll)) in places {
            let pane = self
                .places
                .borrow_mut()
                .row_pane(view, row, &|pane| _pane_y(layouts, pane))?;
            let table = self.places.borrow().panes(view);
            // An item another list's rows were taken from may have no pieces left: Box Search
            // showed two lists as a condition's choices opened, and the second failed on it
            // (us_pc).
            let mut over: Vec<CursorItem> = Vec::new();
            for item in &items {
                if item.pieces.is_empty() {
                    continue;
                }
                for &each in &table {
                    if layouts.hangs_from(item.pieces[0].r#box, each)? {
                        over.push(item.clone());
                        break;
                    }
                }
            }
            for item in &over {
                self.cursors.insert(view, item.cursor);
            }
            let cursor = self.cursors.get(&view).copied();
            let mut hanging: Vec<ScreenText> = Vec::new();
            if let Some(pane) = pane {
                for piece in on_screen {
                    if layouts.hangs_from(piece.r#box, pane)? {
                        hanging.push(piece.clone());
                    }
                }
            }
            let pieces = by_rows(hanging);
            let Some(cursor) = cursor else {
                continue;
            };
            let words: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
            if over.iter().any(|item| item.opened) {
                // Opening over it, the cursor says what it is over. A choice list closing is
                // drawn a moment more, its rows beside the condition the cursor comes back to:
                // left with B, nothing chosen, that said "Move— V", "Ability— B", "Type 1—
                // Normal" (us_pc), "Pokémon— B" (sun_pc), where the dash is the condition's
                // value. Another list's rows are none of it. A choice list opening on no
                // condition hides its row's dash from the cursor a poll, which said "empty";
                // the row has it, "—", as moving onto it says (us_pc).
                let closing: Vec<i64> = {
                    let lists = self.places.borrow();
                    self.cursors
                        .keys()
                        .copied()
                        .filter(|&other| other != view)
                        .flat_map(|other| lists.panes(other))
                        .collect()
                };
                let mut kept: Vec<CursorItem> = Vec::new();
                for item in items {
                    if !over.contains(&item) {
                        kept.push(item);
                        continue;
                    }
                    let mut pieces: Vec<ScreenText> = Vec::new();
                    for piece in &item.pieces {
                        let mut hangs = false;
                        for &pane in &closing {
                            if layouts.hangs_from(piece.r#box, pane)? {
                                hangs = true;
                                break;
                            }
                        }
                        if !hangs {
                            pieces.push(piece.clone());
                        }
                    }
                    kept.push(CursorItem { pieces, ..item });
                }
                items = kept;
                let cursors_over: HashSet<i64> = over.iter().map(|each| each.cursor).collect();
                over = items
                    .iter()
                    .filter(|item| cursors_over.contains(&item.cursor))
                    .cloned()
                    .collect();
                let empty = vec![own(EMPTY, &[])];
                items = items
                    .into_iter()
                    .map(|item| {
                        if !pieces.is_empty()
                            && over.contains(&item)
                            && item.opened
                            && item
                                .pieces
                                .iter()
                                .map(|piece| piece.text.clone())
                                .collect::<Vec<_>>()
                                == empty
                        {
                            CursorItem::new(item.cursor, pieces.clone(), true)
                        } else {
                            item
                        }
                    })
                    .collect();
                self.said.insert(view, words);
                continue;
            }
            // Its moves are its rows': mid-slide, no row stands under it, and the cursor's own
            // item is no row's.
            items.retain(|item| item.cursor != cursor || item.opened);
            if !pieces.is_empty() && self.said.get(&view) != Some(&words) {
                items.push(CursorItem::new(cursor, pieces, false));
                self.said.insert(view, words);
            }
        }
        Ok(CursorPoll { items, ..cursors })
    }
}

/// `RowCursors._pane_y`, a function of the layouts, as the lists it asks hold them.
///
/// Where a pane stands up and down in its layout, as a list finds its rows: its own place
/// and its parents' but the root's, added up (`ListPlaces.row_pane`); None where no root is
/// found.
fn _pane_y(layouts: &Layouts, pane: i64) -> Result<Option<f64>> {
    let mut chain = vec![pane];
    for at in layouts.parents(pane, MAX_DEPTH) {
        chain.push(at?);
    }
    if layouts.parent(chain[chain.len() - 1])? != 0 {
        return Ok(None);
    }
    let mut total = 0.0;
    for &at in &chain[..chain.len() - 1] {
        total += f32(&layouts.pane(at)?, PANE_Y)?;
    }
    Ok(Some(total))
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
