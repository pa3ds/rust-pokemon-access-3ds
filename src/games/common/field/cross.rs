//! Crossings: things that, pressed A at, move the player past what they stand in. Sun's Trainers'
//! School has a fence crossed so, and Hau'oli City eight more, each a pair of things at one cell, one
//! a side, whose script puts the player at a place of its own on the far side
//! (`Interactable.crosses`). A traversal (`traversal`) keeping no state: from the cell before the
//! thing, facing it, a crossing is a move besides the steps (`hops`), said by what the list calls
//! the thing, "through the fence".
//!
//! Bound by:
//! - ADR-0024: a crossing is a move of P's way, from the cell before it to where it puts the
//!   player, said as a step of its own by the thing's name.
//!
//! Python's `Crossed`, a crossing as a leg of its own, is a `Leg` whose `crossed` is some
//! (`pathfind::Leg::crossed`).

use std::collections::HashSet;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::pathfind::{self, Cell, Leg, State, Step};
use crate::core::words::own;
use crate::games::common::field::ground::Ground;
use crate::games::common::field::traversal::{Name, Traversal};
use crate::py::Result;

/// Each cell a crossing is pressed A at from, with where each puts the player, the thing's own
/// cell, and how high it puts them (`Ground.crossed_from`).
pub type Hops = IndexMap<Cell, Vec<(Cell, Cell, f64)>>;

/// A ground's crossings: from the cell before one, a move to where it puts the player.
#[derive(Debug, Clone, PartialEq)]
pub struct Crossings {
    pub hops_from: Hops,
}

impl Crossings {
    pub fn on(ground: &Ground) -> Result<Option<Arc<dyn Traversal>>> {
        if ground.crossings.is_empty() {
            return Ok(None);
        }
        let hops = ground.crossed_from()?;
        Ok(if hops.is_empty() {
            None
        } else {
            Some(Arc::new(Crossings { hops_from: hops }))
        })
    }

    /// The cell of the crossing that puts a player pressing A in `cell` at `to`, or None.
    fn thing(&self, cell: Cell, to: Cell) -> Option<Cell> {
        self.hops_from.get(&cell).and_then(|hops| {
            hops.iter()
                .find(|(there, _thing, _height)| *there == to)
                .map(|&(_there, thing, _height)| thing)
        })
    }
}

impl Traversal for Crossings {
    /// Python asks `type(way).hops is not Traversal.hops`.
    fn hopper(&self) -> bool {
        true
    }

    fn start(&self, _ground: &Ground, _cell: Cell, _floor: i64) -> Result<State> {
        Ok(vec![0])
    }

    fn step(
        &self,
        _ground: &Ground,
        _state: &[i64],
        _cell: Cell,
        _step: Cell,
        _floor: i64,
    ) -> Result<Option<State>> {
        Ok(Some(vec![0]))
    }

    fn lands(
        &self,
        ground: &Ground,
        _before: &[i64],
        _after: &[i64],
        cell: Cell,
        step: Cell,
        _floor: i64,
    ) -> Result<Option<i64>> {
        let Some(hops) = self.hops_from.get(&cell) else {
            return Ok(None);
        };
        match hops.iter().find(|(to, _thing, _height)| *to == step) {
            Some(&(_to, _thing, height)) => Ok(Some(ground.floor(step, Some(height))?)),
            None => Ok(None),
        }
    }

    fn hops(&self, _ground: &Ground, _state: &[i64], cell: Cell, _floor: i64) -> Result<Vec<Cell>> {
        Ok(self
            .hops_from
            .get(&cell)
            .map(|hops| hops.iter().map(|&(to, _thing, _height)| to).collect())
            .unwrap_or_default())
    }

    /// Each crossing of `way`, by the index of the cell it puts the player on, said by what
    /// the list calls the thing: "through the fence".
    fn said(
        &self,
        _ground: &Ground,
        way: &[Step],
        _mine: &[&[i64]],
        name: Name<'_>,
    ) -> Result<IndexMap<i64, String>> {
        let mut out: IndexMap<i64, String> = IndexMap::new();
        for i in 1..way.len() {
            if let Some(thing) = self.thing(way[i - 1].cell, way[i].cell) {
                let named = name(&HashSet::from([thing]))?;
                out.insert(i as i64, own("p-through", &[("thing", &named)]));
            }
        }
        Ok(out)
    }

    /// `legs` with each crossing a leg of its own, its direction the way to face it, said
    /// with that way where the leg before it walks another (`Crossed`).
    ///
    /// `Crossed`, a crossing, the move from the cell before it to where it puts the player, as
    /// a leg of its own, "3 west, through the fence, 2 west": no count, the game moving the
    /// player. Its direction is the way to face the crossing, said before it where the player is
    /// not walking that way already, as A crosses only facing it: "4 south, face west, through
    /// the fence". Its `crossed` is whether the leg before it walks the way to face it.
    fn legs(
        &self,
        _ground: &Ground,
        way: &[Step],
        _mine: &[&[i64]],
        legs: Vec<Leg>,
    ) -> Result<Vec<Leg>> {
        let mut out: Vec<Leg> = Vec::new();
        for leg in legs {
            let cell = way[(leg.end - 1) as usize].cell;
            let Some(thing) = self.thing(cell, way[leg.end as usize].cell) else {
                out.push(leg);
                continue;
            };
            let facing = pathfind::towards(cell, thing);
            let faced = out.last().is_some_and(|last| last.direction == facing);
            out.push(Leg {
                how: leg.how,
                crossed: Some(faced),
                ..Leg::new(facing, leg.steps, leg.end)
            });
        }
        Ok(out)
    }
}
