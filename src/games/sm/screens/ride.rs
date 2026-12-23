//! The Ride Pager's list: what each ride's row draws beside its name, and its two panels' buttons.
//!
//! A row draws a D-pad beside its ride, the arm lit that calls it from the field, and is greyed
//! where the ride cannot be called: neither is in words, and the line under the list saying "You
//! can't call this Pokémon here." is said only as the cursor's move changes it. A tap on the D-pad
//! opens a panel of the four arrows, each with the ride on it, and one of them pressed or tapped
//! puts the ride there: the arrows are the D-pad's own, never whichever is free. A ride already on
//! an arrow changes places with the one there, and on its own arrow is taken off it (both
//! decompiles; Ultra Sun live):
//!
//! ```text
//! App::FieldMenu::RideDraw    +0x8d u8 a ride, 1 where it cannot be called here
//!                             +0x9c -> the save's Savedata::FieldMenu
//!                             +0xd4 u32 how many rows    +0xd9 u8 a row, its ride
//! Savedata::FieldMenu         +0x18 (+0x16 in Sun) u8 an arrow, its ride or 0xff, in the order
//!                             up, down, left, right
//! its buttons                 0 to 9 the rows, 10 to 19 their D-pads, 20 Back,
//!                             21 to 24 the panel's arrows, 25 its Back
//! ```
//!
//! No button of the game's opens the panel, so touch mode offers the D-pads (`touch_targets`); the
//! rides themselves it leaves to the game's own cursor.
//!
//! Bound by:
//! - ADR-0009: only what needs a touch is offered, and a ride the game greys is said unavailable.
//! - ADR-0035: every read is to the byte, of the view the anchors follow.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::words::own;
use crate::games::common::layout::Layouts;
use crate::games::common::pictures::UNAVAILABLE;
use crate::games::common::screen::ScreenText;
use crate::py::{self, Result};

pub const VIEW: &str = "App::FieldMenu::RideDraw";
pub const BARRED: i64 = 0x8D;
pub const SAVED: i64 = 0x9C;
pub const COUNT: i64 = 0xD4;
pub const RIDES: i64 = 0xD9;
/// The most rows the list has.
pub const MOST: i64 = 10;
/// A row's pane, by its number: its name's TextBox hangs two panes under it.
pub const ROW: &str = "Button_";
pub const ROW_DEPTH: i64 = 2;
// Where the rows' D-pads and the panel's arrows start among the view's buttons.
pub const D_PADS: i64 = 10;
pub const ARROWS: i64 = 21;
pub const WAYS: [&str; 4] = ["up", "down", "left", "right"];

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub ride: i64,
    /// The arrow that calls it, in a word, or None for none.
    pub way: Option<String>,
    /// Whether it cannot be called here.
    pub barred: bool,
}

/// The list's rows as they are said, and what its D-pads and arrows are called.
pub struct Rides {
    memory: Arc<dyn Memory>,
    layouts: Rc<Layouts>,
    view: Rc<dyn Fn() -> i64>,
    arrows: i64,
    gap: String,
    /// Each ride's name, as its row last said it.
    names: RefCell<HashMap<i64, String>>,
}

impl Rides {
    /// `view` is the `RideDraw` up now, or 0 (`SunAnchors.ride_view`); `arrows` where the save
    /// keeps the ride on each arrow (`VersionLayout.ride_arrows`); `gap` what stands between a
    /// ride's name and the rest of its row (`[pa3ds.ui] pauses`).
    pub fn new(
        memory: Arc<dyn Memory>,
        layouts: Rc<Layouts>,
        view: Rc<dyn Fn() -> i64>,
        arrows: i64,
        gap: &str,
    ) -> Self {
        Rides {
            memory,
            layouts,
            view,
            arrows,
            gap: gap.to_string(),
            names: RefCell::default(),
        }
    }

    /// The rows of the list up now, or none.
    pub fn rows(&self) -> Result<Vec<Row>> {
        let view = (self.view)();
        if view == 0 {
            return Ok(Vec::new());
        }
        let body = self.memory.read(view, RIDES + MOST)?;
        let held = self.held(u32(&body, SAVED)?)?;
        let count = u32(&body, COUNT)?.min(MOST);
        Ok(body[RIDES as usize..(RIDES + count) as usize]
            .iter()
            .filter(|&&ride| i64::from(ride) < MOST)
            .map(|&ride| Row {
                ride: i64::from(ride),
                way: held.iter().position(|&on| on == ride).map(way),
                barred: body[BARRED as usize + usize::from(ride)] != 0,
            })
            .collect())
    }

    /// The words on screen, each ride's with its arrow and whether it is greyed.
    pub fn reworded(&self, found: IndexMap<i64, ScreenText>) -> Result<IndexMap<i64, ScreenText>> {
        let rows = self.rows()?;
        if rows.is_empty() {
            return Ok(found);
        }
        let mut out = found;
        for (&r#box, piece) in &mut out {
            let mut at = MOST;
            for pane in self.layouts.parents(r#box, ROW_DEPTH) {
                let name = self.layouts.pane_name(pane?)?;
                if let Some(number) = name.strip_prefix(ROW).filter(|number| py::isdigit(number)) {
                    at = py::int_base10(number)?;
                    break;
                }
            }
            if let Some(row) = rows.get(at as usize) {
                self.names.borrow_mut().insert(row.ride, piece.text.clone());
                let barred = row.barred.then(|| own(UNAVAILABLE, &[]));
                piece.text = self.joined([Some(piece.text.clone()), row.way.clone(), barred]);
            }
        }
        Ok(out)
    }

    /// What the view's button `at` is called, or None for a row's own or one of no ride.
    pub fn button(&self, at: i64) -> Result<Option<String>> {
        let rows = self.rows()?;
        let names = self.names.borrow();
        if (ARROWS..ARROWS + WAYS.len() as i64).contains(&at) {
            let way = way((at - ARROWS) as usize);
            let there = rows
                .iter()
                .find(|row| row.way.as_deref() == Some(&*way))
                .and_then(|row| names.get(&row.ride))
                .filter(|there| !there.is_empty());
            return Ok(Some(match there {
                Some(there) => own("registered-slot", &[("way", &way), ("item", there)]),
                None => way,
            }));
        }
        if !(D_PADS..D_PADS + rows.len() as i64).contains(&at) {
            return Ok(None);
        }
        let row = &rows[(at - D_PADS) as usize];
        let ride = names.get(&row.ride).filter(|ride| !ride.is_empty());
        Ok(ride.map(|ride| {
            self.joined([
                Some(own("ride-register", &[("ride", ride)])),
                row.way.clone(),
                None,
            ])
        }))
    }

    /// `self._gap.join(filter(None, parts))`.
    fn joined(&self, parts: [Option<String>; 3]) -> String {
        let said: Vec<String> = parts
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect();
        said.join(&self.gap)
    }

    fn held(&self, saved: i64) -> Result<Vec<u8>> {
        if saved == 0 {
            return Ok(Vec::new());
        }
        self.memory.read(saved + self.arrows, WAYS.len() as i64)
    }
}

/// An arrow of the D-pad, by its place in the save, in a word.
fn way(at: usize) -> String {
    own(&format!("registered-{}", WAYS[at]), &[])
}
