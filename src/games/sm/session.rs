//! Sun and Moon put together for the runtime: its readers, read to the byte (ADR-0035), its heaps
//! walked for a whole sweep and watched between walks, sweeping only the small allocations (spike
//! 123), and its own words out of the player's ROM.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::cro;
use crate::core::discovery::{CODE_SPAN, Walk};
use crate::core::heaps::{Block, Heaps};
use crate::core::memory::{Cache, ExactCache, Memory, RpcMemory};
use crate::core::names::Names;
use crate::core::pathfind;
use crate::core::rpc::Rpc;
use crate::core::rtti::ClassNames;
use crate::core::speech::Speech;
use crate::core::words::{self, Words};
use crate::games::common::credits::{Credits, Source};
use crate::games::common::feedback::{
    self, DROP_SOUND, FeedbackSounds, PICK_SOUND, Plays, WRONG_SOUND,
};
use crate::games::common::scenes;
use crate::games::common::session::{Profile, Session, Setup};
use crate::games::sm::field::camera_regions::{CameraSource, Cameras};
use crate::games::sm::field::reader as field;
use crate::games::sm::field::walls::SunWalls;
use crate::games::sm::field::zones::SunZones;
use crate::games::sm::profile::{Options, REQUIRED, SunProfile, heap_classes};
use crate::games::sm::rom::clothes::Clothes;
use crate::games::sm::rom::gametext::SunGameText;
use crate::games::sm::rom::text::{SunText, TEXT_ARCHIVES};
use crate::games::sm::rotom::SOUND as ROTOM_SOUND;
use crate::games::sm::screens::summary;
use crate::games::sm::{SunMoon, apps, heaps, savedata};
use crate::py::{PySet, Result};

/// The RomFS file where the executable names what it exports (`pa3ds.core.cro`).
pub const CRS: &str = "static.crs";
/// The sound archive, in Sun and Ultra Sun alike (spike 341).
pub const SOUNDS: &str = "data/sound/niji_sound.bcsar";
/// The feedback sounds by the names Sun's sequences have for them (`core.bcsar`): 256, 257, 259 and
/// 344 in Sun, 304, 305, 307 and 392 in Ultra Sun.
pub const FEEDBACK: [(&str, &str); 4] = [
    (PICK_SOUND, "SE_CATCH"),
    (DROP_SOUND, "SE_RELEASE"),
    (WRONG_SOUND, "SEQ_SE_BEEP"),
    (ROTOM_SOUND, ROTOM_SOUND),
];

