//! Sun's PC Box: the slot under the cursor and the Pokémon in it, the slot from the Box's frame and
//! the Pokémon from the save's boxes and the party the Box keeps, laid out as us_pc has them.

use std::rc::Rc;
use std::sync::Arc;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_battle::record_of;
use crate::core::rtti::ClassNames;
use crate::games::common::pokemon;
use crate::games::sm::screens::r#box::{self, BoxReader};

const FRAME: i64 = 0x30000BCC;
const PROCESS: i64 = 0x30001000;
const WORK: i64 = 0x30409144;
const SETTINGS: i64 = 0x32DE3298;
const STORAGE: i64 = 0x33000000;
const PARAMS: i64 = 0x30500000;

struct Box {
    memory: Arc<FakeMemory>,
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
        );
        reader.track([FRAME], false);
        Box { memory, reader }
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

#[test]
fn test_a_slot_is_said_by_its_row_and_column_with_the_pokemon_in_it_or_empty() {
    let mut shown = Box::new();
    shown.party(&["Dart", "Nyah"]);
    shown.stored(0, 5, Some("Slowpoke"));
    assert_eq!(shown.at(5), ["row 1, column 6, Slowpoke"]);
    assert_eq!(shown.at(4), ["row 1, column 5, empty"]);
    assert_eq!(shown.at(30), ["Party 1, Dart"]);
    assert!(shown.at(30).is_empty());
    assert_eq!(shown.at(35), ["Party 6, empty"]);
}

#[test]
fn test_a_slot_is_said_by_the_box_shown() {
    let mut shown = Box::new();
    shown.stored(0, 0, Some("Slowpoke"));
    shown.stored(1, 0, Some("Wingull"));
    assert_eq!(shown.at(0), ["row 1, column 1, Slowpoke"]);
    assert_eq!(shown.at_in(0, 1), ["row 1, column 1, Wingull"]);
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

#[test]
fn test_nothing_is_said_where_the_box_is_not_the_save_s() {
    let mut shown = Box::new();
    shown.memory.u32(SETTINGS + r#box::STORED, &[0]);
    assert!(shown.at(0).is_empty());
    shown.memory.u32(WORK, &[0]);
    assert!(shown.at(30).is_empty());
}
