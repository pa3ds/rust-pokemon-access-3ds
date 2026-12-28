//! Poké Pelago's counts (`sm.screens.beans`): each named by what it counts, and said as it changes
//! (sun_poke_pilago_tutorial).

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{FakeClasses, FakeMemory};
use super::test_sm_touch::sun_s_words;
use crate::core::words;
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::games::sm::lyt;
use crate::games::sm::screens::beans::{Beans, ImageNames, Read, isle as beans_isle, yours};
use crate::py::Result;

const PANES: [(i64, &str); 55] = [
    (0x10, "MameSet_00"),
    (0x11, "MameSet_01"),
    (0x12, "Null_visible"),
    (0x13, "Null_NormalBeans"),
    (0x14, "Dial_01"),
    (0x15, "MameNumb"),
    (0x16, "PageSelect"),
    (0x17, "Ikada_00"),
    (0x20, "MameNumb_00"),
    (0x21, "MameNumb_01"),
    (0x22, "ItemNumb_03"),
    (0x23, "ItemNumb_00"),
    (0x24, "Text_Title"),
    (0x25, "Text_F2_F"),
    (0x26, "Text_Title_F"),
    (0x27, "TextArart_F"),
    (0x28, "Text_Name"),
    (0x30, "MameNumb_00"),
    (0x31, "TextCounter_00"),
    (0x32, "TextCounter_01"),
    (0x33, "TextBox_12"),
    (0x34, "TextBox_01"),
    (0x35, "TextBox_15"),
    (0x40, "TextBoxL3"),
    (0x41, "Headder_L3"),
    (0x42, "TextNum_00"),
    (0x43, "TextNum_01"),
    (0x44, "TextBox_04"),
    (0x50, "FureaiTeam_00"),
    (0x51, "FureaiTeam_01"),
    (0x52, "Fureai"),
    (0x53, "Tanken"),
    (0x60, "Text_H2_F"),
    (0x61, "TextPokeName_00"),
    (0x62, "TextPokeName_01"),
    (0x63, "TextPokeType_00"),
    (0x64, "TextPokeType_01"),
    (0x65, "Text_F1_F"),
    (0x70, "Text_Title_T"),
    (0x71, "Text_H2_T"),
    (0x72, "Text_F0"),
    (0x73, "Text_F1_L_T"),
    (0x74, "Text_F1_R_T"),
    (0x75, "Text_F2_L_T"),
    (0x76, "Text_F2_R_T"),
    (0x80, "Text_Title_U"),
    (0x81, "Text_H2_U_00"),
    (0x82, "Text_H2_U_01"),
    (0x83, "TextLv_18"),
    (0x84, "Text999_18"),
    (0x85, "TextLv_20"),
    (0x86, "Text999_20"),
    (0x87, "PokeSet_18"),
    // The pictures of the wild Pokémon's genders, which the Python's test names apart.
    (0x90, "Icon_Gender"),
    (0x91, "Icon_Gender"),
];

/// An isle with no fields or groups.
fn nothing(_levels: &IndexMap<i64, String>) -> Result<Vec<String>> {
    Ok(Vec::new())
}

/// Where a pane of `PANES` is: the Python's `Panes` answers by its number alone, and here each is
/// read from memory, a pane's bytes apart.
fn at(number: i64) -> i64 {
    0x30000000 + 0x100 * number
}

/// `PANES` in memory, to be named.
fn panes_in(memory: &Arc<FakeMemory>) -> FakeLayouts {
    words::r#use(Some(sun_s_words()));
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::with_shape(memory, &classes, lyt::SHAPE);
    for (number, name) in PANES {
        memory.write(at(number) + lyt::SHAPE.name, name.as_bytes());
    }
    fake
}

fn panes() -> Rc<Layouts> {
    panes_in(&FakeMemory::new()).layouts.clone()
}

