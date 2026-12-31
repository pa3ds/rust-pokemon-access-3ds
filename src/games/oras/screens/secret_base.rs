//! The Secret Base PC's screens, Omega Ruby and Alpha Sapphire's.
//!
//! In its decoration list a category with nothing in it is drawn grey, its words at alpha 0x80 where
//! the others' are opaque (spike 308 on or_secret_base_route_111), and was said as the others are. It
//! is said with the word an empty slot is said with, "Desks, empty". Only the list's own layout is
//! touched.
//!
//! Its menus' title and what a list is for were said after every row, and decorating's key captions
//! and instructions each time the cursor came to a decoration or left it
//! (or_secret_base_delete_favorites_menu, a player's report). They are the screens' own words:
//! `TITLES` are said as they change (`gen6.screens.titles`), and what decorating says of the whole of
//! it once (`decorating`).

use indexmap::IndexMap;

use crate::core::words::own;
use crate::games::common::layout::TrackedLayouts;
use crate::games::common::screen::ScreenText;
use crate::games::common::slots::EMPTY_SLOT;
use crate::games::gen6::screens::titles::Titles;
use crate::py::Result;

/// The PC's menus and its decoration list, one layout drawn with `s_b_cursor` (spike 154).
pub const LIST: &str = "secret_base_upper.bclyt";
/// Decorating's bottom screen: what the cursor is on, the keys, and the spaces left.
pub const DECORATE: &str = "secret_base_lower.bclyt";
/// The panes of the PC's title, "Team Sword's Base" or the menu's row chosen, and of the line at
/// its foot, what the row does or what the whole list is for; and of decorating's four captions.
pub const TITLES: Titles = &[(LIST, &["1u", "2i"]), (DECORATE, &["8", "a", "c", "e"])];
/// Decorating's pane of the name of the decoration the cursor is on, hidden over a blank spot. The
/// cursor's own line has said it (`field.secret_base`).
pub const NAMED: &str = "p";
/// Its pane under that: what the decoration is, or how to decorate over a blank spot.
pub const ABOUT: &str = "5";

/// The words on the screen, those decorating says once marked so (`ScreenText.once`): each
/// decoration's name, and how to decorate. `files` are the layouts' files by their roots.
pub fn decorating(
    mut found: IndexMap<i64, ScreenText>,
    files: &IndexMap<i64, String>,
    layouts: &dyn TrackedLayouts,
) -> Result<IndexMap<i64, ScreenText>> {
    let mut panes: IndexMap<i64, String> = IndexMap::new();
    for (&r#box, piece) in &found {
        if files.get(&piece.root).is_some_and(|file| file == DECORATE) {
            panes.insert(r#box, layouts.pane_name(r#box)?);
        }
    }
    let once = if panes.values().any(|pane| pane == NAMED) {
        NAMED
    } else {
        ABOUT
    };
    for (r#box, pane) in &panes {
        if pane == once {
            found[r#box].once = true;
        }
    }
    Ok(found)
}

/// The words on the screen, each greyed category of the decoration list said empty.
pub fn emptied(
    mut found: IndexMap<i64, ScreenText>,
    files: &IndexMap<i64, String>,
) -> IndexMap<i64, ScreenText> {
    for piece in found.values_mut() {
        if piece.faded && files.get(&piece.root).is_some_and(|file| file == LIST) {
            piece.text = own(EMPTY_SLOT, &[("slot", &piece.text)]);
        }
    }
    found
}
