//! Sun's ways as the pad walks them: a **lattice** of the pad's eight ways at the camera's angle
//! (ADR-0024 as amended 2026-12-08; docs/findings/sun-maps.md).
//!
//! Sun has no cells. Its walls are triangles at any angle, the player a body 37 units round walked
//! by the circle pad, and the cells pa3ds lays over the field are a model of its own: a cell is open
//! by its centre, not by the body, so a search over cells misses passages the player walks and takes
//! some they cannot, and a leg along the map is walked by a key up to 22.5 degrees off it. So a way
//! is searched for over the moves the player makes: from where they stand, a node every half step
//! (`PITCH`) along each of the pad's eight ways at the angle the camera turns them (`KEYS`). A node
//! is kept where a floor lies under it within a step of the last one's (`walls.STEP`), and a move
//! between two where the body, walked along it, comes no nearer a wall standing over that floor than
//! its radius (`RADIUS`), nor nearer another's body than the two together. A turn costs a step. Each
//! leg is a run of moves along one key, said in the game's steps, rounded up: half a step is "1
//! east".
//!
//! On a ride the body is wider, Tauros's 100, and the way is the walker's still, ridden as far as
//! the ride fits beside it and walked from there: "10 northeast, 3 north, dismount, 5 north"
//! (`Search`, its `rider`; spike 340). On water the body is Lapras's, 100 round too (`Walls.on`),
//! and the shore is jumped as a ledge is, by the key toward it: onto the water, Lapras called, only
//! by a way that surfs, with HMs or for a player already on it, and off it, ridden into, by any
//! (`Search`, its `boards`; spike 344).
//!
//! What the player stands in and walks round is still the field's cells (`Ground`): a node in a
//! cell something stands in, a scene spot or a warp's, is not walked to, but a body the field keeps
//! the shape of is walked round by that shape (`Body`), for as long as its cell is in
//! `Ground.standing`: the way to the sightseer in Hau'oli City's boutique goes past his Pyukumuku a
//! body's width off, not a cell round it.
//!
//! Bound by:
//! - ADR-0024: in Sun a way is found over the moves the pad makes, round walls and bodies by the
//!   player's radius, a turn costing a step; a door is ended at before it, faced (`SPOT`), and
//!   reached from anywhere before it within `OPENS`, the way to face it said (`faced`); on a
//!   ride the way is ridden as far as the ride fits and walked from there, "dismount" said where
//!   it is left (`Search`, its `rider`); over water the body is Lapras's, and the shore is jumped,
//!   onto the water only by a way that surfs (`Search`, its `boards`).

use std::cell::{Cell as Slot, RefCell};
use std::cmp::Ordering;
use std::collections::hash_map::Entry::Vacant;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncRefCell;
use crate::core::pathfind::{self, Box, Cell, EIGHTHS, Leg, STEPS, Step, check_stopped};
use crate::games::common::field::boulder::{self, Boulder, Boulders, Standing, pushed_from};
use crate::games::common::field::cross::Hops;
use crate::games::common::field::ground;
use crate::games::common::field::things::TELEPORTER;
use crate::games::sm::field::castle::Pad;
use crate::games::sm::field::navmesh::Ways;
use crate::games::sm::field::walls::{
    BUCKET, Level, PUSHED, Point, RADIUS, STEP, Walls, apart, nearest, segments_apart, to_segment,
    whole_range,
};
use crate::py::{self, Error, Result};

/// World units between two nodes along a key's way: half the game's step.
pub const PITCH: f64 = 25.0;
/// World units a cell of the world: the game's step, which a leg is counted in, and about the
/// width of the player (`reader`'s docstring says why this size).
pub const CELL: f64 = 50.0;
/// What a turn costs, in nodes walked: a step.
pub const TURN: f64 = 2.0;
/// World units nearer than they stand that a player already closer to a wall or a body than
/// their radius may come along the first move: pressed against a counter, they are 37 from it to
/// the float's last digit, and every move off it would be refused.
pub const EDGE: f64 = 0.5;
/// World units on along a key's way a move into a wall must still go, pushed out of it, to be
/// walked (`Walls.push`): a body walked at a slant into a wall goes on along it, as the game pushes
/// it out, and Wela Volcano Park's channel up to an item ball, 80 units across where the body is 74,
/// was walked up from the foot of its slope at 13 of 31 camera angles while every move ended its
/// body's radius off the walls (sun_volcano_park_pathfinding). Within 60 degrees of the wall a move
/// goes on so; past that it all but stops. Nor may the push take the body further from where it was
/// walked from than the move goes, by more than `PUSHED`: the game pushes a body out of a wall, not
/// on past it.
pub const SLID: f64 = PITCH / 2.0;
/// World units nearer a wall than its radius the straight line of a move the walls push may come:
/// the game walks it a frame at a time, pushed out at each, and the line cuts a corner it goes round
/// by up to 4.3 units over a diagonal move.
pub const SLIP: f64 = 5.0;
/// Nodes a search looks at before it gives up: at half a step Route 1 is about 450,000 nodes,
/// and a search that finds nothing would take a minute. Hau'oli City from its boutique's door is
/// 46,000 of them walls alone, and with its fences crossed more than the 60,000 this was: the way to
/// the path to Route 2, 157 steps, was not found.
/// ponytail: a search that finds nothing is cut short here, and says as near as it got; which nodes
/// join, kept for each area, would make none (the roadmap's "step 2.5").
pub const LIMIT: i64 = 150_000;
/// Each of the pad's eight ways, clockwise from up, as a step across the lattice: along the way
/// right walks, then the way down walks.
pub const KEYS: [(i64, i64); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];
/// Nodes either way of the way found over the nodes alone that the search over each node and
/// its key looks at (`Lattice.search`).
pub const NEAR: i64 = 3;
/// Nodes a search looks at between looks at whether it has been given up (`check_stopped`):
/// looking at every node cost 3% over Hau'oli City, at this a fiftieth of a second at most.
pub const STOP_EVERY: i64 = 256;
/// Nodes a search looks at before it asks whether its goals are walled in, and the most those
/// walled in may join (`Lattice.search`): a house's floor is a few hundred cells, four nodes each.
/// ponytail: a goal walled in with more takes the whole search to find so; which nodes join, known
/// beforehand for each area, would say so at once (the roadmap's "a way to a thing nothing
/// reaches").
pub const SEAL: usize = 4_000;
/// Nodes at the most a lattice has looked at, its searches reaching no goal, for the player to
/// stand wedged where its rows go nowhere, and the lattice half a node over to be searched
/// (`Search.aside`). In a Pokémon Center's doorway the player's own rows looked at 16 nodes or
/// fewer, or a pocket of 5,024 by the door, and those half a node over walked out to the goal;
/// over four of the census's tapes every search half a node over that found nothing came after
/// 10,727 or more (2026-12-07). Or the search itself looked at fewer than `SEAL`, and than this,
/// whatever the lattice looked at before it: it ran out of nodes, where one over a wider ground,
/// a doorway's cells walked out of, had looked at 70,881 from a Pokémon Center's door, and every
/// way after it in the listing was found without the rows half a node over
/// (us_pokemon_center_pathfinding_glitch).
/// ponytail: a pocket of `SEAL` nodes or more is still known only by what the lattice has looked
/// at; have `Lattice.search` say that it ran out if one is missed after a wider search.
pub const WEDGED: i64 = 8_000;

thread_local! {
    /// `WEDGED` as this thread has it: a test lowers it, where Python's monkeypatches the
    /// module's constant, and threads side by side keep their own.
    pub(crate) static WEDGED_NOW: Slot<i64> = const { Slot::new(WEDGED) };
    /// `SLID` likewise, which a test raises so that no move slides.
    pub(crate) static SLID_NOW: Slot<f64> = const { Slot::new(SLID) };
}
/// World units a way through what a move clears must save over the way round it to be the way
/// with HMs (`Search.find`): five steps, as the cells' search charges a bush or a rock
/// (`chunk.BOARD`). ponytail: once a way, however many rocks it breaks.
pub const CLEAR: f64 = 5.0 * CELL;
/// The move a crossing makes, pressed A at, in place of a key: to where it puts the player.
pub const CROSS: i64 = KEYS.len() as i64;
/// Added to a search's state on a warp panel the player was put down on rather than walked onto
/// (`Lattice.search`, its `pad`): more than any of `KEYS` and `CROSS`.
pub const STANDS: i64 = 16;
/// What a crossing costs, in nodes walked.
pub const CROSSING: f64 = 2.0;
/// World units outside a goal's cell a node may lie and end a way there (`Search.find`): every
/// point is that near a node, and of a cell beside a wall the body stands in only the last 13 units,
/// which nodes 25 apart miss about half the time: the door of a house in Iki Town, the shelves of
/// the professor's lab and the Meowth in the player's room had none. A goal walked onto, a warp's
/// cell, is reached where the body comes within half a node of touching it (`ONTO`), and walking on
/// goes in. Python's `PITCH * math.sqrt(2) / 2`, multiplied as it does.
pub const REACH: f64 = PITCH * std::f64::consts::SQRT_2 / 2.0;
/// World units outside a goal's cell walked onto, a warp's, a node may lie and end a way there
/// (`REACH`): the stairs of the player's house lie in a well narrower than the body by the walls
/// pa3ds reads, and those of the player's room at the end of a pocket 85 across, in whose middle 11
/// units the body stands, and which neither row of nodes beside it, 25 apart, lay in.
pub const ONTO: f64 = RADIUS + PITCH / 2.0;
/// World units from the place before a door a node may lie and end a way to it (`Search.find`),
/// walked there within an eighth of the way to the door: A opens a door faced, from near it, and
/// walking into it does nothing (spike 337). A node apart, so one is always that near; the place is
/// 60 units off the door's wall, and a node 25 aside of it sees the door 20 degrees off.
pub const SPOT: f64 = PITCH;
/// World units from a door's own place within which a player standing in front of it has reached
/// it, and is told the way to face it (`Search.faced`): A opened a door faced from 124 units out at
/// a slant and from the corner beside it, 52 off (spike 337), so nowhere within this does it fail.
/// A way from further off still ends at the place before it (`SPOT`): at Route 8's Pokémon Center a
/// player within a cell of the door was sent round to that place, "1 south, 1 north, then
/// interact" (route8_pathfinding_glitch).
pub const OPENS: f64 = 90.0;
/// World units off a big boulder's face the player walks behind it, on its middle line, and a way to
/// push it ends (`Search.push`): their place was 275 from its middle all along each push. One begun up
/// to 26 off the line went, and one 50 off did nothing (sun_machamp_shove, spike 351), and a way ends
/// within `SPOT` of the place.
pub const BEHIND: f64 = 125.0;
/// World units a way keeps off floor that does something walked onto (`castle.Pad`), and where no
/// way is found so far off, nearer, but for a spin tile: 10 off one, it caught a player walking the
/// way by its steps, and between two tiles' corners, 14 off both, one put the player walking to the
/// ball of the castle's zone 0x173 back in the room before (us_episode_rr_pathfinding_glitch). Every
/// panel, ball and person of the castle a walk reaches is reached 40 off, but for the way between
/// two statues' sights in its last room of them and one grunt in its largest (spike 371's rooms,
/// both tried).
pub const SPARE: f64 = 40.0;
pub const CLOSE: f64 = 10.0;
/// How far onto such floor a way that is carried by it walks, for the same reason.
pub const DEPTH: f64 = 20.0;
/// World units aside of the walker's way a rider's is looked for (`Search`, its `rider`): room to
/// go round a gap the ride does not fit, six steps. ponytail: a wider way further off than this is
/// not taken, and the ride is left at the gap; search the rider's own way whole if one is missed.
pub const ASIDE: f64 = 6.0 * CELL;
/// Nodes the search for a rider's way looks at before it takes the furthest it got: a way of 300
/// steps has 14,000 within `ASIDE` of it.
pub const RIDDEN: i64 = 20_000;
/// World units a node counts as further from the walker's way where a wall stands between them:
/// the ride is not left there, behind a wall from the way walked on.
pub const WALLED: f64 = 1e6;

/// The cell of the world a point is in.
pub fn cell_of(point: Point) -> Result<Cell> {
    Ok((py::floor(point.0 / CELL)?, py::floor(point.1 / CELL)?))
}

/// The middle of a cell of the world, in world units.
pub fn centre(cell: Cell) -> Point {
    ((cell.0 as f64 + 0.5) * CELL, (cell.1 as f64 + 0.5) * CELL)
}

/// A node of the lattice: steps along the way right walks, then down.
type Node = (i64, i64);
/// A search's state: a node, and over the nodes alone whether a move ending a way there was
/// made, or over each node and its key, that key.
type State = (i64, i64, i64);

/// How a node of a way is walked into: by which of the pad's keys (`KEYS`), -1 at the start, in
/// which leg of the way, from 0, and how far along that leg it lies, in world units; whether
/// it is walked on foot by a player who set out on a ride, having got off it on the way; and
/// whether it is walked behind a big boulder, pushing it.
/// Python's `afoot` and `push` default to False.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub key: i64,
    pub leg: i64,
    pub along: f64,
    pub afoot: bool,
    pub push: bool,
}

impl Move {
    /// `Move(key, leg, along)`.
    pub fn new(key: i64, leg: i64, along: f64) -> Move {
        Move {
            key,
            leg,
            along,
            afoot: false,
            push: false,
        }
    }

