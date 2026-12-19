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
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::discovery::Found;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::announce::Focus;
use crate::games::common::bag_sort::BagSort;
use crate::games::common::cursors::reader::CursorReader;
use crate::games::common::cursors::shared::{CursorPoll, cursors_off};
use crate::games::common::layout::Layouts;
use crate::games::common::screen::{ScreenPoll, ScreenText, ScreenTextReader};
use crate::games::common::slots::Mode;
use crate::games::sm::VersionLayout;
use crate::games::sm::anchors::{NAME_ENTRY, SunAnchors};
use crate::games::sm::apps::{self, RunningApp};
use crate::games::sm::heaps::InMemory;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::bag::{self, BagSource};
use crate::games::sm::screens::r#box::{self, BoxReader};
use crate::games::sm::screens::moved::{self, Moved, Word, Words};
use crate::games::sm::screens::shop::{self, ShopReader};
use crate::games::sm::screens::{battle, lists, party, summary};
use crate::py::{Log, Result};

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
    pub box_tab: Option<String>,
    /// The PC Box's mode, as Start and Select change it (`slots.Mode`).
    pub box_mode: Option<String>,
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
            box_tab: None,
            box_mode: None,
            chosen: IndexMap::new(),
            title: None,
            pocket: None,
        }
    }
}

