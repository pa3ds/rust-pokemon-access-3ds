//! The Bag's cursor source in Sun and Ultra Sun: the item and pocket its frame has chosen
//! (`sm.bag`).

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::rtti::ClassNames;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::screen::ScreenText;
use crate::games::sm::sources::{BagKept, bag_items};
use crate::games::sm::text::SunText;
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT, VersionLayout, bag, shop};

const PROCESS: i64 = 0x33F68198;
const FRAME: i64 = 0x300004E4;
const CURSOR: i64 = 0x30018038;
const POCKETS: [&str; 7] = [
    "Medicine",
    "Items",
    "Z-Crystals",
    "TMs",
    "Berries",
    "Key Items",
    "Free Space",
];

/// The layout of the Bag's list, its rows' root.
const LIST: i64 = 0x309AC1A4;

fn items() -> Vec<String> {
    let mut items: Vec<String> = vec![String::new(); 23];
    items[4] = "Poké Ball".into();
    items[17] = "Potion".into();
    items[22] = "Paralyze Heal".into();
    items
}

pub(crate) fn cursors(words: &[&str]) -> CursorPoll {
    let items = if words.is_empty() {
        Vec::new()
    } else {
        vec![CursorItem::new(
            CURSOR,
            words
                .iter()
                .enumerate()
                .map(|(i, word)| ScreenText {
                    root: LIST,
                    ..ScreenText::new(0x3000 + i as i64, *word, false)
                })
                .collect(),
            false,
        )]
    };
    CursorPoll {
        items,
        ..CursorPoll::default()
    }
}

fn chosen(name: &str) -> IndexMap<i64, String> {
    IndexMap::from([(CURSOR, name.to_string())])
}

/// The cursor sources with nothing of a Bag said yet, for `_bag_items` alone: here what the
/// function keeps.
fn sources() -> BagKept {
    BagKept::default()
}

fn names_as_it_turns(layout: &VersionLayout) {
    // Potion in Medicine, then Poké Ball in Items: the item for the cursor whose words name it,
    // the pocket said once as it turns. Sun numbers Medicine 0, Ultra Sun 1.
    let (medicine, pocket_items) = (layout.bag_medicine, layout.bag_medicine + 1);
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    memory.u32(PROCESS, &[classes.add(bag::PROCESS)]);
    let (frame_at, item_at, pocket_at) = layout.bag_frame.unwrap_or((0, 0, 0));
    memory.u32(PROCESS + frame_at, &[FRAME]);
    memory.u32(FRAME, &[classes.add(bag::FRAME)]);
    let chose = |item: i64, pocket: i64| {
        memory.u16(FRAME + item_at, item);
        memory.u32(FRAME + pocket_at, &[pocket]);
    };
    let text = SunText {
        files: IndexMap::from([
            (shop::ITEM_NAMES, items()),
            (
                bag::POCKET_NAMES,
                POCKETS.iter().map(|p| p.to_string()).collect(),
            ),
        ]),
    };
    let mut source = bag::BagSource::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Some(Rc::new(text)),
        shop::ITEM_NAMES,
        Rc::new(|| Some(PROCESS)),
        layout.bag_frame,
        layout.bag_medicine,
        Rc::new(|| 0),
        None,
    );
    chose(17, medicine);
    assert_eq!(source.poll(&cursors(&[])).unwrap(), (IndexMap::new(), None));
    assert_eq!(
        source.poll(&cursors(&["Potion"])).unwrap(),
        (chosen("Potion"), Some("Medicine".into()))
    );
    chose(22, medicine);
    assert_eq!(
        source.poll(&cursors(&[])).unwrap(),
        (chosen("Paralyze Heal"), None)
    );
    chose(4, pocket_items);
    assert_eq!(
        source.poll(&cursors(&["Poké Ball"])).unwrap(),
        (chosen("Poké Ball"), Some("Items".into()))
    );
    assert_eq!(source.pocket.as_deref(), Some("Items"));
    memory.u32(PROCESS, &[classes.add("N5Field9FieldProcE")]);
    assert_eq!(
        source.poll(&cursors(&["Poké Ball"])).unwrap(),
        (IndexMap::new(), None)
    );
    assert_eq!(source.pocket, None);
    // Opened from the party: the list says its item the poll before the Bag's process is named,
    // and stands still.
    assert_eq!(
        source.poll(&cursors(&["Potion"])).unwrap(),
        (IndexMap::new(), None)
    );
    memory.u32(PROCESS, &[classes.add(bag::PROCESS)]);
    chose(17, medicine);
    assert_eq!(
        source.poll(&cursors(&[])).unwrap(),
        (chosen("Potion"), Some("Medicine".into()))
    );
}

/// Python's parametrized over `ULTRA_LAYOUT` (us_bag) and `SUN_LAYOUT` (sun_bag).
#[test]
fn test_the_bag_names_its_item_and_its_pocket_as_it_turns() {
    names_as_it_turns(&ULTRA_LAYOUT);
    names_as_it_turns(&SUN_LAYOUT);
}

