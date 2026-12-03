//! The Sun and Moon profile: dialogue with the speaker the game names, menus and screens, and the
//! field.
//!
//! The runtime (`app`) knows when to sweep and when to poll, as for ORAS. A sweep looks for message
//! windows, talk windows and the `G2DUtil`s that hold them, inside the game's heaps only (`heaps`); a
//! poll takes in any window a util has come to hold since, then reads the pages of each window with
//! ORAS's dialogue reader, given Sun's classes and TextBox fields (`msgwin`), and says each page
//! with the name on its plate when the speaker changes (`talk`). Menus and screens are read by
//! ORAS's layout, screen text and cursor readers over Sun's panes (`lyt`), found through the layout
//! works a sweep finds and read only where Sun keeps its objects (`heaps.InMemory`); the language
//! choice, whose buttons are pictures, by its own reader, in the words of the player's ROM
//! (`langselect`, `text`). A battle's HP box is said a side at a time from the gauges behind it,
//! the enemy's as a percentage (`battle`). The field is read from its actors and move models and
//! the ROM's event data (`field`, `zones`), and pa3ds's keys walk it as in ORAS, P finding the
//! way on foot through the walls out of the ROM (`walls`).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use indexmap::IndexMap;

use crate::app::most_common;
use crate::core::binary::{f32, u32};
use crate::core::config::{HIDDEN_OFF, Navigation, PARTY_BEEPS, PARTY_OFF, Ui};
use crate::core::discovery::Found;
use crate::core::heaps::ReadEach;
use crate::core::memory::{self, Cache, Memory};
use crate::core::names::{FURNITURE, Names};
use crate::core::rtti::{ClassNames, demangle};
use crate::core::speech::{Category, Speech};
use crate::core::tones::{Tones, beeps};
use crate::core::words::own;
use crate::games::common::announce::{Announcements, Focus};
use crate::games::common::bag_sort::BagSort;
use crate::games::common::battle::{MAX_ASKS, REASK};
use crate::games::common::cursors::reader::CursorReader;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::dialogue::DialogueReader;
use crate::games::common::field::ground::Ground;
use crate::games::common::field::guide::FieldSource;
use crate::games::common::field::keys::Bindings;
use crate::games::common::field::navigate::{self, Navigator};
use crate::games::common::field::things::{Field, Interactable, Naming, describe};
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::lyt as common_lyt;
use crate::games::common::pictures::{EMPTY, pane_words};
use crate::games::common::pokemon;
use crate::games::common::scenes::{Scene, Scenes};
use crate::games::common::screen::{self, Pictures, ScreenText, ScreenTextReader};
use crate::games::common::screen_announce::{Heard, ScreenAnnouncer, one_line};
use crate::games::common::screen_order;
use crate::games::common::session::Profile;
use crate::games::sm::anchors::{CONFIRM_BOXES, CONFIRM_TEXTS, NAME_ENTRY, SunAnchors};
use crate::games::sm::apps::{self, RunningApp};
use crate::games::sm::bag::{self, BagSource};
use crate::games::sm::battle::{self, SunBattleReader, SunOpponentsParty};
use crate::games::sm::r#box::{self, BoxReader};
use crate::games::sm::field::{self, Fieldmap, SunFieldReader, Walls};
use crate::games::sm::gametext::SunGameText;
use crate::games::sm::heaps::InMemory;
use crate::games::sm::moved::{self, CHASE, Moved, Word, Words};
use crate::games::sm::langselect::{self, LangSelectReader};
use crate::games::sm::shop::{self, ShopReader};
use crate::games::sm::talk::{self, Speakers};
use crate::games::sm::text::SunText;
use crate::games::sm::zones::SunZones;
use crate::games::sm::{SUN_LAYOUT, VersionLayout, lists, lyt, msgwin, summary};
use crate::py::{self, Log, Result};

/// Message windows, the talk windows and utils that name their speakers, the script event that
/// names whoever was spoken to with A and the field menu Rotom speaks in, the language choice, and
/// layout works through the DrawInfo each embeds, as in ORAS: every TextBox and cursor on screen is
/// under a layout's tree. The field's:
/// the move models' manager, the states that lead to the field, and the actors of its things and
/// doors (`field`). The process manager, which says when another app starts (`apps`). And the
/// battle's HP gauges, whose class its module brings when the battle starts (`battle`).
///
/// `HEAP_CLASSES`: a function, since a constant cannot join the other modules' arrays.
pub fn heap_classes() -> Vec<&'static str> {
    let mut classes: Vec<&'static str> = msgwin::CLASSES.to_vec();
    classes.extend([
        talk::CLASS,
        talk::UTIL_CLASS,
        talk::EVENT,
        talk::MENU_CLASS,
        langselect::CLASS,
        shop::CLASS,
        shop::FRAME,
    ]);
    classes.extend(r#box::CLASSES);
    classes.push(common_lyt::DRAWINFO_CLASS);
    classes.extend(field::CLASSES);
    classes.extend([
        apps::MANAGER_CLASS,
        battle::GAUGE_CLASS,
        battle::BALL_CLASS,
        summary::FRAME,
        NAME_ENTRY,
    ]);
    classes
}

/// Without a message window class there is nothing to read: not this game, or not this version.
pub const REQUIRED: [&str; 2] = msgwin::CLASSES;
/// The Pokédex's app, whose cursors' items are held till they settle (`SunProfile._settled`).
pub const POKEDEX: &str = lists::DEX;
pub const BOX_SEARCH: &str = lists::BOX_SEARCH;
/// The battle's app, as `apps` names it: the moment a trainer's tray is looked for from.
pub const BATTLE: &str = "N3btl10BattleProcE";
/// Kukui's catching tutorial on Route 1, a battle the game plays itself, not as `BATTLE`.
pub const CAPTURE_TUTORIAL: &str = "N3app7capture19CaptureTutorialProcE";
/// The PC Box's app, as `apps` names it.
pub const BOX_APP: &str = "N3App3Box4ProcE";
/// The summary's app, its labels built before their values as the Box's are.
pub const SUMMARY_APP: &str = "N3App6Status4ProcE";
/// The options' app, as `apps` names it.
pub const OPTIONS: &str = "N3app6config10ConfigProcE";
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
/// Seconds between follows of the GameManager's chains (`anchors`), and at once as an app starts,
/// as gen 6 follows its app's.
pub const ANCHOR_EVERY: f64 = 0.2;

/// A cursor -> its latest item and the polls it has stood.
pub type Held = IndexMap<i64, (CursorItem, i64)>;