    /// The move a step holds (`Step.moved`).
    pub fn of((key, leg, along, afoot, push): pathfind::Moved) -> Move {
        Move {
            key,
            leg,
            along,
            afoot,
            push,
        }
    }
}

/// Something the player walks round by its shape, in world units: a cylinder `radius` round
/// (x, z), or, with `axes`, a box round it, `halves` along each of its two axes on the ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    pub axes: Option<(Point, Point)>,
    pub halves: Point,
}

impl Body {
    /// `Body(x, z, radius)`: a cylinder. Python's `radius` defaults to 0.0.
    pub fn new(x: f64, z: f64, radius: f64) -> Body {
        Body {
            x,
            z,
            radius,
            axes: None,
            halves: (0.0, 0.0),
        }
    }

    /// How far from (x, z) the body reaches, at the most.
    pub fn reach(&self) -> f64 {
        if self.axes.is_none() {
            self.radius
        } else {
            py::hypot(self.halves.0, self.halves.1)
        }
    }

    /// How near the segment from `p` to `q` comes to this body.
    pub fn apart(&self, p: Point, q: Point) -> f64 {
        let Some(((ux, uz), (vx, vz))) = self.axes else {
            return more(0.0, to_segment((self.x, self.z), p, q) - self.radius);
        };
        let (hu, hv) = self.halves;
        let local = |point: Point| -> Point {
            let (dx, dz) = (point.0 - self.x, point.1 - self.z);
            (dx * ux + dz * uz, dx * vx + dz * vz)
        };
        let (a, b) = (local(p), local(q));
        let corners = [(-hu, -hv), (hu, -hv), (hu, hv), (-hu, hv)];
        if [a, b]
            .iter()
            .any(|end| end.0.abs() <= hu && end.1.abs() <= hv)
        {
            return 0.0;
        }
        least((0..4).map(|i| segments_apart(a, b, corners[i], corners[(i + 1) % 4])))
    }
}

/// `Callable[[Point], tuple[Level, ...] | None]`: every floor under a point (`Lattice.under`).
pub type Under = Arc<dyn Fn(Point) -> Result<Option<Vec<Level>>> + Send + Sync>;

/// What a way is searched over from where the player stands, in world units: `start` on the
/// floor `level`, the pad's up walking `up` radians clockwise from north. What it finds of the
/// walls is kept for every search over it: P's searches on one ground are many, and the
/// census's are scores (`Guide.ways`).
pub struct Lattice {
    pub start: Point,
    pub level: Level,
    pub up: f64,
    pub walls: Arc<Walls>,
    /// Every floor under a point, lowest first, open or not (`AreaWalls.under`); None where no
    /// block of the area holds it, where the ground runs on at the floor walked from, as the cells
    /// take it: Hau'oli City's way north to Route 2 crosses 13 cells of the next area's blocks.
    pub under: Under,
    /// Each node looked at, with the floor it is walked on, None where none is near enough the
    /// floor of the node it was first walked to from.
    floors: SyncRefCell<HashMap<Node, Option<Level>>>,
    /// Each move looked at, from a node by a key, with where it was walked from and to and
    /// whether the walls let the body walk it, but off the start or where a crossing puts the
    /// player.
    walled: SyncRefCell<HashMap<State, (Point, Point, bool)>>,
    /// The node each way found ends at, with the floor it ends on: a crossing or a ledge puts
    /// the player on a floor no move walks into (`floor`).
    ends: SyncRefCell<HashMap<Node, Level>>,
    /// Each move into a wall looked at, from a node by a key, with where it was walked from and
    /// where the walls push the body (`Walls.push`), or None.
    pushes: SyncRefCell<HashMap<State, (Point, Option<Point>)>>,
}

/// One entry of a search's frontier, `(f, cost, state)`, popped least first as `heapq` pops its
/// tuples: by `f`, then `cost`, then the state.
struct Entry {
    f: f64,
    cost: f64,
    state: State,
}

impl Entry {
    fn order(&self, other: &Self) -> Ordering {
        self.f
            .partial_cmp(&other.f)
            .unwrap_or(Ordering::Equal)
            .then(
                self.cost
                    .partial_cmp(&other.cost)
                    .unwrap_or(Ordering::Equal),
            )
            .then(self.state.cmp(&other.state))
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.order(other) == Ordering::Equal
    }
}

impl Eq for Entry {}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other.order(self)
    }
}

/// A way over the nodes, each with the key walked into it and where the body stands in it,
/// whether it reaches a goal, and the floor it ends on.
type Walked = (Vec<(Node, i64, Point)>, bool, Level);
/// How near a wall and each body the player stands at a node no move walks into (`Lattice.search`).
type Stood = (f64, Vec<f64>);

/// What one walk of `Lattice.search` has found of its states: in Python the locals its `relax`
/// closes over.
struct Reaching<'a> {
    estimate: &'a dyn Fn(Point) -> f64,
    spent: HashMap<State, f64>,
    /// Each state walked to, with the state before it on its cheapest way there and the key walked
    /// from it, or `CROSS`.
    came: HashMap<State, (State, i64)>,
    /// Where the body stands in each state, by its cheapest way there until it is walked from
    /// (`gone`).
    at: HashMap<State, Point>,
    /// Each state walked from. A cheaper way to one comes to it only where the body stands as it
    /// did: from where else it stood, the moves made from the state already were said from a place
    /// they are not made from, as a crossing pressed in the cell beside, said "1 way-" in Hau'oli
    /// City (sun_battle_and_z_moves).
    gone: HashSet<State>,
    frontier: BinaryHeap<Entry>,
}

impl Reaching<'_> {
    fn relax(&mut self, to: State, price: f64, state: State, way: i64, there: Point) {
        if price < self.spent.get(&to).copied().unwrap_or(f64::INFINITY)
            && (!self.gone.contains(&to) || self.at[&to] == there)
        {
            self.spent.insert(to, price);
            self.came.insert(to, (state, way));
            self.at.insert(to, there);
            self.frontier.push(Entry {
                f: price + (self.estimate)(there) / PITCH,
                cost: price,
                state: to,
            });
        }
    }
}

impl Lattice {
    pub fn new(start: Point, level: Level, up: f64, walls: Arc<Walls>, under: Under) -> Lattice {
        Lattice {
            start,
            level,
            up,
            walls,
            under,
            floors: SyncRefCell::new(HashMap::new()),
            walled: SyncRefCell::new(HashMap::new()),
            ends: SyncRefCell::new(HashMap::new()),
            pushes: SyncRefCell::new(HashMap::new()),
        }
    }

    /// Where a node lies on the lattice: `node` steps of `PITCH` along the way right walks,
    /// then down. Python keeps each it was asked for (`_places`), a move asking for two; here
    /// working one out again costs no more than looking it up.
    pub fn place(&self, node: Node) -> Point {
        let (cos, sin) = (self.up.cos(), self.up.sin());
        let (i, j) = (node.0 as f64, node.1 as f64);
        (
            self.start.0 + PITCH * (i * cos - j * sin),
            self.start.1 + PITCH * (i * sin + j * cos),
        )
    }

    /// Degrees clockwise from north the pad's `key` walks.
    pub fn bearing(&self, key: i64) -> f64 {
        self.up.to_degrees() + (45 * key) as f64
    }

    /// The node nearest a point.
    pub fn node(&self, point: Point) -> Result<Node> {
        let (cos, sin) = (self.up.cos(), self.up.sin());
        let (dx, dz) = (point.0 - self.start.0, point.1 - self.start.1);
        Ok((
            py::round((dx * cos + dz * sin) / PITCH)?,
            py::round((dz * cos - dx * sin) / PITCH)?,
        ))
    }

    /// The way from `start` to a node `goal` says a way may end at, walked into by its key,
    /// each node with how it is walked into, `estimate` the world units left at the least. Only
    /// nodes `walkable` says may be stood on are walked to, round `bodies`; from a node `hops`
    /// gives places a crossing puts the player, with how high, the node nearest each is a move
    /// (`CROSS`), and `jumps` places a ledge drops them, each with the key walking off it, the
    /// node nearest each a move by that key, on the floor there nearest theirs; and `landed`
    /// says whether a point is in a place either puts them. With
    /// `closest`, where none is reached, the way to the node nearest a goal by it, which is
    /// `estimate` or more everywhere; else None. The start is a goal by its place alone. It
    /// gives up after `limit` nodes.
    ///
    /// Two A*s: over the nodes, a turn costing from the key each was walked into by its
    /// cheapest way there, which finds the way or that there is none; then over each node and
    /// the key walked into it, `NEAR` nodes or less from that way, which turns no more than it
    /// must: on its own the first said "8 south, 3 southwest, 2 south" where "3 southwest, 10
    /// south" was as short, and the second, over all Hau'oli City from its boutique, looks at
    /// eight times as many.
    ///
    /// A goal walled in is known for one before long: once the first has looked at `SEAL`
    /// nodes, every node the goals' own, round `ends`, join is looked for, and where they are
    /// `SEAL` or fewer and the start is not among them, it ends (`sealed`). Not with `closest`,
    /// whose way goes as near as the player gets: ended at the start, P said "no path" for 23
    /// things on Route 1 it had led to "1 east, 5 south, 31 east, then can't continue".
    ///
    /// Python's `closest`, `hops`, `ends`, `landed`, `jumps` and `limit` default to None, none,
    /// none, False, none and `LIMIT`; and its `pad` is `search_over`'s.
    #[allow(clippy::too_many_arguments)]
    pub fn search(
        &self,
        bodies: &[Body],
        walkable: &dyn Fn(Point) -> Result<bool>,
        goal: &dyn Fn(Point, i64) -> Result<bool>,
        estimate: &dyn Fn(Point) -> f64,
        closest: Option<&dyn Fn(Point) -> f64>,
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        ends: &[Point],
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
        limit: i64,
    ) -> Result<Option<Vec<(Point, Move)>>> {
        self.search_over(
            bodies, walkable, goal, estimate, closest, hops, ends, landed, jumps, limit, None,
        )
    }

