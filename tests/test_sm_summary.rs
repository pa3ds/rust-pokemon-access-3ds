//! A summary's types, by the ROM's personal data (`sm.summary`).

use std::rc::Rc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::rtti::ClassNames;
use crate::games::common::pokemon;
use crate::games::sm::summary::{self, SummaryTypes, Types};
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT};

fn entry(first: u8, second: u8, forms: u8, index: u16) -> Vec<u8> {
    let mut data = vec![0u8; 0x54];
    data[summary::TYPE_1 as usize] = first;
    data[summary::TYPE_2 as usize] = second;
    let at = summary::FORM_INDEX as usize;
    data[at..at + 2].copy_from_slice(&index.to_le_bytes());
    data[summary::FORMS as usize] = forms;
    data
}

/// Rowlet is Grass and Flying (11, 2); Rattata Normal, its Alolan form, entry 4 here, Dark
/// and Normal; a single type is said once.
#[test]
fn test_a_species_types_and_a_form_s_own() {
    let types = Types {
        entries: vec![
            entry(0, 0, 1, 0),
            entry(11, 2, 1, 0),
            entry(0, 0, 2, 4),
            entry(9, 9, 1, 0),
            entry(16, 0, 1, 0),
        ],
        ..Default::default()
    };
    assert_eq!(types.of(1, 0).unwrap(), [11, 2]);
    assert_eq!(types.of(2, 0).unwrap(), [0]);
    assert_eq!(types.of(2, 1).unwrap(), [16, 0]);
    assert_eq!(types.of(3, 0).unwrap(), [9]);
    assert!(types.of(0, 0).unwrap().is_empty());
    assert!(types.of(99, 0).unwrap().is_empty());
}

/// A Pokémon record as the game stores it, with a constant that leaves its blocks in order.
fn record(species: i64) -> Vec<u8> {
    let mut plain = vec![0u8; pokemon::RECORD_SIZE as usize];
    let constant: i64 = 0x00000101;
    plain[0..4].copy_from_slice(&(constant as u32).to_le_bytes());
    plain[8..10].copy_from_slice(&(species as u16).to_le_bytes());
    let checksum = plain[pokemon::PLAIN as usize..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|word| u16::from_le_bytes(*word) as i64)
        .sum::<i64>()
        & 0xFFFF;
    let at = pokemon::CHECKSUM as usize;
    plain[at..at + 2].copy_from_slice(&(checksum as u16).to_le_bytes());
    let mut out = plain[..pokemon::PLAIN as usize].to_vec();
    out.extend(pokemon::crypt(&plain[pokemon::PLAIN as usize..], constant));
    out
}

/// Sun's frame keeps it at +0x70 and Ultra Sun's at +0x74, an object before it (spike 325):
/// read at Ultra Sun's +0x88 and +0x90, a file the frame loads in Sun, Sun's read none.
#[test]
fn test_the_summary_reads_the_pokemon_its_frame_keeps_in_each_version() {
    for layout in [SUN_LAYOUT, ULTRA_LAYOUT] {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let (frame, param, at) = (0x30010000, 0x30020000, 0x30030000);
        memory.u32(frame, &[classes.add(summary::FRAME)]);
        memory.u32(frame + layout.status_pokemon, &[param]);
        memory.u32(param, &[classes.add(pokemon::PARAM_CLASS)]);
        memory.u32(param + pokemon::PARAM_RECORD, &[at]);
        memory.write(at, &record(722));
        let mut entries: Vec<Vec<u8>> = (0..722).map(|_| entry(0, 0, 1, 0)).collect();
        entries.push(entry(11, 2, 1, 0));
        let reader = SummaryTypes::with(
            memory.clone(),
            Rc::new(ClassNames::new(memory.clone(), CODE)),
            Some(Types {
                entries,
                ..Default::default()
            }),
            IndexMap::from([(11, "Grass".to_string()), (2, "Flying".to_string())]),
            layout.status_pokemon,
        );
        reader.track([frame], false);
        assert_eq!(
            (reader.word(0).unwrap(), reader.word(1).unwrap()),
            (Some("Grass".to_string()), Some("Flying".to_string())),
            "{layout:?}"
        );
    }
}
