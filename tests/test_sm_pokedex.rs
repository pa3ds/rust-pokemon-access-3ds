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
use crate::games::sm::field;
use crate::games::sm::profile::SunProfile;
use crate::games::sm::sources::{self, Held, settled};

const CURSOR: i64 = 0x30024024;

fn item(words: &[&str]) -> CursorItem {
    item_on(words, 0)
}

/// Python's `item(*words, root=root)`.
fn item_on(words: &[&str], root: i64) -> CursorItem {
    CursorItem::new(
        CURSOR,
        words
            .iter()
            .enumerate()
            .map(|(n, word)| {
                let mut piece = ScreenText::new(n as i64, *word, false);
                piece.root = root;
                piece
            })
            .collect(),
        false,
    )
}

fn settle(polls: Vec<Vec<CursorItem>>) -> Vec<String> {
    settle_steady(polls, false)
}

fn settle_steady(polls: Vec<Vec<CursorItem>>, steady: bool) -> Vec<String> {
    settle_chased(polls, steady, &[])
}

fn settle_chased(polls: Vec<Vec<CursorItem>>, steady: bool, chased: &[usize]) -> Vec<String> {
    settle_before(polls, steady, chased, IndexMap::new())
}

/// What the polls say, those numbered in `chased` a chase's, `before` the layouts cursors
/// were said over before the Pokédex opened.
///
/// Python makes a `CursorSources` with nothing but its `_held`, `_pages` and `_before` and asks
/// its `_settled`: here the function it calls, given a `_held`, `_pages` and `_before` of its own.
fn settle_before(
    polls: Vec<Vec<CursorItem>>,
    steady: bool,
    chased: &[usize],
    before: IndexMap<i64, i64>,
) -> Vec<String> {
    let mut held = Held::new();
    let mut pages: IndexMap<i64, i64> = IndexMap::new();
    let mut said: Vec<String> = Vec::new();
    for (index, items) in polls.into_iter().enumerate() {
        let chase = chased.contains(&index);
        let found = settled(&mut held, &mut pages, &before, items, None, steady, chase).unwrap();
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
    polls.extend((0..sources::SETTLE).map(|_| Vec::new()));
    assert_eq!(settle(polls), ["????? 012"]);
}

/// The X menu comes back while the Pokédex is still the app running: its cursor, said over
/// its layout before the Pokédex opened, is not held, and a move at once loses nothing
/// (sun_getting_starter). The Pokédex's own cursor, over another layout, still waits.
#[test]
fn test_the_x_menu_back_as_the_pokedex_closes_is_said_at_once() {
    let (menu, dex) = (0x318C9880, 0x3148A814);
    let polls = vec![
        vec![item_on(&["POKÉDEX"], menu)],
        vec![item_on(&["POKÉMON"], menu)],
        vec![item_on(&["Alola Pokédex"], dex)],
        vec![],
    ];
    assert_eq!(
        settle_before(polls, false, &[], IndexMap::from([(CURSOR, menu)])),
        ["POKÉDEX", "POKÉMON"]
    );
}

/// The Habitat page's islands came three polls late; a page sliding in waits them still.
#[test]
fn test_a_move_on_the_page_last_said_on_waits_a_poll_and_another_page_waits_them_all() {
    let (page, other) = (0x3188CEF0, 0x31956DCC);
    let mut polls = vec![vec![item_on(&["Melemele Island"], page)]];
    polls.extend((0..sources::SETTLE).map(|_| Vec::new()));
    polls.extend([
        vec![item_on(&["Akala Island"], page)],
        vec![],
        vec![item_on(&["There is no QR Code"], other)],
        vec![],
        vec![item_on(&["Poni Island"], page)],
        vec![],
    ]);
    assert_eq!(
        settle_steady(polls, true),
        ["Melemele Island", "Akala Island", "Poni Island"]
    );
}

/// A chase polls each tick until an item comes: one held from before stands still through
/// its empty polls, and the one it stops on has stood its first poll.
#[test]
fn test_a_chase_ages_only_the_item_it_stops_on() {
    let page = 0x3188CEF0;
    let polls = vec![
        vec![item_on(&["Melemele Island"], page)],
        vec![],
        vec![],
        vec![],
        vec![],
    ];
    assert!(settle_chased(polls, false, &[1, 2, 3, 4]).is_empty());
    let settle = sources::SETTLE as usize;
    let mut polls = vec![vec![item_on(&["Melemele Island"], page)]];
    polls.extend((0..settle).map(|_| Vec::new()));
    polls.extend([vec![item_on(&["Akala Island"], page)], vec![]]);
    assert_eq!(
        settle_chased(polls, true, &[settle + 1]),
        ["Melemele Island", "Akala Island"]
    );
}

#[test]
fn test_the_list_read_at_once_is_not_said() {
    let whole = item(&["Rowlet", "001", "?????", "002", "?????", "003"]);
    let mut polls = vec![vec![whole]];
    polls.extend((0..sources::SETTLE + 1).map(|_| Vec::new()));
    assert!(settle(polls).is_empty());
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
    polls.extend((0..sources::SETTLE).map(|_| Vec::new()));
    assert_eq!(settle(polls), ["Alola Pokédex 3 caught 9 seen"]);
}

/// Rowlet's page is built after A opens it, and only a sweep finds its layout.
///
/// Python makes a bare `SunProfile` with bare sources wanting no Mart's sweep and a battle reader
/// that wants no sweep: here a whole one, whose sources, having seen no Mart, and battle reader,
/// having read no HP box, want none either.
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