    /// `search` with Python's `pad`, which gives the warp panel a point is on, here by its place
    /// among them: walked onto, it carries the player, and the only moves are `hops`', or where it
    /// has none for a node at the panel's rim, further onto it, and no way ends there; put down on
    /// it they walk on, and `hops`' are not taken, until they have left it. A node on one is a
    /// state of each (`STANDS`): the panel in the middle of the castle's largest room fills the
    /// way between those either side, which is out by it and in again.
    #[allow(clippy::too_many_arguments)]
    pub fn search_over(
        &self,
        bodies: &[Body],
        walkable: &dyn Fn(Point) -> Result<bool>,
        goal: &dyn Fn(Point, i64) -> Result<bool>,
        estimate: &dyn Fn(Point) -> f64,
        closest: Option<&dyn Fn(Point) -> f64>,
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        ends: &[Point],
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
        limit: i64,
        pad: Option<&dyn Fn(Point) -> Option<usize>>,
    ) -> Result<Option<Vec<(Point, Move)>>> {
        let on_pad = |point: Point| pad.and_then(|pad| pad(point));
        // How far each key's move goes, in world units.
        let steps: Vec<Point> = KEYS
            .iter()
            .map(|&key| {
                let at = self.place(key);
                (at.0 - self.start.0, at.1 - self.start.1)
            })
            .collect();
        // How near a wall and each body the player stands at the start and where a crossing
        // puts them, which the first move off may come as near (`keep`).
        let stood: RefCell<HashMap<Node, Stood>> = RefCell::new(HashMap::new());
        // Each body, in every bucket from which a move may come within `radius` of it: a
        // listing's searches walk round a score of people and props, and a move is near one or
        // two.
        let mut nearby: HashMap<(i64, i64), Vec<&Body>> = HashMap::new();
        let radius = self.walls.widest();
        for body in bodies {
            let margin = body.reach() + radius + PITCH * std::f64::consts::SQRT_2;
            for gx in
                py::floor((body.x - margin) / BUCKET)?..py::floor((body.x + margin) / BUCKET)? + 1
            {
                for gz in py::floor((body.z - margin) / BUCKET)?
                    ..py::floor((body.z + margin) / BUCKET)? + 1
                {
                    nearby.entry((gx, gz)).or_default().push(body);
                }
            }
        }
        // Each node looked at, with whether `walkable` lets it be walked to.
        let open: RefCell<HashMap<Node, bool>> = RefCell::new(HashMap::new());
        // Each node looked at, with whether a way may end there by its place alone.
        let placed: RefCell<HashMap<Node, bool>> = RefCell::new(HashMap::new());

        let stand = |node: Node, at: Point, level: Level| -> Result<()> {
            let near = self.walls.on(at, at)?.apart(at, at, level)?;
            let each: Vec<f64> = bodies.iter().map(|body| body.apart(at, at)).collect();
            stood.borrow_mut().insert(node, (near, each));
            Ok(())
        };

        // The floor of `node`, the body at `there` in it, walked to from the floor `was`;
        // None where `walkable` keeps the player out or no floor is within a step of `was`.
        let enter = |node: Node, there: Point, was: Level| -> Result<Option<Level>> {
            let known = open.borrow().get(&node).copied();
            let walked = match known {
                Some(walked) => walked,
                None => {
                    let walked = walkable(there)?;
                    open.borrow_mut().insert(node, walked);
                    walked
                }
            };
            if !walked {
                return Ok(None);
            }
            let known = self.floors.borrow().get(&node).copied();
            let level = match known {
                Some(level) => level,
                None => {
                    let level = floor((self.under)(there)?, was);
                    self.floors.borrow_mut().insert(node, level);
                    level
                }
            };
            Ok(level.filter(|&level| apart(whole_range(level), whole_range(was)) <= STEP as f64))
        };

        // Whether the move from `here` to `there` keeps the body off every other's: no
        // nearer than it stands, `EDGE` less, on the first move off where the player stands or
        // a crossing puts them (`first`). Whose walls it keeps off is asked only with one
        // near: asked of every move, it was a third of the time a search took.
        let beside = |here: Point, there: Point, first: Option<&Stood>| -> Result<bool> {
            if let Some((_near, each)) = first {
                let off = self.walls.on(here, there)?.radius;
                return Ok(bodies
                    .iter()
                    .zip(each)
                    .all(|(body, &stood)| body.apart(here, there) >= keep(Some(stood), off)));
            }
            let bucket = (py::floor(here.0 / BUCKET)?, py::floor(here.1 / BUCKET)?);
            let close: &[&Body] = nearby.get(&bucket).map_or(&[], |close| close.as_slice());
            if close.is_empty() {
                return Ok(true);
            }
            let off = self.walls.on(here, there)?.radius;
            Ok(close.iter().all(|body| body.apart(here, there) >= off))
        };

        // Where the walls push the body walked from (i, j), at `here`, by `way` into them,
        // as the game's do (`Walls.push`): the node it is pushed into, with its floor and the
        // point pushed to, where that is not (i, j) and lies `SLID` or more on along the key's
        // way and no further off than `SLID` says; None where not.
        let slides = |i: i64,
                      j: i64,
                      here: Point,
                      way: usize,
                      was: Level,
                      first: Option<&Stood>|
         -> Result<Option<(Node, Level, Point)>> {
            let (sx, sz) = steps[way];
            let known = self.pushes.borrow().get(&(i, j, way as i64)).copied();
            let pushed = match known {
                Some((from, pushed)) if from == here => pushed,
                _ => {
                    let ahead = (here.0 + sx, here.1 + sz);
                    let pushed = self.walls.on(here, ahead)?.push(ahead, was)?;
                    self.pushes
                        .borrow_mut()
                        .insert((i, j, way as i64), (here, pushed));
                    pushed
                }
            };
            let Some(pushed) = pushed else {
                return Ok(None);
            };
            let step = py::hypot(sx, sz);
            if (pushed.0 - here.0) * sx + (pushed.1 - here.1) * sz < SLID_NOW.with(Slot::get) * step
                || dist(here, pushed) > step + PUSHED
            {
                return Ok(None);
            }
            let node = self.node(pushed)?;
            if node == (i, j) {
                return Ok(None);
            }
            let Some(level) = enter(node, pushed, was)? else {
                return Ok(None);
            };
            let walls = self.walls.on(here, pushed)?;
            let keep = keep(first.map(|first| first.0), walls.radius) - SLIP;
            let both = (was.0.min(level.0), was.1.max(level.1));
            if !walls.clear(here, pushed, both, keep)? {
                return Ok(None);
            }
            Ok(beside(here, pushed, first)?.then_some((node, level, pushed)))
        };

        // The node the move from (i, j), at `here`, by `way` walks to, with its floor, from
        // the floor `was`, and where the body stands in it: the next along the key's way, as far
        // off its place as `here` is off (i, j)'s, or where the walls push a body walked into
        // them (`slides`); None where it is not walked.
        let walks = |i: i64,
                     j: i64,
                     here: Point,
                     way: usize,
                     was: Level|
         -> Result<Option<(Node, Level, Point)>> {
            let node = (i + KEYS[way].0, j + KEYS[way].1);
            let there = if here == self.place((i, j)) {
                self.place(node)
            } else {
                (here.0 + steps[way].0, here.1 + steps[way].1)
            };
            let Some(level) = enter(node, there, was)? else {
                return Ok(None);
            };
            let first = stood.borrow().get(&(i, j)).cloned();
            let first = first.as_ref();
            let walled = if first.is_some() {
                self.clear(here, there, was, level, &[], first)?
            } else {
                let known = self.walled.borrow().get(&(i, j, way as i64)).copied();
                match known {
                    Some((from, to, walled)) if (from, to) == (here, there) => walled,
                    _ => {
                        let walled = self.clear(here, there, was, level, &[], None)?;
                        let mut kept = self.walled.borrow_mut();
                        kept.insert((i, j, way as i64), (here, there, walled));
                        if walled && !stood.borrow().contains_key(&node) {
                            // The same move back, but off the start or where a crossing puts the
                            // player, which one nearer a wall than their radius walks off and not
                            // onto.
                            let back = py::modulo(way as i64 + 4, KEYS.len() as i64);
                            kept.insert((node.0, node.1, back), (there, here, walled));
                        }
                        walled
                    }
                }
            };
            if !walled {
                return slides(i, j, here, way, was, first);
            }
            Ok(beside(here, there, first)?.then_some((node, level, there)))
        };

        // Whether every node the goals' own join is known, `SEAL` or fewer, and no move
        // from one of them comes to the start or where a crossing puts the player: none would
        // then reach them. A goal whose floor is not one alone is not looked at.
        let sealed = || -> Result<bool> {
            let mut seen: IndexMap<Node, Level> = IndexMap::new();
            let mut points: HashMap<Node, Point> = HashMap::new();
            for &end in ends {
                let (ci, cj) = self.node(end)?;
                for di in [-1, 0, 1] {
                    for dj in [-1, 0, 1] {
                        let node = (ci + di, cj + dj);
                        let at = self.place(node);
                        if seen.contains_key(&node) || !goal(at, -1)? {
                            continue;
                        }
                        let floors = (self.under)(at)?;
                        match floors {
                            Some(floors) if floors.len() == 1 => {
                                seen.insert(node, floors[0]);
                                points.insert(node, at);
                            }
                            _ => return Ok(false),
                        }
                    }
                }
            }
            let mut todo: Vec<Node> = seen.keys().copied().collect();
            while let Some((i, j)) = todo.pop() {
                let (was, here) = (seen[&(i, j)], points[&(i, j)]);
                for (way, (di, dj)) in KEYS.iter().enumerate() {
                    let node = (i + di, j + dj);
                    if seen.contains_key(&node) {
                        continue;
                    }
                    if node.0.abs().max(node.1.abs()) <= 1 || landed(self.place(node))? {
                        return Ok(false);
                    }
                    let Some((node, level, there)) = walks(i, j, here, way, was)? else {
                        continue;
                    };
                    if seen.contains_key(&node) {
                        continue;
                    }
                    if node.0.abs().max(node.1.abs()) <= 1 || landed(there)? {
                        return Ok(false);
                    }
                    seen.insert(node, level);
                    points.insert(node, there);
                    if seen.len() > SEAL {
                        return Ok(false);
                    }
                    todo.push(node);
                }
            }
            Ok(!seen.is_empty())
        };

        // The way, each node with the key walked into it and where the body stands in it,
        // whether it reaches a goal, and the floor it ends on: over the nodes, or over each
        // node and that key (`keyed`), only through those `near`; None as `search` says. Where
        // the body stands is each state's own, by its cheapest way there: kept for the node
        // whichever way first came to it, a slide along a wall put a body off the lattice's
        // rows that every later way through the node then stood at, and Hau'oli City's ways
        // came out "4 northwest, 2 west, 3 northwest, 1 west".
        let walk = |keyed: bool, near_way: Option<&HashSet<Node>>| -> Result<Option<Walked>> {
            let into = |node: Node, there: Point, way: i64, on: Option<usize>| -> Result<State> {
                // Over the nodes alone, a move ending a way is a state of its own: kept as the
                // node's, a goal faced from one way and first walked to from another was never
                // found, as the Meowth in the player's room, from its side.
                // `on` is the panel the player already stands on, put down on it.
                let onto = on_pad(there);
                let stands = if onto.is_some() && (way == CROSS || onto == on) {
                    STANDS
                } else {
                    0
                };
                if keyed {
                    return Ok((node.0, node.1, way + stands));
                }
                let known = placed.borrow().get(&node).copied();
                let place = match known {
                    Some(place) => place,
                    None => {
                        let place = goal(there, -1)?;
                        placed.borrow_mut().insert(node, place);
                        place
                    }
                };
                let ends = i64::from(place && goal(there, way)?);
                Ok((node.0, node.1, stands + ends))
            };
            let outside = |node: &Node| near_way.is_some_and(|near_way| !near_way.contains(node));

            let stands = if on_pad(self.start).is_some() {
                STANDS
            } else {
                0
            };
            let start: State = (0, 0, if keyed { -1 } else { 0 } + stands);
            let mut way_to = Reaching {
                estimate,
                spent: HashMap::from([(start, 0.0)]),
                came: HashMap::new(),
                at: HashMap::from([(start, self.start)]),
                gone: HashSet::new(),
                frontier: BinaryHeap::from([Entry {
                    f: estimate(self.start) / PITCH,
                    cost: 0.0,
                    state: start,
                }]),
            };
            // Each node walked to, with the floor it is walked on.
            let mut levels: HashMap<Node, Level> = HashMap::from([((0, 0), self.level)]);
            let mut best = (f64::INFINITY, start);
            let mut looked: i64 = 0;
            let mut found: Option<State> = None;
            while looked < limit {
                let Some(Entry { cost, state, .. }) = way_to.frontier.pop() else {
                    break;
                };
                if cost > way_to.spent.get(&state).copied().unwrap_or(f64::INFINITY) {
                    continue;
                }
                looked += 1;
                way_to.gone.insert(state);
                if looked % STOP_EVERY == 0 {
                    check_stopped()?;
                }
                if looked == SEAL as i64
                    && closest.is_none()
                    && near_way.is_none()
                    && !ends.is_empty()
                    && sealed()?
                {
                    return Ok(None);
                }
                let (i, j, how) = state;
                let key = way_to.came.get(&state).map_or(-1, |came| came.1);
                let here = way_to.at[&state];
                let on = on_pad(here);
                let carried = on.is_some() && how < STANDS - 1;
                if goal(here, key)? && !carried {
                    found = Some(state);
                    break;
                }
                if let Some(closest) = closest
                    && !carried
                    && estimate(here) < best.0
                {
                    let left = closest(here);
                    if left < best.0 {
                        best = (left, state);
                    }
                }
                let was = *levels
                    .get(&(i, j))
                    .ok_or_else(|| Error::key(format!("({i}, {j})")))?;
                let carries = if carried || on.is_none() {
                    hops(here)?
                } else {
                    Vec::new()
                };
                let stands = if carried { None } else { on };
                for &(lands, height) in &carries {
                    let node = self.node(lands)?;
                    let there = self.place(node);
                    if let Vacant(vacant) = levels.entry(node) {
                        if !walkable(there)? || outside(&node) {
                            continue;
                        }
                        // On the floor nearest how high it puts them, however far: Hau'oli City's
                        // gate at (237, 428) puts them 123 above the ground, which they fall to.
                        let put = (py::round(height)?, py::round(height)?);
                        let level = match (self.under)(there)? {
                            None => Some(put),
                            Some(floors) => nearest(&floors, Some(whole_range(put))),
                        };
                        let Some(level) = level else {
                            continue;
                        };
                        vacant.insert(level);
                        if !stood.borrow().contains_key(&node) {
                            stand(node, there, level)?;
                        }
                    }
                    let to = into(node, there, CROSS, stands)?;
                    let price = cost + CROSSING + if key != -1 { TURN } else { 0.0 };
                    way_to.relax(to, price, state, CROSS, there);
                }
                if carried && !carries.is_empty() {
                    continue;
                }
                for (lands, way) in jumps(here)? {
                    let node = self.node(lands)?;
                    let there = self.place(node);
                    if let Vacant(vacant) = levels.entry(node) {
                        if !walkable(there)? || outside(&node) {
                            continue;
                        }
                        let level = match (self.under)(there)? {
                            None => Some(was),
                            Some(floors) => nearest(&floors, Some(whole_range(was))),
                        };
                        let Some(level) = level else {
                            continue;
                        };
                        vacant.insert(level);
                        if !stood.borrow().contains_key(&node) {
                            stand(node, there, level)?;
                        }
                    }
                    let to = into(node, there, way, stands)?;
                    // `math.dist`, which is `hypot` of the differences.
                    let price = cost
                        + py::hypot(here.0 - there.0, here.1 - there.1) / PITCH
                        + if key != -1 && key != way { TURN } else { 0.0 };
                    way_to.relax(to, price, state, way, there);
                }
                for (way, (di, dj)) in KEYS.iter().enumerate() {
                    if outside(&(i + di, j + dj)) {
                        continue;
                    }
                    let Some((node, level, there)) = walks(i, j, here, way, was)? else {
                        continue;
                    };
                    if outside(&node) {
                        continue;
                    }
                    if carried && on_pad(there) != on {
                        continue;
                    }
                    levels.entry(node).or_insert(level);
                    let way = way as i64;
                    let to = into(node, there, way, stands)?;
                    let price =
                        cost + if way % 2 != 0 {
                            std::f64::consts::SQRT_2
                        } else {
                            1.0
                        } + if key != -1 && key != way { TURN } else { 0.0 };
                    way_to.relax(to, price, state, way, there);
                }
            }
            let reached = found.is_some();
            let found = match found {
                Some(found) => found,
                None if closest.is_none() => return Ok(None),
                None => best.1,
            };
            let mut chain = vec![found];
            while let Some(&(before, _way)) = way_to.came.get(&chain[chain.len() - 1]) {
                chain.push(before);
            }
            Ok(Some((
                chain
                    .iter()
                    .rev()
                    .map(|state| {
                        let key = way_to.came.get(state).map_or(-1, |came| came.1);
                        ((state.0, state.1), key, way_to.at[state])
                    })
                    .collect(),
                reached,
                levels[&(found.0, found.1)],
            )))
        };

        stand((0, 0), self.start, self.level)?;
        let Some((mut chain, reached, mut ends_on)) = walk(false, None)? else {
            return Ok(None);
        };
        if reached {
            // Where no goal is reached, the way as near as the first got is said as it is.
            let mut near_way: HashSet<Node> = HashSet::new();
            for &((i, j), _key, _at) in &chain {
                for di in -NEAR..=NEAR {
                    for dj in -NEAR..=NEAR {
                        near_way.insert((i + di, j + dj));
                    }
                }
            }
            if let Some((keyed, true, on)) = walk(true, Some(&near_way))? {
                (chain, ends_on) = (keyed, on);
            }
        }
        self.ends
            .borrow_mut()
            .insert(chain[chain.len() - 1].0, ends_on);
        let way: Vec<(Point, i64)> = chain
            .iter()
            .map(|&(_node, key, point)| (point, key))
            .collect();
        Ok(Some(moves(&way)))
    }

