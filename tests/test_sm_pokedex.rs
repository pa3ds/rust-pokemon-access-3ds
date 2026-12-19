//! Sun's Pokédex list: an entry said only once it has settled, as its rows are redrawn late as
//! the list scrolls (spike 317).

use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeMemory};
use super::fake_speech::Recorder;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::speech::Speech;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::battle::REASK;
use crate::games::common::cursors::shared::CursorItem;
use crate::games::common::screen::ScreenText;
use crate::games::common::session::Profile;
use crate::games::sm::field::reader as field;
use crate::games::sm::profile::SunProfile;
use crate::games::sm::screens::lists;

const CURSOR: i64 = 0x30024024;

fn item(words: &[&str]) -> CursorItem {
    CursorItem::new(
        CURSOR,
        (0..)
            .zip(words)
            .map(|(n, word)| ScreenText::new(n, *word, false))
            .collect(),
        false,
    )
}

/// What the polls say, the list's place naming `entry`, those numbered in `chased` a
/// chase's.
fn settle(polls: Vec<Vec<CursorItem>>, entry: Option<i64>, chased: &[usize]) -> Vec<String> {
    let mut reader = lists::Settle::new();
    let mut said: Vec<String> = Vec::new();
    for (index, items) in polls.into_iter().enumerate() {
        let chase = chased.contains(&index);
        let found = reader.settled(items, entry, chase).unwrap();
        said.extend(found.iter().map(|found| {
            found
                .pieces
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        }));
    }
    said
}

#[test]
fn test_an_entry_redrawn_a_poll_later_is_said_once_as_it_settles() {
    let mut polls = vec![vec![item(&["012"])], vec![item(&["?????", "012"])]];
    polls.extend((0..lists::SETTLE).map(|_| Vec::new()));
    assert_eq!(settle(polls, None, &[]), ["????? 012"]);
}

/// The row read as the list moves, and the first menu, the X menu coming back as the Pokédex
/// closes and an entry's island, none of them a row of the list (sun_pokedex).
#[test]
fn test_a_row_the_lists_place_names_is_said_at_once_and_what_no_number_names_too() {
    let rows = vec![vec![item(&["?????", "021"])], vec![item(&["?????", "020"])]];
    assert_eq!(settle(rows, Some(20), &[]), ["????? 020"]);
    let polls = ["Alola Pokédex", "POKÉMON", "Akala Island"].map(|word| vec![item(&[word])]);
    assert_eq!(
        settle(polls.into(), None, &[]),
        ["Alola Pokédex", "POKÉMON", "Akala Island"]
    );
}

/// A chase polls each tick until an item comes: one held from before stands still through
/// its empty polls, and the one it stops on has stood its first poll.
#[test]
fn test_a_chase_ages_only_the_item_it_stops_on() {
    let mut polls = vec![vec![item(&["?????", "012"])]];
    polls.extend((0..lists::SETTLE).map(|_| Vec::new()));
    assert_eq!(settle(polls.clone(), None, &[]), ["????? 012"]);
    assert!(settle(polls, None, &[1]).is_empty());
}

#[test]
fn test_a_pokedex_s_counts_are_said_as_caught_and_seen() {
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&field::names()),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
    let mut polls = vec![vec![item(&["Alola Pokédex", "3", "9"])]];
    polls.extend((0..lists::SETTLE).map(|_| Vec::new()));
    assert_eq!(settle(polls, None, &[]), ["Alola Pokédex 3 caught 9 seen"]);
}

/// Rowlet's page is built after A opens it, and only a sweep finds its layout.
///
/// Python makes a bare `SunProfile` with a battle reader and cursor sources that want no sweep:
/// here a whole one, whose battle reader, having read no HP box, wants none either, nor its
/// sources, having read no Mart's list.
#[test]
fn test_a_blank_pokedex_asks_a_sweep_as_it_goes_blank_and_again_after_a_while() {
    let memory: Arc<dyn Memory> = FakeMemory::new();
    let reader = SunProfile::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory, CODE)),
        Rc::new(Speech::plain(Recorder::new())),
        Rc::new(|_line: &str| {}),
    );
    reader.blank.set(true);
    let asked: Vec<bool> = (0..REASK + 2)
        .map(|_| reader.sweep_wanted().unwrap())
        .collect();
    let mut expected = vec![true];
    expected.extend((0..REASK).map(|_| false));
    expected.push(true);
    assert_eq!(asked, expected);
    reader.blank.set(false);
    assert!(!reader.sweep_wanted().unwrap());
}
