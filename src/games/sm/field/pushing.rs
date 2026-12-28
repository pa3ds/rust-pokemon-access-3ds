//! Sun's pushing puzzles as they stand now: the boulders Machamp Shove pushes from one square of a
//! puzzle to the next, and the holes they drop into (docs/findings/sun-maps.md, spike 351).
//!
//! A puzzle is a record of the area's events (`zones.Puzzle`): squares 300 units a side, each free, a
//! wall, a hole or where a boulder starts. B held with a way pushes a boulder on by whole squares, the
//! player drawn onto its middle line and walking behind it; it stops against another boulder, a wall or
//! the puzzle's edge, and one pushed into a hole drops in, its model and its body going down 296 under
//! the floor, and the hole's own solid box leaves the bodies' group: both are floor from then on, which
//! the ROM has under a hole as anywhere.
//!
//! Bound by:
//! - ADR-0024: a way past boulders is planned over where each stands after every push.

use std::collections::HashSet;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::pathfind::{self, Cell};
use crate::games::common::field::boulder::{self, Boulders};
use crate::games::sm::field::camera::turned;
use crate::games::sm::field::lattice::{BEHIND, CELL};
use crate::games::sm::field::walls::Point;
use crate::games::sm::field::zones::{HOLE_SQUARE, Puzzle, START_SQUARE, Square, WALL_SQUARE};
use crate::py::{self, Result};

/// World units a boulder may stand off the middle of a square and be standing in it, not on its way
/// to the next.
pub const OFF: f64 = 5.0;
/// The number of an area's first boulder (`reader.MODEL_NUMBER`).
pub const FIRST: i64 = 3001;

/// One of a puzzle's boulders where it stands now.
#[derive(Debug, Clone, PartialEq)]
pub struct Boulder {
    /// An `Arc`, as Python tells one puzzle from another by which object it is.
    pub puzzle: Arc<Puzzle>,
    /// The square it stands in, or nearest while it is pushed on.
    pub square: Square,
    pub place: (f64, f64, f64),
}

impl Boulder {
    /// Whether a hole holds it: it lies under the puzzle's floor, as deep as it is wide.
    pub fn dropped(&self) -> bool {
        self.place.1 < self.puzzle.y - self.puzzle.side as f64 / 2.0
    }

    pub fn moving(&self) -> bool {
        let (x, z) = self.puzzle.middle(self.square);
        py::hypot(self.place.0 - x, self.place.2 - z) > OFF
    }
}

/// The boulder a model drawn as `code` at `place` is, or None where it is none of them.
pub fn boulder(
    puzzles: &[Arc<Puzzle>],
    code: i64,
    place: (f64, f64, f64),
) -> Result<Option<Boulder>> {
    let (x, _y, z) = place;
    for puzzle in puzzles {
        if puzzle.code == code
            && let Some(square) = puzzle.square(x, z)?
        {
            return Ok(Some(Boulder {
                puzzle: puzzle.clone(),
                square,
                place,
            }));
        }
    }
    Ok(None)
}

/// Where the area's boulder numbered `number` starts, or None for none of them: numbered on
/// through its puzzles in the order their squares have them, row by row, which is the order of
/// every puzzle's own list of boulders, in both games.
pub fn start(puzzles: &[Arc<Puzzle>], number: i64) -> Option<(Arc<Puzzle>, Square)> {
    let mut starts = puzzles.iter().flat_map(|puzzle| {
        let squares = puzzle.squares_of(START_SQUARE);
        squares
            .into_iter()
            .map(move |square| (puzzle.clone(), square))
    });
    starts.nth(usize::try_from(number - FIRST).ok()?)
}

/// Python's `(id(puzzle), square)`.
fn id(puzzle: &Arc<Puzzle>, square: Square) -> (*const Puzzle, Square) {
    (Arc::as_ptr(puzzle), square)
}

/// An area's pushing puzzles now: `standing`, the boulders no hole holds, and `holes`, the
/// holes none fills, each its puzzle and its square.
///
/// Python's `NONE`, of no puzzle, is the default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pushing {
    pub puzzles: Vec<Arc<Puzzle>>,
    pub standing: Vec<Boulder>,
    pub holes: Vec<(Arc<Puzzle>, Square)>,
}

impl Pushing {
    /// The puzzles with these `boulders`, a hole open until one lies in it: for three seconds
    /// after a battle its solid box was not found yet, and P went over it (sun_machamp_shove).
    pub fn of(puzzles: &[Arc<Puzzle>], boulders: Vec<Boulder>) -> Pushing {
        let filled: HashSet<(*const Puzzle, Square)> = boulders
            .iter()
            .filter(|one| one.dropped())
            .map(|one| id(&one.puzzle, one.square))
            .collect();
        Pushing {
            puzzles: puzzles.to_vec(),
            standing: boulders.into_iter().filter(|one| !one.dropped()).collect(),
            holes: puzzles
                .iter()
                .flat_map(|puzzle| {
                    let holes = puzzle.squares_of(HOLE_SQUARE).into_iter();
                    holes.map(move |square| (puzzle.clone(), square))
                })
                .filter(|(puzzle, square)| !filled.contains(&id(puzzle, *square)))
                .collect(),
        }
    }

