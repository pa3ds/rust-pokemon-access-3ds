//! The TextBoxes a screen keeps for itself, by layout file and pane name: its title, its keys'
//! captions, a count of the whole of it. The words are the game's and any of them can be a player's
//! name in a sentence, "Team Sword's Base", so they are told by their panes, where a title in fixed
//! words is told by its line of the text (`GameText.plain`).
//!
//! Marked as titles (`ScreenText.plain`), they are said as they change and in no item's details while
//! they stay as they were (`ScreenAnnouncer._heading`): every row of the Secret Base's PC was followed
//! by its menu's title, and every entry of X's Pokédex by how many are seen and obtained.
//!
//! Bound by:
//! - ADR-0013: a screen's own words are no item's details (amended 2026-12-29).

use indexmap::IndexMap;

use crate::games::common::layout::TrackedLayouts;
use crate::games::common::screen::ScreenText;
use crate::py::Result;

/// The panes of a layout file that are its screen's own, a file each.
pub type Titles<'a> = &'a [(&'a str, &'a [&'a str])];

/// The words on screen, each that is its screen's own marked so. `files` are the layouts' files
/// by their roots (`FilesOnScreen`), `titles` the panes of each file that are.
pub fn titled(
    mut found: IndexMap<i64, ScreenText>,
    files: &IndexMap<i64, String>,
    layouts: &dyn TrackedLayouts,
    titles: Titles,
) -> Result<IndexMap<i64, ScreenText>> {
    for (r#box, piece) in &mut found {
        let Some(file) = files.get(&piece.root) else {
            continue;
        };
        if let Some((_, panes)) = titles.iter().find(|(name, _)| name == file)
            && panes.contains(&layouts.pane_name(*r#box)?.as_str())
        {
            piece.plain = true;
        }
    }
    Ok(found)
}
