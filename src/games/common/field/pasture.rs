//! A pasture: open ground a Pokémon is ridden over that jumps its ledges, as Y's Route 12's
//! Skiddo does (spike 332). Unlike the ground only a ride crosses (`ride`), a pasture is walked on
//! foot too: what the ride adds is its ledges, jumped either way, up as well as down, the body's
//! width and the ledge in one. A traversal (`traversal`): its state is whether the player is on
//! foot, riding and which way the Pokémon faces, or on foot by the Pokémon they got off.
//!
//! Bound by:
//! - ADR-0006: nothing here names a game's kinds; `gen6.field.landform.Pastures` carries them.
//!
//! Python's states are `ON_FOOT`, `(RIDE, way)` and `(OFF, cell)`; here each is three numbers,
//! the first which (`ON_FOOT`, `RIDE`, `OFF`), then the way's place in `pathfind::STEPS` past 0
//! for "", or the cell (`State`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::SyncRefCell;
use crate::core::pathfind::{self, Cell, Leg, STEPS, State, Step};
use crate::games::common::field::ground::Ground;
use crate::games::common::field::ride::{DISMOUNT, body_of};
use crate::games::common::field::traversal::{Name, Traversal};
use crate::py::{Error, Result};

/// On foot, having got off on the way or not. One state for both: a second, kept apart so that
/// the Pokémon ridden away was not got on again where it first stood, walked the whole map over
/// again, 68 s for Route 12's 32 ways where one takes 26. No cheapest way gets on there twice: the
/// second time it would be riding in the cell it rode from the first.
pub const ON_FOOT: i64 = 0;
/// The states that are a pair: `RIDE` riding, the Pokémon facing a way, "" where that is not
/// known, as before the first step; `OFF` on foot on the pasture, the Pokémon standing where it
/// was got off, its own cell given.
pub const RIDE: i64 = 1;
pub const OFF: i64 = 2;

/// Where B puts the player, from their own cell, by the way a ridden Pokémon of 2 by 2 faces:
/// beside its rear, west of it facing north or south and south of it facing east or west (spike
/// 332, eight times on Route 12).
pub const LANDS: [(&str, Cell); 4] = [
    (pathfind::NORTH, (-1, 1)),
    (pathfind::SOUTH, (-1, 0)),
    (pathfind::WEST, (1, 2)),
    (pathfind::EAST, (0, 2)),
];
const BACK: [(&str, &str); 4] = [
    (pathfind::NORTH, pathfind::SOUTH),
    (pathfind::SOUTH, pathfind::NORTH),
    (pathfind::EAST, pathfind::WEST),
    (pathfind::WEST, pathfind::EAST),
];
/// Further from the way off a pasture than any cell that has one.
const FAR: i64 = 1 << 30;

/// Where B may put a player getting off on a pasture of `cells` (`Ground.dismounts`): the
/// plain ground beside it, each cell that is none of its own and that `shut` does not say is
/// closed, at 0, and each of its own within `reach` steps of that over the pasture, with how
/// many. Only there is the way on on foot; and got off, a way walks nearer the plain ground at
/// every step, as a search that walked anywhere round the Pokémon left behind asked 1.2
/// million steps for 30 ways on Route 12, more than walking them took.
pub fn dismounts(
    cells: &HashSet<Cell>,
    shut: &dyn Fn(Cell) -> Result<bool>,
    reach: i64,
) -> Result<HashMap<Cell, i64>> {
    let mut edge: HashSet<Cell> = HashSet::new();
    for &(x, z) in cells {
        for (_way, (dx, dz)) in STEPS {
            let near = (x + dx, z + dz);
            if !cells.contains(&near) {
                edge.insert(near);
            }
        }
    }
    let mut open: HashSet<Cell> = HashSet::new();
    for cell in edge {
        if !shut(cell)? {
            open.insert(cell);
        }
    }
    let mut edge = open;
    let mut out: HashMap<Cell, i64> = edge.iter().map(|&cell| (cell, 0)).collect();
    for steps in 1..=reach {
        let mut next: HashSet<Cell> = HashSet::new();
        for &(x, z) in &edge {
            for (_way, (dx, dz)) in STEPS {
                let near = (x + dx, z + dz);
                if cells.contains(&near) && !out.contains_key(&near) && !shut(near)? {
                    next.insert(near);
                }
            }
        }
        out.extend(next.iter().map(|&cell| (cell, steps)));
        edge = next;
    }
    Ok(out)
}