    /// How many nodes the searches over this lattice have walked to.
    pub fn looked(&self) -> usize {
        self.floors.borrow().len()
    }

    /// The floor a way found ends on at the node nearest `point`, else the floor that node
    /// was walked on, or None where it was neither.
    pub fn floor(&self, point: Point) -> Result<Option<Level>> {
        let node = self.node(point)?;
        if let Some(&ends) = self.ends.borrow().get(&node) {
            return Ok(Some(ends));
        }
        Ok(self.floors.borrow().get(&node).copied().flatten())
    }

    /// The floor a straight line from `p` to `q` on `level` ends on, walked as a move is,
    /// half a step at a time, or None where it is not: a floor under each point `walkable`
    /// lets the player into within a step of the last, the walls standing on either and
    /// `bodies` kept the body's radius off; with `first`, from where the player stands or a
    /// crossing or a ledge puts them, no nearer than they stand there, less `EDGE`.
    pub fn walked(
        &self,
        p: Point,
        q: Point,
        level: Level,
        bodies: &[Body],
        walkable: &dyn Fn(Point) -> Result<bool>,
        first: bool,
    ) -> Result<Option<Level>> {
        let n = py::ceil(dist(p, q) / PITCH)?.max(1);
        let (mut here, mut was) = (p, level);
        for k in 1..n + 1 {
            let there = (
                p.0 + (q.0 - p.0) * k as f64 / n as f64,
                p.1 + (q.1 - p.1) * k as f64 / n as f64,
            );
            if !walkable(there)? {
                return Ok(None);
            }
            let Some(floor) = floor((self.under)(there)?, was) else {
                return Ok(None);
            };
            if apart(whole_range(floor), whole_range(was)) > STEP as f64 {
                return Ok(None);
            }
            let start = if first && k == 1 {
                Some((
                    self.walls.on(here, here)?.apart(here, here, was)?,
                    bodies.iter().map(|body| body.apart(here, here)).collect(),
                ))
            } else {
                None
            };
            if !self.clear(here, there, was, floor, bodies, start.as_ref())? {
                return Ok(None);
            }
            (here, was) = (there, floor);
        }
        Ok(Some(was))
    }

    /// Whether the body walks from `here` to `there`, from the floor `was` onto `level`:
    /// its radius (`Walls.radius`) off every wall and off every body, Lapras's on water
    /// (`Walls.on`), or no nearer than it stands, less `EDGE`, on the first move off where the
    /// player stands or a crossing puts them (`start`).
    fn clear(
        &self,
        here: Point,
        there: Point,
        was: Level,
        level: Level,
        bodies: &[Body],
        start: Option<&(f64, Vec<f64>)>,
    ) -> Result<bool> {
        let both = (was.0.min(level.0), was.1.max(level.1));
        let walls = self.walls.on(here, there)?;
        let radius = walls.radius;
        if !walls.clear(here, there, both, keep(start.map(|start| start.0), radius))? {
            return Ok(false);
        }
        Ok(bodies.iter().enumerate().all(|(n, body)| {
            body.apart(here, there) >= keep(start.map(|start| start.1[n]), radius)
        }))
    }
}