fn text(r#box: i64, words: &str, parent: i64, root: i64) -> ScreenText {
    ScreenText {
        root,
        parent: at(parent),
        ..ScreenText::new(at(r#box), words, false)
    }
}

/// `text(box, words, parent, root, top=True)`.
fn text_on_top(r#box: i64, words: &str, parent: i64, root: i64) -> ScreenText {
    ScreenText {
        top: true,
        ..text(r#box, words, parent, root)
    }
}

/// Pieces by their TextBoxes, as `reworded` is given them.
fn by_box(pieces: &[ScreenText]) -> IndexMap<i64, ScreenText> {
    pieces
        .iter()
        .map(|piece| (piece.r#box, piece.clone()))
        .collect()
}

fn named(beans: &Beans, pieces: &[ScreenText]) -> Vec<ScreenText> {
    let found = beans.reworded(by_box(pieces), None).unwrap();
    found.into_values().collect()
}

fn texts(pieces: &[ScreenText]) -> Vec<&str> {
    pieces.iter().map(|piece| piece.text.as_str()).collect()
}

fn boxes(numbers: &[i64]) -> HashSet<i64> {
    numbers.iter().map(|&number| at(number)).collect()
}

fn read(changed: Option<&str>, unsaid: &[i64]) -> Read {
    Read {
        changed: changed.map(str::to_string),
        unsaid: boxes(unsaid),
        page: Vec::new(),
    }
}

fn isle(plain: &str, patterned: &str) -> Vec<ScreenText> {
    vec![text(0x20, plain, 0x10, 1), text(0x21, patterned, 0x11, 1)]
}

fn hut(plain: &str) -> Vec<ScreenText> {
    vec![
        text_on_top(0x24, "Raft Hut", 0x12, 2),
        text_on_top(0x22, "40", 0x12, 2),
        text_on_top(0x23, plain, 0x12, 2),
    ]
}

#[test]
fn test_each_number_is_said_with_what_it_counts_and_alone_as_it_changes() {
    let mut beans = Beans::new(panes());
    let first = named(&beans, &isle("133", "0"));
    assert_eq!(texts(&first), ["Plain Beans 133", "Patterned Beans 0"]);
    assert!(first[0].row != first[1].row, "a row each");
    assert_eq!(
        beans.poll(&first).unwrap(),
        read(None, &[]),
        "the screen's to say as it opens"
    );
    let picked = named(&beans, &isle("134", "0"));
    assert_eq!(beans.poll(&picked).unwrap(), read(None, &[0x20]));
    assert_eq!(
        beans.poll(&picked).unwrap(),
        read(Some("Plain Beans 134"), &[0x20])
    );
    assert_eq!(beans.poll(&picked).unwrap(), read(None, &[0x20]));
}

#[test]
fn test_r_says_the_player_s_and_c_the_isle_s() {
    let panes = panes();
    let mut isles = vec![
        text_on_top(0x26, "Isle Abeens", 0x12, 4),
        text_on_top(0x25, "Poké Bean Effects Last For:", 0x12, 4),
        text_on_top(0x27, "06:40", 0x12, 4),
        text_on_top(0x28, "Mohn", 0x12, 5),
    ];
    isles.extend(isle("Plain Beans 162", "Patterned Beans 7"));
    let have = ["Plain Beans 162", "Patterned Beans 7"].map(str::to_string);
    let crate_ = || Some("Poké Bean Crate: 20".to_string());
    assert_eq!(
        yours(&panes, &isles, &have, false).unwrap(),
        "Plain Beans 162 Patterned Beans 7"
    );
    assert_eq!(
        beans_isle(&panes, &isles, crate_(), &nothing, false).unwrap(),
        "Isle Abeens Poké Bean Effects Last For: 06:40, Poké Bean Crate: 20"
    );
    let over = named(&Beans::new(panes.clone()), &hut("162"));
    assert_eq!(
        yours(&panes, &over, &have, true).unwrap(),
        "Pokémon 40, Plain Beans 162, Patterned Beans 7"
    );
    assert_eq!(
        beans_isle(&panes, &over, crate_(), &nothing, false).unwrap(),
        "Raft Hut"
    );
}

/// Words of an isle's panel, centred where the ROM's layout has them.
fn drawn(r#box: i64, words: &str, x: f64, row: f64, parent: i64) -> ScreenText {
    let wide = 3.5 * words.chars().count() as f64;
    ScreenText {
        left: x - wide,
        right: x + wide,
        row,
        glyph: 7.0,
        panel: at(if parent != 0x53 { 0x52 } else { 0x53 }),
        ..text_on_top(r#box, words, parent, 6)
    }
}

/// Isle Evelup's top screen writes their levels alone, "Group 1 Lv.21 Lv.15" (us_isle_evelup); the
/// 18 places of its three groups come after the hot springs'.
#[test]
fn test_each_group_is_said_with_the_pokemon_drawn_under_it() {
    let asked: RefCell<Vec<IndexMap<i64, String>>> = RefCell::new(Vec::new());
    let groups = |levels: &IndexMap<i64, String>| {
        asked.borrow_mut().push(levels.clone());
        Ok(["Diglett Lv.21, Egg, Pikachu Lv.15", "", ""]
            .map(str::to_string)
            .to_vec())
    };
    let mut shown = vec![
        text_on_top(0x80, "Isle Evelup", 0x54, 6),
        text_on_top(0x81, "Group 1", 0x54, 6),
        text_on_top(0x82, "Group 2", 0x54, 6),
    ];
    for (r#box, level) in [(0x83, "21"), (0x85, "15")] {
        shown.push(text_on_top(r#box, "Lv.", 0x87, 6));
        shown.push(text_on_top(r#box + 1, level, r#box, 6));
    }
    let crate_ = Some("Poké Bean Crate: 0".to_string());
    assert_eq!(
        beans_isle(&panes(), &shown, crate_, &groups, false).unwrap(),
        "Isle Evelup Group 1: Diglett Lv.21, Egg, Pikachu Lv.15 Group 2, Poké Bean Crate: 0"
    );
    assert_eq!(
        *asked.borrow(),
        [IndexMap::from([
            (0, "Lv.21".to_string()),
            (2, "Lv.15".to_string())
        ])]
    );
}

#[test]
fn test_each_wild_pokemon_is_said_with_its_nature() {
    let panes = panes();
    let shown = [
        drawn(0x26, "Isle Abeens", 0.0, 104.0, 0x52),
        drawn(0x60, "Wild Pokémon Currently Visiting:", 0.0, 82.0, 0x52),
        drawn(0x25, "00:17", 0.0, -110.0, 0x52),
        drawn(0x65, "Poké Bean Effects Last For:", 0.0, -90.0, 0x52),
        drawn(0x61, "Spearow", 0.0, 36.0, 0x50),
        drawn(0x63, "Modest", 0.0, -30.0, 0x50),
        drawn(0x62, "Scyther", 61.0, 36.0, 0x51),
        drawn(0x64, "Hardy", 61.0, -30.0, 0x51),
    ];
    let shown = named(&Beans::new(panes.clone()), &shown);
    let crate_ = Some("Poké Bean Crate: 10".to_string());
    assert_eq!(
        beans_isle(&panes, &shown, crate_, &nothing, true).unwrap(),
        "Isle Abeens, Wild Pokémon Currently Visiting: Spearow: Modest. Scyther: Hardy, Poké Bean \
         Effects Last For: 00:17, Poké Bean Crate: 10"
    );
}

/// The images the two pictures draw, where the Python's test gives a namespace of two functions.
struct Drawing;

impl ImageNames for Drawing {
    fn keep(&self, _roots: &IndexSet<i64>) {}
    fn name(&self, picture: i64) -> Result<Option<String>> {
        let name = if picture == at(0x90) {
            "Icon_Gender_F.bflim"
        } else if picture == at(0x91) {
            "Icon_Gender_M.bflim"
        } else {
            return Ok(None);
        };
        Ok(Some(name.to_string()))
    }
}

#[test]
fn test_a_wild_pokemon_s_gender_is_what_its_picture_draws() {
    // A layout drawn, for the pictures to be found in: the two Pokémon's panes with a picture each,
    // and one of neither's.
    let memory = FakeMemory::new();
    let fake = panes_in(&memory);
    let (work, group) = fake.screen(0x31000000);
    let root = work + 0x400;
    for (picture, parent) in [(0x92, 0x54), (0x90, 0x50), (0x91, 0x51)] {
        fake.pane(at(parent), group);
        fake.pane(at(picture), at(parent));
    }
    memory.write(at(0x92) + lyt::SHAPE.name, b"Icon_Gender");
    fake.track().unwrap();
    let shown = [
        drawn(0x62, "Scyther", 61.0, 36.0, 0x51),
        drawn(0x64, "Hardy", 61.0, -30.0, 0x51),
        drawn(0x61, "Spearow", 0.0, 36.0, 0x50),
        drawn(0x63, "Modest", 0.0, -30.0, 0x50),
    ]
    .map(|piece| ScreenText { root, ..piece });
    let beans = Beans::new(fake.layouts.clone());
    let said = || {
        let found = beans.reworded(by_box(&shown), Some(&Drawing)).unwrap();
        found
            .into_values()
            .map(|piece| piece.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(said(), ["Spearow ♀: Modest. Scyther ♂: Hardy"]);
    fake.visible(at(0x90), false);
    fake.layouts.refresh();
    assert_eq!(
        said(),
        ["Spearow: Modest. Scyther ♂: Hardy"],
        "hidden, as for a Pokémon with none"
    );
}

#[test]
fn test_each_of_an_isle_s_two_times_is_said_with_its_label() {
    let panes = panes();
    let title = drawn(0x70, "Isle Aphun", 0.0, 104.0, 0x53);
    let label = drawn(0x71, "Exploration Path", 0.0, 82.0, 0x53);
    let path = drawn(0x72, "Path for Odd-Shard Hunting!", 0.0, -54.0, 0x53);
    let times = [
        drawn(0x73, "Explorers Return In:", -100.0, -90.0, 0x53),
        drawn(0x74, "Poké Bean Effects Last For:", 100.0, -90.0, 0x53),
        drawn(0x75, "17:51", -100.0, -110.0, 0x53),
        drawn(0x76, "00:16", 100.0, -110.0, 0x53),
    ];
    let said = "Explorers Return In: 17:51, Poké Bean Effects Last For: 00:16, Poké Bean Crate: 10";
    for (pieces, start) in [
        (
            vec![title.clone(), label.clone(), path],
            "Isle Aphun, Exploration Path: Path for Odd-Shard Hunting! ",
        ),
        // Nobody exploring, the path is not drawn, and its heading labels nothing.
        (vec![title, label], "Isle Aphun, Exploration Path, "),
    ] {
        let pieces = [pieces, times.to_vec()].concat();
        let shown = named(&Beans::new(panes.clone()), &pieces);
        let crate_ = Some("Poké Bean Crate: 10".to_string());
        assert_eq!(
            beans_isle(&panes, &shown, crate_, &nothing, true).unwrap(),
            format!("{start}{said}")
        );
    }
}

#[test]
fn test_the_raft_huts_own_count_of_beans_already_said_is_not_said_again() {
    let mut beans = Beans::new(panes());
    assert!(texts(&named(&beans, &hut("152"))).contains(&"Pokémon 40"));
    let heard = [
        ("152", "152"),
        ("122", "152"),
        ("122", "152"),
        ("122", "152"),
        ("122", "122"),
        ("122", "122"),
    ]
    .map(|(below, above)| {
        let shown = named(&beans, &[isle(below, "0"), hut(above)].concat());
        beans.poll(&shown).unwrap().changed
    });
    assert_eq!(
        heard.each_ref().map(Option::as_deref),
        [None, None, Some("Plain Beans 122"), None, None, None]
    );
}

fn crate_of(tens: &str, left: &str, total: &str, label: &str) -> Vec<ScreenText> {
    vec![
        ScreenText {
            left: -60.0,
            ..text(0x32, "0", 0x14, 3)
        },
        ScreenText {
            left: -80.0,
            ..text(0x31, tens, 0x14, 3)
        },
        text(0x30, left, 0x13, 3),
        text(0x33, label, 0x15, 3),
        text(0x34, total, 0x15, 3),
        text(0x35, "--:--", 0x15, 3),
    ]
}

#[test]
fn test_the_beans_chosen_are_said_with_how_many_in_all() {
    let label = "Number of Poké Beans:";
    let mut beans = Beans::new(panes());
    let opening = named(&beans, &crate_of("0", "162", "0/20", label));
    assert_eq!(
        beans.poll(&opening).unwrap(),
        read(None, &[0x31, 0x32]),
        "its digits are never read as they are"
    );
    let ten = named(&beans, &crate_of("1", "152", "10/20", label));
    assert_eq!(beans.poll(&ten).unwrap().changed, None);
    let said = beans.poll(&ten).unwrap();
    assert_eq!(said.changed.as_deref(), Some("Plain Beans 10 10/20"));
    assert_eq!(said.unsaid, boxes(&[0x30, 0x31, 0x32, 0x34]));
    beans.poll(&opening).unwrap();
    let back = beans.poll(&opening).unwrap();
    assert_eq!(back.changed.as_deref(), Some("Plain Beans 0 0/20"));
    assert!(
        back.unsaid.contains(&at(0x30)),
        "the beans left are back where they opened, and not said"
    );
}

#[test]
fn test_beans_received_are_said_with_their_label() {
    let mut beans = Beans::new(panes());
    let mut changed = None;
    for total in ["0", "3", "3"] {
        let shown = named(&beans, &crate_of("0", "7", total, "Poké Beans You Receive"));
        changed = beans.poll(&shown).unwrap().changed;
    }
    assert_eq!(changed.as_deref(), Some("Poké Beans You Receive 3"));
}

#[test]
fn test_an_isle_turned_to_is_said_once_with_what_it_takes() {
    fn page(title: &str, beans_needed: &str) -> Vec<ScreenText> {
        vec![
            text(0x43, "15", 0x17, 4),
            text(0x42, beans_needed, 0x17, 4),
            text(0x44, "You need", 0x17, 4),
            text(0x41, title, 0x16, 4),
            text(0x40, "Develop this isle.", 0x16, 4),
        ]
    }

    let mut beans = Beans::new(panes());
    let heard = [
        page("Abeens", "30"),
        page("Abeens", "30"),
        page("Abeens", "30"),
        page("Aplenny", "30"),
        page("Aplenny", "15"),
        page("Aplenny", "15"),
    ]
    .map(|shown| {
        let shown = named(&beans, &shown);
        texts(&beans.poll(&shown).unwrap().page).join(" ")
    });
    assert_eq!(
        heard,
        [
            "",
            "Abeens Develop this isle. You need Pokémon 15 Plain Beans 30",
            "",
            "",
            "",
            "Aplenny Develop this isle. You need Pokémon 15 Plain Beans 15",
        ]
    );
}

#[test]
fn test_a_clock_counting_down_is_left_unsaid_until_its_isle_turns() {
    let mut beans = Beans::new(panes());
    let unsaid = [
        ("Isle Abeens", "06:40"),
        ("Isle Abeens", "06:39"),
        ("Isle Abeens", "06:39"),
        ("Isle Aplenny", "01:00"),
        ("Isle Aplenny", "01:00"),
    ]
    .map(|(name, clock)| {
        let summary = [
            text_on_top(0x26, name, 0x12, 5),
            text_on_top(0x25, clock, 0x12, 5),
        ];
        beans.poll(&summary).unwrap().unsaid.contains(&at(0x25))
    });
    assert_eq!(unsaid, [false, true, true, false, false]);
}

/// The beans chosen have said it, "Plain Beans 20 20/20 06:40", and "06:40" came after.
#[test]
fn test_a_crate_s_time_come_where_none_stood_is_left_unsaid() {
    let mut beans = Beans::new(panes());
    let name = text_on_top(0x26, "Isle Abeens", 0x12, 5);
    let none = text_on_top(0x27, "None", 0x12, 5);
    let filled = [name.clone(), text_on_top(0x25, "06:40", 0x12, 5)];
    for _ in 0..5 {
        beans.poll(&[name.clone(), none.clone()]).unwrap();
    }
    // The two stand together a poll.
    let both = [filled.to_vec(), vec![none.clone()]].concat();
    assert_eq!(beans.poll(&both).unwrap().unsaid, boxes(&[0x25]));
    for _ in 0..2 {
        assert_eq!(beans.poll(&filled).unwrap().unsaid, boxes(&[0x25]));
    }
    // An isle come to with its time running says both, "None" written first or not.
    let mut beans = Beans::new(panes());
    assert!(beans.poll(&filled).unwrap().unsaid.is_empty());
    let mut beans = Beans::new(panes());
    beans.poll(&[name, none]).unwrap();
    assert!(beans.poll(&filled).unwrap().unsaid.is_empty());
}

#[test]
fn test_a_piece_is_only_renamed() {
    let beans = Beans::new(panes());
    let title = text_on_top(0x24, "Raft Hut", 0x12, 2);
    assert_eq!(named(&beans, std::slice::from_ref(&title)), [title]);
}
