//! What a Pokédex entry is on in Sun and the Ultra games, over the pages of us_pokedex and
//! sun_pokedex, each poll the words its TextBoxes had.

use std::collections::HashSet;

use super::test_sm_summary::Panes;
use crate::games::common::cursors::shared::CursorPoll;
use crate::games::common::screen::ScreenText;
use crate::games::sm::screens::pokedex::Entry;

/// Python's `BOXES` and `PARENTS`: each TextBox's number, and its parent's.
const BOXES: [(&str, i64, i64); 5] = [
    ("number", 0x10, 2),
    ("name", 0x11, 2),
    ("island", 0x12, 3),
    ("note", 0x13, 4),
    ("kind", 0x14, 5),
];

/// The panes' names, which are all the reader asks.
fn named() -> Panes {
    Panes::new(&[
        (1, (0, "RootPane")),
        (2, (1, "ZA")),
        (3, (1, "Z")),
        (4, (1, "Habitat")),
        (5, (1, "Bg_ZA")),
        (0x10, (2, "TextBox_09")),
        (0x11, (2, "TextBox_10")),
        (0x12, (3, "TextBox_00")),
        (0x13, (4, "UnknownHabitatTe")),
        (0x14, (5, "TextBox_00")),
    ])
}

/// What the entry's item says at each poll: its words, "..." while they are waited for.
fn heard(polls: &[&[(&str, &str)]]) -> Vec<String> {
    let panes = named();
    let mut entry = Entry::new(panes.fake.layouts.clone());
    let mut said: Vec<String> = Vec::new();
    for words in polls {
        let shown: Vec<(&str, ScreenText)> = words
            .iter()
            .map(|&(what, text)| {
                let &(_what, r#box, parent) = BOXES
                    .iter()
                    .find(|&&(name, _box, _parent)| name == what)
                    .unwrap();
                let piece = ScreenText {
                    root: panes.at[&1],
                    ..panes.piece(r#box, text, parent, false)
                };
                (what, piece)
            })
            .collect();
        let on_screen: Vec<ScreenText> = shown.iter().map(|(_what, piece)| piece.clone()).collect();
        let cursors = entry.poll(CursorPoll::default(), &on_screen).unwrap();
        let rows: HashSet<i64> = shown
            .iter()
            .filter(|(what, _piece)| *what != "kind")
            .map(|(_what, piece)| piece.r#box)
            .collect();
        assert_eq!(cursors.rows, rows);
        let words: Vec<&str> = cursors
            .items
            .iter()
            .flat_map(|item| item.pieces.iter().map(|piece| piece.text.as_str()))
            .collect();
        said.push(if !words.is_empty() {
            words.join(" ")
        } else if !cursors.moving.is_empty() {
            "...".to_string()
        } else {
            String::new()
        });
    }
    said
}

/// Pikipek, on neither Ula'ula nor Poni, whose line stays as it was between them, and is gone
/// from Melemele a poll after its name has come.
#[test]
fn test_an_island_comes_with_whether_the_pokemon_is_found_there() {
    let (number, name) = (("number", "010"), ("name", "Pikipek"));
    let note = ("note", "It's found on a different island.");
    let on = |island| ("island", island);
    assert_eq!(
        heard(&[
            &[number, name, on("Akala Island")],
            &[number, name, on("Ula'ula Island"), note],
            &[number, name, on("Ula'ula Island"), note],
            &[number, name, on("Poni Island"), note],
            &[number, name, on("Poni Island"), note],
            &[number, name, on("Melemele Island"), note],
            &[number, name, on("Melemele Island")],
            &[number, name, on("Melemele Island")],
        ]),
        [
            "010 Pikipek Akala Island",
            "...",
            "Ula'ula Island It's found on a different island.",
            "...",
            "Poni Island It's found on a different island.",
            "...",
            "...",
            "Melemele Island"
        ]
    );
}

/// The number a poll after the name, as the page is drawn; the kind is the screen's to say.
#[test]
fn test_an_entry_opens_with_its_number_and_turns_to_the_next() {
    let popplio = [("name", "Popplio"), ("number", "007"), ("kind", "?????")];
    let rowlet = [
        ("name", "Rowlet"),
        ("number", "001"),
        ("kind", "Grass Quill Pokémon"),
    ];
    assert_eq!(
        heard(&[
            &popplio[..1],
            &popplio,
            &popplio,
            &rowlet,
            &rowlet,
            &[],
            &rowlet[..2],
        ]),
        ["", "Popplio 007", "", "...", "Rowlet 001", "", "Rowlet 001"]
    );
}