/// us_battle_bag: the poll's fetch read the pocket a frame before the game wrote it and the
/// row after, "Poké Ball" said before "Poké Balls". The pocket is read as asked.
#[test]
fn test_the_frame_s_choice_is_read_as_the_poll_comes_to_it() {
    let (fetched, now) = (FakeMemory::new(), FakeMemory::new());
    let classes = FakeClasses::new(fetched.clone());
    fetched.u32(PROCESS, &[classes.add(bag::PROCESS)]);
    let (frame_at, item_at, pocket_at) = ULTRA_LAYOUT.bag_frame.unwrap_or((0, 0, 0));
    fetched.u32(PROCESS + frame_at, &[FRAME]);
    fetched.u32(FRAME, &[classes.add(bag::FRAME)]);
    for (memory, (item, pocket)) in [(&fetched, (17, 1)), (&now, (4, 2))] {
        memory.u16(FRAME + item_at, item);
        memory.u32(FRAME + pocket_at, &[pocket]);
    }
    let text = SunText {
        files: IndexMap::from([
            (shop::ITEM_NAMES, items()),
            (
                bag::POCKET_NAMES,
                POCKETS.iter().map(|p| p.to_string()).collect(),
            ),
        ]),
    };
    let mut source = bag::BagSource::new(
        fetched.clone(),
        Arc::new(ClassNames::new(fetched.clone(), CODE)),
        Some(Rc::new(text)),
        shop::ITEM_NAMES,
        Rc::new(|| Some(PROCESS)),
        ULTRA_LAYOUT.bag_frame,
        ULTRA_LAYOUT.bag_medicine,
        Rc::new(|| 0),
        Some(now.clone()),
    );
    assert_eq!(
        source.poll(&cursors(&["Poké Ball"])).unwrap(),
        (chosen("Poké Ball"), Some("Items".into()))
    );
}

/// us_party's pocket turns read "Poké Ball, Work Up" and "Oran Berry, Work Up" a poll, the
/// frame on TM01 as its row says "Work Up"; us_bag moved a Potion carried with Y, "Potion" again. Python makes a `CursorSources` with nothing
/// of a Bag said (`sources`): here the function it calls, given what it keeps.
#[test]
fn test_a_pocket_s_slide_says_no_two_items_and_a_carried_item_is_said_as_it_moves() {
    let mut reader = sources();
    let mut said = |polls: &[(&str, &[&str])]| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (name, words) in polls {
            let items = cursors(words).items;
            let found = bag_items(&mut reader, items, &chosen(name), &HashSet::new());
            out.extend(found.iter().map(|each| {
                each.pieces
                    .iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            }));
        }
        out
    };
    assert_eq!(
        said(&[
            ("Poké Ball", &["Poké Ball"]),
            ("Poké Ball", &["Poké Ball", "Work Up"]),
            ("TM01", &["Work Up"]),
        ]),
        ["Poké Ball", "Work Up"]
    );
    assert_eq!(
        said(&[
            ("Poké Ball", &["Poké Ball"]),
            ("TM01", &["Poké Ball", "Work Up"]),
            ("TM01", &["Work Up"]),
        ]),
        ["Poké Ball", "Work Up"]
    );
    assert_eq!(
        said(&[
            ("Oran Berry", &["Oran Berry", "Work Up"]),
            ("Oran Berry", &["Oran Berry"]),
        ]),
        ["Oran Berry"]
    );
    assert_eq!(
        said(&[("Potion", &["Potion"]), ("Potion", &["Potion"])]),
        ["Potion", "Potion"]
    );
}

/// What `bag_items` says over the polls, each the frame's name and the cursor's words, from a
/// `sources` of its own.
fn bag_said(polls: &[(&str, &[&str])]) -> Vec<String> {
    let mut reader = sources();
    let mut out: Vec<String> = Vec::new();
    for (name, words) in polls {
        let found = bag_items(
            &mut reader,
            cursors(words).items,
            &chosen(name),
            &HashSet::new(),
        );
        out.extend(found.iter().map(|each| {
            each.pieces
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        }));
    }
    out
}

/// us_pokemart's Sell: the row read as the game wrote it, "Poké B", the frame on Poké Ball.
#[test]
fn test_a_row_caught_half_written_waits_for_its_words() {
    assert_eq!(
        bag_said(&[
            ("Potion", &["Potion"]),
            ("Poké Ball", &["Poké B"]),
            ("Poké Ball", &["Poké Ball"]),
        ]),
        ["Potion", "Poké Ball"]
    );
}

/// us_bag: turning from Medicine to the Free Space, the row read "Paraly", the last item's
/// name cut to the new one's length, the frame on Potion.
#[test]
fn test_a_row_caught_with_the_last_name_cut_waits_for_its_words() {
    assert_eq!(
        bag_said(&[
            ("Paralyze Heal", &["Paralyze Heal"]),
            ("Potion", &["Paraly"]),
            ("Potion", &["Potion"]),
        ]),
        ["Paralyze Heal", "Potion"]
    );
}

