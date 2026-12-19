//! The Pokémon a Pokédex entry is on in Sun and the Ultra games, said first as the keys turn to
//! another, and the island its Habitat page shows, with whether it is found there. And the page of
//! the book its list is open at, which goes unsaid.
//!
//! No cursor is on an entry. Its words are drawn in an order of the game's own, the kind of Pokémon
//! first and its number and name after its description: "Grass Quill Pokémon", "Height 1'00" ... 001
//! Rowlet" (us_pokedex). And on the Habitat page the line over the map stays as it was between two
//! islands a Pokémon is on neither of: "It's found on a different island.", "Poni Island", and
//! nothing as Poni's turn came (sun_pokedex). So what an entry is on is an item of its own, and what
//! else changes its details. Both pages name it in the same two TextBoxes (us_pokedex, sun_pokedex,
//! 2026-12-18):
//!
//! ```text
//! the entry         `TextBox_09` its number and `TextBox_10` its name, under `Header`
//! its Habitat page  the same two under `ZA` and `TextBox_00`, the island, under `Z`, on the top
//!                   screen; on the bottom one `UnknownHabitatText`, over the map of an island
//!                   the Pokémon is not found on, or while where it is is unknown
//! ```
//!
//! Over the list the top screen is open at a page, the family of the Pokémon the list is on, each of
//! them registered named beside its picture and the others left bare (sun_pokedex_2). The page turns a
//! moment after the list, with a sound of the game's own, and its words are up in no order: "003,
//! Decidueye, 002, 001, Dartrix, Rowlet". The list says the one the cursor is on and its page is not
//! said: each of the others is a row of the list, and the family said after every entry was too much
//! to hear:
//!
//! ```text
//! a Pokémon         `TextBox_01` its number and `TextBox_00` its name, under `All`, under
//!                   `Evo3_Name_00` to `_03`
//! ```
//!
//! Bound by:
//! - ADR-0043: what a screen is on is said before its details, and its details once it is named.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use indexmap::IndexMap;

use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::screen::ScreenText;
use crate::py::Result;

pub const NUMBER: &str = "TextBox_09";
pub const NAME: &str = "TextBox_10";
/// What an entry's pages are on, a TextBox and the pane it hangs from. A `frozenset` only looked
/// in.
pub const HEADINGS: [(&str, &str); 5] = [
    (NUMBER, "Header"),
    (NAME, "Header"),
    (NUMBER, "ZA"),
    (NAME, "ZA"),
    ("TextBox_00", "Z"),
];
/// The line over a Habitat page's map; a pane's name is cut at sixteen letters.
pub const NOTE: (&str, &str) = ("UnknownHabitatTe", "Habitat");
/// What each Pokémon of a page hangs from, above its `All`: `Evo`, a digit, this and two digits.
/// `BOOK`, a pattern `is_book` matches a name's start against.
pub const BOOK: (&str, &str) = ("Evo", "_Name_");
/// The pane each row of a Pokédex's list hangs from, numbered by the kind of row.
pub const ROW: &str = "list_null_";

/// `BOOK.match(name)`.
fn is_book(name: &str) -> bool {
    let digits = |text: &str, count: usize| {
        text.len() >= count && text.bytes().take(count).all(|b| b.is_ascii_digit())
    };
    name.strip_prefix(BOOK.0)
        .filter(|rest| digits(rest, 1))
        .and_then(|rest| rest[1..].strip_prefix(BOOK.1))
        .is_some_and(|rest| digits(rest, 2))
}

/// An entry's Pokémon, and its Habitat page's island, as an item (`CursorItem`).
pub struct Entry {
    layouts: Rc<Layouts>,
    /// The TextBoxes' words at the last poll, and as last said, while an entry is open.
    seen: IndexMap<i64, String>,
    said: IndexMap<i64, String>,
}

impl Entry {
    pub fn new(layouts: Rc<Layouts>) -> Self {
        Entry {
            layouts,
            seen: IndexMap::new(),
            said: IndexMap::new(),
        }
    }

