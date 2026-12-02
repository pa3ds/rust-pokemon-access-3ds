//! `App::Tool::TalkWindow`: Sun's box for a conversation, and who is speaking in it.
//!
//! ```text
//! TalkWindow  +0x60 -> its `app::util::G2DUtil`, whose +0x34 -> its message window
//!             +0xa8 -> `gfl2::str::StrBuf`, the name on the plate above the box, empty for none
//! ```
//!
//! Read in spike 111, at four moments of the movie: each talk window led to the message window
//! showing its words, and lasted from one message to the next. Its plate said "Mom" over her lines,
//! and nothing through Kukui's video call, whose box has none. Unlike ORAS, Sun names its speakers
//! itself, so the name is the game's own words.
//!
//! A `G2DUtil` outlives the conversations it shows: the field's was there after Mom's window had
//! closed, its +0x34 back to zero. So a new message window is found the poll its util points at it,
//! not at the next sweep, which reached Mom's first window six seconds after its first page.
//!
//! **Somebody spoken to with A** has no plate: Iki Town's people, Route 1's. The script the game runs
//! for them is a `Field::EventScriptCall`, and it points at the move model spoken to:
//!
//! ```text
//! EventScriptCall  +0x1c  the script's number
//!                  +0x28 -> the move model spoken to with A, or who walked up to start the
//!                           scene; zero through other scenes, a sign, a TV
//!                  +0x2c -> the actor that started it
//! ```
//!
//! Over spike 320's festival capture, each of four talks with A pointed at the one person talked to,
//! and Hala's, Hau's, Kukui's and Lillie's lines, and the TV's, at nobody. Each script was built in
//! the same block, the one before it freed, so the event is checked to still be in a used block
//! before it is believed. Such a page is said with what the field's listing calls that person
//! (`pa3ds.core.names`): the game's own word for them, or the player's name. A line in a scene with
//! no plate names nobody: the Youngster in Kukui's battle on Route 1 spoke under the scene's script.
//!
//! Hau running up in Iki Town to battle the player points his scene's event at him, and Nebby's
//! "Pew!" at its end has no plate (sun_meeting_hau). So once a plate has shown under an event, its
//! pages with none are not taken for its person's: the people talked to with A had no plate on any
//! page.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::strbuf;
use crate::games::sm::{field, heaps};
use crate::py::Result;

pub const CLASS: &str = "N3App4Tool10TalkWindowE";
pub const UTIL: i64 = 0x60;
pub const SPEAKER: i64 = 0xA8;
pub const UTIL_CLASS: &str = "N3app4util7G2DUtilE";
pub const UTIL_WINDOW: i64 = 0x34;
pub const EVENT: &str = "N5Field15EventScriptCallE";
pub const EVENT_MODEL: i64 = 0x28;

/// `Callable[[int], str | None]`: what to call the person on a move model, or None.
pub type SpokenTo = Rc<dyn Fn(i64) -> Result<Option<String>>>;

/// Who is saying a message window's message: the name on its talk window's plate, or with
/// none, the person the player spoke to with A.
///
/// Shared: the announcements hold `name_for` while the profile tracks the talk windows, so the
/// lists are in a `RefCell` and every method takes `&self`.
pub struct Speakers {
    memory: Rc<dyn Memory>,
    names: Rc<ClassNames>,
    spoken_to: SpokenTo,
    talk: RefCell<Vec<i64>>,
    events: RefCell<Vec<i64>>,
    /// Script events, as (where, model), a plate has shown under.
    plated: RefCell<HashSet<(i64, i64)>>,
}

impl Speakers {
    pub fn new(memory: Rc<dyn Memory>, names: Rc<ClassNames>) -> Self {
        Speakers::with(memory, names, Rc::new(|_model| Ok(None)))
    }

    /// `spoken_to` says what to call the person on a move model, or None.
    pub fn with(memory: Rc<dyn Memory>, names: Rc<ClassNames>, spoken_to: SpokenTo) -> Self {
        Speakers {
            memory,
            names,
            spoken_to,
            talk: RefCell::new(Vec::new()),
            events: RefCell::new(Vec::new()),
            plated: RefCell::new(HashSet::new()),
        }
    }

