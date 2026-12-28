//! Team Rocket's Castle in the Ultra games: four wings of rooms joined by warp panels alone, with
//! floor that does something as the player's middle comes onto it (spike 371, from Ultra Sun's
//! scripts, Ultra Moon's to the byte; docs/findings/sun-field.md, "Team Rocket's Castle").
//!
//! What the floor does is in the global scripts (`rom.script.SHARED`), as tables in their data:
//!
//! ```text
//! file 4    where each warp panel leads: 8 rows of six cells, a zone, a panel's number, the zone
//!           it leads to, the panel there or -1 and else the x and z it puts the player at; then
//!           33 rows of four, two zones and panels that lead to each other
//! file 505  the memory puzzle, three rooms of four coloured tiles round a monitor: how many tiles
//!           light, each room's four tiles by number, and the order they light in
//! file 512  the Meowth statues, a row each by room: the person's number, the work that says which
//!           way it looks, and its angle while that holds 0 and 1
//! file 49   the spin tiles, a row each by room: the tile's x and z, the tile it carries the
//!           player to by its place in the room's rows, or -1 or a panel's number, and then the x
//!           and z it stops them at. Each run is straight, and a tile run onto carries on as its
//!           own row says.
//! ```
//!
//! A **panel** or a coloured tile, a static model (`WARP_PANELS`, `TILES`), does what it does within
//! `PANEL` of its middle, once until the player has left it, and only while the game has it switched
//! on: the way on from a memory room is off until its puzzle is solved, and the tiles but while their
//! order is being repeated. The field keeps them in a list of its own (`LIST`), the same in every
//! zone and empty outside the castle:
//!
//! ```text
//! the field +0xdc -> the list    +0x18 its entries, +0x1c how many
//! an entry  0x28 long: +0x00 u8 whether it is used, +0x04 u8 whether it is on, +0x20 u32 the
//!           panel's number, its model's record's
//! ```
//!
//! A **spin tile** (`SPIN_STEPS`) and a statue's **sight** are story steps, boxes on the floor. A
//! statue has a step for each way it looks, armed by its work (`zones.Record.armed`); one walked into
//! throws the player back to where they came into the room, and every statue there back round.
//!
//! Bound by:
//! - ADR-0024: a panel that leads within its room and a spin tile are moves of P's way; any other
//!   floor that does something is kept off.
//! - ADR-0017: which statue to turn next is an Extra, off unless asked for (`StatueRoom`).

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::binary::u32;
use crate::core::pathfind;
use crate::core::rom::{Rom, unpacked};
use crate::games::common::garc::garc_files;
use crate::games::common::pawn;
use crate::games::sm::field::lattice::{dist, more};
use crate::games::sm::field::walls::Point;
use crate::games::sm::field::zones::{Area, Shape};
use crate::games::sm::rom::script::SHARED;
use crate::py::{self, Error, Kind, PySet, Result};

/// The story steps on the spin tiles, by their numbers, the global script's cases too: stepped
/// onto, one carries the player tile to tile to where the last one stops.
pub const SPIN_STEPS: Range<i64> = 5860..5899;
pub const SPINS_FILE: usize = 49;
/// The spin tiles' rooms, each with where its table starts and how many tiles it has, their
/// steps' numbers running on from room to room.
pub const SPIN_ROOMS: [(i64, usize, usize); 3] =
    [(0x171, 34, 10), (0x172, 95, 11), (0x173, 168, 18)];
/// A `frozenset` only tested.
pub const WARP_PANELS: [i64; 2] = [0x13A, 0x13B];
/// The memory puzzle's tiles, one of each a room, with the colour each lights in.
pub const TILES: [(i64, &str); 4] = [
    (0x135, "red"),
    (0x136, "blue"),
    (0x137, "green"),
    (0x138, "yellow"),
];
/// The model of a Meowth statue, on a person's record.
pub const STATUE: i64 = 0x172;
pub const PANEL: f64 = 80.0;

pub const LIST: i64 = 0xDC;
pub const ENTRIES: i64 = 0x18;
pub const COUNT: i64 = 0x1C;
pub const ENTRY: i64 = 0x28;
pub const USED: i64 = 0x00;
pub const ON: i64 = 0x04;
pub const NUMBER: i64 = 0x20;
/// Entries the game's list has room for.
pub const MOST: i64 = 0x18;

