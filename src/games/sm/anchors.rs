//! What Sun's GameManager leads to: the objects its readers read, reached as the game reaches them,
//! from the moment the game builds them, where a sweep found them seconds on (spike 325,
//! `docs/findings/sun-objects.md`).
//!
//! The GameManager's instance pointer is a variable of the executable's that the ROM's `static.crs`
//! names (`sm.savedata`), and its fields lead to everything a Sun reader reads:
//!
//! ```text
//! GameManager  +0x14 -> the processes   +0x10 the top record   +0x0c the process running
//!              +0x1c -> the UI views, 32 slots: a view's +0x60 its G2DUtil, whose +0x34 is its
//!                       message window and +0x14 its layout works, +0x18 how many
//!              +0x20 -> the events   +0x00 the top one, each one's +0x04 the one under it
//!              +0x24 -> the game's data   +0xcc the move models' manager
//!              +0x2c -> the field   +0xb8 its terrain, +0xc4 its camera
//!              +0x30 -> the field's resident   +0x7c its placement data, a list a kind of actor
//!              +0xa8 -> the layouts drawn (Ultra Sun +0xac), a list a frame, both read
//! ```
//!
//! A layout work's DrawInfo is its +0x14, and a `gfl2::lyt::LytWk` its work's +0x04. A screen of its
//! own is reached from the process running: the battle's +0x30 +0x10 +0xd8 to its `BtlvUi`, whose
//! gauges are a word a position; the PC Box's +0x5c; the summary's +0x3c; the language
//! choice's +0x34 +0x54; and a Mart, an event, its +0x80 +0x5c.
//!
//! Each object is checked by its class before it is handed over, and what the chains lead to is
//! handed to the readers as a partial find, as gen 6's anchors and the heaps' watch hand theirs
//! (`gen6.anchors`): a group of chains whose objects are other than at its last follow is handed
//! over whole. The sweep goes on behind them, for a screen no chain reaches yet (ADR-0018).
//!
//! Bound by:
//! - ADR-0034: what the game keeps is followed from its GameManager, each object checked by its
//!   class, handed over as a partial find, and swept for as well.
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::u32;
use crate::core::discovery::Found;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::lyt;
use crate::games::sm::heaps::readable;
use crate::games::sm::screens::moved::{Word, Words};
use crate::games::sm::field::camera;
use crate::games::sm::field::reader as field;
use crate::games::sm::screens::{bag, battle, r#box, langselect, lists, shop, summary};
use crate::games::sm::{SUN_LAYOUT, VersionLayout, apps, msgwin, savedata, talk};
use crate::py::Result;

// The GameManager's fields; its game data's is `savedata.GAME_DATA`.
pub const PROCESSES: i64 = 0x14;
pub const VIEWS: i64 = 0x1C;
pub const EVENTS: i64 = 0x20;
pub const FIELDMAP: i64 = 0x2C;
pub const RESIDENT: i64 = 0x30;
pub const VIEW_SLOTS: i64 = 32;
// A view's util's layout works and how many; a view keeps its util, and the util its
// message window, where the talk window does (`talk.UTIL`, `talk.UTIL_WINDOW`).
pub const UTIL_WORKS: i64 = 0x14;
pub const UTIL_COUNT: i64 = 0x18;
/// Words a `G2DUtil`'s layout work takes in its table: the `LytWk`, then its screen and flags.
pub const WORK_ENTRY: i64 = 2;
/// More layout works than one util or one frame has: a count past it is not a count.
pub const MOST_WORKS: i64 = 64;
pub const LYTWK_WORK: i64 = 0x04;
pub const CURSOR_CLASS: &str = "N3app4tool10MenuCursorE";
/// `app::tool::MenuCursor`'s own layout, the pane alone in it Sun's cursor pane (`GetLayoutWork`,
/// 0x002e9868), in no util's table.
pub const CURSOR_LYTWK: i64 = 0x10;

/// `btl::app::BattleUIYesNoLowerDraw` as RTTI names it, `N3btl3app22BattleUIYesNoLowerDrawE`.
fn mangled(name: &str) -> String {
    let parts: String = name
        .split("::")
        .map(|part| format!("{}{part}", part.chars().count()))
        .collect();
    format!("N{parts}E")
}

/// A battle's move list, whose cursor is where its version keeps it (`VersionLayout`).
/// `SKILL_SELECT`: a function, since its name is made.
pub fn skill_select() -> String {
    mangled("btl::app::BattleUISkillSelectLowerDraw")
}

/// Where a view keeps its `MenuCursor`, as its own code updates it in both decompiles: a list
/// window (Yes and No), the X menu, the Ride Pokémon menu, the move reminder, the Bag's move choice,
/// and a battle's action menu, item confirmation, party list and Yes and No. Its layout is handed
/// over with the view's, so the list's words are not said before its cursor is found: the nickname
/// question's "Yes No" was, the cursor a sweep later (sun_getting_starter), and Ultra Sun's battle
/// said no "fight" at all, its action menu's cursor found by no sweep (us_meeting_hau).
///
/// `CURSORS`: a function, since its names are made.
pub fn cursors() -> IndexMap<String, i64> {
    [
        ("app::tool::MenuWindow", 0xCC),
        ("App::FieldMenu::MenuDraw", 0xF0),
        ("App::FieldMenu::RideDraw", 0xC4),
        ("App::WazaOmoidasi::WazaOmoidasiDraw", 0xBC),
        ("app::bag::BagWazaSelect", 0x94),
        ("btl::app::BattleUIActSelectLowerDraw", 0x290),
        ("btl::app::BattleUIItemConfirmLowerDraw", 0xE4),
        ("btl::app::BattleUIPokeListLowerDetailStatusSubView", 0x8C),
        ("btl::app::BattleUIPokeListLowerSimpleStatusSubView", 0x8C),
        ("btl::app::BattleUIYesNoLowerDraw", 0xB4),
    ]
    .into_iter()
    .map(|(name, at)| (mangled(name), at))
    .collect()
}

/// A battle's item confirmation: the item chosen from the Bag, its count and description, which
/// left and right turn to the pocket's other items, and Use. `ITEM_CONFIRM`: a function, since its
/// name is made.
pub fn item_confirm() -> String {
    mangled("btl::app::BattleUIItemConfirmLowerDraw")
}

/// Where the confirmation keeps its TextBoxes, the pocket's name, the item's, its count and its
/// description, which it writes in one frame (Ultra Sun's `Battle` module +0xa2bb4; us_battle_bag,
/// spike 325).
pub const CONFIRM_TEXTS: i64 = 0xB4;
pub const CONFIRM_BOXES: i64 = 4;
/// The confirmation's `btl::BattleUIItemConfirmFrame`, a pointer `bag.FRAME_LISTENER` into it,
/// as the Bag's view points at its frame, and the frame's item, its place in the pocket, 0 to 1 and
/// back as left and right turned between Poké Ball and Great Ball (us_battle_bag, spike 325).
pub const CONFIRM_FRAME: i64 = 0x90;
pub const CONFIRM_PLACE: i64 = 0x3C;

/// The screens a battle's action menu stays under, its choice kept: the party list, a Pokémon's
/// Switch and Restore, the Bag and the item's confirmation (us_battle_bag, spike 325's view list).
/// The Bag's list is on the list a follow before its `BagDraw`, and Restore's Bag said "pokémon"
/// between the two; no class of the `Battle` module builds one (Ultra Sun's decompile), so in a
/// battle it is the Bag's. `UNDER_ACTION`: a function, since its names are made; a `frozenset`
/// only tested, and iterated by the tests sorted.
pub fn under_action() -> Vec<String> {
    vec![
        mangled("btl::app::BattleUIPokeListLowerDraw"),
        mangled("App::PokeList::PokeListSimpleDraw"),
        mangled("app::tool::PaneListView"),
        bag::VIEW.to_string(),
        item_confirm(),
    ]
}

/// The summary's stats page, the draw its `App::Status::UpperMainDraw` builds, on the view list
/// beside the memo's `App::Status::UpperMemoDraw`: the memo is drawn over it, which stays drawn
/// (`sm.screens.summary`; us_pc, the view list followed over its tape). `STATS_PAGE`: a function,
/// since its name is made.
pub fn stats_page() -> String {
    mangled("App::Tool::FieldStatusUpperDraw")
}

/// A battle's action menu, which keeps its own choice (`SunAnchors.chosen_action`). `ACT_SELECT`:
/// a function, since its name is made.
pub fn act_select() -> String {
    mangled("btl::app::BattleUIActSelectLowerDraw")
}

/// The action menu's chosen button, a word 0 to 3 (FIGHT, POKÉMON, BAG, RUN), which the d-pad,
/// the touch screen and A all go through, and its state, a byte, 2 while it takes input (1 opening,
/// 4 closing, 5 closed): the same in both decompiles.
pub const ACT_CHOSEN: i64 = 0x278;
pub const ACT_STATE: i64 = 0x288;
pub const ACT_INPUT: i64 = 2;
pub const ACT_BUTTONS: i64 = 4;
/// The drawn lists' head, in words: +0x08 the list filling now, +0x0c and +0x10 each list's
/// count, +0x14 and +0x18 each list's array of `LytWk`s.
pub const DRAWN_HEAD: i64 = 7;
pub const EVENT_UNDER: i64 = 0x04;
pub const EVENTS_DEEP: i64 = 8;
pub const SHOP_FRAME: i64 = 0x80;
pub const FRAME_DRAW: i64 = 0x5C;
pub const DATA_MODELS: i64 = 0xCC;
pub const FIELDMAP_TERRAIN: i64 = 0xB8;
pub const FIELDMAP_CAMERA: i64 = 0xC4;
/// The terrain's block table: its layout's +0x10 width and +0x14 height, and its rows by z, each
/// an array of the blocks loaded by x, zero where none is.
pub const TERRAIN_LAYOUT: i64 = 0x38;
pub const LAYOUT_SIZE: i64 = 0x10;
pub const TERRAIN_ROWS: i64 = 0x40;
/// More blocks a side than an area has.
pub const MOST_BLOCKS: i64 = 16;
pub const RESIDENT_PLACEMENT: i64 = 0x7C;
/// The battle's process to its `BtlvUi`: its main module, its view system, its UI.
pub const BATTLE_CHAIN: [i64; 3] = [0x30, 0x10, 0xD8];
pub const POSITIONS: i64 = 4;
/// The name entry's own object, there while its keyboard is: a cursor over one of its keys is
/// said at once, a digit too, where a number alone under a cursor otherwise waits for what names it
/// as a count would. Each digit of the player's name was said late, a key at a time (sun_opening);
/// in Rowlet's name entry it is in heap 0x2b (`heaps.NAME_ENTRY_HEAPS`, spike 322).
pub const NAME_ENTRY: &str = "N3App8StrInput10MainSystemE";
/// The process running's own screen objects: the PC Box's frame, the summary's, the language
/// choice's upper draw, and the name entry's `MainSystem`. Followed from any process, each end
/// checked by its class. The name entry is a frame its caller pushes on its own frame manager, not a
/// process: the hero select's at the process's +0x28, the Pokédex's at +0x30 then +0x64, the top
/// record at the manager's +0x10, its cell at the record's +0x10, the `MainSystem` at the frame's
/// +0x1c; run as a process, as the PC Box's names are, the frame is at its +0x38 (the decompile).
/// Live, the hero select's led to it all through the player's name (sun_opening, 128.8 s to 178.8 s)
/// and the Pokédex's through Rowlet's nickname (sun_getting_starter, from 252.8 s), spike 325.
pub const SCREENS: [(&[i64], &str); 6] = [
    (&[0x5C], r#box::FRAME),
    (&[0x3C], summary::FRAME),
    (&[0x34, 0x54], langselect::CLASS),
    (&[0x28, 0x10, 0x10, 0x1C], NAME_ENTRY),
    (&[0x30, 0x64, 0x10, 0x10, 0x1C], NAME_ENTRY),
    (&[0x38, 0x1C], NAME_ENTRY),
];

/// An object a chain leads to, and its class.
type Led = (i64, String);

/// A group of chains, followed from the GameManager.
type Group = fn(&SunAnchors, i64) -> Result<Vec<Led>>;

/// Follows the GameManager's chains, and says what they lead to that is new.
pub struct SunAnchors {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    instance: i64,
    layout: VersionLayout,
    cursors: IndexMap<String, i64>,
    /// What each group led to when last followed, as handed over.
    last: IndexMap<&'static str, Vec<Led>>,
    /// The battle's action menu, as the views were last followed, or 0.
    act_view: Cell<i64>,
    /// The Bag's view, as the views were last followed, or 0: a battle's Bag is reached by it
    /// (`bag`).
    pub bag_view: Cell<i64>,
    /// A battle's item confirmation, as the views were last followed, or 0.
    pub confirm_view: Cell<i64>,
    /// Whether a screen the action menu stays under (`UNDER_ACTION`) was on the view list
    /// as the views were last followed.
    pub over_action: Cell<bool>,
    /// The works of the summary's stats page's layouts (`STATS_PAGE`), as the views were last
    /// followed.
    pub stats_works: RefCell<HashSet<i64>>,
    /// The class of the app running, as the last follow was told.
    running: Option<String>,
    /// Whether an event of the game's held the player as the chains were last followed
    /// (`held`), from the read that follows its events: no read of its own.
    pub holding: Cell<bool>,
}

impl SunAnchors {
    /// `SunAnchors(memory, names, instance)`: Sun's layout.
    pub fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>, instance: i64) -> Self {
        SunAnchors::with(memory, names, instance, SUN_LAYOUT)
    }

    /// `instance` is where the executable keeps the GameManager's instance pointer, as
    /// `static.crs` names it; `layout` is the version's (`VersionLayout`).
    pub fn with(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        instance: i64,
        layout: VersionLayout,
    ) -> Self {
        let mut cursors = cursors();
        cursors.insert(skill_select(), layout.skill_cursor);
        SunAnchors {
            memory,
            names,
            instance,
            layout,
            cursors,
            last: IndexMap::new(),
            act_view: Cell::new(0),
            bag_view: Cell::new(0),
            confirm_view: Cell::new(0),
            over_action: Cell::new(false),
            stats_works: RefCell::new(HashSet::new()),
            running: None,
            holding: Cell::new(false),
        }
    }

    /// Another app has started: what the chains lead to is all new.
    pub fn started(&mut self) {
        self.last.clear();
    }

    /// `poll()`: `running` None.
    pub fn poll(&mut self) -> Result<Option<Found>> {
        self.poll_running(None)
    }

    /// What the chains lead to, each group's objects whenever they are other than at its last
    /// follow, as a partial find; None where none has changed, or the game has no GameManager
    /// yet. `running` is the class of the app running: a screen's lists are followed only
    /// while it runs (`lists`), their last steps read nowhere else.
    pub fn poll_running(&mut self, running: Option<&str>) -> Result<Option<Found>> {
        self.running = running.map(str::to_string);
        let manager = self.manager()?;
        if manager == 0 {
            return Ok(None);
        }
        let mut new: IndexMap<i64, String> = IndexMap::new();
        // Python makes each group's generator up front and runs each whole as it is taken in, so
        // the groups are read one after another, in this order.
        let groups: [(&'static str, Group); 5] = [
            ("views", SunAnchors::views),
            ("drawn", SunAnchors::_drawn),
            ("events", SunAnchors::events),
            ("process", SunAnchors::process),
            ("field", SunAnchors::field),
        ];
        for (name, group) in groups {
            // `tuple(sorted(set(group)))`.
            let mut found = group(self, manager)?;
            found.sort();
            found.dedup();
            if found != self.last.get(name).cloned().unwrap_or_default() {
                // Kept empty too, so the same objects come back as news.
                self.last.insert(name, found.clone());
                new.extend(found);
            }
        }
        if new.is_empty() {
            return Ok(None);
        }
        Ok(Some(Found {
            pages: IndexMap::new(),
            heap: new,
            partial: true,
        }))
    }

    /// Each view's talk window or field menu, its cursor's layout, its util, the util's window
    /// and layouts; the battle's action menu kept for its choice (`chosen_action`).
    fn views(&self, manager: i64) -> Result<Vec<Led>> {
        let mut out: Vec<Led> = Vec::new();
        self.act_view.set(0);
        self.bag_view.set(0);
        self.confirm_view.set(0);
        self.over_action.set(false);
        let (act_select, item_confirm, under_action) =
            (act_select(), item_confirm(), under_action());
        let stats_page_class = stats_page();
        let mut stats: Vec<i64> = Vec::new();
        for view in self.words(self.word(manager + VIEWS)?, VIEW_SLOTS)? {
            let name = self.class(view)?;
            if let Some(name) = &name
                && (name == talk::CLASS || name == talk::MENU_CLASS)
            {
                out.push((view, name.clone()));
            }
            let stats_page = name.as_deref() == Some(stats_page_class.as_str());
            if name.as_deref() == Some(act_select.as_str()) {
                self.act_view.set(view);
            }
            if name.as_deref() == Some(bag::VIEW) {
                self.bag_view.set(view);
            }
            if name.as_deref() == Some(item_confirm.as_str()) {
                self.confirm_view.set(view);
            }
            if let Some(name) = &name
                && under_action.contains(name)
            {
                self.over_action.set(true);
            }
            if let Some(&at) = self.cursors.get(name.as_deref().unwrap_or("")) {
                let cursor = self.word(view + at)?;
                if self.class(cursor)?.as_deref() == Some(CURSOR_CLASS) {
                    out.extend(self.drawinfo(self.word(cursor + CURSOR_LYTWK)?)?);
                }
            }
            let util = self.word(view + talk::UTIL)?;
            if self.class(util)?.as_deref() != Some(talk::UTIL_CLASS) {
                continue;
            }
            out.push((util, talk::UTIL_CLASS.to_string()));
            let window = self.word(util + talk::UTIL_WINDOW)?;
            if let Some(name) = self.class(window)?
                && msgwin::CLASSES.contains(&name.as_str())
            {
                out.push((window, name));
            }
            let count = self.word(util + UTIL_COUNT)?;
            if 0 < count && count <= MOST_WORKS {
                let table = self.words(self.word(util + UTIL_WORKS)?, WORK_ENTRY * count)?;
                for &lytwk in table.iter().step_by(WORK_ENTRY as usize) {
                    let work = self.word(lytwk + LYTWK_WORK)?;
                    if stats_page {
                        stats.push(work);
                    }
                    out.extend(self.drawinfo_of(work)?);
                }
            }
        }
        *self.stats_works.borrow_mut() = stats.into_iter().collect();
        Ok(out)
    }

    /// The works of the layouts the last frame or two drew, or None where the lists cannot be
    /// read.
    /// A work's own byte saying it was drawn (`lyt.WORK_DRAWN`) is never cleared: the save
    /// question's Yes and No list, built as the question began to type and drawn once it had,
    /// had its cursor said before the question (sun_title_options_save, the screen seen).
    ///
    /// A set only tested.
    pub fn drawn(&self) -> Result<Option<HashSet<i64>>> {
        let manager = self.manager()?;
        let lytwks = if manager != 0 {
            self.lytwks(manager)?
        } else {
            None
        };
        let Some(lytwks) = lytwks else {
            return Ok(None);
        };
        let mut works = HashSet::new();
        for lytwk in lytwks {
            works.insert(self.word(lytwk + LYTWK_WORK)?);
        }
        Ok(Some(works))
    }

    /// The field the GameManager holds, `Field::Fieldmap`, which has no class of its own; 0
    /// while the field is not up (`FieldProc::vf3`, spike 325).
    pub fn fieldmap(&self) -> Result<i64> {
        let manager = self.manager()?;
        if manager != 0 {
            self.word(manager + FIELDMAP)
        } else {
            Ok(0)
        }
    }

    /// The battle's action menu and the Parts pane of the button it has chosen, `Btn_Fight` or
    /// another, while it takes input; None otherwise. Its own choice, not where its cursor is
    /// drawn: Ultra Sun builds the menu's `MenuCursor` hidden and marks the chosen button by
    /// enlarging it, and its cursor was never read (us_meeting_hau).
    pub fn chosen_action(&self) -> Result<Option<(i64, i64)>> {
        let view = self.act_view.get();
        if view == 0 || self.class(view)? != Some(act_select()) {
            return Ok(None);
        }
        let head = self.words(view + ACT_CHOSEN, (ACT_STATE - ACT_CHOSEN) / 4 + 1)?;
        if head.len() as i64 * 4 <= ACT_STATE - ACT_CHOSEN {
            return Ok(None);
        }
        let (chosen, state) = (head[0], head[head.len() - 1] & 0xFF);
        if state != ACT_INPUT || !(0..ACT_BUTTONS).contains(&chosen) {
            return Ok(None);
        }
        let pane = self.word(view + self.layout.act_buttons + 4 * chosen)?;
        Ok(if pane != 0 { Some((view, pane)) } else { None })
    }

    /// Every tick: the action menu's choice and state, of the menu the chains last found
    /// (`moved.Moved`).
    pub fn action(&self) -> Result<Words> {
        let (view, size) = (self.act_view.get(), ACT_STATE + 4 - ACT_CHOSEN);
        if view == 0 || !readable(view + ACT_CHOSEN, size) {
            return Ok(Words::new());
        }
        Ok(Words::from([(
            view,
            Word::Bytes(self.memory.read(view + ACT_CHOSEN, size)?),
        )]))
    }

    /// Every tick: the item confirmation's item, its place in the pocket, of the confirmation
    /// the chains last found (`moved.Moved`).
    pub fn confirmed(&self) -> Result<Words> {
        let view = self.confirm_view.get();
        let frame = if view != 0 {
            self.word(view + CONFIRM_FRAME)?
        } else {
            0
        };
        let place = frame - bag::FRAME_LISTENER + CONFIRM_PLACE;
        if frame == 0 || !readable(place, 4) {
            return Ok(Words::new());
        }
        Ok(Words::from([(
            view,
            Word::Bytes(self.memory.read(place, 4)?),
        )]))
    }

    /// Whether an event of the game's holds the player: the top of the GameManager's event
    /// stack, empty while they walk free. Through us_meeting_hau (spike 325) it held nothing from
    /// the wild battle's end to Hau, `Field::EventXMenu` while the X menu was open, the battle's
    /// events through it, and `Field::EventScriptCall` from the moment Hau ran up.
    pub fn held(&self) -> Result<bool> {
        let manager = self.manager()?;
        Ok(manager != 0 && self.word(self.word(manager + EVENTS)?)? != 0)
    }

    /// The layouts the last frame or two drew.
    fn _drawn(&self, manager: i64) -> Result<Vec<Led>> {
        let mut out: Vec<Led> = Vec::new();
        for lytwk in self.lytwks(manager)?.unwrap_or_default() {
            out.extend(self.drawinfo(lytwk)?);
        }
        Ok(out)
    }

    /// The `LytWk`s the last frame or two drew: both lists, every entry set. A list is emptied
    /// and filled again as the frame after next draws, its entries cleared, and a frame may pass
    /// between reading the head and an array: the list read whole one read became the one
    /// filling the next, and taken alone it dropped layouts for a poll at a time, a message box
    /// said again as though it had left the screen 86 times over sun_meeting_hau.
    fn lytwks(&self, manager: i64) -> Result<Option<Vec<i64>>> {
        let head = self.words(self.word(manager + self.layout.drawn)?, DRAWN_HEAD)?;
        if (head.len() as i64) < DRAWN_HEAD || !(head[2] == 0 || head[2] == 1) {
            return Ok(None);
        }
        // `list(dict.fromkeys(drawn))`.
        let mut drawn: IndexSet<i64> = IndexSet::new();
        for &array in &head[5..7] {
            for lytwk in self.words(array, MOST_WORKS)? {
                if lytwk != 0 {
                    drawn.insert(lytwk);
                }
            }
        }
        Ok(Some(drawn.into_iter().collect()))
    }

    fn drawinfo(&self, lytwk: i64) -> Result<Option<Led>> {
        self.drawinfo_of(self.word(lytwk + LYTWK_WORK)?)
    }

    fn drawinfo_of(&self, work: i64) -> Result<Option<Led>> {
        let info = work + lyt::WORK_DRAWINFO;
        if work != 0 && self.class(info)?.as_deref() == Some(lyt::DRAWINFO_CLASS) {
            return Ok(Some((info, lyt::DRAWINFO_CLASS.to_string())));
        }
        Ok(None)
    }

    /// The script running, who is spoken to (`talk`), and a Mart's list, among the events.
    fn events(&self, manager: i64) -> Result<Vec<Led>> {
        let mut out: Vec<Led> = Vec::new();
        let mut event = self.word(self.word(manager + EVENTS)?)?;
        self.holding.set(event != 0);
        for _ in 0..EVENTS_DEEP {
            if event == 0 {
                return Ok(out);
            }
            if self.class(event)?.as_deref() == Some(talk::EVENT) {
                out.push((event, talk::EVENT.to_string()));
            }
            let frame = self.word(event + SHOP_FRAME)?;
            if self.class(frame)?.as_deref() == Some(shop::FRAME) {
                out.push((frame, shop::FRAME.to_string()));
            }
            let draw = self.word(frame + FRAME_DRAW)?;
            if self.class(draw)?.as_deref() == Some(shop::CLASS) {
                out.push((draw, shop::CLASS.to_string()));
            }
            event = self.word(event + EVENT_UNDER)?;
        }
        Ok(out)
    }

    /// The process manager, and the process running's own screen objects.
    fn process(&self, manager: i64) -> Result<Vec<Led>> {
        let mut out: Vec<Led> = Vec::new();
        let processes = self.word(manager + PROCESSES)?;
        if self.class(processes)?.as_deref() != Some(apps::MANAGER_CLASS) {
            return Ok(out);
        }
        out.push((processes, apps::MANAGER_CLASS.to_string()));
        let process = self.word(self.word(processes + apps::RUNNING)? + apps::RECORD_PROCESS)?;
        if process == 0 {
            return Ok(out);
        }
        let dex_list: Vec<i64> = [
            &lists::DEX_CELL[..],
            &[self.layout.dex_list.0, self.layout.dex_list.1],
        ]
        .concat();
        let mut chains: Vec<(&[i64], &str)> = SCREENS.to_vec();
        if self.running.as_deref() == Some(lists::DEX) {
            chains.push((&dex_list, lists::LIST_VIEW));
        } else if self.running.as_deref() == Some(lists::BOX_SEARCH) {
            for hops in &lists::BOX_SEARCH_LISTS {
                chains.push((hops, lists::LIST_VIEW));
            }
        }
        for (hops, name) in chains {
            let at = self.follow(process, hops)?;
            if self.class(at)?.as_deref() == Some(name) {
                out.push((at, name.to_string()));
            }
        }
        let ui = self.follow(process, &BATTLE_CHAIN)?;
        if ui == 0 {
            return Ok(out);
        }
        for (at, name) in [
            (self.layout.gauges, battle::GAUGE_CLASS),
            (self.layout.balls, battle::BALL_CLASS),
        ] {
            for gauge in self.words(ui + at, POSITIONS)? {
                if self.class(gauge)?.as_deref() == Some(name) {
                    out.push((gauge, name.to_string()));
                }
            }
        }
        Ok(out)
    }

    /// The move models' manager, the camera, the terrain's blocks loaded, and the actors.
    fn field(&self, manager: i64) -> Result<Vec<Led>> {
        let mut out: Vec<Led> = Vec::new();
        let models = self.follow(manager, &[savedata::GAME_DATA, DATA_MODELS])?;
        if self.class(models)?.as_deref() == Some(field::MANAGER) {
            out.push((models, field::MANAGER.to_string()));
        }
        let fieldmap = self.word(manager + FIELDMAP)?;
        if fieldmap == 0 {
            return Ok(out);
        }
        let translator = self.word(fieldmap + FIELDMAP_CAMERA)?;
        if self.class(translator)?.as_deref() == Some(camera::CLASS) {
            out.push((translator, camera::CLASS.to_string()));
        }
        let terrain = self.word(fieldmap + FIELDMAP_TERRAIN)?;
        let size = if terrain != 0 {
            self.words(self.word(terrain + TERRAIN_LAYOUT)? + LAYOUT_SIZE, 2)?
        } else {
            Vec::new()
        };
        if size.len() == 2
            && 0 < size[0]
            && size[0] <= MOST_BLOCKS
            && 0 < size[1]
            && size[1] <= MOST_BLOCKS
        {
            for row in self.words(self.word(terrain + TERRAIN_ROWS)?, size[1])? {
                for block in self.words(row, size[0])? {
                    if self.class(block)?.as_deref() == Some(field::TERRAIN) {
                        out.push((block, field::TERRAIN.to_string()));
                    }
                }
            }
        }
        let placement = self.follow(manager, &[RESIDENT, RESIDENT_PLACEMENT])?;
        let lists: &[(i64, i64)] = if placement != 0 {
            self.layout.actor_lists
        } else {
            &[]
        };
        for &(at, slots) in lists {
            for actor in self.words(placement + at, slots)? {
                if let Some(name) = self.class(actor)?
                    && field::ACTORS.contains(&name.as_str())
                {
                    out.push((actor, name));
                }
            }
        }
        Ok(out)
    }

    /// The GameManager, or 0 before the game has built it. Its instance pointer is the
    /// executable's own variable, out of the heap and the linear memory.
    fn manager(&self) -> Result<i64> {
        let data = self.memory.read(self.instance, 4)?;
        let manager = if data.len() == 4 { u32(&data, 0)? } else { 0 };
        Ok(if readable(manager, 4) { manager } else { 0 })
    }

    fn follow(&self, start: i64, hops: &[i64]) -> Result<i64> {
        let mut at = start;
        for hop in hops {
            at = if at != 0 { self.word(at + hop)? } else { 0 };
        }
        Ok(at)
    }

    fn class(&self, address: i64) -> Result<Option<String>> {
        if address != 0 && readable(address, 4) {
            self.names.of_object(address)
        } else {
            Ok(None)
        }
    }

    /// The word at `address`, or 0 where it is not in Sun's memory.
    fn word(&self, address: i64) -> Result<i64> {
        if !readable(address, 4) {
            return Ok(0);
        }
        let data = self.memory.read(address, 4)?;
        Ok(if data.len() == 4 { u32(&data, 0)? } else { 0 })
    }

    /// `count` words from `address`, read at once; none where they are not in Sun's memory.
    fn words(&self, address: i64, count: i64) -> Result<Vec<i64>> {
        if count <= 0 || !readable(address, 4 * count) {
            return Ok(Vec::new());
        }
        let data = self.memory.read(address, 4 * count)?;
        (0..data.len() as i64 / 4)
            .map(|i| u32(&data, 4 * i))
            .collect()
    }
}
