//! Sun's tables read row by row (`panels_of`'s `top_down`), as the save screen draws them.

use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::panels_of;

const ROOT: i64 = 0x31950FB8;
const TIME: i64 = 0x3195B130;

fn placed(r#box: i64, text: &str, left: f64, right: f64, row: f64) -> ScreenText {
    placed_under(r#box, text, left, right, row, ROOT)
}

/// Python's `placed(box, text, left, right, row, parent)`.
fn placed_under(
    r#box: i64,
    text: &str,
    left: f64,
    right: f64,
    row: f64,
    parent: i64,
) -> ScreenText {
    ScreenText {
        root: ROOT,
        parent,
        panel: ROOT,
        ..ScreenText::placed(r#box, text, false, left, right, row, 15.0)
    }
}

/// The X menu's save screen as Sun builds it, its labels and then its values (sun_bag).
fn save() -> Vec<ScreenText> {
    vec![
        placed(1, "Route 1", -144.0, -91.5, 38.0),
        placed(2, "Pokédex:", -144.0, -84.0, -18.0),
        placed(3, "Play time:", -144.0, -69.0, -38.0),
        placed(4, "1", -14.5, -7.0, -18.0),
        placed(5, ":", -5.75, 1.75, -38.0),
        placed_under(6, "28", 3.0, 18.0, -38.0, TIME),
        placed_under(7, "1", -14.5, -7.0, -38.0, TIME),
    ]
}

fn joined(panels: Vec<Vec<ScreenText>>) -> Vec<String> {
    panels
        .iter()
        .map(|panel| {
            panel
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn said(top_down: bool) -> Vec<String> {
    let save = save();
    joined(panels_of(&save, &save, top_down))
}

#[test]
fn test_a_table_built_labels_first_is_read_row_by_row() {
    assert_eq!(said(true), ["Route 1 Pokédex: 1 Play time: 1 : 28"]);
}

#[test]
fn test_without_it_a_layout_keeps_its_build_order() {
    assert_eq!(said(false), ["Route 1 Pokédex: Play time: 1 1 : 28"]);
}

/// us_party: the summary's stats, one line beside its Name, stayed after its table.
#[test]
fn test_a_column_of_one_row_is_read_after_the_table() {
    let table = vec![
        placed(1, "Name", -144.0, -100.0, 40.0),
        placed(2, "Type", -144.0, -100.0, 20.0),
        placed(3, "Zorua", -60.0, -20.0, 40.0),
        placed(4, "Dark", -60.0, -30.0, 20.0),
        placed(5, "HP 26/26, Attack 18", 20.0, 140.0, 40.0),
    ];
    assert_eq!(
        joined(panels_of(&table, &table, true)),
        ["Name Zorua Type Dark HP 26/26, Attack 18"]
    );
}