/// A state, Python's `ON_FOOT`, `(RIDE, way)` or `(OFF, cell)`.
fn state(which: i64, a: i64, b: i64) -> State {
    vec![which, a, b]
}

/// `(RIDE, way)`.
fn riding_to(way: &str) -> State {
    let code = STEPS
        .iter()
        .position(|&(name, _)| name == way)
        .map_or(0, |at| at as i64 + 1);
    state(RIDE, code, 0)
}

/// The way a `(RIDE, way)` state's Pokémon faces, "" where that is not known.
fn facing(state: &[i64]) -> &'static str {
    match state[1] {
        0 => "",
        code => STEPS[(code - 1) as usize].0,
    }
}

fn rides(state: &[i64]) -> bool {
    state[0] == RIDE
}

/// Where B puts the player off a Pokémon facing `facing`, any of the four where that is not
/// known (`LANDS`).
fn lands(facing: &str) -> Result<Vec<Cell>> {
    // shortcut: the way the Pokémon faces as a search starts is not read, so a way that gets
    // off before its first step may say the wrong side; the next press of P starts from where
    // the player landed.
    if facing.is_empty() {
        return Ok(LANDS.iter().map(|&(_way, lands)| lands).collect());
    }
    match LANDS.iter().find(|&&(way, _)| way == facing) {
        Some(&(_way, lands)) => Ok(vec![lands]),
        None => Err(Error::key(format!("'{facing}'"))),
    }
}

/// `items[at]`, as Python indexes a sequence: from the end where `at` is negative.
fn at<T>(items: &[T], at: i64) -> Result<&T> {
    let index = if at < 0 { at + items.len() as i64 } else { at };
    usize::try_from(index)
        .ok()
        .and_then(|index| items.get(index))
        .ok_or_else(|| Error::index("list index out of range"))
}

/// Riding on a ground with a pasture (`Ground.pasture`).
#[derive(Debug)]
pub struct Pasture {
    /// Each cell beside a waiting Pokémon's body, but not beside its own cell, with that cell:
    /// where walking into it from there puts the player (`hops`).
    pub beside: IndexMap<Cell, Vec<Cell>>,
    /// Whether the body fits at each cell asked about, kept for the search.
    fit: SyncRefCell<HashMap<Cell, bool>>,
    /// Whether a ledge is jumped from each cell each way asked about, kept for the search.
    jump: SyncRefCell<HashMap<(Cell, &'static str), bool>>,
}

impl Pasture {
    /// A pasture nobody rides and none waits on is walked as any ground: the search is asked
    /// nothing of it there, every step of a way costing a question otherwise.
    pub fn on(ground: &Ground) -> Option<Arc<dyn Traversal>> {
        if ground.pasture.is_empty() || !(ground.riding || !ground.seats.is_empty()) {
            return None;
        }
        let mut beside: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
        for (&(x, z), &seat) in &ground.seats {
            for (_way, (dx, dz)) in STEPS {
                let near = (x - dx, z - dz);
                if seat != (x, z) && !ground.seats.contains_key(&near) {
                    beside.entry(near).or_default().push(seat);
                }
            }
        }
        Some(Arc::new(Pasture {
            beside,
            fit: SyncRefCell::new(HashMap::new()),
            jump: SyncRefCell::new(HashMap::new()),
        }))
    }

    /// Whether the ridden Pokémon's body fits with the player in `cell`: every cell of it
    /// open and the pasture's. On Route 12 the Skiddo's stepped onto nothing else, 1,930
    /// cells, and stood still held at plain ground beside it (spike 332).
    pub fn fits(&self, ground: &Ground, cell: Cell) -> Result<bool> {
        if let Some(&fit) = self.fit.borrow().get(&cell) {
            return Ok(fit);
        }
        let mut fit = true;
        for near in body_of(cell, ground.body) {
            if !(ground
                .kind(near)?
                .is_some_and(|kind| ground.pasture.contains(&kind))
                && ground.open(near)?)
            {
                fit = false;
                break;
            }
        }
        self.fit.borrow_mut().insert(cell, fit);
        Ok(fit)
    }