/// sun_bag: Awakening dropped between Antidote and Paralyze Heal, the row under the cursor
/// "Potion" for most of a second, the frame on Awakening; a TM's row, its move, still says
/// the move.
#[test]
fn test_a_drop_says_the_item_dropped_where_the_row_names_another() {
    assert_eq!(
        bag_said(&[
            ("Awakening", &["Awakening"]),
            ("Awakening", &["Potion"]),
            ("Awakening", &["Potion"]),
            ("Antidote", &["Antidote"]),
            ("TM01", &["Work Up"]),
            ("TM01", &["Work Up"]),
        ]),
        [
            "Awakening",
            "Awakening",
            "Awakening",
            "Antidote",
            "Work Up",
            "Work Up"
        ]
    );
}

/// us_bag's Give: the frame's plates, their cursor from 6 to 0 to 1 as the keys choose, the
/// party from their IntermediateData's PokeParty; in a battle, its party's own PokemonParams.
#[test]
fn test_the_plate_chosen_is_its_partys_while_the_keys_choose() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let (plates, data, party, params) = (0x303D2FFC, 0x32DE33FC, 0x33F7F9B8, 0x30500000);
    memory.u32(PROCESS, &[classes.add(bag::PROCESS)]);
    memory.u32(
        PROCESS + ULTRA_LAYOUT.bag_frame.unwrap_or((0, 0, 0)).0,
        &[FRAME],
    );
    memory.u32(FRAME, &[classes.add(bag::FRAME)]);
    memory.u32(FRAME + bag::PLATES, &[plates]);
    memory.u32(plates, &[classes.add(bag::PLATES_CLASS)]);
    memory.u32(plates + bag::PLATE_PARTY, &[data]);
    memory.u32(data, &[party]);
    memory.u32(
        party,
        &(0..6).map(|i| params + 0x100 * i).collect::<Vec<_>>(),
    );
    let text = SunText {
        files: IndexMap::from([
            (shop::ITEM_NAMES, items()),
            (
                bag::POCKET_NAMES,
                POCKETS.iter().map(|p| p.to_string()).collect(),
            ),
        ]),
    };
    let mut source = bag::BagSource::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Some(Rc::new(text)),
        shop::ITEM_NAMES,
        Rc::new(|| Some(PROCESS)),
        ULTRA_LAYOUT.bag_frame,
        ULTRA_LAYOUT.bag_medicine,
        Rc::new(|| 0),
        None,
    );
    let mut chosen = |number: i64, keys: bool| {
        memory.u16(plates + bag::PLATE, number);
        memory.write(plates + bag::CHOOSING, &[u8::from(keys)]);
        source.poll(&cursors(&["Potion"])).unwrap();
        source.plate().unwrap()
    };
    assert_eq!(chosen(6, false), None);
    assert_eq!(chosen(0, true), Some((plates, 0, params)));
    assert_eq!(chosen(1, true), Some((plates, 1, params + 0x100)));
    assert_eq!(chosen(1, false), None);
    let mut battle = vec![0, 0, 0x30600000];
    battle.extend((0..6).map(|i| params + 0x10 * i));
    memory.u32(data, &battle);
    assert_eq!(chosen(2, true), Some((plates, 2, params + 0x20)));
}

/// sun_battle_and_z_moves: the pocket turned with the cursor on its fourth row, Super
/// Potion, to a pocket whose fourth is Awakening, nine letters, and the row read "Super Pot",
/// "Antidote" the poll after. A battle's Bag names no item, so the row waits on its own last
/// words; a name that is all there, and only looks cut, is said a poll late.
#[test]
fn test_a_battle_s_bag_s_row_caught_half_written_waits_a_poll() {
    // Python's `rows` defaults to `{LIST}`.
    let said = |polls: &[&[&str]], rows: &HashSet<i64>| -> Vec<String> {
        let mut reader = sources();
        let mut out: Vec<String> = Vec::new();
        for words in polls {
            for each in bag_items(&mut reader, cursors(words).items, &IndexMap::new(), rows) {
                out.push(
                    each.pieces
                        .iter()
                        .map(|p| p.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        out
    };
    let list = HashSet::from([LIST]);

    assert_eq!(
        said(&[&["Super Potion"], &["Super Pot"], &["Antidote"]], &list),
        ["Super Potion", "Antidote"]
    );
    assert_eq!(
        said(&[&["Super Potion"], &["Super Pot"], &[], &[]], &list),
        ["Super Potion", "Super Pot"]
    );
    assert_eq!(
        said(&[&["Potion"], &["Super Potion"], &["Potion"]], &list),
        ["Potion", "Super Potion", "Potion"]
    );
    // Another screen's cursor, or the field's Bag before it names its item, waits for nothing.
    assert_eq!(
        said(&[&["Super Potion"], &["Super Pot"]], &HashSet::new()),
        ["Super Potion", "Super Pot"]
    );
}
