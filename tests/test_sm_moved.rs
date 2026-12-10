//! Whether a cursor on Sun's screens has moved since the last tick (`sm.screens.moved`).

use std::cell::RefCell;
use std::rc::Rc;

use crate::games::sm::screens::moved::{Moved, ReadWords, Word, Words};

fn words(pairs: &[(i64, &str)]) -> Words {
    pairs
        .iter()
        .map(|&(cursor, word)| (cursor, Word::Bytes(word.as_bytes().to_vec())))
        .collect()
}

/// Python's `lambda: reads.pop(0)`.
fn popping(reads: Vec<Words>) -> ReadWords {
    let reads = Rc::new(RefCell::new(reads));
    Box::new(move || Ok(reads.borrow_mut().remove(0)))
}

/// ADR-0043: a cursor's word read every tick, a change a move the screen poll chases.
#[test]
fn test_a_cursor_moves_when_its_word_changes_and_not_as_it_comes_or_goes() {
    let reads = vec![
        words(&[]),
        words(&[(1, "a")]),
        words(&[(1, "a")]),
        words(&[(1, "b")]),
        words(&[(1, "b"), (2, "x")]),
        words(&[(2, "y")]),
        words(&[]),
    ];
    let mut moved = Moved::new(vec![popping(reads)]);
    let got: Vec<bool> = (0..7).map(|_| moved.moved().unwrap()).collect();
    assert_eq!(got, [false, false, false, true, false, true, false]);
}

/// The X menu's pane read as freed memory as the menu closed: a move, chased no further once
/// the screen poll found the pane gone.
#[test]
fn test_a_move_is_chased_while_its_cursor_is_on_screen() {
    let reads = vec![
        words(&[(1, "a"), (2, "x")]),
        words(&[(1, "b"), (2, "x")]),
        words(&[(1, "b"), (2, "x")]),
        words(&[(2, "x")]),
    ];
    let mut moved = Moved::new(vec![popping(reads)]);
    let got: Vec<(bool, bool)> = (0..4)
        .map(|_| {
            let was = moved.moved().unwrap();
            (was, moved.chasing())
        })
        .collect();
    assert_eq!(
        got,
        [(false, false), (true, true), (false, true), (false, false)]
    );
}

#[test]
fn test_any_kind_of_cursor_moving_is_a_move() {
    let panes = popping(vec![words(&[(1, "a")]), words(&[(1, "a")])]);
    let frames = popping(vec![words(&[(9, "p")]), words(&[(9, "q")])]);
    let mut moved = Moved::new(vec![panes, frames]);
    assert_eq!(
        [moved.moved().unwrap(), moved.moved().unwrap()],
        [false, true]
    );
}