/// Sun, read to the byte, never a page around what is asked for: in Sun the byte after an
/// object may be the GPU's, and reading that took Azahars before 2127.0 down (`games.sm.heaps`).
/// A poll's reads are fetched together at the next poll of its kind.
pub fn start(
    game: &SunMoon,
    rpc: Arc<dyn Rpc>,
    speech: Rc<Speech>,
    setup: Setup,
) -> Result<Session> {
    // The game's words are the save's language's, and pa3ds's own the setting's where it names
    // one (ADR-0040), as in gen 6, now that the save is read (`savedata`).
    let language = if setup.tables.ui.language.is_empty() {
        &setup.language
    } else {
        &setup.tables.ui.language
    };
    words::r#use(Some(Rc::new(Words::new(
        language,
        Some(&field::names()),
        IndexMap::new(),
        setup.log.clone(),
    )?)));
    pathfind::start(setup.tables.ui.pauses);
    let exports = setup.words(
        |image, _language| cro::exports(&image.read(CRS)?),
        "the save's language is not read",
    )?;
    let exports = exports.unwrap_or_default();
    let raw: Arc<dyn Memory> = Arc::new(RpcMemory::new(rpc.clone()));
    let read_names = Arc::new(ClassNames::new(raw.clone(), CODE_SPAN));
    // Its event works are read when P lays out a way, and only then: a replay presses no keys.
    // The camera's regions count on some, and so do Hau'oli City's gates of wet paint.
    let save = Arc::new(savedata::Save::new(
        raw.clone(),
        read_names,
        &exports,
        game.layout,
    ));
    let live = Rc::new(heaps::SmallBlocks::new());
    let exact = Arc::new(ExactCache::new(rpc.clone()));
    // The whole span code can be in, not what the executable was at the start: an app's classes
    // are in a module it loads later, as the language choice's are (0x006b2700).
    let names = Arc::new(ClassNames::new(exact.clone(), CODE_SPAN));
    let text = setup.words(SunText::load, "the menus' words are off")?;
    let zones = match &text {
        None => None,
        Some(text) => setup
            .words(
                |image, _language| SunZones::load(image, text),
                "places go unsaid and exits lead nowhere named",
            )?
            .map(Arc::new),
    };
    let text = text.map(Rc::new);
    let game_text = match &zones {
        None => None,
        Some(zones) => setup
            .words(
                |image, language| {
                    SunGameText::load(image, language, zones, setup.tables.extras.trainer_names)
                },
                "people, signs, things and doors go unnamed",
            )?
            .map(Arc::new),
    };
    let clothes = match &text {
        None => None,
        Some(text) => setup
            .words(
                |image, _language| Clothes::load(image, text),
                "the Festival Plaza's people are not told apart",
            )?
            .map(Rc::new),
    };
    let walls = setup
        .words(
            |image, _language| SunWalls::from_rom(image, field::CELL),
            "P finds no way",
        )?
        .map(Rc::new);
    let cameras = setup
        .words(
            |image, _language| {
                let save = save.clone();
                Cameras::from_rom(image, Arc::new(move |number| save.work(number)))
            },
            "P says every leg of a way by the camera now",
        )?
        .map(|cameras| Arc::new(cameras) as Arc<dyn CameraSource>);
    let named = Arc::new(Names::load(
        &setup.process.name,
        setup.names_home.as_deref(),
        &game.name,
        None,
        Some(&*setup.log),
    )?);
    // The field's move models are in a heap of their own, beside the dialogue's (spike 113). The
    // running process is in heap 6, two small blocks (`sm.apps`, spike 116).
    //
    // `DIALOGUE_HEAPS | NAME_ENTRY_HEAPS | field.HEAPS | {apps.HEAP}` is a set, read in the order
    // Python iterates it.
    let wanted: Vec<i64> = PySet::of(heaps::DIALOGUE_HEAPS)
        .union(&PySet::of(heaps::NAME_ENTRY_HEAPS))
        .union(&PySet::of(field::HEAPS))
        .union(&PySet::of([apps::HEAP]))
        .iter()
        .collect();
    let walker = heaps::Heaps::with(
        rpc.clone(),
        names.clone(),
        setup.log.clone(),
        &wanted,
        &heaps::UNREAD,
    );
    let roots: Rc<RefCell<Vec<i64>>> = Rc::new(RefCell::new(Vec::new()));

    // Watched as ORAS's are, the look after an allocation, keeping to the heaps under the walk's
    // and to their small blocks, read to the byte: its 170 heads, a read each, in one pipelined
    // burst (spike 123). Made ahead of `walk`, which forgets in it; nothing is read in making it.
    let watched = Arc::new(ExactCache::new(rpc.clone()));
    let watch = Rc::new(RefCell::new(
        Heaps::with(
            watched.clone() as Arc<dyn Memory>,
            heaps::HEAD,
            heaps::SPAN,
            Some(heaps::COUNT),
            Some(heaps::SMALL),
            heaps::unread(exact.clone()),
            Some({
                let watched = watched.clone();
                Rc::new(move |reads: &[(i64, i64)]| watched.read_each(reads))
            }),
        )
        .reading_ahead({
            let rpc = rpc.clone();
            Rc::new(move |reads: &[(i64, i64)]| rpc.read_each(reads))
        }),
    ));

    let walk: Walk = {
        let (live, watch, roots) = (live.clone(), watch.clone(), roots.clone());
        let chunk = setup.sweep_chunk;
        Rc::new(move |between: &dyn Fn()| {
            let walked = walker.walk(Some(between), chunk)?;
            watch.borrow_mut().forget(&live.walked(&walked.spans));
            *roots.borrow_mut() = walked.roots;
            Ok(walked.bodies)
        })
    };

    let line: scenes::Lines = {
        let game_text = game_text.clone();
        Rc::new(
            move |archive: &str, file: i64, number: i64| match &game_text {
                None => Ok(None),
                Some(game_text) => game_text.line(archive, file, number),
            },
        )
    };
    // A Pokémon's name or a trainer's, the words of the game's Sun's scenes say.
    let word: scenes::Word = {
        let game_text = game_text.clone();
        Rc::new(move |kind: &str, number: i64| {
            let game_text = game_text.as_ref()?;
            match kind {
                "pokemon" => game_text.species_name(number),
                "trainer" => game_text.trainer_name(number),
                _ => None,
            }
        })
    };
    let described = Rc::new(scenes::Described::new(line.clone(), word, None)?);
    // Sun's scenes are found by their demo's number, or by the line of its story text they
    // follow on the field, and name nothing of the game's but a Pokémon, a trainer or a line of
    // its text, as Wicke's name in its list of characters (ADR-0038). Each version's scenes are
    // its own titles', the Ultra games numbering their demos otherwise.
    let loaded = if setup.tables.ui.descriptions {
        let known = {
            let described = described.clone();
            move |message: &str| described.known(message)
        };
        scenes::load(
            scenes::shipped(&field::names()),
            &*line,
            &known,
            &setup.log,
            Some(setup.process.title_id),
        )?
    } else {
        Vec::new()
    };
    let types = setup.words(
        |image, _language| summary::Types::load(image),
        "a summary's types go unsaid",
    )?;
    let profile: Rc<dyn Profile> = Rc::new(SunProfile::with(
        exact.clone(),
        names,
        speech,
        setup.log.clone(),
        Options {
            ui: Some(setup.tables.ui.clone()),
            navigation: Some(setup.tables.navigation.clone()),
            text,
            zones,
            named: Some(named),
            keys: Some(setup.keys.clone()),
            walls: walls.map(|walls| walls as Rc<dyn field::Walls>),
            phases: Some(exact.clone() as Arc<dyn Cache>),
            read_each: Some({
                let exact = exact.clone();
                Rc::new(move |reads: &[(i64, i64)]| exact.read_each(reads))
            }),
            scenes: loaded,
            said: Some(Rc::new(move |message: &str| described.said(message))),
            game_text,
            layout: Some(game.layout),
            hidden_items: Some(setup.tables.extras.hidden_items.clone()),
            puzzle_aid: setup.tables.extras.puzzle_aid,
            tones: setup.tones.clone(),
            types,
            game_manager: exports.get(savedata::INSTANCE).copied(),
            now: Some(raw),
            cameras,
            works: Some({
                let save = save.clone();
                Rc::new(move |number| save.work(number))
            }),
            clothes,
            ways: setup.ways.clone(),
            played: setup.played,
            contexts: Some(setup.contexts.clone()),
            poke_finder: Some(setup.tables.finder.clone()),
            mantine_surf: Some(setup.tables.mantine_surf.clone()),
            touch: Some(setup.tables.touch.clone()),
            touch_screen: setup.touch_screen.clone(),
            census: setup.census,
            amie: Some(setup.tables.amie.clone()),
            drawn: Some({
                let rpc = rpc.clone();
                Rc::new(move |reads: &[(i64, i64)]| rpc.read_each(reads))
            }),
            sounds: Some(Rc::new(FeedbackSounds::new(
                setup.log.clone(),
                feedback::load(&setup, Some(SOUNDS), &FEEDBACK)?
                    .map(|clips| clips as Rc<dyn Plays>),
            ))),
            credits: Some(Credits::of(
                Source {
                    app: apps::CREDITS,
                    archives: IndexMap::from(TEXT_ARCHIVES),
                    names: game.credits,
                    song: None,
                },
                &game.name,
                &setup,
            )),
        },
    ));

    let small_block = {
        let live = live.clone();
        move |block: Block| {
            // A block owed another sweep may have been taken over since by a larger one, not swept.
            let span = heaps::to_sweep(block);
            span.filter(|&span| live.holds(span))
        }
    };

    Ok(Session {
        profile,
        classes: heap_classes().into_iter().map(String::from).collect(),
        required: REQUIRED.iter().map(|class| class.to_string()).collect(),
        heaps: watch.clone(),
        watched,
        adopt: {
            let (watch, roots) = (watch.clone(), roots.clone());
            Rc::new(move |_found| {
                let roots = roots.borrow().clone();
                watch.borrow_mut().adopt(&roots, true)?;
                Ok(())
            })
        },
        to_sweep: Rc::new(small_block),
        allocated: {
            let live = live.clone();
            Rc::new(move |blocks: &[Block]| watch.borrow_mut().forget(&live.allocated(blocks)))
        },
        walk: Some(walk),
        language: Rc::new(move || save.language()),
        bases: Vec::new(),
        pages: Some(exact),
    })
}
