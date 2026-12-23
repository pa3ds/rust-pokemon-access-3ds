//! Sun's PC Box: the slot under the cursor and the Pokémon in it, the slot from the Box's frame and
//! the Pokémon from the save's boxes and the party the Box keeps, laid out as us_pc has them.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_battle::{record_holding, record_of};
use super::test_sm_touch::sun_s_words;
use crate::core::rtti::ClassNames;
use crate::core::words;
use crate::games::common::pokemon;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::r#box::{self, BoxReader};
use crate::games::sm::screens::shop;

const FRAME: i64 = 0x30000BCC;
const PROCESS: i64 = 0x30001000;
const WORK: i64 = 0x30409144;
const SETTINGS: i64 = 0x32DE3298;
const STORAGE: i64 = 0x33000000;
const PARAMS: i64 = 0x30500000;

/// `SYSTEM`: a function, since a constant cannot hold it.
fn system() -> Rc<SunText> {
    let mut lines = vec![String::new(); 71];
    lines[43] = "Switch Box".into();
    lines[70] = "Back".into();
    Rc::new(SunText::new(IndexMap::from([
        (10, lines),
        (shop::ITEM_NAMES, vec!["None".into(), "Decidium Z".into()]),
    ])))
}

struct Box {
    memory: Arc<FakeMemory>,
    classes: FakeClasses,
    reader: BoxReader,
}

