//! The Festival Plaza's people told apart (`sm.field.plaza`), and the clothes' table out of a module
//! laid out as `KisekaeData.cro` is (`sm.rom.clothes`).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::cro;
use crate::core::folders::data_path;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::field::keys::ITEM_READ;
use crate::games::common::field::things::{Field, Interactable};
use crate::games::sm::field::plaza::{self, Plaza};
use crate::games::sm::rom::clothes::{self, Clothes, HAT, TOP, garments};
use crate::games::sm::rom::text::SunText;
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT};

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_navigate::{navigator, on, said};

const FIELD: i64 = 0x32000000;
const GIMMICK: i64 = 0x32001000;
const MODELS: i64 = 0x32002000;
const MANAGER: i64 = 0x32003000;
const SYSTEM: i64 = 0x32004000;
const GUEST: i64 = 0x32010000;
const BARE: i64 = 0x32011000;
const FACILITY: i64 = 0x32012000;
const ROW: i64 = 0x32013000;
const DRESSED: i64 = 0x32020000;
const NUDE: i64 = 0x32021000;

/// `TEXT`.
fn text() -> SunText {
    let words = [
        "lottery shop",
        "bouncy house",
        "haunted house",
        "Ghost Den ★",
    ];
    SunText::new(IndexMap::from([(
        plaza::WORDS,
        words.map(String::from).to_vec(),
    )]))
}

/// `NAMES`.
fn names() -> Clothes {
    Clothes {
        names: HashMap::from([
            ((HAT, 1, 4), "Trilby Hat White".to_string()),
            ((TOP, 1, 0), "Tank Top Red".to_string()),
            ((TOP, 0, 0), "Polo Shirt".to_string()),
        ]),
    }
}

/// The module's fixture, every test's: `use(sun_s_words())`.
fn use_words() {
    let words = Words::new(
        ENGLISH,
        Some(&data_path().unwrap().join("sm")),
        IndexMap::new(),
        Rc::new(|_: &str| {}),
    );
    words::r#use(Some(Rc::new(words.unwrap())));
}

#[test]
fn test_staff_are_known_by_their_facility_and_guests_by_their_clothes() {
    use_words();
    for layout in [SUN_LAYOUT, ULTRA_LAYOUT] {
        let memory = FakeMemory::new();
        let gimmick = FakeClasses::new(memory.clone()).add(plaza::GIMMICK);
        memory.u32(GIMMICK, &[gimmick]);
        memory.u32(FIELD + plaza::GIMMICK_AT, &[GIMMICK]);
        memory.u32(GIMMICK + plaza::MODELS, &[MODELS]);
        memory.u32(MODELS + plaza::MANAGER, &[MANAGER]);
        memory.u32(GIMMICK + plaza::SYSTEM, &[SYSTEM]);
        // The third facility, its row's first byte of its kind's word the kind and the rest its
        // own.
        let third = SYSTEM + layout.plaza_staff + 2 * plaza::FACILITY;
        memory.u32(third, &[FACILITY]);
        memory.u32(FACILITY + plaza::ROW, &[ROW]);
        memory.u32(ROW, &[1, 0x0102, 3]);
        memory.u32(MANAGER + plaza::GUESTS, &[GUEST, 0, BARE]);
        for (guest, model) in [(GUEST, DRESSED), (BARE, NUDE)] {
            memory.u32(guest + layout.plaza_guest, &[model]);
            let worn = guest + layout.plaza_guest + plaza::CLOTHES;
            let mut bare = vec![0xFF; 36];
            bare[..2].copy_from_slice(&1u16.to_le_bytes());
            memory.write(worn, &bare);
        }
        let worn = GUEST + layout.plaza_guest + plaza::CLOTHES;
        for ((_, at), index) in plaza::WORN.into_iter().zip([4i16, 0]) {
            memory.write(worn + at, &index.to_le_bytes());
        }
        let memory: Arc<dyn Memory> = memory;
        let class_names = Arc::new(ClassNames::new(memory.clone(), CODE));

        let people = |field: i64| {
            let (memory, class_names) = (memory.clone(), class_names.clone());
            Plaza::new(
                Rc::new(move |address, size| memory.read(address, size).map(Some)),
                Rc::new(|_starts: &[i64], _size| Ok(())),
                Rc::new(move |address| class_names.of_object(address)),
                Rc::new(move || Ok(field)),
                Rc::new(text()),
                Rc::new(names()),
                layout,
            )
            .people()
            .unwrap()
        };

        let about = |message: &str, what: &str| (message.to_string(), what.to_string());
        assert_eq!(
            people(FIELD),
            IndexMap::from([
                (
                    layout.plaza_model + 2,
                    about("plaza-staff", "haunted house Ghost Den ★")
                ),
                (
                    DRESSED,
                    about("plaza-guest", "Trilby Hat White, Tank Top Red")
                ),
            ])
        );
        // No field up.
        assert!(people(0).is_empty());
    }
}

