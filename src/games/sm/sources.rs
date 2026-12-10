//! Sun's screens' cursor sources, as the screen poll asks them (ADR-0043, ADR-0044): what each
//! screen's own objects say its cursor is on, and what that makes of the poll's cursors and words.
//!
//! A source is read in one of two rhythms. Every tick, `items` says the Mart's item and the PC Box's
//! slot, each its own reader's, and `moved` whether any cursor has moved: each cursor pane's place,
//! the Bag frame's item, the lists' places, the battle's action menu's choice and its item
//! confirmation (`moved`), a move polling the screen at once and each tick until an item is said.
//! Every screen poll, `poll` takes what the cursor reader found and hands back, in one `Polled`, the
//! cursors as each screen's source has them, and what it makes of the screen's words: those left
//! unsaid, the summary's covered and a party plate's held item, the PC Box's slot details, the Bag's
//! pocket and the line its sort says.
//!
//! The order the sources are asked in is theirs and is kept here: a battle's action menu, then its
//! item's confirmation, adding their items; whether the cursors then have an item to say, where a
//! chase ends; a name entry's keys; a Mart's rows taken from the cursor; the lists' places, the
//! Pokédex's settle and Box Search's rows; then, while the language choice is not up, the summary's
//! pages, the PC Box's slot details, the Bag's item and pocket, its sort, its empty pockets and its
//! list's rows, its items as the frame names them, and its party plate. The Mart's item is asked
//! before the Box's slot each tick, and only where there is none.
//!
//! Bound by:
//! - ADR-0013: a cursor source says which item is under the cursor and when it moved, the words
//!   still the screen's; a title is said before its item.
//! - ADR-0043: each cursor's word is read every tick, a change polling the screen at once.
//! - ADR-0044: every cursor source is built and asked here, in the order written above, and the
//!   profile asks this module alone.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u32};
use crate::core::discovery::Found;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::announce::Focus;
use crate::games::common::bag_sort::BagSort;
use crate::games::common::cursors::reader::CursorReader;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::lyt as common_lyt;
use crate::games::common::pictures::{EMPTY, pane_words};
use crate::games::common::pokemon;
use crate::games::common::screen::{ScreenPoll, ScreenText, ScreenTextReader};
use crate::games::common::screen_order::by_rows;
use crate::games::sm::anchors::{CONFIRM_BOXES, CONFIRM_TEXTS, NAME_ENTRY, SunAnchors};
use crate::games::sm::apps::RunningApp;
use crate::games::sm::bag::{self, BagSource};
use crate::games::sm::r#box::{self, BoxReader};
use crate::games::sm::heaps::InMemory;
use crate::games::sm::moved::{self, Moved, Word, Words};
use crate::games::sm::shop::{self, ShopReader};
use crate::games::sm::text::SunText;
use crate::games::sm::{SPECIES_MAX, VersionLayout, lists, summary};
use crate::py::{self, Log, Result};

/// The Pokédex's app, whose cursors' items are held till they settle (`CursorSources._settled`).
pub const POKEDEX: &str = lists::DEX;
pub const BOX_SEARCH: &str = lists::BOX_SEARCH;
/// The battle's app, as `apps` names it: the moment a trainer's tray is looked for from.
pub const BATTLE: &str = "N3btl10BattleProcE";
/// The PC Box's app, as `apps` names it.
pub const BOX_APP: &str = r#box::PROCESS;
/// The summary's app, its labels built before their values as the Box's are.
pub const SUMMARY_APP: &str = "N3App6Status4ProcE";
/// The party's app, as `apps` names it.
pub const PARTY_APP: &str = "N3App8PokeList4ProcE";
/// The pane a party plate's "Lv." and level hang from, hidden for an egg.
pub const PLATE_LEVEL: &str = "Visible_Egg";
/// The pane a party plate's held item hangs from, drawn as the party's menu opens.
pub const PLATE_ITEM: &str = "Null_ItemName";
/// Polls a Pokédex cursor's item must stand with no newer one before it is said.
pub const SETTLE: i64 = 3;
/// Polls a list is taken to be scrolling after its scroll changes: the poll it is seen, and
/// the next, as its rows are redrawn a poll later (Box Search's types, us_pc).
pub const SCROLL_POLLS: i64 = 2;
/// Follows of the chains (`ANCHOR_EVERY`) that must find none of the screens a battle's action
/// menu stays under (`anchors.UNDER_ACTION`) before its choice is said (`_action`): a gap between
/// two of them, up to 0.2 s, is seen by one. A battle polls its screen six or so times a second,
/// and ten polls' wait left "bag" unsaid as the Bag closed and the player moved on (us_battle_bag).
pub const OVER_FOLLOWS: i64 = 2;
/// The most pieces one Pokédex item holds: its first menu's, "Alola Pokédex 3 9", three.
pub const WHOLE_LIST: usize = 4;

/// What the cursor sources make of one screen poll.
pub struct Polled {
    /// The cursors, as each screen's source has them.
    pub cursors: CursorPoll,
    /// Whether the cursors had an item to say before a screen's own rules held any back: a chase
    /// ends with one.
    pub said: bool,
    /// The TextBoxes a source says, left out of the screen's words: a Mart's rows.
    pub unsaid: HashSet<i64>,
    /// The layout roots of the rows coming into view as Box Search's list scrolls, unsaid.
    pub scrolling: HashSet<i64>,
    /// Whether a piece is shown, where the summary's memo covers its stats and moves.
    pub shown: Option<Rc<dyn Fn(&ScreenText) -> Result<bool>>>,
    /// The top screen's layouts, as the summary turns back to its stats from its memo.
    pub back: HashSet<i64>,
    /// The PC Box's top-screen panel, its slot's details, once written whole.
    pub details: Option<Vec<ScreenText>>,
    /// What the Bag's sort says of an item carried with Y.
    pub carried: Option<String>,
    /// A cursor -> the name of the item the Bag's frame says it is on.
    pub chosen: IndexMap<i64, String>,
    /// The Bag's pocket as it turns, said before its item.
    pub title: Option<String>,
    /// The Bag's pocket's word, which the game writes again at every move: none of the screen's.
    pub pocket: Option<String>,
}

impl Polled {
    /// `Polled(cursors, said, unsaid, scrolling)`: every other field at its default.
    fn new(cursors: CursorPoll, said: bool, unsaid: HashSet<i64>, scrolling: HashSet<i64>) -> Self {
        Polled {
            cursors,
            said,
            unsaid,
            scrolling,
            shown: None,
            back: HashSet::new(),
            details: None,
            carried: None,
            chosen: IndexMap::new(),
            title: None,
            pocket: None,
        }
    }
}

