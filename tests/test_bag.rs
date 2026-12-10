//! The Bag's cursor source: the item its own objects say its list's cursor is on, and its pocket
//! (spike 297).

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{FakeClasses, FakeMemory};
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::screen::ScreenText;
use crate::games::gen6::screens::bag;

const ITEMS: [&str; 3] = ["???", "Master Ball", "Ultra Ball"];
const POCKETS: [&str; 3] = ["ITEMS", "MEDICINE", "TMs & HMs"];
const PROCESS: i64 = 0x08C652BC;
const MAIN: i64 = 0x0821C560;
const BLOCK: i64 = 0x0821D000;
const DRAW: i64 = 0x0821E000;

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// `NONE`: a poll with no cursor.
fn none() -> CursorPoll {
    CursorPoll::default()
}

fn nothing() -> IndexMap<i64, String> {
    IndexMap::new()
}

fn bag_objects(memory: &Arc<FakeMemory>, item: i64) {
    let classes = FakeClasses::new(memory.clone());
    memory.u32(PROCESS + 0x24, &[MAIN]);
    memory.u32(MAIN, &[classes.add(bag::MAIN)]);
    memory.u32(MAIN + 0x58, &[BLOCK]);
    memory.u32(BLOCK, &[DRAW]);
    memory.u32(DRAW, &[classes.add(bag::DRAW)]);
    memory.u16(DRAW + 0x10, item);
}

