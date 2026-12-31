//! A summary's types, by the ROM's personal data (`sm.screens.summary`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_sm_touch::sun_s_words;
use crate::core::rtti::ClassNames;
use crate::core::words;
use crate::games::common::lyt;
use crate::games::common::pictures::named;
use crate::games::common::pokemon::{self, Pokemon};
use crate::games::common::screen::ScreenText;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::summary::{
    self, Drawn, Pictures, SummaryTypes, Types, under_move_panel,
};
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT};
use crate::py::Result;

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

/// Python's `_Panes`, a class of its own in for `Layouts`, each pane by its parent and name: here
/// laid out in fake memory and tracked, each pane at `at` its number there.
pub struct Panes {
    pub memory: Arc<FakeMemory>,
    pub fake: FakeLayouts,
    pub at: HashMap<i64, i64>,
}

impl Panes {
    pub fn new(panes: &[(i64, (i64, &str))]) -> Panes {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let fake = FakeLayouts::new(&memory, &classes);
        let mut at: HashMap<i64, i64> = HashMap::new();
        for &(pane, (parent, name)) in panes {
            let address = if parent == 0 {
                fake.screen_with(0x30000000 + pane * 0x1000, false, false).1
            } else {
                0x30100000 + pane * 0x200
            };
            at.insert(pane, address);
            if parent != 0 {
                fake.pane(address, at[&parent]);
            }
            let mut bytes = name.as_bytes().to_vec();
            bytes.resize(lyt::NAME_SIZE as usize, 0);
            memory.write(address + fake.layouts.shape.name, &bytes);
        }
        fake.track().unwrap();
        Panes { memory, fake, at }
    }

    /// `SummaryTypes`, which Python casts None in for where nothing is asked of it.
    fn types(&self) -> Rc<SummaryTypes> {
        Rc::new(SummaryTypes::new(
            self.memory.clone(),
            Arc::new(ClassNames::new(self.memory.clone(), CODE)),
            None,
            IndexMap::new(),
        ))
    }