/// Every screen's cursor source Sun and the Ultra games have, asked in their order.
pub struct CursorSources {
    app: Rc<dyn Fn() -> Option<String>>,
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    screen: Rc<RefCell<ScreenTextReader>>,
    cursors: Rc<RefCell<CursorReader>>,
    anchors: Option<Rc<RefCell<SunAnchors>>>,
    log: Log,
    pub shop: ShopReader,
    pub r#box: BoxReader,
    pub bag: Rc<RefCell<BagSource>>,
    /// An item picked up with Y is said as it is carried, as gen 6's is: the list's cursor
    /// stays on it as the list shifts round it, and said nothing (sun_bag).
    bag_sort: BagSort,
    pub lists: Rc<RefCell<lists::ListPlaces>>,
    pub summary_pages: summary::Pages,
    /// A cursor's move polls the screen at once and each tick after until the cursor's item is
    /// said, read every tick from what the last screen poll found (`moved`).
    moved: Moved,
    /// The name entries' `NAME_ENTRY` objects the chains and sweeps found (`_naming`).
    name_entries: Vec<i64>,
    /// The running screen's lists' places at the last screen poll (`lists`).
    places: IndexMap<i64, lists::Place>,
    /// The Pokédex's cursors' latest items and the polls each has stood (`_settled`).
    held: Held,
    /// The words of the Bag list's cursor's item last, by cursor, and whether they were cut
    /// from more; the words a battle's Bag's row last said, by cursor, as it names no item; and
    /// a battle's Bag's row that read as its last words cut short, waiting a poll for others
    /// (`_bag_items`).
    bag_words: BagKept,
    /// The layout, by its root, of each Pokédex cursor's item last said (`_settled`).
    pages: IndexMap<i64, i64>,
    /// The layout, by its root, of each cursor's item last said since the Pokédex last
    /// closed and before it opens: such a cursor is not the Pokédex's (`_settled`).
    before: IndexMap<i64, i64>,
    /// Screen polls since a list's scroll last changed.
    since_scroll: i64,
    /// Each list's cursor, by the list's view, as its items were over its rows (`_rowed`).
    row_cursors: IndexMap<i64, i64>,
    /// The words of the row each list's cursor last said (`_rowed`).
    row_said: IndexMap<i64, Vec<String>>,
    /// A Mart's list is on screen with its shop object not found yet.
    shop_wanted: bool,
    shop_asked: bool,
    /// A Mart's list's prices by the item on their row, as the last screen poll read them.
    prices: IndexMap<String, String>,
    /// The TextBoxes of a Mart's list's rows, its names and prices: the shop reader's.
    shop_rows: HashSet<i64>,
    /// The TextBoxes of a Mart's list's names, top row first. They stay put as the list
    /// scrolls, their words moving through them, so one is read afresh as Quit is reached.
    shop_names: Vec<i64>,
    /// The battle's action menu's button last said as its cursor's item, or 0 while the menu
    /// takes no input (`_action`).
    action_said: i64,
    /// Follows of the chains since one found a screen the action menu stays under.
    over_since: i64,
    plate_seen: Vec<String>,
    /// The Bag's party plate's words as last said, or none while no plate is chosen
    /// (`_plate`).
    plate_said: Vec<String>,
    confirm_seen: Vec<String>,
    /// The item confirmation's words as the last poll read them, and as last said, or none
    /// while it is not up (`_confirming`).
    confirm_said: Vec<String>,
}

