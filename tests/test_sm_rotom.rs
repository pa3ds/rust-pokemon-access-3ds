//! Rotom's eyes, said as they begin to ask for a touch and offered to touch mode only then, over
//! the field menu's fields as the rig read them in us_trying_roto_loto's save (2026-12-19).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_sm_touch::sun_s_words;
use crate::core::rtti::ClassNames;
use crate::core::words;
use crate::games::sm::rotom::{self, RotomEyes};
use crate::games::sm::talk::MENU_CLASS;

const MENU: i64 = 0x31842600;
const SAVE: i64 = 0x33015408;
const STILL: i64 = 0x06;
const SAD: i64 = 0x5C;

/// `Dex.set`'s arguments, each as the Python defaults it.
struct Set {
    face: i64,
    ready: u8,
    speaking: i64,
    loto: u8,
}

impl Default for Set {
    fn default() -> Self {
        Set {
            face: STILL,
            ready: 0,
            speaking: 0,
            loto: 0,
        }
    }
}

/// The field menu with Rotom still, its eyes asking for nothing.
struct Dex {
    memory: Arc<FakeMemory>,
    at: Rc<Cell<i64>>,
    eyes: RotomEyes,
}

impl Dex {
    fn new() -> Self {
        words::r#use(Some(sun_s_words()));
        let memory = FakeMemory::new();
        memory.u32(MENU, &[FakeClasses::new(memory.clone()).add(MENU_CLASS)]);
        memory.u32(MENU + rotom::SAVE, &[SAVE]);
        let at = Rc::new(Cell::new(MENU));
        let eyes = RotomEyes::new(
            memory.clone(),
            Arc::new(ClassNames::new(memory.clone(), CODE)),
            {
                let at = at.clone();
                Rc::new(move || at.get())
            },
            "Rotom".to_string(),
        );
        let dex = Dex { memory, at, eyes };
        dex.set(Set::default());
        dex
    }

    fn set(&self, to: Set) {
        self.memory.write(MENU + rotom::VISIBLE, b"\x01");
        self.memory.u32(MENU + rotom::SPEAKING, &[to.speaking]);
        self.memory.u32(MENU + rotom::FACE, &[to.face]);
        self.memory.write(MENU + rotom::LOTO, &[to.loto]);
        self.memory
            .write(SAVE + rotom::SAVE_READY, &[0x8 | to.ready]);
    }

    fn poll(&self) -> Option<String> {
        self.eyes.poll().unwrap()
    }

    fn name(&self) -> Option<String> {
        self.eyes.name(MENU).unwrap()
    }
}

#[test]
fn test_eyes_that_begin_to_flash_or_droop_are_said_once() {
    let dex = Dex::new();
    assert_eq!(dex.poll(), None);
    dex.set(Set {
        face: SAD,
        ..Set::default()
    });
    assert_eq!(dex.poll().as_deref(), Some("Rotom looks sad"));
    assert_eq!(dex.poll(), None);
    dex.set(Set {
        speaking: 3, // A touch on an eye makes it wince.
        ..Set::default()
    });
    assert_eq!(dex.poll(), None);
    dex.set(Set {
        ready: 1,
        ..Set::default()
    });
    assert_eq!(dex.poll().as_deref(), Some("Rotom's eyes are flashing"));
    dex.at.set(0); // A battle, say: the view goes, and comes back with the eyes flashing still.
    assert_eq!(dex.poll(), None);
    dex.at.set(MENU);
    assert_eq!(dex.poll(), None);
    dex.set(Set::default());
    assert_eq!(dex.poll(), None);
    dex.set(Set {
        ready: 2,
        ..Set::default()
    });
    assert_eq!(dex.poll().as_deref(), Some("Rotom's eyes are flashing"));
}

#[test]
fn test_eyes_ready_under_a_line_of_rotom_s_are_said_once_the_game_flashes_them() {
    let dex = Dex::new();
    dex.set(Set {
        ready: 1,
        speaking: 1,
        ..Set::default()
    });
    assert!(dex.poll().is_none() && dex.name().is_none());
    dex.set(Set {
        ready: 1,
        ..Set::default()
    });
    assert_eq!(dex.poll().as_deref(), Some("Rotom's eyes are flashing"));
}

#[test]
fn test_the_eyes_are_named_for_touch_mode_only_while_a_touch_does_something() {
    let dex = Dex::new();
    assert_eq!(dex.name(), None);
    dex.set(Set {
        face: SAD,
        ..Set::default()
    });
    assert_eq!(dex.name().as_deref(), Some("Rotom's eyes"));
    dex.set(Set {
        ready: 1,
        loto: 5,
        ..Set::default()
    });
    assert!(dex.name().is_none() && dex.eyes.playing(MENU).unwrap());
}