pub const WARPS_FILE: usize = 4;
pub const MEMORY_FILE: usize = 505;
pub const STATUES_FILE: usize = 512;
/// Where the warps' tables start in their file's data, in cells, and how many rows each has.
pub const ONE_WAY: usize = 151;
pub const ONE_WAYS: usize = 8;
pub const TWO_WAY: usize = 199;
pub const TWO_WAYS: usize = 33;
pub const LENGTHS: usize = 96;
pub const ROOM_TILES: usize = 105;
/// Each memory room's table of orders. The scripts step through one three cells an order, however
/// many tiles it lights, so two orders share cells: the second of the first room's is 2, 2, 0, 3.
pub const ORDERS: [usize; 3] = [117, 129, 147];
pub const STEP: usize = 3;
pub const MEMORY_ZONES: [i64; 3] = [0x156, 0x157, 0x158];
/// The scripts of the memory rooms' monitors, one each: A at one shows an order.
pub const MONITORS: Range<i64> = 0x9985..0x9988;
/// The work that holds which order a memory room last lit, set as its last tile goes out.
pub const ORDER_WORK: i64 = 0x4001;
/// The statues' rooms, each with where its table starts and how many statues it has.
pub const STATUE_ROOMS: [(i64, usize, usize); 3] =
    [(0x177, 157, 2), (0x178, 165, 4), (0x179, 181, 5)];
/// The way of the world each angle of a statue's is, as its sight's box lies from it.
pub const LOOKS: [(i64, &str); 4] = [
    (0, pathfind::SOUTH),
    (90, pathfind::EAST),
    (180, pathfind::NORTH),
    (270, pathfind::WEST),
];

/// The colour a memory room's tile lights in, by its model: `TILES.get(code)`.
pub fn tile(code: i64) -> Option<&'static str> {
    TILES
        .iter()
        .find(|&&(known, _colour)| known == code)
        .map(|&(_known, colour)| colour)
}

/// A patch of floor that does something as the player's middle comes onto it, in world units:
/// a box `wide` and `deep` each way from its middle, or where `round` all within `wide`: a spin
/// tile (`pushes`), a panel or a coloured tile (`round`), and else a statue's sight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pad {
    pub x: f64,
    pub z: f64,
    pub wide: f64,
    pub deep: f64,
    pub round: bool,
    /// Where it puts the player: a warp panel that leads within its own zone, or a spin tile.
    pub lands: Option<Point>,
    /// Whether it is a spin tile, which carries the player over the floor.
    pub pushes: bool,
    /// Whether it is a panel out of the room whose panel there leads back to it.
    pub back: bool,
}

impl Pad {
    /// `Pad(x, z, wide, deep)`: the rest False and None, as Python's default to.
    pub fn new(x: f64, z: f64, wide: f64, deep: f64) -> Pad {
        Pad {
            x,
            z,
            wide,
            deep,
            round: false,
            lands: None,
            pushes: false,
            back: false,
        }
    }

    /// A story step's box. Python's `lands` and `pushes` default to None and False.
    pub fn of(shape: &Shape, lands: Option<Point>, pushes: bool) -> Pad {
        Pad {
            lands,
            pushes,
            ..Pad::new(
                (shape.west + shape.east) / 2.0,
                (shape.north + shape.south) / 2.0,
                (shape.east - shape.west) / 2.0,
                (shape.south - shape.north) / 2.0,
            )
        }
    }

    /// How far a point is outside it, along the axis it is furthest by for a box; on it, how
    /// far inside as a number below 0.
    pub fn off(&self, point: Point) -> f64 {
        let (dx, dz) = ((point.0 - self.x).abs(), (point.1 - self.z).abs());
        if self.round {
            py::hypot(dx, dz) - self.wide
        } else {
            more(dx - self.wide, dz - self.deep)
        }
    }

    /// Whether a point is on it, or within `spare` of it. Python's `spare` defaults to 0.0.
    pub fn holds(&self, point: Point, spare: f64) -> bool {
        self.off(point) <= spare
    }
}

/// A spin tile: the way of the world its arrow points, and where the player is let go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spin {
    pub way: &'static str,
    pub lands: Point,
}

