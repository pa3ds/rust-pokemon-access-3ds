//! Sun draws a ninth (spike 112), for every menu read so far — the title's, the X menu, the options
//! and the save prompt's Yes and No: a **cursor pane**, a plain pane alone under the root of a layout
//! of its own holding only the arrow's pictures, which the game moves and sizes onto the chosen item,
//! named `Cur_Main` (`CURSOR`).
//! Each of the menu's buttons keeps an empty pane of exactly that place and size, and the item is
//! that button: all its words, as the title's Continue says the name, place and play time beside it.
//! Where the buttons' own panes are hidden and never placed, as the Yes and No's are, the item is
//! the words inside the cursor pane, as an app menu's cursor window's is. The talk window's answers
//! are pointed at as the Poké Mart's boxes' are, by a picture beside the words on its row, known by
//! where it stands, alone in a plain pane in the answers' window, since Sun's layout files are not
//! read to name its texture.
//!
//! Where the cursor's own screen says which button it is on (`sm.screens.chosen`), that is the item,
//! and no pane is searched for.
//!
//! Bound by:
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::words::own;
use crate::games::common::cursors::picture::{PictureCursors, worded};
use crate::games::common::cursors::shared::{
    Buttons, CursorItem, Panes, SAME_SPOT, Said, Spot, Where, framed, near, place_of,
};
use crate::games::common::layout::Layouts;
use crate::games::common::lyt;
use crate::games::common::pictures::{EMPTY, pane_words};
use crate::games::common::screen::ScreenText;
use crate::py::{Error, Result};

/// A cursor pane's name, which its layout's making is not enough to tell it by: Ultra Sun's ROM has
/// 308 layouts of one plain pane with pictures alone under it, and three are cursors, all so named, as
/// in Sun's. The Pokédex's background is one of the rest, its pane the size any pane is made, 30 by 40:
/// it fitted the first such pane at the screen's middle, and an entry's pages were said as the item
/// under it, words of two pages at once (us_pokedex).
pub const CURSOR: &str = "Cur_Main";
/// Units a Sun cursor pane may be larger than the pane it is fitted to, each way. The battle's
/// command menu draws its corners in a pane 64 wide over a `Null_Cur` of 56 (spike 124); every
/// other menu's fits exactly, and among several panes in one place the nearest in size is taken.
pub const CURSOR_SLACK: f64 = 8.0;

/// Sun's cursor panes, each fitted to the button it is moved and sized onto.
///
/// Python's keeps the picture cursors (`pictures`), whose item a fitted pane's is; here they are
/// handed to `poll`, the reader holding both.
pub struct CursorPanes {
    panes: Rc<Panes>,
    layouts: Rc<Layouts>,
    said: Rc<Said>,
    /// Cursor pane on screen -> where it was at the last poll and the pane it was fitted to,
    /// an anchor of 0 where none was and the words inside it were its item.
    fits: IndexMap<i64, Spot>,
    /// Cursor pane on screen -> its item's first words, where they stood as it was fitted.
    first: IndexMap<i64, ScreenText>,
    /// Cursor pane on screen -> where those words stood as it was last fitted again.
    sought: IndexMap<i64, (f64, f64)>,
}

impl CursorPanes {
    pub fn new(panes: Rc<Panes>, said: Rc<Said>) -> Self {
        CursorPanes {
            layouts: panes.layouts.clone(),
            panes,
            said,
            fits: IndexMap::new(),
            first: IndexMap::new(),
            sought: IndexMap::new(),
        }
    }

    /// The cursor panes on screen at the last poll.
    pub fn shown(&self) -> Vec<i64> {
        self.fits.keys().copied().collect()
    }

