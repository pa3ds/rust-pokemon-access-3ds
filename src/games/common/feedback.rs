//! The game's own sounds for what a key or a moment has done, out of the player's ROM: touch mode's
//! drag picked up and let go of, and a key of pa3ds's with nothing to do. They play where
//! `[pa3ds.audio] feedback_sounds` is above 0, as loud as the game would play them (`core.clips`);
//! where one cannot be played, a key's line is said in words instead, and the rest go unheard.
//!
//! One object a game's readers ask (`FeedbackSounds`): `play` a sound alone, `heard` a key's line as
//! its sound, and `dragged` touch mode's drag. What gen 6 plays beyond these is `gen6.feedback`'s.
//!
//! Bound by:
//! - ADR-0025: the game's own sounds as loud as the game would play them.

use std::collections::HashSet;
use std::rc::Rc;

use crate::core::bcsar;
use crate::core::clips::Clips;
use crate::core::rom::Rom;
use crate::games::common::session::Setup;
use crate::py::{Kind, Log, Result};

pub const PICK_SOUND: &str = "SEQ_SE_CATCH";
/// The PC Box's sounds for picking up a Pokémon and putting it down, the game's own for moving
/// something somewhere, played as touch mode picks up a drag and lets go of it in place of
/// "holding" and "let go on": a tenth and an eighth of a second, the same in Omega Ruby, X and Sun,
/// where the Rotom Dex's icons make them too. Amie's touch sounds, `SEQ_SE_KW_TOUCH` and
/// `SEQ_SE_KW_TOUCH2`, until then.
pub const DROP_SOUND: &str = "SEQ_SE_RELEASE";
/// The game's own sound for a press that does nothing, played for a key of pa3ds's with nothing to
/// do in place of saying why: the beep of Omega Ruby's menus, its
/// `SEQ_SE_SYS_015` too, the same wave 271 samples longer; X's `SEQ_SE_BEEP` is that same wave at
/// the same volume, where X's `SEQ_SE_SYS_015` is another sound, 0.93 s long. Sun's is a wave of its
/// own by the same name, a twentieth of a second.
pub const WRONG_SOUND: &str = "SEQ_SE_BEEP";

/// What the feedback sounds play on: `Clips`, or a test's stand-in, where Python's test hands a
/// namespace with its `names` and `play`.
pub trait Plays {
    fn names(&self) -> HashSet<String>;
    /// `play(name, across)`.
    fn play(&self, name: &str, across: f64) -> Result<()>;
}

impl Plays for Clips {
    fn names(&self) -> HashSet<String> {
        Clips::names(self)
    }

    fn play(&self, name: &str, across: f64) -> Result<()> {
        self.play_across(name, across)
    }
}

/// The game's feedback sounds as a game plays them, or the words in their place.
pub struct FeedbackSounds {
    pub(crate) log: Log,
    /// Where they play; None where `[pa3ds.audio] feedback_sounds` is 0, or pa3ds takes no
    /// keys, as in a replay.
    clips: Option<Rc<dyn Plays>>,
}

impl FeedbackSounds {
    /// Python's `clips` defaults to None.
    pub fn new(log: Log, clips: Option<Rc<dyn Plays>>) -> Self {
        FeedbackSounds { log, clips }
    }

    /// Whether each of `sounds` can be played.
    pub fn has(&self, sounds: &[&str]) -> bool {
        match &self.clips {
            None => false,
            Some(clips) => {
                let names = clips.names();
                sounds.iter().all(|sound| names.contains(*sound))
            }
        }
    }

    /// `sound` toward `across` (`clips.stereo`), and nothing where it cannot be played. Python's
    /// `across` defaults to 0.5.
    pub fn play(&self, sound: &str, across: f64) {
        if let Some(clips) = &self.clips {
            // The sound thread not starting, raised to the caller in Python.
            let _ = clips.play(sound, across);
        }
    }

    /// A screen's own key's line heard as the game's `sound`, as the drag's own sounds are and
    /// the game's error sound, and logged as a key's line is: "" then, and the line to say where
    /// the sound cannot be played.
    pub fn heard(&self, sound: &str, said: &str) -> String {
        if self.has(&[sound]) {
            (self.log)(&format!("key: {said}, heard as {sound}"));
            self.play(sound, 0.5);
            return String::new();
        }
        said.to_string()
    }

    /// Touch mode's sound for picking up a drag, with True, and letting go of it, the PC Box's
    /// (`PICK_SOUND`); None where either is missing, and the drag is said in words.
    pub fn dragged(&self) -> Option<Rc<dyn Fn(bool)>> {
        if !self.has(&[PICK_SOUND, DROP_SOUND]) {
            return None;
        }
        let me = FeedbackSounds::new(self.log.clone(), self.clips.clone());
        Some(Rc::new(move |up: bool| {
            me.play(if up { PICK_SOUND } else { DROP_SOUND }, 0.5)
        }))
    }
}

/// `setup.feedback_sounds` with the sounds of `wanted` the game's `archive` has, each under its
/// key: none, and the log says why, where they cannot be read. None where none are played.
pub fn load(
    setup: &Setup,
    archive: Option<&str>,
    wanted: &[(&str, &str)],
) -> Result<Option<Rc<Clips>>> {
    let (clips, rom) = (setup.feedback_sounds.clone(), setup.rom_path(None)?);
    let archive = archive.filter(|archive| !archive.is_empty());
    let (Some(clips), Some(archive), Some(rom)) = (&clips, archive, rom) else {
        return Ok(clips);
    };
    let read = Rom::new(&rom)
        .and_then(|image| bcsar::sounds(&image, archive, wanted.iter().map(|&(_, sound)| sound)));
    let found = match read {
        Ok(found) => found,
        Err(error)
            if [
                Kind::RomError,
                Kind::OsError,
                Kind::StructError,
                Kind::KeyError,
                Kind::IndexError,
            ]
            .iter()
            .any(|&kind| error.is(kind)) =>
        {
            let name = rom
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            (setup.log)(&format!(
                "feedback sounds: the game's own are off, {name}: {}",
                error.message
            ));
            return Ok(Some(clips.clone()));
        }
        Err(error) => return Err(error),
    };
    for &(name, sound) in wanted {
        if let Some(sound) = found.get(sound) {
            clips.add(name, sound.clone());
        }
    }
    Ok(Some(clips.clone()))
}
