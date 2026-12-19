//! The battle draws its cursor otherwise (spike 50): a small `nw::lyt::Picture` alone in a layout of
//! its own, placed exactly on an empty pane in the chosen button's group. The item is that group: the
//! screen text under it, as a move's "Scratch PP 35/35", or, where the button is all pictures, as the
//! command menu's FIGHT, the words of the name of its first picture's texture, "fight", from the
//! layout file the button's layout was built from.

use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u32};
use crate::core::speech::symbol;
use crate::core::words::own;
use crate::games::common::cursors::shared::{
    CursorItem, MARKER_SIZE, Panes, Said, Spot, Where, near,
};
use crate::games::common::layout::Layouts;
use crate::games::common::lyt;
use crate::games::common::pictures::{EMPTY, MOVE};
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::{distinct, in_rows};
use crate::py::{self, Error, Result};

/// The battle's cursors: a small picture alone in a layout, placed on a pane of its button.
pub struct PictureCursors {
    panes: Rc<Panes>,
    layouts: Rc<Layouts>,
    said: Rc<Said>,
    /// Cursor picture -> where it sat at the last poll it was found on a pane.
    spots: IndexMap<i64, Spot>,
    /// Cursor picture -> polls in a row it has not been found on a pane.
    missed: IndexMap<i64, i64>,
    /// Cursor picture -> the worded button it stayed on as that went (`_held`).
    holding: IndexMap<i64, Spot>,
}

impl PictureCursors {
    pub fn new(panes: Rc<Panes>, said: Rc<Said>) -> Self {
        PictureCursors {
            layouts: panes.layouts.clone(),
            panes,
            said,
            spots: IndexMap::new(),
            missed: IndexMap::new(),
            holding: IndexMap::new(),
        }
    }

    /// The cursor pictures found on a pane at the last poll.
    pub fn shown(&self) -> Vec<i64> {
        self.spots.keys().copied().collect()
    }

    /// Report the item under each cursor picture on screen, and return them, each with whether
    /// it is on the top screen.
    pub fn poll(
        &mut self,
        on_screen: &[ScreenText],
        items: &mut Vec<CursorItem>,
    ) -> Result<IndexMap<i64, bool>> {
        let markers = self.markers()?;
        let gone: Vec<i64> = self
            .spots
            .keys()
            .copied()
            .filter(|marker| !markers.contains_key(marker))
            .collect();
        for marker in gone {
            self.spots.shift_remove(&marker);
            self.missed.shift_remove(&marker);
            self.holding.shift_remove(&marker);
            self.said.forget(marker);
        }
        for (&marker, &top) in &markers {
            let last = self.spots.get(&marker).copied();
            let Some(spot) = self.spot(marker, top, on_screen)? else {
                // A pane read mid-update can sit 1,000 units off for one poll (spike 50): a
                // cursor lost for one poll is not taken for one gone, and said again.
                let missed = self.missed.get(&marker).copied().unwrap_or(0) + 1;
                self.missed.insert(marker, missed);
                if missed > 1 {
                    self.said.forget(marker);
                }
                continue;
            };
            self.missed.insert(marker, 0);
            if !self.held(marker, &spot, last) {
                let item = self.item(&spot, top, on_screen)?;
                self.said
                    .report(marker, item, items, Where::Pane(spot.anchor), false);
            }
        }
        Ok(markers)
    }

    /// Whether a cursor is kept unsaid on a button of no words found under it where a worded
    /// one of another layout went, until it moves or finds words. Answered, X's forfeit
    /// question went from over the command menu, and the cursor left on YES was said "poke" on
    /// the menu's button there, a poll before it moved back to RUN, or as the last word before
    /// the match was forfeited (the PSS's multiplayer).
    fn held(&mut self, marker: i64, spot: &Spot, last: Option<Spot>) -> bool {
        let held = self.holding.get(&marker).copied().or(last);
        let Some(held) = held.filter(|held| {
            !spot.worded
                && held.worded
                && held.root != spot.root
                && near(held.x, spot.x)
                && near(held.y, spot.y)
        }) else {
            self.holding.shift_remove(&marker);
            return false;
        };
        self.holding.insert(marker, held);
        true
    }