/// `SunProfile._settled`, a function of what it keeps, which its test reaches without a profile.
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
/// (us_pokedex). Python's `entry` defaults to None and `steady` to False; `pages` is its `_pages`,
/// the layout, by its root, of each Pokédex cursor's item last said; `chased` its `_chased`.
pub fn settled(
    held: &mut Held,
    pages: &mut IndexMap<i64, i64>,
    items: Vec<CursorItem>,
    entry: Option<i64>,
    steady: bool,
    chased: bool,
) -> Result<Vec<CursorItem>> {
    let new: HashSet<i64> = items.iter().map(|item| item.cursor).collect();
    for item in items {
        if item.pieces.len() <= WHOLE_LIST {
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
    Ok(ready.into_values().collect())
}

/// A Bag cursor -> the words of its item last, whether they were cut from more, and the name of
/// the item the frame had chosen.
pub type BagWords = IndexMap<i64, (Vec<String>, bool, String)>;

/// `SunProfile._bag_items`, a function of what it keeps, which its test reaches without a profile.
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
/// a poll for its words.
pub fn bag_items(
    bag_words: &mut BagWords,
    items: Vec<CursorItem>,
    chosen: &IndexMap<i64, String>,
) -> Vec<CursorItem> {
    let mut out: Vec<CursorItem> = Vec::new();
    for item in items {
        let Some(name) = chosen.get(&item.cursor) else {
            bag_words.shift_remove(&item.cursor);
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

/// The cursors' poll less every item and stand over a piece another reader says.
pub fn cursors_off(mut cursors: CursorPoll, whose: impl Fn(&ScreenText) -> bool) -> CursorPoll {
    cursors.items.retain(|item| !item.pieces.iter().any(&whose));
    cursors.under.retain(|under| !under.iter().any(&whose));
    cursors
}

/// The zone last listed and what was in it (people by kind alone, since they walk).
type Listed = (i64, Vec<(String, String, Option<(i64, i64)>)>);

/// Python's `SunProfile(...)` arguments after `memory`, `names`, `speech` and `log`, each as Python
/// defaults it: set what differs with `..Options::default()`.
///
/// `read_each` is `memory`'s own where it has one, as an `ExactCache` does (`SunFieldReader`
/// looks for it on the memory it is given, which Rust cannot ask a `dyn Memory`).
#[derive(Default)]
pub struct Options {
    pub ui: Option<Ui>,
    pub navigation: Option<Navigation>,
    pub text: Option<Rc<SunText>>,
    pub zones: Option<Rc<SunZones>>,
    pub named: Option<Rc<Names>>,
    /// None is `DEFAULT_BINDINGS`.
    pub keys: Option<Bindings>,
    pub walls: Option<Rc<dyn Walls>>,
    /// Python's `phases`: the cache whose `phase` each poll opens. None is `nullcontext`, no phase.
    pub phases: Option<Rc<dyn Cache>>,
    pub read_each: Option<ReadEach>,
    /// pa3ds's own words for the cutscenes, by demo (`scenes::load`).
    pub scenes: Vec<Scene>,
    /// Each beat's words by its id (`Described.said`); None words none.
    pub said: Option<Rc<dyn Fn(&str) -> Option<String>>>,
    pub game_text: Option<Rc<SunGameText>>,
    /// None is `SUN_LAYOUT`.
    pub layout: Option<VersionLayout>,
    /// `[pa3ds.extras] hidden_items`; None is `HIDDEN_OFF`.
    pub hidden_items: Option<String>,
    pub tones: Option<Rc<Tones>>,
    pub types: Option<summary::Types>,
    pub game_manager: Option<i64>,
    pub now: Option<Rc<dyn Memory>>,
}

/// Sun's readers, and what each sweep and poll does with them.
///
/// `memory` should read exactly what it is asked for, as `RpcMemory` does, not a page around it:
/// the byte after an object may be the GPU's (`heaps`). A dialogue poll is a dozen reads, sent one
/// after another at about 73 us each (spike 2).
///
/// Every method takes `&self` and each reader sits in a cell, since the runtime re-enters the
/// profile from inside its own calls (a sweep's `between` polls dialogue, answers keys and polls
/// the screen). A cell is borrowed only for the call into its reader, which never comes back into
/// the profile.
pub struct SunProfile {
    memory: Rc<dyn Memory>,
    phase: Option<Rc<dyn Cache>>,
    names: Rc<ClassNames>,
    speech: Rc<Speech>,
    log: Log,
    pub layouts: Rc<Layouts>,
    pub dialogue: RefCell<DialogueReader>,
    /// The game's names for the stats, HP to Speed, where its text is read.
    stat_names: Vec<String>,
    pub summary_types: Rc<summary::SummaryTypes>,
    pub lists: Rc<RefCell<lists::ListPlaces>>,
    /// The running screen's lists' places at the last screen poll (`lists`).
    places: RefCell<IndexMap<i64, lists::Place>>,
    /// Screen polls since a list's scroll last changed.
    since_scroll: Cell<i64>,
    /// Each list's cursor, by the list's view, as its items were over its rows (`_rowed`).
    row_cursors: RefCell<IndexMap<i64, i64>>,
    /// The words of the row each list's cursor last said (`_rowed`).
    row_said: RefCell<IndexMap<i64, Vec<String>>>,
    pub summary_pages: RefCell<summary::Pages>,
    pub screen: RefCell<ScreenTextReader>,
    pub cursors: Rc<RefCell<CursorReader>>,
    pub screen_announcer: RefCell<ScreenAnnouncer>,
    pub speakers: Rc<Speakers>,
    pub announcements: Rc<RefCell<Announcements>>,
    pub langselect: RefCell<LangSelectReader>,
    pub shop: RefCell<ShopReader>,
    pub r#box: RefCell<BoxReader>,
    pub bag: Rc<RefCell<BagSource>>,
    /// An item picked up with Y is said as it is carried, as gen 6's is: the list's cursor
    /// stays on it as the list shifts round it, and said nothing (sun_bag).
    bag_sort: RefCell<BagSort>,
    /// The class of the app running, as `poll_app` last learnt it. Shared with the dialogue's
    /// `says_retyped`.
    app: Rc<RefCell<Option<String>>>,
    /// The name entries' `NAME_ENTRY` objects the chains and sweeps found (`_naming`).
    name_entries: RefCell<Vec<i64>>,
    /// The Pokédex's cursors' latest items and the polls each has stood (`settled`).
    held: RefCell<Held>,
    /// The layout, by its root, of each Pokédex cursor's item last said (`settled`).
    pages: RefCell<IndexMap<i64, i64>>,
    /// The words of the Bag list's cursor's item last, by cursor, and whether they were cut
    /// from more (`bag_items`).
    bag_words: RefCell<BagWords>,
    /// A Mart's list is on screen with its shop object not found yet.
    shop_wanted: Cell<bool>,
    shop_asked: Cell<bool>,
    stats_seen: RefCell<Option<String>>,
    /// A level-up's stats panel as the last poll read it, and as it was last said.
    stats_said: RefCell<Option<String>>,
    /// A Mart's list's prices by the item on their row, as the last screen poll read them.
    prices: RefCell<IndexMap<String, String>>,
    /// The TextBoxes of a Mart's list's rows, its names and prices: the shop reader's.
    shop_rows: RefCell<HashSet<i64>>,
    /// The TextBoxes of a Mart's list's names, top row first. They stay put as the list
    /// scrolls, their words moving through them, so one is read afresh as Quit is reached.
    shop_names: RefCell<Vec<i64>>,
    /// The battle's action menu's button last said as its cursor's item, or 0 while the menu
    /// takes no input (`_action`).
    action_said: Cell<i64>,
    /// Follows of the chains since one found a screen the action menu stays under.
    over_since: Cell<i64>,
    plate_seen: RefCell<Vec<String>>,
    /// The Bag's party plate's words as last said, or none while no plate is chosen
    /// (`_plate`).
    plate_said: RefCell<Vec<String>>,
    /// The item confirmation's words as the last poll read them, and as last said, or none
    /// while it is not up (`_confirming`).
    confirm_seen: RefCell<Vec<String>>,
    confirm_said: RefCell<Vec<String>>,
    pauses: bool,
    /// The Pokédex is running with nothing on screen read: a page whose layout no sweep has
    /// found yet.
    pub(crate) blank: Cell<bool>,
    /// Polls the Pokédex has been blank, asking a sweep every `REASK` of them.
    blank_asks: Cell<i64>,
    pub battle: RefCell<SunBattleReader>,
    pub opponents: Option<RefCell<SunOpponentsParty>>,
    party_beeped: bool,
    tones: Option<Rc<Tones>>,
    /// Shared with the Bag's source, which asks it for the process running.
    pub apps: Rc<RefCell<RunningApp>>,
    pub anchors: Option<Rc<RefCell<SunAnchors>>>,
    /// When the GameManager's chains were last followed.
    anchored: Cell<f64>,
    /// A cursor's move polls the screen at once and each tick after until the cursor's item is
    /// said, read every tick from what the last screen poll found (`moved`).
    pub moved: RefCell<Moved>,
    /// Ticks the move last read is still chased for.
    chasing: Cell<i64>,
    /// Whether the screen poll running is a chase's, which the polls a wait counts are not:
    /// the Pokédex's settle and Box Search's scroll are waits for the screen's own redraws.
    chased: Cell<bool>,
    /// Whether the last screen poll's cursors had an item to say.
    cursor_said: Cell<bool>,
    /// The works the drawn lists held at their last read that held any (`_poll_screen`). A set
    /// only tested.
    drawn_before: RefCell<HashSet<i64>>,
    pub scenes: Option<RefCell<Scenes>>,
    /// The message windows read: the last sweep's, and any a util has held since.
    windows: RefCell<Vec<i64>>,
    utils: RefCell<Vec<i64>>,
    zones: Option<Rc<SunZones>>,
    pub field: Rc<SunFieldReader>,
    pub navigator: RefCell<Navigator>,
    /// The name of the place the player was last polled in.
    place: RefCell<Option<String>>,
    /// The zone the player was last polled in.
    zone: Rc<Cell<Option<i64>>>,
    /// The zone last listed and what was in it (people by kind alone, since they walk).
    listed: RefCell<Option<Listed>>,
    /// Whether a sweep has been taken in since the last listing.
    relist: Cell<bool>,
    /// The people last listed, by their move model: whoever the player speaks to with A is
    /// one of them (`talk`).
    people: Rc<RefCell<IndexMap<i64, Interactable>>>,
    /// The last one spoken to with A, as `Navigator` renames a speaker: their model's code,
    /// and their own name's place.
    #[allow(dead_code)]
    spoke: Rc<Cell<Option<(i64, Option<Naming>)>>>,
}

/// `SunProfile._spoken_to`: what the field's listing calls the person on this move model, or
/// None for nobody listed or nobody named.
fn spoken_to(
    people: &RefCell<IndexMap<i64, Interactable>>,
    zone: &Cell<Option<i64>>,
    spoke: &Cell<Option<(i64, Option<Naming>)>>,
    naming: Option<&Rc<navigate::Naming>>,
    model: i64,
) -> Result<Option<String>> {
    let item = people.borrow().get(&model).cloned();
    let (Some(item), Some(zone)) = (item, zone.get()) else {
        return Ok(None);
    };
    spoke.set(Some((item.code, item.own()?)));
    match naming {
        Some(naming) => naming.name(&item, zone),
        None => Ok(None),
    }
}

/// What the navigator reads the map through: the reader's own four, as Python's structural
/// `FieldSource` takes them.
impl FieldSource for SunFieldReader {
    fn visit(&self) -> Option<(i64, i64)> {
        SunFieldReader::visit(self)
    }

    fn poll(&self) -> Result<Option<Field>> {
        SunFieldReader::poll(self)
    }

    fn interactables(&self, r#where: &Field) -> Result<Field> {
        SunFieldReader::interactables(self, r#where)
    }

    fn ground(&self, r#where: &Field) -> Result<Ground> {
        SunFieldReader::ground(self, r#where)
    }

    fn held(&self) -> Result<bool> {
        SunFieldReader::held(self)
    }
}

impl SunProfile {
    /// `SunProfile(memory, names, speech, log)`: every other argument at its default.
    pub fn new(
        memory: Rc<dyn Memory>,
        names: Rc<ClassNames>,
        speech: Rc<Speech>,
        log: Log,
    ) -> Self {
        SunProfile::with(memory, names, speech, log, Options::default())
    }

    /// `phases` opens a named phase of `memory`'s cache round each poll, as ORAS's page cache
    /// has (`memory.ExactCache.phase`): the reads a poll makes are fetched together at the start
    /// of the next poll of its kind, where each was sent alone (issue 4). `scenes` is pa3ds's
    /// words for the cutscenes, by demo or the line before (`scenes.load`), each beat worded by
    /// `said` (`Described.said`). `layout` is where the version running keeps what Sun's readers
    /// read (`sm.VersionLayout`). `game_manager` is where the executable keeps the GameManager's
    /// instance pointer, as `static.crs` names it, whose chains are followed (`anchors`). `now`
    /// reads memory as asked, never from a phase's fetch, as the Bag's frame is read (`bag`).
    pub fn with(
        memory: Rc<dyn Memory>,
        names: Rc<ClassNames>,
        speech: Rc<Speech>,
        log: Log,
        options: Options,
    ) -> Self {
        let Options {
            ui,
            navigation,
            text,
            zones,
            named,
            keys,
            walls,
            phases,
            read_each,
            scenes,
            said,
            game_text,
            layout,
            hidden_items,
            tones,
            types,
            game_manager,
            now,
        } = options;
        // The layout readers follow pointers down each layout's tree to its words, a pointer out
        // of Sun's memory read as zeros.
        let panes: Rc<dyn Memory> = Rc::new(InMemory::new(memory.clone()));
        let layouts = Rc::new(Layouts::new(panes.clone(), names.clone(), lyt::SHAPE));
        let app: Rc<RefCell<Option<String>>> = Rc::default();
        // The options retype TEXT SPEED's description at each turn of its value, to show its speed,
        // and it was said again at each (us_options), as gen 6 leaves it.
        let dialogue = DialogueReader::with(
            memory.clone(),
            names.clone(),
            Some(layouts.clone()),
            msgwin::SHAPES,
            {
                let app = app.clone();
                Rc::new(move || app.borrow().as_deref() != Some(OPTIONS))
            },
        );
        // Menus and screens are ORAS's readers over Sun's panes: the words each TextBox on screen
        // shows, and the item under each cursor (spike 112).
        let stat_names: Vec<String> = match &text {
            None => Vec::new(),
            Some(text) => (0..STAT_ROWS as i64)
                .filter_map(|i| text.line(STAT_NAMES.0, STAT_NAMES.1 + i))
                .filter(|name| !name.is_empty())
                .collect(),
        };
        // Each move's name -> its type's, for the moves page's icons (`summary`). Built before
        // `types` goes to the summary's reader; Python builds it after.
        let move_types: HashMap<String, String> = match (&text, &types) {
            (Some(text), Some(types)) => types
                .moves
                .iter()
                .enumerate()
                .filter_map(|(number, &kind)| {
                    let r#move = text
                        .line(summary::MOVE_NAMES, number as i64)
                        .filter(|r#move| !r#move.is_empty())?;
                    let word = text
                        .line(summary::TYPE_NAMES, kind)
                        .filter(|word| !word.is_empty())?;
                    Some((r#move, word))
                })
                .collect(),
            _ => HashMap::new(),
        };
        // Each move's description, as the screen reads it -> its category (`summary`). Built
        // before `types` goes to the summary's reader, as `move_types` is.
        let described: IndexMap<String, i64> = match (&text, &types) {
            (Some(text), Some(types)) => summary::by_description(
                &(0..types.categories.len() as i64)
                    .map(|number| text.line(summary::MOVE_DESCRIPTIONS, number))
                    .collect::<Vec<_>>(),
                &types.categories,
            ),
            _ => IndexMap::new(),
        };
        let summary_types = Rc::new(summary::SummaryTypes::with(
            panes.clone(),
            names.clone(),
            types,
            match &text {
                None => IndexMap::new(),
                Some(text) => (0..summary::TYPE_COUNT)
                    .filter_map(|number| {
                        text.line(summary::TYPE_NAMES, number)
                            .filter(|word| !word.is_empty())
                            .map(|word| (number, word))
                    })
                    .collect(),
            },
            layout.unwrap_or(SUN_LAYOUT).status_pokemon,
        ));
        let lists = lists::ListPlaces::new(panes.clone(), names.clone());
        let summary_pages = summary::Pages::new(
            panes.clone(),
            {
                let summary_types = summary_types.clone();
                Rc::new(move || summary_types.frame())
            },
            layout.unwrap_or(SUN_LAYOUT).status_page,
        );
        let picture: Pictures = {
            let (layouts, text) = (layouts.clone(), text.clone());
            let summary_types = summary_types.clone();
            // Python's `self.screen.text_of`: the screen reader's own layouts and memory, as the
            // reader is held while it asks this.
            let screen_memory = panes.clone();
            Rc::new(move |pane| {
                // The words of every TextBox in the pane's layout, each as the screen reads it.
                let layout_words = |pane: i64| -> Result<Vec<String>> {
                    let Some(r#where) = layouts.placement(pane)? else {
                        return Ok(Vec::new());
                    };
                    let mut out: Vec<String> = Vec::new();
                    for (r#box, kind) in layouts.tree(r#where.root) {
                        if kind == common_lyt::TEXTBOX_CLASS {
                            let words = screen::text_of(&layouts, screen_memory.as_ref(), r#box)?;
                            out.push(py::split(&words).join(" "));
                        }
                    }
                    Ok(out)
                };
                let name = layouts.name(pane)?;
                let parent = u32(&layouts.pane(pane)?, common_lyt::PARENT)?;
                let held = if parent != 0 {
                    layouts.pane_name(parent)?
                } else {
                    String::new()
                };
                if rstrip_nul(&name) == summary::ICON {
                    // The Pokémon's two icons and each move row's share a name, each told by the
                    // pane it hangs from: `PartsType_01` its second type, a `PartsSkillPlt_` row
                    // its move's.
                    if let Some(r#move) = move_name(&layouts, pane)? {
                        let words = screen::text_of(&layouts, screen_memory.as_ref(), r#move)?;
                        return Ok(move_types.get(&words).cloned());
                    }
                    if held == bag::TM_TYPE {
                        // The Bag's TM, its move named after its number, "TM01 Work Up"
                        // (us_party).
                        for words in layout_words(pane)? {
                            let after = words.split_once(' ').map_or("", |(_, after)| after);
                            if let Some(word) = move_types.get(after)
                                && !word.is_empty()
                            {
                                return Ok(Some(word.clone()));
                            }
                        }
                        return Ok(None);
                    }
                    let mut at = pane;
                    for _ in 0..summary::ICON_DEPTH {
                        at = u32(&layouts.pane(at)?, common_lyt::PARENT)?;
                        let held = if at != 0 {
                            layouts.pane_name(at)?
                        } else {
                            String::new()
                        };
                        let tail: String = held
                            .chars()
                            .skip(held.chars().count().saturating_sub(2))
                            .collect();
                        if held.starts_with(summary::OWN_ICON)
                            && !tail.is_empty()
                            && tail.chars().all(|c| c.is_ascii_digit())
                        {
                            let index: usize = tail.parse().unwrap_or_default();
                            return summary_types.word(index);
                        }
                    }
                    return Ok(None);
                }
                if rstrip_nul(&name) == summary::CATEGORY_ICON {
                    // The move panel's category, a picture Sun names in no words: its move is told
                    // by the description beside it, and said in words of pa3ds's own.
                    let parts = parent;
                    if held == bag::TM_CATEGORY {
                        // The Bag's TM, told by its move's description on its screen (us_party).
                        let kind = layout_words(pane)?
                            .into_iter()
                            .find_map(|words| described.get(&words).copied());
                        return Ok(
                            kind.map(|kind| own(summary::CATEGORY_WORDS[kind as usize], &[]))
                        );
                    }
                    if parts == 0 || held != summary::CATEGORY_PARTS {
                        return Ok(None);
                    }
                    let panel = u32(&layouts.pane(parts)?, common_lyt::PARENT)?;
                    let beside = match layouts.placement(pane)? {
                        Some(r#where) if panel != 0 => layouts.children(r#where.root, panel),
                        _ => Vec::new(),
                    };
                    let mut words = String::new();
                    for r#box in beside {
                        if layouts.pane_name(r#box)? == summary::DESCRIPTION {
                            words = screen::text_of(&layouts, screen_memory.as_ref(), r#box)?;
                            break;
                        }
                    }
                    return Ok(described
                        .get(&words)
                        .map(|&kind| own(summary::CATEGORY_WORDS[kind as usize], &[])));
                }
                // The summary draws its stats' names as pictures, ParamName_00 to _05, in the
                // order of the game's own names for them (spike 318).
                let name = layouts.name(pane)?;
                let name = rstrip_nul(&name);
                let tail = py::slice_from(name, -2);
                let Some(text) = &text else {
                    return Ok(None);
                };
                if !name.starts_with(STAT_PANE)
                    || tail.is_empty()
                    || !tail.iter().all(u8::is_ascii_digit)
                {
                    return Ok(None);
                }
                let index = tail
                    .iter()
                    .fold(0, |number, digit| number * 10 + i64::from(digit - b'0'));
                Ok(if index < STAT_ROWS as i64 {
                    text.line(STAT_NAMES.0, STAT_NAMES.1 + index)
                } else {
                    None
                })
            })
        };
        // The Bag's pockets are titles its frame says (`bag`), each left unsaid on the screen.
        let mut screen = ScreenTextReader::with(
            panes.clone(),
            names.clone(),
            layouts.clone(),
            msgwin::CLASSES.iter().map(|c| c.to_string()).collect(),
            text.as_ref()
                .and_then(|text| text.line(lyt::LEVEL_WORDS.0, lyt::LEVEL_WORDS.1)),
            Some(picture),
            IndexMap::new(),
            match &text {
                None => HashSet::new(),
                Some(text) => [
                    (bag::POCKET_NAMES, &bag::POCKET_LINES[..]),
                    (bag::BATTLE_POCKET_NAMES, &bag::BATTLE_POCKET_LINES[..]),
                ]
                .into_iter()
                .flat_map(|(file, lines)| {
                    lines
                        .iter()
                        .filter_map(move |&(_, line)| text.line(file, line))
                })
                .filter(|pocket| !pocket.is_empty())
                .collect(),
            },
        );
        // Words apart (`words_apart`), and the move panel's category one of the panel's words:
        // hung from a pane of its own, it was left out of a move's details where it had not
        // changed, the first move from Tackle to Leafage said with no category. So is a Bag's
        // TM's type, read apart before its panel, "Normal, TYPE POWER —" (us_party).
        screen.set_reworded({
            let layouts = layouts.clone();
            Rc::new(move |found| {
                let found = words_apart(found)?;
                let own_pane = |r#box: i64, piece: &ScreenText| -> Result<bool> {
                    if !piece.picture {
                        return Ok(false);
                    }
                    let name = layouts.name(r#box)?;
                    let name = rstrip_nul(&name);
                    Ok(name == summary::CATEGORY_ICON
                        || (name == summary::ICON
                            && layouts.pane_name(piece.parent)? == bag::TM_TYPE))
                };
                let mut out: IndexMap<i64, ScreenText> = IndexMap::new();
                for (r#box, piece) in found {
                    let piece = if own_pane(r#box, &piece)? {
                        let parent = u32(&layouts.pane(piece.parent)?, common_lyt::PARENT)?;
                        ScreenText {
                            parent: if parent != 0 { parent } else { piece.parent },
                            ..piece
                        }
                    } else {
                        piece
                    };
                    out.insert(r#box, piece);
                }
                Ok(out)
            })
        });
        let cursors = CursorReader::with(layouts.clone(), names.clone(), None, true, None);
        let ui = ui.unwrap_or_default();
        let screen_announcer =
            ScreenAnnouncer::with_clocks(speech.clone(), log.clone(), ui.pauses, None, true);
        let people: Rc<RefCell<IndexMap<i64, Interactable>>> = Rc::default();
        let spoke: Rc<Cell<Option<(i64, Option<Naming>)>>> = Rc::default();
        let zone: Rc<Cell<Option<i64>>> = Rc::default();
        // The navigator's, built below: Python's `_spoken_to` asks `self.navigator`.
        let naming: Rc<OnceCell<Rc<navigate::Naming>>> = Rc::default();
        let speakers = Rc::new(Speakers::with(
            memory.clone(),
            names.clone(),
            {
                let (people, spoke, zone, naming) =
                    (people.clone(), spoke.clone(), zone.clone(), naming.clone());
                Rc::new(move |model| spoken_to(&people, &zone, &spoke, naming.get(), model))
            },
            game_text
                .as_ref()
                .and_then(|game_text| game_text.species_name(talk::ROTOM)),
        ));
        let announcements = Rc::new(RefCell::new(Announcements::with(
            speech.clone(),
            log.clone(),
            Some({
                let speakers = speakers.clone();
                Rc::new(move |window| speakers.name_for(window))
            }),
            true,
        )));
        // The scenes the game shows without words, described where the player asks and Sun has
        // descriptions in their language, each over the demo it plays as (ADR-0038).
        let scenes = (ui.descriptions && !scenes.is_empty()).then(|| {
            RefCell::new(Scenes::with_monotonic(
                scenes,
                said.unwrap_or_else(|| Rc::new(|_message: &str| None)),
            ))
        });
        let langselect = LangSelectReader::new(
            memory.clone(),
            names.clone(),
            text.clone(),
            layout.unwrap_or(SUN_LAYOUT),
        );
        // A Poké Mart's list is one layout the cursor reader reads whole; the shop's object names
        // the item under the cursor (`shop`).
        let shop = ShopReader::new(
            panes.clone(),
            names.clone(),
            text.clone(),
            layout.unwrap_or(SUN_LAYOUT).shop_item,
        );
        // The PC Box's slots are icons with no words; the Box's objects say where the cursor is
        // and who is there (`box`).
        let running = Rc::new(RefCell::new(RunningApp::new(memory.clone(), names.clone())));
        let r#box = BoxReader::new(panes.clone(), names.clone(), {
            let running = running.clone();
            Rc::new(move || running.borrow().process())
        });
        // The HP box is the battle reader's to say, from the gauges behind its panels (spike 124).
        let battle = SunBattleReader::new(panes.clone(), names.clone(), layouts.clone());
        // How many Pokémon a trainer has, from the balls of its tray, said or beeped as the
        // player chose, as in gen 6.
        let opponents = (ui.trainer_party != PARTY_OFF).then(|| {
            RefCell::new(SunOpponentsParty::new(
                panes.clone(),
                names.clone(),
                layouts.clone(),
            ))
        });
        let party_beeped = ui.trainer_party == PARTY_BEEPS;
        // What the readers read, followed from the GameManager as the game reaches it, where a
        // sweep found it seconds on: the X menu's util waited for the next whole sweep (spike 325).
        let anchors = game_manager.map(|game_manager| {
            Rc::new(RefCell::new(SunAnchors::with(
                memory.clone(),
                names.clone(),
                game_manager,
                layout.unwrap_or(SUN_LAYOUT),
            )))
        });
        // The Bag's frame names the item under its cursor and its pocket (`bag`), as gen 6's Bag
        // does, its details said once the screen names the item. Built after the anchors, which
        // Python's lambda reaches through `self`.
        let bag = BagSource::new(
            panes.clone(),
            names.clone(),
            text.clone(),
            shop::ITEM_NAMES,
            {
                let running = running.clone();
                Rc::new(move || running.borrow().process())
            },
            layout.unwrap_or(SUN_LAYOUT).bag_frame,
            layout.unwrap_or(SUN_LAYOUT).bag_medicine,
            {
                let anchors = anchors.clone();
                Rc::new(move || {
                    anchors
                        .as_ref()
                        .map_or(0, |anchors| anchors.borrow().bag_view.get())
                })
            },
            now.map(|now| Rc::new(InMemory::new(now)) as Rc<dyn Memory>),
        );
        // The field: the player's zone and cell and what is around them (spike 113), walked by
        // ORAS's navigator, and P's way found through the walls out of the ROM (spike 114).
        // Without them, P says where the thing is and that no way is known.
        let routes = walls.is_some();
        let named = named.unwrap_or_else(|| Rc::new(Names::default()));
        let reader = Rc::new(SunFieldReader::with_furniture(
            memory.clone(),
            names.clone(),
            zones.clone(),
            walls,
            read_each,
            layout.unwrap_or(SUN_LAYOUT),
            hidden_items.as_deref().unwrap_or(HIDDEN_OFF),
            named.words(FURNITURE),
            anchors.as_ref().map(|anchors| {
                let anchors = anchors.clone();
                Rc::new(move || anchors.borrow().fieldmap()) as Fieldmap
            }),
            anchors.as_ref().map(|anchors| {
                let anchors = anchors.clone();
                Rc::new(move || anchors.borrow().held()) as field::Held
            }),
        ));
        // The game's own words for its people, signs, things and doors, behind the player's names
        // and ahead of the shipped (spike 291, ADR-0023).
        if let Some(game_text) = &game_text {
            named.use_game(
                Some({
                    let game_text = game_text.clone();
                    Rc::new(move |model| game_text.sprite(model))
                }),
                Some({
                    let game_text = game_text.clone();
                    Rc::new(move |zone, slot| game_text.place(zone, slot))
                }),
            );
        }
        let navigator = Navigator::new(
            reader.clone(),
            speech.clone(),
            log.clone(),
            navigate::Options {
                bindings: keys,
                names: Some(named),
                navigation,
                leads_to: Some({
                    let zones = zones.clone();
                    Rc::new(move |here, there| leads_to(zones.as_deref(), here, there))
                }),
                routes,
                slack: field::SLACK,
                sides: Some({
                    let announcements = announcements.clone();
                    Rc::new(move |player| Ok(announcements.borrow().sides(player)))
                }),
                speaker: Some({
                    let spoke = spoke.clone();
                    Rc::new(move || spoke.get())
                }),
                door_sign: game_text.map(|game_text| -> navigate::DoorSign {
                    Rc::new(move |zone, slot| game_text.door_sign(zone, slot))
                }),
                ..navigate::Options::default()
            },
        );
        let _ = naming.set(navigator.naming());
        let lists = Rc::new(RefCell::new(lists));
        let cursors = Rc::new(RefCell::new(cursors));
        let bag = Rc::new(RefCell::new(bag));
        let bag_sort = BagSort::new({
            let bag = bag.clone();
            Rc::new(move || bag.borrow().carrying())
        });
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
                    Some(anchors) if app.borrow().as_deref() == Some(BATTLE) => {
                        anchors.borrow().action()
                    }
                    _ => Ok(Words::new()),
                })
            },
            {
                let (anchors, app) = (anchors.clone(), app.clone());
                Box::new(move || match &anchors {
                    Some(anchors) if app.borrow().as_deref() == Some(BATTLE) => {
                        anchors.borrow().confirmed()
                    }
                    _ => Ok(Words::new()),
                })
            },
        ]);
        SunProfile {
            memory,
            phase: phases,
            names,
            speech,
            log,
            layouts,
            dialogue: RefCell::new(dialogue),
            stat_names,
            summary_types,
            lists,
            places: RefCell::new(IndexMap::new()),
            since_scroll: Cell::new(SCROLL_POLLS),
            row_cursors: RefCell::new(IndexMap::new()),
            row_said: RefCell::new(IndexMap::new()),
            summary_pages: RefCell::new(summary_pages),
            screen: RefCell::new(screen),
            cursors,
            screen_announcer: RefCell::new(screen_announcer),
            speakers,
            announcements,
            langselect: RefCell::new(langselect),
            shop: RefCell::new(shop),
            r#box: RefCell::new(r#box),
            bag,
            bag_sort: RefCell::new(bag_sort),
            app,
            name_entries: RefCell::new(Vec::new()),
            held: RefCell::new(IndexMap::new()),
            pages: RefCell::new(IndexMap::new()),
            bag_words: RefCell::new(IndexMap::new()),
            shop_wanted: Cell::new(false),
            shop_asked: Cell::new(false),
            stats_seen: RefCell::new(None),
            stats_said: RefCell::new(None),
            prices: RefCell::new(IndexMap::new()),
            shop_rows: RefCell::new(HashSet::new()),
            shop_names: RefCell::new(Vec::new()),
            action_said: Cell::new(0),
            over_since: Cell::new(OVER_FOLLOWS),
            plate_seen: RefCell::new(Vec::new()),
            plate_said: RefCell::new(Vec::new()),
            confirm_seen: RefCell::new(Vec::new()),
            confirm_said: RefCell::new(Vec::new()),
            pauses: ui.pauses,
            blank: Cell::new(false),
            blank_asks: Cell::new(0),
            battle: RefCell::new(battle),
            opponents,
            party_beeped,
            tones,
            apps: running,
            anchors,
            anchored: Cell::new(-ANCHOR_EVERY),
            moved: RefCell::new(moved),
            chasing: Cell::new(0),
            chased: Cell::new(false),
            cursor_said: Cell::new(false),
            drawn_before: RefCell::new(HashSet::new()),
            scenes,
            windows: RefCell::new(Vec::new()),
            utils: RefCell::new(Vec::new()),
            zones,
            field: reader,
            navigator: RefCell::new(navigator),
            place: RefCell::new(None),
            zone,
            listed: RefCell::new(None),
            relist: Cell::new(false),
            people,
            spoke,
        }
    }

    /// The announcements' `narrate`, which `Scenes` says each beat through.
    fn narrate(&self) -> impl FnMut(&str) + '_ {
        move |text: &str| self.announcements.borrow_mut().narrate(text)
    }

    /// `with self._phase(name): body`.
    fn phase<R>(&self, name: &str, body: impl FnOnce() -> Result<R>) -> Result<R> {
        match &self.phase {
            Some(cache) => memory::phase(&**cache, name, body),
            None => body(),
        }
    }

    /// Follow the GameManager's chains, `ANCHOR_EVERY` or `at_once`, and hand the readers what
    /// they lead to that is new (`anchors`).
    fn anchor(&self, at_once: bool) -> Result<()> {
        let now = py::time::monotonic();
        let Some(anchors) = &self.anchors else {
            return Ok(());
        };
        if !at_once && now - self.anchored.get() < ANCHOR_EVERY {
            return Ok(());
        }
        self.anchored.set(now);
        if at_once {
            anchors.borrow_mut().started();
        }
        let app = self.app.borrow().clone();
        let anchored = self.phase("anchors", || {
            anchors.borrow_mut().poll_running(app.as_deref())
        })?;
        self.over_since.set(if anchors.borrow().over_action.get() {
            0
        } else {
            self.over_since.get() + 1
        });
        if let Some(anchored) = anchored {
            let names: Vec<&String> = anchored.heap.values().collect();
            let counted: Vec<String> = most_common(&names)
                .into_iter()
                .map(|(name, count)| format!("{count} {}", demangle(&name)))
                .collect();
            (self.log)(&format!("anchors: {}", counted.join(", ")));
            self.track(&anchored)?;
        }
        Ok(())
    }

    fn _poll_app(&self) -> Result<bool> {
        let (started, late, running, demo) = self.phase("app", || {
            let started = self.apps.borrow_mut().poll()?;
            let late = if started.is_none() {
                self.apps.borrow_mut().late_name()?
            } else {
                None
            };
            let running = match &started {
                None => late.clone(),
                Some((_, name)) => name.clone(),
            };
            let at = running.as_deref().and_then(apps::numbers);
            let demo = match at {
                Some(at) => self.apps.borrow().demo_at(at)?,
                None => None,
            };
            Ok((started, late, running, demo))
        })?;
        if let Some(late) = late {
            *self.app.borrow_mut() = Some(late.clone());
            (self.log)(&format!("app: the one started is {}", demangle(&late)));
            // Kevin's battle on Route 1 was named a poll after it started (spike 318).
            if late == BATTLE
                && let Some(opponents) = &self.opponents
            {
                opponents.borrow_mut().begin();
            }
        }
        if let (Some(demo), Some(running)) = (demo, &running) {
            (self.log)(&format!("app: demo {demo}"));
            // The field's demos are numbered apart from the app's, and a scene over one names it.
            if let Some(scenes) = &self.scenes {
                let app = if running == apps::DEMO {
                    None
                } else {
                    Some(demangle(running))
                };
                scenes
                    .borrow_mut()
                    .demo(Some(demo), app.as_deref(), &mut self.narrate())?;
            }
        }
        let Some((pointer, name)) = started else {
            return Ok(false);
        };
        *self.app.borrow_mut() = name.clone();
        self.lists.borrow_mut().forget();
        let what = match &name {
            None => format!("the manager pointing at {pointer:#010x}"),
            Some(name) => demangle(name),
        };
        (self.log)(&format!("app: another started, {what}"));
        // A battle's sides are said again on a key only while it lasts.
        self.announcements.borrow_mut().forget_sides();
        if name.as_deref() == Some(BATTLE)
            && let Some(opponents) = &self.opponents
        {
            opponents.borrow_mut().begin();
        }
        Ok(true)
    }

    /// Poll the language choice, a Poké Mart's list and the PC Box, which say their own
    /// items. Returns whether one said anything.
    fn own_menus(&self) -> Result<bool> {
        let shown = self.langselect.borrow_mut().poll()?;
        let shop_item = self.shop.borrow_mut().poll(|row| self._shop_row(row))?;
        let mut item = match &shop_item {
            Some(item) => Some(item.clone()),
            None => self.r#box.borrow_mut().poll()?,
        };
        if let Some(shop_item) = shop_item {
            let price = self.prices.borrow().get(&shop_item.label).cloned();
            if let Some(price) = price.filter(|price| !price.is_empty()) {
                // As ORAS says a Mart's row, "Potion $200": the price is on the item's row.
                item = Some(Focus {
                    label: format!("{} {price}", shop_item.label),
                    ..shop_item
                });
            }
        }
        if let Some(item) = &item {
            self.announcements.borrow_mut().focus(item, "menu", false);
        }
        let Some(shown) = shown else {
            return Ok(item.is_some());
        };
        if let Some(title) = &shown.title {
            (self.log)(&format!("screen shown: {title}"));
            self.speech.say(title, Category::Screen);
        }
        self.announcements
            .borrow_mut()
            .focus(&shown.focus, "menu", false);
        if let Some(help) = &shown.help {
            (self.log)(&format!("screen shown: {help}"));
            self.speech.say(help, Category::Screen);
        }
        Ok(true)
    }

    fn _poll_screen(&self) -> Result<()> {
        // Only what the last frames drew is on screen: a list built before it is shown, as the save
        // question's Yes and No are, is not read until it is (`anchors.SunAnchors.drawn`). A
        // frame can turn the lists over between their reads and leave both read empty, which is
        // no news, and a layout drawn at the last read is given a read more: put away for one
        // poll at each key typed, Ultra Sun's nickname keyboard said its title again and again
        // and reopened its cursor (us_getting_starter).
        let drawn = match &self.anchors {
            None => None,
            Some(anchors) => anchors.borrow().drawn()?,
        };
        let steady = drawn
            .as_ref()
            .is_some_and(|drawn| !drawn.is_empty() && *drawn == *self.drawn_before.borrow());
        {
            if let Some(drawn) = drawn
                && !drawn.is_empty()
            {
                let before = self.drawn_before.borrow().clone();
                let away: Vec<i64> = self
                    .layouts
                    .works()
                    .keys()
                    .copied()
                    .filter(|work| !drawn.contains(work) && !before.contains(work))
                    .collect();
                self.layouts.put_away(away);
                *self.drawn_before.borrow_mut() = drawn;
            }
        }
        let revived = self.layouts.revive()?;
        if self.layouts.poll_pools()? || revived {
            let windows = self.layouts.panes(common_lyt::WINDOW_CLASS);
            self.cursors.borrow_mut().track(windows)?;
        }
        let line_objects: HashSet<i64> = self.dialogue.borrow().line_objects().iter().collect();
        let screen = self.screen.borrow_mut().poll(&line_objects, true)?;
        // A message box's lines lead to a window typing into them before any sweep finds it.
        let lines: Vec<i64> = screen.message_lines.iter().copied().collect();
        self.dialogue.borrow_mut().watch(&lines);
        // The HP box is the battle reader's to say, whole and once it holds still.
        let battling = matches!(
            self.app.borrow().as_deref(),
            Some(BATTLE | CAPTURE_TUTORIAL)
        );
        let sides = self
            .battle
            .borrow_mut()
            .poll_battling(&screen.on_screen, battling)?;
        let cursors = self.cursors.borrow_mut().poll(&screen.on_screen)?;
        // Nor is it a cursor's: a list cursor stood over it as the battle opened, and "Rockruff7"
        // was said before "A wild Pikipek appeared!", the box not yet on screen (Kukui's tutorial).
        let mut cursors = cursors_off(cursors, |piece| self.battle.borrow().owns(piece));
        if self.app.borrow().as_deref() == Some(BATTLE) {
            cursors = self.action(cursors)?;
            cursors = self._confirming(cursors, &screen.on_screen)?;
        }
        // A chase ends with an item to say, whatever a screen's own rules then hold of it.
        self.cursor_said.set(!cursors.items.is_empty());
        let naming = self.naming()?;
        if naming {
            for item in &mut cursors.items {
                item.key = true;
            }
        }
        if self.shop.borrow().reads() {
            // A Mart's list: the shop's reader says the item under the cursor, which only a sweep
            // finds as the list opens; the cursor over the list would read its rows whole.
            let mut names: Vec<ScreenText> = Vec::new();
            for piece in &screen.on_screen {
                if self.layouts.name(piece.r#box)?.starts_with(shop::LIST_PANE) {
                    names.push(piece.clone());
                }
            }
            let mut prices: Vec<ScreenText> = Vec::new();
            for piece in &screen.on_screen {
                if self
                    .layouts
                    .name(piece.r#box)?
                    .starts_with(shop::PRICE_PANE)
                {
                    prices.push(piece.clone());
                }
            }
            *self.prices.borrow_mut() = shop::priced(&names, &prices);
            *self.shop_names.borrow_mut() =
                py::sorted_by_lt(names.iter().collect(), |a, b| -a.row < -b.row)
                    .into_iter()
                    .map(|piece| piece.r#box)
                    .collect();
            let rows: HashSet<i64> = names.iter().chain(&prices).map(|p| p.r#box).collect();
            *self.shop_rows.borrow_mut() = rows.clone();
            if !rows.is_empty() {
                // The rows are the shop reader's; the money, the count in the bag and the
                // description are the screen's, said as they change, as ORAS's are. The cursor
                // over the list stood over all of it, and none was said (spike 318, Route 1's
                // Mart).
                cursors = cursors_off(cursors, |piece| rows.contains(&piece.r#box));
            }
            self.shop_wanted
                .set(!rows.is_empty() && self.shop.borrow().showing().is_none());
        }
        // An entry's page is built as A opens it, mid-app, and read nothing until the next whole
        // sweep (Rowlet's, spike 317), so a blank Pokédex asks for one.
        self.blank
            .set(self.app.borrow().as_deref() == Some(POKEDEX) && screen.on_screen.is_empty());
        let places = if matches!(self.app.borrow().as_deref(), Some(POKEDEX | BOX_SEARCH)) {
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
                    .borrow()
                    .get(view)
                    .is_some_and(|&(_row, before)| scroll != before)
        });
        if places != *self.places.borrow() {
            *self.places.borrow_mut() = places.clone();
            (self.log)(&format!("lists: {}", lists::places_repr(&places)));
        }
        if self.app.borrow().as_deref() == Some(POKEDEX) && !naming {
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
                &mut self.held.borrow_mut(),
                &mut self.pages.borrow_mut(),
                items,
                entry,
                steady && places.is_empty(),
                self.chased.get(),
            )?;
            cursors.under.retain(|under| {
                under.len() <= WHOLE_LIST
                    || under.iter().filter(|p| py::isdigit(&p.text)).count() > 1
            });
        } else if !self.held.borrow().is_empty() || !self.pages.borrow().is_empty() {
            self.held.borrow_mut().clear();
            self.pages.borrow_mut().clear();
        }
        if self.app.borrow().as_deref() == Some(BOX_SEARCH) {
            cursors = self._rowed(cursors, &places, &screen.on_screen)?;
        } else {
            self.row_cursors.borrow_mut().clear();
            self.row_said.borrow_mut().clear();
        }
        // A list scrolling under its cursor brings rows on screen that are no item of the
        // cursor's: Box Search's said "Steel" as its types scrolled, and "F" as its letters jumped
        // to H (us_pc). Its layout's words coming on screen go unsaid while it scrolls.
        self.since_scroll.set(if scrolled {
            0
        } else {
            self.since_scroll.get() + i64::from(!self.chased.get())
        });
        let scrolling: HashSet<i64> = if self.app.borrow().as_deref() == Some(BOX_SEARCH)
            && self.since_scroll.get() < SCROLL_POLLS
        {
            cursors
                .under
                .iter()
                .flat_map(|under| under.iter().map(|piece| piece.root))
                .collect()
        } else {
            HashSet::new()
        };
        // The language choice's buttons are pictures, which only its own reader can name; the
        // other readers keep up with its screen but leave it to that reader.
        if !self.langselect.borrow().showing() {
            let texts: Vec<ScreenText> = screen
                .texts
                .iter()
                .filter(|text| {
                    !self.battle.borrow().owns(text)
                        && !self.shop_rows.borrow().contains(&text.r#box)
                        && !scrolling.contains(&text.root)
                })
                .cloned()
                .collect();
            let app = self.app.borrow().clone();
            let stats = if app.as_deref() == Some(BATTLE) {
                stat_rows(&screen.on_screen)
            } else {
                None
            };
            let mut texts = texts;
            if app.as_deref() == Some(BATTLE) {
                // A row with a gain is the panel's while it slides in, before it reads whole:
                // "HP" was said alone a poll ahead of it.
                let gaining: HashSet<i64> = screen
                    .on_screen
                    .iter()
                    .filter(|p| gain(&p.text))
                    .map(|p| p.parent)
                    .collect();
                texts.retain(|text| !gaining.contains(&text.parent));
            }
            // The summary turned back to its stats, from the memo drawn over them, says them as a
            // page turned to: nothing else left the top screen, and they came back unsaid. Read
            // as words come on screen are, labels with their values and the stats as one line.
            self.summary_pages
                .borrow_mut()
                .poll(app.as_deref() == Some(SUMMARY_APP))?;
            // Under the memo the stats page stays drawn, its layouts its own view's, and the
            // bottom screen's moves and Ability under a card, none of them shown and not heard as
            // another Pokémon is turned to: its stats and moves were said with its memo (us_pc).
            let memo = self.summary_pages.borrow().memo();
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
                let bottom: Vec<ScreenText> = screen
                    .on_screen
                    .iter()
                    .filter(|p| !p.top)
                    .cloned()
                    .collect();
                self._move_card(&bottom)?
            };
            let mut on_screen = screen.on_screen.clone();
            if !covered.is_empty() || card.is_some() {
                let shown = |piece: &ScreenText| -> Result<bool> {
                    Ok(!covered.contains(&piece.root)
                        && match card {
                            None => true,
                            Some(card) => !self._hangs_from(piece.r#box, card)?,
                        })
                };
                let mut kept: Vec<ScreenText> = Vec::new();
                for p in on_screen {
                    if shown(&p)? {
                        kept.push(p);
                    }
                }
                on_screen = kept;
                let mut kept: Vec<ScreenText> = Vec::new();
                for text in texts {
                    if shown(&text)? {
                        kept.push(text);
                    }
                }
                texts = kept;
            }
            let back: HashSet<i64> = screen
                .on_screen
                .iter()
                .filter(|p| p.top && self.summary_pages.borrow().back())
                .map(|p| p.root)
                .collect();
            let written: HashSet<i64> = texts.iter().map(|text| text.r#box).collect();
            texts.extend(
                screen
                    .on_screen
                    .iter()
                    .filter(|p| back.contains(&p.root) && !written.contains(&p.r#box))
                    .cloned(),
            );
            if let Some((said, boxes)) = stats {
                texts.retain(|text| !boxes.contains(&text.r#box));
                // Said once it has held a poll: the rows slide in one after another.
                if self.stats_seen.borrow().as_deref() == Some(said.as_str())
                    && self.stats_said.borrow().as_deref() != Some(said.as_str())
                {
                    *self.stats_said.borrow_mut() = Some(said.clone());
                    (self.log)(&format!("screen shown: {said}"));
                    self.speech.say(&said, Category::Screen);
                }
                *self.stats_seen.borrow_mut() = Some(said);
            }
            let texts = if app.as_deref() == Some(POKEDEX) {
                counted_rows(&texts)?
            } else if app.as_deref() == Some(BOX_APP) || app.as_deref() == Some(SUMMARY_APP) {
                let texts = if app.as_deref() == Some(SUMMARY_APP) && !self.stat_names.is_empty() {
                    chart_stats(&texts, &self.stat_names)
                } else {
                    texts
                };
                let mut texts =
                    labelled_rows(&types_after_moves(&texts, |r#box| self._move_name(r#box))?);
                if app.as_deref() == Some(BOX_APP) {
                    // The top screen is the panel alone, the slot's details, said once written
                    // whole (`box.BoxReader.details`).
                    let panel: Vec<ScreenText> =
                        on_screen.iter().filter(|p| p.top).cloned().collect();
                    let words: Vec<String> = panel.iter().map(|p| p.text.clone()).collect();
                    if self.r#box.borrow_mut().details(&words) {
                        self._box_panel(&panel);
                    }
                    on_screen.retain(|p| !p.top);
                    texts.retain(|text| !text.top);
                }
                texts
            } else {
                texts
            };
            let (chosen, title) = self.bag.borrow_mut().poll(&cursors)?;
            let (carried, polled) = self
                .bag_sort
                .borrow_mut()
                .poll(cursors, &screen.on_screen)?;
            let mut cursors = polled;
            if let Some(carried) = carried {
                (self.log)(&format!("bag sort: {carried}"));
                self.speech.say(&carried, Category::Menu);
            }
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
            let empty: Vec<i64> = self
                .bag
                .borrow()
                .empty
                .iter()
                .copied()
                .filter(|root| !over.contains(root))
                .collect();
            // The Bag list's rows are its cursor's (`bag.BagSource.lists`).
            let listed: Vec<ScreenText> = {
                let bag = self.bag.borrow();
                cursors
                    .under
                    .iter()
                    .flatten()
                    .filter(|piece| bag.lists.contains(&piece.root))
                    .cloned()
                    .collect()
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
            cursors.items = bag_items(&mut self.bag_words.borrow_mut(), items, &chosen);
            let cursors = self._plate(cursors, &screen.on_screen)?;
            let pocket = self.bag.borrow().pocket.clone();
            let texts = match pocket {
                // The pocket is the frame's title, and the game writes its word again at every
                // move, which read the money hung beside it as changed: "MONEY $36,112" with
                // every item (us_bag).
                Some(pocket) => texts
                    .into_iter()
                    .filter(|text| text.text != pocket)
                    .collect(),
                None => texts,
            };
            let texts = self._without_plates(texts)?;
            // A layout built again where it was is the one that was there, and a menu stays a
            // menu, as in ORAS.
            let mut roots = self.layouts.roots();
            roots.extend(self.layouts.buried());
            self.screen_announcer.borrow_mut().say(
                &screen,
                &cursors,
                &Heard {
                    lead: back,
                    ..Heard::new(texts, on_screen)
                },
                Some(&roots),
                None,
                Some(&chosen),
                title.as_deref(),
            )?;
        }
        let party = match &self.opponents {
            None => None,
            Some(opponents) => opponents.borrow_mut().poll()?,
        };
        if let Some(party) = party {
            (self.log)(&format!("battle party: {party}"));
            if !self.party_beeped {
                self.speech
                    .say(&own("battle-party", &[("count", &party)]), Category::Battle);
            } else if let Some(tones) = &self.tones {
                beeps(tones, party);
            }
        }
        self.announcements.borrow_mut().battlers(&sides);
        // Text written over a message window is held for a screen poll before it is said.
        self.announcements.borrow_mut().screen_polled();
        Ok(())
    }

    /// The cursors with the battle's action menu's chosen button as its cursor's item, from
    /// the menu's own choice while it takes input (`SunAnchors.chosen_action`), said by its
    /// button's name, `Btn_Fight` "fight", as Sun's cursor pane says it; and with no other cursor
    /// over the menu's layout. Ultra Sun's cursor is hidden, and a pane shown alone over the
    /// Pokémon's own button was taken for one: "Dart Lv.5 23/23" (us_meeting_hau).
    fn action(&self, cursors: CursorPoll) -> Result<CursorPoll> {
        // The menu keeps its state, taking input, with BAG chosen all the while the Bag is up,
        // and its button drawn a moment as the item's confirmation opened said "bag" again
        // (us_battle_bag). So with POKÉMON chosen under the party list, and the menu alone on
        // the view list for up to 0.2 s as one of the party's screens gave way to the next:
        // "pokémon" was said between the list, a Pokémon's Switch and Restore, and the Bag
        // Restore opens (us_battle_bag, filed again with six Pokémon).
        let chosen = match &self.anchors {
            Some(anchors) if self.over_since.get() >= OVER_FOLLOWS => {
                anchors.borrow().chosen_action()?
            }
            _ => None,
        };
        let placement = match chosen {
            None => None,
            Some((_view, pane)) => self.layouts.placement(pane)?,
        };
        let (Some((view, pane)), Some(placement)) = (chosen, placement) else {
            self.action_said.set(0);
            return Ok(cursors);
        };
        if !placement.shown {
            self.action_said.set(0);
            return Ok(cursors);
        }
        let mut cursors = cursors_off(cursors, |piece| piece.root == placement.root);
        let words = pane_words(&self.layouts.pane_name(pane)?);
        let Some(words) = words else {
            return Ok(cursors);
        };
        if pane == self.action_said.get() {
            return Ok(cursors);
        }
        let opened = self.action_said.get() == 0;
        self.action_said.set(pane);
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
    fn _confirming(&self, cursors: CursorPoll, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let view = match &self.anchors {
            None => 0,
            Some(anchors) => anchors.borrow().confirm_view.get(),
        };
        let data = if view != 0 {
            self.memory
                .read(view + CONFIRM_TEXTS, 4 * CONFIRM_BOXES)?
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
            self.confirm_seen.borrow_mut().clear();
            self.confirm_said.borrow_mut().clear();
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
        let held = words == *self.confirm_seen.borrow();
        *self.confirm_seen.borrow_mut() = words.clone();
        if pieces.is_empty() || !held || words == *self.confirm_said.borrow() {
            return Ok(cursors);
        }
        let opened = self.confirm_said.borrow().is_empty();
        *self.confirm_said.borrow_mut() = words;
        cursors.items.push(CursorItem::new(view, pieces, opened));
        Ok(cursors)
    }

    /// The cursors with the Bag's party plate under its cursor as an item of its own while
    /// the Bag asks which Pokémon (`bag.BagSource.plate`): its words, "Nyah Lv. 8 1/25", once the
    /// plate shows its Pokémon's name, as the plate chosen opens to; a plate still closing
    /// showed the last one's. Said as it changes, once its words read the same two polls
    /// running: the plate opening was caught half written, "Puka5 l" (us_bag).
    fn _plate(&self, cursors: CursorPoll, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let found = self.bag.borrow().plate()?;
        let held = match found {
            None => None,
            Some((_plates, _number, param)) => {
                pokemon::read(&*self.memory, &self.names, param, summary::SPECIES_MAX)?
            }
        };
        let (Some((plates, number, _param)), Some(held)) = (found, held) else {
            self.plate_said.borrow_mut().clear();
            self.plate_seen.borrow_mut().clear();
            return Ok(cursors);
        };
        let pane = format!("{}{number:02}", bag::PLATE_PANE);
        let mut under: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            if self._under(piece.r#box, &pane)? {
                under.push(piece.clone());
            }
        }
        let pieces = screen_order::by_rows(under);
        let words: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
        let steady = words == *self.plate_seen.borrow();
        *self.plate_seen.borrow_mut() = words.clone();
        if !steady || !words.contains(&held.nickname) || words == *self.plate_said.borrow() {
            return Ok(cursors);
        }
        let opened = self.plate_said.borrow().is_empty();
        *self.plate_said.borrow_mut() = words;
        let mut cursors = cursors;
        cursors.items.push(CursorItem::new(plates, pieces, opened));
        Ok(cursors)
    }

    /// Say the PC Box's top-screen panel as its slot's details, queued after it, as a screen
    /// rewritten is read: each value after its label, as one line.
    fn _box_panel(&self, panel: &[ScreenText]) {
        let pieces = labelled_rows(panel);
        let groups: Vec<String> = screen_order::panels_of(&pieces, &pieces, true)
            .iter()
            .map(|group| screen_order::join(group, self.pauses))
            .collect();
        let line = one_line(&groups);
        (self.log)(&format!("details: {line}"));
        self.speech.say(&line, Category::Screen);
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

    /// The cursors, each over a list said by the row the list itself shows under it
    /// (`lists.ListPlaces.row_pane`), once: a row passing under a cursor that does not move is
    /// said as the cursor's move, and a row the cursor seems over that is not the list's, put
    /// right. Box Search's types scrolled under a cursor that stood over "Poison" and then over
    /// "Psychic" while the list went from Ground to Fire, its top screen naming each (us_pc).
    fn _rowed(
        &self,
        cursors: CursorPoll,
        places: &IndexMap<i64, lists::Place>,
        on_screen: &[ScreenText],
    ) -> Result<CursorPoll> {
        let mut items = cursors.items.clone();
        for (&view, &(row, _scroll)) in places {
            let pane = self
                .lists
                .borrow_mut()
                .row_pane(view, row, |pane| self._pane_y(pane))?;
            let table = self.lists.borrow().panes(view);
            let mut over: Vec<CursorItem> = Vec::new();
            for item in &items {
                for &each in &table {
                    if self._hangs_from(item.pieces[0].r#box, each)? {
                        over.push(item.clone());
                        break;
                    }
                }
            }
            for item in &over {
                self.row_cursors.borrow_mut().insert(view, item.cursor);
            }
            let cursor = self.row_cursors.borrow().get(&view).copied();
            let mut hanging: Vec<ScreenText> = Vec::new();
            if let Some(pane) = pane {
                for piece in on_screen {
                    if self._hangs_from(piece.r#box, pane)? {
                        hanging.push(piece.clone());
                    }
                }
            }
            let pieces = screen_order::by_rows(hanging);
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
                let others: Vec<i64> = self
                    .row_cursors
                    .borrow()
                    .keys()
                    .copied()
                    .filter(|&other| other != view)
                    .collect();
                let closing: Vec<i64> = others
                    .iter()
                    .flat_map(|&other| self.lists.borrow().panes(other))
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
                            if self._hangs_from(piece.r#box, pane)? {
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
                self.row_said.borrow_mut().insert(view, words);
                continue;
            }
            // Its moves are its rows': mid-slide, no row stands under it, and the cursor's own
            // item is no row's.
            items.retain(|item| item.cursor != cursor || item.opened);
            if !pieces.is_empty() && self.row_said.borrow().get(&view) != Some(&words) {
                items.push(CursorItem::new(cursor, pieces, false));
                self.row_said.borrow_mut().insert(view, words);
            }
        }
        Ok(CursorPoll { items, ..cursors })
    }

    /// Where a pane stands up and down in its layout, as a list finds its rows: its own place
    /// and its parents' but the root's, added up (`lists.ListPlaces.row_pane`).
    fn _pane_y(&self, pane: i64) -> Result<Option<f64>> {
        let (mut total, mut at) = (0.0, pane);
        for _ in 0..MAX_DEPTH {
            let head = self.layouts.pane(at)?;
            let parent = u32(&head, common_lyt::PARENT)?;
            if parent == 0 {
                return Ok(Some(total));
            }
            total += f32(&head, lists::PANE_Y)?;
            at = parent;
        }
        Ok(None)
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

    /// Does the TextBox hang from the pane, at any depth?
    fn _hangs_from(&self, r#box: i64, pane: i64) -> Result<bool> {
        let mut at = r#box;
        for _ in 0..MAX_DEPTH {
            if at == pane {
                return Ok(true);
            }
            at = u32(&self.layouts.pane(at)?, common_lyt::PARENT)?;
            if at == 0 {
                return Ok(false);
            }
        }
        Ok(false)
    }

    /// The TextBox naming the move of the summary's move row (`summary.MOVE_ROW`) a pane hangs
    /// under, or None.
    fn _move_name(&self, pane: i64) -> Result<Option<i64>> {
        move_name(&self.layouts, pane)
    }

    /// The word on a Mart's list's row now: read afresh, as the list scrolls onto Quit.
    fn _shop_row(&self, row: i64) -> Result<String> {
        let names = self.shop_names.borrow().clone();
        if row < names.len() as i64 {
            self.screen.borrow().text_of(names[row as usize])
        } else {
            Ok(String::new())
        }
    }

    /// Whether a name entry is up: one of the `NAME_ENTRY` objects found is still one.
    fn naming(&self) -> Result<bool> {
        let entries = self.name_entries.borrow().clone();
        for at in entries {
            if self.names.of_object(at)?.as_deref() == Some(NAME_ENTRY) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The pieces, but for the name on the plate over a message window, which is said with
    /// the window's page (`talk`): the plates of the talk windows held, and the name the last
    /// page said was said with. A talk window not yet among those held had its page said as
    /// Kukui's and then its plate as screen text, "Kukui" (sun_kukui_catching_tutorial, and
    /// Hala's in sun_getting_starter).
    fn _without_plates(&self, texts: Vec<ScreenText>) -> Result<Vec<ScreenText>> {
        let windows = self.windows.borrow().clone();
        let mut plates: HashSet<String> = HashSet::new();
        for window in windows {
            plates.extend(self.speakers.name_for(window)?);
        }
        plates.extend(self.announcements.borrow().speaker());
        if plates.is_empty() {
            return Ok(texts);
        }
        let mut roots: HashSet<i64> = HashSet::new();
        let lines = self.dialogue.borrow().line_objects();
        for line in lines.iter() {
            if let Some(placement) = self.layouts.placement(line)? {
                roots.insert(placement.root);
            }
        }
        Ok(texts
            .into_iter()
            .filter(|text| !roots.contains(&text.root) || !plates.contains(&text.text))
            .collect())
    }

    /// Say the place when the player arrives in another: the house and the route outside are
    /// both "Route 1", so walking out of the door arrives nowhere new, as the game has it. By
    /// its name, not its line: Route 1's two zones have lines of their own, both "Route 1", and
    /// "Route 1" was said at every step over the line between them (sun_7.ctm, 2026-09-26).
    fn _arrive(&self, zone: i64) -> Result<()> {
        let Some(zones) = &self.zones else {
            return Ok(());
        };
        let Some(name) = zones.place(zone)? else {
            return Ok(());
        };
        if self.place.borrow().as_deref() == Some(name.as_str()) {
            return Ok(());
        }
        *self.place.borrow_mut() = Some(name.clone());
        self.screen_announcer.borrow_mut().place(&name, None);
        Ok(())
    }
}

/// `SunProfile._move_name`, a function of the layouts alone, which the screen reader's
/// `pictures`, built before the profile, asks too.
fn move_name(layouts: &Layouts, pane: i64) -> Result<Option<i64>> {
    let mut climbed = vec![pane];
    for _ in 0..summary::ICON_DEPTH {
        let at = u32(
            &layouts.pane(climbed[climbed.len() - 1])?,
            common_lyt::PARENT,
        )?;
        if at == 0 {
            return Ok(None);
        }
        climbed.push(at);
        let held = layouts.pane_name(at)?;
        if summary::MOVE_ROW.iter().any(|row| held.starts_with(row)) && climbed.len() > 3 {
            let row = match layouts.placement(pane)? {
                None => Vec::new(),
                Some(r#where) => layouts.children(r#where.root, climbed[2]),
            };
            for r#box in row {
                if layouts.pane_name(r#box)? == summary::ROW_NAME {
                    return Ok(Some(r#box));
                }
            }
            return Ok(None);
        }
    }
    Ok(None)
}

/// What the game calls the place an exit from `here` into `there` arrives in, or None when
/// it is the place the player is in already.
fn leads_to(zones: Option<&SunZones>, here: i64, there: i64) -> Result<Option<String>> {
    let Some(zones) = zones else {
        return Ok(None);
    };
    // By name: from Route 1's second zone the house's door was "door to Route 1", its
    // zone's place line not the second zone's, though both are "Route 1" (sun_7.ctm).
    let (ours, theirs) = (zones.place(here)?, zones.place(there)?);
    if ours.is_none() || theirs.is_none() || ours == theirs {
        return Ok(None);
    }
    Ok(theirs)
}

/// `name.rstrip(b"\0")`.
fn rstrip_nul(name: &[u8]) -> &[u8] {
    let end = name
        .iter()
        .rposition(|&byte| byte != 0)
        .map_or(0, |at| at + 1);
    &name[..end]
}

/// `c.islower()` for one character: its Lowercase property, as Python's is. Not in `py`.
fn is_lower(c: char) -> bool {
    c.is_lowercase()
}

/// `c.isupper()` for one character: its Uppercase property, as Python's is. Not in `py`.
fn is_upper(c: char) -> bool {
    c.is_uppercase()
}

/// Each word and number Sun draws touching on a row, two letters or more each, moved a glyph
/// apart so they are said apart: the Pokédex entry read "Height1'00"", "Weight3.3 lbs." and
/// "001Rowlet" (spike 318). A level mark and its number, one letter, stay one.
pub fn words_apart(found: IndexMap<i64, ScreenText>) -> Result<IndexMap<i64, ScreenText>> {
    let mut out = found.clone();
    for second in found.values() {
        let glyph = second.glyph;
        // Stacked at one place too: the summary's move panel draws Power and Accuracy so, and
        // "PowerAccuracy" was said.
        let before: Vec<&ScreenText> = found
            .values()
            .filter(|piece| {
                // `min(glyph, piece.glyph)`, the first unless the second is less.
                let least = if piece.glyph < glyph {
                    piece.glyph
                } else {
                    glyph
                };
                piece.root == second.root
                    && piece.glyph > 0.0
                    && !std::ptr::eq(*piece, second)
                    && piece.left <= second.left
                    && (piece.row - second.row).abs() < least
            })
            .collect();
        if glyph <= 0.0 || before.is_empty() {
            continue;
        }
        // Its own row's first: the entry's rows are closer than a glyph, and Height's value stood
        // left of Weight's, nearer than Weight; and of those the one ending nearest its start. A
        // row to the unit: Growl's "PP" stood a millionth off its number's row, its type icon on
        // it, and "PP40/40" was said (us_party).
        let mut keys: Vec<(i64, f64)> = Vec::new();
        for piece in &before {
            keys.push((
                py::round((piece.row - second.row).abs())?,
                (second.left - piece.right).abs(),
            ));
        }
        let (mut first, mut best) = (before[0], keys[0]);
        for (&piece, &key) in before.iter().zip(&keys).skip(1) {
            // Python's tuples: the first parts unless they differ by `!=`, then `<`.
            let less = if key.0 != best.0 {
                key.0 < best.0
            } else {
                key.1 < best.1
            };
            if less {
                first = piece;
                best = key;
            }
        }
        let (a, b) = (py::rstrip(&first.text), py::lstrip(&second.text));
        let (last, start) = (a.chars().last(), b.chars().next());
        let mixed = (last.is_some_and(py::is_alpha) && start.is_some_and(py::is_digit))
            || (last.is_some_and(py::is_digit) && start.is_some_and(py::is_alpha));
        let mixed = mixed || (last.is_some_and(is_lower) && start.is_some_and(is_upper));
        let gap = second.left - first.right;
        if a.chars().count() < 2
            || b.chars().count() < 2
            || !(-glyph < gap && gap < glyph)
            || !mixed
        {
            continue;
        }
        if first.picture && !second.picture {
            // The picture moved off the word, not the word off it: a move's type icon touches
            // "PP", and "PP" moved right ran into its number moved right of where "PP" was, "Tackle
            // Normal PP35/35" (us_battling_hau).
            let shift = first.right - second.left + glyph;
            out.insert(
                first.r#box,
                ScreenText {
                    left: first.left - shift,
                    right: first.right - shift,
                    ..first.clone()
                },
            );
        } else {
            out.insert(
                second.r#box,
                ScreenText {
                    left: first.right + glyph,
                    right: second.right + glyph,
                    ..second.clone()
                },
            );
        }
    }
    Ok(out)
}

/// The rows of a level-up's stats panel, a stat each.
pub const STAT_ROWS: usize = 6;
/// System text file 12's lines 19 to 24, the stats' names, HP to Speed, in Sun and Ultra Sun.
pub const STAT_NAMES: (i64, i64) = (12, 19);
/// The summary's pictures of the stats' names, in that order.
pub const STAT_PANE: &[u8] = b"ParamName_";

/// `p.text.startswith("+") and p.text[1:].strip().isdigit()`: a stat's gain, "+ 3".
fn gain(text: &str) -> bool {
    text.starts_with('+') && py::isdigit(py::strip(&text[1..]))
}

/// One row of a stats panel: its stat's name, what it says, and its pieces.
type StatRow = (ScreenText, String, Vec<ScreenText>);

/// A level-up's stats panel, read whole: six rows, each its own group of a stat's name, its
/// number and, before the totals, its gain, "+ 3". The panel slides in over the battle's menu
/// layout and only "HP" was said (Rowlet to Lv. 11, spike 318). Returns what it says, the rows
/// top down, "HP 35 + 3, Attack 14 + 1, ...", and its TextBoxes; None where no such panel is.
pub fn stat_rows(on_screen: &[ScreenText]) -> Option<(String, HashSet<i64>)> {
    let mut groups: IndexMap<(i64, i64), Vec<&ScreenText>> = IndexMap::new();
    for piece in on_screen {
        groups
            .entry((piece.root, piece.parent))
            .or_default()
            .push(piece);
    }
    let mut by_root: IndexMap<i64, Vec<StatRow>> = IndexMap::new();
    for (&(root, _parent), pieces) in &groups {
        let words: Vec<&ScreenText> = pieces
            .iter()
            .copied()
            .filter(|p| !p.text.chars().any(py::is_digit))
            .collect();
        let numbers: Vec<&ScreenText> = pieces
            .iter()
            .copied()
            .filter(|p| py::isdigit(&p.text))
            .collect();
        let gains: Vec<&ScreenText> = pieces.iter().copied().filter(|p| gain(&p.text)).collect();
        if words.len() != 1
            || numbers.len() != 1
            || gains.len() > 1
            || pieces.len() != 2 + gains.len()
        {
            continue;
        }
        let mut said: Vec<&str> = vec![&words[0].text, &numbers[0].text];
        said.extend(gains.iter().map(|p| p.text.as_str()));
        by_root.entry(root).or_default().push((
            words[0].clone(),
            said.join(" "),
            pieces.iter().map(|&p| p.clone()).collect(),
        ));
    }
    for rows in by_root.values() {
        // Six names in one column: the panel shares its layout with the party slot's name and
        // level, "Rowlet 10", and a party's slots stand in two columns. Six names of their own:
        // the Bag's party plates are six rows of "Lv." and a level, said "Lv. 5, Lv. 8, ..." as
        // a battle's Bag opened (us_battle_bag).
        for (name, _said, _pieces) in rows {
            let mut column: Vec<&StatRow> = rows
                .iter()
                .filter(|row| name.glyph > 0.0 && (row.0.left - name.left).abs() < name.glyph)
                .collect();
            let distinct: HashSet<&str> = column.iter().map(|row| row.0.text.as_str()).collect();
            if column.len() == STAT_ROWS && distinct.len() == STAT_ROWS {
                py::sort_by_lt(&mut column, |a, b| -a.0.row < -b.0.row);
                let said: Vec<&str> = column.iter().map(|row| row.1.as_str()).collect();
                let boxes: HashSet<i64> = column
                    .iter()
                    .flat_map(|row| row.2.iter().map(|p| p.r#box))
                    .collect();
                return Some((said.join(", "), boxes));
            }
        }
    }
    None
}

/// Glyphs under its label a value may stand: Exp. Points' 223 is 20 units, 1.4, under it.
pub const VALUE_BELOW: f64 = 2.5;
/// Glyphs a number may stand right of what it follows: HP's 15 is 3.3 past HP in the Box, and
/// the summary's Attack, round its chart, 4.6 past the trainer's name.
pub const NEAR: f64 = 3.5;

/// The summary's stats round its chart read as one line in the game's order, each name with
/// its number: "HP 9/24, Attack 13, Defense 10, Sp. Atk 13, Sp. Def 12, Speed 11". The names are
/// pictures (`STAT_PANE`), two side by side read as one, "Sp. Atk/Attack", each a row above or
/// below its number, and the numbers were said bare, "9/24 13 13 12 10 11" (Ultra Sun, spike 318).
/// `names` are the game's names for the stats, HP to Speed; `texts` as they are where the chart
/// is not all there.
pub fn chart_stats(texts: &[ScreenText], names: &[String]) -> Vec<ScreenText> {
    // (its name, x, row, the picture)
    let mut placed: Vec<(String, f64, f64, &ScreenText)> = Vec::new();
    for piece in texts {
        if !piece.picture {
            continue;
        }
        let parts: Vec<&str> = piece.text.split('/').collect();
        if !parts
            .iter()
            .all(|part| names.iter().any(|name| name == part))
        {
            continue;
        }
        let width = (piece.right - piece.left) / parts.len() as f64;
        for (i, part) in parts.iter().enumerate() {
            placed.push((
                part.to_string(),
                piece.left + width * (i as f64 + 0.5),
                piece.row,
                piece,
            ));
        }
    }
    let mut placed_names: Vec<&String> = placed.iter().map(|p| &p.0).collect();
    placed_names.sort();
    let mut wanted: Vec<&String> = names.iter().collect();
    wanted.sort();
    if placed_names != wanted {
        return texts.to_vec();
    }
    let root = placed[0].3.root;
    let texts_here: Vec<&ScreenText> = texts.iter().filter(|piece| piece.root == root).collect();
    let numbers: Vec<&ScreenText> = texts_here
        .iter()
        .copied()
        .filter(|piece| !piece.picture && py::isdigit(&piece.text))
        .collect();
    let mut used: HashSet<i64> = HashSet::new();
    let mut said: Vec<String> = Vec::new();
    for name in names {
        let (_name, x, row, _piece) = placed
            .iter()
            .find(|p| &p.0 == name)
            .expect("every name placed");
        let free: Vec<&ScreenText> = numbers
            .iter()
            .copied()
            .filter(|n| !used.contains(&n.r#box))
            .collect();
        if free.is_empty() {
            return texts.to_vec();
        }
        // `min(free, key=hypot(...))`: the first of equals.
        let key = |n: &ScreenText| py::hypot((n.left + n.right) / 2.0 - x, n.row - row);
        let mut head = free[0];
        for &n in &free[1..] {
            if key(n) < key(head) {
                head = n;
            }
        }
        // A number and what is drawn just right of it on its row: HP's "/" and its maximum.
        let mut value: Vec<&ScreenText> = vec![head];
        for piece in py::sorted_by_lt(texts_here.clone(), |a, b| a.left < b.left) {
            let last = value[value.len() - 1];
            if !std::ptr::eq(piece, last)
                && !piece.picture
                && !used.contains(&piece.r#box)
                && (piece.row - head.row).abs() < head.glyph / 2.0
                && 0.0 <= piece.left - last.right
                && piece.left - last.right < head.glyph
                && !piece.text.chars().any(py::is_alpha)
            {
                value.push(piece);
            }
        }
        used.extend(value.iter().map(|p| p.r#box));
        let joined: String = value.iter().map(|p| p.text.as_str()).collect();
        said.push(format!("{name} {joined}"));
    }
    let pictures: HashSet<i64> = placed.iter().map(|p| p.3.r#box).collect();
    let first = texts
        .iter()
        .find(|piece| pictures.contains(&piece.r#box))
        .expect("a picture placed");
    let line = ScreenText {
        text: said.join(", "),
        picture: false,
        ..first.clone()
    };
    texts
        .iter()
        .filter(|piece| {
            std::ptr::eq(*piece, first)
                || (!used.contains(&piece.r#box) && !pictures.contains(&piece.r#box))
        })
        .map(|piece| {
            if std::ptr::eq(piece, first) {
                line.clone()
            } else {
                piece.clone()
            }
        })
        .collect()
}

/// Each move row's type icon read straight after its move's name, which `move_of` gives for a
/// picture under a move row. Drawn under the name, it stands on the row of the Pokémon's name
/// across the page, and was read after that: "Dart Normal L9 Tackle PP35/35" (us_party).
pub fn types_after_moves(
    texts: &[ScreenText],
    move_of: impl Fn(i64) -> Result<Option<i64>>,
) -> Result<Vec<ScreenText>> {
    let boxes: HashSet<i64> = texts.iter().map(|text| text.r#box).collect();
    let mut out: Vec<ScreenText> = Vec::new();
    for text in texts {
        let name = if text.picture && text.follows == 0 {
            move_of(text.r#box)?
        } else {
            None
        };
        out.push(match name {
            Some(name) if boxes.contains(&name) => ScreenText {
                follows: name,
                ..text.clone()
            },
            _ => text.clone(),
        });
    }
    Ok(out)
}

/// Each piece read straight after the one left of it on its row (`ScreenText.follows`): the
/// PC Box's summary builds its labels first and its values after, and read them so, "Name Type OT
/// Rowlet rewq HP Attack ... 15/33 13 14" (spike 318).
pub fn labelled_rows(texts: &[ScreenText]) -> Vec<ScreenText> {
    let left_of = |piece: &ScreenText| -> Option<&ScreenText> {
        // `max(row, key=left, default=None)`: the first of equals.
        let mut best: Option<&ScreenText> = None;
        for other in texts {
            if other.root == piece.root
                && other.glyph > 0.0
                && piece.glyph > 0.0
                && other.left < piece.left
                && (other.row - piece.row).abs() < piece.glyph / 2.0
                && best.is_none_or(|best| other.left > best.left)
            {
                best = Some(other);
            }
        }
        best
    };
    let worded = |piece: &ScreenText| piece.text.chars().any(py::is_alpha);

    // A value follows its label, a word of its own group, and a number or a "/" what stands just
    // left of it: HP's 15 and 33 are a group of their own. The moves, a group each, beside Timid
    // and Overgrow, Sp. Atk right of Defense's 14, and the summary's stats round their chart, far
    // right of its labels, are read where they were built.
    //
    // The label just over a number with nothing left of it, where that label has nothing
    // right of it: the summary draws Exp. Points' and To Next Lv.'s on the rows under them.
    let above = |piece: &ScreenText| -> Option<&ScreenText> {
        // `min(over, key=..., default=None)`: the first of equals.
        let mut best: Option<&ScreenText> = None;
        for other in texts {
            if other.root == piece.root
                && worded(other)
                && other.left < piece.left
                && left_of(other).is_none()
                && 0.0 < other.row - piece.row
                && other.row - piece.row < VALUE_BELOW * piece.glyph
                && !texts
                    .iter()
                    .any(|value| left_of(value).is_some_and(|left| std::ptr::eq(left, other)))
                && best.is_none_or(|best| other.row - piece.row < best.row - piece.row)
            {
                best = Some(other);
            }
        }
        best
    };

    let mut out: Vec<ScreenText> = Vec::new();
    for piece in texts {
        let before = if piece.follows != 0 {
            None
        } else {
            left_of(piece)
        };
        match before {
            Some(before)
                if (worded(piece) && worded(before) && before.parent == piece.parent)
                    // A picture of words, the summary's types, beside a label of another group.
                    || (piece.picture
                        && worded(before)
                        && (before.picture || left_of(before).is_none()))
                    || (!worded(piece)
                        && (before.parent == piece.parent
                            || piece.left - before.right < NEAR * piece.glyph)) =>
            {
                out.push(ScreenText {
                    follows: before.r#box,
                    ..piece.clone()
                });
                continue;
            }
            _ => {}
        }
        if before.is_none()
            && piece.follows == 0
            && py::isdigit(&piece.text)
            && let Some(over) = above(piece)
        {
            out.push(ScreenText {
                follows: over.r#box,
                ..piece.clone()
            });
        } else {
            out.push(piece.clone());
        }
    }
    out
}

/// The Pokédex's rows of a name and two counts with the counts said as the cursor says them,
/// caught and seen: the menu as it opened read "Alola Pokédex 1 10 Melemele Pokédex 1 10"
/// (spike 318), and on its cursor "Alola Pokédex 1 caught 10 seen" (`_counted`).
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
        out.insert(
            caught.r#box,
            ScreenText {
                text: own("dex-caught", &[("count", &py::int_base10(&caught.text)?)]),
                ..caught.clone()
            },
        );
        out.insert(
            seen.r#box,
            ScreenText {
                text: own("dex-seen", &[("count", &py::int_base10(&seen.text)?)]),
                ..seen.clone()
            },
        );
    }
    Ok(texts
        .iter()
        .map(|piece| out[&piece.r#box].clone())
        .collect())
}

impl Profile for SunProfile {
    /// Take in what a sweep found.
    ///
    /// A sweep of the blocks the game has just allocated is partial: it says what is new and
    /// nothing of what is gone, so readers add what it found to what they know, and the layouts
    /// are looked over only when it brings new ones, as in ORAS (ADR-0034).
    fn track(&self, found: &Found) -> Result<()> {
        let adding = found.partial;
        let windows = found.of(&msgwin::CLASSES);
        let utils = found.of(&[talk::UTIL_CLASS]);
        {
            let mut held = self.windows.borrow_mut();
            *held = if adding {
                let fresh: Vec<i64> = windows
                    .iter()
                    .copied()
                    .filter(|window| !held.contains(window))
                    .collect();
                [held.clone(), fresh].concat()
            } else {
                windows.clone()
            };
        }
        {
            let mut held = self.utils.borrow_mut();
            *held = if adding {
                let fresh: Vec<i64> = utils
                    .iter()
                    .copied()
                    .filter(|util| !held.contains(util))
                    .collect();
                [held.clone(), fresh].concat()
            } else {
                utils
            };
        }
        self.dialogue.borrow_mut().track(&windows, adding);
        self.speakers.track(
            found.of(&[talk::CLASS]),
            adding,
            found.of(&[talk::EVENT]),
            talk::menu_window(found)?,
        );
        self.langselect
            .borrow_mut()
            .track(found.of(&[langselect::CLASS]), adding);
        self.shop
            .borrow_mut()
            .track(found.of(&[shop::CLASS, shop::FRAME]), adding);
        let boxed: Vec<i64> = r#box::CLASSES
            .iter()
            .flat_map(|&name| found.of(&[name]))
            .collect();
        self.r#box.borrow_mut().track(boxed, adding);
        self.battle
            .borrow_mut()
            .track(found.of(&[battle::GAUGE_CLASS]), adding)?;
        if let Some(opponents) = &self.opponents {
            opponents
                .borrow_mut()
                .track(found.of(&[battle::BALL_CLASS]), adding)?;
        }
        self.summary_types
            .track(found.of(&[summary::FRAME]), adding);
        self.lists.borrow_mut().track(found.of(&[lists::LIST_VIEW]));
        let entries = found.of(&[NAME_ENTRY]);
        let mut name_entries = self.name_entries.borrow_mut();
        if adding {
            let fresh: Vec<i64> = entries
                .into_iter()
                .filter(|at| !name_entries.contains(at))
                .collect();
            name_entries.extend(fresh);
        } else {
            *name_entries = entries;
        }
        drop(name_entries);
        self.apps
            .borrow_mut()
            .track(found.of(&[apps::MANAGER_CLASS]))?;
        // A layout's work has no class of its own; the DrawInfo embedded in it does.
        let works: Vec<i64> = found
            .of(&[common_lyt::DRAWINFO_CLASS])
            .into_iter()
            .map(|at| at - common_lyt::WORK_DRAWINFO)
            .collect();
        if adding {
            // A screen's pool is made before its layouts are built into it.
            self.layouts.watch_pools_in(&found.pages)?;
        }
        if !works.is_empty() || !adding {
            self.layouts.track(works)?;
            self.screen.borrow_mut().track(Vec::<i64>::new());
            let windows = self.layouts.panes(common_lyt::WINDOW_CLASS);
            self.cursors.borrow_mut().track(windows)?;
        }
        self.field.track(found);
        // Listing the field reads every model and actor: after a whole sweep, or when the blocks
        // just allocated held the field's own.
        if !adding || !found.of(&field::CLASSES).is_empty() {
            self.relist.set(true);
        }
        Ok(())
    }

    /// Whether another app has started since the last poll: the moment to sweep for its
    /// objects and learn the classes its module brings. One read a poll, and one more as a demo
    /// starts, for its number: the moment its scene's description starts. The GameManager's
    /// chains are followed after it (`_anchor`).
    fn poll_app(&self) -> Result<bool> {
        let started = self._poll_app()?;
        self.anchor(started)?;
        Ok(started)
    }

    /// Every app Sun starts is swept for as it builds: what ORAS's field coming back leaves
    /// alone was measured in ORAS alone (spike 134).
    fn app_sweep_wanted(&self) -> bool {
        true
    }

    /// Poll dialogue. Returns whether a page was said. The GameManager's chains are followed
    /// first, as they are with the app's poll: dialogue is polled between a whole sweep's
    /// chunks, and a talk window built while a walk went on was handed over after its first
    /// page, said with no speaker and its plate as screen text, "Hau" (sun_meeting_hau).
    fn poll_dialogue(&self) -> Result<bool> {
        self.anchor(false)?;
        let said = self.phase("dialogue", || {
            let utils = self.utils.borrow().clone();
            let held = talk::windows(&*self.memory, &self.names, utils, &msgwin::CLASSES)?;
            let new: Vec<i64> = {
                let windows = self.windows.borrow();
                held.into_iter()
                    .filter(|window| !windows.contains(window))
                    .collect()
            };
            if !new.is_empty() {
                let windows = {
                    let mut windows = self.windows.borrow_mut();
                    windows.extend(new);
                    windows.clone()
                };
                self.dialogue.borrow_mut().track(&windows, false);
            }
            let shown = self.dialogue.borrow_mut().poll()?;
            self.announcements.borrow_mut().pages(&shown)
        })?;
        if said && let Some(opponents) = &self.opponents {
            opponents.borrow_mut().paged();
        }
        // A first page waits for its speaker's name, so a scene follows the page as it is said.
        if let Some(scenes) = &self.scenes {
            let pages = self.announcements.borrow().said.clone();
            for page in pages {
                scenes.borrow_mut().heard(
                    page.index,
                    &page.text,
                    self.zone.get(),
                    &mut self.narrate(),
                )?;
            }
        }
        Ok(said)
    }

    /// Every tick: poll the language choice, a Poké Mart's list and the PC Box, and chase a
    /// cursor that has moved, the screen polled now and each tick until its item is said, at
    /// most `moved.CHASE` ticks. Returns whether it said anything or polled the screen.
    fn poll_menus(&self) -> Result<bool> {
        let said = self.phase("menus", || {
            let said = self.own_menus()?;
            if self.moved.borrow_mut().moved()? {
                self.chasing.set(CHASE);
            } else if !self.moved.borrow().chasing() {
                self.chasing.set(0);
            }
            Ok(said)
        })?;
        if self.chasing.get() == 0 {
            return Ok(said);
        }
        self.chased.set(true);
        let polled = self.poll_screen();
        self.chased.set(false);
        polled?;
        self.chasing.set(if self.cursor_said.get() {
            0
        } else {
            self.chasing.get() - 1
        });
        Ok(true)
    }

    /// Say what the screens show outside message windows: menus, their cursors, and the
    /// words a screen sets out, as ORAS's are said.
    fn poll_screen(&self) -> Result<()> {
        // A screen opened from the X menu frees the field's layouts and builds them again where
        // they were as it closes, and a layout found before it was built is taken in once it is,
        // its cursor with it: between the heaps' whole walks the save prompt's Yes and No, and the
        // X menu's, were read out whole with no cursor over them (sun_3.ctm, spike 123).
        self.phase("screen", || self._poll_screen())
    }

    /// Poll where the player is, say the place when it changes, and log what is around them
    /// when that changes. The listing reads every model and actor, so it is made only on a
    /// change of zone and after each sweep, not every poll.
    fn poll_field(&self) -> Result<()> {
        if let Some(scenes) = &self.scenes {
            scenes.borrow_mut().poll(&mut self.narrate())?;
        }
        let listing = self.phase("field", || {
            let Some(at) = self.field.poll()? else {
                return Ok(None);
            };
            self._arrive(at.zone)?;
            // The chase after Kukui's call ends on the field, which its last beats wait for.
            if self.zone.get() != Some(at.zone) {
                self.zone.set(Some(at.zone));
                if let Some(scenes) = &self.scenes {
                    scenes.borrow_mut().arrived(at.zone, &mut self.narrate())?;
                }
            }
            let same_zone = self
                .listed
                .borrow()
                .as_ref()
                .is_some_and(|listed| listed.0 == at.zone);
            if !self.relist.get() && same_zone {
                return Ok(None);
            }
            let at = self.field.interactables(&at)?;
            // A model left out, not yet told drawn or hidden, is listed as soon as its node can
            // be read, not at the next sweep, which on Mahalo Trail came 27 s on.
            self.relist.set(self.field.unsure());
            *self.people.borrow_mut() = at
                .interactables
                .iter()
                .filter(|item| item.move_model)
                .map(|item| (item.source, item.clone()))
                .collect();
            Ok(Some(at))
        })?;
        let Some(at) = listing else {
            return Ok(());
        };
        let mut items: Vec<(String, String, Option<(i64, i64)>)> = at
            .interactables
            .iter()
            .map(|item| {
                (
                    item.category.clone(),
                    item.kind.clone(),
                    if item.category == "people" {
                        None
                    } else {
                        Some(item.cell)
                    },
                )
            })
            .collect();
        // Strings and cells compare as Python's tuples do, and only a person's third is None, so
        // two keys that tie on the first two never put a None against a cell.
        items.sort();
        let listed = (at.zone, items);
        if self.listed.borrow().as_ref() == Some(&listed) {
            return Ok(());
        }
        *self.listed.borrow_mut() = Some(listed);
        (self.log)(&format!(
            "field: zone {:#x} at ({}, {})",
            at.zone, at.cell.0, at.cell.1
        ));
        let zone = at.zone;
        let called = |item: &Interactable| -> Result<Option<String>> {
            self.navigator.borrow().called(item, zone)
        };
        let destination = |item: &Interactable| self.navigator.borrow().destination(item, zone);
        for line in describe(&at, Some(&called), Some(&destination)) {
            (self.log)(&format!("field {}", line?));
        }
        Ok(())
    }

    /// Follow the player along a path they are walking, every poll while there is one, as in
    /// ORAS: a turn said at the field's fifth of a second is a step the player has taken past
    /// it. Nothing is read while there is none.
    fn poll_guidance(&self) -> Result<()> {
        if !self.navigator.borrow().guiding() {
            return Ok(());
        }
        let at = self.phase("guidance", || self.field.poll())?;
        if let Some(at) = at {
            self.navigator.borrow_mut().follow(&at)?;
        }
        Ok(())
    }

    /// Sample where each named cursor stands, every tick while there is one, as in ORAS. Sun's
    /// Nothing: Sun's footsteps are not measured (`gen6.field.footsteps`).
    fn poll_footsteps(&self) -> Result<()> {
        Ok(())
    }

    /// cursor reader has no layout files, so it knows no named cursor and nothing is read.
    fn poll_pointers(&self) -> Result<()> {
        if !self.cursors.borrow().sampling() {
            return Ok(());
        }
        self.phase("pointers", || {
            self.cursors.borrow_mut().sample(&*self.memory)
        })
    }

    /// Keep any name the player has just given, from a dialog on a thread of its own. And
    /// press again a key that waited for the zone the player arrived in to be set up, as ORAS
    /// does: out of Kukui's lab the keys went unanswered for seconds, each held while the
    /// field was unsure who is drawn and never pressed again.
    fn poll_renames(&self) -> Result<()> {
        self.navigator.borrow_mut().poll_renames()?;
        let held = self.navigator.borrow().held();
        if let Some(action) = held {
            self.phase("keys", || self.navigator.borrow_mut().press(&action))?;
        }
        Ok(())
    }

    /// Whether a reader needs something only a sweep finds: the gauge behind an HP box on
    /// screen, as in ORAS, the shop's object behind a Mart's list, asked once a list, or the
    /// layout of a Pokédex page nothing is read on, asked as it goes blank and every `REASK`
    /// polls after, as the battle's gauges are: Rowlet's page was built after the two sweeps its
    /// going blank brought.
    fn sweep_wanted(&self) -> Result<bool> {
        if !self.blank.get() {
            self.blank_asks.set(0);
        } else if self.blank_asks.get() < MAX_ASKS * (REASK + 1) {
            let due = self.blank_asks.get() % (REASK + 1) == 0;
            self.blank_asks.set(self.blank_asks.get() + 1);
            if due {
                return Ok(true);
            }
        }
        if self.shop_wanted.get() && !self.shop_asked.get() {
            self.shop_asked.set(true);
            return Ok(true);
        }
        if !self.shop_wanted.get() {
            self.shop_asked.set(false);
        }
        Ok(self.battle.borrow_mut().sweep_wanted())
    }

    /// Never: nothing of Sun and Moon's is timed so finely.
    fn sweep_held(&self, _now: f64) -> bool {
        false
    }

    /// Answer a navigation key, by name. In a phase of its own, so the field's burst of heads
    /// answers the listing's reads (`SunFieldReader._fetch`).
    fn press(&self, key: &str) -> Result<()> {
        self.phase("keys", || self.navigator.borrow_mut().press_key(key))
    }

    /// No screen of Sun and Moon has keys of its own yet.
    fn context(&self) -> Result<Option<&'static str>> {
        Ok(None)
    }
}