    /// Report the item under each of Sun's cursor panes on screen, the button its screen
    /// says it is on (`buttons`) or the one it is drawn on.
    pub fn poll(
        &mut self,
        on_screen: &[ScreenText],
        items: &mut Vec<CursorItem>,
        buttons: &Buttons,
        pictures: &PictureCursors,
    ) -> Result<()> {
        if !self.panes.cursor_panes {
            return Ok(());
        }
        let panes = self.panes_as_cursors()?;
        let gone: Vec<i64> = self
            .fits
            .keys()
            .copied()
            .filter(|pane| !panes.contains_key(pane))
            .collect();
        for pane in gone {
            self.fits.shift_remove(&pane);
            self.first.shift_remove(&pane);
            self.sought.shift_remove(&pane);
            self.said.forget(pane);
        }
        for (&pane, &top) in &panes {
            let chosen = buttons.get(&self.layouts.parent(pane)?).copied();
            if chosen == Some(0) {
                let (x, y) = self.panes.place(pane)?;
                self.fits.entry(pane).or_insert(Spot {
                    x,
                    y,
                    ..Spot::default()
                });
                continue;
            }
            let spot = self.fitted(pane, top, chosen, on_screen)?;
            if self.fits.get(&pane) != Some(&spot) {
                self.first.shift_remove(&pane);
                self.sought.shift_remove(&pane);
            }
            self.fits.insert(pane, spot);
            if spot.anchor != 0 {
                let mut item = pictures.item(&spot, top, on_screen)?;
                let group = self.panes.button(&spot)?;
                if item.is_empty() && spot.button == 0 && self.words_hidden(spot.root, group)? {
                    // The X menu keeps a slot for every entry the story has yet to give, its words
                    // hidden, drawn as an empty plate the cursor still stops on (spike 112). A
                    // button of pictures alone, as a video call's, has no words to hide. A button
                    // its screen names is on no such plate: the Pokédex's search by shape hides
                    // its rows' words for a picture (us_pokedex).
                    item = vec![ScreenText {
                        top,
                        root: spot.root,
                        parent: group,
                        ..ScreenText::new(group, own(EMPTY, &[]), false)
                    }];
                } else if item.is_empty()
                    && spot.button != 0
                    && let Some(drawn) = self.drawn(&spot)?
                {
                    item = vec![ScreenText {
                        top,
                        root: spot.root,
                        parent: group,
                        ..ScreenText::new(group, drawn, false)
                    }];
                } else if item.is_empty()
                    && let Some(named) = self.button_name(spot.root, group)?
                {
                    // A button drawn as pictures alone is said by its pane's name, as ORAS says one
                    // by its texture's: the battle's `Btn_Fight`, `Btn_Bag`, `Btn_Pokemon_00` and
                    // `Btn_Run`, whose layout file Sun's readers do not have (spike 124).
                    item = vec![ScreenText {
                        top,
                        root: spot.root,
                        parent: group,
                        ..ScreenText::new(group, named, false)
                    }];
                }
                if let Some(piece) = item.first()
                    && self
                        .first
                        .get(&pane)
                        .is_none_or(|first| first.text != piece.text)
                {
                    self.first.insert(pane, piece.clone());
                }
                self.said
                    .report(pane, item, items, Where::Pane(spot.anchor), false);
                continue;
            }
            let Some(rect) = self.panes.rect(pane)? else {
                continue;
            };
            // Words with no letter or digit are no item here either: a Pokédex search's choices
            // open on "—", which the cursor fits no button of for a poll, and was said before the
            // choice's own "empty" (us_pokedex).
            let mut inside = framed(on_screen, &rect);
            if !inside.iter().any(|p| worded(&p.text)) {
                inside = Vec::new();
            }
            let at = place_of(&rect)?;
            self.said.report(pane, inside, items, at, false);
        }
        Ok(())
    }

    /// What the first picture shown on the button its screen names draws, where that has
    /// words: the Pokédex's body shapes, as X's and ORAS's are said (`Panes.pictures`).
    fn drawn(&self, spot: &Spot) -> Result<Option<String>> {
        let Some(pictures) = &self.panes.pictures else {
            return Ok(None);
        };
        for (&pane, name) in &self.layouts.tree(spot.root) {
            if name != lyt::PICTURE_CLASS || !self.panes.below(pane, spot.button)? {
                continue;
            }
            let placed = self.layouts.placement(pane)?;
            if !placed.is_some_and(|placed| placed.shown) {
                continue;
            }
            if let Some(words) = pictures(pane)?.filter(|words| !words.is_empty()) {
                return Ok(Some(words));
            }
        }
        Ok(None)
    }

    /// The words of a group's pane name, for a group holding no TextBox at all: `Btn_Fight` is
    /// "fight", `Btn_Pokemon_00` "pokémon", or pa3ds's own words for it where it has some. None
    /// for a group with words, or a name without any.
    fn button_name(&self, root: i64, group: i64) -> Result<Option<String>> {
        for (&pane, name) in &self.layouts.tree(root) {
            if name == lyt::TEXTBOX_CLASS && self.panes.below(pane, group)? {
                return Ok(None);
            }
        }
        let name = self.layouts.pane_name(group)?;
        Ok(pane_words(&name))
    }

