//! X's and Y's Berry field, each patch by what grows in it (`xy.berries`).

use std::collections::HashSet;

use indexmap::IndexMap;

use super::fake_memory::FakeMemory;
use super::fake_words::english_of;
use crate::core::discovery::Found;
use crate::games::common::field::things::Interactable;
use crate::games::gen6::field::berries::{RECORDS, SAVE_CLASS};
use crate::games::gen6::field::features::{Feature, Tracked};
use crate::games::xy;
use crate::games::xy::berries::{self, BERRY_FIELD, BerryField, patches};

const SAVE: i64 = 0x08C84784;

/// The words of a patch's record, by their numbers.
type Record = Vec<(usize, u16)>;

/// The field's list with these patches' records first, by their words' numbers.
fn listed(records: &[Record]) -> Vec<Interactable> {
    english_of(&xy::data());
    let memory = FakeMemory::new();
    let mut rows = Vec::new();
    for record in records {
        for word in 0..12 {
            let held = record.iter().find(|(at, _)| *at == word);
            rows.extend(held.map_or(0, |&(_, value)| value).to_le_bytes());
        }
    }
    rows.resize(patches().len() * berries::RECORD as usize, 0);
    memory.write(SAVE + RECORDS, &rows);
    let mut items = vec![String::new(); 155];
    items.push("Oran Berry".to_string());
    let field = BerryField::new(memory.clone(), items);
    let kinds: HashSet<String> = field
        .listed(BERRY_FIELD, &|_cell| Ok(None))
        .unwrap()
        .into_iter()
        .map(|item| item.kind)
        .collect();
    assert_eq!(kinds, HashSet::from(["berry spot".to_string()]));
    field
        .track(&Found {
            pages: memory.pages(),
            heap: IndexMap::from([(SAVE, SAVE_CLASS.to_string())]),
            partial: false,
        })
        .unwrap();
    assert!(
        field
            .listed(BERRY_FIELD + 1, &|_cell| Ok(None))
            .unwrap()
            .is_empty()
    );
    field.listed(BERRY_FIELD, &|_cell| Ok(None)).unwrap()
}

fn planted(stage: u16, words: &[usize]) -> Record {
    let mut record = vec![
        (berries::STAGE, stage),
        (berries::OCCUPIED, 1),
        (berries::ITEM, 155),
    ];
    record.extend(words.iter().map(|&word| (word, 1)));
    record
}

/// The records as y_berry_fields' save has them: a ripe Oran, an empty patch, one just planted,
/// dry until it is watered; and the stages between, as the field's lines say them.
#[test]
fn test_each_patch_is_said_by_what_grows_in_it() {
    let moist = [berries::MOIST];
    let found = listed(&[
        planted(6, &[]),
        Vec::new(),
        planted(0, &[]),
        planted(0, &moist),
        planted(1, &[]),
        planted(2, &moist),
        planted(3, &[]),
        planted(4, &moist),
        planted(5, &[]),
        planted(7, &[]),
        planted(3, &[berries::WEEDS]),
    ]);
    assert_eq!(
        found[..12]
            .iter()
            .map(|item| item.kind.as_str())
            .collect::<Vec<_>>(),
        [
            "harvestable Oran Berry tree",
            "soft soil",
            "dry planted berry",
            "planted berry",
            "dry berry sprout",
            "growing berry tree",
            "dry growing berry tree",
            "berry tree with buds",
            "dry berry tree in bloom",
            "withered berry tree",
            "dry growing berry tree with weeds",
            "soft soil"
        ]
    );
    assert!(found.iter().all(|item| item.category == "berries"));
    assert_eq!(
        [&found[0], &found[11], &found[35]].map(|item| (item.cell, item.size)),
        [((6, 19), (1, 2)), ((32, 19), (1, 2)), ((32, 27), (1, 2))]
    );
}

#[test]
fn test_a_tree_a_pokemon_shakes_is_listed_under_pokemon_too() {
    let found = listed(&[planted(5, &[berries::MOIST, berries::SHAKEN])]);
    assert_eq!(
        found[..2]
            .iter()
            .map(|item| (&*item.category, item.kind.as_str(), item.cell))
            .collect::<Vec<_>>(),
        [
            ("berries", "berry tree in bloom", (6, 19)),
            ("pokémon", "shaking tree", (6, 19))
        ]
    );
}
