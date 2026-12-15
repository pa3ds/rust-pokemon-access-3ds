//! The party's list in Sun and the Ultra games: its plates read as the other games say them, the
//! name before the level, and the held item drawn as its menu opens left to that menu.
//!
//! The plates are a layout's panes, named in its file: a plate's "Lv." and level hang from
//! `Visible_Egg`, hidden for an egg, and its held item from `Null_ItemName`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use crate::games::common::screen::{ScreenPoll, ScreenText};
use crate::py;

/// The party's app, as `apps` names it.
pub const PROCESS: &str = "N3App8PokeList4ProcE";
/// The pane a party plate's "Lv." and level hang from, hidden for an egg.
pub const PLATE_LEVEL: &str = "Visible_Egg";
/// The pane a party plate's held item hangs from, drawn as the party's menu opens.
pub const PLATE_ITEM: &str = "Null_ItemName";

/// Each party plate's level read straight after the name, the word lined up on the left just
/// under its "Lv." (`ScreenText.follows`): Sun's plate draws it above the name, and read from
/// the top it was "Lv.9 hedwig 31/31" (sun_bag), where Ultra Sun's plate draws it on the HP's
/// row under the name and the other games say the name first. The party a battle opens draws
/// the same plates, the same group under the name. `named` names the panes under a root
/// (`Layouts.named`), the level's group `PLATE_LEVEL`.
pub fn levels_after_names(
    screen: ScreenPoll,
    named: &dyn Fn(i64) -> IndexMap<i64, String>,
) -> ScreenPoll {
    let mut names: HashMap<i64, IndexMap<i64, String>> = HashMap::new();
    for piece in &screen.on_screen {
        names.entry(piece.root).or_insert_with(|| named(piece.root));
    }
    let mut levels: IndexMap<i64, Vec<ScreenText>> = IndexMap::new();
    for piece in &screen.on_screen {
        if piece.glyph > 0.0
            && names[&piece.root].get(&piece.parent).map(String::as_str) == Some(PLATE_LEVEL)
        {
            levels.entry(piece.parent).or_default().push(piece.clone());
        }
    }
    let mut after: HashMap<i64, i64> = HashMap::new();
    for group in levels.into_values() {
        let group = py::sorted_by_lt(group, |a, b| a.left < b.left);
        let first = &group[0];
        let under: Vec<&ScreenText> = screen
            .on_screen
            .iter()
            .filter(|piece| {
                piece.root == first.root
                    && piece.parent != first.parent
                    && piece.glyph > 0.0
                    && first.glyph / 2.0 <= first.row - piece.row
                    && first.row - piece.row < 1.5 * first.glyph
                    && (piece.left - first.left).abs() < first.glyph
            })
            .collect();
        // `max(under, key=row)`: the first of the highest.
        let Some(name) =
            under.iter().copied().reduce(
                |best, piece| {
                    if piece.row > best.row { piece } else { best }
                },
            )
        else {
            continue;
        };
        for (before, piece) in std::iter::once(name).chain(group.iter()).zip(group.iter()) {
            after.insert(piece.r#box, before.r#box);
        }
    }
    if after.is_empty() {
        return screen;
    }
    let followed = |pieces: &[ScreenText]| -> Vec<ScreenText> {
        pieces
            .iter()
            .map(|piece| match after.get(&piece.r#box) {
                Some(&before) => ScreenText {
                    follows: before,
                    ..piece.clone()
                },
                None => piece.clone(),
            })
            .collect()
    };
    let (texts, on_screen) = (followed(&screen.texts), followed(&screen.on_screen));
    ScreenPoll {
        texts,
        on_screen,
        ..screen
    }
}

/// The TextBoxes of the chosen plate's held item, drawn as the party's menu opens, below its
/// question: said after it, "What would you like to do with Puka? Magnet" (heard in play,
/// sun_bag), where the menu's Held Item tells it.
pub fn held_items(
    on_screen: &[ScreenText],
    named: &dyn Fn(i64) -> IndexMap<i64, String>,
) -> HashSet<i64> {
    let mut names: HashMap<i64, IndexMap<i64, String>> = HashMap::new();
    for p in on_screen {
        names.entry(p.root).or_insert_with(|| named(p.root));
    }
    on_screen
        .iter()
        .filter(|p| names[&p.root].get(&p.parent).map(String::as_str) == Some(PLATE_ITEM))
        .map(|p| p.r#box)
        .collect()
}