fn moved(cursor: i64, r#box: i64, rows: &[i64]) -> CursorPoll {
    let row = ScreenText::new(r#box, "Ultra Ball", false);
    CursorPoll {
        items: vec![CursorItem::new(cursor, vec![row.clone()], false)],
        under: vec![vec![row]],
        lists: IndexMap::new(),
        moving: HashSet::new(),
        rows: rows.iter().copied().collect(),
        chased: false,
    }
}

fn chosen_at(memory: &Arc<FakeMemory>, process: Rc<dyn Fn() -> Option<i64>>) -> bag::Chosen {
    bag::Chosen::new(
        memory.clone(),
        bag::ORAS,
        process,
        strings(&ITEMS),
        strings(&POCKETS),
    )
}

fn ultra_ball() -> IndexMap<i64, String> {
    IndexMap::from([(0x0C, "Ultra Ball".to_string())])
}

#[test]
fn test_the_lists_cursor_is_on_the_item_the_bags_objects_say() {
    let memory = FakeMemory::new();
    bag_objects(&memory, 2);
    let running: Rc<Cell<Option<i64>>> = Rc::new(Cell::new(Some(PROCESS)));
    let mut chosen = chosen_at(&memory, {
        let running = running.clone();
        Rc::new(move || running.get())
    });
    // The TM's bar over the party is a cursor of the Bag's too, but not its list's.
    assert_eq!(chosen.poll(&moved(0x0D, 5, &[])).unwrap().0, nothing());
    assert_eq!(chosen.poll(&moved(0x0C, 5, &[5])).unwrap().0, ultra_ball());
    assert_eq!(chosen.poll(&none()).unwrap().0, ultra_ball());
    memory.u16(DRAW + 0x10, 0);
    assert_eq!(
        chosen.poll(&none()).unwrap().0,
        nothing(),
        "an empty pocket"
    );
    running.set(None);
    assert_eq!(
        chosen.poll(&moved(0x0C, 5, &[5])).unwrap(),
        (nothing(), None)
    );
}

/// Built, the Bag shows its list's cursor; before, its pocket may not yet be the one open.
#[test]
fn test_the_pocket_is_named_as_it_changes_once_the_list_has_shown() {
    let memory = FakeMemory::new();
    bag_objects(&memory, 2);
    let mut chosen = chosen_at(&memory, Rc::new(|| Some(PROCESS)));
    assert_eq!(chosen.poll(&none()).unwrap().1, None);
    assert_eq!(
        chosen.poll(&moved(0x0C, 5, &[5])).unwrap().1.as_deref(),
        Some("ITEMS")
    );
    assert_eq!(chosen.poll(&none()).unwrap().1, None);
    memory.write(MAIN + 0x3C, &[2]);
    memory.u16(DRAW + 0x10, 0);
    assert_eq!(
        chosen.poll(&none()).unwrap(),
        (nothing(), Some("TMs & HMs".to_string())),
        "an empty pocket, its list's cursor gone"
    );
    assert_eq!(chosen.poll(&none()).unwrap().1, None);
}

/// The pockets' names are the first lines of a text file that goes on with the Bag's other
/// words: a byte past the five pockets would say one of them as a pocket.
#[test]
fn test_a_pocket_byte_past_the_bags_pockets_names_none() {
    let memory = FakeMemory::new();
    bag_objects(&memory, 2);
    let mut words = strings(&POCKETS);
    words.extend(strings(&["BERRIES", "KEY ITEMS", "USE", "GIVE"]));
    let mut chosen = bag::Chosen::new(
        memory.clone(),
        bag::ORAS,
        Rc::new(|| Some(PROCESS)),
        strings(&ITEMS),
        words,
    );
    memory.write(MAIN + 0x3C, &[5]);
    assert_eq!(chosen.poll(&moved(0x0C, 5, &[5])).unwrap().1, None);
    memory.write(MAIN + 0x3C, &[4]);
    assert_eq!(
        chosen.poll(&none()).unwrap().1.as_deref(),
        Some("KEY ITEMS")
    );
}

#[test]
fn test_objects_of_other_classes_say_nothing() {
    let memory = FakeMemory::new();
    bag_objects(&memory, 2);
    memory.u32(
        DRAW,
        &[FakeClasses::starting(memory.clone(), 0x00180000).add("N3app3bag8BagFrameE")],
    );
    let mut chosen = chosen_at(&memory, Rc::new(|| Some(PROCESS)));
    assert_eq!(chosen.poll(&moved(0x0C, 5, &[5])).unwrap().0, nothing());
}

/// or_bag_manual_sorting: 6 the list, 7 from Y's pick-up to the drop; or_nickname_reading_
/// regression: 12 GIVE's list, 17 its party.
#[test]
fn test_an_item_is_carried_while_the_bags_mode_says_so() {
    let memory = FakeMemory::new();
    bag_objects(&memory, 2);
    let running: Rc<Cell<Option<i64>>> = Rc::new(Cell::new(Some(PROCESS)));
    let mut chosen = chosen_at(&memory, {
        let running = running.clone();
        Rc::new(move || running.get())
    });
    for (mode, carrying) in [(6, false), (7, true), (12, false), (17, false)] {
        memory.write(MAIN + 0x40, &[mode]);
        assert_eq!(chosen.carrying().unwrap(), carrying, "mode {mode}");
    }
    memory.write(MAIN + 0x40, &[7]);
    running.set(None);
    assert!(!chosen.carrying().unwrap());
}

#[test]
fn test_x_keeps_the_pocket_and_the_draw_object_12_bytes_sooner() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    memory.u32(PROCESS + 0x24, &[MAIN]);
    memory.u32(MAIN, &[classes.add(bag::MAIN)]);
    memory.u32(MAIN + 0x4C, &[BLOCK]);
    memory.u32(BLOCK, &[DRAW]);
    memory.u32(DRAW, &[classes.add(bag::DRAW)]);
    memory.u16(DRAW + 0x10, 1);
    memory.write(MAIN + 0x30, &[1]);
    let mut chosen = bag::Chosen::new(
        memory.clone(),
        bag::XY,
        Rc::new(|| Some(PROCESS)),
        strings(&ITEMS),
        strings(&POCKETS),
    );
    assert_eq!(
        chosen.poll(&moved(0x0C, 5, &[5])).unwrap(),
        (
            IndexMap::from([(0x0C, "Master Ball".to_string())]),
            Some("MEDICINE".to_string())
        )
    );
}