    /// Cursor picture -> on the top screen, for every small picture alone in a layout shown.
    fn markers(&self) -> Result<IndexMap<i64, bool>> {
        let mut markers: IndexMap<i64, bool> = IndexMap::new();
        for root in self.layouts.roots() {
            let tree = self.layouts.tree(root);
            if tree.len() != 2 {
                continue;
            }
            let others: Vec<(i64, &String)> = tree
                .iter()
                .filter(|&(&pane, _name)| pane != root)
                .map(|(&pane, name)| (pane, name))
                .collect();
            let &[(marker, name)] = others.as_slice() else {
                return Err(Error::value(if others.is_empty() {
                    "not enough values to unpack (expected 1, got 0)".to_string()
                } else {
                    format!(
                        "too many values to unpack (expected 1, got {})",
                        others.len()
                    )
                }));
            };
            if name != lyt::PICTURE_CLASS {
                continue;
            }
            let head = self.layouts.pane(marker)?;
            let width = f32(&head, self.layouts.shape.width)?;
            if !(0.0 < width && width <= MARKER_SIZE) {
                continue;
            }
            let height = f32(&head, self.layouts.shape.height)?;
            if !(0.0 < height && height <= MARKER_SIZE) {
                continue;
            }
            let placement = self.layouts.placement(marker)?;
            if let Some(placement) = placement.filter(|placement| placement.shown) {
                markers.insert(marker, placement.top);
            }
        }
        Ok(markers)
    }

    /// The pane the cursor picture sits on, or None. Searched again only when it moved.
    fn spot(&mut self, marker: i64, top: bool, on_screen: &[ScreenText]) -> Result<Option<Spot>> {
        let shape = self.layouts.shape;
        let head = self.layouts.pane(marker)?;
        let (x, y) = (f32(&head, shape.x)?, f32(&head, shape.y)?);
        if let Some(last) = self.spots.get(&marker).copied()
            && near(last.x, x)
            && near(last.y, y)
        {
            let anchor = self.layouts.pane(last.anchor)?;
            let placement = self.layouts.placement(last.anchor)?;
            if near(f32(&anchor, shape.x)?, x)
                && near(f32(&anchor, shape.y)?, y)
                && placement.is_some_and(|placement| placement.shown)
            {
                return Ok(Some(last));
            }
        }
        let marker_root = u32(&head, lyt::PARENT)?;
        let mut found: Vec<Spot> = Vec::new();
        for root in self.layouts.roots() {
            if root == marker_root {
                continue;
            }
            let placement = self.layouts.placement(root)?;
            if !placement.is_some_and(|placement| placement.shown && placement.top == top) {
                continue;
            }
            for (&pane, name) in &self.layouts.tree(root) {
                if name != lyt::PANE_CLASS || pane == root {
                    continue;
                }
                let pane_head = self.layouts.pane(pane)?;
                if !(near(f32(&pane_head, shape.x)?, x) && near(f32(&pane_head, shape.y)?, y)) {
                    continue;
                }
                let pane_placement = self.layouts.placement(pane)?;
                if pane_placement.is_some_and(|placement| placement.shown) {
                    found.push(Spot {
                        x,
                        y,
                        anchor: pane,
                        root,
                        ..Spot::default()
                    });
                    break;
                }
            }
        }
        if found.is_empty() {
            self.spots.shift_remove(&marker);
            return Ok(None);
        }
        // Of two layouts with a button's pane at the spot, the one whose button has words: X's
        // forfeit question writes YES over the command menu, whose button there draws an icon, and
        // the cursor on YES was said "poke" whenever the menu came first (the PSS's multiplayer).
        // Taking the layout drawn over instead flipped the move-learning screen's return between
        // two layouts as they were taken in again, its details said again at each.
        let mut worded: Option<Spot> = None;
        for &spot in &found {
            if self.worded(&spot, on_screen)? {
                worded = Some(spot);
                break;
            }
        }
        let taken = match worded {
            None => found[0],
            Some(worded) => Spot {
                worded: true,
                ..worded
            },
        };
        self.spots.insert(marker, taken);
        Ok(Some(taken))
    }

