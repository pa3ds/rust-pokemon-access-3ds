//! What the player has to spend, for R on a screen that draws it (`common.purse`).

use std::collections::HashSet;

use crate::games::common::purse::{alone, key, purse};
use crate::games::common::screen::ScreenText;

fn keys(words: &[&str]) -> HashSet<String> {
    words.iter().map(|word| key(word)).collect()
}

fn words() -> HashSet<String> {
    keys(&["Money", "Poké Miles", "Battle Points"])
}

/// Python's `parent` defaults to 0x10 and its `root` to 0x100.
fn piece(r#box: i64, text: &str, left: f64, row: f64, parent: i64) -> ScreenText {
    ScreenText {
        left,
        right: left + 40.0,
        row,
        root: 0x100,
        parent,
        ..ScreenText::new(r#box, text, false)
    }
}

/// Omega Ruby's Mart (or_fortree_mart_max_potion): the amount in the word's group, right of it and
/// a row down, the list's prices in another.
#[test]
fn test_a_marts_money_is_the_amount_under_its_word_and_no_items_price() {
    let mart = [
        piece(1, "Money", -190.0, 104.0, 0x10),
        piece(2, "$ 113,396", -142.0, 80.0, 0x10),
        piece(3, "Poké Ball", -55.0, 110.0, 0x20),
        piece(4, "$ 200", 154.0, 110.0, 0x20),
    ];
    assert_eq!(purse(&mart, &words()).as_deref(), Some("Money $ 113,396"));
}

/// sun_pokemart: "$200" of the list's first row is level with "Money", and the amount two rows
/// under it.
#[test]
fn test_suns_money_hangs_from_its_word_where_a_price_stands_on_its_row() {
    let mart = [
        piece(1, "Money", -190.0, 77.0, 0x10),
        piece(2, "$35,366", -222.0, 35.0, 1),
        piece(3, "Poké Ball", -52.0, 81.0, 0x10),
        piece(4, "$200", 158.0, 81.0, 0x10),
    ];
    assert_eq!(purse(&mart, &words()).as_deref(), Some("Money $35,366"));
}

/// or_menus: three words and three amounts of one pane, and in capitals or with a colon.
#[test]
fn test_the_trainer_cards_three_are_each_with_the_amount_on_its_row() {
    let card = [
        piece(1, "Money:", -186.0, 42.0, 0x10),
        piece(2, "$ 3,440", -60.0, 42.0, 0x10),
        piece(3, "Poké Miles:", -186.0, 19.0, 0x10),
        piece(4, "12", -48.0, 19.0, 0x10),
        piece(5, "BATTLE POINTS", -186.0, -4.0, 0x10),
        piece(6, "7", -20.0, -4.0, 0x10),
    ];
    assert_eq!(
        purse(&card, &words()).as_deref(),
        Some("Money: $ 3,440, Poké Miles: 12, BATTLE POINTS 7")
    );
}

/// Y's soda pop seller: her page, which names a price, and the money window's.
#[test]
fn test_the_fields_money_window_is_the_page_that_is_an_amount_alone() {
    let pages =
        |pages: &[&str]| -> Vec<String> { pages.iter().map(|page| page.to_string()).collect() };
    let price = "Soda Pop? Only $300 a bottle! How about it?";
    assert_eq!(
        alone(&pages(&[price, "$ 796,936"]), &keys(&["Money", "$"])).as_deref(),
        Some("$ 796,936")
    );
    assert_eq!(
        alone(&pages(&["796,936円"]), &keys(&["円"])).as_deref(),
        Some("796,936円")
    );
    assert_eq!(alone(&pages(&["$", "50", price]), &keys(&["$"])), None);
}

#[test]
fn test_a_screen_with_no_purse_or_whose_amount_is_not_drawn_yet_says_none() {
    let bag = [
        piece(1, "Potion", 0.0, 0.0, 0x10),
        piece(2, "$ 300", 90.0, 0.0, 0x10),
    ];
    assert_eq!(purse(&bag, &words()), None);
    let apart = [
        piece(1, "Money", 0.0, 0.0, 0x10),
        ScreenText {
            root: 0x200,
            ..piece(2, "$ 300", 90.0, 0.0, 0x10)
        },
    ];
    assert_eq!(purse(&apart, &words()), None);
}
