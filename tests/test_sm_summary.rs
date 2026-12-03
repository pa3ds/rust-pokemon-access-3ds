//! A summary's types, by the ROM's personal data (`sm.summary`).

use std::collections::HashSet;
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

const FRAME_AT: i64 = 0x30010000;

fn pages(memory: &Rc<FakeMemory>, page_at: i64) -> summary::Pages {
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
            pages.poll(true, &HashSet::new()).unwrap();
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
    pages.poll(true, &HashSet::new()).unwrap();
    pages.poll(false, &HashSet::new()).unwrap();
    memory.write(FRAME_AT + SUN_LAYOUT.status_page, &[0]);
    pages.poll(true, &HashSet::new()).unwrap();
    pages.poll(true, &HashSet::new()).unwrap();
    assert!(!pages.back());
}

/// The memo is drawn over the stats, which stay on screen, and turning to another Pokémon on
/// the memo wrote them again: its stats were said with its memo (us_pc, 65.5 s). The memo's own
/// layout is never covered, though it lingers a poll on the stats turned back to.
#[test]
fn test_the_memo_covers_the_stats_drawn_under_it() {
    let stats: HashSet<i64> = HashSet::from([0x30360554]);
    let memo: HashSet<i64> = HashSet::from([0x30360554, 0x3039D020]);
    let memory = FakeMemory::new();
    let mut pages = pages(&memory, ULTRA_LAYOUT.status_page);
    let mut covered: Vec<HashSet<i64>> = Vec::new();
    for (page, top) in [
        (0u8, &stats),
        (1, &memo),
        (1, &memo),
        (0, &memo),
        (1, &memo),
        (0, &stats),
    ] {
        memory.write(FRAME_AT + ULTRA_LAYOUT.status_page, &[page]);
        pages.poll(true, top).unwrap();
        covered.push(pages.covered());
    }
    let none = HashSet::new();
    assert_eq!(
        covered,
        [
            none.clone(),
            stats.clone(),
            stats.clone(),
            none.clone(),
            stats.clone(),
            none.clone()
        ]
    );
    pages.poll(false, &HashSet::new()).unwrap();
    assert_eq!(pages.covered(), none);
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
        pages.poll(true, &HashSet::new()).unwrap();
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
