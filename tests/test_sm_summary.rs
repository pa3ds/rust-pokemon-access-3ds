//! A summary's types, by the ROM's personal data (`sm.screens.summary`).

use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::rtti::ClassNames;
use crate::games::common::lyt;
use crate::games::common::pokemon;
use crate::games::sm::screens::summary::{self, SummaryTypes, Types};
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
            Arc::new(ClassNames::new(memory.clone(), CODE)),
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

const FRAME_AT: i64 = 0x30010000;

fn pages(memory: &Arc<FakeMemory>, page_at: i64) -> summary::Pages {
    summary::Pages::new(memory.clone(), Rc::new(|| Ok(Some(FRAME_AT))), page_at)
}

/// The memo is drawn over the stats, which stay on screen under it, so turning back to them
/// took only the memo away and they went unsaid (us_party). Each version keeps its page at its
/// own place: Sun's +0xb5, Ultra Sun's +0xba.
#[test]
fn test_a_turn_back_to_the_stats_is_told_a_poll_after_it_by_the_frames_page() {
    for layout in [SUN_LAYOUT, ULTRA_LAYOUT] {
        let memory = FakeMemory::new();
        let mut pages = pages(&memory, layout.status_page);
        let mut heard: Vec<bool> = Vec::new();
        for page in [0u8, 0, 1, 1, 1, 0, 0, 0] {
            memory.write(FRAME_AT + layout.status_page, &[page]);
            pages.poll(true).unwrap();
            heard.push(pages.back());
        }
        assert_eq!(
            heard,
            [false, false, false, false, false, false, true, false],
            "{layout:?}"
        );
    }
}

#[test]
fn test_a_page_left_with_the_summary_is_no_turn_when_the_next_opens() {
    let memory = FakeMemory::new();
    let mut pages = pages(&memory, SUN_LAYOUT.status_page);
    memory.write(FRAME_AT + SUN_LAYOUT.status_page, &[1]);
    pages.poll(true).unwrap();
    pages.poll(false).unwrap();
    memory.write(FRAME_AT + SUN_LAYOUT.status_page, &[0]);
    pages.poll(true).unwrap();
    pages.poll(true).unwrap();
    assert!(!pages.back());
}

/// The memo is drawn over the stats, which stay drawn, and turning to another Pokémon on the
/// memo wrote them again: its stats were said with its memo (us_pc, 65.5 s). The page tells it:
/// 1 the memo, 0 the stats, 2 Check Moves.
#[test]
fn test_the_memo_is_the_page_the_frame_keeps() {
    let memory = FakeMemory::new();
    let mut pages = pages(&memory, ULTRA_LAYOUT.status_page);
    let mut shown: Vec<bool> = Vec::new();
    for page in [0u8, 1, 1, 0, 2] {
        memory.write(FRAME_AT + ULTRA_LAYOUT.status_page, &[page]);
        pages.poll(true).unwrap();
        shown.push(pages.memo());
    }
    assert_eq!(shown, [false, true, true, false, false]);
    memory.write(FRAME_AT + ULTRA_LAYOUT.status_page, &[1]);
    pages.poll(false).unwrap();
    assert!(!pages.memo());
}

/// Ultra Sun's page reads 3 while the frame is built, then the stats: the stats were said
/// twice as the summary opened (us_party, 63.9 s).
#[test]
fn test_the_summary_opening_on_its_stats_is_no_turn_back() {
    let memory = FakeMemory::new();
    let mut pages = pages(&memory, ULTRA_LAYOUT.status_page);
    let mut heard: Vec<bool> = Vec::new();
    for page in [3u8, 0, 0] {
        memory.write(FRAME_AT + ULTRA_LAYOUT.status_page, &[page]);
        pages.poll(true).unwrap();
        heard.push(pages.back());
    }
    assert_eq!(heard, [false, false, false]);
}

/// The panel shows no move's name, only its description, read with its lines joined. A
/// description two moves of other categories share names none; one they share names theirs.
#[test]
fn test_a_move_panels_category_is_its_descriptions_moves() {
    let descriptions: Vec<Option<String>> = [
        Some(""),
        Some("A physical attack in which the user charges and\nslams."),
        Some("The user growls."),
        Some("Same words."),
        Some("Same words."),
        Some("Alike."),
        Some("Alike."),
        None,
    ]
    .iter()
    .map(|line| line.map(str::to_string))
    .collect();
    let categories = [0, 1, 0, 1, 2, 2, 2, 1];
    assert_eq!(
        summary::by_description(&descriptions, &categories),
        IndexMap::from([
            (
                "A physical attack in which the user charges and slams.".to_string(),
                1
            ),
            ("The user growls.".to_string(), 0),
            ("Alike.".to_string(), 2),
        ])
    );
}

/// A battle's move button as the fight menu builds one: its name beside its type icon.
fn button(first: i64, row: &'static str) -> Vec<(i64, (i64, &'static str))> {
    vec![
        (first, (1, row)),
        (first + 1, (first, "Main")),
        (first + 2, (first + 1, "Null_Passive")),
        (first + 3, (first + 2, "TextBox_00")),
        (first + 4, (first + 2, "Parts_Type")),
        (first + 5, (first + 4, "Icon_SkillType")),
    ]
}

/// A Z-Move's button is named no move's name, "Z-Growl", and its type icon was unsaid: it is
/// the type of the move button of its number, drawn under it. A Z-Move button with no move
/// button of its number has none.
///
/// Python's stands a class of its own in for `Layouts`; here the panes, numbered as there, are
/// laid out in fake memory and tracked.
#[test]
fn test_a_z_moves_type_is_the_type_of_the_move_of_its_number() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (_work, root) = fake.screen_with(0x30000000, false, false);
    let at = |pane: i64| {
        if pane == 1 {
            root
        } else {
            0x30010000 + pane * 0x100
        }
    };
    let mut panes: Vec<(i64, (i64, &str))> = vec![(1, (0, "RootPane"))];
    panes.extend(button(10, "PartsSkill_01"));
    panes.extend(button(20, "PartsZenryoku_01"));
    panes.extend(button(30, "PartsZenryoku_02"));
    for &(pane, (parent, name)) in &panes {
        if pane != 1 {
            fake.pane(at(pane), at(parent));
        }
        let mut bytes = name.as_bytes().to_vec();
        bytes.resize(lyt::NAME_SIZE as usize, 0);
        memory.write(at(pane) + fake.layouts.shape.name, &bytes);
    }
    fake.track().unwrap();
    let pictures = summary::Pictures::new(
        fake.layouts.clone(),
        Rc::new(|r#box: i64| Ok(r#box.to_string())),
        None,
        None,
        Rc::new(SummaryTypes::new(
            memory.clone(),
            Arc::new(ClassNames::new(memory.clone(), CODE)),
            None,
            IndexMap::new(),
        )),
    );
    assert_eq!(pictures.move_name(at(15)).unwrap(), Some(at(13)));
    assert_eq!(pictures.move_name(at(25)).unwrap(), Some(at(13)));
    assert_eq!(pictures.move_name(at(35)).unwrap(), None);
}