/// The castle's tables. Empty for Sun and Moon, which have no such place.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Castle {
    /// Each warp panel, by its zone and number, with the zone it leads to and the panel there,
    /// None where it puts the player at a place of its own.
    pub warps: IndexMap<(i64, i64), (i64, Option<i64>)>,
    /// Each memory room's zone, with the orders its tiles light in, by their numbers.
    pub orders: IndexMap<i64, Vec<Vec<i64>>>,
    /// Each statue, by its zone and its person's number, with its work and the ways of the world
    /// it looks while that holds 0 and 1.
    #[allow(clippy::type_complexity)]
    pub statues: IndexMap<(i64, i64), (i64, (&'static str, &'static str))>,
    /// Each spin tile, by its story step's number.
    pub spins: IndexMap<i64, Spin>,
}

impl Castle {
    /// The castle's tables out of the global scripts of an Ultra game. A RomError where they are
    /// not where they were measured, a panel's number none a panel has or a room's zone another.
    pub fn load(rom: &Rom) -> Result<Castle> {
        let files = garc_files(&rom.read(SHARED)?)?;
        if files.len() <= STATUES_FILE {
            return Err(Error::new(
                Kind::RomError,
                format!("{SHARED} has too few files for the castle's"),
            ));
        }
        let cells = data_of(&files[WARPS_FILE])?;
        let mut warps: IndexMap<(i64, i64), (i64, Option<i64>)> = IndexMap::new();
        for row in rows(&cells, ONE_WAY, ONE_WAYS, 6)? {
            let (zone, panel, to, other) = (row[0], row[1], row[2], row[3]);
            warps.insert((zone, panel), (to, (other >= 0).then_some(other)));
        }
        for row in rows(&cells, TWO_WAY, TWO_WAYS, 4)? {
            let (zone, panel, to, other) = (row[0], row[1], row[2], row[3]);
            warps.insert((zone, panel), (to, Some(other)));
            warps.insert((to, other), (zone, Some(panel)));
        }
        if !warps
            .keys()
            .all(|&(_zone, panel)| 600 < panel && panel < 700)
        {
            return Err(Error::new(
                Kind::RomError,
                format!("{SHARED} file {WARPS_FILE} has no table of the castle's panels"),
            ));
        }
        let cells = data_of(&files[MEMORY_FILE])?;
        let mut orders: IndexMap<i64, Vec<Vec<i64>>> = IndexMap::new();
        for (room, (zone, start)) in MEMORY_ZONES.into_iter().zip(ORDERS).enumerate() {
            let tiles = rows(&cells, ROOM_TILES + 4 * room, 1, 4)?[0];
            let lights = cells
                .get(LENGTHS + room)
                .ok_or_else(|| Error::index("tuple index out of range"))?;
            let mut lit: Vec<Vec<i64>> = Vec::new();
            for order in 0..3 {
                let first = (start + STEP * order) as i64;
                lit.push(
                    py::slice(&cells, first, first + lights)
                        .iter()
                        .map(|&one| {
                            (tiles.get(one as usize).copied())
                                .ok_or_else(|| Error::index("tuple index out of range"))
                        })
                        .collect::<Result<_>>()?,
                );
            }
            orders.insert(zone, lit);
        }
        let cells = data_of(&files[STATUES_FILE])?;
        let mut statues = IndexMap::new();
        for (zone, start, count) in STATUE_ROOMS {
            for row in rows(&cells, start, count, 4)? {
                let (person, work, first, second) = (row[0], row[1], row[2], row[3]);
                statues.insert((zone, person), (work, (look(first)?, look(second)?)));
            }
        }
        let cells = data_of(&files[SPINS_FILE])?;
        let mut spins: Vec<Spin> = Vec::new();
        for (zone, start, count) in SPIN_ROOMS {
            let rows = rows(&cells, start, count, 5)?;
            for row in 0..count {
                spins.push(spin(&rows, row, zone)?);
            }
        }
        Ok(Castle {
            warps,
            orders,
            statues,
            spins: SPIN_STEPS.zip(spins).collect(),
        })
    }

    /// Whether the zone is one of the castle's rooms past its hall.
    pub fn holds(&self, zone: i64) -> bool {
        self.warps.keys().any(|&(room, _panel)| zone == room)
    }

    /// The panel of the same zone a panel leads to, or None for one that leads out of it.
    pub fn lands(&self, zone: i64, panel: i64) -> Option<i64> {
        let &(to, other) = self.warps.get(&(zone, panel))?;
        if to == zone { other } else { None }
    }