    /// Whether the ridden Pokémon at `cell` jumps a ledge `way`: every cell its body would
    /// step onto is a ledge's, running that way or back. On Route 12 the Skiddo jumped a ledge
    /// down and up, west up the one at x 597 that walls in the ball at (583, 522), and stood
    /// still at a ledge with a wall beside it (spike 332).
    pub fn jumps(&self, ground: &Ground, cell: Cell, way: &'static str) -> Result<bool> {
        if let Some(&jump) = self.jump.borrow().get(&(cell, way)) {
            return Ok(jump);
        }
        let Some(&(_, (dx, dz))) = STEPS.iter().find(|&&(name, _)| name == way) else {
            return Err(Error::key(format!("'{way}'")));
        };
        let back = BACK
            .iter()
            .find(|&&(name, _)| name == way)
            .map(|&(_, back)| back)
            .ok_or_else(|| Error::key(format!("'{way}'")))?;
        let body = body_of(cell, ground.body);
        // Python's is a set, its order the hashes'; whether every one is a ledge is the same in
        // any order.
        let mut jump = true;
        for &(x, z) in &body {
            let near = (x + dx, z + dz);
            if body.contains(&near) {
                continue;
            }
            if !(!ground.open(near)? && ground.ledge(near)?.is_some_and(|l| l == way || l == back))
            {
                jump = false;
                break;
            }
        }
        self.jump.borrow_mut().insert((cell, way), jump);
        Ok(jump)
    }
}

impl Traversal for Pasture {
    /// No way ends where the body does not fit (`stops`): a ledge the search jumps as on foot
    /// lands a cell short of where the ride does.
    fn carries(&self) -> bool {
        true
    }

    fn hopper(&self) -> bool {
        true
    }

    fn width(&self) -> usize {
        3
    }

    fn start(&self, ground: &Ground, _cell: Cell, _floor: i64) -> Result<State> {
        Ok(if ground.riding {
            riding_to("")
        } else {
            state(ON_FOOT, 0, 0)
        })
    }

    fn step(
        &self,
        ground: &Ground,
        now: &[i64],
        cell: Cell,
        step: Cell,
        _floor: i64,
    ) -> Result<Option<State>> {
        if now[0] == ON_FOOT {
            let Some(&seat) = ground.seats.get(&step) else {
                return Ok(Some(now.to_vec()));
            };
            // Walked into, one waiting is got on, and the player put in its own cell (`hops`).
            return Ok(if seat == step {
                Some(riding_to(""))
            } else {
                None
            });
        }
        if now[0] == OFF {
            // shortcut: the Pokémon got off is not got on again, and once the way leaves the
            // pasture it is walked through where it was left and round where it first stood;
            // keep it in the state if a way ever needs either.
            if body_of((now[1], now[2]), ground.body).contains(&step)
                || ground.seats.contains_key(&step)
            {
                return Ok(None);
            }
            if !ground
                .kind(step)?
                .is_some_and(|kind| ground.pasture.contains(&kind))
            {
                return Ok(Some(state(ON_FOOT, 0, 0)));
            }
            // shortcut: a thing on the pasture away from its edge is not walked to from where
            // the Pokémon is left, only ridden up to or walked to from further off; let a way
            // walk any cell within some steps of the landing if one is ever missed.
            let off = &ground.dismounts;
            let nearer =
                off.get(&step).copied().unwrap_or(FAR) < off.get(&cell).copied().unwrap_or(FAR);
            return Ok(if nearer { Some(now.to_vec()) } else { None });
        }
        if !self.fits(ground, cell)? {
            return Ok(None);
        }
        let (dx, dz) = (step.0 - cell.0, step.1 - cell.1);
        let way = pathfind::towards(cell, step);
        if dx.abs() + dz.abs() == 1 {
            if self.fits(ground, step)? {
                return Ok(Some(riding_to(way)));
            }
        } else if !way.is_empty() && dx.abs() + dz.abs() == ground.body + 1 {
            return Ok(
                if self.jumps(ground, cell, way)? && self.fits(ground, step)? {
                    Some(riding_to(way))
                } else {
                    None
                },
            );
        }
        // shortcut: facing south, a step west the body fits is ridden, never got off onto;
        // give the search's moves the key pressed if a way ever needs that B.
        let landed =
            ground.dismounts.contains_key(&step) && lands(facing(now))?.contains(&(dx, dz));
        Ok(if landed {
            Some(state(OFF, cell.0, cell.1))
        } else {
            None
        })
    }