    /// Does the group hold TextBoxes, none of them shown? Words shown but not yet read the same
    /// twice are words to wait for: said as empty, the X menu's SAVE was "empty" as it opened.
    fn words_hidden(&self, root: i64, group: i64) -> Result<bool> {
        let mut boxes: Vec<i64> = Vec::new();
        for (&pane, name) in &self.layouts.tree(root) {
            if name == lyt::TEXTBOX_CLASS && self.panes.below(pane, group)? {
                boxes.push(pane);
            }
        }
        if boxes.is_empty() {
            return Ok(false);
        }
        for &r#box in &boxes {
            let placement = self.layouts.placement(r#box)?;
            if placement.is_some_and(|placement| placement.shown) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Cursor pane -> on the top screen, for every one shown, alone under its layout's root.
    fn panes_as_cursors(&self) -> Result<IndexMap<i64, bool>> {
        let mut found: IndexMap<i64, bool> = IndexMap::new();
        for root in self.layouts.roots() {
            if self
                .layouts
                .pane_names(root)
                .get(1)
                .is_none_or(|name| name != CURSOR)
            {
                continue;
            }
            let pane = *self
                .layouts
                .children(root, root)
                .first()
                .ok_or_else(|| Error::index("tuple index out of range"))?;
            let placement = self.layouts.placement(pane)?;
            if let Some(placement) = placement.filter(|placement| placement.shown) {
                found.insert(pane, placement.top);
            }
        }
        Ok(found)
    }

    /// Have the words the cursor was on gone from under it, further than a glyph, and moved
    /// since it was last fitted again? The summary's moves trade places by their rows, gliding
    /// for a few polls, the cursor left where it was over another's: the move put there was never
    /// said as its item, and the whole page was (us_party). The title's card, chosen, swells and
    /// its words move by 3 (us_bag).
    fn slid(&mut self, cursor: i64, on_screen: &[ScreenText]) -> bool {
        let Some(first) = self.first.get(&cursor) else {
            return false;
        };
        let now = on_screen
            .iter()
            .find(|piece| piece.r#box == first.r#box && piece.text == first.text);
        let Some(now) = now else {
            return false;
        };
        if self.sought.get(&cursor) == Some(&(now.left, now.row))
            || max_of((now.left - first.left).abs(), (now.row - first.row).abs()) <= now.glyph
        {
            return false;
        }
        self.sought.insert(cursor, (now.left, now.row));
        true
    }

    /// Where the cursor pane is, and the button its screen says it is on, `chosen`, where that
    /// is shown; or the plain pane shown in another layout on the same screen with its place and
    /// size, or an anchor of 0 for none. Searched again only when the cursor has moved, or its
    /// item from under it: a screen's every pane is read in the search.
    fn fitted(
        &mut self,
        cursor: i64,
        top: bool,
        chosen: Option<i64>,
        on_screen: &[ScreenText],
    ) -> Result<Spot> {
        let (x, y) = self.panes.place(cursor)?;
        if let Some(chosen) = chosen.filter(|&chosen| chosen != 0)
            && let Some(placed) = self.layouts.placement(chosen)?
            && placed.shown
        {
            return Ok(Spot {
                x,
                y,
                anchor: chosen,
                root: placed.root,
                worded: false,
                button: chosen,
            });
        }
        let still = self
            .fits
            .get(&cursor)
            .copied()
            .filter(|last| near(last.x, x) && near(last.y, y));
        if let Some(still) = still
            && !self.slid(cursor, on_screen)
        {
            return Ok(still);
        }
        let (width, height) = self.panes.size(cursor)?;
        if width <= 0.0 || height <= 0.0 {
            // Sun's credits draw their photos under a pane of no size, which fitted the pane of no
            // size holding every name, and said them all again as each scrolled in.
            return Ok(Spot {
                x,
                y,
                ..Spot::default()
            });
        }
        let own = self.panes.parent(cursor)?;
        let mut fits: Vec<(f64, Spot)> = Vec::new();
        for root in self.layouts.roots() {
            let placement = self.layouts.placement(root)?;
            if root == own
                || !placement.is_some_and(|placement| placement.shown && placement.top == top)
            {
                continue;
            }
            for (&pane, name) in &self.layouts.tree(root) {
                if name != lyt::PANE_CLASS || pane == root {
                    continue;
                }
                let (at, size) = (self.panes.place(pane)?, self.panes.size(pane)?);
                let slack = max_of(width - size.0, height - size.1);
                if !(near(at.0, x)
                    && near(at.1, y)
                    && -SAME_SPOT <= width - size.0
                    && width - size.0 <= CURSOR_SLACK
                    && -SAME_SPOT <= height - size.1
                    && height - size.1 <= CURSOR_SLACK)
                {
                    continue;
                }
                let shown = self.layouts.placement(pane)?;
                if shown.is_some_and(|shown| shown.shown) {
                    fits.push((
                        slack,
                        Spot {
                            x,
                            y,
                            anchor: pane,
                            root,
                            ..Spot::default()
                        },
                    ));
                }
            }
        }
        let Some(&first) = fits.first() else {
            return Ok(still.unwrap_or(Spot {
                x,
                y,
                ..Spot::default()
            }));
        };
        // `min(fits, key=...)`: the first of the least.
        let mut best = first;
        for &fit in &fits[1..] {
            if fit.0 < best.0 {
                best = fit;
            }
        }
        Ok(best.1)
    }
}

/// Python's `max(a, b)` on floats: `a`, unless `b > a`, so a NaN stays where it is.
fn max_of(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}