    /// The cursors with the entry's item where it has changed: the words of it that have,
    /// and the line over the map whether or not it has. Waited for until its words read the same
    /// two polls running, the line gone a poll after the island came (sun_pokedex, 83.74 s).
    /// One opening waits only for its number and its name both, as the rest of its page, which
    /// comes with it, is said after it.
    pub fn poll(&mut self, cursors: CursorPoll, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let mut cursors = cursors;
        let mut panes: HashMap<i64, (String, String)> = HashMap::new();
        for piece in on_screen {
            let name = self.layouts.pane_name(piece.r#box)?;
            panes.insert(piece.r#box, (name, self.layouts.pane_name(piece.parent)?));
        }
        let pane = |piece: &ScreenText| {
            let (name, parent) = &panes[&piece.r#box];
            (name.as_str(), parent.as_str())
        };
        let heading: Vec<&ScreenText> = on_screen
            .iter()
            .filter(|piece| HEADINGS.contains(&pane(piece)))
            .collect();
        if heading.is_empty() {
            self.seen.clear();
            self.said.clear();
            return Ok(cursors);
        }
        let note: Vec<&ScreenText> = on_screen
            .iter()
            .filter(|piece| pane(piece) == NOTE)
            .collect();
        let words: IndexMap<i64, String> = heading
            .iter()
            .chain(&note)
            .map(|piece| (piece.r#box, piece.text.clone()))
            .collect();
        cursors.rows.extend(words.keys().copied());
        let steady = words == self.seen;
        self.seen = words.clone();
        if words == self.said {
            return Ok(cursors);
        }
        let entry = heading[0].root;
        let opened = !words.keys().any(|r#box| self.said.contains_key(r#box));
        if opened
            && ![NUMBER, NAME]
                .iter()
                .all(|name| heading.iter().any(|piece| pane(piece).0 == *name))
        {
            return Ok(cursors);
        }
        if !(steady || opened) {
            cursors.moving.insert(entry);
            return Ok(cursors);
        }
        let last = std::mem::replace(&mut self.said, words);
        let changed = |piece: &ScreenText| last.get(&piece.r#box) != Some(&piece.text);
        let turned: Vec<&ScreenText> = heading.into_iter().filter(|piece| changed(piece)).collect();
        if turned.is_empty() && !note.iter().any(|piece| changed(piece)) {
            return Ok(cursors);
        }
        let pieces = turned.into_iter().chain(note).cloned().collect();
        cursors.items.push(CursorItem::new(entry, pieces, opened));
        Ok(cursors)
    }
}

/// The TextBoxes of the page the list's book is open at, which are said by nobody.
pub fn book(layouts: &Layouts, on_screen: &[ScreenText]) -> Result<HashSet<i64>> {
    let mut out = HashSet::new();
    for piece in on_screen {
        if !piece.top {
            continue;
        }
        for at in layouts.parents(piece.parent, 1) {
            if is_book(&layouts.pane_name(at?)?) {
                out.insert(piece.r#box);
                break;
            }
        }
    }
    Ok(out)
}

/// The words of a list's layout that are its cursor's to say, or said: its rows, "E" as the
/// cursor came to B and seven of a list's a poll before its cursor opened, and the buttons under
/// the search, drawn again after every choice, "Reset Confirm" (sun_pokedex_2). What it opens
/// with is its cursor's too, as any menu's is.
pub struct Rows {
    layouts: Rc<Layouts>,
    /// Each layout with a list's rows -> its words since it opened. Only looked up.
    up: HashMap<i64, HashSet<(i64, String)>>,
}

impl Rows {
    pub fn new(layouts: Rc<Layouts>) -> Self {
        Rows {
            layouts,
            up: HashMap::new(),
        }
    }

    /// The TextBoxes on screen to leave out of its words.
    pub fn said(&mut self, on_screen: &[ScreenText]) -> Result<HashSet<i64>> {
        let roots = self.layouts.roots();
        self.up.retain(|root, _words| roots.contains(root));
        let mut rows: HashMap<i64, i64> = HashMap::new();
        for piece in on_screen {
            if piece.top {
                continue;
            }
            for at in self.layouts.parents(piece.r#box, MAX_DEPTH) {
                if self.layouts.pane_name(at?)?.starts_with(ROW) {
                    rows.insert(piece.r#box, piece.root);
                    break;
                }
            }
        }
        let words = |root: i64| -> HashSet<(i64, String)> {
            on_screen
                .iter()
                .filter(|piece| piece.root == root)
                .map(|piece| (piece.r#box, piece.text.clone()))
                .collect()
        };
        for &root in rows.values() {
            self.up.entry(root).or_insert_with(|| words(root));
        }
        let out = on_screen
            .iter()
            .filter(|piece| {
                rows.contains_key(&piece.r#box)
                    || self
                        .up
                        .get(&piece.root)
                        .is_some_and(|up| up.contains(&(piece.r#box, piece.text.clone())))
            })
            .map(|piece| piece.r#box)
            .collect();
        for piece in on_screen {
            if let Some(up) = self.up.get_mut(&piece.root) {
                up.insert((piece.r#box, piece.text.clone()));
            }
        }
        Ok(out)
    }
}
