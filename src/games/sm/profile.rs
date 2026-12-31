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
//! way on foot through the walls out of the ROM (`walls`). What each screen's own objects say of its
//! cursor is asked of `sources` alone.
//!
//! Bound by:
//! - ADR-0044: the screens' cursor sources are built and asked in `sources`, in the order its
//!   docstring keeps, and not wired in here.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::config::{
    Amie, DRAG_TOGGLE, HIDDEN_OFF, MantineSurf, Navigation, PARTY_BEEPS, PARTY_OFF, PokeFinder,
    Touch, Ui,
};
use crate::core::discovery::Found;
use crate::core::heaps::ReadEach;
use crate::core::keys::shifted;
use crate::core::memory::{self, Cache, Memory};
use crate::core::names::{FURNITURE, GamePlace, MODELS, Names, PERSONS};
use crate::core::pathfind::EIGHTHS;
use crate::core::rtti::{ClassNames, demangle};
use crate::core::speech::{Category, Speech};
use crate::core::tones::{Tones, sine, triangle, working};
use crate::core::touch::TouchScreen;
use crate::core::words::own;
use crate::games::common::announce::Announcements;
use crate::games::common::battle::{MAX_ASKS, REASK};
use crate::games::common::credits::Credits;
use crate::games::common::cursors::reader::CursorReader;
use crate::games::common::cursors::shared::cursors_off;
use crate::games::common::dialogue::DialogueReader;
use crate::games::common::feedback::{FeedbackSounds, WRONG_SOUND};
use crate::games::common::field::ground::{GALLOP, Ground, JET, ROCK_SMASH, STRENGTH, SURF};
use crate::games::common::field::guide::FieldSource;
use crate::games::common::field::keys::{
    Bindings, Contexts, DEFAULT_CONTEXTS, FINDER, MANTINE_SURF, PELAGO as PELAGO_KEYS,
    PELAGO_BEANS, ROLLER, STYLUS,
};
use crate::games::common::field::navigate::{self, Navigator};
use crate::games::common::field::pad::{ARRIVAL_QUIET, facing_tone};
use crate::games::common::field::things::{
    Field, Interactable, MODEL_SOURCE, Naming, place_source,
};
use crate::games::common::forms::form_names;
use crate::games::common::layout::Layouts;
use crate::games::common::lyt as common_lyt;
use crate::games::common::petting::{Moods, Petted, StylusKeys};
use crate::games::common::purse;
use crate::games::common::scenes::{Scene, Scenes};
use crate::games::common::screen::{self, Pictures, ScreenText, ScreenTextReader};
use crate::games::common::screen_announce::{Heard, ScreenAnnouncer, one_line};
use crate::games::common::screen_order;
use crate::games::common::session::{Profile, Ways};
use crate::games::common::touch::{ModeOptions, Target, Tone, TouchMode, Touching, default_touch};
use crate::games::sm::anchors::{NAME_ENTRY, SunAnchors};
use crate::games::sm::apps::{self, RunningApp};
use crate::games::sm::field::camera_regions::CameraSource;
use crate::games::sm::field::reader::{self as field, Fieldmap, SunFieldReader, Walls};
use crate::games::sm::field::zones::SunZones;
use crate::games::sm::finder::{self, Beeper, FinderReader};
use crate::games::sm::heaps::InMemory;
use crate::games::sm::images::Images;
use crate::games::sm::pelago::{PROCESS as PELAGO, Pelago};
use crate::games::sm::refresh::{
    CHOICE, PROCESS as REFRESH, Reads, Refresh, VIEW as REFRESH_VIEW, choosing,
};
use crate::games::sm::roller::{CHARJABUG, Roller};
use crate::games::sm::rom::clothes::Clothes;
use crate::games::sm::rom::gametext::{
    FORM_NAMES, LAPRAS_PADDLE, MACHAMP_SHOVE, MUDSDALE_GALLOP, SHARPEDO_JET, SPECIES, SunGameText,
    TAUROS_CHARGE,
};
use crate::games::sm::rom::text::SunText;
use crate::games::sm::rotom::{RotomEyes, SOUND as ROTOM_SOUND};
use crate::games::sm::screens::bag;
use crate::games::sm::screens::battle::{self, SunBattleReader, SunOpponentsParty};
use crate::games::sm::screens::beans;
use crate::games::sm::screens::r#box;
use crate::games::sm::screens::langselect::{self, LangSelectReader};
use crate::games::sm::screens::moved::CHASE;
use crate::games::sm::screens::ride::Rides;
use crate::games::sm::screens::shop;
use crate::games::sm::screens::sources::CursorSources;
use crate::games::sm::screens::summary;
use crate::games::sm::screens::xmenu::MenuMarks;
use crate::games::sm::screens::{lists, party};
use crate::games::sm::surf::{self, Sounder, SurfReader};
use crate::games::sm::talk::{self, Speakers};
use crate::games::sm::touch_targets::SunTouchTargets;
use crate::games::sm::{SUN_LAYOUT, VersionLayout, lyt, msgwin};
use crate::py::{self, Log, Result};

/// Message windows, the talk windows and utils that name their speakers, the script event that
/// names whoever was spoken to with A and the field menu Rotom speaks in, the Poké Finder's event
/// (`finder`), the language choice, and layout works through the DrawInfo each embeds, as in ORAS:
/// every TextBox and cursor on screen is under a layout's tree. The field's:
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
        r#box::FRAME,
        common_lyt::DRAWINFO_CLASS,
    ]);
    classes.extend(field::CLASSES);
    classes.extend([
        apps::MANAGER_CLASS,
        battle::GAUGE_CLASS,
        battle::BALL_CLASS,
        summary::FRAME,
        NAME_ENTRY,
        finder::EVENT,
    ]);
    classes
}

