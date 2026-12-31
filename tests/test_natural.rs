//! The natural object behind a battle of X's, said once and again as it breaks (`xy.natural`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::fake_words::english_of;
use crate::core::rtti::ClassNames;
use crate::games::gen6::apps::{BATTLE, FIELD, RunningApp};
use crate::games::gen6::screens::battle_bag;
use crate::games::xy;
use crate::games::xy::natural;

const PROCESS: i64 = 0x08100000;
const GAUGE: i64 = 0x08110000;
const VIEW: i64 = 0x08120000;
const MAIN: i64 = 0x08130000;
const SETUP: i64 = 0x08140000;
const SCENE: i64 = 0x08150000;
const MODEL: i64 = 0x08160000;

/// A battle whose player's HP has been said, with an object of `kind` behind it.
struct Battle {
    memory: Arc<FakeMemory>,
    apps: Rc<RefCell<RunningApp>>,
    gauges: Rc<RefCell<Vec<i64>>>,
    reader: natural::NaturalObject,
}

impl Battle {
    fn new(kind: u8) -> Self {
        english_of(&xy::data());
        let memory = FakeMemory::new();
        memory.u32(GAUGE + battle_bag::VIEW, &[VIEW]);
        let classes = FakeClasses::starting(memory.clone(), CODE.0 + 0x8000);
        memory.u32(VIEW, &[classes.add(battle_bag::VIEW_CLASS)]);
        memory.u32(VIEW + natural::MAIN, &[MAIN]);
        memory.u32(MAIN + natural::SETUP, &[SETUP]);
        memory.u32(VIEW + natural::SCENE, &[SCENE]);
        memory.write(SETUP + natural::KIND, &[kind]);
        memory.u32(SCENE + natural::MODEL, &[MODEL]);
        memory.write(SCENE + natural::BROKEN, &[0]);
        let names = Arc::new(ClassNames::new(memory.clone(), CODE));
        let apps = Rc::new(RefCell::new(RunningApp::new(memory.clone(), names)));
        apps.borrow_mut().running = Some(BATTLE.to_string());
        apps.borrow_mut().process = Some(PROCESS);
        let gauges = Rc::new(RefCell::new(vec![GAUGE]));
        let reader = natural::NaturalObject::new(memory.clone(), apps.clone(), {
            let gauges = gauges.clone();
            Rc::new(move || gauges.borrow().clone())
        });
        Battle {
            memory,
            apps,
            gauges,
            reader,
        }
    }

    fn said(&mut self, polls: i64) -> Vec<String> {
        (0..polls)
            .filter_map(|_| self.reader.poll().unwrap())
            .collect()
    }

    fn shown(&self) -> Option<String> {
        self.reader.shown().unwrap()
    }
}

#[test]
fn test_what_stands_behind_a_battle_is_said_once_after_its_hp_and_again_as_it_breaks() {
    let mut battle = Battle::new(7);
    battle.gauges.borrow_mut().clear();
    assert!(battle.said(2).is_empty());
    battle.gauges.borrow_mut().push(GAUGE);
    // The HP is said by this poll, after what a game's own readers say.
    assert!(battle.said(1).is_empty());
    assert_eq!(battle.said(3), ["rock in the background"]);
    battle.memory.write(SCENE + natural::BROKEN, &[1]);
    assert_eq!(battle.said(3), ["rock broken"]);
}

#[test]
fn test_it_is_shown_while_it_stands_and_no_terrain_hides_it() {
    let mut battle = Battle::new(7);
    assert_eq!(battle.shown(), None);
    battle.said(2);
    assert_eq!(battle.shown().as_deref(), Some("rock in the background"));
    battle.memory.write(VIEW + natural::TERRAIN, &[1]);
    assert_eq!(battle.shown(), None);
    battle.memory.write(VIEW + natural::TERRAIN, &[0]);
    assert_eq!(battle.shown().as_deref(), Some("rock in the background"));
    battle.memory.write(SCENE + natural::BROKEN, &[1]);
    assert_eq!(battle.shown(), None);
    battle.said(1);
    assert_eq!(battle.shown(), None);
}

#[test]
fn test_the_next_battle_says_its_own() {
    let mut battle = Battle::new(7);
    assert_eq!(battle.said(3), ["rock in the background"]);
    battle.apps.borrow_mut().running = Some(FIELD.to_string());
    assert!(battle.said(1).is_empty());
    battle.apps.borrow_mut().running = Some(BATTLE.to_string());
    battle.memory.write(SETUP + natural::KIND, &[1]);
    assert_eq!(battle.said(3), ["red Berry tree in the background"]);
}

/// Fled, the battle's memory was another's a quarter of a second before its app was gone.
#[test]
fn test_a_battle_that_is_over_breaks_nothing() {
    let mut battle = Battle::new(7);
    assert_eq!(battle.said(2), ["rock in the background"]);
    battle.memory.write(SETUP + natural::KIND, &[247]);
    battle.memory.write(SCENE + natural::BROKEN, &[1]);
    assert!(battle.said(2).is_empty());
}

#[test]
fn test_an_object_the_scene_has_not_drawn_says_nothing() {
    let mut battle = Battle::new(7);
    battle.memory.u32(SCENE + natural::MODEL, &[0]);
    assert!(battle.said(3).is_empty());
}

#[test]
fn test_a_battle_with_none_says_nothing() {
    let mut battle = Battle::new(0);
    assert!(battle.said(3).is_empty());
    battle.memory.write(SCENE + natural::BROKEN, &[1]);
    assert!(battle.said(2).is_empty());
}