    /// Whether the button a spot belongs to has words of its own on screen.
    fn worded(&self, spot: &Spot, on_screen: &[ScreenText]) -> Result<bool> {
        let group = u32(&self.layouts.pane(spot.anchor)?, lyt::PARENT)?;
        for p in on_screen {
            if worded(&p.text) && self.panes.below(p.r#box, group)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The item a cursor picture's pane belongs to: the words under its group, or the words
    /// of the group's first picture's texture.
    pub fn item(
        &self,
        spot: &Spot,
        top: bool,
        on_screen: &[ScreenText],
    ) -> Result<Vec<ScreenText>> {
        let group = self.panes.button(spot)?;
        let mut under: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            if self.panes.below(piece.r#box, group)? {
                under.push(piece.clone());
            }
        }
        let inside = distinct(in_rows(under));
        if !inside.is_empty() && !inside.iter().any(|p| worded(&p.text)) {
            // Words with no letter or digit are no item: the battle's Bag draws an empty slot
            // dimmed with its times sign still in it, and was heard as "Times" (movie29, spike
            // 196). It stands where they do, so the rows beside it are known for its list's: Box
            // Search's letters, opened on the dash, said "Numbers F G" (us_pc).
            return Ok(vec![ScreenText {
                text: own(EMPTY, &[]),
                ..inside[0].clone()
            }]);
        }
        if !inside.is_empty() {
            return Ok(inside);
        }
        let Some(mut said) = self.panes.pictured(spot.root, group, on_screen, None)? else {
            return Ok(Vec::new());
        };
        if said.is_empty() {
            // A button drawn with no words: the move info's four, which only their places tell
            // apart, in the move list's order (or_move-learning).
            said = own(MOVE, &[("number", &self.number(spot.root, group)?)]);
        }
        Ok(vec![ScreenText {
            top,
            root: spot.root,
            parent: group,
            ..ScreenText::new(group, said, false)
        }])
    }

    /// A button's place among the buttons drawn like it, in reading order, from 1.
    fn number(&self, root: i64, group: i64) -> Result<i64> {
        let tree = self.layouts.tree(root);
        let place = |button: i64| -> Result<(i64, i64)> {
            let (mut x, mut y) = self.panes.place(button)?;
            let picture = self
                .layouts
                .children(root, button)
                .into_iter()
                .find(|pane| tree.get(pane).map(String::as_str) == Some(lyt::PICTURE_CLASS));
            if let Some(picture) = picture {
                (x, y) = (
                    x + self.panes.place(picture)?.0,
                    y + self.panes.place(picture)?.1,
                );
            }
            Ok((-py::round(y)?, py::round(x)?))
        };
        let mut keyed: Vec<((i64, i64), i64)> = Vec::new();
        for button in self.panes.alike(root, group, false)?.iter() {
            keyed.push((place(button)?, button));
        }
        let sorted = py::sorted_by_lt(keyed, |a, b| a.0 < b.0);
        let at = sorted
            .iter()
            .position(|&(_key, button)| button == group)
            .ok_or_else(|| Error::new(py::Kind::ValueError, format!("{group} is not in list")))?;
        Ok(at as i64 + 1)
    }
}

/// Whether words have a letter or a digit in them, or a sign of the game's font that stands
/// for one, as ♂ and ♀ do (`speech.SYMBOLS`): Box Search's genders, a sign alone each, were said
/// "empty" (sun_pc).
pub fn worded(text: &str) -> bool {
    text.chars().any(|c| py::is_alnum(c) || symbol(c) != c)
}
