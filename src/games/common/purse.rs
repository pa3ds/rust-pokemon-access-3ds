//! What the player has to spend, for R on a screen that draws it: a shop's money, its Battle Points
//! or its Poké Miles, the Bag's money, the Trainer Card's three.
//!
//! A shop says the item under the cursor and its price as the player moves, and the money it draws
//! beside them only as it opens; by the time a player had chosen what to buy they no longer knew
//! whether they could pay for it (a player's request). Every such screen of both generations writes
//! the game's own word for what is spent, "Money", "MONEY", "Money:", in a TextBox of its own with
//! the amount in another, so the words are looked for on whatever screen is up and no screen is
//! listed.
//!
//! **Which amount is a word's** its place alone does not say: in Sun's Mart the first price of the
//! list stands on the word's row, and the amount hangs from the word's own pane, two rows down; on
//! the Trainer Card three words and three amounts share a pane, a row each; in ORAS's Mart the
//! amount is under its word and to the right. So: one hung from the word, else one of its group,
//! else any of its layout; of those one on its row, and then the nearest.
//!
//! **Where the field sells**, a vending machine, a drink's seller, a tip, the game opens a window of
//! its own over the menu with the amount alone, "$ 796,936", and no word (`alone`).

use std::collections::HashSet;

use unicode_general_category::{GeneralCategory, get_general_category};

use crate::games::common::screen::ScreenText;
use crate::py;

/// How far apart two pieces on one row may stand, up and down.
pub const SAME_ROW: f64 = 8.0;
/// What a word is drawn with and its line of the text may not have.
pub const AROUND: [char; 3] = [' ', ':', '\u{FF1A}'];

/// A word as `purse` looks for it.
pub fn key(word: &str) -> String {
    py::casefold(word.trim_matches(AROUND))
}

/// Each of `words` (`key`) on the screen with the amount beside it, "Money $ 113,396", or None
/// where none is.
pub fn purse(pieces: &[ScreenText], words: &HashSet<String>) -> Option<String> {
    let amounts: Vec<&ScreenText> = pieces
        .iter()
        .filter(|piece| piece.text.chars().any(py::is_decimal))
        .collect();
    let mut said: Vec<String> = Vec::new();
    for word in pieces {
        let far = |piece: &ScreenText| {
            (
                piece.parent != word.r#box,
                piece.parent != word.parent,
                (piece.row - word.row).abs() > SAME_ROW,
                py::dist([piece.left, piece.row], [word.right, word.row]),
            )
        };
        let nearest = amounts
            .iter()
            .copied()
            .filter(|piece| piece.root == word.root && !std::ptr::eq(*piece, word))
            .reduce(|best, piece| if far(piece) < far(best) { piece } else { best });
        if let Some(nearest) = nearest.filter(|_| words.contains(&key(&word.text))) {
            said.push(format!("{} {}", word.text, nearest.text));
        }
    }
    (!said.is_empty()).then(|| said.join(", "))
}

/// The first of the pages up in message windows that is an amount and nothing else, one of `words`
/// (`key`) and digits: "$ 796,936", "796,936円", gen 6's money window on the field.
pub fn alone(pages: &[String], words: &HashSet<String>) -> Option<String> {
    pages
        .iter()
        .find(|page| {
            let sign: String = page
                .chars()
                .filter(|&char| {
                    py::is_alpha(char)
                        || get_general_category(char) == GeneralCategory::CurrencySymbol
                })
                .collect();
            page.chars().any(py::is_decimal) && words.contains(&key(&sign))
        })
        .cloned()
}
