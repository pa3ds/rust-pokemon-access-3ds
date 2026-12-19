//! Sun's save language and event works, followed from the GameManager the executable names
//! (`sm.savedata`), and the names it exports (`core.cro`).

use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::cro;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::sm::savedata::{CLASS, EVENT_WORK, INSTANCE, LANGUAGE_GETTER, Save};
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT};

const INSTANCE_AT: i64 = 0x0067206C;
const GETTER_AT: i64 = 0x004A85C4;
const MANAGER: i64 = 0x30100000;
const GAME_DATA: i64 = 0x30200000;
const SAVE: i64 = 0x30300000;

fn put(data: &mut [u8], at: usize, values: &[u32]) {
    for (n, value) in values.iter().enumerate() {
        data[at + 4 * n..at + 4 * n + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// A static.crs naming `named`, its one segment from 0x00100000 holding them all.
fn crs(named: &IndexMap<String, i64>) -> Vec<u8> {
    let mut data = vec![0u8; 0x200];
    data[0x80..0x84].copy_from_slice(cro::MAGIC);
    let (segments_at, named_at, strings_at) = (0x138, 0x150, 0x180);
    put(&mut data, segments_at, &[0x00100000, 0x00700000, 0]);
    put(&mut data, cro::SEGMENTS as usize, &[segments_at as u32, 1]);
    put(
        &mut data,
        cro::NAMED as usize,
        &[named_at as u32, named.len() as u32],
    );
    let mut at = strings_at;
    for (i, (name, address)) in named.iter().enumerate() {
        let mut raw = name.as_bytes().to_vec();
        raw.push(0);
        data[at..at + raw.len()].copy_from_slice(&raw);
        put(
            &mut data,
            named_at + 8 * i,
            &[at as u32, ((address - 0x00100000) << 4) as u32],
        );
        at += raw.len();
    }
    data
}

fn game(language: u8, my_status: i64, class_name: &str) -> (Arc<dyn Memory>, Arc<ClassNames>) {
    let memory = FakeMemory::new();
    let vtable = FakeClasses::new(memory.clone()).add(class_name);
    memory.u32(GETTER_AT, &[0xE5D0003D]); // ldrb r0, [r0, #0x3d]
    memory.u32(INSTANCE_AT, &[MANAGER]);
    memory.u32(MANAGER + 0x24, &[GAME_DATA]);
    memory.u32(GAME_DATA + 0x04, &[SAVE]);
    memory.u32(SAVE + my_status, &[vtable]);
    memory.write(SAVE + my_status + 0x3D, &[language]);
    let memory: Arc<dyn Memory> = memory;
    let names = Arc::new(ClassNames::new(memory.clone(), CODE));
    (memory, names)
}

/// `_game(language)`: Sun's record, of its own class.
fn sun(language: u8) -> (Arc<dyn Memory>, Arc<ClassNames>) {
    game(language, SUN_LAYOUT.my_status, CLASS)
}

fn exports() -> IndexMap<String, i64> {
    IndexMap::from([
        (INSTANCE.to_string(), INSTANCE_AT),
        (LANGUAGE_GETTER.to_string(), GETTER_AT),
    ])
}

#[test]
fn test_the_crs_names_each_export_at_its_segments_address() {
    assert_eq!(cro::exports(&crs(&exports())).unwrap(), exports());
    assert_eq!(cro::exports(&[0u8; 0x200]).unwrap(), IndexMap::new());
}

/// Read at the getter's own offset, 0x3d, as Sun's and Ultra Sun's saves said English live.
#[test]
fn test_the_language_is_the_records_byte_down_the_game_managers_pointers() {
    let (memory, names) = sun(3);
    assert_eq!(
        Save::new(memory, names, &exports(), SUN_LAYOUT)
            .language()
            .unwrap()
            .as_deref(),
        Some("fr")
    );
}

#[test]
fn test_ultra_sun_keeps_its_record_further_into_the_save() {
    let (memory, names) = game(2, ULTRA_LAYOUT.my_status, CLASS);
    assert_eq!(
        Save::new(memory.clone(), names.clone(), &exports(), ULTRA_LAYOUT)
            .language()
            .unwrap()
            .as_deref(),
        Some("en")
    );
    assert_eq!(
        Save::new(memory, names, &exports(), SUN_LAYOUT)
            .language()
            .unwrap(),
        None
    );
}

#[test]
fn test_a_chain_that_leads_to_another_class_reads_no_language() {
    let (memory, names) = game(2, SUN_LAYOUT.my_status, "N8Savedata9MyItemE");
    assert_eq!(
        Save::new(memory, names, &exports(), SUN_LAYOUT)
            .language()
            .unwrap(),
        None
    );
}

#[test]
fn test_a_rom_without_the_names_reads_nothing() {
    let (memory, names) = sun(2);
    assert_eq!(
        Save::new(memory, names, &IndexMap::new(), SUN_LAYOUT)
            .language()
            .unwrap(),
        None
    );
}

/// `_works(at, class_name)`.
fn works_at(at: i64, class_name: &str) -> (Arc<dyn Memory>, Arc<ClassNames>) {
    let (_fake, memory, names) = works_in(at, class_name);
    (memory, names)
}

/// `works_at`, with the fake itself to write more of the save in.
fn works_in(at: i64, class_name: &str) -> (Arc<FakeMemory>, Arc<dyn Memory>, Arc<ClassNames>) {
    let fake = FakeMemory::new();
    let memory = fake.clone();
    let vtable = FakeClasses::new(memory.clone()).add(class_name);
    memory.u32(INSTANCE_AT, &[MANAGER]);
    memory.u32(MANAGER + 0x24, &[GAME_DATA]);
    memory.u32(GAME_DATA + 0x04, &[SAVE]);
    memory.u32(SAVE + at, &[vtable]);
    memory.write(SAVE + at + 4 + (0x4131 - 0x4000) * 2, &4u16.to_le_bytes());
    let memory: Arc<dyn Memory> = memory;
    let names = Arc::new(ClassNames::new(memory.clone(), CODE));
    (fake, memory, names)
}

/// Route 1's steps' work, 4 on sun_route_1_zone_line's save (spike 325, `works`); one not set
/// is 0, and a number below the works is none.
#[test]
fn test_an_event_work_is_its_u16_in_the_save_s_event_works() {
    let (memory, names) = works_at(SUN_LAYOUT.event_works, EVENT_WORK);
    let works = Save::new(memory, names, &exports(), SUN_LAYOUT);
    assert_eq!(
        (
            works.work(0x4131).unwrap(),
            works.work(0x40A8).unwrap(),
            works.work(0x3FFF).unwrap()
        ),
        (Some(4), Some(0), None)
    );
}

/// Flag 0x2dd, set in the world through the altar, hides the canyon's way to one altar and
/// flag 0x2de the other's (`zones.WARP_HIDDEN`).
#[test]
fn test_an_event_flag_is_its_bit_after_the_works() {
    let (fake, memory, names) = works_in(SUN_LAYOUT.event_works, EVENT_WORK);
    let at = SAVE + SUN_LAYOUT.event_works + 0x7D4 + 0x2DD / 8;
    fake.write(at, &[1 << (0x2DD % 8)]);
    let works = Save::new(memory, names, &exports(), SUN_LAYOUT);
    assert_eq!(
        [0x2DD, 0x2DE, 0].map(|number| works.work(number).unwrap()),
        [Some(1), Some(0), None]
    );
}

#[test]
fn test_ultra_sun_keeps_its_event_works_further_into_the_save() {
    let (memory, names) = works_at(ULTRA_LAYOUT.event_works, EVENT_WORK);
    assert_eq!(
        Save::new(memory.clone(), names.clone(), &exports(), ULTRA_LAYOUT)
            .work(0x4131)
            .unwrap(),
        Some(4)
    );
    assert_eq!(
        Save::new(memory, names, &exports(), SUN_LAYOUT)
            .work(0x4131)
            .unwrap(),
        None
    );
}

#[test]
fn test_event_works_that_are_another_class_read_nothing() {
    let (memory, names) = works_at(SUN_LAYOUT.event_works, "N8Savedata8MyStatusE");
    assert_eq!(
        Save::new(memory, names, &exports(), SUN_LAYOUT)
            .work(0x4131)
            .unwrap(),
        None
    );
}