/// Without a message window class there is nothing to read: not this game, or not this version.
pub const REQUIRED: [&str; 2] = msgwin::CLASSES;
/// Seconds between follows of the GameManager's chains (`anchors`), and at once as an app starts,
/// as gen 6 follows its app's, or as the Bag draws a layout not known (`_poll_screen`).
pub const ANCHOR_EVERY: f64 = 0.2;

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
    pub zones: Option<Arc<SunZones>>,
    pub named: Option<Arc<Names>>,
    /// None is `DEFAULT_BINDINGS`.
    pub keys: Option<Bindings>,
    pub walls: Option<Rc<dyn Walls>>,
    /// Python's `phases`: the cache whose `phase` each poll opens. None is `nullcontext`, no phase.
    pub phases: Option<Arc<dyn Cache>>,
    pub read_each: Option<ReadEach>,
    /// pa3ds's own words for the cutscenes, by demo (`scenes::load`).
    pub scenes: Vec<Scene>,
    /// Each beat's words by its id (`Described.said`); None words none.
    pub said: Option<Rc<dyn Fn(&str) -> Option<String>>>,
    pub game_text: Option<Arc<SunGameText>>,
    /// None is `SUN_LAYOUT`.
    pub layout: Option<VersionLayout>,
    /// `[pa3ds.extras] hidden_items`; None is `HIDDEN_OFF`.
    pub hidden_items: Option<String>,
    /// `[pa3ds.extras] puzzle_aid`.
    pub puzzle_aid: bool,
    pub tones: Option<Rc<Tones>>,
    pub types: Option<summary::Types>,
    pub game_manager: Option<i64>,
    pub now: Option<Arc<dyn Memory>>,
    pub cameras: Option<Arc<dyn CameraSource>>,
    pub works: Option<field::Works>,
    pub clothes: Option<Rc<Clothes>>,
    pub ways: Option<Ways>,
    /// Whether a player is at the keys (`Guide.seek`).
    pub played: bool,
    /// None is `DEFAULT_CONTEXTS`.
    pub contexts: Option<Contexts>,
    /// `[pa3ds.finder]`; None is its default.
    pub poke_finder: Option<PokeFinder>,
    /// `[pa3ds.mantine_surf]`; None is its default.
    pub mantine_surf: Option<MantineSurf>,
    pub credits: Option<Credits>,
    /// None is `default_touch`.
    pub touch: Option<Touch>,
    pub touch_screen: Option<Rc<dyn TouchScreen>>,
    pub census: bool,
    /// `[pa3ds.amie]`; None is its default.
    pub amie: Option<Amie>,
    pub drawn: Option<Reads>,
    /// None plays none.
    pub sounds: Option<Rc<FeedbackSounds>>,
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
    contexts: Contexts,
    pub(crate) credits: Option<RefCell<Credits>>,
    /// What the credits were last told runs (`follow_credits`).
    credited: RefCell<Option<String>>,
    memory: Arc<dyn Memory>,
    /// What P's ways at each listing are read inside, or None where they are not logged
    /// (`app.Settings.ways`).
    ways: Option<Ways>,
    phase: Option<Arc<dyn Cache>>,
    names: Arc<ClassNames>,
    speech: Rc<Speech>,
    log: Log,
    pub layouts: Rc<Layouts>,
    pub dialogue: RefCell<DialogueReader>,
    pub summary_types: Rc<summary::SummaryTypes>,
    pub pictures: Rc<summary::Pictures>,
    /// Shared with the cursor sources, which read a Mart's rows afresh through it.
    pub screen: Rc<RefCell<ScreenTextReader>>,
    pub cursors: Rc<RefCell<CursorReader>>,
    pub screen_announcer: RefCell<ScreenAnnouncer>,
    pub speakers: Rc<Speakers>,
    pub announcements: Rc<RefCell<Announcements>>,
    pub langselect: RefCell<LangSelectReader>,
    /// The class of the app running, as `poll_app` last learnt it. Shared with the dialogue's
    /// `says_retyped` and the cursor sources' `app`.
    pub(crate) app: Rc<RefCell<Option<String>>>,
    stats_seen: RefCell<Option<String>>,
    /// A level-up's stats panel as the last poll read it, and as it was last said.
    stats_said: RefCell<Option<String>>,
    pauses: bool,
    /// The Pokédex is running with nothing on screen read: a page whose layout no sweep has
    /// found yet.
    pub(crate) blank: Cell<bool>,
    /// Polls the Pokédex has been blank, asking a sweep every `REASK` of them.
    blank_asks: Cell<i64>,
    pub battle: RefCell<SunBattleReader>,
    pub opponents: Option<RefCell<SunOpponentsParty>>,
    tones: Option<Rc<Tones>>,
    /// Shared with the Bag's source, which asks it for the process running.
    pub apps: Rc<RefCell<RunningApp>>,
    pub anchors: Option<Rc<RefCell<SunAnchors>>>,
    /// When the GameManager's chains were last followed.
    anchored: Cell<f64>,
    /// When the last poll of the running app began, as `anchor` read the clock: the field
    /// times the camera's turns by it, where a read of its own each poll would be one more than
    /// a tape holds. Shared with the field reader's clock.
    pub now: Rc<Cell<f64>>,
    /// Every screen's cursor source, the Mart's, the PC Box's, the Bag's, the lists', a
    /// battle's menus' and the summary's pages, asked in their order (`sources`, ADR-0044).
    pub sources: Rc<RefCell<CursorSources>>,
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
    /// The Bag's works drawn that no layout is known by, though the chains were followed for
    /// them: each is followed for once (`_poll_screen`).
    unknown: RefCell<HashSet<i64>>,
    pub scenes: Option<RefCell<Scenes>>,
    /// The message windows read: the last sweep's, and any a util has held since.
    windows: RefCell<Vec<i64>>,
    utils: RefCell<Vec<i64>>,
    zones: Option<Arc<SunZones>>,
    pub field: Rc<SunFieldReader>,
    /// The Poké Finder's view, its compass turned as the field's is (spike 347).
    pub finder: RefCell<FinderReader>,
    pub eyes: Option<Rc<RotomEyes>>,
    marks: Rc<MenuMarks>,
    pub surf: RefCell<SurfReader>,
    works: Option<field::Works>,
    pub roller: RefCell<Roller>,
    /// The game's own sounds beside Rotom's eyes, touch mode's drags and the stylus's edges.
    sounds: Rc<FeedbackSounds>,
    /// The bottom screen's buttons, where a screen needs a touch, and Poké Pelago's beans and
    /// Pokémon, walked and tapped on the player's keys as in gen 6 (ADR-0009): Python's
    /// `self.touch` is the navigator's `touch`, which it owns here.
    pub pelago: Option<Rc<Pelago>>,
    /// Pokémon Refresh's own keys, the arrows that move the stylus.
    stylus: Option<Rc<RefCell<StylusKeys>>>,
    refresh: Option<Rc<RefCell<Refresh>>>,
    /// What is said in Pokémon Refresh at each poll.
    petting: Vec<Petting>,
    /// The names `census` last logged, or None where it logs nothing.
    census: RefCell<Option<Vec<String>>>,
    pub navigator: RefCell<Navigator>,
    /// The name of the place the player was last polled in.
    place: RefCell<Option<String>>,
    /// The part of it pa3ds names that was last said, or None since the player left it.
    part: RefCell<Option<String>>,
    /// The zone the player was last polled in.
    zone: Rc<Cell<Option<i64>>>,
    /// The eighth clockwise from north up walked when last known, kept while an event holds
    /// the player; None off the field.
    facing: Cell<Option<i64>>,
    /// When the facing may next be toned, `ARRIVAL_QUIET` after the player arrives in a zone,
    /// an app starts or the field comes back.
    quiet: Cell<f64>,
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

/// `reader.poll(app)` of one of `SunProfile`'s petting readers, `Refresh`, `StylusKeys` or `Moods`,
/// each handed touch mode, which Python's keep.
type Petting =
    Box<dyn Fn(Option<&str>, &mut dyn Touching) -> Result<Vec<(String, String, Option<Category>)>>>;

/// The cursor sources, for the readers they are built after: Python's lambdas look `self.sources`
/// up as they are called.
type Later = Rc<OnceCell<Weak<RefCell<CursorSources>>>>;

/// What `ask` makes of the cursor sources, nothing else holding them while the screen's words or
/// the cursors are read.
fn of_sources<R>(later: &Later, ask: impl FnOnce(&CursorSources) -> R) -> R {
    let sources = later
        .get()
        .and_then(Weak::upgrade)
        .expect("the profile holds its sources");
    let sources = sources.borrow();
    ask(&sources)
}

/// `SunProfile._place_named`: what a slot on a map is called behind the player's names: the game's
/// own word, then the shipped name of the one person whose record the slot is, by the shared script
/// they run (`names.PERSONS`), ahead of the name of everyone drawn as they are.
fn place_named(named: &Names, zones: Option<&SunZones>, game_text: Arc<SunGameText>) -> GamePlace {
    let cases = named.words(PERSONS);
    let mut persons: IndexMap<(i64, i64), String> = IndexMap::new();
    for record in zones
        .iter()
        .flat_map(|zones| zones.areas.values())
        .flat_map(|area| area.people.iter().flatten())
    {
        if let Some(zone) = record.zone
            && let Some(said) = cases.get(&record.script)
        {
            let source =
                place_source(MODEL_SOURCE, record.number).expect("a record's number is a u16");
            persons.insert((zone, source), said.clone());
        }
    }
    Arc::new(move |zone, slot| {
        game_text
            .place(zone, slot)
            .filter(|said| !said.is_empty())
            .or_else(|| persons.get(&(zone, slot)).cloned())
    })
}