    /// Where a boulder's or an open hole's solid box stands.
    pub fn bodies(&self) -> Vec<Point> {
        let standing = self.standing.iter().map(|one| (one.place.0, one.place.2));
        let holes = self
            .holes
            .iter()
            .map(|(puzzle, square)| puzzle.middle(*square));
        standing.chain(holes).collect()
    }

    /// The ways `one` moves when pushed, as the pad walks them, each with whether that push
    /// drops it into a hole (`Interactable.pushes`): where the next square is the puzzle's and no
    /// wall, and no boulder stands in it, and the player can stand behind it, `BEHIND` its face:
    /// `stands` says whether the ground there is open, and no boulder or open hole is.
    ///
    /// The puzzle does not say where the player can stand: a wall square stops a boulder alone.
    /// Mount Lanakila's in Ultra Sun have wall squares behind them that are open ground, and were
    /// "immoveable" where P led the player to push them (us_mount_lanakila_boulder_glitch).
    pub fn pushes(
        &self,
        one: &Boulder,
        turn: i64,
        stands: &dyn Fn(Point) -> Result<bool>,
    ) -> Result<Vec<(&'static str, bool)>> {
        let taken: HashSet<(*const Puzzle, Square)> = self
            .standing
            .iter()
            .map(|other| id(&other.puzzle, other.square))
            .collect();
        let holes: HashSet<(*const Puzzle, Square)> = self
            .holes
            .iter()
            .map(|(puzzle, square)| id(puzzle, *square))
            .collect();
        let (column, row) = one.square;
        let (x, z) = one.puzzle.middle(one.square);
        let back = one.puzzle.side as f64 / 2.0 + BEHIND;
        let mut out: Vec<(&'static str, bool)> = Vec::new();
        for (_way, (dx, dz)) in pathfind::STEPS {
            let (ahead, behind) = ((column + dx, row + dz), (column - dx, row - dz));
            let (to, from) = (id(&one.puzzle, ahead), id(&one.puzzle, behind));
            if matches!(one.puzzle.kind(ahead), None | Some(WALL_SQUARE))
                || taken.contains(&to)
                || taken.contains(&from)
                || holes.contains(&from)
                || !stands((x - dx as f64 * back, z - dz as f64 * back))?
            {
                continue;
            }
            let way = pathfind::towards(turned((0, 0), turn), turned((dx, dz), turn));
            out.push((way, holes.contains(&to)));
        }
        out.sort_by_key(|push| pathfind::STEPS.iter().position(|(way, _by)| *way == push.0));
        Ok(out)
    }

    /// The boulders, the holes and the squares as a way is planned over them, in the field's
    /// cells turned `turn` quarters.
    pub fn boulders(&self, turn: i64) -> Result<Boulders> {
        let cells = |puzzle: &Puzzle, square: Square| -> Result<Vec<Cell>> {
            let cells = puzzle.cells(square, CELL)?;
            Ok(cells.into_iter().map(|cell| turned(cell, turn)).collect())
        };
        let mut holes: HashSet<Cell> = HashSet::new();
        for (puzzle, square) in &self.holes {
            holes.extend(cells(puzzle, *square)?);
        }
        if self.standing.is_empty() {
            return Ok(Boulders {
                holes,
                ..Boulders::default()
            });
        }
        let mut standing: Vec<boulder::Boulder> = Vec::new();
        for one in &self.standing {
            standing.push(cells(&one.puzzle, one.square)?.into_iter().collect());
        }
        let mut floor: HashSet<Cell> = HashSet::new();
        for puzzle in &self.puzzles {
            for square in puzzle.floor() {
                floor.extend(cells(puzzle, square)?);
            }
        }
        Ok(Boulders {
            standing,
            holes,
            floor: Some(floor),
            stride: py::round(self.puzzles[0].side as f64 / CELL)?,
            out: py::ceil(BEHIND / CELL)?,
            moving: self.standing.iter().any(Boulder::moving),
            planned: None,
        })
    }

    /// Each square a boulder can stand in, by its cells turned, with its middle.
    pub fn middles(&self, turn: i64) -> Result<IndexMap<boulder::Boulder, Point>> {
        let mut out = IndexMap::new();
        for puzzle in &self.puzzles {
            for square in puzzle.floor() {
                let cells = puzzle.cells(square, CELL)?;
                let cells = cells.into_iter().map(|cell| turned(cell, turn)).collect();
                out.insert(cells, puzzle.middle(square));
            }
        }
        Ok(out)
    }
}