impl CursorSources {
    /// `layouts`, `screen` and `cursors` are the profile's readers; `apps_running` says the
    /// process running; `anchors` the GameManager's chains, where they are followed;
    /// `summary_frame` the summary's frame while one is known (`summary.SummaryTypes.frame`);
    /// `app` the class of the app running, as the profile last learnt it; `now` reads memory as
    /// asked, never from a phase's fetch, as the Bag's frame is read (`bag`).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        screen: Rc<RefCell<ScreenTextReader>>,
        cursors: Rc<RefCell<CursorReader>>,
        text: Option<Rc<SunText>>,
        layout: VersionLayout,
        apps_running: Rc<RefCell<RunningApp>>,
        anchors: Option<Rc<RefCell<SunAnchors>>>,
        summary_frame: Rc<dyn Fn() -> Result<Option<i64>>>,
        app: Rc<dyn Fn() -> Option<String>>,
        log: Log,
        now: Option<Arc<dyn Memory>>,
    ) -> Self {
        let panes: Arc<dyn Memory> = Arc::new(InMemory::new(memory.clone()));
        // A Poké Mart's list is one layout the cursor reader reads whole; the shop's object names
        // the item under the cursor (`shop`).
        let shop = ShopReader::new(panes.clone(), names.clone(), text.clone(), layout.shop_item);
        // The PC Box's slots are icons with no words; the Box's objects say where the cursor is
        // and who is there (`box`).
        let r#box = BoxReader::new(panes.clone(), names.clone(), {
            let running = apps_running.clone();
            Rc::new(move || running.borrow().process())
        });
        // The Bag's frame names the item under its cursor and its pocket (`bag`), as gen 6's Bag
        // does, its details said once the screen names the item.
        let bag = Rc::new(RefCell::new(BagSource::new(
            panes.clone(),
            names.clone(),
            text,
            shop::ITEM_NAMES,
            {
                let running = apps_running.clone();
                Rc::new(move || running.borrow().process())
            },
            layout.bag_frame,
            layout.bag_medicine,
            {
                let anchors = anchors.clone();
                Rc::new(move || {
                    anchors
                        .as_ref()
                        .map_or(0, |anchors| anchors.borrow().bag_view.get())
                })
            },
            now.map(|now| Arc::new(InMemory::new(now)) as Arc<dyn Memory>),
        )));
        // An item picked up with Y is said as it is carried, as gen 6's is: the list's cursor
        // stays on it as the list shifts round it, and said nothing (sun_bag).
        let bag_sort = BagSort::new({
            let bag = bag.clone();
            Rc::new(move || bag.borrow().carrying())
        });
        let lists = Rc::new(RefCell::new(lists::ListPlaces::new(
            panes.clone(),
            names.clone(),
        )));
        let summary_pages = summary::Pages::new(panes.clone(), summary_frame, layout.status_page);
        // A cursor's move polls the screen at once and each tick after until the cursor's item is
        // said, read every tick from what the last screen poll found (`moved`).
        let moved = Moved::new(vec![
            {
                let (cursors, panes) = (cursors.clone(), panes.clone());
                Box::new(move || {
                    let mut words = Words::new();
                    let (shown, windows) = {
                        let cursors = cursors.borrow();
                        (cursors.cursor_panes(), cursors.windows())
                    };
                    for pane in shown.into_iter().chain(windows) {
                        let (x, y) = moved::place(panes.as_ref(), pane)?;
                        words.insert(pane, Word::Place(x, y));
                    }
                    Ok(words)
                })
            },
            {
                let bag = bag.clone();
                Box::new(move || bag.borrow().words())
            },
            {
                let lists = lists.clone();
                Box::new(move || lists.borrow().words())
            },
            {
                let (anchors, app) = (anchors.clone(), app.clone());
                Box::new(move || match &anchors {
                    Some(anchors) if app().as_deref() == Some(BATTLE) => anchors.borrow().action(),
                    _ => Ok(Words::new()),
                })
            },
            {
                let (anchors, app) = (anchors.clone(), app.clone());
                Box::new(move || match &anchors {
                    Some(anchors) if app().as_deref() == Some(BATTLE) => {
                        anchors.borrow().confirmed()
                    }
                    _ => Ok(Words::new()),
                })
            },
        ]);
        CursorSources {
            app,
            memory,
            names,
            layouts,
            screen,
            cursors,
            anchors,
            log,
            shop,
            r#box,
            bag,
            bag_sort,
            lists,
            summary_pages,
            moved,
            name_entries: Vec::new(),
            places: IndexMap::new(),
            held: Held::new(),
            bag_words: BagKept::default(),
            pages: IndexMap::new(),
            before: IndexMap::new(),
            since_scroll: SCROLL_POLLS,
            row_cursors: IndexMap::new(),
            row_said: IndexMap::new(),
            shop_wanted: false,
            shop_asked: false,
            prices: IndexMap::new(),
            shop_rows: HashSet::new(),
            shop_names: Vec::new(),
            action_said: 0,
            over_since: OVER_FOLLOWS,
            plate_seen: Vec::new(),
            plate_said: Vec::new(),
            confirm_seen: Vec::new(),
            confirm_said: Vec::new(),
        }
    }

    // -- what the profile hands over --------------------------------------------------------------

    /// Take in what a sweep or the chains found, `found` its objects of the classes named
    /// (`Found.of`; Python is handed the bound method).
    pub fn track(&mut self, found: &Found, adding: bool) {
        self.shop
            .track(found.of(&[shop::CLASS, shop::FRAME]), adding);
        let boxed: Vec<i64> = r#box::CLASSES
            .iter()
            .flat_map(|&name| found.of(&[name]))
            .collect();
        self.r#box.track(boxed, adding);
        self.lists.borrow_mut().track(found.of(&[lists::LIST_VIEW]));
        let entries = found.of(&[NAME_ENTRY]);
        if adding {
            let fresh: Vec<i64> = entries
                .into_iter()
                .filter(|at| !self.name_entries.contains(at))
                .collect();
            self.name_entries.extend(fresh);
        } else {
            self.name_entries = entries;
        }
    }

    /// Another app has started: the lists it had are its own.
    pub fn started(&mut self) {
        self.lists.borrow_mut().forget();
    }

    /// The GameManager's chains were followed: count the follows since one found a screen
    /// the action menu stays under.
    pub fn followed(&mut self) {
        if let Some(anchors) = &self.anchors {
            self.over_since = if anchors.borrow().over_action.get() {
                0
            } else {
                self.over_since + 1
            };
        }
    }

    /// Whether the shop's object behind a Mart's list is wanted from a sweep, asked once a
    /// list.
    pub fn sweep_wanted(&mut self) -> bool {
        if self.shop_wanted && !self.shop_asked {
            self.shop_asked = true;
            return true;
        }
        if !self.shop_wanted {
            self.shop_asked = false;
        }
        false
    }

    // -- every tick ------------------------------------------------------------------------------

    /// The Mart's item under its cursor, with its price, or the PC Box's slot, each said by
    /// its own reader.
    pub fn items(&mut self) -> Result<Option<Focus>> {
        let (shop_names, screen) = (&self.shop_names, &self.screen);
        let shop_item = self.shop.poll(|row| _shop_row(shop_names, screen, row))?;
        let mut item = match &shop_item {
            Some(item) => Some(item.clone()),
            None => self.r#box.poll()?,
        };
        if let Some(shop_item) = shop_item
            && let Some(price) = self
                .prices
                .get(&shop_item.label)
                .filter(|price| !price.is_empty())
        {
            // As ORAS says a Mart's row, "Potion $200": the price is on the item's row.
            item = Some(Focus {
                label: format!("{} {price}", shop_item.label),
                ..shop_item
            });
        }
        Ok(item)
    }

    /// Whether a cursor read the tick before has moved (`moved.Moved`).
    pub fn moved(&mut self) -> Result<bool> {
        self.moved.moved()
    }

    /// Whether a cursor the last move was read on is still on screen.
    pub fn chasing(&self) -> bool {
        self.moved.chasing()
    }

    // -- every screen poll -----------------------------------------------------------------------

    /// What the sources make of one screen poll's cursors and words. `chased` is whether a
    /// chase polls it (`moved`), which the polls a wait counts are not; `steady` whether the
    /// layouts drawn are the poll before's; `words` whether the screen's words are read, as
    /// they are not while the language choice is up.
    pub fn poll(
        &mut self,
        screen: &ScreenPoll,
        cursors: CursorPoll,
        chased: bool,
        steady: bool,
        words: bool,
    ) -> Result<Polled> {
        let mut on_screen = screen.on_screen.clone();
        let app = (self.app)();
        let mut cursors = cursors;
        if app.as_deref() == Some(BATTLE) {
            cursors = self._action(cursors)?;
            cursors = self._confirming(cursors, &on_screen)?;
        }
        // A chase ends with an item to say, whatever a screen's own rules then hold of it.
        let said = !cursors.items.is_empty();
        let naming = self._naming()?;
        if naming {
            for item in &mut cursors.items {
                item.key = true;
            }
        }
        if self.shop.reads() {
            // A Mart's list: the shop's reader says the item under the cursor, which only a sweep
            // finds as the list opens; the cursor over the list would read its rows whole.
            let mut names: Vec<ScreenText> = Vec::new();
            for piece in &on_screen {
                if self.layouts.name(piece.r#box)?.starts_with(shop::LIST_PANE) {
                    names.push(piece.clone());
                }
            }
            let mut prices: Vec<ScreenText> = Vec::new();
            for piece in &on_screen {
                if self
                    .layouts
                    .name(piece.r#box)?
                    .starts_with(shop::PRICE_PANE)
                {
                    prices.push(piece.clone());
                }
            }
            self.prices = shop::priced(&names, &prices);
            self.shop_names = py::sorted_by_lt(names.iter().collect(), |a, b| -a.row < -b.row)
                .into_iter()
                .map(|piece| piece.r#box)
                .collect();
            let rows: HashSet<i64> = names.iter().chain(&prices).map(|p| p.r#box).collect();
            self.shop_rows = rows.clone();
            if !rows.is_empty() {
                // The rows are the shop reader's; the money, the count in the bag and the
                // description are the screen's, said as they change, as ORAS's are. The cursor
                // over the list stood over all of it, and none was said (spike 318, Route 1's
                // Mart).
                cursors = cursors_off(cursors, |piece| rows.contains(&piece.r#box));
            }
            self.shop_wanted = !rows.is_empty() && self.shop.showing().is_none();
        }
        let places = if matches!(app.as_deref(), Some(POKEDEX | BOX_SEARCH)) {
            self.lists.borrow_mut().places()?
        } else {
            IndexMap::new()
        };
        // A list scrolled since the last poll, by its own view: another list come or gone is
        // no scroll, as Box Search's choices come with a condition and go back to it.
        let scrolled = places.iter().any(|(view, &(_row, scroll))| {
            scroll.fract() != 0.0
                || self
                    .places
                    .get(view)
                    .is_some_and(|&(_row, before)| scroll != before)
        });
        if places != self.places {
            self.places = places.clone();
            (self.log)(&format!("lists: {}", lists::places_repr(&places)));
        }
        if app.as_deref() == Some(POKEDEX) && !naming {
            // The list's place names its entry, its number the rows scrolled and the cursor's row
            // past the first (`lists`), while its scroll stands on a row. A nickname's keys,
            // typed as the Pokédex registers the Pokémon, are no entry: they waited its three
            // polls, and a key passed quickly, "q", went unsaid (us_getting_starter).
            let entry = match places.values().next() {
                Some(&(row, scroll)) if scroll.fract() == 0.0 => Some(row + py::int(scroll)? + 1),
                _ => None,
            };
            // A cursor over more pieces than an item holds is over the list at once, the rows'
            // numbers among them, which the row cursor says, or over an entry's page, one number
            // on it, which it would keep from being said as a screen ("rootpane").
            let items = std::mem::take(&mut cursors.items);
            cursors.items = settled(
                &mut self.held,
                &mut self.pages,
                &self.before,
                items,
                entry,
                steady && places.is_empty(),
                chased,
            )?;
            cursors.under.retain(|under| {
                under.len() <= WHOLE_LIST
                    || under.iter().filter(|p| py::isdigit(&p.text)).count() > 1
            });
        } else {
            if app.as_deref() != Some(POKEDEX) {
                if !self.held.is_empty() || !self.pages.is_empty() {
                    self.before.clear();
                }
                for item in &cursors.items {
                    if let Some(first) = item.pieces.first() {
                        self.before.insert(item.cursor, first.root);
                    }
                }
            }
            self.held.clear();
            self.pages.clear();
        }
        if app.as_deref() == Some(BOX_SEARCH) {
            cursors = rowed(
                &mut self.row_cursors,
                &mut self.row_said,
                &mut *self.lists.borrow_mut(),
                &self.layouts,
                cursors,
                &places,
                &on_screen,
            )?;
        } else {
            self.row_cursors.clear();
            self.row_said.clear();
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
            if app.as_deref() == Some(BOX_SEARCH) && self.since_scroll < SCROLL_POLLS {
                cursors
                    .under
                    .iter()
                    .flat_map(|under| under.iter().map(|piece| piece.root))
                    .collect()
            } else {
                HashSet::new()
            };
        if !words {
            return Ok(Polled::new(
                cursors,
                said,
                self.shop_rows.clone(),
                scrolling,
            ));
        }
        // The summary turned back to its stats, from the memo drawn over them, says them as a
        // page turned to: nothing else left the top screen, and they came back unsaid. Read
        // as words come on screen are, labels with their values and the stats as one line.
        self.summary_pages
            .poll(app.as_deref() == Some(SUMMARY_APP))?;
        // Under the memo the stats page stays drawn, its layouts its own view's, and the
        // bottom screen's moves and Ability under a card, none of them shown and not heard as
        // another Pokémon is turned to: its stats and moves were said with its memo (us_pc).
        let memo = self.summary_pages.memo();
        let mut covered: HashSet<i64> = HashSet::new();
        if memo && let Some(anchors) = &self.anchors {
            let works = self.layouts.works();
            covered = anchors
                .borrow()
                .stats_works
                .borrow()
                .iter()
                .filter_map(|w| works.get(w).copied())
                .collect();
        }
        let card = if !memo {
            None
        } else {
            let bottom: Vec<ScreenText> = on_screen.iter().filter(|p| !p.top).cloned().collect();
            self._move_card(&bottom)?
        };
        // The move panel, shown as the moves page's cursor is on a move, is drawn over the stats
        // page's ID No., Exp. Points and To Next Lv., left drawn under it: read with them, its
        // rows came in among theirs, "ID No. Category Physical 905706" (us_party).
        let mut under: HashSet<i64> = HashSet::new();
        if app.as_deref() == Some(SUMMARY_APP) {
            let mut described = false;
            for p in &on_screen {
                if self.layouts.pane_name(p.r#box)? == summary::DESCRIPTION {
                    described = true;
                    break;
                }
            }
            if described {
                for p in &on_screen {
                    if self.layouts.pane_name(p.parent)? == summary::UNDER_MOVE_PANEL {
                        under.insert(p.r#box);
                    }
                }
            }
        } else if app.as_deref() == Some(PARTY_APP) {
            // The chosen plate's held item, drawn as the party's menu opens, below its question,
            // was said after it, "What would you like to do with Puka? Magnet" (heard in play,
            // sun_bag): it is the menu's Held Item that tells it.
            let mut names: HashMap<i64, IndexMap<i64, String>> = HashMap::new();
            for p in &on_screen {
                names
                    .entry(p.root)
                    .or_insert_with(|| self.layouts.named(p.root));
            }
            under = on_screen
                .iter()
                .filter(|p| names[&p.root].get(&p.parent).map(String::as_str) == Some(PLATE_ITEM))
                .map(|p| p.r#box)
                .collect();
        }
        let mut shown: Option<Rc<dyn Fn(&ScreenText) -> Result<bool>>> = None;
        if !covered.is_empty() || card.is_some() || !under.is_empty() {
            let layouts = self.layouts.clone();
            let uncovered = move |piece: &ScreenText| -> Result<bool> {
                Ok(!covered.contains(&piece.root)
                    && !under.contains(&piece.r#box)
                    && match card {
                        None => true,
                        Some(card) => !hangs_from(&layouts, piece.r#box, card)?,
                    })
            };
            let mut kept: Vec<ScreenText> = Vec::new();
            for p in on_screen {
                if uncovered(&p)? {
                    kept.push(p);
                }
            }
            on_screen = kept;
            shown = Some(Rc::new(uncovered));
        }
        let back: HashSet<i64> = screen
            .on_screen
            .iter()
            .filter(|p| p.top && self.summary_pages.back())
            .map(|p| p.root)
            .collect();
        let mut details = None;
        if app.as_deref() == Some(BOX_APP) {
            // The top screen is the panel alone, the slot's details, said once written whole
            // (`box.BoxReader.details`).
            let panel: Vec<ScreenText> = on_screen.iter().filter(|p| p.top).cloned().collect();
            let words: Vec<String> = panel.iter().map(|p| p.text.clone()).collect();
            if self.r#box.details(&words) {
                details = Some(panel);
            }
        }
        let (chosen, title) = self.bag.borrow_mut().poll(&cursors)?;
        let (carried, polled) = self.bag_sort.poll(cursors, &screen.on_screen)?;
        let mut cursors = polled;
        // An empty pocket's word is drawn in its list's layout, no cursor over it, and was
        // never said: "Battle Items" alone (us_battle_bag). Its list is no menu while empty
        // and no cursor is over it: as Kukui's Bag opened its pocket read empty a poll, the
        // cursor already on Potion, and the plate's "Lv.7" was said
        // (sun_kukui_catching_tutorial).
        let over: HashSet<i64> = cursors
            .under
            .iter()
            .flat_map(|under| under.iter().map(|piece| piece.root))
            .collect();
        // The Bag list's rows are its cursor's (`bag.BagSource.lists`).
        let (empty, listed): (Vec<i64>, Vec<ScreenText>) = {
            let bag = self.bag.borrow();
            (
                bag.empty
                    .iter()
                    .copied()
                    .filter(|root| !over.contains(root))
                    .collect(),
                cursors
                    .under
                    .iter()
                    .flatten()
                    .filter(|piece| bag.lists.contains(&piece.root))
                    .cloned()
                    .collect(),
            )
        };
        for root in empty {
            cursors.lists.insert(root, HashSet::new());
        }
        if !listed.is_empty() {
            let rows = self
                .cursors
                .borrow()
                .rows_like(&listed, &screen.on_screen)?;
            cursors.rows.extend(rows);
        }
        let items = std::mem::take(&mut cursors.items);
        let rows = {
            let bag = self.bag.borrow();
            if bag.battle {
                bag.lists.clone()
            } else {
                HashSet::new()
            }
        };
        cursors.items = bag_items(&mut self.bag_words, items, &chosen, &rows);
        let cursors = self._plate(cursors, &screen.on_screen)?;
        let pocket = self.bag.borrow().pocket.clone();
        Ok(Polled {
            shown,
            back,
            details,
            carried,
            chosen,
            title,
            pocket,
            ..Polled::new(cursors, said, self.shop_rows.clone(), scrolling)
        })
    }

    // -- the sources -----------------------------------------------------------------------------

    /// Whether a name entry is up: one of the `NAME_ENTRY` objects found is still one.
    fn _naming(&self) -> Result<bool> {
        for &at in &self.name_entries {
            if self.names.of_object(at)?.as_deref() == Some(NAME_ENTRY) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The cursors with the battle's action menu's chosen button as its cursor's item, from
    /// the menu's own choice while it takes input (`SunAnchors.chosen_action`), said by its
    /// button's name, `Btn_Fight` "fight", as Sun's cursor pane says it; and with no other cursor
    /// over the menu's layout. Ultra Sun's cursor is hidden, and a pane shown alone over the
    /// Pokémon's own button was taken for one: "Dart Lv.5 23/23" (us_meeting_hau).
    fn _action(&mut self, cursors: CursorPoll) -> Result<CursorPoll> {
        // The menu keeps its state, taking input, with BAG chosen all the while the Bag is up,
        // and its button drawn a moment as the item's confirmation opened said "bag" again
        // (us_battle_bag). So with POKÉMON chosen under the party list, and the menu alone on
        // the view list for up to 0.2 s as one of the party's screens gave way to the next:
        // "pokémon" was said between the list, a Pokémon's Switch and Restore, and the Bag
        // Restore opens (us_battle_bag, filed again with six Pokémon).
        let chosen = match &self.anchors {
            Some(anchors) if self.over_since >= OVER_FOLLOWS => anchors.borrow().chosen_action()?,
            _ => None,
        };
        let placement = match chosen {
            None => None,
            Some((_view, pane)) => self.layouts.placement(pane)?,
        };
        let (Some((view, pane)), Some(placement)) = (chosen, placement) else {
            self.action_said = 0;
            return Ok(cursors);
        };
        if !placement.shown {
            self.action_said = 0;
            return Ok(cursors);
        }
        let mut cursors = cursors_off(cursors, |piece| piece.root == placement.root);
        let words = pane_words(&self.layouts.pane_name(pane)?);
        let Some(words) = words else {
            return Ok(cursors);
        };
        if pane == self.action_said {
            return Ok(cursors);
        }
        let opened = self.action_said == 0;
        self.action_said = pane;
        let item = CursorItem::new(
            view,
            vec![ScreenText {
                top: placement.top,
                root: placement.root,
                parent: pane,
                ..ScreenText::new(pane, words, false)
            }],
            opened,
        );
        cursors.items.push(item);
        Ok(cursors)
    }

    /// The cursors with the battle's item confirmation's item as an item of its own: its
    /// name, count and description, "Great Ball 1 A good, high-performance Poké Ball…", as it
    /// opens and as left and right turn to the pocket's other items, its pocket's name left to
    /// the Bag's title. Left to Use, a menu's cursor that never moves, they were never said, and
    /// twenty seconds of turning between Poké Ball and Great Ball went silent; read as the
    /// screen's changes, they came apart, "1", the description, "12", and "Poké Balls", the
    /// name of 12 Poké Balls, was taken for the pocket's (us_battle_bag). The game writes them
    /// in one frame, and a poll read them half written once in a hundred, the new count beside
    /// the old name: said once they read the same two polls running.
    fn _confirming(&mut self, cursors: CursorPoll, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let view = match &self.anchors {
            None => 0,
            Some(anchors) => anchors.borrow().confirm_view.get(),
        };
        let data = if view != 0 {
            self.memory.read(view + CONFIRM_TEXTS, 4 * CONFIRM_BOXES)?
        } else {
            Vec::new()
        };
        let boxes: Vec<i64> = (0..data.len() as i64 / 4)
            .map(|index| u32(&data, 4 * index))
            .collect::<Result<_>>()?;
        let placement = if !boxes.is_empty() && boxes[0] != 0 {
            self.layouts.placement(boxes[0])?
        } else {
            None
        };
        let Some(placement) = placement else {
            self.confirm_seen.clear();
            self.confirm_said.clear();
            return Ok(cursors);
        };
        let shown: HashMap<i64, &ScreenText> =
            on_screen.iter().map(|piece| (piece.r#box, piece)).collect();
        // The name, then the count, then the description.
        let pieces: Vec<ScreenText> = [boxes[1], boxes[2], boxes[3]]
            .iter()
            .filter_map(|r#box| shown.get(r#box).map(|&piece| piece.clone()))
            .collect();
        let words: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
        let mut cursors = cursors;
        cursors
            .lists
            .insert(placement.root, boxes.iter().copied().collect());
        let held = words == self.confirm_seen;
        self.confirm_seen = words.clone();
        if pieces.is_empty() || !held || words == self.confirm_said {
            return Ok(cursors);
        }
        let opened = self.confirm_said.is_empty();
        self.confirm_said = words;
        cursors.items.push(CursorItem::new(view, pieces, opened));
        Ok(cursors)
    }

    /// The cursors with the Bag's party plate under its cursor as an item of its own while
    /// the Bag asks which Pokémon (`bag.BagSource.plate`): its words, "Nyah Lv. 8 1/25", once the
    /// plate shows its Pokémon's name, as the plate chosen opens to; a plate still closing
    /// showed the last one's. Said as it changes, once its words read the same two polls
    /// running: the plate opening was caught half written, "Puka5 l" (us_bag).
    fn _plate(&mut self, cursors: CursorPoll, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let found = self.bag.borrow().plate()?;
        let held = match found {
            None => None,
            Some((_plates, _number, param)) => {
                pokemon::read(&*self.memory, &self.names, param, SPECIES_MAX)?
            }
        };
        let (Some((plates, number, _param)), Some(held)) = (found, held) else {
            self.plate_said.clear();
            self.plate_seen.clear();
            return Ok(cursors);
        };
        let pane = format!("{}{number:02}", bag::PLATE_PANE);
        let mut under: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            if self._under(piece.r#box, &pane)? {
                under.push(piece.clone());
            }
        }
        let pieces = by_rows(under);
        let words: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
        let steady = words == self.plate_seen;
        self.plate_seen = words.clone();
        if !steady || !words.contains(&held.nickname) || words == self.plate_said {
            return Ok(cursors);
        }
        let opened = self.plate_said.is_empty();
        self.plate_said = words;
        let mut cursors = cursors;
        cursors.items.push(CursorItem::new(plates, pieces, opened));
        Ok(cursors)
    }

    /// Does the TextBox hang from a pane of this name, at any depth?
    fn _under(&self, r#box: i64, name: &str) -> Result<bool> {
        let mut at = r#box;
        for _ in 0..MAX_DEPTH {
            at = u32(&self.layouts.pane(at)?, common_lyt::PARENT)?;
            if at == 0 {
                return Ok(false);
            }
            if self.layouts.pane_name(at)? == name {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The pane the summary's move rows (`summary.MOVE_ROW`) and its Ability hang from, which
    /// the memo page covers with a card, its panes as shown as ever (us_pc), or None.
    fn _move_card(&self, pieces: &[ScreenText]) -> Result<Option<i64>> {
        for piece in pieces {
            let mut at = piece.r#box;
            for _ in 0..MAX_DEPTH {
                let parent = u32(&self.layouts.pane(at)?, common_lyt::PARENT)?;
                if parent == 0 {
                    break;
                }
                let name = self.layouts.pane_name(at)?;
                if summary::MOVE_ROW.iter().any(|row| name.starts_with(row)) {
                    return Ok(Some(parent));
                }
                at = parent;
            }
        }
        Ok(None)
    }
}

/// `CursorSources._shop_row`, a function of the fields it reads, as the shop's reader holding
/// the sources' `shop` asks it.
///
/// The word on a Mart's list's row now: read afresh, as the list scrolls onto Quit.
fn _shop_row(shop_names: &[i64], screen: &RefCell<ScreenTextReader>, row: i64) -> Result<String> {
    if row < shop_names.len() as i64 {
        screen.borrow().text_of(shop_names[row as usize])
    } else {
        Ok(String::new())
    }
}

/// `CursorSources._pane_y`, a function of the layouts, as the lists holding them ask it.
///
/// Where a pane stands up and down in its layout, as a list finds its rows: its own place
/// and its parents' but the root's, added up (`lists.ListPlaces.row_pane`).
fn _pane_y(layouts: &Layouts, pane: i64) -> Result<Option<f64>> {
    let (mut total, mut at) = (0.0, pane);
    for _ in 0..MAX_DEPTH {
        let head = layouts.pane(at)?;
        let parent = u32(&head, common_lyt::PARENT)?;
        if parent == 0 {
            return Ok(Some(total));
        }
        total += f32(&head, lists::PANE_Y)?;
        at = parent;
    }
    Ok(None)
}

/// `CursorSources._hangs_from`, a function of the layouts, which `Polled.shown` asks after the
/// poll.
///
/// Does the TextBox hang from the pane, at any depth?
fn hangs_from(layouts: &Layouts, r#box: i64, pane: i64) -> Result<bool> {
    let mut at = r#box;
    for _ in 0..MAX_DEPTH {
        if at == pane {
            return Ok(true);
        }
        at = u32(&layouts.pane(at)?, common_lyt::PARENT)?;
        if at == 0 {
            return Ok(false);
        }
    }
    Ok(false)
}

/// What `rowed` asks of the lists (`lists.ListPlaces`): a trait, so a test gives lists of its
/// own, as Python's casts one in.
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

impl RowLists for lists::ListPlaces {
    fn row_pane(
        &mut self,
        view: i64,
        row: i64,
        y_of: &dyn Fn(i64) -> Result<Option<f64>>,
    ) -> Result<Option<i64>> {
        lists::ListPlaces::row_pane(self, view, row, y_of)
    }

    fn panes(&self, view: i64) -> Vec<i64> {
        lists::ListPlaces::panes(self, view)
    }
}

/// `CursorSources._rowed`, a function of what it keeps, its lists and its layouts, which its test
/// reaches without the sources: `row_cursors` and `row_said` are its `_row_cursors` and
/// `_row_said`.
///
/// The cursors, each over a list said by the row the list itself shows under it
/// (`lists.ListPlaces.row_pane`), once: a row passing under a cursor that does not move is
/// said as the cursor's move, and a row the cursor seems over that is not the list's, put
/// right. Box Search's types scrolled under a cursor that stood over "Poison" and then over
/// "Psychic" while the list went from Ground to Fire, its top screen naming each (us_pc).
pub fn rowed(
    row_cursors: &mut IndexMap<i64, i64>,
    row_said: &mut IndexMap<i64, Vec<String>>,
    lists: &mut dyn RowLists,
    layouts: &Layouts,
    cursors: CursorPoll,
    places: &IndexMap<i64, lists::Place>,
    on_screen: &[ScreenText],
) -> Result<CursorPoll> {
    let mut items = cursors.items.clone();
    for (&view, &(row, _scroll)) in places {
        let pane = lists.row_pane(view, row, &|pane| _pane_y(layouts, pane))?;
        let table = lists.panes(view);
        // An item another list's rows were taken from may have no pieces left: Box Search
        // showed two lists as a condition's choices opened, and the second failed on it (us_pc).
        let mut over: Vec<CursorItem> = Vec::new();
        for item in &items {
            if item.pieces.is_empty() {
                continue;
            }
            for &each in &table {
                if hangs_from(layouts, item.pieces[0].r#box, each)? {
                    over.push(item.clone());
                    break;
                }
            }
        }
        for item in &over {
            row_cursors.insert(view, item.cursor);
        }
        let cursor = row_cursors.get(&view).copied();
        let mut hanging: Vec<ScreenText> = Vec::new();
        if let Some(pane) = pane {
            for piece in on_screen {
                if hangs_from(layouts, piece.r#box, pane)? {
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
            let closing: Vec<i64> = row_cursors
                .keys()
                .copied()
                .filter(|&other| other != view)
                .flat_map(|other| lists.panes(other))
                .collect();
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
                        if hangs_from(layouts, piece.r#box, pane)? {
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
            row_said.insert(view, words);
            continue;
        }
        // Its moves are its rows': mid-slide, no row stands under it, and the cursor's own
        // item is no row's.
        items.retain(|item| item.cursor != cursor || item.opened);
        if !pieces.is_empty() && row_said.get(&view) != Some(&words) {
            items.push(CursorItem::new(cursor, pieces, false));
            row_said.insert(view, words);
        }
    }
    Ok(CursorPoll { items, ..cursors })
}

/// A cursor -> its latest item and the polls it has stood.
pub type Held = IndexMap<i64, (CursorItem, i64)>;

/// `CursorSources._settled`, a function of what it keeps, which its test reaches without the
/// sources.
///
/// The Pokédex's cursor items once each has stood `SETTLE` polls with no newer one: as its list
/// scrolls under a cursor that stays put, the rows are redrawn a frame or two late, and a press
/// said "012" and then "????? 012", "?????021" and then "????? 020" (spike 317). An item over more
/// than `WHOLE_LIST` pieces is the list read at once and is dropped. One whose number is the
/// `entry` the list's own place names is ready at once, on the poll that sees the list move:
/// waiting for the place to hold still a poll as well was heard as lag, and said nothing while a
/// direction was held (us_pokedex). On a screen `steady`, no list on it and the same layouts drawn
/// as the poll before, an item on the page its cursor's last was said on is ready once it has
/// stood a poll: the first menu and the Habitat page's islands waited three, said 0.5 s after the
/// X menu's would have been (sun_pokedex). A page coming or going waits them still: the cursor
/// passes over its words as it slides, "There is no QR Code ..." again as it closed, "Pikipek010"
/// (us_pokedex). `chased` is whether a chase polls the screen now.
///
/// A cursor said over the same layout before the Pokédex opened is not the Pokédex's, and is
/// said at once: the X menu comes back as the Pokédex closes, the Pokédex still the app
/// running, and its "POKÉDEX" was held, and lost to a move within those polls in one
/// recording of sun_getting_starter in three.
///
/// Python's `entry` defaults to None, `steady` and `chased` to False; `pages` is its `_pages`, the
/// layout, by its root, of each Pokédex cursor's item last said, and `before` its `_before`.
pub fn settled(
    held: &mut Held,
    pages: &mut IndexMap<i64, i64>,
    before: &IndexMap<i64, i64>,
    items: Vec<CursorItem>,
    entry: Option<i64>,
    steady: bool,
    chased: bool,
) -> Result<Vec<CursorItem>> {
    let back: Vec<CursorItem> = items
        .iter()
        .filter(|item| {
            !item.pieces.is_empty() && before.get(&item.cursor) == Some(&item.pieces[0].root)
        })
        .cloned()
        .collect();
    let new: HashSet<i64> = items.iter().map(|item| item.cursor).collect();
    for item in items {
        if item.pieces.len() <= WHOLE_LIST && !back.contains(&item) {
            held.insert(item.cursor, (counted(item)?, 0));
        }
    }
    let number = entry.map(|entry| format!("{entry:03}"));
    let ready: IndexMap<i64, CursorItem> = held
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
                    && pages.get(*cursor) == Some(&item.pieces[0].root))
        })
        .map(|(&cursor, (item, _polls))| (cursor, item.clone()))
        .collect();
    for (&cursor, item) in &ready {
        if let Some(first) = item.pieces.first() {
            pages.insert(cursor, first.root);
        }
    }
    // A chase polls each tick until an item comes: the item it stops on has stood its first
    // poll, and one held from before has stood none, so is not said mid-move as settled.
    *held = std::mem::take(held)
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

/// A Bag cursor -> the words of its item last, whether they were cut from more, and the name of
/// the item the frame had chosen.
pub type BagWords = IndexMap<i64, (Vec<String>, bool, String)>;

/// What `bag_items` keeps between polls: `CursorSources`'s `_bag_words`, `_bag_rows` and
/// `_bag_torn`.
#[derive(Default)]
pub struct BagKept {
    /// The words of the Bag list's cursor's item last, by cursor, and whether they were cut
    /// from more.
    pub words: BagWords,
    /// The words a battle's Bag's row last said, by cursor: it names no item.
    pub rows: IndexMap<i64, Vec<String>>,
    /// A battle's Bag's row that read as its last words cut short, waiting a poll for others.
    pub torn: IndexMap<i64, CursorItem>,
}

/// `CursorSources._bag_items`, a function of what it keeps, which its test reaches without the
/// sources.
///
/// The Bag list's cursor's items as its frame names them. A pocket turning slides the list under
/// the cursor, over the last pocket's item and the new one's at once for a poll, "Poké Ball, Work
/// Up", "Oran Berry, Work Up" (us_party): an item is the words naming the item the frame has
/// chosen, or, none naming it, the words not naming the one it had chosen before: a TM is chosen
/// by its number, "TM01", and its row says its move, "Work Up". The words the cursor last had,
/// either item cut so, are no move: the frame a poll behind the slide, or the slide ending on
/// them. An item carried with Y is said again as it moves, its words the same (us_bag). A row
/// caught as the game writes it, the chosen item's name cut short, "Poké B" (us_pokemart's Sell),
/// or the last one's, "Paraly" for Paralyze Heal as the Free Space came to Potion (us_bag), waits
/// a poll for its words. And words that change to name another item than the one the frame still
/// has chosen are the frame's item: as an item carried with Y was dropped, the row under the
/// cursor said "Potion" for most of a second, the frame on Awakening, the item dropped and the
/// next key's step up from it (sun_bag, 103.33 s). So a drop says the item dropped, which gen 6's
/// says nothing of (`common.bag_sort`): its row is said as no other's would be.
///
/// A battle's Bag names no item, and `rows` are its list's layouts. A row caught as the game
/// writes it there is the words its cursor last had, cut to the new row's length: "Super Pot" as
/// the pocket turned with the cursor on its fourth row, Super Potion, to a pocket whose fourth is
/// Awakening, nine letters, and "Antidote" the poll after (sun_battle_and_z_moves). Such a row
/// waits a poll, and is said then where no other words have come for its cursor: nothing tells
/// it from a name that is all there.
///
/// Python's `rows` defaults to none.
pub fn bag_items(
    kept: &mut BagKept,
    items: Vec<CursorItem>,
    chosen: &IndexMap<i64, String>,
    rows: &HashSet<i64>,
) -> Vec<CursorItem> {
    let waiting = std::mem::take(&mut kept.torn);
    let moved: HashSet<i64> = items.iter().map(|item| item.cursor).collect();
    let mut out: Vec<CursorItem> = Vec::new();
    for (cursor, item) in &waiting {
        if !moved.contains(cursor) {
            kept.rows.insert(
                *cursor,
                item.pieces.iter().map(|piece| piece.text.clone()).collect(),
            );
            out.push(item.clone());
        }
    }
    let bag_words = &mut kept.words;
    for item in items {
        let Some(name) = chosen.get(&item.cursor) else {
            bag_words.shift_remove(&item.cursor);
            if item.pieces.iter().any(|piece| rows.contains(&piece.root)) {
                let words: Vec<String> =
                    item.pieces.iter().map(|piece| piece.text.clone()).collect();
                let torn = !waiting.contains_key(&item.cursor)
                    && words.iter().any(|text| {
                        kept.rows.get(&item.cursor).is_some_and(|last| {
                            last.iter().any(|was| {
                                !text.is_empty() && text != was && was.starts_with(text.as_str())
                            })
                        })
                    });
                if torn {
                    kept.torn.insert(item.cursor, item);
                    continue;
                }
                kept.rows.insert(item.cursor, words);
            }
            out.push(item);
            continue;
        };
        let (last, last_cut, left) =
            bag_words
                .get(&item.cursor)
                .cloned()
                .unwrap_or((Vec::new(), false, name.clone()));
        if item.pieces.iter().any(|piece| {
            !piece.text.is_empty()
                && piece.text != *name
                && (name.starts_with(&piece.text) || left.starts_with(&piece.text))
        }) {
            continue;
        }
        // An item with no pieces, which Python's `item.pieces[0]` would fail on, is left as it is.
        let item = match item.pieces.first() {
            Some(first)
                if bag_words.contains_key(&item.cursor)
                    && *name == left
                    && !item
                        .pieces
                        .iter()
                        .any(|piece| piece.text.contains(name.as_str()))
                    && !item.pieces.iter().map(|piece| &piece.text).eq(last.iter()) =>
            {
                CursorItem {
                    pieces: vec![ScreenText {
                        text: name.clone(),
                        ..first.clone()
                    }],
                    ..item
                }
            }
            _ => item,
        };
        let named = naming(&item, name, &left);
        let words: Vec<String> = named
            .pieces
            .iter()
            .map(|piece| piece.text.clone())
            .collect();
        let cut = named.pieces != item.pieces;
        let cursor = item.cursor;
        if named.opened || words != last || !(cut || last_cut) {
            out.push(named);
        }
        bag_words.insert(cursor, (words, cut, name.clone()));
    }
    out
}

/// The cursors' poll less every item and stand over a piece another reader says.
pub fn cursors_off(mut cursors: CursorPoll, whose: impl Fn(&ScreenText) -> bool) -> CursorPoll {
    cursors.items.retain(|item| !item.pieces.iter().any(&whose));
    cursors.under.retain(|under| !under.iter().any(&whose));
    cursors
}

/// The item's pieces naming `name`, where any do; else those not naming `left`, where any do
/// not; else the item as it is.
fn naming(item: &CursorItem, name: &str, left: &str) -> CursorItem {
    let mut pieces: Vec<ScreenText> = item
        .pieces
        .iter()
        .filter(|piece| piece.text.contains(name))
        .cloned()
        .collect();
    if pieces.is_empty() {
        pieces = item
            .pieces
            .iter()
            .filter(|piece| !piece.text.contains(left))
            .cloned()
            .collect();
    }
    if pieces.is_empty() {
        item.clone()
    } else {
        CursorItem {
            pieces,
            ..item.clone()
        }
    }
}

/// A Pokédex's item with its two counts said as caught and seen: "Alola Pokédex 3 9" has a
/// Poké Ball before the 3 and a mark before the 9, which no words name.
fn counted(item: CursorItem) -> Result<CursorItem> {
    if item.pieces.len() != 3
        || !item.pieces[1..]
            .iter()
            .all(|piece| py::isdigit(&piece.text))
    {
        return Ok(item);
    }
    let (caught, seen) = (&item.pieces[1], &item.pieces[2]);
    let pieces = vec![
        item.pieces[0].clone(),
        ScreenText {
            text: own("dex-caught", &[("count", &py::int_base10(&caught.text)?)]),
            ..caught.clone()
        },
        ScreenText {
            text: own("dex-seen", &[("count", &py::int_base10(&seen.text)?)]),
            ..seen.clone()
        },
    ];
    Ok(CursorItem { pieces, ..item })
}