    /// Whether a panel leads out of its zone to one that leads back to it.
    pub fn back(&self, zone: i64, panel: i64) -> bool {
        match self.warps.get(&(zone, panel)) {
            Some(&(to, Some(other))) if to != zone => {
                self.warps.get(&(to, other)) == Some(&(zone, Some(panel)))
            }
            _ => false,
        }
    }

    /// The room of statues a zone is, in its area, each by its place among `Area.people`'s; None
    /// for a zone with none.
    pub fn room(
        &self,
        zone: i64,
        area: &Area,
        panels: &[Point],
        at: Point,
        clear: &dyn Fn(Point) -> Result<bool>,
    ) -> Result<Option<StatueRoom>> {
        let mut statues: Vec<(Point, (&'static str, &'static str))> = Vec::new();
        // Each statue's work, in order, with its place among them.
        let mut order: IndexMap<i64, i64> = IndexMap::new();
        for one in area.people.iter().flatten() {
            if one.zone.is_some_and(|home| home != zone) {
                continue;
            }
            if let Some(&(work, looks)) = self.statues.get(&(zone, one.number)) {
                order.insert(work, statues.len() as i64);
                statues.push(((one.x, one.z), looks));
            }
        }
        if statues.is_empty() {
            return Ok(None);
        }
        let mut sights: IndexMap<(i64, i64), Pad> = IndexMap::new();
        for step in area.steps.iter().flatten() {
            if let (Some(shape), Some((work, value))) = (&step.shape, step.armed)
                && let Some(&at) = order.get(&work)
            {
                sights.insert((at, value), Pad::of(shape, None, false));
            }
        }
        let works = order.into_keys().collect();
        StatueRoom::new(statues, works, sights, panels, clear, at).map(Some)
    }

    /// The way of the world the statue on a person's record looks while its work holds `work`,
    /// and the way its button turns it to, or None for no statue. The game draws both, as arrows
    /// on its base.
    pub fn looks(
        &self,
        zone: i64,
        person: i64,
        work: Option<i64>,
    ) -> Option<(&'static str, &'static str)> {
        let &(_work, (first, second)) = self.statues.get(&(zone, person))?;
        match work {
            Some(0) => Some((first, second)),
            Some(1) => Some((second, first)),
            _ => None,
        }
    }
}

/// World units between the places a statue room's floor is looked at, `StatueRoom`'s nodes.
pub const GRID: f64 = 25.0;
/// World units more than they need that a turn's way keeps off a statue and a sight, so that it is
/// no narrower than P's own steps: past a statue of the last room is a gap 11 wide that P finds
/// from some places of the same floor and not from others.
pub const SLACK: f64 = GRID / 2.0;
/// World units P keeps off a sight at the least (`lattice.CLOSE`).
pub const KEPT: f64 = 10.0;
/// World units from a statue's middle, behind it, its button is pressed from at the furthest.
pub const BEHIND: f64 = 135.0;
/// World units from an item ball's middle to the furthest node a way to it is found from.
pub const TAKEN: f64 = 117.0;

/// A place of a statue room's floor, in steps of `GRID`.
pub type Node = (i64, i64);

fn at(node: Node) -> Point {
    (node.0 as f64 * GRID, node.1 as f64 * GRID)
}

fn round((i, j): Node) -> [Node; 4] {
    [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]
}

/// What a state of `StatueRoom.step`'s search is: the way each statue looks, the part of the floor
/// the player is on, and the balls left, each by its place among those asked for.
type State = (Vec<i64>, Node, BTreeSet<usize>);
/// What `StatueRoom.step` was asked: Python's tuple, its floats by their bits and its `frozenset`
/// of balls in order.
type Asked = (Vec<i64>, Node, Vec<(u64, u64)>, (u64, u64));

/// A room of Meowth statues, and what to do next in it (`step`): which statue to turn, which
/// item ball to take, or the panel out, by trying every order of turns from how it stands now.
///
/// `statues` are each one's middle and the ways of the world it looks while its work, of `works`,
/// holds 0 and 1, `sights` the floor each looks over by its place among them and its work, and
/// `clear` whether the player can stand at a point `SLACK` from every body. The floor is looked at
/// once, out from where the player is, and joined up again for each way the statues have been
/// thought to look.
pub struct StatueRoom {
    #[allow(clippy::type_complexity)]
    pub statues: Vec<(Point, (&'static str, &'static str))>,
    pub works: Vec<i64>,
    sights: IndexMap<(i64, i64), Pad>,
    open: PySet<Node>,
    /// The nodes each sight keeps the player off.
    seen: HashMap<(i64, i64), PySet<Node>>,
    joined: RefCell<HashMap<Vec<i64>, Rc<IndexMap<Node, Node>>>>,
    told: RefCell<HashMap<Asked, Option<Point>>>,
}