/// `SunProfile._spoken_to`: what the field's listing calls the person on this move model, or
/// None for nobody listed or nobody named.
fn spoken_to(
    people: &RefCell<IndexMap<i64, Interactable>>,
    zone: &Cell<Option<i64>>,
    spoke: &Cell<Option<(i64, Option<Naming>)>>,
    naming: Option<&Arc<navigate::Naming>>,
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
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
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
    /// `cameras` are the ROM's camera regions, which P says each leg of a way by
    /// (`SunFieldReader`), and `works` the save's event works, which say whether a gate's paint
    /// is still wet. `ways` is what P's ways at each listing are read inside, or None where
    /// they are not logged (`app.Settings.ways`). `contexts` are the keys of a screen with
    /// keys of its own, the Poké Finder's alone in Sun (`keys.FINDER`), and `poke_finder` how the
    /// Finder is heard (`[pa3ds.finder]`), `mantine_surf` how Mantine Surf is
    /// (`[pa3ds.mantine_surf]`), and `puzzle_aid` is `[pa3ds.extras]`'s. `credits` is what of the
    /// credits the player wants unsaid (`[pa3ds.ui]`). `touch` is how touch mode's keys walk
    /// (`[pa3ds.touch]`), `touch_screen` what it taps on, None in a replay, and `census` logs its
    /// targets as they change (`census`). `amie` is how Pokémon Refresh is described, as
    /// Pokémon-Amie is (`[pa3ds.amie]`), and `drawn` reads its picture of parts (`refresh`).
    pub fn with(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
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
            puzzle_aid,
            tones,
            types,
            game_manager,
            now,
            cameras,
            works,
            clothes,
            ways,
            played,
            contexts,
            poke_finder,
            mantine_surf,
            credits,
            touch,
            touch_screen,
            census,
            amie,
            drawn,
            sounds,
        } = options;
        // The layout readers follow pointers down each layout's tree to its words, a pointer out
        // of Sun's memory read as zeros.
        let in_memory = Arc::new(InMemory::new(memory.clone()));
        let panes: Arc<dyn Memory> = in_memory.clone();
        let layouts = Rc::new(Layouts::with_burst(
            panes.clone(),
            names.clone(),
            lyt::SHAPE,
            None,
            Some(Rc::new(move |reads: &[(i64, i64)]| {
                in_memory.read_each(reads)
            })),
        ));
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
                Rc::new(move || app.borrow().as_deref() != Some(apps::OPTIONS))
            },
        );
        // Menus and screens are ORAS's readers over Sun's panes: the words each TextBox on screen
        // shows, and the item under each cursor (spike 112).
        let summary_types = Rc::new(summary::SummaryTypes::with(
            panes.clone(),
            names.clone(),
            types.clone(),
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
        let images = Rc::new(Images::new(panes.clone(), names.clone(), layouts.clone()));
        let later: Later = Rc::default();
        let pictures = Rc::new(summary::Pictures::new(
            layouts.clone(),
            {
                // Python's `self.screen.text_of`: the screen reader's own layouts and memory,
                // as the reader is held while it asks this.
                let (layouts, screen_memory) = (layouts.clone(), panes.clone());
                Rc::new(move |r#box| screen::text_of(&layouts, screen_memory.as_ref(), r#box))
            },
            text.clone(),
            types.as_ref(),
            summary_types.clone(),
            images.clone(),
            {
                let later = later.clone();
                Rc::new(move || of_sources(&later, |sources| sources.r#box.holds.borrow().clone()))
            },
        ));

        // The Bag's pockets are titles its frame says (`bag`), each left unsaid on the screen.
        let mut screen = ScreenTextReader::with_pictured(
            panes.clone(),
            names.clone(),
            layouts.clone(),
            msgwin::CLASSES.iter().map(|c| c.to_string()).collect(),
            text.as_ref()
                .and_then(|text| text.line(lyt::LEVEL_WORDS.0, lyt::LEVEL_WORDS.1)),
            Some({
                let pictures = pictures.clone();
                Rc::new(move |pane| pictures.name(pane)) as Pictures
            }),
            Rc::new(summary::pictured),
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
        screen.set_alone(
            summary::BANNERS
                .iter()
                .map(|name| String::from_utf8_lossy(name).into_owned())
                .collect(),
        );
        let ui = ui.unwrap_or_default();
        let gap = if ui.pauses { ", " } else { " " };
        let anchors = game_manager.map(|game_manager| {
            Rc::new(RefCell::new(SunAnchors::with(
                memory.clone(),
                names.clone(),
                game_manager,
                layout.unwrap_or(SUN_LAYOUT),
            )))
        });
        let view_of = |view: fn(&SunAnchors) -> &Cell<i64>| -> Rc<dyn Fn() -> i64> {
            let anchors = anchors.clone();
            Rc::new(move || match &anchors {
                None => 0,
                Some(anchors) => view(&anchors.borrow()).get(),
            })
        };
        let rides = Rc::new(Rides::new(
            panes.clone(),
            layouts.clone(),
            view_of(|anchors| &anchors.ride_view),
            layout.unwrap_or(SUN_LAYOUT).ride_arrows,
            gap,
        ));
        let marks = Rc::new(MenuMarks::new(
            panes.clone(),
            layouts.clone(),
            view_of(|anchors| &anchors.icons_view),
            layout.unwrap_or(SUN_LAYOUT).menu_save,
            gap,
        ));
        screen.set_reworded({
            let (pictures, layouts, images) = (pictures.clone(), layouts.clone(), images.clone());
            let (app, later) = (app.clone(), later.clone());
            let (rides, marks) = (rides.clone(), marks.clone());
            // Words apart, and the pictures hung from panes of their own their
            // panel's (`summary.Pictures.reworded`), and a Mart's count with its label.
            // Poké Pelago's numbers are named by what each counts (`beans`), and where Refresh
            // chooses another Pokémon each number is a row of pictures (`refresh.choosing`).
            Rc::new(move |found| {
                if app.borrow().as_deref() == Some(PELAGO) {
                    of_sources(&later, |sources| {
                        sources.beans.reworded(found, Some(&*images))
                    })
                } else if app.borrow().as_deref() == Some(CHOICE) {
                    choosing(&layouts, found)
                } else {
                    let found = summary::under_ribbon(&layouts, lyt::words_apart(found)?)?;
                    let found = shop::in_bag(&layouts, pictures.reworded(found)?)?;
                    marks.reworded(rides.reworded(r#box::searched(&layouts, found))?)
                }
            })
        });
        let cursors = CursorReader::with_buttons(
            layouts.clone(),
            names.clone(),
            None,
            true,
            Some(Rc::new(move |picture| images.words(picture))),
            None,
            None,
            None,
            Rc::new(|| false),
            {
                let later = later.clone();
                Rc::new(move || of_sources(&later, CursorSources::buttons))
            },
            {
                let later = later.clone();
                Rc::new(move || of_sources(&later, CursorSources::naming))
            },
        );
        let screen_announcer =
            ScreenAnnouncer::with_clocks(speech.clone(), log.clone(), ui.pauses, None, true);
        let people: Rc<RefCell<IndexMap<i64, Interactable>>> = Rc::default();
        let spoke: Rc<Cell<Option<(i64, Option<Naming>)>>> = Rc::default();
        let zone: Rc<Cell<Option<i64>>> = Rc::default();
        // The navigator's, built below: Python's `_spoken_to` asks `self.navigator`.
        let naming: Rc<OnceCell<Arc<navigate::Naming>>> = Rc::default();
        let rotom = game_text
            .as_ref()
            .and_then(|game_text| game_text.species_name(talk::ROTOM));
        let speakers = Rc::new(Speakers::with(
            memory.clone(),
            names.clone(),
            {
                let (people, spoke, zone, naming) =
                    (people.clone(), spoke.clone(), zone.clone(), naming.clone());
                Rc::new(move |model| spoken_to(&people, &zone, &spoke, naming.get(), model))
            },
            rotom.clone(),
        ));
        let forms = match (&text, &types) {
            (Some(text), Some(types)) => {
                let species = text.lines(SPECIES);
                form_names(
                    &text.lines(FORM_NAMES),
                    &types.forms(species.len() as i64 - 1),
                    &species,
                )
            }
            _ => IndexMap::new(),
        };
        let battle =
            SunBattleReader::new(panes.clone(), names.clone(), layouts.clone(), forms, gap);
        // A battle shows no plate: its pages are said as they come, its question before the menu
        // under it (us_battling_hau), but after the HP a gauge is still counting to.
        let announcements = Rc::new(RefCell::new(Announcements::with(
            speech.clone(),
            log.clone(),
            Some({
                let speakers = speakers.clone();
                Rc::new(move |window| speakers.name_for(window))
            }),
            true,
            Some({
                let app = app.clone();
                Rc::new(move || app.borrow().as_deref() == Some(apps::BATTLE))
            }),
            Some({
                let settling = battle.settling.clone();
                Rc::new(move || settling.get())
            }),
            ui.trainer_party == PARTY_BEEPS,
            tones.clone(),
        )));
        // The scenes the game shows without words, described where the player asks and Sun has
        // descriptions in their language, each over the demo it plays as (ADR-0038).
        let scenes = (ui.descriptions && !scenes.is_empty()).then(|| {
            RefCell::new(Scenes::new(
                scenes,
                said.unwrap_or_else(|| Rc::new(|_message: &str| None)),
                Rc::new(|| Ok(py::time::monotonic())),
                works.clone().unwrap_or_else(|| Rc::new(|_number| Ok(None))),
            ))
        });
        let langselect = LangSelectReader::new(
            memory.clone(),
            names.clone(),
            text.clone(),
            layout.unwrap_or(SUN_LAYOUT),
        );
        // The HP box is the battle reader's to say, from the gauges behind its panels (spike 124).
        // How many Pokémon a trainer has, from the balls of its tray, said or beeped as the
        // player chose, as in gen 6.
        let opponents = (ui.trainer_party != PARTY_OFF).then(|| {
            RefCell::new(SunOpponentsParty::new(
                panes.clone(),
                names.clone(),
                layouts.clone(),
            ))
        });
        let running = Rc::new(RefCell::new(RunningApp::new(memory.clone(), names.clone())));
        // What the readers read, followed from the GameManager as the game reaches it, where a
        // sweep found it seconds on: the X menu's util waited for the next whole sweep (spike 325).
        // Every screen's cursor source, the Mart's, the PC Box's, the Bag's, the lists', a
        // battle's menus' and the summary's pages, asked in their order (`sources`, ADR-0044).
        let screen = Rc::new(RefCell::new(screen));
        let cursors = Rc::new(RefCell::new(cursors));
        let sources = Rc::new(RefCell::new(CursorSources::new(
            memory.clone(),
            names.clone(),
            layouts.clone(),
            screen.clone(),
            cursors.clone(),
            text.clone(),
            layout.unwrap_or(SUN_LAYOUT),
            running.clone(),
            anchors.clone(),
            {
                let summary_types = summary_types.clone();
                Rc::new(move || summary_types.frame())
            },
            {
                let app = app.clone();
                Rc::new(move || app.borrow().clone())
            },
            log.clone(),
            ui.pauses,
            now,
        )));
        let _ = later.set(Rc::downgrade(&sources));
        // The field: the player's zone and cell and what is around them (spike 113), walked by
        // ORAS's navigator, and P's way found through the walls out of the ROM (spike 114).
        // Without them, P says where the thing is and that no way is known.
        // The field times the camera's turns by when the running app's poll began (`now`).
        let polled_at = Rc::new(Cell::new(0.0));
        let routes = walls.is_some();
        let named = named.unwrap_or_else(|| Arc::new(Names::default()));
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names.clone(),
            zones.clone(),
            walls,
            read_each,
            layout.unwrap_or(SUN_LAYOUT),
            hidden_items.as_deref().unwrap_or(HIDDEN_OFF),
            named.words(FURNITURE),
            named.words(MODELS),
            anchors.as_ref().map(|anchors| {
                let anchors = anchors.clone();
                Rc::new(move || anchors.borrow().fieldmap()) as Fieldmap
            }),
            anchors.as_ref().map(|anchors| {
                let anchors = anchors.clone();
                Rc::new(move || anchors.borrow().held()) as field::Held
            }),
            anchors.as_ref().map(|anchors| {
                let anchors = anchors.clone();
                Rc::new(move || anchors.borrow().holding.get()) as field::Holding
            }),
            cameras,
            works.clone(),
            {
                let polled_at = polled_at.clone();
                Rc::new(move || polled_at.get())
            },
        );
        let script = anchors.as_ref().map(|anchors| {
            let anchors = anchors.clone();
            Rc::new(move || anchors.borrow().script()) as field::Script
        });
        let reader = reader
            .with_castle(script, puzzle_aid)
            .with_plaza(text.clone(), clothes);
        let reader = Rc::new(reader);
        // The Poké Finder's view, its compass turned as the field's is (spike 347).
        let heard = poke_finder.unwrap_or_default();
        let finder = FinderReader::new(
            memory.clone(),
            names.clone(),
            {
                let game_text = game_text.clone();
                Rc::new(move |number| game_text.as_ref()?.species_name(number))
            },
            {
                let reader = reader.clone();
                Rc::new(move || reader.turn())
            },
            tones.clone().map(|tones| tones as Rc<dyn Beeper>),
            &heard.feedback,
            &heard.directions,
        );
        let surf = SurfReader::new(
            memory.clone(),
            {
                let game_text = game_text.clone();
                Rc::new(move |number| game_text.as_ref()?.species_name(number))
            },
            {
                let game_text = game_text.clone();
                Rc::new(move |line| {
                    match game_text
                        .as_ref()
                        .and_then(|game_text| game_text.text.as_ref())
                    {
                        None => Ok(None),
                        Some(text) => text.line(surf::MOVES_FILE, Some(line)),
                    }
                })
            },
            tones.clone().map(|tones| tones as Rc<dyn Sounder>),
            &mantine_surf.unwrap_or_default().feedback,
            works.clone().unwrap_or_else(|| Rc::new(|_flag| Ok(None))),
        );
        let roller = Roller::new(
            layout.unwrap_or(SUN_LAYOUT).roller,
            works.clone(),
            game_text
                .as_ref()
                .and_then(|game_text| game_text.species_name(CHARJABUG)),
            puzzle_aid,
        );
        // The game's own words for its people, signs, things and doors, behind the player's names
        // and ahead of the shipped (spike 291, ADR-0023).
        if let Some(game_text) = &game_text {
            named.use_game(
                Some({
                    let game_text = game_text.clone();
                    Arc::new(move |model| game_text.sprite(model))
                }),
                Some(place_named(&named, zones.as_deref(), game_text.clone())),
            );
        }
        // The bottom screen's buttons, where a screen needs a touch, and Poké Pelago's beans and
        // Pokémon, walked and tapped on the player's keys as in gen 6 (ADR-0009).
        let eyes = match (&anchors, &rotom) {
            (Some(anchors), Some(rotom)) if layout.unwrap_or(SUN_LAYOUT).roto_loto => {
                let anchors = anchors.clone();
                Some(Rc::new(RotomEyes::new(
                    memory.clone(),
                    names.clone(),
                    Rc::new(move || anchors.borrow().menu_view.get()),
                    rotom.clone(),
                )))
            }
            _ => None,
        };
        let sounds = sounds.unwrap_or_else(|| Rc::new(FeedbackSounds::new(log.clone(), None)));
        let touch = touch.unwrap_or_else(default_touch);
        let mut pelago: Option<Rc<Pelago>> = None;
        let mut stylus: Option<Rc<RefCell<StylusKeys>>> = None;
        let mut refresh: Option<Rc<RefCell<Refresh>>> = None;
        let mut petting: Vec<Petting> = Vec::new();
        let mut touch_mode: Option<TouchMode> = None;
        // Python's `self.touch.targets`, asked by the drag key too.
        let mut offered: Option<Rc<dyn Fn() -> Result<Vec<Target>>>> = None;
        if let (Some(text), Some(game_text), Some(anchors)) = (&text, &game_text, &anchors) {
            let line = {
                let text = text.clone();
                Rc::new(move |file, line| text.line(file, line))
            };
            let isle = Rc::new(Pelago::new(
                panes.clone(),
                names.clone(),
                {
                    let (app, running) = (app.clone(), running.clone());
                    Rc::new(move || {
                        if app.borrow().as_deref() == Some(PELAGO) {
                            running.borrow().process()
                        } else {
                            None
                        }
                    })
                },
                line.clone(),
                {
                    let game_text = game_text.clone();
                    Rc::new(move |number| game_text.species_name(number))
                },
            ));
            let held: Rc<Cell<bool>> = Rc::default();
            let page = Refresh::new(
                memory.clone(),
                names.clone(),
                {
                    let (app, anchors) = (app.clone(), anchors.clone());
                    Rc::new(move || {
                        if app.borrow().as_deref() == Some(REFRESH) {
                            anchors.borrow().view_of(REFRESH_VIEW)
                        } else {
                            Ok(None)
                        }
                    })
                },
                held.clone(),
                line.clone(),
                drawn,
            )
            .shared();
            let mut targets = SunTouchTargets::with(
                panes.clone(),
                names.clone(),
                layouts.clone(),
                {
                    let anchors = anchors.clone();
                    Rc::new(move || anchors.borrow().views())
                },
                {
                    let screen = screen.clone();
                    Rc::new(move || screen.borrow().on_screen())
                },
                line,
                rotom,
                eyes.clone(),
                {
                    let (isle, page) = (isle.clone(), page.clone());
                    Rc::new(move |free| {
                        let mut found = isle.targets(free)?;
                        found.extend(page.borrow_mut().targets()?);
                        Ok(found)
                    })
                },
                gap,
            );
            targets.icons = layout.unwrap_or(SUN_LAYOUT).menu_icons.to_vec();
            targets.rides = Some(rides);
            targets.marks = Some(marks.clone());
            pelago = Some(isle);
            let found: Rc<dyn Fn() -> Result<Vec<Target>>> = Rc::new(move || targets.targets());
            offered = Some(found.clone());
            touch_mode = Some(TouchMode::new(
                found,
                log.clone(),
                ModeOptions {
                    screen: touch_screen,
                    tone: tones.clone().map(|tones| {
                        Rc::new(move |across: f64, down: f64| {
                            // The sound thread not starting, raised to the key's handler in Python.
                            let _ = tones.play(across, down, sine);
                        }) as Tone
                    }),
                    settings: touch.clone(),
                    sound: sounds.dragged(),
                    held,
                    ..ModeOptions::default()
                },
            ));
            // Pokémon Refresh, petted as Pokémon-Amie is (`common.petting`): read first at each
            // poll, as the stylus's keys and the moods ask it.
            let amie = amie.unwrap_or_default();
            let keys = Rc::new(RefCell::new(StylusKeys::new(
                page.clone(),
                {
                    let sounds = sounds.clone();
                    Rc::new(move |why: &str| sounds.heard(WRONG_SOUND, why))
                },
                page.borrow().labels(),
            )));
            petting.push({
                let page = page.clone();
                Box::new(move |app, touch| Refresh::poll(&page, app, touch))
            });
            petting.push({
                let keys = keys.clone();
                Box::new(move |app, touch| keys.borrow().poll(app, touch))
            });
            if amie.descriptions {
                let moods = RefCell::new(Moods::new(page.clone(), amie.fidgets));
                petting.push(Box::new(move |app, touch| {
                    moods.borrow_mut().poll(app, touch)
                }));
            }
            (stylus, refresh) = (Some(keys), Some(page));
        }
        // What breaks a rock is said where ORAS says Rock Smash, what pushes a boulder where it
        // says Strength, and what rides over water where it says Surf, by the game's own name
        // for the ride, and Mudsdale Gallop over rough ground, which ORAS has none of; without
        // it, pa3ds's own word for the way through, "rock", "boulder", "water" or "rough
        // ground".
        let rides: IndexMap<i64, String> = match &game_text {
            None => IndexMap::new(),
            Some(game_text) => [
                (ROCK_SMASH, TAUROS_CHARGE),
                (STRENGTH, MACHAMP_SHOVE),
                (SURF, LAPRAS_PADDLE),
                (GALLOP, MUDSDALE_GALLOP),
                (JET, SHARPEDO_JET),
            ]
            .into_iter()
            .filter_map(|(r#move, line)| game_text.ride(line).map(|name| (r#move, name)))
            .collect(),
        };
        let spent: HashSet<String> = match &text {
            None => HashSet::new(),
            Some(text) => shop::PURSE
                .iter()
                .flat_map(|&(file, lines)| lines.iter().map(move |&line| (file, line)))
                .filter_map(|(file, line)| text.line(file, line))
                .filter(|word| !word.is_empty())
                .map(|word| purse::key(&word))
                .collect(),
        };
        // What the player has to spend, where the screen draws it: beside its word, or alone
        // in the field's money window.
        let money = {
            let (screen, layouts) = (screen.clone(), layouts.clone());
            move || -> Result<Option<String>> {
                let drawn = screen.borrow().on_screen();
                if let Some(said) = purse::purse(&drawn, &spent) {
                    return Ok(Some(said));
                }
                for piece in drawn {
                    if layouts.pane_name(piece.parent)? == shop::MONEY_WINDOW {
                        return Ok(Some(piece.text));
                    }
                }
                Ok(None)
            }
        };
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
                    Arc::new(move |here, there, _kind| leads_to(zones.as_deref(), here, there))
                }),
                place: Some({
                    let zones = zones.clone();
                    Arc::new(move |zone| self::named(zones.as_deref(), zone))
                }),
                routes,
                slack: field::SLACK,
                moves: (!rides.is_empty()).then_some(rides),
                sides: Some({
                    let announcements = announcements.clone();
                    Rc::new(move |player| {
                        let said = announcements.borrow().sides(player);
                        match said {
                            None if player => money(),
                            _ => Ok(said),
                        }
                    })
                }),
                touch: touch_mode,
                drags: Some({
                    let app = app.clone();
                    Rc::new(move || {
                        if app.borrow().as_deref() == Some(REFRESH) {
                            return Ok(true);
                        }
                        Ok(match &offered {
                            None => false,
                            Some(offered) => offered()?.iter().any(|target| target.rest != 0.0),
                        })
                    })
                }),
                toggle: touch.drag == DRAG_TOGGLE,
                speaker: Some({
                    let spoke = spoke.clone();
                    Rc::new(move || spoke.get())
                }),
                door_sign: game_text.map(|game_text| -> navigate::DoorSign {
                    Rc::new(move |zone, slot| game_text.door_sign(zone, slot))
                }),
                played,
                working: working(tones.clone()),
                ..navigate::Options::default()
            },
        );
        let _ = naming.set(navigator.naming());
        SunProfile {
            contexts: contexts.unwrap_or_else(|| DEFAULT_CONTEXTS.clone()),
            credits: credits.map(RefCell::new),
            credited: RefCell::new(None),
            memory,
            ways,
            phase: phases,
            names,
            speech,
            log,
            layouts,
            dialogue: RefCell::new(dialogue),
            pictures,
            summary_types,
            screen,
            cursors,
            screen_announcer: RefCell::new(screen_announcer),
            speakers,
            announcements,
            langselect: RefCell::new(langselect),
            app,
            stats_seen: RefCell::new(None),
            stats_said: RefCell::new(None),
            pauses: ui.pauses,
            blank: Cell::new(false),
            blank_asks: Cell::new(0),
            battle: RefCell::new(battle),
            opponents,
            tones,
            apps: running,
            anchors,
            anchored: Cell::new(-ANCHOR_EVERY),
            now: polled_at,
            sources,
            chasing: Cell::new(0),
            chased: Cell::new(false),
            cursor_said: Cell::new(false),
            drawn_before: RefCell::new(HashSet::new()),
            unknown: RefCell::new(HashSet::new()),
            scenes,
            windows: RefCell::new(Vec::new()),
            utils: RefCell::new(Vec::new()),
            zones,
            field: reader,
            finder: RefCell::new(finder),
            eyes,
            marks,
            surf: RefCell::new(surf),
            works,
            roller: RefCell::new(roller),
            sounds,
            pelago,
            stylus,
            refresh,
            petting,
            census: RefCell::new(census.then(Vec::new)),
            navigator: RefCell::new(navigator),
            place: RefCell::new(None),
            part: RefCell::new(None),
            zone,
            facing: Cell::new(None),
            quiet: Cell::new(0.0),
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
        self.now.set(now);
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
        self.follow_credits()?;
        self.sources.borrow_mut().followed();
        self.take_in(anchored)
    }

    /// Tell the credits which app runs, once each: their own, or the field with the Ultra
    /// games' staff roll over it, whose names are the credits' too.
    fn follow_credits(&self) -> Result<()> {
        let rolling = self
            .anchors
            .as_ref()
            .is_some_and(|anchors| anchors.borrow().staff_view.get() != 0);
        let running = if rolling {
            Some(apps::CREDITS.to_string())
        } else {
            self.app.borrow().clone()
        };
        if let Some(credits) = &self.credits
            && running != *self.credited.borrow()
        {
            credits.borrow_mut().started(running.as_deref())?;
        }
        *self.credited.borrow_mut() = running;
        Ok(())
    }

    /// Hand the readers what the GameManager's chains led to that is new.
    fn take_in(&self, anchored: Option<Found>) -> Result<()> {
        if let Some(anchored) = anchored {
            (self.log)(&format!("anchors: {}", anchored.counts()));
            self.track(&anchored)?;
        }
        Ok(())
    }

    fn _poll_app(&self) -> Result<bool> {
        let (started, late, demo) = self.phase("app", || {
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
            Ok((started, late, demo))
        })?;
        if let Some(late) = &late {
            *self.app.borrow_mut() = Some(late.clone());
            (self.log)(&format!("app: the one started is {}", demangle(late)));
            // Kevin's battle on Route 1 was named a poll after it started (spike 318).
            if late == apps::BATTLE
                && let Some(opponents) = &self.opponents
            {
                opponents.borrow_mut().begin();
            }
        }
        if let Some(demo) = demo {
            (self.log)(&format!("app: demo {demo}"));
            if let Some(scenes) = &self.scenes {
                scenes.borrow_mut().demo(Some(demo), &mut self.narrate())?;
            }
        }
        let Some((pointer, name)) = started else {
            self.follow_credits()?;
            return Ok(false);
        };
        *self.app.borrow_mut() = name.clone();
        self.follow_credits()?;
        let what = match &name {
            None => format!("the manager pointing at {pointer:#010x}"),
            Some(name) => demangle(name),
        };
        (self.log)(&format!("app: another started, {what}"));
        // The field back after Acerola's trial's battles, in the zone it left: a beat waits for it.
        if let (Some(scenes), Some(name)) = (&self.scenes, &name) {
            scenes
                .borrow_mut()
                .app_started(&demangle(name), &mut self.narrate())?;
        }
        // A battle's sides are said again on a key only while it lasts.
        self.announcements.borrow_mut().forget_sides();
        if name.as_deref() == Some(apps::BATTLE)
            && let Some(opponents) = &self.opponents
        {
            opponents.borrow_mut().begin();
        }
        Ok(true)
    }

    /// Tell the scenes the pages just said: a first page waits for its speaker's name, so a
    /// scene follows the page as it is said.
    fn _follow_pages(&self) -> Result<()> {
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
        Ok(())
    }

    /// Every tick: follow Mantine Surf while it runs, whose tone moves with Mantine.
    fn poll_surf(&self) -> Result<()> {
        let process = if self.app.borrow().as_deref() == Some(surf::PROCESS) {
            self.apps.borrow().process()
        } else {
            None
        };
        let Some(process) = process else {
            return self.surf.borrow_mut().close();
        };
        let said = self.phase("surf", || {
            self.surf.borrow_mut().poll(process, py::time::monotonic())
        })?;
        for (line, category) in said {
            (self.log)(&format!("surf: {line}"));
            self.speech.say(&line, category);
        }
        Ok(())
    }

    /// Poll the language choice and the PC Box, which say their own items. Returns whether one
    /// said anything.
    fn own_menus(&self) -> Result<bool> {
        let shown = self.langselect.borrow_mut().poll()?;
        let item = self.sources.borrow_mut().items()?;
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

    /// Log touch mode's targets whenever they have changed, where `census` asked for it, as
    /// `Gen6Profile.census` does: a replay presses no key of pa3ds's, so a tape holds them only
    /// so (ADR-0041). Others in another order are no change: Poké Pelago's walk about.
    pub fn census(&self) -> Result<()> {
        let navigator = self.navigator.borrow();
        let (Some(last), Some(touch)) = (&mut *self.census.borrow_mut(), &navigator.touch) else {
            return Ok(());
        };
        let names: Vec<String> = self.phase("census", || {
            Ok(touch
                .targets()?
                .into_iter()
                .map(|target| target.name)
                .collect())
        })?;
        let mut sorted = names.clone();
        sorted.sort();
        if sorted != *last {
            *last = sorted;
            let listed = names.join(" | ");
            (self.log)(&format!(
                "touch targets: {}",
                if listed.is_empty() { "none" } else { &listed }
            ));
        }
        Ok(())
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
        if let Some(drawn) = drawn
            && !drawn.is_empty()
        {
            let app = self.app.borrow().clone();
            if app.as_deref() == Some(bag::PROCESS)
                && let Some(anchors) = &self.anchors
            {
                // The Bag's cursor is in a layout of its own, built a moment after its list's.
                // Followed for as it is drawn, not up to `ANCHOR_EVERY` later: the list, known
                // first, was read whole as the Bag opened, "Lv.10 Potion Lv.8 Paralyze Heal …"
                // (us_bag). The Bag's alone: known as early, the save screen's words came before
                // its question (sun_title_options_save).
                let not_known = || -> HashSet<i64> {
                    let works = self.layouts.works();
                    let unknown = drawn.iter().filter(|work| !works.contains_key(*work));
                    unknown.copied().collect()
                };
                let followed_for = self.unknown.take();
                let fresh = |work: &i64| *work != 0 && !followed_for.contains(work);
                if not_known().iter().any(fresh) {
                    let anchored = anchors.borrow_mut().poll_running(app.as_deref())?;
                    self.take_in(anchored)?;
                }
                self.unknown.replace(not_known());
            }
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
        // Refresh's picture of parts is drawn where another screen's layouts were, the one that
        // chooses a Pokémon's, and a look at them for being built again spoiled it.
        if self.app.borrow().as_deref() == Some(REFRESH)
            && let Some(refresh) = &self.refresh
        {
            for (low, high) in refresh.borrow().buffers()? {
                self.layouts.forget_freed(low, high);
            }
        }
        let revived = self.layouts.revive()?;
        if self.layouts.poll_pools()? || revived {
            let windows = self.layouts.panes(common_lyt::WINDOW_CLASS);
            self.cursors.borrow_mut().track(windows)?;
        }
        let line_objects: HashSet<i64> = self.dialogue.borrow().line_objects().iter().collect();
        let mut screen = self.screen.borrow_mut().poll(&line_objects, true)?;
        if let Some(credits) = &self.credits {
            screen = credits.borrow().heard(screen);
        }
        // The battle's party draws the same plates (sun_battle_and_z_moves).
        if matches!(
            self.app.borrow().as_deref(),
            Some(party::PROCESS | apps::BATTLE)
        ) {
            screen = party::levels_after_names(screen, &|root| self.layouts.named(root));
        }
        // A message box's lines lead to a window typing into them before any sweep finds it.
        let lines: Vec<i64> = screen.message_lines.iter().copied().collect();
        self.dialogue.borrow_mut().watch(&lines);
        // The HP box is the battle reader's to say, whole and once it holds still.
        let battling = matches!(
            self.app.borrow().as_deref(),
            Some(apps::BATTLE | apps::CAPTURE_TUTORIAL)
        );
        let sides = self
            .battle
            .borrow_mut()
            .poll_battling(&screen.on_screen, battling)?;
        let cursors = self.cursors.borrow_mut().poll(&screen.on_screen)?;
        // Nor is it a cursor's: a list cursor stood over it as the battle opened, and "Rockruff7"
        // was said before "A wild Pikipek appeared!", the box not yet on screen (Kukui's tutorial).
        let cursors = cursors_off(cursors, |piece| self.battle.borrow().owns(piece));
        // The language choice's buttons are pictures, which only its own reader can name; the
        // other readers keep up with its screen but leave it to that reader.
        let words = !self.langselect.borrow().showing();
        let polled = self
            .sources
            .borrow_mut()
            .poll(&screen, cursors, self.chased.get(), words)?;
        let cursors = &polled.cursors;
        self.cursor_said.set(polled.said);
        // An entry's page is built as A opens it, mid-app, and read nothing until the next whole
        // sweep (Rowlet's, spike 317), so a blank Pokédex asks for one.
        self.blank
            .set(self.app.borrow().as_deref() == Some(lists::DEX) && screen.on_screen.is_empty());
        if words {
            let texts: Vec<ScreenText> = screen
                .texts
                .iter()
                .filter(|text| {
                    !self.battle.borrow().owns(text)
                        && !polled.unsaid.contains(&text.r#box)
                        && !polled.scrolling.contains(&text.root)
                })
                .cloned()
                .collect();
            let app = self.app.borrow().clone();
            let stats = if app.as_deref() == Some(apps::BATTLE) {
                battle::stat_rows(&screen.on_screen)
            } else {
                None
            };
            let mut texts = texts;
            if app.as_deref() == Some(apps::BATTLE) {
                // A row with a gain is the panel's while it slides in, before it reads whole:
                // "HP" was said alone a poll ahead of it.
                let gaining: HashSet<i64> = screen
                    .on_screen
                    .iter()
                    .filter(|p| battle::gain(&p.text))
                    .map(|p| p.parent)
                    .collect();
                texts.retain(|text| !gaining.contains(&text.parent));
            }
            // Nor are a Mart's rows the screen's when its count or money comes back: they came
            // with them, the list said whole, "Paralyze Heal Awakening … Quit $300 …"
            // (sun_pokemart, moving up from Quit; us_pokemart, after a purchase).
            let mut on_screen: Vec<ScreenText> = screen
                .on_screen
                .iter()
                .filter(|p| !polled.unsaid.contains(&p.r#box))
                .cloned()
                .collect();
            // The summary's memo covers its stats and moves, none of them shown (`sources`).
            if let Some(shown) = &polled.shown {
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
            let back = polled.back.clone();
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
            let texts = if app.as_deref() == Some(lists::DEX) {
                lists::counted_rows(&texts)?
            } else if app.as_deref() == Some(r#box::PROCESS)
                || app.as_deref() == Some(summary::PROCESS)
            {
                let mut texts = texts;
                if app.as_deref() == Some(summary::PROCESS) {
                    // On screen too, for a page rewritten as the summary turns to another
                    // Pokémon, which is read from what stands on screen: "Item Ability Overgrow
                    // Potion" (us_pc).
                    let names = &self.pictures.stat_names;
                    if !names.is_empty() {
                        texts = summary::chart_stats(&texts, names, Some(&on_screen));
                        on_screen = summary::chart_stats(&on_screen, names, None);
                    }
                    on_screen =
                        summary::labelled_rows(&summary::types_after_moves(&on_screen, |r#box| {
                            self.pictures.move_name(r#box)
                        })?);
                }
                texts = summary::labelled_rows_among(
                    &summary::types_after_moves(&texts, |r#box| self.pictures.move_name(r#box))?,
                    Some(&on_screen),
                );
                if app.as_deref() == Some(r#box::PROCESS) {
                    let sources = self.sources.borrow();
                    if sources.r#box.turning {
                        // A tab's title can come with its layout built again in the same poll,
                        // when the Box's cursor makes it a menu: "Team 1" went unsaid one time in
                        // three (us_pc).
                        for text in &mut texts {
                            text.with_layout = false;
                        }
                    }
                    // The top screen is the panel alone, the slot's details, said once written
                    // whole (`box.BoxReader.details`).
                    if let Some(details) = &polled.details {
                        self._box_panel(details);
                    }
                    on_screen.retain(|p| !p.top);
                    // A box or a team turned to is said already, by its number (`BoxReader`).
                    let turned = if texts.iter().any(|t| t.changed) {
                        sources.r#box.names()?
                    } else {
                        HashSet::new()
                    };
                    texts
                        .retain(|text| !text.top && !(text.changed && turned.contains(&text.text)));
                }
                texts
            } else {
                texts
            };
            for (what, words) in [
                ("bag sort", &polled.carried),
                ("box tab", &polled.box_tab),
                ("box mode", &polled.box_mode),
                ("count", &polled.count),
            ] {
                if let Some(words) = words {
                    (self.log)(&format!("{what}: {words}"));
                    self.speech.say(words, Category::Menu);
                }
            }
            // Nor is the HP box brought back with its layout: Hau's Flareon read "Flareon 28"
            // again after the battle reader's "Flareon♂ L28 100%", as Neptune's Schooling, a
            // banner of the same layout, came back (sun_aether_foundation_nihilego_encounter).
            let quiet: HashSet<i64> = {
                let battle = self.battle.borrow();
                on_screen
                    .iter()
                    .filter(|p| battle.owns(p))
                    .map(|p| p.r#box)
                    .collect()
            };
            if cursors.items.iter().any(|item| item.opened)
                && self.announcements.borrow_mut().release()?
            {
                self._follow_pages()?;
            }
            let texts = self._without_plates(texts)?;
            // A layout built again where it was is the one that was there, and a menu stays a
            // menu, as in ORAS.
            let mut roots = self.layouts.roots();
            roots.extend(self.layouts.buried());
            let subject = || self.summary_types.subject();
            self.screen_announcer.borrow_mut().say(
                &screen,
                cursors,
                &Heard {
                    lead: back,
                    quiet,
                    own_clocks: app.as_deref() == Some(PELAGO),
                    ..Heard::new(texts, on_screen)
                },
                Some(&roots),
                if app.as_deref() == Some(summary::PROCESS) {
                    Some(&subject)
                } else {
                    None
                },
                Some(&polled.chosen),
                polled.title.as_deref(),
                None,
            )?;
            if !polled.page.is_empty() {
                // After the list's item, which the page turns a moment behind.
                let line = screen_order::join(&polled.page, self.pauses);
                (self.log)(&format!("page: {line}"));
                self.speech.say(&line, Category::Screen);
            }
            if let Some(marked) = self.marks.poll()?.filter(|marked| !marked.is_empty()) {
                (self.log)(&format!("x menu: {marked}"));
                self.speech.say(&marked, Category::Screen);
            }
        }
        let balls = match &self.opponents {
            None => None,
            Some(opponents) => opponents.borrow_mut().poll()?,
        };
        self.announcements.borrow().party(balls);
        self.announcements.borrow_mut().battlers(&sides);
        // Text written over a message window is held for a screen poll before it is said.
        self.announcements.borrow_mut().screen_polled();
        Ok(())
    }

    /// Say the PC Box's top-screen panel as its slot's details, queued after it, as a screen
    /// rewritten is read: each value after its label, as one line.
    fn _box_panel(&self, panel: &[ScreenText]) {
        let pieces = summary::labelled_rows(panel);
        let groups: Vec<String> = screen_order::panels_of(&pieces, &pieces, true)
            .iter()
            .map(|group| screen_order::join(group, self.pauses))
            .collect();
        let line = one_line(&groups);
        (self.log)(&format!("details: {line}"));
        self.speech.say(&line, Category::Screen);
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

    /// What one of Poké Pelago's keys says: the player's beans, or the isle.
    fn _of_pelago(&self, action: &str) -> Result<Option<String>> {
        let Some(pelago) = &self.pelago else {
            return Ok(None);
        };
        let on_screen = self.screen.borrow().on_screen();
        if action == PELAGO_BEANS {
            return beans::yours(&self.layouts, &on_screen, &pelago.beans()?, self.pauses)
                .map(Some);
        }
        beans::isle(
            &self.layouts,
            &on_screen,
            pelago.crate_()?,
            &|levels| pelago.groups(levels),
            self.pauses,
        )
        .map(Some)
    }

    /// A tone as the way up walks turns an eighth, as X's for a quarter: the player cannot see
    /// the camera turn, and every way is said by it. None for `ARRIVAL_QUIET` after a zone loads,
    /// an app starts or the field comes back, where X's camera looked south a moment, and none
    /// while an event holds the player (no `bearing`): Hau's scene in Iki Town cut the camera
    /// to each speaker, 9 tones in 40 s (sun_meeting_hau). One as it ends, where it leaves the
    /// camera turned.
    fn face(&self, zone: i64, bearing: Option<f64>) -> Result<()> {
        if self.facing.get().is_none() || Some(zone) != self.zone.get() {
            self.quiet.set(self.now.get() + ARRIVAL_QUIET);
        }
        let Some(bearing) = bearing else {
            return Ok(());
        };
        let facing = py::modulo(py::round(bearing / 45.0)?, EIGHTHS.len() as i64);
        if Some(facing) == self.facing.get() {
            return Ok(());
        }
        if self.facing.get().is_some() && self.now.get() >= self.quiet.get() {
            (self.log)(&format!(
                "field: tone for facing {}",
                EIGHTHS[facing as usize]
            ));
            if let Some(tones) = &self.tones {
                let (across, down) = facing_tone(facing);
                // The sound thread not starting, raised to the field's poll in Python.
                let _ = tones.play(across, down, triangle);
            }
        }
        self.facing.set(Some(facing));
        Ok(())
    }

    /// Say the place when the player arrives in another: the house and the route outside are
    /// both "Route 1", so walking out of the door arrives nowhere new, as the game has it. By
    /// its name, not its line: Route 1's two zones have lines of their own, both "Route 1", and
    /// "Route 1" was said at every step over the line between them (sun_7.ctm, 2026-09-26).
    ///
    /// A part pa3ds names is said too, every time the player walks into it, "Lush Jungle South",
    /// as in gen 6 (ADR-0042): the game's own sign says its own parts, and never these. Into a
    /// building of the place and back out into the part it stands in, nothing is said.
    fn _arrive(&self, zone: i64) -> Result<()> {
        let Some(zones) = &self.zones else {
            return Ok(());
        };
        let (name, part) = (zones.place(zone)?, zones.own_part(zone));
        let Some(name) = name else {
            return Ok(());
        };
        if self.place.borrow().as_deref() == Some(name.as_str())
            && (part.is_none() || part == *self.part.borrow())
        {
            return Ok(());
        }
        *self.place.borrow_mut() = Some(name.clone());
        *self.part.borrow_mut() = part.clone();
        let mut announcer = self.screen_announcer.borrow_mut();
        match part {
            None => announcer.place(&name, None),
            Some(part) => announcer.place(
                &own("place-part", &[("place", &name), ("part", &part)]),
                Some(&name),
            ),
        }
        Ok(())
    }
}

/// What the game calls the place an exit from `here` into `there` arrives in, or None when
/// it is the place the player is in already. Into a part of a place outdoors or in a cave
/// or trail, the part, from anywhere but that part, "path to Hau'oli City Marina", "path
/// to Brooklet Hill Totem's Den" (ADR-0042); the den's was "path" alone
/// (sun_brooklet_hill_finale).
fn leads_to(zones: Option<&SunZones>, here: i64, there: i64) -> Result<Option<String>> {
    let Some(zones) = zones else {
        return Ok(None);
    };
    // By name: from Route 1's second zone the house's door was "door to Route 1", its
    // zone's place line not the second zone's, though both are "Route 1" (sun_7.ctm).
    let (ours, theirs) = (zones.place(here)?, zones.place(there)?);
    if ours.is_none() || theirs.is_none() {
        return Ok(None);
    }
    if zones.named_apart(there)? {
        let named_there = named(Some(zones), there)?;
        if named_there != named(Some(zones), here)? {
            return Ok(named_there);
        }
    }
    Ok(if ours == theirs { None } else { theirs })
}

/// What the game's sign calls where `zone` is as the player walks in: the place, and its
/// part where it has one, "Hau'oli City Marina"; a leg of P's way into another says it.
fn named(zones: Option<&SunZones>, zone: i64) -> Result<Option<String>> {
    let Some(zones) = zones else {
        return Ok(None);
    };
    let (place, part) = (zones.place(zone)?, zones.part(zone)?);
    Ok(match (place, part) {
        (Some(place), Some(part)) => Some(own("place-part", &[("place", &place), ("part", &part)])),
        (place, _) => place,
    })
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
        self.sources.borrow_mut().track(found, adding);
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
        self.finder
            .borrow_mut()
            .track(&found.of(&[finder::EVENT]), adding);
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
        if started {
            self.quiet.set(self.now.get() + ARRIVAL_QUIET);
        }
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
        let shown = self.phase("dialogue", || {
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
            self.dialogue.borrow_mut().poll()
        })?;
        if !shown.is_empty()
            && self.app.borrow().as_deref() == Some(apps::OPTIONS)
            && self.now.get() < self.quiet.get()
        {
            // The first setting's description is a message window's, and dialogue is polled before
            // the screen: with both up in one tick, it was said before its setting (us_options).
            self.poll_screen()?;
        }
        let said = self.phase("dialogue", || self.announcements.borrow_mut().pages(&shown))?;
        if said && let Some(opponents) = &self.opponents {
            opponents.borrow_mut().paged();
        }
        self._follow_pages()?;
        Ok(said)
    }

    /// Every tick: poll the language choice and the PC Box, and chase a cursor that has moved,
    /// the screen polled now and each tick until its item is said, at most `moved.CHASE` ticks.
    /// Returns whether it said anything or polled the screen.
    fn poll_menus(&self) -> Result<bool> {
        self.poll_surf()?;
        let said = self.phase("menus", || {
            let said = self.own_menus()?;
            if self.sources.borrow_mut().moved()? {
                self.chasing.set(CHASE);
            } else if !self.sources.borrow().chasing() {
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
        self.phase("screen", || self._poll_screen())?;
        self.census()
    }

    /// Poll where the player is, say the place when it changes, and log what is around them
    /// when that changes. The listing reads every model and actor, so it is made only on a
    /// change of zone and after each sweep, not every poll.
    fn poll_field(&self) -> Result<()> {
        if let Some(scenes) = &self.scenes {
            scenes.borrow_mut().poll(&mut self.narrate())?;
        }
        let said = self.finder.borrow_mut().poll(self.now.get())?;
        for (line, category) in said {
            (self.log)(&format!("finder: {line}"));
            self.speech.say(&line, category);
        }
        if let Some(eyes) = &self.eyes
            && let Some(shown) = eyes.poll()?.filter(|shown| !shown.is_empty())
        {
            (self.log)(&format!("rotom: {shown}"));
            self.sounds.play(ROTOM_SOUND, 0.5);
            self.speech.say(&shown, Category::Screen);
        }
        self.phase("refresh", || {
            let app = self.app.borrow().clone();
            for poll in &self.petting {
                let said = {
                    let mut navigator = self.navigator.borrow_mut();
                    let touch = navigator
                        .touch
                        .as_mut()
                        .expect("Refresh is read only where touch mode is built");
                    poll(app.as_deref(), touch)?
                };
                for (logged, line, category) in said {
                    (self.log)(&format!("{logged}: {line}"));
                    self.speech.say(&line, category.unwrap_or(Category::Screen));
                }
            }
            Ok(())
        })?;
        let listing = self.phase("field", || {
            let Some(at) = self.field.poll()? else {
                self.facing.set(None);
                self.roller.borrow_mut().poll(None)?;
                return Ok(None);
            };
            self._arrive(at.zone)?;
            let board = self.roller.borrow_mut().poll(Some(at.zone))?;
            if let Some(board) = board.filter(|board| !board.is_empty()) {
                (self.log)(&format!("roller: {board}"));
                self.speech.say(&board, Category::Screen);
            }
            let lights = self.field.lights(at.zone)?;
            if let Some(lights) = lights.filter(|lights| !lights.is_empty()) {
                (self.log)(&format!("lights: {lights}"));
                self.speech.say(&lights, Category::Screen);
            }
            self.face(at.zone, at.bearing)?;
            // The chase after Kukui's call ends on the field, which its last beats wait for.
            if self.zone.get() != Some(at.zone) {
                self.zone.set(Some(at.zone));
                if let Some(scenes) = &self.scenes {
                    scenes.borrow_mut().arrived(at.zone, &mut self.narrate())?;
                }
            }
            if let (Some(scenes), Some(works)) = (&self.scenes, &self.works) {
                let waited = scenes.borrow().works(at.zone);
                for work in waited.iter() {
                    if let Some(value) = works(work)? {
                        scenes
                            .borrow_mut()
                            .held(at.zone, work, value, &mut self.narrate())?;
                    }
                }
            }
            if !self.relist.get() && self.navigator.borrow().listed_zone() == Some(at.zone) {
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
        self.navigator
            .borrow_mut()
            .log_listed(&at, self.ways.as_ref())
    }

    /// Follow the player along a path they are walking (`Navigator.poll_guidance`).
    fn poll_guidance(&self) -> Result<()> {
        self.navigator
            .borrow_mut()
            .poll_guidance(&|| self.field.poll(), &|name, body| self.phase(name, body))
    }

    /// Nothing: Sun's footsteps are not measured (`gen6.field.footsteps`).
    fn poll_footsteps(&self) -> Result<()> {
        Ok(())
    }

    /// Sample where each named cursor stands, every tick while there is one, as in ORAS. Sun's
    /// cursor reader has no layout files, so it knows no named cursor and nothing is read.
    fn poll_pointers(&self) -> Result<()> {
        if !self.cursors.borrow().sampling() {
            return Ok(());
        }
        self.phase("pointers", || {
            self.cursors.borrow_mut().sample(&*self.memory)
        })
    }

    /// Keep any name the player has just given, and press again a key that waited for the
    /// zone the player arrived in (`Navigator.poll`).
    fn poll_renames(&self) -> Result<()> {
        self.navigator
            .borrow_mut()
            .poll(&|name, body| self.phase(name, body))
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
        if self.sources.borrow_mut().sweep_wanted() {
            return Ok(true);
        }
        Ok(self.battle.borrow_mut().sweep_wanted())
    }

    /// Never: nothing of Sun and Moon's is timed so finely.
    fn sweep_held(&self, _now: f64) -> bool {
        false
    }

    /// Answer a navigation key, by name: the Poké Finder's own while its camera is up and
    /// Poké Pelago's while it runs, as ORAS's screens' (`Gen6Profile.press`). In a phase of its
    /// own, so the field's burst of heads answers the listing's reads
    /// (`SunFieldReader._fetch`).
    fn press(&self, key: &str) -> Result<()> {
        self.phase("keys", || {
            let context = self.context()?;
            let action = context.and_then(|context| {
                self.contexts
                    .get(context)
                    .and_then(|keys| shifted(keys, key))
            });
            let Some(action) = action else {
                return self.navigator.borrow_mut().press_key(key);
            };
            let said = if context == Some(PELAGO_KEYS) {
                self._of_pelago(&action)?
            } else if context == Some(MANTINE_SURF) {
                self.surf.borrow_mut().press(&action)?
            } else if context == Some(ROLLER) {
                self.roller.borrow().asked()
            } else if context == Some(STYLUS)
                && let Some(stylus) = &self.stylus
            {
                let app = self.app.borrow().clone();
                let mut navigator = self.navigator.borrow_mut();
                let touch = navigator
                    .touch
                    .as_mut()
                    .expect("Refresh has keys only where touch mode is built");
                Some(stylus.borrow_mut().press(&action, app.as_deref(), touch)?)
            } else {
                self.finder.borrow_mut().press(&action)?
            };
            if let Some(said) = said.filter(|said| !said.is_empty()) {
                (self.log)(&format!("key: {said}"));
                self.speech.say(&said, Category::Key);
            }
            Ok(())
        })
    }

    /// The screen up that has keys of its own: the Poké Finder, while its camera is up, Mantine
    /// Surf, the Roller, Poké Pelago or Pokémon Refresh.
    fn context(&self) -> Result<Option<&'static str>> {
        if self.finder.borrow().open() {
            return Ok(Some(FINDER));
        }
        if self.surf.borrow().open() {
            return Ok(Some(MANTINE_SURF));
        }
        if self.roller.borrow().open() {
            return Ok(Some(ROLLER));
        }
        if let Some(stylus) = &self.stylus
            && let Some(context) = stylus.borrow().context(self.app.borrow().as_deref())
        {
            return Ok(Some(context));
        }
        let pelago = self.pelago.is_some() && self.app.borrow().as_deref() == Some(PELAGO);
        Ok(pelago.then_some(PELAGO_KEYS))
    }
}
