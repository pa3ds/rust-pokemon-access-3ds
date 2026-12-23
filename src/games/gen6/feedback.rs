//! The feedback sounds only gen 6 plays, beside the ones every game does (`common.feedback`): Head
//! It's cue, a hit landing on Super Training's bag and the bag finished, a Balloon Bot's shot and
//! the moment to block it, and the Pokémon's own cries in Amie's games. Where one cannot be played a
//! round's cue is said in words instead, and the rest go unheard.
//!
//! Their names, their loading as a game starts (`load`), and the one object the subscreens and touch
//! mode ask (`FeedbackSounds`): `cue` Head It's cue toward its Pokémon, `round_cue` a round's cue as
//! `[pa3ds.training]` asks, and `cry` a Pokémon's own cry toward its side.
//!
//! Bound by:
//! - ADR-0025: the game's own sounds as loud as the game would play them, in both ears but for Head
//!   It's cue and the cries, toward their Pokémon.

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

use crate::core::config::{CUE_AS_SOUND, CUE_OFF};
use crate::core::speech::{Category, Speech};
use crate::games::common::feedback;
pub use crate::games::common::feedback::{DROP_SOUND, PICK_SOUND, Plays, WRONG_SOUND};
use crate::games::common::pokemon::Pokemon;
use crate::games::common::session::Setup;
use crate::games::gen6::rom::cries::{Crier, Cries};
use crate::games::gen6::rom::layout::RomLayout;
use crate::py::{self, Kind, Log, Result};

/// The "!" the field plays over someone's head, played as Head It's cue (in place of a
/// tone): 0.3 s, the same wave and volume in Omega Ruby and X, where `SEQ_SE_FLD_277` is
/// that wave too (spike 274).
pub const CUE_SOUND: &str = "SEQ_SE_FLD_036";
/// Played as a Balloon Bot fires: 0.23 s, the same wave and volume in Omega
/// Ruby, Alpha Sapphire and X.
pub const ALERT_SOUND: &str = "SEQ_SE_KW_ALERT";
/// Played as a hit lands on Super Training's bag, of which the game gives no sound:
/// 0.34 s, the same wave and volume in Omega Ruby, Alpha Sapphire and X.
pub const HIT_SOUND: &str = "SEQ_SE_SP_017";
/// Every one of them, as they are read out of the ROM.
pub const SOUNDS: [&str; 6] = [
    PICK_SOUND,
    DROP_SOUND,
    WRONG_SOUND,
    CUE_SOUND,
    HIT_SOUND,
    ALERT_SOUND,
];

/// The game's feedback sounds as a game plays them, or the words in their place.
pub struct FeedbackSounds {
    /// What every game's do, Python's base class.
    every: feedback::FeedbackSounds,
    speech: Rc<Speech>,
    /// Plays a Pokémon's own cry toward a side, 0 the left and 1 the right, and says whether
    /// it played (`load`); None where the game's cries are not read. Which game plays one is
    /// the subscreens', by its style.
    pub cry: Option<Crier>,
}

impl Deref for FeedbackSounds {
    type Target = feedback::FeedbackSounds;

    fn deref(&self) -> &feedback::FeedbackSounds {
        &self.every
    }
}

impl FeedbackSounds {
    /// Python's `clips` and `cry` default to None.
    pub fn new(
        log: Log,
        speech: Rc<Speech>,
        clips: Option<Rc<dyn Plays>>,
        cry: Option<Crier>,
    ) -> Self {
        FeedbackSounds {
            every: feedback::FeedbackSounds::new(log, clips),
            speech,
            cry,
        }
    }

    /// Head It's cue, in the ear of the Pokémon's side, the middle's in both (ADR-0025 as
    /// amended); logged so a round's log shows each beside the key pressed for it.
    pub fn cue(&self, column: i64) {
        (self.log)(&format!(
            "head it: cue, {}",
            ["left", "middle", "right"][column as usize]
        ));
        self.play(CUE_SOUND, column as f64 / 2.0);
    }

    /// A cue of a Super Training round, as `[pa3ds.training]` asks: the game's sound, or the
    /// words where it asks for them or the sound cannot be played; logged either way.
    pub fn round_cue(&self, mode: &str, sound: &str, said: &str) {
        if mode == CUE_OFF {
            return;
        }
        if mode == CUE_AS_SOUND && self.has(&[sound]) {
            (self.log)(&format!("round: {said}, heard as {sound}"));
            self.play(sound, 0.5);
            return;
        }
        (self.log)(&format!("round: {said}"));
        self.speech.say(said, Category::Warning);
    }
}

/// The feedback sounds of the game starting: its sounds read into `setup.feedback_sounds`, and
/// its cries read as each is first wanted into `setup.cries` (`cry_player`).
pub fn load(
    setup: &Setup,
    layout: &RomLayout,
    image: &[u8],
    speech: Rc<Speech>,
) -> Result<FeedbackSounds> {
    let clips = feedback::load(
        setup,
        layout.sounds.as_deref(),
        &SOUNDS.map(|name| (name, name)),
    )?;
    Ok(FeedbackSounds::new(
        setup.log.clone(),
        speech,
        clips.map(|clips| clips as Rc<dyn Plays>),
        cry_player(setup, layout, image)?,
    ))
}

/// Plays a Pokémon's own cry toward a side, 0 the left and 1 the right, over the other sides'
/// cries, and says whether it played: read out of the player's ROM the first time each is wanted
/// and kept (`rom.cries`).
/// None where cries are off or the game's are not read; once the ROM fails, none plays, and
/// the log says why.
pub fn cry_player(setup: &Setup, layout: &RomLayout, image: &[u8]) -> Result<Option<Crier>> {
    let (clips, rom) = (setup.cries.clone(), setup.rom_path(None)?);
    let (Some(clips), Some(archive), Some(rom)) = (clips, layout.cries.as_deref(), rom) else {
        return Ok(None);
    };
    if image.is_empty() {
        return Ok(None);
    }
    let cries = RefCell::new(Cries::new(&rom, archive, image));
    let failed: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let log = setup.log.clone();
    let rom_name = rom
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Some(Rc::new(move |found: &Pokemon, across: f64| {
        let name = format!("{}/{}", found.species, found.form);
        if !clips.names().contains(&name) {
            if !failed.borrow().is_empty() {
                return Ok(false);
            }
            let read = cries.borrow_mut().cry(found.species, found.form);
            let sound = match read {
                Ok(sound) => sound,
                Err(error)
                    if [
                        Kind::RomError,
                        Kind::OsError,
                        Kind::StructError,
                        Kind::IndexError,
                    ]
                    .iter()
                    .any(|&kind| error.is(kind)) =>
                {
                    failed.borrow_mut().push(error.message.clone());
                    log(&format!("cries: off, {rom_name}: {error}"));
                    return Ok(false);
                }
                Err(error) => return Err(error),
            };
            let Some(sound) = sound else {
                return Ok(false);
            };
            // ponytail: read as it is first wanted, 10 to 45 ms; read at the lineup if it shows.
            clips.add(&name, sound);
        }
        log(&format!("cry: {name} toward {}", py::fixed(across, 1)));
        // A voice a side, so a cry cuts off only its own Pokémon's last.
        clips.play_on(&name, across, py::round(across * 2.0)?)?;
        Ok(true)
    })))
}
