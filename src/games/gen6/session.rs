//! A gen 6 game — ORAS, X or Y — put together for the runtime: its readers, and its heaps watched
//! for what they allocate (spike 110).
//!
//! Bound by:
//! - ADR-0025: the game's own sounds pa3ds plays, its footsteps here and the keys' sounds and the
//!   Pokémon's cries through `gen6.feedback`, as loud as the game would play them.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::clips::sounds;
use crate::core::discovery::{Found, HEAP_SPAN};
use crate::core::heaps::{Block, Heaps};
use crate::core::memory::{Cache, PageCache, RpcMemory};
use crate::core::names::Names;
use crate::core::pathfind;
use crate::core::rpc::Rpc;
use crate::core::rtti::ClassNames;
use crate::core::speech::Speech;
use crate::core::window;
use crate::core::words::{self, Words};
use crate::games::common::credits::Credits;
use crate::games::common::session::{Profile, Session, Setup};
use crate::games::gen6::feedback;
use crate::games::gen6::field::footsteps;
use crate::games::gen6::game::Game;
use crate::games::gen6::profile::{Gen6Profile, Options, REQUIRED};
use crate::games::gen6::rom::archives::{GameText, no_text};
use crate::games::gen6::rom::layout::RomLayout;
use crate::games::{gen6::gflheap, gen6::rom::textures, gen6::screens::buttons};
use crate::py::Result;

/// `game` read through a page cache, every poll in a phase of its own: one pipelined fetch of
/// the pages it read last time, and every read inside a page answered from it (spike 62).
/// `image` is the executable as read from `code`, where the game keeps tables no ROM file has.
pub fn start(
    game: &'static Game,
    rpc: Arc<dyn Rpc>,
    speech: Rc<Speech>,
    code: (i64, i64),
    setup: Setup,
    image: &[u8],
) -> Result<Session> {
    let memory = Arc::new(PageCache::new(rpc.clone()));
    let language = if setup.tables.ui.language.is_empty() {
        &setup.language
    } else {
        &setup.tables.ui.language
    };
    words::r#use(Some(Rc::new(Words::new(
        language,
        Some(&(game.data)()),
        IndexMap::new(),
        setup.log.clone(),
    )?)));
    pathfind::start(setup.tables.ui.pauses);
    // The game's own words come from the game; these are for what it never names at all.
    let title = window::game_title(window::EMULATOR);
    let named = Arc::new(Names::load(
        &setup.process.name,
        setup.names_home.as_deref(),
        &game.name,
        None,
        Some(&*setup.log),
    )?);
    let text = Arc::new(game_text_with(&setup, &game.rom, &game.teleporting)?);
    let mut pictures = None;
    if !game.rom.textures.is_empty()
        && let Some(home) = &setup.names_home
    {
        let cache = home
            .join("cache")
            .join("textures")
            .join(format!("{}.toml", setup.process.name));
        pictures = textures::start(
            &cache,
            setup.rom_path(None)?.as_deref(),
            &game.rom.textures,
            &title,
            &setup.process.name,
            text.clone(),
            &*setup.log,
        )?
        .map(Rc::new);
    }
    let mut clips = setup.clips.clone();
    let (mut found, mut swims) = (IndexMap::new(), IndexMap::new());
    if let (Some(playing), Some(archive)) = (&clips, &game.rom.sounds)
        && !archive.is_empty()
    {
        (found, swims) = footsteps::load(
            footsteps::FILE,
            footsteps::shipped(&(game.data)()),
            setup.rom_path(None)?.as_deref(),
            archive,
            &sounds()?,
            &setup.log,
        )?;
        for (name, sound) in &found {
            playing.add(name, sound.clone());
        }
    }
    if found.is_empty() {
        clips = None;
    }
    let sounds = feedback::load(&setup, &game.rom, image, speech.clone())?;
    let profile = Rc::new(Gen6Profile::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), code)),
        speech,
        setup.log.clone(),
        game,
        Options {
            named: Some(named),
            tables: Some(setup.tables.clone()),
            keys: Some(setup.keys.clone()),
            contexts: Some(setup.contexts.clone()),
            text,
            pictures,
            image: image.to_vec(),
            touch_screen: setup.touch_screen.clone(),
            tones: setup.tones.clone(),
            ticks: setup.ticks.clone(),
            clips,
            sounds: Some(Rc::new(sounds)),
            swims: Some(swims),
            title: Some(setup.process.title_id),
            census: setup.census,
            ways: setup.ways.clone(),
            credits: game
                .credits
                .clone()
                .map(|source| Credits::of(source, &game.name, &setup)),
            played: setup.played,
            drawn: Some(Arc::new(RpcMemory::new(rpc.clone()))),
        },
    ));
    // What the game allocates is found where it was allocated, the look after (spike 110).
    let read_each = {
        let memory = memory.clone();
        Rc::new(move |reads: &[(i64, i64)]| memory.read_each(reads))
    };
    let heaps = Rc::new(RefCell::new(Heaps::with(
        memory.clone(),
        gflheap::HEAD,
        HEAP_SPAN,
        Some(gflheap::COUNT),
        None,
        Rc::new(|_heap| false),
        Some(read_each),
    )));
    let adopting = heaps.clone();
    let saved = profile.clone();
    Ok(Session {
        classes: profile.classes.clone(),
        profile: profile as Rc<dyn Profile>,
        required: REQUIRED.iter().map(|class| class.to_string()).collect(),
        heaps,
        watched: memory.clone() as Arc<dyn Cache>,
        adopt: Rc::new(move |found: &Found| {
            adopting
                .borrow_mut()
                .adopt(&found.of(&[gflheap::CLASS]), false)?;
            Ok(())
        }),
        to_sweep: Rc::new(|block: Block| Some(gflheap::to_sweep(block))),
        allocated: Rc::new(|_blocks: &[Block]| {}),
        walk: None,
        bases: vec![buttons::BAR_CLASS.to_string()],
        pages: Some(memory),
        language: Rc::new(move || Ok(saved.save_language.borrow().clone())),
    })
}

/// `game_text(setup, layout)`: no zone's teleporters.
pub fn game_text(setup: &Setup, layout: &RomLayout) -> Result<GameText> {
    game_text_with(setup, layout, &IndexMap::new())
}

/// The game's own words out of the player's ROM, or `NO_TEXT`, with where the teleporters of
/// the zones `teleporting` lists put the player; the log says which, and why.
///
/// Not having them costs a place's name said a moment early and the rival's name, both of which
/// have a fallback — AreaNav's words and "Rival" — so a ROM that cannot be read is logged, not
/// spoken at every start.
pub fn game_text_with(
    setup: &Setup,
    layout: &RomLayout,
    teleporting: &IndexMap<i64, i64>,
) -> Result<GameText> {
    Ok(setup
        .words(
            |image, language| {
                let own = setup.tables.extras.trainer_names;
                GameText::load_with(image, language, layout, teleporting, own)
            },
            "the game's own words for places and the rival are off",
        )?
        .unwrap_or_else(no_text))
}