impl StatueRoom {
    #[allow(clippy::type_complexity)]
    pub fn new(
        statues: Vec<(Point, (&'static str, &'static str))>,
        works: Vec<i64>,
        sights: IndexMap<(i64, i64), Pad>,
        panels: &[Point],
        clear: &dyn Fn(Point) -> Result<bool>,
        stood: Point,
    ) -> Result<StatueRoom> {
        let stands = |node: Node| -> Result<bool> {
            Ok(clear(at(node))? && panels.iter().all(|&one| dist(at(node), one) >= PANEL))
        };

        // The player may stand on a panel, or nearer a statue than `SLACK`.
        let (i, j) = (py::round(stood.0 / GRID)?, py::round(stood.1 / GRID)?);
        let mut near: Vec<Node> = Vec::new();
        for di in -5..6 {
            for dj in -5..6 {
                if stands((i + di, j + dj))? {
                    near.push((i + di, j + dj));
                }
            }
        }
        let mut todo: Vec<Node> = StatueRoom::nearest(near, stood).into_iter().collect();
        let mut open = PySet::of(todo.iter().copied());
        let mut looked = open.copy();
        while let Some(node) = todo.pop() {
            for node in round(node) {
                if !looked.contains(node) {
                    looked.add(node);
                    if stands(node)? {
                        open.add(node);
                        todo.push(node);
                    }
                }
            }
        }
        let seen = sights
            .iter()
            .map(|(&one, pad)| {
                let held = looked
                    .iter()
                    .filter(|&node| pad.holds(at(node), KEPT + SLACK));
                (one, PySet::of(held))
            })
            .collect();
        Ok(StatueRoom {
            statues,
            works,
            sights,
            open,
            seen,
            joined: RefCell::default(),
            told: RefCell::default(),
        })
    }

    /// The node nearest a place, None of none, where Python's `min` raises.
    pub fn nearest(nodes: impl IntoIterator<Item = Node>, to: Point) -> Option<Node> {
        nodes.into_iter().reduce(|least, node| {
            if dist(at(node), to) < dist(at(least), to) {
                node
            } else {
                least
            }
        })
    }

    /// The nodes the sight of a statue looking so keeps the player off: `_seen[one]`.
    fn seen(&self, one: (i64, i64)) -> Result<&PySet<Node>> {
        self.seen
            .get(&one)
            .ok_or_else(|| Error::key(format!("({}, {})", one.0, one.1)))
    }

    /// Each node the player can stand on while the statues look so, with the one that stands
    /// for every node it is walked to from.
    pub fn floor(&self, looks: &[i64]) -> Result<Rc<IndexMap<Node, Node>>> {
        if let Some(joined) = self.joined.borrow().get(looks) {
            return Ok(joined.clone());
        }
        let mut free: Option<PySet<Node>> = None;
        for one in (0..).zip(looks.iter().copied()) {
            let seen = self.seen(one)?;
            match &mut free {
                None => free = Some(self.open.difference(seen)),
                Some(free) => free.difference_update(seen),
            }
        }
        let free = free.unwrap_or_else(|| self.open.copy());
        let mut joined: IndexMap<Node, Node> = IndexMap::new();
        for start in free.iter() {
            if joined.contains_key(&start) {
                continue;
            }
            joined.insert(start, start);
            let mut todo = vec![start];
            while let Some(node) = todo.pop() {
                for node in round(node) {
                    if free.contains(node) && !joined.contains_key(&node) {
                        joined.insert(node, start);
                        todo.push(node);
                    }
                }
            }
        }
        let joined = Rc::new(joined);
        self.joined
            .borrow_mut()
            .insert(looks.to_vec(), joined.clone());
        Ok(joined)
    }

