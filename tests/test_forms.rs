
//! Each form's name out of the game's file of them: a line a species, a line between, then the other
//! forms in the species' order to the file's end, in gen 6 and the Sun family alike.

use indexmap::IndexMap;

use crate::games::common::forms::{form_names, with_form};

const SPECIES: [&str; 4] = ["Egg", "Unown", "Latios", "Groudon"];

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

fn named(forms: &[((i64, i64), &str)]) -> IndexMap<(i64, i64), String> {
    forms
        .iter()
        .map(|&(key, name)| (key, name.to_string()))
        .collect()
}

/// Three species, the second Oricorio's three styles, the third's two forms called alike, as
/// Unown's 28 are, and a line between the species and the forms, as Sun's file has.
#[test]
fn test_a_species_other_forms_follow_in_its_order_to_the_file_s_end() {
    let lines = strings(&[
        "",
        "",
        "Baile Style",
        "One form",
        "",
        "Pom-Pom Style",
        "Pa'u Style",
        "One form",
    ]);
    assert_eq!(
        form_names(
            &lines,
            &[0, 1, 3, 2],
            &strings(&["", "Pikipek", "Oricorio", "Unown"])
        ),
        named(&[
            ((2, 0), "Baile Style"),
            ((2, 1), "Pom-Pom Style"),
            ((2, 2), "Pa'u Style")
        ])
    );
}

/// Omega Ruby's file calls Groudon's first form "Groudon": a nicknamed one was "Gigas Groudon"
/// (or_champion_steven), where Latios's here, called otherwise, is named.
#[test]
fn test_a_first_form_is_named_unless_the_game_calls_it_by_its_species() {
    let names = strings(&[
        "",
        "One form",
        "Dream Form",
        "Groudon",
        "",
        "One form",
        "One form",
        "Mega Latios",
        "Primal Reversion",
    ]);
    assert_eq!(
        form_names(&names, &[1, 3, 2, 2], &strings(&SPECIES)),
        named(&[
            ((2, 0), "Dream Form"),
            ((2, 1), "Mega Latios"),
            ((3, 1), "Primal Reversion")
        ])
    );
}

#[test]
fn test_a_file_whose_lines_do_not_come_out_even_names_none() {
    assert_eq!(
        form_names(
            &strings(&["", "Baile Style"]),
            &[0, 3],
            &strings(&["", "Oricorio"])
        ),
        named(&[])
    );
    let names = strings(&[
        "",
        "One form",
        "Latios",
        "Groudon",
        "",
        "One form",
        "One form",
        "Mega Latios",
    ]);
    assert_eq!(
        form_names(&names, &[1, 3, 2, 2], &strings(&SPECIES)),
        named(&[])
    );
}

#[test]
fn test_a_form_holding_the_name_is_said_whole_and_another_after_it() {
    assert_eq!(with_form("Venusaur", "♂", "Mega Venusaur"), "Mega Venusaur♂");
    assert_eq!(
        with_form("Raichu", "♀", "Alola Form"),
        "Alola Form Raichu♀"
    );
}