#[test]
fn test_what_tells_somebody_apart_is_said_beside_their_name() {
    use_words();
    let staff = Interactable {
        source: DRESSED,
        move_model: true,
        about: Some((
            "plaza-staff".to_string(),
            "haunted house Ghost Den ★".to_string(),
        )),
        ..Interactable::new("people", "person", (94, 170))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![staff],
        ..Field::new(0x119, (94, 172))
    }));
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        ["person running haunted house Ghost Den star, 1 of 1, 2 north"]
    );
}

/// A module of one garment a category, its table's pointers left to be placed.
fn module() -> Vec<u8> {
    let mut data = vec![0u8; 0x400];
    let mut put = |at: i64, bytes: &[u8]| {
        data[at as usize..at as usize + bytes.len()].copy_from_slice(bytes);
    };
    let words = |words: &[i64]| -> Vec<u8> {
        words
            .iter()
            .flat_map(|&word| (word as u32).to_le_bytes())
            .collect()
    };
    put(cro::HEADER, cro::MAGIC);
    let (segment, pointers) = (0x180, 0x340);
    put(cro::SEGMENTS, &words(&[0x170, 1]));
    put(0x170, &words(&[segment, 0x1C0, 1]));
    put(cro::POINTERS, &words(&[pointers, 8]));
    for (i, category) in (0..).zip([5, 7, 6, 0, 1, 2, 3, 4]) {
        put(segment + 12 * i, &words(&[category, 0, 1]));
        put(pointers + 12 * i, &words(&[(12 * i + 4) << 4]));
        put(pointers + 12 * i + 4, &[cro::ADDRESS as u8, 0]);
        put(pointers + 12 * i + 8, &words(&[0x60 + 28 * i]));
        let garment = segment + 0x60 + 28 * i;
        put(garment, &words(&[1, 0]));
        put(garment + 8, &(30 + category as i16).to_le_bytes());
        put(garment + 10, &[1]);
        put(garment + 12, &(category as i16).to_le_bytes());
        let colour: i16 = if category == HAT { -1 } else { 0 };
        put(garment + 14, &colour.to_le_bytes());
    }
    data
}

#[test]
fn test_the_garments_are_read_by_their_table_s_shape() {
    let bare = module();
    assert!((0..8).all(|i| bare[0x184 + 12 * i..0x188 + 12 * i] == [0; 4]));
    let mut found = garments(&cro::placed(&bare).unwrap()).unwrap();
    found.sort();
    assert_eq!(found[0], (TOP, 1, 30, TOP, 0));
    assert_eq!(found[HAT as usize], (HAT, 1, 30 + HAT, HAT, -1));
    let names = ["Tank Top", "a", "b", "c", "d", "Trilby Hat"];
    let text = SunText::new(IndexMap::from([
        (clothes::NAMES, names.map(String::from).to_vec()),
        (clothes::COLOURS, vec!["Red".to_string()]),
    ]));
    let named = Clothes::of(&bare, &text).unwrap();
    assert_eq!(named.name(TOP, 1, 30), Some("Tank Top Red"));
    // A garment of no colour.
    assert_eq!(named.name(HAT, 1, 30 + HAT), Some("Trilby Hat"));
    assert_eq!(named.name(HAT, 0, 30 + HAT), None);
}