    /// The nodes a statue's button is pressed from while its work holds `look`.
    pub fn behind(&self, statue: usize, look: i64) -> Result<Vec<Node>> {
        let ((x, z), ways) = self.statues[statue];
        let (dx, dz) = pathfind::step_of(if look == 0 { ways.0 } else { ways.1 })?;
        let (dx, dz) = (dx as f64, dz as f64);
        Ok(self
            .open
            .iter()
            .filter(|&node| {
                let (px, pz) = at(node);
                let ahead = (x - px) * dx + (z - pz) * dz;
                0.0 < ahead
                    && ahead <= BEHIND
                    && ((x - px) * dz).abs() + ((z - pz) * dx).abs() <= GRID
            })
            .collect())
    }

    /// The nearest statue whose sight the player can walk into, for a room turned so that no way
    /// on is left (`step`): seen, they are put back where they came in, and every statue back
    /// round. Only a gap narrower than `SLACK` leads to one.
    pub fn seen_by(&self, looks: &[i64], stood: Point) -> Result<Option<Point>> {
        let floor = self.floor(looks)?;
        let here = StatueRoom::nearest(floor.keys().copied(), stood).map(|near| floor[&near]);
        let mut least: Option<Point> = None;
        for (statue, &look) in looks.iter().enumerate() {
            let walked = self.seen((statue as i64, look))?.iter().any(|node| {
                round(node)
                    .iter()
                    .any(|near| floor.get(near).copied() == here)
            });
            let place = self.statues[statue].0;
            if walked && least.is_none_or(|least| dist(place, stood) < dist(least, stood)) {
                least = Some(place);
            }
        }
        Ok(least)
    }

    /// Where the next thing to do is, for a player at `stood` with the statues' works holding
    /// `looks`: the fewest turns that let them take every one of `balls` still lying there and
    /// then walk onto the panel at `out`; or onto it alone where no order of turns gets both.
    /// None where none gets to it. No panel is walked onto while a statue looks across its middle:
    /// its rim is reached before the sight, and the player is seen all the same.
    pub fn step(
        &self,
        looks: &[i64],
        stood: Point,
        balls: &[Point],
        out: Point,
    ) -> Result<Option<Point>> {
        let floor = self.floor(looks)?;
        let Some(near) = StatueRoom::nearest(floor.keys().copied(), stood) else {
            return Ok(None);
        };
        // Python's `frozenset(balls)`, in order, so the least is the first.
        let mut lying = balls.to_vec();
        lying.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        lying.dedup();
        let bits = |point: Point| (point.0.to_bits(), point.1.to_bits());
        let asked = (
            looks.to_vec(),
            floor[&near],
            lying.iter().copied().map(bits).collect(),
            bits(out),
        );
        if let Some(&told) = self.told.borrow().get(&asked) {
            return Ok(told);
        }
        let told = self.stepped(looks, floor[&near], &lying, out)?;
        self.told.borrow_mut().insert(asked, told);
        Ok(told)
    }

    /// Python's `_step`.
    fn stepped(
        &self,
        looks: &[i64],
        here: Node,
        balls: &[Point],
        out: Point,
    ) -> Result<Option<Point>> {
        let by: Vec<Vec<Node>> = balls
            .iter()
            .map(|&ball| {
                self.open
                    .iter()
                    .filter(|&node| dist(at(node), ball) <= TAKEN)
                    .collect()
            })
            .collect();
        let onto: Vec<(Node, Node)> = self
            .open
            .iter()
            .flat_map(|node| round(node).map(|near| (near, node)))
            .filter(|&(near, _node)| !self.open.contains(near) && dist(at(near), out) < PANEL)
            .collect();
        let across: HashSet<(i64, i64)> = self
            .sights
            .iter()
            .filter(|(_one, pad)| pad.holds(out, KEPT + SLACK))
            .map(|(&one, _pad)| one)
            .collect();
        let mut wanted: Vec<BTreeSet<usize>> = vec![(0..balls.len()).collect()];
        if !balls.is_empty() {
            wanted.push(BTreeSet::new());
        }
        for wanted in wanted {
            let start: State = (looks.to_vec(), here, wanted);
            let mut first: HashMap<State, Option<Point>> = HashMap::from([(start.clone(), None)]);
            let mut todo = VecDeque::from([start.clone()]);
            while let Some(state) = todo.pop_front() {
                let (looking, part, left) = &state;
                let part = Some(part);
                let floor = self.floor(looking)?;
                let ready: BTreeSet<usize> = left
                    .iter()
                    .copied()
                    .filter(|&ball| by[ball].iter().any(|node| floor.get(node) == part))
                    .collect();
                if let Some(&least) = ready.first()
                    && state == start
                {
                    return Ok(Some(balls[least]));
                }
                let left: BTreeSet<usize> = left.difference(&ready).copied().collect();
                let sights: Vec<(i64, i64)> = (0..).zip(looking.iter().copied()).collect();
                if left.is_empty() && !sights.iter().any(|one| across.contains(one)) {
                    let mut seen: Vec<&PySet<Node>> = Vec::new();
                    for &one in &sights {
                        seen.push(self.seen(one)?);
                    }
                    if onto.iter().any(|(near, node)| {
                        floor.get(node) == part && !seen.iter().any(|seen| seen.contains(*near))
                    }) {
                        return Ok(if state == start {
                            Some(out)
                        } else {
                            first[&state]
                        });
                    }
                }
                for (statue, &look) in looking.iter().enumerate() {
                    let mut stood = self.behind(statue, look)?;
                    stood.retain(|node| floor.get(node) == part);
                    if stood.is_empty() {
                        continue;
                    }
                    let mut turned = looking.clone();
                    turned[statue] = 1 - look;
                    let after = self.floor(&turned)?;
                    // Python's set of them, in whose order nothing but the queue of states turned
                    // by one statue is, each with the same first turn.
                    for node in stood {
                        let Some(&to) = after.get(&node) else {
                            continue;
                        };
                        let new: State = (turned.clone(), to, left.clone());
                        if !first.contains_key(&new) {
                            let turn = first[&state].or(Some(self.statues[statue].0));
                            first.insert(new.clone(), turn);
                            todo.push_back(new);
                        }
                    }
                }
            }
        }
        Ok(None)
    }
}