/// Every screen's cursor source Sun and the Ultra games have, asked in their order.
pub struct CursorSources {
    app: Rc<dyn Fn() -> Option<String>>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    screen: Rc<RefCell<ScreenTextReader>>,
    cursors: Rc<RefCell<CursorReader>>,
    anchors: Option<Rc<RefCell<SunAnchors>>>,
    pub shop: ShopReader,
    pub r#box: BoxReader,
    box_mode: Mode,
    pub bag: Rc<RefCell<BagSource>>,
    /// An item picked up with Y is said as it is carried, as gen 6's is: the list's cursor
    /// stays on it as the list shifts round it, and said nothing (sun_bag).
    bag_sort: BagSort,
    bag_rows: bag::BagRows,
    plate: bag::PartyPlate,
    pub lists: Rc<RefCell<lists::ListSource>>,
    /// A battle's action menu and its item's confirmation, each said as its own choice
    /// (`battle`).
    menus: Rc<RefCell<battle::BattleMenus>>,
    pub summary_pages: summary::Pages,
    /// A cursor's move polls the screen at once and each tick after until the cursor's item is
    /// said, read every tick from what the last screen poll found (`moved`).
    moved: Moved,
    /// The name entries' `NAME_ENTRY` objects the chains and sweeps found (`_naming`).
    name_entries: Vec<i64>,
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
        let r#box = BoxReader::new(
            panes.clone(),
            names.clone(),
            {
                let running = apps_running.clone();
                Rc::new(move || running.borrow().process())
            },
            text.clone(),
        );
        let box_mode = Mode::new(r#box.shown());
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
        let bag_rows = bag::BagRows::new();
        let plate =
            bag::PartyPlate::new(memory.clone(), names.clone(), layouts.clone(), bag.clone());
        let lists = Rc::new(RefCell::new(lists::ListSource::new(
            panes.clone(),
            names.clone(),
            layouts.clone(),
            log,
        )));
        // A battle's action menu and its item's confirmation, each said as its own choice
        // (`battle`).
        let menus = Rc::new(RefCell::new(battle::BattleMenus::new(
            memory,
            names.clone(),
            layouts.clone(),
            layout.act_buttons,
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
                let (menus, anchors, app) = (menus.clone(), anchors.clone(), app.clone());
                Box::new(move || match &anchors {
                    Some(anchors) if app().as_deref() == Some(apps::BATTLE) => {
                        let view = anchors.borrow().act_view.get();
                        menus.borrow().action(view)
                    }
                    _ => Ok(Words::new()),
                })
            },
            {
                let (menus, anchors, app) = (menus.clone(), anchors.clone(), app.clone());
                Box::new(move || match &anchors {
                    Some(anchors) if app().as_deref() == Some(apps::BATTLE) => {
                        let view = anchors.borrow().confirm_view.get();
                        menus.borrow().confirmed(view)
                    }
                    _ => Ok(Words::new()),
                })
            },
        ]);
        CursorSources {
            app,
            names,
            layouts,
            screen,
            cursors,
            anchors,
            shop,
            r#box,
            box_mode,
            bag,
            bag_sort,
            bag_rows,
            plate,
            lists,
            menus,
            summary_pages,
            moved,
            name_entries: Vec::new(),
        }
    }

    // -- what the profile hands over --------------------------------------------------------------

    /// Take in what a sweep or the chains found, `found` its objects of the classes named
    /// (`Found.of`; Python is handed the bound method).
    pub fn track(&mut self, found: &Found, adding: bool) {
        self.shop
            .track(found.of(&[shop::CLASS, shop::FRAME]), adding);
        self.r#box.track(found.of(&[r#box::FRAME]), adding);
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
            let over_action = anchors.borrow().over_action.get();
            self.menus.borrow_mut().followed(over_action);
        }
    }

    /// Whether the shop's `ShopDraw` behind a Mart's list is wanted from a sweep
    /// (`ShopReader.sweep_wanted`).
    pub fn sweep_wanted(&mut self) -> bool {
        self.shop.sweep_wanted()
    }

    // -- every tick ------------------------------------------------------------------------------

    /// The Mart's item under its cursor, with its price, or the PC Box's slot, each said by
    /// its own reader.
    pub fn items(&mut self) -> Result<Option<Focus>> {
        let screen = &self.screen;
        match self.shop.said(|r#box| screen.borrow().text_of(r#box))? {
            Some(item) => Ok(Some(item)),
            None => self.r#box.poll(),
        }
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
        if app.as_deref() == Some(apps::BATTLE) {
            let (act_view, confirm_view) = match &self.anchors {
                None => (0, 0),
                Some(anchors) => {
                    let anchors = anchors.borrow();
                    (anchors.act_view.get(), anchors.confirm_view.get())
                }
            };
            cursors = self
                .menus
                .borrow_mut()
                .poll(cursors, &on_screen, act_view, confirm_view)?;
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
            let layouts = &self.layouts;
            let rows = self
                .shop
                .read_rows(&on_screen, |r#box| layouts.name(r#box))?;
            if !rows.is_empty() {
                // The rows are the shop reader's: the cursor over the list stood over the whole
                // layout, and nothing on it was said (spike 318, Route 1's Mart).
                cursors = cursors_off(cursors, |piece| rows.contains(&piece.r#box));
            }
        }
        let (cursors, scrolling) = self.lists.borrow_mut().poll(
            app.as_deref(),
            cursors,
            &on_screen,
            naming,
            steady,
            chased,
        )?;
        if !words {
            return Ok(Polled::new(
                cursors,
                said,
                self.shop.rows.clone(),
                scrolling,
            ));
        }
        // The summary turned back to its stats, from the memo drawn over them, says them as a
        // page turned to: nothing else left the top screen, and they came back unsaid. Read
        // as words come on screen are, labels with their values and the stats as one line.
        self.summary_pages
            .poll(app.as_deref() == Some(summary::PROCESS))?;
        let (covered, card) = if self.summary_pages.memo() {
            let works: Vec<i64> = match &self.anchors {
                None => Vec::new(),
                Some(anchors) => anchors
                    .borrow()
                    .stats_works
                    .borrow()
                    .iter()
                    .copied()
                    .collect(),
            };
            summary::under_memo(&self.layouts, &on_screen, works)?
        } else {
            (HashSet::new(), None)
        };
        let under = if app.as_deref() == Some(summary::PROCESS) {
            summary::under_move_panel(&self.layouts, &on_screen)?
        } else if app.as_deref() == Some(party::PROCESS) {
            party::held_items(&on_screen, &|root| self.layouts.named(root))
        } else {
            HashSet::new()
        };
        let mut shown: Option<Rc<dyn Fn(&ScreenText) -> Result<bool>>> = None;
        if !covered.is_empty() || card.is_some() || !under.is_empty() {
            let layouts = self.layouts.clone();
            let uncovered = move |piece: &ScreenText| -> Result<bool> {
                Ok(!covered.contains(&piece.root)
                    && !under.contains(&piece.r#box)
                    && match card {
                        None => true,
                        Some(card) => !layouts.hangs_from(piece.r#box, card)?,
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
        if app.as_deref() == Some(r#box::PROCESS) {
            // The top screen is the panel alone, the slot's details, said once written whole
            // (`box.BoxReader.details`).
            let panel: Vec<ScreenText> = on_screen.iter().filter(|p| p.top).cloned().collect();
            let words: Vec<String> = panel
                .iter()
                .filter(|p| !p.picture)
                .map(|p| p.text.clone())
                .collect();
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
        cursors.items = self.bag_rows.items(items, &chosen, &rows);
        let cursors = self.plate.poll(cursors, &screen.on_screen)?;
        let pocket = self.bag.borrow().pocket.clone();
        let box_tab = self.r#box.turned()?;
        let box_mode = self.box_mode.poll()?;
        Ok(Polled {
            shown,
            back,
            details,
            carried,
            box_tab,
            box_mode,
            chosen,
            title,
            pocket,
            ..Polled::new(cursors, said, self.shop.rows.clone(), scrolling)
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
}