    fn stops(
        &self,
        ground: &Ground,
        now: &[i64],
        cell: Cell,
        _floor: i64,
        _ends: &HashSet<Cell>,
    ) -> Result<bool> {
        Ok(!rides(now) || self.fits(ground, cell)?)
    }

    /// On foot beside a Pokémon waiting, its own cell, where walking into it puts the
    /// player; riding, where a jump lands, and where B puts the player (`step` says which are
    /// taken).
    fn hops(&self, ground: &Ground, now: &[i64], cell: Cell, _floor: i64) -> Result<Vec<Cell>> {
        if now[0] == ON_FOOT {
            return Ok(self.beside.get(&cell).cloned().unwrap_or_default());
        }
        if !rides(now) || !self.fits(ground, cell)? {
            return Ok(Vec::new());
        }
        let far = ground.body + 1;
        let mut out: Vec<Cell> = Vec::new();
        for (way, (dx, dz)) in STEPS {
            if self.jumps(ground, cell, way)? {
                out.push((cell.0 + dx * far, cell.1 + dz * far));
            }
        }
        // A landing a step away is asked about as that step is.
        for (dx, dz) in lands(facing(now))? {
            let to = (cell.0 + dx, cell.1 + dz);
            if dx.abs() + dz.abs() > 1 && ground.dismounts.contains_key(&to) {
                out.push(to);
            }
        }
        Ok(out)
    }

    /// Getting on by the Pokémon's name, "Skiddo 1 north", and getting off, "dismount":
    /// ridden on, the way carries no word, a jump being the key held as any step is.
    fn said(
        &self,
        ground: &Ground,
        way: &[Step],
        mine: &[&[i64]],
        name: Name<'_>,
    ) -> Result<IndexMap<i64, String>> {
        let mut out: IndexMap<i64, String> = IndexMap::new();
        for i in 1..way.len() {
            if rides(mine[i]) && !rides(mine[i - 1]) {
                out.insert(i as i64, name(&ground.mounts)?);
            } else if rides(mine[i - 1]) && !rides(mine[i]) {
                out.insert(i as i64, DISMOUNT.to_string());
            }
        }
        Ok(out)
    }

    /// `legs` with getting on said by the step into the Pokémon, not the way to its own
    /// cell; getting off a leg of its own, no step of the player's (`GotOff`); and a jump
    /// counted by its cells, as a ledge jumped on foot is.
    fn legs(
        &self,
        ground: &Ground,
        way: &[Step],
        mine: &[&[i64]],
        legs: Vec<Leg>,
    ) -> Result<Vec<Leg>> {
        let mut out: Vec<Leg> = Vec::new();
        let mut start = 0;
        for leg in legs {
            let span = start + 1..leg.end + 1;
            start = leg.end;
            let (cell, to) = (at(way, leg.end - 1)?.cell, at(way, leg.end)?.cell);
            let mut jumped = 0;
            for i in span {
                let (before, after) = (at(way, i - 1)?.cell, at(way, i)?.cell);
                if rides(at(mine, i - 1)?)
                    && rides(at(mine, i)?)
                    && ground.body + 1 == (after.0 - before.0).abs() + (after.1 - before.1).abs()
                {
                    jumped += 1;
                }
            }
            let (left, arrived) = (rides(at(mine, leg.end - 1)?), rides(at(mine, leg.end)?));
            if left && !arrived {
                // `GotOff(leg.direction, leg.steps, leg.end, leg.how)`.
                out.push(Leg {
                    how: leg.how.clone(),
                    got_off: true,
                    ..Leg::new(leg.direction, leg.steps, leg.end)
                });
            } else if arrived && !left {
                let body = body_of(to, ground.body);
                let direction = STEPS
                    .iter()
                    .find(|&&(_, (dx, dz))| body.contains(&(cell.0 + dx, cell.1 + dz)))
                    .map_or(leg.direction, |&(name, _)| name);
                out.push(Leg { direction, ..leg });
            } else if jumped != 0 {
                out.push(Leg {
                    steps: leg.steps + jumped * ground.body,
                    ..leg
                });
            } else {
                out.push(leg);
            }
        }
        Ok(out)
    }
}