/// `LOOKS[angle]`.
fn look(angle: i64) -> Result<&'static str> {
    LOOKS
        .iter()
        .find(|&&(known, _way)| known == angle)
        .map(|&(_known, way)| way)
        .ok_or_else(|| Error::key(angle.to_string()))
}

/// The spin tile of a room's `row`, followed to where it lets the player go. A RomError where
/// a run is not straight, or none ends.
pub(crate) fn spin(rows: &[&[i64]], row: usize, zone: i64) -> Result<Spin> {
    let (mut way, mut row) = ("", row);
    for _run in rows {
        let cells = rows[row];
        let to = usize::try_from(cells[2]).ok().filter(|&to| to < rows.len());
        let from = place(cells[0], cells[1]);
        let lands = match to {
            None => place(cells[3], cells[4]),
            Some(to) => place(rows[to][0], rows[to][1]),
        };
        let ran = pathfind::towards(
            (py::int(from.0)?, py::int(from.1)?),
            (py::int(lands.0)?, py::int(lands.1)?),
        );
        if ran.is_empty() {
            break;
        }
        if way.is_empty() {
            way = ran;
        }
        match to {
            None => return Ok(Spin { way, lands }),
            Some(to) => row = to,
        }
    }
    Err(Error::new(
        Kind::RomError,
        format!("{SHARED} file {SPINS_FILE} has no table of zone {zone:#x}'s spin tiles"),
    ))
}

/// A script's two floats, as its data holds them.
fn place(x: i64, z: i64) -> Point {
    (
        f64::from(f32::from_bits(x as u32)),
        f64::from(f32::from_bits(z as u32)),
    )
}

/// Every panel of the list's entries by its number, with whether it is on.
pub fn switched(data: &[u8]) -> Result<IndexMap<i64, bool>> {
    let mut out = IndexMap::new();
    for entry in data.as_chunks::<{ ENTRY as usize }>().0 {
        if entry[USED as usize] != 0 {
            out.insert(u32(entry, NUMBER)?, entry[ON as usize] != 0);
        }
    }
    Ok(out)
}

/// A table's rows of `size` cells; one cut short a ValueError here, where Python's raises it as
/// the row is unpacked.
fn rows(cells: &[i64], start: usize, count: usize, size: usize) -> Result<Vec<&[i64]>> {
    (0..count)
        .map(|row| {
            cells
                .get(start + size * row..start + size * (row + 1))
                .ok_or_else(|| Error::value("not enough values to unpack"))
        })
        .collect()
}

fn data_of(blob: &[u8]) -> Result<Vec<i64>> {
    match pawn::read(&unpacked(blob)?) {
        None => Err(Error::new(
            Kind::RomError,
            "a global script is no Pawn program",
        )),
        Some(program) => Ok(program.data),
    }
}