    /// `summary.Pictures(layouts, str, None, None, None, _images(image), lambda: None)`.
    fn pictures(&self, image: Option<&'static str>) -> Pictures {
        Pictures::new(
            self.fake.layouts.clone(),
            Rc::new(|r#box: i64| Ok(r#box.to_string())),
            None,
            None,
            self.types(),
            Rc::new(Image(image)),
            Rc::new(|| None),
        )
    }

    /// A picture's or a TextBox's piece, hung from `parent`.
    pub fn piece(&self, r#box: i64, text: &str, parent: i64, picture: bool) -> ScreenText {
        ScreenText {
            parent: self.at[&parent],
            picture,
            ..ScreenText::new(self.at[&r#box], text, false)
        }
    }
}

/// A reader of images that finds this one drawn.
struct Image(Option<&'static str>);

impl Drawn for Image {
    fn name(&self, _picture: i64) -> Result<Option<String>> {
        Ok(self.0.map(str::to_string))
    }

    fn keep(&self, _roots: &IndexSet<i64>) {}

    fn words(&self, _picture: i64) -> Result<Option<String>> {
        Ok(self.0.and_then(named))
    }

    /// Python's has none: nothing here asks it.
    fn cut_from(&self, _picture: i64) -> Result<Option<(i64, i64)>> {
        unreachable!("no picture here is cut from a sheet")
    }
}

/// One pane on every move button, its image the answer: `Battle_Kouka_03` draws "Effective"
/// in English (sun_battle_and_z_moves). An image no file names is said as nothing.
#[test]
fn test_a_move_button_s_tag_says_how_well_the_move_works() {
    let mut panes = vec![(1, (0, "RootPane"))];
    panes.extend(button(10, "PartsSkill_00"));
    panes.extend([
        (16, (12, "Parts_Kouka")),
        (17, (16, "All")),
        (18, (17, "Icon_Kouka_00")),
    ]);
    let panes = Panes::new(&panes);
    words::r#use(Some(sun_s_words()));
    for (image, said) in [
        (Some("Battle_Kouka_03.bflim"), Some("Effective")),
        (Some("Battle_Kouka_00.bflim"), Some("Super effective")),
        (Some("Battle_Something.bflim"), None),
        (None, None),
    ] {
        assert_eq!(
            panes
                .pictures(image)
                .name(panes.at[&18])
                .unwrap()
                .as_deref(),
            said
        );
    }
}

/// Two icons of one picture with every type on it, "Name Magnemite Type OT Brendan" (us_pc):
/// each is a type of the Pokémon the Box's cursor is on, of its form, Alola's Meowth Dark.
#[test]
fn test_the_box_s_panel_says_the_types_of_the_pokemon_in_the_slot() {
    let panes = Panes::new(&[
        (1, (0, "Status_All")),
        (2, (1, "IconType_00")),
        (3, (2, "Icon_SkillType")),
        (4, (1, "IconType_01")),
        (5, (4, "Icon_SkillType")),
    ]);
    let shown = Rc::new(SummaryTypes::new(
        panes.memory.clone(),
        Arc::new(ClassNames::new(panes.memory.clone(), CODE)),
        Some(Types {
            entries: vec![
                entry(0, 0, 1, 0),
                entry(0, 0, 2, 3),
                entry(12, 8, 1, 0),
                entry(16, 16, 1, 0),
            ],
            ..Default::default()
        }),
        IndexMap::from([(0, "Normal"), (8, "Steel"), (12, "Electric"), (16, "Dark")])
            .into_iter()
            .map(|(number, word)| (number, word.to_string()))
            .collect(),
    ));
    let pictures = |held: Option<(i64, i64)>| {
        let held = held.map(|(species, form)| Pokemon {
            species,
            form,
            ..pokemon_of(&record(species))
        });
        Pictures::new(
            panes.fake.layouts.clone(),
            Rc::new(|r#box: i64| Ok(r#box.to_string())),
            None,
            None,
            shown.clone(),
            Rc::new(Image(None)),
            Rc::new(move || held.clone()),
        )
    };
    for (held, said) in [
        ((2, 0), [Some("Electric"), Some("Steel")]),
        ((1, 1), [Some("Dark"), None]),
        ((1, 0), [Some("Normal"), None]),
    ] {
        let pictures = pictures(Some(held));
        for (pane, said) in [3, 5].into_iter().zip(said) {
            assert_eq!(pictures.name(panes.at[&pane]).unwrap().as_deref(), said);
        }
    }
    assert_eq!(pictures(None).name(panes.at[&3]).unwrap(), None);
}

/// Each ribbon was said with the whole memo once another Pokémon was turned to, in gen 6 and
/// here. The button's words are in a pane of the memo's name, under one of its own.
#[test]
fn test_the_memo_is_the_screens_own_only_while_a_ribbon_is_over_it() {
    let panes = Panes::new(&[
        (1, (0, "All_Normal")),
        (2, (1, "TextBox_00")),
        (3, (1, "Parts_BtnHelp")),
        (4, (3, "TextBox_00")),
        (5, (1, "All_Ribbon")),
        (6, (5, "TextRibbon_00")),
    ]);
    let layouts = &*panes.fake.layouts;
    let words = |r#box: i64, text: &str| {
        let at = panes.at[&r#box];
        (at, ScreenText::new(at, text, false))
    };
    let mut found = IndexMap::from([words(2, "words"), words(4, "words")]);
    assert_eq!(
        summary::under_ribbon(layouts, found.clone()).unwrap(),
        found
    );
    found.extend([words(6, "Effort Ribbon")]);
    let said = summary::under_ribbon(layouts, found).unwrap();
    assert_eq!(
        said.values().map(|piece| piece.plain).collect::<Vec<_>>(),
        [true, false, false]
    );
}

/// The Pokémon a record holds.
fn pokemon_of(record: &[u8]) -> Pokemon {
    pokemon::parse(
        &pokemon::decrypt(record).expect("a record that decrypts"),
        pokemon::SPECIES_MAX,
    )
    .unwrap()
    .unwrap()
}

/// Two moves changed places, and the page the panel is drawn over was written again and said
/// with it, "Pokédex No. 054 Name Magnemite … Power 40" (us_party). Another layout's words, the
/// moves on the bottom screen, stay.
#[test]
fn test_the_page_under_the_move_panel_is_left_out_while_it_shows() {
    let panes = Panes::new(&[
        (1, (0, "RootPane")),
        (2, (1, "All")),
        (3, (2, "Null_TrainerPos")),
        (4, (3, "TextHead_01")),
        (5, (2, "TexVisible")),
        (6, (5, "TextHead_04")),
        (7, (2, "Parts_WazaPlt")),
        (8, (7, "All")),
        (9, (8, "Palam_01")),
        (10, (8, "Desc_01")),
        (20, (0, "RootPane")),
        (21, (20, "TextBox_00")),
    ]);
    let pieces = |boxes: &[i64]| -> Vec<ScreenText> {
        boxes
            .iter()
            .map(|r#box| ScreenText {
                root: panes.at[&if *r#box > 20 { 20 } else { 1 }],
                ..ScreenText::new(panes.at[r#box], "word", false)
            })
            .collect()
    };
    let layouts = &panes.fake.layouts;
    assert_eq!(
        under_move_panel(layouts, &pieces(&[4, 6, 9, 10, 21])).unwrap(),
        HashSet::from([panes.at[&4], panes.at[&6]])
    );
    assert!(
        under_move_panel(layouts, &pieces(&[4, 6, 21]))
            .unwrap()
            .is_empty()
    );
}

/// Both are pictures, "Z-Growl Category Power —" (sun_battle_and_z_moves): the type is the
/// move's it is made from, whose name is written beside it, and the category its description's, or
/// that move's where a physical Z-Move and a special one share a description.
#[test]
fn test_a_z_moves_details_say_its_type_and_category() {
    let panes = Panes::new(&[
        (20, (0, "Null_Pivot")),
        (21, (20, "TextBox_05")),
        (1, (20, "BG_01")),
        (2, (1, "TextBox_00")),
        (3, (1, "Parts_WazaType")),
        (4, (3, "Icon_SkillType")),
        (5, (1, "Palam_00")),
        (6, (5, "Parts_SkillType")),
        (7, (6, "IconType_00")),
        (8, (1, "Desc_00")),
        (9, (1, "Desc_01")),
    ]);
    let said: Rc<RefCell<HashMap<i64, &str>>> = Rc::new(RefCell::new(HashMap::from([
        (panes.at[&2], "Scratch"),
        (panes.at[&8], "Full speed."),
        (panes.at[&9], "Z-Power Effect: Defense up"),
    ])));
    let lines = |words: &[&str]| -> Vec<String> { words.iter().map(|w| w.to_string()).collect() };
    let text = SunText::new(IndexMap::from([
        (
            summary::MOVE_NAMES,
            lines(&["", "Scratch", "Growl", "Blitz", "Blitz"]),
        ),
        (
            summary::MOVE_DESCRIPTIONS,
            lines(&["", "Claws.", "Growls.", "Full speed.", "Full speed."]),
        ),
        (summary::TYPE_NAMES, lines(&["Normal", "Fighting"])),
    ]));
    let pictures = Pictures::new(
        panes.fake.layouts.clone(),
        {
            let said = said.clone();
            Rc::new(move |r#box| Ok(said.borrow().get(&r#box).unwrap_or(&"").to_string()))
        },
        Some(Rc::new(text)),
        Some(&Types {
            entries: Vec::new(),
            moves: vec![0, 0, 1, 0, 0],
            categories: vec![0, 1, 0, 1, 2],
        }),
        panes.types(),
        Rc::new(Image(None)),
        Rc::new(|| None),
    );
    let named =
        || -> [Option<String>; 2] { [4, 7].map(|pane| pictures.name(panes.at[&pane]).unwrap()) };
    let words = |one: &str, other: &str| [Some(one.to_string()), Some(other.to_string())];
    assert_eq!(named(), words("Normal", "move-category-physical"));
    said.borrow_mut()
        .extend([(panes.at[&2], "Growl"), (panes.at[&8], "Growls.")]);
    assert_eq!(named(), words("Fighting", "move-category-status"));
    said.borrow_mut()
        .extend([(panes.at[&2], "Nothing known"), (panes.at[&8], "Nor this.")]);
    assert_eq!(named(), [None, None]);
    // The type goes with the Z-Move's name, which it is drawn beside, the category with its label.
    let icons = [4, 7]
        .map(|at| (panes.at[&at], panes.piece(at, "", at - 1, true)))
        .into();
    let moved: Vec<(i64, i64)> = pictures
        .reworded(icons)
        .unwrap()
        .into_iter()
        .map(|(at, piece)| (at, piece.parent))
        .collect();
    assert_eq!(
        moved,
        [
            (panes.at[&21] + 1, panes.at[&20]),
            (panes.at[&7], panes.at[&5])
        ]
    );
}

/// Each icon hangs from a pane of its own, so the two were said "Type Psychic Fairy", a comma
/// between them with pauses (sun_pc): an icon's height apart, as the game has them. A move's icon
/// hangs from no pane so numbered.
#[test]
fn test_two_types_are_one_piece_and_a_moves_is_not_one_of_them() {
    let mut panes = vec![
        (1, (0, "RootPane")),
        (2, (1, "PartsType_00")),
        (3, (2, "Icon_SkillType")),
        (4, (1, "PartsType_01")),
        (5, (4, "Icon_SkillType")),
    ];
    panes.extend(button(10, "PartsSkillPlt_00"));
    let panes = Panes::new(&panes);
    let found = [
        (5, 4, "Fairy", 37.0),
        (3, 2, "Psychic", -33.0),
        (15, 14, "Normal", 107.0),
    ]
    .map(|(r#box, parent, text, left)| {
        let piece = ScreenText {
            left,
            right: left + 50.0,
            row: 17.0,
            glyph: 20.0,
            root: panes.at[&1],
            ..panes.piece(r#box, text, parent, true)
        };
        (piece.r#box, piece)
    })
    .into();
    let read: IndexMap<i64, String> = panes
        .pictures(None)
        .reworded(found)
        .unwrap()
        .into_iter()
        .map(|(r#box, piece)| (r#box, piece.text))
        .collect();
    assert_eq!(
        read,
        IndexMap::from([
            (panes.at[&3], "Psychic/Fairy".to_string()),
            (panes.at[&15], "Normal".to_string()),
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
#[test]
fn test_a_z_moves_type_is_the_type_of_the_move_of_its_number() {
    let mut panes = vec![(1, (0, "RootPane"))];
    panes.extend(button(10, "PartsSkill_01"));
    panes.extend(button(20, "PartsZenryoku_01"));
    panes.extend(button(30, "PartsZenryoku_02"));
    let panes = Panes::new(&panes);
    let pictures = panes.pictures(None);
    let move_name = |pane: i64| pictures.move_name(panes.at[&pane]).unwrap();
    assert_eq!(move_name(15), Some(panes.at[&13]));
    assert_eq!(move_name(25), Some(panes.at[&13]));
    assert_eq!(move_name(35), None);
}

/// The banner has no words of its own (us_kiawe's_trial), a grand trial's end is two pictures,
/// one over the other, and Japanese writes its line twice.
#[test]
fn test_a_trial_s_banner_is_said_by_the_line_its_picture_draws() {
    let panes = Panes::new(&[(1, (0, "RootPane")), (2, (1, "TextL_00"))]);
    assert!(["TextL_00", "Text_T", "Text_B"].map(summary::pictured) == [true; 3]);
    let mut lines = vec![String::new(); 133];
    lines[132] = "試練開始\nしれんかいし".to_string();
    lines[89] = "大試練".to_string();
    lines[90] = "達成\nだいしれんたっせい".to_string();
    let text = Rc::new(SunText::new(IndexMap::from([(28, lines)])));
    for (image, said) in [
        ("Shiren_Text_00a.bflim", Some("試練開始")),
        ("Other.bflim", None),
        ("Shiren_Text_01a.bflim", Some("大試練")),
        ("Shiren_Text_01b.bflim", Some("達成")),
    ] {
        let pictures = Pictures::new(
            panes.fake.layouts.clone(),
            Rc::new(|r#box: i64| Ok(r#box.to_string())),
            Some(text.clone()),
            None,
            panes.types(),
            Rc::new(Image(Some(image))),
            Rc::new(|| None),
        );
        assert_eq!(pictures.name(panes.at[&2]).unwrap().as_deref(), said);
    }
}

#[test]
fn test_a_tick_is_the_clothes_worn_only_on_a_boutiques_row() {
    let panes = Panes::new(&[
        (1, (0, "Main")),
        (2, (1, "Null_Passive")),
        (3, (2, "CheckMark")),
        (4, (1, "BoughtMark")),
        (5, (2, "TextBox_00")),
        (6, (2, "TextBox_02")),
        (11, (0, "Main")),
        (12, (11, "Null_Passive")),
        (13, (12, "CheckMark")),
    ]);
    let pictures = panes.pictures(None);
    assert!(summary::pictured("CheckMark"));
    assert_eq!(
        [3, 13].map(|pane| pictures.name(panes.at[&pane]).unwrap()),
        [Some("clothes-worn".to_string()), None]
    );
    // It stands left of the name, and is said after it and the colour, where one is shown.
    let follows = |words: &[i64]| -> i64 {
        let mut found = IndexMap::from([(panes.at[&3], panes.piece(3, "Wearing", 2, true))]);
        found.extend(
            words
                .iter()
                .map(|&r#box| (panes.at[&r#box], panes.piece(r#box, "", 2, false))),
        );
        pictures.reworded(found).unwrap()[&panes.at[&3]].follows
    };
    assert_eq!(follows(&[5, 6]), panes.at[&6]);
    assert_eq!(follows(&[5]), panes.at[&5]);
}
