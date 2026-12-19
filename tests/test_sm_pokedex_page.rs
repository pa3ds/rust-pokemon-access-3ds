//! The page of the book Sun's Pokédex list is open at, and the list's own words, over the polls of
//! sun_pokedex_2.

use std::collections::HashSet;

use super::test_sm_summary::Panes;
use crate::games::common::lyt;
use crate::games::common::screen::ScreenText;
use crate::games::sm::screens::pokedex::{Rows, book};

const BOOK_ROOT: i64 = 0x10;
const LIST_ROOT: i64 = 0x20;
const LIST_WORK: i64 = 0x30020000;

/// The page's four names, each under `All` under its `Evo3_Name_`, and a list of rows.
fn panes() -> Panes {
    let parts: Vec<String> = (0..4).map(|at| format!("Evo3_Name_0{at}")).collect();
    let mut panes: Vec<(i64, (i64, &str))> =
        vec![(BOOK_ROOT, (0, "RootPane")), (LIST_ROOT, (0, "RootPane"))];
    for (at, name) in (0..).zip(&parts) {
        let (part, plate) = (0x110 + at, 0x120 + at);
        panes.extend([
            (part, (BOOK_ROOT, name.as_str())),
            (plate, (part, "All")),
            (0x130 + at, (plate, "TextBox_01")),
            (0x140 + at, (plate, "TextBox_00")),
        ]);
    }
    for at in 0..8 {
        panes.extend([
            (0x210 + at, (LIST_ROOT, "list_null_01")),
            (0x220 + at, (0x210 + at, "TextBox")),
        ]);
    }
    panes.push((0x230, (LIST_ROOT, "TextBox_00")));
    Panes::new(&panes)
}

/// Onto Rowlet, the list's "001 Rowlet" alone: the family beside it was said after it as each
/// page turned, and was not wanted.
#[test]
fn test_the_page_of_the_book_is_no_readers_to_say() {
    let panes = panes();
    let page = |r#box: i64, text: &str| ScreenText {
        top: true,
        root: panes.at[&BOOK_ROOT],
        ..panes.piece(r#box, text, 0x120, false)
    };
    let row = ScreenText {
        root: panes.at[&LIST_ROOT],
        ..panes.piece(0x220, "001", 0x210, false)
    };
    assert_eq!(
        book(
            &panes.fake.layouts,
            &[page(0x130, "001"), page(0x140, "Rowlet"), row]
        )
        .unwrap(),
        HashSet::from([panes.at[&0x130], panes.at[&0x140]])
    );
}

/// Coming to B, the row of E scrolled in and was said, and the search's "Reset Confirm" after
/// every choice.
#[test]
fn test_a_list_leaves_its_rows_and_what_it_opened_with_to_its_cursor() {
    let panes = panes();
    let mut rows = Rows::new(panes.fake.layouts.clone());
    let mut left_out = |shown: &[(i64, &str)]| -> Vec<String> {
        let pieces: Vec<ScreenText> = shown
            .iter()
            .map(|&(r#box, text)| ScreenText {
                root: panes.at[&LIST_ROOT],
                ..ScreenText::new(panes.at[&r#box], text, false)
            })
            .collect();
        let dropped = rows.said(&pieces).unwrap();
        pieces
            .into_iter()
            .filter(|piece| dropped.contains(&piece.r#box))
            .map(|piece| piece.text)
            .collect()
    };
    let none: [String; 0] = [];
    let opening = [(0x220, "Sort"), (0x221, "Name"), (0x230, "Reset")];
    assert_eq!(left_out(&opening), ["Sort", "Name", "Reset"]);
    assert_eq!(left_out(&[(0x223, "E")]), ["E"]);
    // Written again after a choice.
    assert_eq!(left_out(&opening), ["Sort", "Name", "Reset"]);
    // A word not shown yet is the screen's.
    assert_eq!(left_out(&[(0x230, "No results")]), none);
    // Taken down: its work leads to no layout.
    panes.memory.u32(LIST_WORK + lyt::WORK_LAYOUT, &[0]);
    panes.fake.track().unwrap();
    assert!(!panes.fake.layouts.roots().contains(&panes.at[&LIST_ROOT]));
    // Another layout built where it was.
    assert_eq!(left_out(&[(0x230, "Reset")]), none);
}