impl Box {
    fn new() -> Box {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        memory.u32(FRAME, &[classes.add(r#box::FRAME)]);
        memory.u32(PROCESS, &[classes.add(r#box::PROCESS)]);
        memory.u32(PROCESS + r#box::WORK, &[WORK]);
        memory.u32(PROCESS + r#box::SETTINGS, &[SETTINGS]);
        memory.u32(WORK, &[SETTINGS]);
        memory.u32(SETTINGS + r#box::STORED, &[STORAGE]);
        memory.u32(STORAGE, &[classes.add(r#box::STORAGE)]);
        let param_class = classes.add(pokemon::PARAM_CLASS);
        for index in 0..6 {
            let param = PARAMS + 0x200 * index;
            memory.u32(WORK + r#box::PARTY + 4 * index, &[param]);
            memory.u32(param, &[param_class, param + pokemon::RECORD_IN_PARAM]);
        }
        let mut reader = BoxReader::new(
            memory.clone(),
            Arc::new(ClassNames::new(memory.clone(), CODE)),
            Rc::new(|| Some(PROCESS)),
            Some(system()),
        );
        reader.track([FRAME], false);
        Box {
            memory,
            classes,
            reader,
        }
    }

    fn holds(&self) -> Option<i64> {
        self.reader.holds.borrow().as_ref().map(|held| held.species)
    }

    /// The tab in words, asked twice.
    fn tabs(&mut self) -> Vec<Option<String>> {
        (0..2).map(|_| self.reader.tabs.poll().unwrap()).collect()
    }

    /// The save's boxes by name.
    fn named(&self, titles: &[&str]) {
        let saved = 0x30700000;
        self.memory.u32(SETTINGS, &[saved]);
        self.memory.u32(saved, &[self.classes.add(r#box::SAVED)]);
        for (number, name) in titles.iter().enumerate() {
            let at = saved + r#box::BOX_NAMES + r#box::BOX_NAME * number as i64;
            self.memory.write(at, &utf16(name));
        }
    }

    /// The party as the Box keeps it, closed up, the rest empty.
    fn party(&self, nicknames: &[&str]) {
        for index in 0..6 {
            let held = match nicknames.get(index) {
                Some(nickname) => record_of(nickname, pokemon::FEMALE, 79),
                None => vec![0u8; pokemon::RECORD_SIZE as usize],
            };
            self.memory.write(
                PARAMS + 0x200 * index as i64 + pokemon::RECORD_IN_PARAM,
                &held,
            );
        }
    }

    fn stored(&self, shown: i64, slot: i64, nickname: Option<&str>) {
        let held = match nickname {
            None => vec![0u8; pokemon::RECORD_SIZE as usize],
            Some(nickname) => record_of(nickname, pokemon::FEMALE, 79),
        };
        self.memory.write(
            STORAGE + r#box::RECORDS + (shown * 30 + slot) * pokemon::RECORD_SIZE,
            &held,
        );
    }

    /// `at(slot)`: box 0 shown.
    fn at(&mut self, slot: i64) -> Vec<String> {
        self.at_in(slot, 0)
    }

    /// Put the cursor on `slot` of box `shown`, and poll till it settles.
    fn at_in(&mut self, slot: i64, shown: i64) -> Vec<String> {
        self.memory.u32(FRAME + r#box::SLOT, &[slot]);
        self.memory.u16(SETTINGS + r#box::SHOWN, shown);
        (0..r#box::STEADY + 1)
            .filter_map(|_| self.reader.poll().unwrap())
            .map(|focus| focus.label)
            .collect()
    }
}

/// `(name + "\0").encode("utf-16-le")`.
fn utf16(name: &str) -> Vec<u8> {
    name.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[test]
fn test_a_slot_is_said_by_its_row_and_column_with_the_pokemon_in_it_or_empty() {
    let mut shown = Box::new();
    shown.party(&["Dart", "Nyah"]);
    shown.stored(0, 5, Some("Slowpoke"));
    assert_eq!(shown.at(5), ["row 1, column 6, Slowpoke"]);
    assert_eq!(shown.holds(), Some(79));
    assert_eq!(shown.at(4), ["row 1, column 5, empty"]);
    assert_eq!(shown.holds(), None);
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    assert!(shown.at(30).is_empty());
    assert_eq!(shown.at(35), ["Party 6, empty"]);
}

#[test]
fn test_the_mode_is_the_one_flag_set_of_three() {
    let shown = Box::new();
    let setup = 0x30600000;
    shown.memory.u32(PROCESS + r#box::SETUP, &[setup]);
    // Normal, swap and multi-select; none set, and two, as one is written before the other.
    let said: Vec<Option<i64>> = [[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, 0], [1, 1, 0]]
        .iter()
        .map(|flags| {
            shown.memory.write(setup + r#box::MODES, flags);
            shown.reader.mode().unwrap()
        })
        .collect();
    assert_eq!(said, [Some(0), Some(1), Some(2), None, None]);
}

/// X turns the Box to held items, the party still beside it, and to Battle Teams, a team
/// beside it in the party's slots' place, which were said as the party's. The team's holds the
/// box and the slot of each of its Pokémon, and is said after the tab (us_pc).
#[test]
fn test_a_battle_team_s_slots_are_named_by_the_team_once_its_tab_is_said() {
    words::r#use(Some(sun_s_words()));
    let mut shown = Box::new();
    let (setup, saved) = (0x30600000, 0x30700000);
    shown.memory.u32(PROCESS + r#box::SETUP, &[setup]);
    shown.memory.u32(SETTINGS, &[saved]);
    shown.memory.u32(saved, &[shown.classes.add(r#box::SAVED)]);
    shown.memory.write(SETTINGS + r#box::TEAM_SHOWN, &[1]);
    for (slot, place) in [(2 << 8) | 4, r#box::NO_PLACE].into_iter().enumerate() {
        let at = saved + r#box::TEAMS + 12 + 2 * slot as i64;
        shown.memory.u16(at, place);
    }
    shown.party(&["Dart"]);
    shown.stored(2, 4, Some("Slowpoke"));

    let turn = |shown: &mut Box, flags: [u8; 3]| {
        shown.memory.write(setup + r#box::TABS, &flags);
        assert!(shown.at(30).is_empty(), "the tab is not said yet");
        shown.tabs()
    };

    shown.memory.write(setup + r#box::TABS, &[1, 0, 0]);
    assert_eq!(shown.tabs(), [None, None], "the Box opens on boxes");
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    assert_eq!(
        turn(&mut shown, [0, 1, 0]),
        [None, Some("held items".into())]
    );
    assert!(shown.at(30).is_empty(), "the party is still beside the box");
    assert_eq!(
        turn(&mut shown, [0, 0, 1]),
        [None, Some("Battle Teams".into())]
    );
    assert_eq!(shown.at(30), ["Team slot 1, Slowpoke"]);
    assert_eq!(shown.at(31), ["Team slot 2, empty"]);
    for (at, name) in [
        (r#box::BOX_NAMES, "Box 1"),
        (r#box::TEAM_NAMES + r#box::TEAM_NAME, "Team 2"),
    ] {
        shown.memory.write(saved + at, &utf16(name));
    }
    assert_eq!(shown.at(r#box::TEAM_TITLE), ["Team 2"]);
    assert_eq!(shown.at(r#box::BOX_TITLE), ["Box 1"]);
}

/// Isle Evelup opens the Box to choose who plays, the party's slots its group's, kept in the
/// save's Pelago: the party's names were said there, empty or filled (us_isle_evelup).
#[test]
fn test_an_isle_s_group_is_said_in_the_party_s_place() {
    words::r#use(Some(sun_s_words()));
    let mut shown = Box::new();
    let resort = 0x30800000;
    shown.party(&["Spark", "Rain"]);
    shown.memory.u32(SETTINGS + r#box::RESORT, &[resort]);
    shown
        .memory
        .u32(resort, &[shown.classes.add(r#box::RESORT_CLASS)]);
    shown.memory.write(SETTINGS + r#box::CALLED, &[5]);
    shown.memory.write(SETTINGS + r#box::TEAM_SHOWN, &[1]);
    let second = resort + r#box::GROUPS[0].1 + 6 * r#box::GROUP_RECORD;
    shown.memory.write(
        second + r#box::GROUP_RECORD,
        &record_of("Steenee", pokemon::FEMALE, 79),
    );
    assert_eq!(shown.at(30), ["Group slot 1, empty"]);
    assert_eq!(shown.at(31), ["Group slot 2, Steenee"]);
    shown.memory.write(SETTINGS + r#box::CALLED, &[0]);
    assert_eq!(shown.at(30), ["Party 1, Spark"], "a PC's Box");
}

#[test]
fn test_a_slot_is_said_by_the_box_shown() {
    let mut shown = Box::new();
    shown.stored(0, 0, Some("Slowpoke"));
    shown.stored(1, 0, Some("Wingull"));
    assert_eq!(shown.at(0), ["row 1, column 1, Slowpoke"]);
    assert_eq!(shown.at_in(0, 1), ["row 1, column 1, Wingull"]);
}

#[test]
fn test_a_box_turned_to_is_said_by_name_with_the_slot_only_where_its_pokemon_changed() {
    let mut shown = Box::new();
    shown.named(&["Box 1", "Eggs", "Box 3"]);
    shown.stored(1, 0, Some("Wingull"));
    assert!(
        shown.reader.names().unwrap().is_empty(),
        "the Box has not been said"
    );
    assert_eq!(
        shown.at(0),
        ["row 1, column 1, empty"],
        "its title is said as the Box opens"
    );
    assert_eq!(shown.at_in(0, 1), ["Eggs, row 1, column 1, Wingull"]);
    assert_eq!(shown.at_in(0, 2), ["Box 3, row 1, column 1, empty"]);
    assert_eq!(shown.at_in(0, 0), ["Box 1"]);
    assert_eq!(
        shown.reader.names().unwrap(),
        HashSet::from(["Box 1", "Eggs", "Box 3"].map(String::from))
    );
}

/// Carrying Dart, Party 1, into the box's first slot: the party closed up, Nyah its first,
/// and Dart in the box, read from the save and the Box's party, not from what each slot showed
/// when last passed, which the party closing up left stale (us_pc).
#[test]
fn test_a_pokemon_put_down_is_said_where_it_went_and_the_party_closed_up() {
    let mut shown = Box::new();
    shown.party(&["Dart", "Nyah", "Spark"]);
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    shown.memory.write(FRAME + 4, &[9]);
    assert_eq!(shown.at(0), ["row 1, column 1, empty"]);
    shown.party(&["Nyah", "Spark"]);
    shown.stored(0, 0, Some("Dart"));
    assert_eq!(shown.reader.poll().unwrap(), None, "not yet steady");
    assert_eq!(shown.at(0), ["row 1, column 1, Dart"]);
    assert_eq!(shown.at(31), ["Party 2, Spark"]);
    assert_eq!(shown.at(32), ["Party 3, empty"]);
}

#[test]
fn test_a_slot_is_not_said_until_it_has_read_the_same_polls_running() {
    let mut shown = Box::new();
    shown.party(&["Dart", "Nyah"]);
    shown.at(30);
    shown.memory.u32(FRAME + r#box::SLOT, &[31]);
    assert_eq!(shown.reader.poll().unwrap(), None);
    assert_eq!(shown.at(31), ["Party 2, Nyah"]);
}

const MAGNEMITE: [&str; 6] = ["Pokédex No.", "054", "Name", "Magnemite", "Spark", "Lv.5"];
const DART_HALF: [&str; 6] = ["Pokédex No.", "001", "Name", "Magnemite", "Dart", "Lv."];
const DART: [&str; 6] = ["Pokédex No.", "001", "Name", "Rowlet", "Dart", "Lv.10"];

fn words(panel: &[&str]) -> Vec<String> {
    panel.iter().map(|word| word.to_string()).collect()
}

/// Turning from Spark to Dart, a poll read Dart's name over the last one's species, "001 Name
/// Magnemite" (us_pc): the panel is said once it names the slot's Pokémon and reads the same
/// two polls running, once a slot is said, again on coming back to it, and never for an empty
/// slot, over which it keeps the last Pokémon's.
#[test]
fn test_the_panel_is_the_slot_s_details_once_it_names_its_pokemon_and_holds() {
    let mut shown = Box::new();
    shown.party(&["Dart", "Spark"]);
    assert_eq!(shown.at(31), ["Party 2, Spark"]);
    let said: Vec<bool> = (0..3)
        .map(|_| shown.reader.details(&words(&MAGNEMITE)))
        .collect();
    assert_eq!(said, [false, true, false]);
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    let said: Vec<bool> = [MAGNEMITE, DART_HALF, DART, DART]
        .iter()
        .map(|panel| shown.reader.details(&words(panel)))
        .collect();
    assert_eq!(said, [false, false, false, true]);
    assert_eq!(shown.at(32), ["Party 3, empty"]);
    let said: Vec<bool> = (0..2)
        .map(|_| shown.reader.details(&words(&DART)))
        .collect();
    assert_eq!(said, [false, false]);
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    assert!(shown.reader.details(&words(&DART)));
}

/// The panel keeps showing Dart as it is carried over Spark's slot, and its type icons are
/// named by the slot's Pokémon: it was said again, "Rowlet Type Electric Steel" (us_pc).
#[test]
fn test_a_pokemon_carried_off_its_slot_is_not_said_again_with_another_s_types() {
    let mut shown = Box::new();
    shown.party(&["Dart", "Spark"]);
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    assert!(shown.holds().is_some());
    let said: Vec<bool> = (0..2)
        .map(|_| shown.reader.details(&words(&DART)))
        .collect();
    assert_eq!(said, [false, true]);
    let moving = words(&[&DART[..], &["MOVING"]].concat());
    shown.memory.u32(FRAME + r#box::SLOT, &[31]);
    for _ in 0..r#box::STEADY - 1 {
        assert_eq!(shown.reader.poll().unwrap(), None);
        let said: Vec<bool> = (0..2).map(|_| shown.reader.details(&moving)).collect();
        assert_eq!(said, [false, false]);
    }
    // Back on its slot for one poll, the panel still read with Spark's types.
    shown.memory.u32(FRAME + r#box::SLOT, &[30]);
    assert_eq!(shown.reader.poll().unwrap(), None);
    assert!(!shown.reader.details(&moving));
    assert_eq!(shown.reader.poll().unwrap(), None);
    assert!(shown.reader.details(&moving));
}

/// The button draws no words (sun_pc_2), and is said by the box's menu's for the same view:
/// there each box is said by name, with whether its icon is drawn empty or full.
#[test]
fn test_the_button_below_the_box_and_the_view_of_every_box_it_opens_are_said() {
    words::r#use(Some(sun_s_words()));
    let mut shown = Box::new();
    shown.named(&["Box 1", "Eggs", "Box 3"]);
    for slot in 0..r#box::BOX_SLOTS {
        shown.stored(0, slot, Some("Slowpoke"));
    }
    shown.stored(1, 7, Some("Wingull"));
    assert_eq!(shown.at(r#box::SWITCH), ["Switch Box"]);
    assert_eq!(shown.holds(), None);
    let (view, hears) = (0x30800000, 0x30810000);
    shown.memory.u32(FRAME + r#box::EVERY_BOX, &[view]);
    shown
        .memory
        .u32(view, &[shown.classes.add(r#box::EVERY_BOX_CLASS)]);
    shown.memory.u32(view + r#box::KEYS_HEARD, &[hears]);
    shown
        .memory
        .u32(hears, &[shown.classes.add("N3App3Box11NotHearingE")]);
    assert!(
        shown.at(r#box::SWITCH).is_empty(),
        "the view is built and not up"
    );
    let mut said: Vec<String> = Vec::new();
    shown
        .memory
        .u32(hears, &[shown.classes.add(r#box::HEARING[0])]);
    for at in [1, 2, 3, 0] {
        shown.memory.u32(view + r#box::BOX_AT, &[at]);
        said.extend(shown.at(r#box::SWITCH));
    }
    assert_eq!(said, ["Box 1, full", "Eggs", "Box 3, empty", "Back"]);
}

#[test]
fn test_the_held_items_tab_says_what_each_pokemon_holds_after_its_name() {
    words::r#use(Some(sun_s_words()));
    let mut shown = Box::new();
    let setup = 0x30600000;
    shown.memory.u32(PROCESS + r#box::SETUP, &[setup]);
    shown.party(&["Dart", "Nyah"]);
    shown.memory.write(
        PARAMS + pokemon::RECORD_IN_PARAM,
        &record_holding("Dart", pokemon::FEMALE, 79, 1),
    );
    shown.memory.write(setup + r#box::TABS, &[1, 0, 0]);
    assert_eq!(shown.tabs(), [None, None]);
    assert_eq!(
        shown.at(30),
        ["Party 1, Dart"],
        "the boxes' tab leaves it to the details"
    );
    shown.memory.write(setup + r#box::TABS, &[0, 1, 0]);
    assert_eq!(shown.tabs(), [None, Some("held items".into())]);
    assert_eq!(
        shown.at(31),
        ["Party 2, Nyah"],
        "nothing held, nothing added"
    );
    assert_eq!(shown.at(30), ["Party 1, Dart, Decidium Z"]);
}

#[test]
fn test_nothing_is_said_where_the_box_is_not_the_save_s() {
    let mut shown = Box::new();
    shown.memory.u32(SETTINGS + r#box::STORED, &[0]);
    assert!(shown.at(0).is_empty());
    shown.memory.u32(WORK, &[0]);
    assert!(shown.at(30).is_empty());
}