    /// Read these talk windows and script events from now on: in place of those read so far,
    /// or, `adding` those a sweep of the blocks just allocated found, beside them.
    pub fn track(
        &self,
        windows: impl IntoIterator<Item = i64>,
        adding: bool,
        events: impl IntoIterator<Item = i64>,
    ) {
        let talk = kept(&self.talk.borrow(), windows, adding);
        *self.talk.borrow_mut() = talk;
        let events = kept(&self.events.borrow(), events, adding);
        *self.events.borrow_mut() = events;
    }

    /// The name on the plate over this message window, or with none, the name of whoever
    /// the player spoke to with A; None for neither, or no talk window showing it.
    pub fn name_for(&self, window: i64) -> Result<Option<String>> {
        let talks = self.talk.borrow().clone();
        for talk in talks {
            if self.names.of_object(talk)?.as_deref() != Some(CLASS) {
                continue;
            }
            let util = u32(&self.memory.read(talk + UTIL, 4)?, 0)?;
            if self.names.of_object(util)?.as_deref() != Some(UTIL_CLASS) {
                continue;
            }
            if u32(&self.memory.read(util + UTIL_WINDOW, 4)?, 0)? != window {
                continue;
            }
            let buffer = u32(&self.memory.read(talk + SPEAKER, 4)?, 0)?;
            let plate = strbuf::label(&*self.memory, buffer)?;
            if let Some(plate) = plate
                && !plate.is_empty()
            {
                let running = self.running()?;
                self.plated.borrow_mut().extend(running);
                return Ok(Some(plate));
            }
            return self.spoken_with_a();
        }
        Ok(None)
    }

    /// What to call the person the script running now was started by speaking to, or None
    /// for a script nobody was spoken to for, or one a plate has shown under.
    fn spoken_with_a(&self) -> Result<Option<String>> {
        if let Some(running) = self.running()?.into_iter().next() {
            return if self.plated.borrow().contains(&running) {
                Ok(None)
            } else {
                (self.spoken_to)(running.1)
            };
        }
        Ok(None)
    }

    /// (where, model) of each script event still in a used block that has a model.
    fn running(&self) -> Result<Vec<(i64, i64)>> {
        let mut found: Vec<(i64, i64)> = Vec::new();
        let events = self.events.borrow().clone();
        for event in events {
            let header = self.memory.read(
                event - field::OBJECT - heaps::BLOCK_HEADER,
                heaps::BLOCK_HEADER,
            )?;
            if u16(&header, 0)? != heaps::USED_BLOCK
                || self.names.of_object(event)?.as_deref() != Some(EVENT)
            {
                continue;
            }
            let model = u32(&self.memory.read(event + EVENT_MODEL, 4)?, 0)?;
            if model != 0 {
                found.push((event, model));
            }
        }
        Ok(found)
    }
}

fn kept(kept: &[i64], found: impl IntoIterator<Item = i64>, adding: bool) -> Vec<i64> {
    if adding {
        // Each is tested against those read so far, not against those added before it.
        let mut all = kept.to_vec();
        all.extend(found.into_iter().filter(|at| !kept.contains(at)));
        all
    } else {
        found.into_iter().collect()
    }
}

/// The message windows of these classes that these `G2DUtil`s point at now.
pub fn windows(
    memory: &dyn Memory,
    names: &ClassNames,
    utils: impl IntoIterator<Item = i64>,
    classes: &[&str],
) -> Result<Vec<i64>> {
    let mut found: Vec<i64> = Vec::new();
    for util in utils {
        let head = memory.read(util, UTIL_WINDOW + 4)?;
        if names.of_vtable(u32(&head, 0)?)?.as_deref() != Some(UTIL_CLASS) {
            continue;
        }
        let window = u32(&head, UTIL_WINDOW)?;
        if window != 0
            && names
                .of_object(window)?
                .is_some_and(|name| classes.contains(&name.as_str()))
        {
            found.push(window);
        }
    }
    Ok(found)
}