/// Each cell beside an item ball and the way it is faced from there, with the ball's place and how
/// far off A takes it (`Search`, its `balls`).
pub type Balls = HashMap<(Cell, &'static str), (Point, f64)>;

/// `Callable[[Point], Cell]`: the field's cell a point lies in, turned as the field turns them.
pub type CellOf = Arc<dyn Fn(Point) -> Result<Cell> + Send + Sync>;
/// `Callable[[Cell], Point]`: the middle of a cell of the field's, in world units.
pub type CentreOf = Arc<dyn Fn(Cell) -> Point + Send + Sync>;

/// A way over a `Lattice` in the field's cells (`Ground.search`): the player's place and the
/// goals turned as the field turns its cells (`cell_of`, `centre_of`), each node a `Step` of the
/// cell it lies in, its `Move` its state, and each leg said by the pad's key: the compass's way
/// `lean` eighths on from it, as `pathfind.way` says it back. `bodies` are each with the cell it
/// stands in, walked round while that cell is in `Ground.standing`; `shaped` the cells the field
/// closed for them, which the lattice walks round by their shapes instead. `ledges` are each
/// cell a ledge is jumped from, with the cells it lands in (`AreaWalls.ledges`), and the
/// water's cells Lapras is ridden into the shore from, with where the player lands; `boards`
/// each cell Lapras is called from, with the water's cell it lands in, jumped only by a way
/// that surfs (`AreaWalls.shores`). A way is looked for over the area's `navmesh` first, where
/// it has one, and over the lattice whole where that finds none; and where that reaches no
/// goal from a player wedged, over the lattice laid half a node over (`aside`).
///
/// With `rider`, the player's lattice over walls that keep a ride's body off them, the way is
/// for a player riding: the walker's, ridden as far along as the ride gets within `ASIDE` of
/// it, and walked from where it is left, got off in place (`ridden`). On Tauros the player
/// slid along Ten Carat Hill's walls 100.1 to 110 units off them at 56 of 82 places, where a
/// walker stands 37 off, and got off where they stood (sun_tauros_charge, spike 340). A ride
/// reaches a thing from as much further off as its body is wider, the game giving the shape
/// it talks with the body's radius (docs/findings/sun-objects.md); what is walked onto it
/// rides onto, as a walker does.
///
/// `rocks` are the big boulders where they stand, each by its cells, `middles` every square one
/// can stand in, by its cells, with its middle, and `shover` the walls as they keep Machamp's
/// body off them, for the way on once one has been pushed (`push`).
///
/// The lattices are in an `Arc`, as the copies `push` makes of a search share them in Python,
/// with all they have looked at.
#[derive(Clone)]
pub struct Search {
    lattice: Arc<Lattice>,
    rider: Option<Arc<Lattice>>,
    /// A `frozenset` or a tuple, its order reaching nothing but the order `behind`'s dict is
    /// filled in, which is only looked up in.
    rocks: Vec<Boulder>,
    middles: IndexMap<Boulder, Point>,
    shover: Option<Arc<Walls>>,
    navmesh: Option<Arc<dyn Ways>>,
    /// The lattice half a node over, laid at the first search that wants it (`aside`).
    aside: OnceLock<Arc<Lattice>>,
    bodies: Vec<(Body, Cell)>,
    /// A `frozenset`, only tested.
    shaped: HashSet<Cell>,
    cell_of: CellOf,
    centre_of: CentreOf,
    /// Quarters clockwise from north the field's cells are turned.
    turn: i64,
    lean: i64,
    /// The ledges and their brinks (`brinks`), and for a way that surfs the same with every
    /// jump onto the water as well: Python's dict by `surf`, False first.
    leaps: [Leaps; 2],
    /// For the cell a way to a door ends in, the place to stand there and the door's own,
    /// faced from it (`SPOT`): a goal there faced any way is the door's.
    spots: IndexMap<Cell, (Point, Point)>,
    /// The floor that does something walked onto (`castle.Pad`): a way goes round each, `SPARE`
    /// or `CLOSE` off, but one it leads to and one the player stands on; and onto a spin tile, or
    /// a warp panel that leads within its own zone, which carry them.
    pads: Vec<Pad>,
    /// For each cell beside an item ball and the way it is faced from there, the ball's place
    /// and how far off A takes it: a way there ends anywhere that near, faced. Its body, 30 round,
    /// leaves a player 67 from its middle, and A works to 97. The cell beside it was no measure of
    /// that: in a passage a cell wide on Route 12 one unit of it was left, and P's steps came to it
    /// or not by where they began (sun_mudsdale_gallop).
    balls: Balls,
}

impl Search {
    /// Python's `ledges` defaults to none, `navmesh` to None, `spots` to none, `rider` to
    /// None and `boards` to none; its `rocks`, `middles` and `shover`, none by default too, are
    /// `with_rocks`'s, and its `pads` and `balls` `with_pads`'s.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        lattice: Lattice,
        bodies: Vec<(Body, Cell)>,
        shaped: HashSet<Cell>,
        cell_of: CellOf,
        centre_of: CentreOf,
        turn: i64,
        lean: i64,
        ledges: IndexMap<Cell, Vec<Cell>>,
        navmesh: Option<Arc<dyn Ways>>,
        spots: IndexMap<Cell, (Point, Point)>,
        rider: Option<Lattice>,
        boards: IndexMap<Cell, Vec<Cell>>,
    ) -> Search {
        // Python's keys are the set `{*ledges, *boards}`, iterated in its hash order; here the
        // ledges' then the boards'. The order reaches only each brink's list (`brinks`), whose
        // jumps a node tries in turn, and a jump's state and price are its landing's and key's
        // alone, whichever pair gives them: the lattice's heap pops the same.
        let mut afloat: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
        for &cell in ledges.keys().chain(boards.keys()) {
            if afloat.contains_key(&cell) {
                continue;
            }
            let mut afters: Vec<Cell> = ledges.get(&cell).cloned().unwrap_or_default();
            afters.extend(boards.get(&cell).into_iter().flatten().copied());
            afloat.insert(cell, afters);
        }
        let mut shores: HashSet<(Cell, Cell)> = HashSet::new();
        for (&land, waters) in &boards {
            for &water in waters {
                shores.extend([(land, water), (water, land)]);
            }
        }
        let (walked, surfed) = (brinks(&ledges, &shores), brinks(&afloat, &shores));
        let leaps = [(ledges, walked), (afloat, surfed)];
        Search {
            lattice: Arc::new(lattice),
            rider: rider.map(Arc::new),
            rocks: Vec::new(),
            middles: IndexMap::new(),
            shover: None,
            navmesh,
            aside: OnceLock::new(),
            bodies,
            shaped,
            cell_of,
            centre_of,
            turn,
            lean,
            leaps,
            spots,
            pads: Vec::new(),
            balls: Balls::new(),
        }
    }

    /// The search with Python's last two arguments, `pads` and `balls`.
    pub fn with_pads(self, pads: Vec<Pad>, balls: Balls) -> Search {
        Search {
            pads,
            balls,
            ..self
        }
    }

    /// The search with Python's arguments `rocks`, `middles` and `shover`.
    pub fn with_rocks(
        self,
        rocks: Vec<Boulder>,
        middles: IndexMap<Boulder, Point>,
        shover: Option<Arc<Walls>>,
    ) -> Search {
        Search {
            rocks,
            middles,
            shover,
            ..self
        }
    }

    /// The lattice it searches over, from where the player stands.
    pub fn lattice(&self) -> &Lattice {
        &self.lattice
    }

    /// The lattice laid half a node over, along both the pad's up and its right: the one set
    /// of nodes no row of the player's own falls in, the same whichever diagonal it is laid
    /// along. A passage 74 to 99 units across, the body 74, is walked only where a row of nodes
    /// falls near its middle (docs/findings/sun-maps.md), and a player standing in one off its
    /// middle, as in a Pokémon Center's doorway, has no way out along their own rows
    /// (`WEDGED`). Searched wherever the player's own reached no goal, it found three ways
    /// more over the census's 20 tapes and took twice as long over every one that reaches
    /// none (2026-12-06), so it is searched only for a player wedged.
    pub fn aside(&self) -> &Lattice {
        self.aside
            .get_or_init(|| Arc::new(half_over(&self.lattice)))
    }

    /// The lattice it searches a rider's way over, where the player rides.
    pub fn rider(&self) -> Option<&Lattice> {
        self.rider.as_deref()
    }

    /// The way from the player's place to any of `goals`, cells each with the way to face
    /// there or None, as `Ground.find` finds it: over cells in `box`, round what stands in
    /// `standing` and what is walked onto in `stepped`, but for a goal's own cell; and across
    /// the crossings pressed at from a cell of `hops` (`Ground.crossed_from`), each step a
    /// crossing puts the player on in the cell it names, as `cross.Crossings` says them. With
    /// no goals, the start alone where `closest`, else None: the whole lattice was searched for
    /// none, 48 times in sun_boutique.
    ///
    /// With `through`, what stands once the moves have cleared what they clear, with HMs, the
    /// way over that is the way only where it reaches a goal and the way round what they clear
    /// does not, or is more than `CLEAR` longer: neither the mesh nor the rows find the
    /// shortest way, and with HMs a way led through two rocks on Route 1 that was no shorter
    /// than the way round them, and another, longer than P's, past them
    /// (us_iki_town_and_mahalo_trail). The way round ends in no cell they clear, which is
    /// somewhere to stand only once cleared: to a rock on Route 1 with another beside it, it
    /// ended a node off the other's body, in a cell of the other's, said "Tauros Charge 1
    /// west" (sun_route_1_zone_line). With `surf`, the same for the way that calls Lapras
    /// onto the water (`boards`) and the way that does not, as gen 6's charges going onto the
    /// water (`chunk.BOARD`). Python's `hops` defaults to none, `through` to None and `surf` to
    /// False.
    #[allow(clippy::too_many_arguments)]
    pub fn find(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        closest: bool,
        hops: &Hops,
        through: Option<&IndexSet<Cell>>,
        surf: bool,
    ) -> Result<Option<Vec<Step>>> {
        if through.is_none_or(|through| through == standing) && !surf {
            return self.find_over(standing, stepped, r#box, start, goals, closest, hops, false);
        }
        let cleared = through.unwrap_or(standing);
        let over = self.find_over(cleared, stepped, r#box, start, goals, closest, hops, surf)?;
        let over = match over {
            Some(over) if goals.contains_key(&over[over.len() - 1].cell) => over,
            other => return Ok(other),
        };
        let afoot: IndexMap<Cell, Option<&'static str>> = goals
            .iter()
            .filter(|(cell, _face)| cleared.contains(*cell) || !standing.contains(*cell))
            .map(|(&cell, &face)| (cell, face))
            .collect();
        if surf && let Some(navmesh) = &self.navmesh {
            let there: Vec<Point> = afoot.keys().map(|&cell| (self.centre_of)(cell)).collect();
            if navmesh.parted(&self.lattice, &there, &self.crossings(hops))? {
                // Where the mesh joins no way on foot, the way that rides is the way: on Route 12
                // every way past rough ground was looked for on foot over all the player could
                // walk to as well, two seconds each (`Navmesh.parted`).
                return Ok(Some(over));
            }
        }
        let on_foot = self.find_over(
            standing, stepped, r#box, start, &afoot, closest, hops, false,
        )?;
        if let Some(on_foot) = on_foot
            && afoot.contains_key(&on_foot[on_foot.len() - 1].cell)
            && length(&on_foot) <= length(&over) + CLEAR
        {
            return Ok(Some(on_foot));
        }
        Ok(Some(over))
    }

    /// The way that makes the pushes `boulders` has planned and then reaches one of `goals`,
    /// each step with where the boulders stand at it (`Standing`), or None: walked to the place
    /// behind each boulder in turn, `BEHIND` its face, round the boulders as they stand by then
    /// and the holes none fills, and on behind it to the next square. From the first push the
    /// player is on Machamp, whose body is wider (`shover`): the way to a boulder is the shortest
    /// that body takes, and the walker's, ridden as far as it fits (`ridden`), only where that
    /// goes nowhere.
    ///
    /// No way to a boulder is looked for over the mesh, which has the walls alone: with a boulder
    /// across the Ruins of Hope's middle it went up to it and back, "5 east, 2 west", and the room
    /// whole took as long, 0.3 s.
    /// ponytail: so a boulder a long way off takes a search over everything up to it; look over
    /// the mesh first from further than a room if one is slow.
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        hops: &Hops,
        surf: bool,
        boulders: &Boulders,
    ) -> Result<Option<Vec<Step>>> {
        let mut rocks = boulders.holes.clone();
        rocks.extend(boulders.standing.iter().flatten());
        let (mut search, mut at) = (self.clone(), boulders.planned.clone());
        let walls = &self.lattice.walls;
        // Python's `cells`, `nodes` and `stands`; where the boulders stand at each node is kept
        // with how many pushes of the way come before it, the state `boulder.Pushing` has.
        let mut cells: Vec<Cell> = vec![start];
        let mut nodes: Vec<(Point, Move)> = vec![(self.lattice.start, Move::new(-1, -1, 0.0))];
        let mut stands: Vec<(i64, Option<Arc<Standing>>)> = vec![(0, at.clone())];
        let mut made = 0;
        while let Some(now) = at.clone() {
            // What is shut is whole squares, each a boulder's or an open hole's.
            search.bodies = self
                .bodies
                .iter()
                .filter(|(_body, cell)| !rocks.contains(cell))
                .cloned()
                .collect();
            for one in self.middles.keys() {
                if one.iter().all(|cell| now.shut.contains(cell)) {
                    let first = *one.first().expect("a square has cells");
                    search.bodies.push((self.r#box(one), first));
                }
            }
            // A boulder the way leads to is none the pushes move, but is stood behind as they are.
            search.shaped = self.shaped.union(&now.shut).copied().collect();
            let others = self
                .rocks
                .iter()
                .filter(|one| !boulders.standing.contains(one) && !now.boulders.contains(*one));
            search.rocks = now.boulders.iter().chain(others).cloned().collect();
            let behind: IndexMap<Cell, Option<&'static str>>;
            let ends = if now.after.is_some() {
                behind = pushed_from(&now.boulder, now.way, boulders.out)?
                    .into_iter()
                    .map(|cell| (cell, Some(now.way)))
                    .collect();
                &behind
            } else {
                goals
            };
            let shut: IndexSet<Cell> = standing
                .iter()
                .filter(|cell| !rocks.contains(*cell))
                .chain(now.shut.iter())
                .copied()
                .collect();
            let from = cells[cells.len() - 1];
            let mut found = None;
            search.navmesh = if now.after.is_none() {
                self.navmesh.clone()
            } else {
                None
            };
            if now.after.is_some()
                && let Some(rider) = &search.rider
            {
                let riding = Search {
                    lattice: rider.clone(),
                    rider: None,
                    ..search.clone()
                };
                found = riding.nodes(&shut, stepped, r#box, from, ends, false, hops, surf)?;
            }
            if found.is_none() {
                found = search.nodes(&shut, stepped, r#box, from, ends, false, hops, surf)?;
            }
            let Some((way, walked)) = found else {
                return Ok(None);
            };
            let legs = nodes[nodes.len() - 1].1.leg + 1;
            cells.extend(py::slice_from(&way, 1));
            nodes.extend(py::slice_from(&walked, 1).iter().map(|&(point, r#move)| {
                let leg = r#move.leg + legs;
                (point, Move { leg, ..r#move })
            }));
            stands.resize(nodes.len(), (made, at.clone()));
            let Some(after) = now.after.clone() else {
                // Where the last push left the player within reach of the goal, nothing is walked:
                // it is the goal's cell all the same.
                let last = cells.len() - 1;
                cells[last] = way[way.len() - 1];
                break;
            };
            let level = search
                .lattice
                .floor(nodes[nodes.len() - 1].0)?
                .unwrap_or(search.lattice.level);
            let ((x, z), (dx, dz), behind) = self.line(&now.boulder, now.way, boulders.stride)?;
            let key = self.key(dx.atan2(-dz).to_degrees());
            let (last, span) = (nodes[nodes.len() - 1].1, boulders.stride as f64 * CELL);
            let on = last.push && last.key == key;
            let (leg, along) = if on {
                (last.leg, last.along)
            } else {
                (last.leg + 1, 0.0)
            };
            let steps = py::round(span / PITCH)?;
            for k in 1..steps + 1 {
                let far = span * k as f64 / steps as f64 - behind;
                let point = (x + dx * far, z + dz * far);
                nodes.push((
                    point,
                    Move {
                        push: true,
                        ..Move::new(key, leg, along + span * k as f64 / steps as f64)
                    },
                ));
                cells.push((self.cell_of)(point)?);
                stands.push(if k < steps {
                    (made, at.clone())
                } else {
                    (made + 1, Some(after.clone()))
                });
            }
            made += 1;
            at = Some(after);
            let here = nodes[nodes.len() - 1].0;
            let [walker, rider] = [Some(walls), self.shover.as_ref()].map(|walls| {
                let (up, under) = (self.lattice.up, self.lattice.under.clone());
                walls.map(|walls| Arc::new(Lattice::new(here, level, up, walls.clone(), under)))
            });
            search.lattice = walker.expect("the walker's walls");
            search.rider = rider;
            search.aside = OnceLock::new();
        }
        Ok(Some(
            cells
                .into_iter()
                .zip(nodes)
                .zip(stands)
                .map(|((cell, (_point, r#move)), (made, at))| Step {
                    state: vec![0, made],
                    standing: at.map(Standing::kept),
                    ..moved(cell, r#move)
                })
                .collect(),
        ))
    }

    /// The steps of `way` walked behind a big boulder, each by its index.
    pub fn pushed(&self, way: &[Step]) -> HashSet<i64> {
        (0..)
            .zip(way)
            .filter(|(_i, step)| step.moved.is_some_and(|moved| Move::of(moved).push))
            .map(|(i, _step)| i)
            .collect()
    }

    /// `standing` less the cells closed for a body whose own cell is not in it: someone taken
    /// out of the way leaves the rest of the cells their body closes.
    pub fn stood(&self, standing: &IndexSet<Cell>) -> IndexSet<Cell> {
        let near: Vec<&Body> = self
            .bodies
            .iter()
            .filter(|(_body, cell)| standing.contains(cell))
            .map(|(body, _cell)| body)
            .collect();
        standing
            .iter()
            .filter(|cell| {
                let point = (self.centre_of)(**cell);
                !self.shaped.contains(*cell)
                    || near
                        .iter()
                        .any(|body| body.apart(point, point) < CELL / 2.0)
            })
            .copied()
            .collect()
    }

    /// A big boulder's body where a push leaves it, or a hole's, as wide.
    fn r#box(&self, boulder: &Boulder) -> Body {
        let (x, z) = self.middles[boulder];
        let half = (boulder.len() as f64).sqrt() * CELL / 2.0;
        Body {
            axes: Some(((1.0, 0.0), (0.0, 1.0))),
            halves: (half, half),
            ..Body::new(x, z, 0.0)
        }
    }

    /// The middle of a big boulder, the way of the world a push `way` takes it, a unit long, and
    /// how far behind its middle the player walks.
    fn line(&self, boulder: &Boulder, way: &str, stride: i64) -> Result<(Point, Point, f64)> {
        let (x, z) = *self
            .middles
            .get(boulder)
            .ok_or_else(|| Error::key("a boulder in no square"))?;
        let first = boulder
            .first()
            .ok_or_else(|| Error::value("min() arg is an empty sequence"))?;
        let on = boulder::moved([first], way, stride)?;
        let (ax, az) = (self.centre_of)(*first);
        let (bx, bz) = (self.centre_of)(*on.first().expect("the one cell moved"));
        let length = py::hypot(bx - ax, bz - az);
        Ok((
            (x, z),
            ((bx - ax) / length, (bz - az) / length),
            (boulder.len() as f64).sqrt() * CELL / 2.0 + BEHIND,
        ))
    }

    /// The pad's key nearest a way, in degrees clockwise from north.
    fn key(&self, toward: f64) -> i64 {
        let off = |key: i64| {
            (py::modulo_f(self.lattice.bearing(key) - toward + 180.0, 360.0) - 180.0).abs()
        };
        // Python's `min` with a key, the first of the least.
        (0..KEYS.len() as i64)
            .reduce(|best, key| if off(key) < off(best) { key } else { best })
            .expect("there are eight")
    }

    /// Python's `_find`, renamed because `find` is the public one.
    #[allow(clippy::too_many_arguments)]
    fn find_over(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        closest: bool,
        hops: &Hops,
        surf: bool,
    ) -> Result<Option<Vec<Step>>> {
        let found = self.nodes(standing, stepped, r#box, start, goals, closest, hops, surf)?;
        Ok(found.map(|(cells, nodes)| {
            cells
                .into_iter()
                .zip(nodes)
                .map(|(cell, (_point, r#move))| moved(cell, r#move))
                .collect()
        }))
    }

    /// The way `find` gives, as the cell each node lies in and the nodes; the furthest off the
    /// floor that does something that finds one. Where none does, by a panel out of the room and
    /// back to it (`castle.Pad`).
    #[allow(clippy::too_many_arguments)]
    fn nodes(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        closest: bool,
        hops: &Hops,
        surf: bool,
    ) -> Result<Option<Nodes>> {
        let mut tries: Vec<(f64, bool)> = Vec::new();
        if !self.pads.is_empty() {
            tries.push((SPARE, false));
        }
        if self.pads.iter().any(|pad| pad.back) {
            tries.extend([(CLOSE, false), (SPARE, true)]);
        }
        for &(off, out) in &tries {
            let found = self.nodes_off(
                standing, stepped, r#box, start, goals, false, hops, surf, off, out,
            )?;
            if found.is_some() {
                return Ok(found);
            }
        }
        if tries.len() > 1 && !closest {
            return Ok(None);
        }
        self.nodes_off(
            standing, stepped, r#box, start, goals, closest, hops, surf, CLOSE, false,
        )
    }

    /// `nodes`, `spare` off the floor that does something, and with `back` by a panel out of the
    /// room and back to it: Python's `_nodes` given a `spare`.
    #[allow(clippy::too_many_arguments)]
    fn nodes_off(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        closest: bool,
        hops: &Hops,
        surf: bool,
        spare: f64,
        back: bool,
    ) -> Result<Option<Nodes>> {
        if goals.is_empty() {
            return Ok(closest.then(|| {
                (
                    vec![start],
                    vec![(self.lattice.start, Move::new(-1, -1, 0.0))],
                )
            }));
        }
        if let Some((cell, key)) = self.opened(goals)? {
            return Ok(Some((
                vec![cell],
                vec![(self.lattice.start, Move::new(key, -1, 0.0))],
            )));
        }
        let lattice: &Lattice = &self.lattice;
        let pushes = self.behind(goals)?;
        let shut: HashSet<Cell> = standing
            .iter()
            .filter(|cell| !self.shaped.contains(cell))
            .chain(stepped.iter())
            .copied()
            .collect();
        let bodies: Vec<Body> = self
            .bodies
            .iter()
            .filter(|(_body, cell)| standing.contains(cell))
            .map(|(body, _cell)| body.clone())
            .collect();
        let centres: Vec<Point> = goals.keys().map(|&cell| (self.centre_of)(cell)).collect();
        // What the way leads to is a panel or a tile by its middle, and never a statue's sight,
        // though a place its neighbour is talked to from lies in one.
        // Each with how far off it the way keeps: no further than the player stands beside it now.
        let (mut shunned, mut carriers): (Vec<(Pad, f64)>, Vec<(Pad, f64)>) = Default::default();
        for &pad in &self.pads {
            if (pad.round || pad.pushes) && goals.contains_key(&(self.cell_of)((pad.x, pad.z))?) {
                continue;
            }
            let pad = if back && pad.back {
                Pad {
                    lands: Some((pad.x, pad.z)),
                    ..pad
                }
            } else {
                pad
            };
            let off = pad.off(lattice.start);
            let kept = if pad.pushes { SPARE } else { spare };
            let kept = if off <= 0.0 {
                kept
            } else {
                less(kept, off - 1.0)
            };
            if pad.lands.is_some() {
                carriers.push((pad, kept));
            } else if !pad.holds(lattice.start, 0.0) {
                shunned.push((pad, kept));
            }
        }
        // A panel a statue looks across: walked onto by its rim, the player was seen all the same.
        let across: HashSet<Cell> = goals
            .keys()
            .copied()
            .filter(|cell| {
                stepped.contains(cell)
                    && shunned
                        .iter()
                        .any(|(pad, _kept)| pad.holds((self.centre_of)(*cell), 0.0))
            })
            .collect();

        let on_pad = |point: Point| -> Option<usize> {
            carriers
                .iter()
                .position(|(pad, kept)| pad.holds(point, *kept))
        };

        let walkable = |point: Point| -> Result<bool> {
            // The player's own cell is walked out of, as the cells' search does: a player just
            // out of a door stands in its cell, which is walked onto (Route 1, the lab's door).
            let cell = (self.cell_of)(point)?;
            Ok(r#box.holds(cell)
                && (!shut.contains(&cell)
                    || goals.contains_key(&cell)
                    || cell == start
                    || on_pad(point).is_some())
                && !shunned.iter().any(|(pad, kept)| pad.holds(point, *kept)))
        };

        let reach: IndexMap<Cell, f64> = goals
            .iter()
            .map(|(&cell, face)| {
                let ball = face.is_some_and(|face| self.balls.contains_key(&(cell, face)));
                let onto = stepped.contains(&cell) || ball;
                (cell, if onto { ONTO } else { REACH })
            })
            .collect();

        let walker = Reached::new(self, goals, stepped, &reach, &pushes, &across, 0.0)?;
        let goal = |point: Point, key: i64| walker.goal(point, key);

        // How far at the least to the goals' cells and their reach, by the crow's flight to a box
        // round them all: one sum a node, where the nearest of every centre was looked for at
        // each. Measured instead as the keys walk, the long way along one and the rest
        // diagonally, it was no faster over Hau'oli City and left more ways tied, and the first
        // taken of those was the longer in 53 of the census's ways and turned more in 50
        // (2026-12-05).
        // Python's `max(reach.values())`, `min` and `max` of the centres: the first of the
        // least or greatest, never empty here.
        let slack = CELL / 2.0 + reach.values().copied().reduce(more).unwrap_or(f64::NAN);
        let (west, east) = (
            least(centres.iter().map(|&(x, _z)| x)) - slack,
            centres
                .iter()
                .map(|&(x, _z)| x)
                .reduce(more)
                .unwrap_or(f64::NAN)
                + slack,
        );
        let (north, south) = (
            least(centres.iter().map(|&(_x, z)| z)) - slack,
            centres
                .iter()
                .map(|&(_x, z)| z)
                .reduce(more)
                .unwrap_or(f64::NAN)
                + slack,
        );
        let estimate = |point: Point| -> f64 {
            py::hypot(
                more(more(west - point.0, 0.0), point.0 - east),
                more(more(north - point.1, 0.0), point.1 - south),
            )
        };

        // How far to the nearest goal, each measured to as `estimate` does to them all: a
        // way falling short ended where the player stood, inside the box round the water along
        // the line to Melemele Sea (sun_meeting_hau).
        let apart = |point: Point| -> f64 {
            least(centres.iter().map(|&(x, z)| {
                py::hypot(
                    more((point.0 - x).abs() - slack, 0.0),
                    more((point.1 - z).abs() - slack, 0.0),
                )
            }))
        };

        let landings = |point: Point| -> Result<Vec<(Point, f64)>> {
            if let Some(on) = on_pad(point)
                && let Some(lands) = carriers[on].0.lands
            {
                // Well onto it, not at its rim, which a way could else end short of.
                return Ok(if carriers[on].0.holds(point, -DEPTH) {
                    vec![(lands, lattice.level.0 as f64)]
                } else {
                    Vec::new()
                });
            }
            let cell = (self.cell_of)(point)?;
            Ok(hops
                .get(&cell)
                .map(|hopped| {
                    hopped
                        .iter()
                        .map(|&(lands, _thing, height)| ((self.centre_of)(lands), height))
                        .collect()
                })
                .unwrap_or_default())
        };

        let (ledges, brink) = &self.leaps[usize::from(surf)];

        let jumped = |point: Point| -> Result<Vec<(Point, i64)>> {
            // Walked off by the key nearest the way from the ledge's cell before it to after it,
            // from a node in that cell or behind it within reach, as a way ends at a goal's
            // (`REACH`): the wall along a ledge's top leaves the body the cell's last 13 units,
            // and from 5 of 25 places tried in Verdant Cavern no row of nodes fell in those of
            // the ledge down to its den (spike 334).
            let cell = (self.cell_of)(point)?;
            let mut pairs: Vec<(Cell, Cell)> = ledges
                .get(&cell)
                .map_or(&[][..], |afters| afters.as_slice())
                .iter()
                .map(|&after| (cell, after))
                .collect();
            for &(before, after) in brink.get(&cell).map_or(&[][..], |found| found.as_slice()) {
                if off(point, (self.centre_of)(before)) <= REACH {
                    pairs.push((before, after));
                }
            }
            let mut out: Vec<(Point, i64)> = Vec::new();
            for (before, after) in pairs {
                let ((ax, az), (bx, bz)) = ((self.centre_of)(before), (self.centre_of)(after));
                let bearing = (bx - ax).atan2(az - bz).to_degrees() - lattice.bearing(0);
                out.push((
                    (bx, bz),
                    py::modulo(py::round(bearing / 45.0)?, KEYS.len() as i64),
                ));
            }
            Ok(out)
        };

        let mut landed: HashSet<Cell> = hops
            .values()
            .flat_map(|hopped| hopped.iter().map(|&(lands, _thing, _height)| lands))
            .chain(ledges.values().flat_map(|afters| afters.iter().copied()))
            .collect();
        for lands in carriers.iter().filter_map(|(pad, _kept)| pad.lands) {
            landed.insert((self.cell_of)(lands)?);
        }
        let lands = |point: Point| -> Result<bool> { Ok(landed.contains(&(self.cell_of)(point)?)) };

        let crossings = self.crossings(hops);

        // The way on foot from where `laid` starts: over the mesh, else over `laid` whole, and
        // from a player wedged over `aside`'s, laid half a node over `laid` when first wanted.
        let walk = |laid: &Lattice,
                    aside: &OnceLock<Arc<Lattice>>|
         -> Result<Option<Vec<(Point, Move)>>> {
            let mut nodes = None;
            if let Some(navmesh) = &self.navmesh {
                let way = navmesh.way(
                    laid,
                    &bodies,
                    &walkable,
                    &goal,
                    &estimate,
                    &centres,
                    &crossings,
                    &landings,
                    &lands,
                    &jumped,
                    surf,
                    !self.rocks.is_empty(),
                )?;
                nodes = way.map(|way| moves(&way));
            }
            // Nodes this search of the player's own rows was let walk to.
            let looked: Slot<i64> = Slot::new(0);

            let own = |point: Point| -> Result<bool> {
                let open = walkable(point)?;
                looked.set(looked.get() + open as i64);
                Ok(open)
            };

            if nodes.is_none() {
                let apart: &dyn Fn(Point) -> f64 = &apart;
                nodes = laid.search_over(
                    &bodies,
                    &own,
                    &goal,
                    &estimate,
                    closest.then_some(apart),
                    &landings,
                    &centres,
                    &lands,
                    &jumped,
                    LIMIT,
                    Some(&on_pad),
                )?;
            }
            let missed = match &nodes {
                None => true,
                Some(nodes) => {
                    let (point, r#move) = nodes[nodes.len() - 1];
                    !goal(point, r#move.key)?
                }
            };
            let wedged = WEDGED_NOW.with(Slot::get);
            if missed
                && (laid.looked() as i64 <= wedged || looked.get() < (SEAL as i64).min(wedged))
            {
                // A player wedged where their own rows go nowhere may walk out along the rows
                // half a node over. Its way is said from where the player stands, half a node
                // aside of the rows that found it: no leg says a quarter of a step.
                let again = aside
                    .get_or_init(|| Arc::new(half_over(laid)))
                    .search_over(
                        &bodies,
                        &walkable,
                        &goal,
                        &estimate,
                        None,
                        &landings,
                        &centres,
                        &lands,
                        &jumped,
                        LIMIT,
                        Some(&on_pad),
                    )?;
                if let Some(again) = again {
                    let mut way: Vec<(Point, i64)> = vec![(laid.start, -1)];
                    way.extend(
                        py::slice_from(&again, 1)
                            .iter()
                            .map(|&(point, r#move)| (point, r#move.key)),
                    );
                    nodes = Some(moves(&way));
                }
            }
            Ok(nodes)
        };

        let Some(mut nodes) = walk(lattice, &self.aside)? else {
            return Ok(None);
        };
        // The goals as the way's end reaches them: the walker's, or the ride's where it is
        // ridden whole.
        let mut ends = &walker;
        let rides;
        if let Some(rider) = &self.rider {
            rides = Reached::new(
                self,
                goals,
                stepped,
                &reach,
                &pushes,
                &across,
                rider.walls.radius - lattice.walls.radius,
            )?;
            let near = |point: Point, key: i64| rides.goal(point, key);
            let mut rode = self.ridden(
                rider, &nodes, &bodies, &walkable, &near, &landings, &lands, &jumped,
            )?;
            let (point, r#move) = rode[rode.len() - 1];
            if near(point, r#move.key)? {
                (nodes, ends) = (rode, &rides);
            } else {
                // Got off where the ride is left, in place, and walked on from there: the way
                // found again from it, or where that falls short of the walker's, or the ride
                // goes nowhere, the walker's whole.
                let mut rest = None;
                if rode.len() > 1 {
                    let left = rode[rode.len() - 1].0;
                    let afoot = Lattice::new(
                        left,
                        rider.floor(left)?.unwrap_or(rider.level),
                        lattice.up,
                        lattice.walls.clone(),
                        lattice.under.clone(),
                    );
                    rest = walk(&afoot, &OnceLock::new())?;
                }
                let short = match &rest {
                    None => true,
                    Some(rest) => {
                        let (point, r#move) = nodes[nodes.len() - 1];
                        let (end, last) = rest[rest.len() - 1];
                        goal(point, r#move.key)? && !goal(end, last.key)?
                    }
                };
                if short {
                    rode.truncate(1);
                    rest = Some(nodes);
                }
                let rest = rest.expect("set above");
                let legs = rode[rode.len() - 1].1.leg + 1;
                nodes = rode;
                nodes.extend(py::slice_from(&rest, 1).iter().map(|&(point, r#move)| {
                    (
                        point,
                        Move {
                            afoot: true,
                            ..Move::new(r#move.key, r#move.leg + legs, r#move.along)
                        },
                    )
                }));
            }
        }
        let mut cells: Vec<Cell> = vec![start];
        for &(point, r#move) in py::slice_from(&nodes, 1) {
            let last = cells[cells.len() - 1];
            let near: Vec<Cell> = hops
                .get(&last)
                .map(|hopped| {
                    hopped
                        .iter()
                        .map(|&(lands, _thing, _height)| lands)
                        .collect()
                })
                .unwrap_or_default();
            // Where a crossing puts the player is its own cell, which says the crossing taken.
            let cell = if r#move.key == CROSS && !near.is_empty() {
                // `math.dist`, which is `hypot` of the differences; `min` the first of the least.
                let away = |lands: Cell| {
                    let centre = (self.centre_of)(lands);
                    py::hypot(centre.0 - point.0, centre.1 - point.1)
                };
                near.iter()
                    .copied()
                    .reduce(|nearest, lands| {
                        if away(lands) < away(nearest) {
                            lands
                        } else {
                            nearest
                        }
                    })
                    .expect("near is not empty")
            } else {
                (self.cell_of)(point)?
            };
            cells.push(cell);
        }
        let (point, r#move) = nodes[nodes.len() - 1];
        if ends.goal(point, r#move.key)? {
            // A way ending within reach of a goal ends in its cell, as the guide looks for.
            let last = cells.len() - 1;
            cells[last] = ends.aimed(point)?.unwrap_or(cells[last]);
        }
        Ok(Some((cells, nodes)))
    }

    /// For each of `goals` a big boulder is pushed from the way it faces, the place to stand
    /// there and the boulder's middle.
    fn behind(
        &self,
        goals: &IndexMap<Cell, Option<&'static str>>,
    ) -> Result<HashMap<(Cell, &'static str), (Point, Point)>> {
        let mut out = HashMap::new();
        if self.rocks.is_empty() {
            return Ok(out);
        }
        // Python's is a set of strings, gone over in an order that changes with every run.
        let ways: IndexSet<&'static str> = goals
            .values()
            .filter_map(|way| way.filter(|way| STEPS.iter().any(|(step, _by)| step == way)))
            .collect();
        for boulder in &self.rocks {
            let stride = py::round((boulder.len() as f64).sqrt())?;
            for &way in &ways {
                let sides = pushed_from(boulder, way, py::ceil(BEHIND / CELL)?)?;
                if !sides.iter().any(|cell| goals.contains_key(cell)) {
                    continue;
                }
                let ((x, z), (dx, dz), behind) = self.line(boulder, way, stride)?;
                for cell in sides {
                    let stand = (x - dx * behind, z - dz * behind);
                    out.insert((cell, way), (stand, (x, z)));
                }
            }
        }
        Ok(out)
    }

    /// Each place a crossing of `hops` is pressed at with where it puts the player, in world
    /// units, as the mesh takes them: a comprehension of Python's `find` and `_find` both.
    fn crossings(&self, hops: &Hops) -> Vec<(Point, Point)> {
        hops.iter()
            .flat_map(|(&cell, hopped)| {
                hopped.iter().map(move |&(to, _thing, _height)| {
                    ((self.centre_of)(cell), (self.centre_of)(to))
                })
            })
            .collect()
    }

    /// The goal of a door among `goals` the player stands within `OPENS` of, in front of its
    /// wall, with the pad's key nearest the way to the door: the player has reached it, and A
    /// opens it faced.
    fn opened(&self, goals: &IndexMap<Cell, Option<&'static str>>) -> Result<Option<(Cell, i64)>> {
        let here = self.lattice.start;
        for (&cell, face) in goals {
            let spot = if face.is_none() {
                self.spots.get(&cell)
            } else {
                None
            };
            let Some(&((sx, sz), (dx, dz))) = spot else {
                continue;
            };
            if dist(here, (dx, dz)) > OPENS
                || (here.0 - dx) * (sx - dx) + (here.1 - dz) * (sz - dz) <= 0.0
            {
                continue;
            }
            let toward = (dx - here.0).atan2(here.1 - dz).to_degrees();
            return Ok(Some((cell, self.key(toward))));
        }
        Ok(None)
    }

    /// The way to face, as the key that walks it, where `way` is the player's own place at a
    /// door they have reached (`OPENS`): "Pokémon Center, northwest, then interact". None for
    /// any other way.
    pub fn faced(&self, way: &[Step]) -> Option<&'static str> {
        let [step] = way else {
            return None;
        };
        let r#move = Move::of(step.moved?);
        if r#move.key < 0 {
            return None;
        }
        let eighth = py::modulo(r#move.key + self.lean, EIGHTHS.len() as i64);
        Some(EIGHTHS[eighth as usize])
    }

    /// As much of `way`, the walker's, as a player riding rides: over `rider`'s nodes within
    /// `ASIDE` of it, to a node `goal` says the ride reaches a goal from, or else to the one
    /// furthest along the way, counted by how much of it is left to walk from the node of it
    /// nearest. Its start alone where the ride goes nowhere.
    ///
    /// A node a wall stands between and the way counts as no nearer the goal than the start
    /// (`WALLED`): a ride on a road beside the alley the way goes down is not left at the
    /// alley's far end, a wall from it.
    #[allow(clippy::too_many_arguments)]
    fn ridden(
        &self,
        rider: &Lattice,
        way: &[(Point, Move)],
        bodies: &[Body],
        walkable: &dyn Fn(Point) -> Result<bool>,
        goal: &dyn Fn(Point, i64) -> Result<bool>,
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
    ) -> Result<Vec<(Point, Move)>> {
        let points: Vec<Point> = way.iter().map(|&(point, _move)| point).collect();
        let mut left = vec![0.0; points.len()];
        for k in (0..points.len().saturating_sub(1)).rev() {
            left[k] = left[k + 1]
                + if way[k + 1].1.key == CROSS {
                    0.0
                } else {
                    dist(points[k], points[k + 1])
                };
        }
        let mut beside: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, &(x, z)) in points.iter().enumerate() {
            beside
                .entry((py::floor(x / ASIDE)?, py::floor(z / ASIDE)?))
                .or_default()
                .push(k);
        }
        // Each node asked about, with how far it is from the way and the node of it nearest;
        // None where that is further than `ASIDE`.
        let kept: RefCell<HashMap<Node, Option<(f64, usize)>>> = RefCell::new(HashMap::new());
        let further: RefCell<HashMap<Node, f64>> = RefCell::new(HashMap::new());
        // What `estimate` failed with, which cannot raise: raised once the search is over.
        let failed: RefCell<Option<Error>> = RefCell::new(None);

        let nearest = |point: Point| -> Result<Option<(f64, usize)>> {
            let node = rider.node(point)?;
            if let Some(&found) = kept.borrow().get(&node) {
                return Ok(found);
            }
            let (gx, gz) = (py::floor(point.0 / ASIDE)?, py::floor(point.1 / ASIDE)?);
            // Python's `min` of `(apart, k)` tuples, the first of the least.
            let mut found: Option<(f64, usize)> = None;
            for dx in [-1, 0, 1] {
                for dz in [-1, 0, 1] {
                    for &k in beside
                        .get(&(gx + dx, gz + dz))
                        .map_or(&[][..], |near| near.as_slice())
                    {
                        let apart = dist(point, points[k]);
                        if found
                            .is_none_or(|(least, at)| apart < least || (apart == least && k < at))
                        {
                            found = Some((apart, k));
                        }
                    }
                }
            }
            let found = found.filter(|found| found.0 <= ASIDE);
            kept.borrow_mut().insert(node, found);
            Ok(found)
        };

        let within =
            |point: Point| -> Result<bool> { Ok(nearest(point)?.is_some() && walkable(point)?) };

        let reckon = |point: Point| -> Result<f64> {
            let node = rider.node(point)?;
            if let Some(&known) = further.borrow().get(&node) {
                return Ok(known);
            }
            let Some((apart, k)) = nearest(point)? else {
                return Ok(WALLED + left[0]);
            };
            let on = rider.floor(point)?.unwrap_or(rider.level);
            let walled = if rider.walls.clear(point, points[k], on, EDGE)? {
                0.0
            } else {
                WALLED
            };
            let known = left[k] + apart + walled;
            further.borrow_mut().insert(node, known);
            Ok(known)
        };
        let estimate = |point: Point| -> f64 {
            reckon(point).unwrap_or_else(|error| {
                failed.borrow_mut().get_or_insert(error);
                WALLED + left[0]
            })
        };

        let rode = rider.search(
            bodies,
            &within,
            goal,
            &estimate,
            Some(&estimate),
            hops,
            &[],
            landed,
            jumps,
            RIDDEN,
        )?;
        if let Some(error) = failed.take() {
            return Err(error);
        }
        let rode = match rode {
            Some(rode) if rode.len() >= 2 => rode,
            Some(rode) if !rode.is_empty() => return Ok(rode),
            _ => return Ok(vec![way[0]]),
        };
        let (point, r#move) = rode[rode.len() - 1];
        if goal(point, r#move.key)? {
            return Ok(rode);
        }
        // The same way with no turn it need not make, which a search that reaches its goal
        // is given and one that ends as near as it got is not (`Lattice.search`).
        let end = rode[rode.len() - 1].0;
        let tidy = rider.search(
            bodies,
            &within,
            &|point, _key| Ok(dist(point, end) < 1.0),
            &|point| dist(point, end),
            None,
            hops,
            &[],
            landed,
            jumps,
            RIDDEN,
        )?;
        Ok(tidy.filter(|tidy| !tidy.is_empty()).unwrap_or(rode))
    }

    /// The leg from a cell on floor that carries the player to the one it puts them in, or the
    /// one beside it their node there falls in; and out of the room and back where that is a
    /// panel out of it, unless it is what the way leads to.
    fn carried(&self, cell: Cell, to: Cell, at: i64, last: bool) -> Result<Vec<Leg>> {
        let by = |point: Point| -> Result<bool> {
            let near = (self.cell_of)(point)?;
            Ok((near.0 - to.0).abs().max((near.1 - to.1).abs()) <= 1)
        };

        let mut out = None;
        for pad in &self.pads {
            if pad.back && by((pad.x, pad.z))? {
                out = Some(pad);
                break;
            }
        }
        let mut back: Vec<Leg> = Vec::new();
        if out.is_some() && !last {
            back.push(Leg {
                returned: true,
                ..Leg::new("", 1, at)
            });
        }
        if out.is_some_and(|out| out.holds((self.centre_of)(cell), 0.0)) {
            return Ok(back);
        }
        for pad in &self.pads {
            if let Some(lands) = pad.lands
                && pad.pushes
                && by(lands)?
            {
                back.insert(
                    0,
                    Leg {
                        pushed: Some((to.0 - cell.0, to.1 - cell.1)),
                        ..Leg::new("", 1, at)
                    },
                );
                return Ok(back);
            }
        }
        Ok(vec![Leg {
            how: TELEPORTER.to_string(),
            teleported: true,
            ..Leg::new("", 1, at)
        }])
    }

    /// The legs of a way this search found, each a run along one key, counted in the game's
    /// steps rounded up and ending at the index of its last node, and a crossing a leg of its
    /// own, said as `legs`, the cells' legs, say it, for `cross.Crossings` to say faced; None
    /// for a way it did not find. A run is cut where what `legs` say its steps are walked with
    /// changes, as theirs are: "2 north, Tauros Charge 3 north" into a rock a ride breaks,
    /// where Shift and P led into it unsaid. The first leg walked after a ride is left says so
    /// (`Afoot`).
    ///
    /// ponytail: a rock's steps are those into its cells, which reach half a cell past it; say
    /// them by the body's own shape if a way that only passes beside one is said to break it.
    pub fn legs(&self, way: &[Step], legs: &[Leg]) -> Result<Option<Vec<Leg>>> {
        let moves: Vec<Option<Move>> = way.iter().map(|step| step.moved.map(Move::of)).collect();
        if moves.is_empty() || moves.iter().any(Option::is_none) {
            return Ok(None);
        }
        let mut hows: IndexMap<i64, &str> = IndexMap::new();
        for leg in legs {
            for at in leg.end - leg.steps + 1..leg.end + 1 {
                hows.insert(at, &leg.how);
            }
        }
        // A push is said over its own steps alone: the cells' legs run it into the steps up to the
        // boulder the same way, "Machamp Shove 10 east" for 4 steps and a push of 6.
        let mut shove = "";
        for (at, r#move) in (0..).zip(&moves) {
            // Python's `max` of a set with `key=len`, the longest.
            if r#move.is_some_and(|r#move| r#move.push)
                && let Some(how) = hows.get(&at)
                && how.chars().count() > shove.chars().count()
            {
                shove = how;
            }
        }
        let mut out: Vec<Leg> = Vec::new();
        // The run the last of `out` is of, and what it is walked with.
        let mut run: Option<(i64, &str)> = None;
        // How far along its run the last of `out` began, and the node before this one was.
        let (mut began, mut was) = (0.0, 0.0);
        for (at, r#move) in moves.iter().enumerate() {
            let Some(r#move) = r#move else {
                continue;
            };
            if r#move.leg < 0 {
                continue;
            }
            let at = at as i64;
            let mut how = hows.get(&at).copied().unwrap_or("");
            if r#move.push || (!shove.is_empty() && how == shove) {
                how = if r#move.push { shove } else { "" };
            }
            if r#move.key == CROSS {
                // A crossing is said by what the list calls it, and the castle's floor carries.
                if how.is_empty() {
                    let (cell, to) = (way[at as usize - 1].cell, way[at as usize].cell);
                    out.extend(self.carried(cell, to, at, at + 1 == moves.len() as i64)?);
                } else {
                    out.push(Leg {
                        how: how.to_string(),
                        ..Leg::new("", 1, at)
                    });
                }
                run = None;
                continue;
            }
            let new = run != Some((r#move.leg, how));
            if new {
                began = if run.is_some_and(|run| run.0 == r#move.leg) {
                    was
                } else {
                    0.0
                };
                run = Some((r#move.leg, how));
            }
            // ponytail: a crossing pressed at from where the ride is left says no "dismount";
            // a ride in a crossing's cell crosses it riding, so none is left there.
            // Python's `moves[at - 1]`, the last at the first.
            let before = moves[(at as usize + moves.len() - 1) % moves.len()];
            let off = if new {
                r#move.afoot && before.is_some_and(|before| !before.afoot)
            } else {
                out.last().is_some_and(|leg| leg.afoot)
            };
            let leg = Leg {
                how: how.to_string(),
                afoot: off,
                ..Leg::new(
                    EIGHTHS[py::modulo(r#move.key + self.lean, EIGHTHS.len() as i64) as usize],
                    py::ceil((r#move.along - began) / CELL - 1e-6)?.max(1),
                    at,
                )
            };
            if new || out.is_empty() {
                out.push(leg);
            } else {
                let last = out.len() - 1;
                out[last] = leg;
            }
            was = r#move.along;
        }
        Ok(Some(out))
    }
}

/// The goals as `Search.find`'s `reached` gives them for a body `wider` than the walker's: the
/// goal's cell a node lies in or within its reach of (`aimed`), and whether a way may end at a
/// node walked into by a key (`goal`). A body wider is as near a thing talked to that much
/// further from it. A goal walked onto is ridden onto, no nearer for the body.
struct Reached<'a> {
    search: &'a Search,
    goals: &'a IndexMap<Cell, Option<&'static str>>,
    stepped: &'a IndexSet<Cell>,
    reach: &'a IndexMap<Cell, f64>,
    /// `Search.behind`'s of these goals.
    pushes: &'a HashMap<(Cell, &'static str), (Point, Point)>,
    /// The goals of these a statue looks across.
    across: &'a HashSet<Cell>,
    fringe: IndexMap<Cell, Vec<Cell>>,
    wider: f64,
}

impl<'a> Reached<'a> {
    fn new(
        search: &'a Search,
        goals: &'a IndexMap<Cell, Option<&'static str>>,
        stepped: &'a IndexSet<Cell>,
        reach: &'a IndexMap<Cell, f64>,
        pushes: &'a HashMap<(Cell, &'static str), (Point, Point)>,
        across: &'a HashSet<Cell>,
        wider: f64,
    ) -> Result<Reached<'a>> {
        let out = py::ceil((ONTO + wider) / CELL)?;
        let mut fringe: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
        for &(gx, gz) in goals.keys() {
            for dx in -out..out + 1 {
                for dz in -out..out + 1 {
                    fringe.entry((gx + dx, gz + dz)).or_default().push((gx, gz));
                }
            }
        }
        Ok(Reached {
            search,
            goals,
            stepped,
            reach,
            pushes,
            across,
            fringe,
            wider,
        })
    }

    fn aimed(&self, point: Point) -> Result<Option<Cell>> {
        // The goal's cell a node lies in, or the nearest within its reach.
        let search = self.search;
        let cell = (search.cell_of)(point)?;
        if self.goals.contains_key(&cell) {
            return Ok(Some(cell));
        }
        // Python's `min` of `(off, cell)` tuples, the first of the least.
        let mut nearest: Option<(f64, Cell)> = None;
        for &other in self
            .fringe
            .get(&cell)
            .map_or(&[][..], |near| near.as_slice())
        {
            let off = off(point, (search.centre_of)(other));
            let reach = self.reach[&other]
                + if self.stepped.contains(&other) {
                    0.0
                } else {
                    self.wider
                };
            // Python's `off <= reach`, false for a NaN.
            if off.partial_cmp(&reach).is_none_or(Ordering::is_gt) {
                continue;
            }
            let nearer = match nearest {
                None => true,
                Some((least, cell)) => off < least || (off == least && other < cell),
            };
            if nearer {
                nearest = Some((off, other));
            }
        }
        Ok(nearest.map(|(_off, cell)| cell))
    }

    fn goal(&self, point: Point, key: i64) -> Result<bool> {
        let search = self.search;
        let lattice = &search.lattice;
        let Some(cell) = self.aimed(point)? else {
            return Ok(false);
        };
        if self.across.contains(&cell) {
            return Ok(false);
        }
        let face = self.goals[&cell];
        let mut spot = match face {
            None => search.spots.get(&cell),
            Some(face) => self.pushes.get(&(cell, face)),
        }
        .copied();
        // A ride's body ends as much further off a door, but behind a boulder has room.
        let mut far = SPOT + if face.is_none() { self.wider } else { 0.0 };
        if spot.is_none()
            && let Some(face) = face
            && let Some(&(ball, taken)) = search.balls.get(&(cell, face))
        {
            (spot, far) = (Some((ball, ball)), taken + self.wider);
        }
        if let Some((stand, door)) = spot {
            if py::hypot(point.0 - stand.0, point.1 - stand.1) > far {
                return Ok(false);
            }
            if key < 0 || key == CROSS {
                return Ok(true);
            }
            let toward = (door.0 - point.0).atan2(point.1 - door.1).to_degrees();
            let off = (py::modulo_f(lattice.bearing(key) - toward + 180.0, 360.0) - 180.0).abs();
            return Ok(off <= 45.0 + 1e-6);
        }
        let index = face.and_then(|face| EIGHTHS.iter().position(|&way| way == face));
        let Some(index) = index else {
            return Ok(true);
        };
        if key < 0 || key == CROSS {
            return Ok(true);
        }
        // The way walked last is the way faced: within an eighth of the way to face, the
        // person is before the player as the game counts it (80 degrees either side).
        let facing = py::modulo(search.turn * 90 + 45 * index as i64, 360);
        let off = (py::modulo_f(lattice.bearing(key) - facing as f64 + 180.0, 360.0) - 180.0).abs();
        Ok(off <= 45.0 + 1e-6)
    }
}

impl ground::Search for Search {
    fn find(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        closest: bool,
        hops: &Hops,
        through: Option<&IndexSet<Cell>>,
        surf: bool,
    ) -> Result<Option<Vec<Step>>> {
        Search::find(
            self, standing, stepped, r#box, start, goals, closest, hops, through, surf,
        )
    }

    fn legs(&self, way: &[Step], legs: &[Leg]) -> Result<Option<Vec<Leg>>> {
        Search::legs(self, way, legs)
    }

    fn faced(&self, way: &[Step]) -> Option<&'static str> {
        Search::faced(self, way)
    }

    fn push(
        &self,
        standing: &IndexSet<Cell>,
        stepped: &IndexSet<Cell>,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
        hops: &Hops,
        surf: bool,
        boulders: &Boulders,
    ) -> Result<Option<Vec<Step>>> {
        Search::push(
            self, standing, stepped, r#box, start, goals, hops, surf, boulders,
        )
    }

    fn pushed(&self, way: &[Step]) -> HashSet<i64> {
        Search::pushed(self, way)
    }

    fn stood(&self, standing: &IndexSet<Cell>) -> IndexSet<Cell> {
        Search::stood(self, standing)
    }
}

/// How long a way `Search.find` found is, in world units: its legs, a crossing none.
fn length(way: &[Step]) -> f64 {
    let found: Vec<Move> = way
        .iter()
        .map(|step| match step.moved {
            Some(moved) => Move::of(moved),
            None => Move::new(-1, -1, 0.0),
        })
        .collect();
    let mut sum = 0.0;
    for (at, r#move) in found.iter().enumerate() {
        if at + 1 == found.len() || found[at + 1].leg != r#move.leg {
            sum += r#move.along;
        }
    }
    sum
}

/// A way's points, each with the key walked into it, as `Lattice.search` gives them: each
/// with its `Move`, a leg a run along one key, a crossing a leg of its own.
pub fn moves(way: &[(Point, i64)]) -> Vec<(Point, Move)> {
    let mut out: Vec<(Point, Move)> = Vec::new();
    let (mut leg, mut along) = (-1, 0.0);
    for (at, &(point, key)) in way.iter().enumerate() {
        if at > 0 && (key != way[at - 1].1 || key == CROSS) {
            (leg, along) = (leg + 1, 0.0);
        }
        if at > 0 && key != CROSS {
            along += dist(way[at - 1].0, point);
        }
        out.push((point, Move::new(key, leg, along)));
    }
    out
}

/// A way as `Search.nodes` gives it: the cell each node lies in, and the nodes.
type Nodes = (Vec<Cell>, Vec<(Point, Move)>);

/// A cell's ledges, each cell with the cells it lands in, and their brinks (`brinks`).
type Leaps = (IndexMap<Cell, Vec<Cell>>, IndexMap<Cell, Vec<(Cell, Cell)>>);

/// Each cell behind one a ledge is jumped from, on the side away from where it lands, with
/// that cell and where it lands: a node in it within `REACH` of the cell jumps the ledge too
/// (`Search.find`). Not one beside it: past a ledge's end the face is rock. And each cell
/// between the two, with itself and where it lands: a body walked at a slant into the wall
/// along the ledge's top is pushed along it into such a cell, and from there walked back a
/// node to jump, "2 south, 1 north, 3 south" on Route 1 (sun_kukui_research_lab). Not those of a
/// jump over a shore, onto the water or off it (`shores`): that is no wall's top, and from them
/// ways at Brooklet Hill went a step more to the water, "7 southwest, 1 south, Lapras Paddle"
/// (sun_brooklet_hill_1).
pub(crate) fn brinks(
    ledges: &IndexMap<Cell, Vec<Cell>>,
    shores: &HashSet<(Cell, Cell)>,
) -> IndexMap<Cell, Vec<(Cell, Cell)>> {
    let mut brink: IndexMap<Cell, Vec<(Cell, Cell)>> = IndexMap::new();
    for (&(x, z), afters) in ledges {
        for &(to_x, to_z) in afters {
            let behind = (
                x - (to_x > x) as i64 + (to_x < x) as i64,
                z - (to_z > z) as i64 + (to_z < z) as i64,
            );
            brink
                .entry(behind)
                .or_default()
                .push(((x, z), (to_x, to_z)));
            if shores.contains(&((x, z), (to_x, to_z))) {
                continue;
            }
            let n = (to_x - x).abs().max((to_z - z).abs());
            for k in 1..n {
                let part = |whole: i64| {
                    py::round((whole * k) as f64 / n as f64).expect("a part of two cells apart")
                };
                let face = (x + part(to_x - x), z + part(to_z - z));
                brink.entry(face).or_default().push((face, (to_x, to_z)));
            }
        }
    }
    brink
}

/// A lattice laid half a node over from `laid`, along both the pad's up and its right
/// (`Search.aside`).
pub fn half_over(laid: &Lattice) -> Lattice {
    let (cos, sin) = (laid.up.cos(), laid.up.sin());
    let half = PITCH / 2.0;
    Lattice::new(
        (
            laid.start.0 + half * (cos - sin),
            laid.start.1 + half * (sin + cos),
        ),
        laid.level,
        laid.up,
        laid.walls.clone(),
        laid.under.clone(),
    )
}

/// `math.dist` of two points, which is `hypot` of the differences.
pub(crate) fn dist(p: Point, q: Point) -> f64 {
    py::hypot(p.0 - q.0, p.1 - q.1)
}

/// `Step(cell, (move,))`: one entry of state, as Python's, and the move (`Step.moved`).
fn moved(cell: Cell, r#move: Move) -> Step {
    Step {
        cell,
        state: vec![0],
        moved: Some((
            r#move.key,
            r#move.leg,
            r#move.along,
            r#move.afoot,
            r#move.push,
        )),
        standing: None,
    }
}

/// How far off a wall or a body a move keeps the player: their body's `radius`, or on the
/// first move of a player standing nearer than that, `stood` away, `EDGE` less.
fn keep(stood: Option<f64>, radius: f64) -> f64 {
    match stood {
        Some(stood) if stood < radius => stood - EDGE,
        _ => radius,
    }
}

/// Of a point's floors, the one nearest `was` within `STEP` of it, or None; `was` where they
/// are not known (`Lattice.under`).
fn floor(levels: Option<Vec<Level>>, was: Level) -> Option<Level> {
    let Some(levels) = levels else {
        return Some(was);
    };
    // Python's `min` of (apart, level) pairs: the first of the least.
    levels
        .into_iter()
        .map(|level| (apart(whole_range(level), whole_range(was)), level))
        .filter(|found| found.0 <= STEP as f64)
        .reduce(|least, found| if found < least { found } else { least })
        .map(|(_apart, level)| level)
}

/// How far a point lies outside the cell whose centre is `centre`, 0 inside it.
fn off(point: Point, centre: Point) -> f64 {
    py::hypot(
        more(0.0, (point.0 - centre.0).abs() - CELL / 2.0),
        more(0.0, (point.1 - centre.1).abs() - CELL / 2.0),
    )
}

/// Python's `min(a, b)` of two floats: `a` unless `b` is less.
pub(crate) fn less(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// Python's `max(a, b)` of two floats: `a` unless `b` is greater.
pub(crate) fn more(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// Python's `min` of floats, never empty here: the first of the least.
pub(crate) fn least(values: impl Iterator<Item = f64>) -> f64 {
    values.reduce(less).unwrap_or(f64::NAN)
}
