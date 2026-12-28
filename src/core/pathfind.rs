//! Pathfinding: the way on foot from one cell to another, round what cannot be walked, said as
//! its legs.
//!
//! Nothing here knows a game (ADR-0006). A map is cells, x east and z south; whether a cell can be
//! walked is the game's reading to answer, and a path is found inside a box of cells, since beyond
//! what the game has loaded a cell is assumed open and an unbounded search for a way round would
//! never end.
//!
//! A path is said as its **legs**, each a straight run: "5 east, 2 north". A player who cannot see
//! the map counts steps and turns, so a turn costs as much as a step (`TURN`): a way two steps
//! longer that saves three turns is the one taken. A player already walking one way turns if the
//! path starts another way, so going on straight costs nothing. A goal can ask to be reached facing
//! one way — the way to a door ends facing the door — and that settles a tie between two ways and
//! no more (`FACE`). A ledge is jumped down, one way only, and never climbed; a shore is jumped
//! either way (`over`). A step can carry a toll on top of its price, as going onto water to surf
//! does, and a leg a word to say it by: "Surf 12 south".
//!
//! Bound by:
//! - ADR-0013: a bearing's two ways a comma apart only under `pauses` (`pausing`).
//! - ADR-0024: a turn costs as much as a step, and of ways as cheap the one whose legs run longest
//!   first is said.
//! - ADR-0042: of ways as cheap, the one crossing fewest zones comes first (`fewest`).

use std::any::Any;
use std::cell::{Cell as Slot, RefCell};
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt;
use std::hash::Hash;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use indexmap::IndexMap;

use crate::core::words::{own, said};
use crate::games::common::field::climb::Held;
use crate::games::common::field::ride::DISMOUNT;
use crate::games::common::field::things::{TELEPORTER, bearing, kind_said};
use crate::py::{self, Error, Kind, Result};

pub type Cell = (i64, i64);

pub const NORTH: &str = "north";
pub const EAST: &str = "east";
pub const SOUTH: &str = "south";
pub const WEST: &str = "west";
/// A step each way, in the order the search tries them.
pub const STEPS: [(&str, Cell); 4] = [
    (NORTH, (0, -1)),
    (EAST, (1, 0)),
    (SOUTH, (0, 1)),
    (WEST, (-1, 0)),
];
/// A step to a cell touching at a corner, taken only where `find`'s `slants` allows it.
pub const DIAGONALS: [(&str, Cell); 4] = [
    ("north-east", (1, -1)),
    ("south-east", (1, 1)),
    ("south-west", (-1, 1)),
    ("north-west", (-1, -1)),
];
pub const WAYS: [(&str, Cell); 8] = [
    STEPS[0],
    STEPS[1],
    STEPS[2],
    STEPS[3],
    DIAGONALS[0],
    DIAGONALS[1],
    DIAGONALS[2],
    DIAGONALS[3],
];
/// Clockwise, a quarter turn apart.
pub const COMPASS: [&str; 4] = [NORTH, EAST, SOUTH, WEST];
pub const AHEAD: &str = "ahead";
pub const BEHIND: &str = "behind";
pub const LEFT: &str = "left";
/// The ways of a player's own frame, as a player heading one way is told them (`facing`).
pub const RIGHT: &str = "right";

pub const STEP: i64 = 2;
/// What a turn costs: a step's worth.
pub const TURN: i64 = 2;
/// How many cells `cover` tries before giving up, about half a second: Sootopolis Gym's biggest
/// room of thin ice, 78 tiles round three blocks of floor, is crossed in a few hundred.
pub const COVER_LIMIT: i64 = 20_000;
/// What arriving facing another way than the goal asks costs: half a step, less than anything
/// else can differ by, so it only chooses between ways that are otherwise the same.
pub const FACE: i64 = 1;

/// `COMPASS.index(way)`, which raises where `way` is none of the four.
#[track_caller]
fn compass_index(way: &str) -> Result<i64> {
    match COMPASS.iter().position(|&known| known == way) {
        Some(at) => Ok(at as i64),
        None => Err(Error::value("tuple.index(x): x not in tuple")),
    }
}

/// `STEPS[way]`, which raises where `way` is none of the four.
#[track_caller]
pub fn step_of(way: &str) -> Result<Cell> {
    match STEPS.iter().find(|(known, _)| *known == way) {
        Some(&(_, step)) => Ok(step),
        None => Err(Error::key(py::repr(way))),
    }
}

/// The cells a search may walk: west to east and north to south, both ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Box {
    pub west: i64,
    pub north: i64,
    pub east: i64,
    pub south: i64,
}

impl Box {
    pub fn holds(&self, cell: Cell) -> bool {
        self.west <= cell.0 && cell.0 <= self.east && self.north <= cell.1 && cell.1 <= self.south
    }

    /// The smallest box holding every cell, `margin` cells wider each way.
    pub fn around(cells: impl IntoIterator<Item = Cell>, margin: i64) -> Result<Box> {
        let held: Vec<Cell> = cells.into_iter().collect();
        let xs: Vec<i64> = held.iter().map(|cell| cell.0).collect();
        let zs: Vec<i64> = held.iter().map(|cell| cell.1).collect();
        let (Some(west), Some(north), Some(east), Some(south)) = (
            xs.iter().min(),
            zs.iter().min(),
            xs.iter().max(),
            zs.iter().max(),
        ) else {
            return Err(Error::value("min() iterable argument is empty"));
        };
        Ok(Box {
            west: west - margin,
            north: north - margin,
            east: east + margin,
            south: south + margin,
        })
    }

    /// This box cut down to the part inside `other`.
    pub fn within(&self, other: Box) -> Box {
        Box {
            west: self.west.max(other.west),
            north: self.north.max(other.north),
            east: self.east.min(other.east),
            south: self.south.min(other.south),
        }
    }
}

/// One straight run of a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leg {
    pub direction: &'static str,
    pub steps: i64,
    /// Where along the path the leg ends: the index of its last cell.
    pub end: i64,
    /// What the leg is walked with, said before it: "Surf". "" on foot.
    pub how: String,
    /// The eighths past its quarter the pad's up will walk where the leg starts, as Sun's camera
    /// regions give it, which the leg is said by (`way`); None, by the camera now.
    pub lean: Option<i64>,
    /// The handholds climbed in place before and after it, where it is the climbing walls'
    /// subclass `Held`: None for a plain `Leg`. A field here, as Python's `isinstance(leg, Held)`
    /// is `held.is_some()`, so a list of legs can hold both.
    pub held: Option<Held>,
    /// Whether it is the vines' subclass `Vined`, the step that grabs a vine and its ride:
    /// Python's `isinstance(leg, Vined)`.
    pub vined: bool,
    /// Whether it is the pasture's subclass `GotOff`, getting off the ridden Pokémon as a leg of
    /// its own, "dismount": B puts the player beside it, and they walk on from there.
    pub got_off: bool,
    /// Whether it is Sun's lattice's subclass `Afoot` (`sm.field.lattice`), the first leg walked
    /// once a ride is left, got off where the player stands: "dismount, 5 north". Python's
    /// `isinstance(leg, Afoot)`.
    pub afoot: bool,
    /// Whether it is the teleporters' subclass `Teleported`: Python's `isinstance(leg,
    /// Teleported)`. A teleport, the step from a teleporter to where it puts the player, as a leg
    /// of its own: "6 north, teleporter, 2 east". Nothing is said as the player stands on the
    /// teleporter: the game is moving them, and the leg after it is said where it puts them
    /// (spike 258).
    pub teleported: bool,
    /// Where it is the crossings' subclass `Crossed`, a crossing as a leg of its own, its
    /// `faced`: whether the leg before it walks the way to face it (`cross`). None for any other
    /// leg: Python's `isinstance(leg, Crossed)` is `crossed.is_some()`.
    pub crossed: Option<bool>,
    /// Where it is the arrows' subclass `Pushed` (`arrow`), its `drift`: a push the game makes as
    /// one event, from the tile to where it lets the player go, as a spin tile of Team Rocket's
    /// Castle's (`sm.field.castle`): "arrow pushes 5 west 3 north". Nothing is said while it
    /// carries them. None for any other leg: Python's `isinstance(leg, Pushed)` is
    /// `pushed.is_some()`.
    pub pushed: Option<Cell>,
    /// Whether it is the teleporters' subclass `Returned` (`teleport`): Python's `isinstance(leg,
    /// Returned)`. Out of the room by a teleporter and back by the one it leads to, which leaves
    /// the player standing on it: "through the teleporter and back, 4 west". The warp leaves the
    /// way, and P gives the rest of it again from there.
    pub returned: bool,
}

impl Leg {
    /// A leg on foot; `how` is set with `..Leg::new(...)`.
    pub fn new(direction: &'static str, steps: i64, end: i64) -> Self {
        Leg {
            direction,
            steps,
            end,
            how: String::new(),
            lean: None,
            held: None,
            vined: false,
            got_off: false,
            afoot: false,
            teleported: false,
            crossed: None,
            pushed: None,
            returned: false,
        }
    }

    /// Whether it is none of the subclasses above: Python's `type(leg) is Leg`.
    pub fn plain(&self) -> bool {
        self.held.is_none()
            && !self.vined
            && !self.got_off
            && !self.afoot
            && !self.teleported
            && self.crossed.is_none()
            && self.pushed.is_none()
            && !self.returned
    }

    /// Where it is a `traversal.Leap`, a leg a traversal carries the player across in one move,
    /// a vine's or a teleporter's, its class's `more`: the message saying how many more there
    /// are, "then 3 more teleporters". None for any other leg: Python's `isinstance(leg, Leap)`
    /// is `more().is_some()`.
    pub fn more(&self) -> Option<&'static str> {
        if self.vined {
            Some("p-more-vines")
        } else if self.teleported {
            Some("p-more-teleporters")
        } else {
            None
        }
    }
}

impl fmt::Display for Leg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(held) = &self.held {
            return write!(f, "{}", held.said(self));
        }
        if self.vined {
            // `Vined.__str__`: the way faced to grab the vine, and what its ride does.
            return write!(
                f,
                "{}",
                own(
                    "p-vine",
                    &[
                        ("way", &way_with(self.direction, self.lean)),
                        ("how", &said("how", &self.how)),
                    ]
                )
            );
        }
        if self.got_off {
            // `GotOff.__str__`.
            return write!(f, "{}", said("how", &self.how));
        }
        if self.afoot {
            // `Afoot.__str__`: the plain leg's words after "dismount". The game names no such
            // thing.
            let plain = Leg {
                afoot: false,
                ..self.clone()
            };
            return write!(f, "{}, {plain}", said("how", DISMOUNT));
        }
        if self.teleported {
            // `Teleported.__str__`.
            return write!(f, "{}", kind_said(TELEPORTER));
        }
        if let Some(drift) = self.pushed {
            // `Pushed.__str__`.
            let bearing = bearing((0, 0), drift).map_err(|_error| fmt::Error)?;
            return write!(f, "{}", own("p-arrow", &[("bearing", &bearing)]));
        }
        if self.returned {
            // `Returned.__str__`.
            return write!(f, "{}", own("p-out-and-back", &[]));
        }
        if let Some(faced) = self.crossed {
            // `Crossed.__str__`.
            if faced || self.direction.is_empty() {
                return write!(f, "{}", self.how);
            }
            return write!(
                f,
                "{}",
                own(
                    "p-face",
                    &[
                        ("way", &way_with(self.direction, self.lean)),
                        ("then", &self.how)
                    ]
                )
            );
        }
        if !self.how.is_empty() {
            return write!(
                f,
                "{}",
                own(
                    "leg-with",
                    &[
                        ("how", &said("how", &self.how)),
                        ("steps", &self.steps),
                        ("way", &way_with(self.direction, self.lean)),
                    ],
                )
            );
        }
        write!(
            f,
            "{}",
            own(
                "steps",
                &[
                    ("count", &self.steps),
                    ("way", &way_with(self.direction, self.lean))
                ]
            )
        )
    }
}

/// `_SLANTS.get(step)`: a one-cell diagonal step -> its name, which `legs` says it by: `towards`
/// has no word for it.
fn slant(step: Cell) -> Option<&'static str> {
    DIAGONALS
        .iter()
        .find(|(_, known)| *known == step)
        .map(|&(name, _)| name)
}

/// What a step can change on the way besides where the player is, the game's to say (`find`'s
/// `through`): whether they ride a Pokémon, hold a vine, how far each of Fortree Gym's rotating doors
/// has turned, the floor they walk on.
pub type State = Vec<i64>;

/// A `Move` of Sun's lattice as a step holds it, `(key, leg, along, afoot, push)`: the lattice is
/// a game's, which this module does not import (ADR-0006's order).
pub type Moved = (i64, i64, f64, bool, bool);

/// A game's own object as a step holds it, which this module does not know (ADR-0006's order): two
/// are equal only where they are one object.
#[derive(Debug, Clone)]
pub struct Kept(pub Arc<dyn Any + Send + Sync>);

impl PartialEq for Kept {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// One cell of a way, with the state the player is in there (`State`).
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub cell: Cell,
    pub state: State,
    /// Python's `state[0]` where it is a `Move` of Sun's lattice (`sm.field.lattice.Search`), which
    /// a state of ints cannot hold: there `state` is one entry, as Python's `(move,)` is, and
    /// the move is here. None for every way a search over cells finds.
    pub moved: Option<Moved>,
    /// Python's `Standing` in `state`, where the big boulders stand there (`boulder.Pushing`):
    /// `state` has how many pushes the way has made by then in its place, and this is which
    /// (`Standing::of`).
    pub standing: Option<Kept>,
}

/// Where a search stands: a cell, the way the player came into it ("" at the start), and their
/// state there.
type Node<'a> = (Cell, &'a str, State);
/// Where every goal leads once facing its way is paid for.
const ARRIVED: Node<'static> = ((0, 0), "arrived", Vec::new());

/// `threading.Event`: a flag one thread sets and others look at, or wait on.
#[derive(Default)]
pub struct Event {
    set: Mutex<bool>,
    changed: Condvar,
}

impl Event {
    pub fn new() -> Self {
        Event::default()
    }

    pub fn set(&self) {
        *self.set.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.changed.notify_all();
    }

    pub fn is_set(&self) -> bool {
        *self.set.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Wait up to `timeout` seconds; whether the flag is set.
    pub fn wait(&self, timeout: f64) -> bool {
        let set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        let (set, _) = self
            .changed
            .wait_timeout_while(set, Duration::from_secs_f64(timeout), |set| !*set)
            .unwrap_or_else(PoisonError::into_inner);
        *set
    }
}

thread_local! {
    /// `_stops.flag`: this thread's searches are given up once it is set (`stopping`).
    static STOPS: RefCell<Option<Arc<dyn Stop>>> = const { RefCell::new(None) };
}

/// What gives up a thread's searches once it is set (`stopping`): a `threading.Event`.
pub trait Stop: Send + Sync {
    fn is_set(&self) -> bool;
}

impl Stop for Event {
    fn is_set(&self) -> bool {
        Event::is_set(self)
    }
}

/// A `Stop` set once `clock` reaches `at`: for a search on the main loop, which nothing
/// else is awake to stop.
pub struct Deadline {
    pub clock: Arc<dyn Fn() -> f64 + Send + Sync>,
    pub at: f64,
}

impl Stop for Deadline {
    fn is_set(&self) -> bool {
        (self.clock)() >= self.at
    }
}

/// Give up every search this thread makes, raising `StoppedError`, once `flag` is set: P's
/// searches run on a thread of their own, which nothing else can stop. None gives up none.
pub fn stopping(flag: Option<Arc<dyn Stop>>) {
    STOPS.with(|stops| *stops.borrow_mut() = flag);
}

/// Raise `StoppedError` where this thread's searches have been given up (`stopping`): every
/// search looks, at each place it goes on from.
pub fn check_stopped() -> Result<()> {
    let set = STOPS.with(|stops| stops.borrow().as_ref().is_some_and(|flag| flag.is_set()));
    if set {
        return Err(Error::new(Kind::StoppedError, ""));
    }
    Ok(())
}

/// `find`'s arguments after `box`, each as the Python defaults it: pass what differs with
/// `..Options::default()`. A callable that is None is the Python's default lambda.
pub struct Options<'a> {
    pub heading: &'a str,
    pub ledge: Option<&'a dyn Fn(Cell) -> Result<Option<&'static str>>>,
    pub toll: Option<&'a dyn Fn(Cell, Cell) -> Result<i64>>,
    pub closest: bool,
    pub joined: Option<&'a dyn Fn(Cell, Cell) -> Result<bool>>,
    pub state: State,
    pub through: Option<&'a dyn Fn(&[i64], Cell, Cell) -> Result<Option<State>>>,
    pub over: Option<&'a dyn Fn(Cell) -> Result<bool>>,
    pub arrives: Option<&'a dyn Fn(Cell, &[i64]) -> Result<bool>>,
    pub carry: Option<&'a dyn Fn(Cell, &[i64]) -> Result<Option<&'static str>>>,
    pub slants: Option<&'a dyn Fn(Cell, Cell) -> Result<bool>>,
    pub slide: Option<&'a dyn Fn(Cell) -> Result<bool>>,
    pub stops: Option<&'a dyn Fn(Cell, &[i64]) -> Result<bool>>,
    pub leap: Option<&'a dyn Fn(&[i64], Cell) -> Option<Cell>>,
    pub hop: Option<&'a dyn Fn(&[i64], Cell) -> Result<Vec<Cell>>>,
    pub straight: bool,
    pub diagonal: bool,
    pub pressed: bool,
    pub part: Option<&'a dyn Fn(Cell) -> Result<i64>>,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options {
            heading: "",
            ledge: None,
            toll: None,
            closest: false,
            joined: None,
            state: Vec::new(),
            through: None,
            over: None,
            arrives: None,
            carry: None,
            slants: None,
            slide: None,
            stops: None,
            leap: None,
            hop: None,
            straight: true,
            diagonal: false,
            pressed: false,
            part: None,
        }
    }
}

/// The way `going` is, as `WAYS` holds it, or "" where it is none of the eight: no way at all.
fn any_way(going: &str) -> &'static str {
    WAYS.iter()
        .find(|(way, _)| *way == going)
        .map(|&(way, _)| way)
        .unwrap_or("")
}

/// What `functools.cache` makes of a callable: asked once for each argument. A call that raises
/// is not remembered.
struct Cached<K, V>(RefCell<HashMap<K, V>>);

impl<K: Hash + Eq, V: Copy> Cached<K, V> {
    fn new() -> Self {
        Cached(RefCell::new(HashMap::new()))
    }

    fn get(&self, key: K, compute: impl FnOnce() -> Result<V>) -> Result<V> {
        let known = self.0.borrow().get(&key).copied();
        if let Some(value) = known {
            return Ok(value);
        }
        let value = compute()?;
        self.0.borrow_mut().insert(key, value);
        Ok(value)
    }
}

/// A place in the frontier. `heapq` orders its entries as tuples, and the third is a count no two
/// share, so the order is total and any min-heap pops the entries in the order `heapq` does.
struct Entry<'a> {
    key: (i64, i64, i64),
    node: Node<'a>,
}

impl PartialEq for Entry<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Entry<'_> {}

impl PartialOrd for Entry<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        Reverse(self.key).cmp(&Reverse(other.key))
    }
}

/// The cheapest path from `start` to any of `goals`, both ends included, each cell with the
/// player's state there, or None when none can be walked inside `box`; with `closest`, the
/// cheapest path to the cell nearest the goals of all those it can reach instead, which is
/// `start` alone where none is nearer, and whether it got there is whether it ends in `goals`.
/// `state` is the player's at `start`, and a jump's cells have the state it starts with, which
/// a jump keeps. Its callers read the state the search found rather than walk the way again,
/// and a caller wanting the cells takes them from it (`cells`). `goals` maps each cell to the
/// way the player should face on it, or None for any way. `start` is never asked about: the
/// player is already standing on it. Nor is a goal: a door is walked round on the way to
/// anything else, and into when it is the goal. `heading` is the way the player is walking, ""
/// when that is not known.
///
/// `ledge` says which way a cell goes down, or None. A cell that cannot be walked is a ledge,
/// crossed that way only, from the cell before it to the cell after, which must be walkable,
/// and never stood on; it is in the path all the same, so each cell is a step from the last. A
/// cell that can is a slope, stepped onto, along and off only the way it goes down. `over` says
/// which cells that cannot be walked are crossed as a ledge is, but either way: the strip of
/// shore Surf jumps the player over, getting on the water and off it. `carry` says which way a
/// cell stood in with `state` carries the player, a current, or a belt on its floor: entered any
/// way, and left only that way, a cell at a time, unless the cell that way cannot be walked. The
/// player does not turn there, so the turns it
/// makes cost nothing. `slide` says which cells are ice: entered any way, and left only the way
/// the player came in, unless the cell that way cannot be walked, where they stop and step off
/// any way; a goal is reached only where a slide stops. A slide entered diagonally goes on so
/// where `slants` allows each step, X and Y's ice. `slants` says whether a step between
/// two cells that touch only at a corner can be taken, where both can be walked: Santalune
/// Gym's floor is a web whose strands run so, the cells beside them walls (`DIAGONALS`). A
/// diagonal step costs a step, is a turn like any change of way, and is never taken off a
/// current.
///
/// `toll` is what a move from one cell to the next costs on top of its steps and turns, and
/// `joined` whether a step between two cells side by side can be taken at all: one off a
/// platform onto the ground far below cannot, where both cells can be stood in.
///
/// `through` is what a step does to `state`: the state after it, or None where it cannot be
/// taken. Fortree Gym's doors turn as an arm is walked into, and whether the next can be depends
/// on how each has turned, so the search is over every way they can be turned on the way as
/// well. Which floor the player is on is such a state too, where one floor lies over another,
/// and `arrives` says whether a cell stood on with `state` is on the goals' floor: a goal is
/// reached only there, not on the floor above it, and with `closest` the nearest cell on it
/// comes before any nearer on another. `stops`
/// says whether the player can stop on a cell with `state` at all, every one where it is None:
/// one a grind rail is carrying them along cannot, nor a vine's they hold, and no way ends
/// there, at a goal or short of one. With Shalour Gym's centre shut, P to the gym leader's spot
/// said "grind the rail 5 west, then can't continue", the cell 5 along a rail of 14 being the
/// nearest the centre (spike 247).
///
/// `leap` says where the player in a cell with `state` is carried in one move, or None: there,
/// and nowhere else, the one move from it, a step's worth and a turn, with no way of its own and
/// through `through` for its state. A vine in Coumarine Gym, grabbed from beside it, carries the
/// player up or down a level or across a gap, landing beside its other end (spike 250). `hop`
/// says where else the player in a cell with `state` can be put in one move, besides the steps
/// from it: a crossing, pressed A at, puts them past a fence (`cross`). A hop costs a step for
/// each cell it puts them on, so the estimate never overstates it, and has no way of its own.
///
/// A* over (cell, heading), since a turn has a price and the same cell entered two ways is two
/// different places to go on from. The estimate is the distance to the goals' box, which never
/// overstates, so the first goal reached is the cheapest; the search goes on from every place
/// no dearer, so it knows every cheapest way into each, and says the one `_chosen`'s rule
/// picks, whatever order it went in. `straight` says the way is no
/// shorter than that distance; where `leap` can carry the player further than its price, as a
/// teleporter across Laverre Gym does for four, it is False, and the search goes by cost alone.
/// `diagonal` says a step can be diagonal (`slants`), closing one cell each way for a step's
/// price, so the estimate counts the further of the two alone: counting both, it overstated, and
/// a way across Santalune Gym's web or along Lumiose's slanted streets might not have been the
/// cheapest. `pressed` prices a slide by the press that starts it, the cells after its first
/// free, and the search then goes by cost alone: on X and Y's ice, counted by its cells, a way
/// to Frost Cavern's ball at (69, 69) of eleven slides, six of a cell, came cheaper than the
/// walkthroughs' four.
///
/// `part` says which zone a cell is in, where the map has several: of the cheapest ways, `_chosen`
/// keeps the ones crossing into another fewest times (ADR-0042).
pub fn find(
    start: Cell,
    goals: &IndexMap<Cell, Option<&'static str>>,
    walkable: &dyn Fn(Cell) -> Result<bool>,
    r#box: Box,
    options: &Options,
) -> Result<Option<Vec<Step>>> {
    let Options {
        heading,
        ledge,
        toll,
        closest,
        joined,
        state,
        through,
        over,
        arrives,
        carry,
        slants,
        slide,
        stops,
        leap,
        hop,
        straight,
        diagonal,
        pressed,
        part,
    } = options;
    if goals.is_empty() {
        return Ok(None);
    }
    let reach = Box::around(goals.keys().copied(), 0)?;
    let open_cells: Cached<Cell, bool> = Cached::new();
    // Every step asks whether its cells are slopes, what it costs and whether it can be taken,
    // and a search through Fortree Gym's doors takes each step once for every way they stand, so
    // each is worked out once.
    let down_cache: Cached<Cell, Option<&'static str>> = Cached::new();
    let over_cache: Cached<Cell, bool> = Cached::new();
    let toll_cache: Cached<(Cell, Cell), i64> = Cached::new();
    let joined_cache: Cached<(Cell, Cell), bool> = Cached::new();
    let carry_cache: Cached<(Cell, State), Option<&'static str>> = Cached::new();
    let slants_cache: Cached<(Cell, Cell), bool> = Cached::new();
    let slide_cache: Cached<Cell, bool> = Cached::new();
    let down = |cell: Cell| {
        down_cache.get(cell, || match ledge {
            Some(ledge) => ledge(cell),
            None => Ok(None),
        })
    };
    let over = |cell: Cell| {
        over_cache.get(cell, || match over {
            Some(over) => over(cell),
            None => Ok(false),
        })
    };
    let toll = |cell: Cell, step: Cell| {
        toll_cache.get((cell, step), || match toll {
            Some(toll) => toll(cell, step),
            None => Ok(0),
        })
    };
    let joined = |cell: Cell, step: Cell| {
        joined_cache.get((cell, step), || match joined {
            Some(joined) => joined(cell, step),
            None => Ok(true),
        })
    };
    let carry = |cell: Cell, state: &[i64]| {
        carry_cache.get((cell, state.to_vec()), || match carry {
            Some(carry) => carry(cell, state),
            None => Ok(None),
        })
    };
    let slants = |cell: Cell, step: Cell| {
        slants_cache.get((cell, step), || match slants {
            Some(slants) => slants(cell, step),
            None => Ok(false),
        })
    };
    let slide = |cell: Cell| {
        slide_cache.get(cell, || match slide {
            Some(slide) => slide(cell),
            None => Ok(false),
        })
    };

    let arrives = |cell: Cell, state: &[i64]| -> Result<bool> {
        match arrives {
            Some(arrives) => arrives(cell, state),
            None => Ok(true),
        }
    };

    let estimate = |cell: Cell| -> i64 {
        STEP * ((reach.west - cell.0).max(0).max(cell.0 - reach.east)
            + (reach.north - cell.1).max(0).max(cell.1 - reach.south))
    };

    let left = |cell: Cell| -> i64 {
        // The least the way on can cost: a step a cell, a diagonal closing one each way.
        if !*straight || *pressed {
            return 0;
        }
        if !*diagonal {
            return estimate(cell);
        }
        STEP * (reach.west - cell.0)
            .max(0)
            .max(cell.0 - reach.east)
            .max(reach.north - cell.1)
            .max(cell.1 - reach.south)
    };

    let can_walk = |cell: Cell| {
        open_cells.get(cell, || {
            if !r#box.holds(cell) {
                return Ok(false);
            }
            Ok(goals.contains_key(&cell) || walkable(cell)?)
        })
    };

    let first: Node = (start, heading, state.clone());
    let mut spent: HashMap<Node, i64> = HashMap::from([(first.clone(), 0)]);
    let mut came: HashMap<Node, Vec<Node>> = HashMap::new();
    let mut done: HashSet<Node> = HashSet::new();
    let mut order: i64 = 0;
    let mut frontier: BinaryHeap<Entry> = BinaryHeap::new();
    frontier.push(Entry {
        key: (left(start), 0, order),
        node: first.clone(),
    });
    order += 1;
    // Every place the player could stop, for a way that falls short to end on the one on the
    // goals' floor first, then nearest the goals, then cheapest: the floor under a thing is not
    // beside it.
    let mut stopped: Vec<(bool, i64, Node)> = vec![(!arrives(start, state)?, 0, first.clone())];
    // Python's `math.inf`: none found yet.
    let mut best: Option<i64> = None;
    while let Some(Entry { key, node }) = frontier.pop() {
        check_stopped()?;
        let priced = key.0;
        if best.is_some_and(|best| priced > best) {
            break;
        }
        if node == ARRIVED {
            // Every place as cheap as the way found is gone on from, so each of them knows every
            // way into it that costs no more: the way said is then the same whatever order the
            // search went in (`_chosen`).
            best = Some(spent[&ARRIVED]);
            continue;
        }
        if done.contains(&node) {
            continue;
        }
        done.insert(node.clone());
        let (cell, going, now) = (node.0, node.1, &node.2);
        let cost = spent[&node];
        let way = any_way(going);
        let sliding = if !way.is_empty() && slide(cell)? {
            way
        } else {
            ""
        };
        // A player sliding on ice is past a cell before they can stop on it, and one riding a
        // rail past each of its cells (`stops`).
        let past = ahead(cell, sliding, &can_walk, &slants)?.is_some();
        if !past
            && match stops {
                None => true,
                Some(stops) => stops(cell, now)?,
            }
        {
            if *closest {
                stopped.push((!arrives(cell, now)?, cost, node.clone()));
            }
            if let Some(&face) = goals.get(&cell)
                && arrives(cell, now)?
            {
                let arrived = cost
                    + if face.is_some_and(|way| way != going) {
                        FACE
                    } else {
                        0
                    };
                relax(
                    &mut spent,
                    &mut came,
                    ARRIVED,
                    arrived,
                    &node,
                    &mut frontier,
                    0,
                    &mut order,
                )?;
            }
        }
        let carried = carry(cell, now)?;
        onward(
            cell,
            now,
            &can_walk,
            &r#box,
            &down,
            &over,
            &joined,
            &carry,
            *through,
            &slants,
            sliding,
            *leap,
            *hop,
            &mut |direction, step, steps, after| {
                let onward: Node = (step, direction, after);
                // Python's `going != direction != carried`: both inequalities, chained.
                let turn = if !going.is_empty() && going != direction && carried != Some(direction)
                {
                    TURN
                } else {
                    0
                };
                let slid = *pressed && !sliding.is_empty() && direction == sliding;
                let price = cost + if slid { 0 } else { STEP * steps } + turn + toll(cell, step)?;
                relax(
                    &mut spent,
                    &mut came,
                    onward,
                    price,
                    &node,
                    &mut frontier,
                    left(step),
                    &mut order,
                )
            },
        )?;
    }
    if spent.contains_key(&ARRIVED) {
        let chosen = chosen(&came, &first, &ARRIVED, *part)?;
        return Ok(Some(back(&chosen, &chosen[&ARRIVED])));
    }
    if !*closest {
        return Ok(None);
    }
    let gap = gap_of(goals.keys().copied());
    // `min` keeps the first of equals, so a later node replaces it only by being less, and
    // between equal gaps and costs the states themselves are compared, as tuples.
    let mut end: Option<(bool, i64, i64, &Node)> = None;
    for (off, cost, node) in &stopped {
        let candidate = (*off, gap(node.0), *cost, node);
        if end.as_ref().is_none_or(|end| candidate < *end) {
            end = Some(candidate);
        }
    }
    let end = end.expect("the start is a place the player could stop").3;
    Ok(Some(back(&chosen(&came, &first, end, *part)?, end)))
}

/// How many steps a cell is from the nearest of `goals`, walls aside. The box round them is
/// no measure of it: the shore round a pond holds the pond, and every cell of it, nowhere near
/// a shore, was as near as the shore itself (or_water_pathfinding_weirdness).
///
/// Python's is `_gap`, which hands back a function it caches; this one caches in a map of its
/// own. Python's `math.inf` before any row is measured is `i64::MAX`: `goals` is never empty.
fn gap_of(goals: impl IntoIterator<Item = Cell>) -> impl Fn(Cell) -> i64 {
    let mut rows: IndexMap<i64, Vec<i64>> = IndexMap::new();
    for (x, z) in goals {
        rows.entry(z).or_default().push(x);
    }
    for xs in rows.values_mut() {
        xs.sort();
    }
    let cache: RefCell<HashMap<Cell, i64>> = RefCell::new(HashMap::new());
    move |cell: Cell| {
        if let Some(&known) = cache.borrow().get(&cell) {
            return known;
        }
        let (x, z) = cell;
        let mut nearest = i64::MAX;
        for (&row, xs) in &rows {
            if (row - z).abs() < nearest {
                let i = xs.partition_point(|&known| known < x);
                let across = [i.wrapping_sub(1), i]
                    .into_iter()
                    .filter(|&j| j < xs.len())
                    .map(|j| (xs[j] - x).abs())
                    .min()
                    .expect("a row has a cell");
                nearest = nearest.min((row - z).abs() + across);
            }
        }
        cache.borrow_mut().insert(cell, nearest);
        nearest
    }
}

/// Note a way into `onward` from `node` at `price`: the cheapest yet, or as cheap as the
/// cheapest, which is kept beside it.
#[allow(clippy::too_many_arguments)]
fn relax<'a>(
    spent: &mut HashMap<Node<'a>, i64>,
    came: &mut HashMap<Node<'a>, Vec<Node<'a>>>,
    onward: Node<'a>,
    price: i64,
    node: &Node<'a>,
    frontier: &mut BinaryHeap<Entry<'a>>,
    left: i64,
    order: &mut i64,
) -> Result<()> {
    match spent.get(&onward).copied() {
        Some(was) if price >= was => {
            if price == was {
                let into = came
                    .get_mut(&onward)
                    .ok_or_else(|| Error::key(format!("{onward:?}")))?;
                if !into.contains(node) {
                    into.push(node.clone());
                }
            }
        }
        _ => {
            spent.insert(onward.clone(), price);
            came.insert(onward.clone(), vec![node.clone()]);
            frontier.push(Entry {
                key: (price + left, left, *order),
                node: onward,
            });
            *order += 1;
        }
    }
    Ok(())
}

/// The way from `first` to `end` among the cheapest, as `_back` reads it: of those crossing
/// fewest zones where `part` says each cell's (`_fewest`), and then at each place, on the way
/// the player is going where a cheapest way goes on so, and else the way a cheapest way goes on
/// straight furthest, the first of `STEPS` and `DIAGONALS` where two go as far. So of ways that
/// cost the same P says the one whose legs run longest first, "5 east, 2 north", by a rule of
/// its own rather than the order the search went in: any search that finds every cheapest way
/// into each place says the same way.
fn chosen<'a>(
    came: &HashMap<Node<'a>, Vec<Node<'a>>>,
    first: &Node<'a>,
    end: &Node<'a>,
    part: Option<&dyn Fn(Cell) -> Result<i64>>,
) -> Result<HashMap<Node<'a>, Node<'a>>> {
    // A set only tested and iterated to fill lists each of which `min` reads whole.
    let mut on: HashSet<Node> = HashSet::from([end.clone()]);
    let mut todo: Vec<Node> = vec![end.clone()];
    while let Some(one) = todo.pop() {
        for was in came.get(&one).into_iter().flatten() {
            if !on.contains(was) {
                on.insert(was.clone());
                todo.push(was.clone());
            }
        }
    }
    let mut onward: HashMap<Node, Vec<Node>> = HashMap::new();
    for node in &on {
        for was in came.get(node).into_iter().flatten() {
            onward.entry(was.clone()).or_default().push(node.clone());
        }
    }
    if let Some(part) = part {
        onward = fewest(came, &onward, end, part)?;
    }

    // How far a cheapest way goes on straight from `one`, the way it was entered.
    let run = |one: &Node<'a>| -> i64 {
        let mut one = one.clone();
        let mut out = 1;
        loop {
            let straight = onward
                .get(&one)
                .into_iter()
                .flatten()
                .filter(|next| next.1 == one.1 && !one.1.is_empty())
                .min();
            match straight {
                None => return out,
                Some(next) => {
                    one = next.clone();
                    out += 1;
                }
            }
        }
    };
    let order = |way: &str| -> i64 {
        STEPS
            .iter()
            .chain(DIAGONALS.iter())
            .position(|(known, _)| *known == way)
            .map_or(0, |i| i as i64)
    };

    let mut out: HashMap<Node, Node> = HashMap::new();
    let mut node = first.clone();
    while node != *end {
        let going = node.1;
        let ahead = onward
            .get(&node)
            .ok_or_else(|| Error::key(format!("{node:?}")))?
            .iter()
            .min_by(|a, b| {
                let key = |one: &Node<'a>| ((one.1 != going), -run(one), order(one.1), one.clone());
                key(a).cmp(&key(b))
            })
            .expect("a cheapest way goes on from each place on it")
            .clone();
        out.insert(ahead.clone(), node);
        node = ahead;
    }
    Ok(out)
}

/// `onward` cut to the steps of the ways into `end` that cross from one zone into another
/// fewest times, counted back from `end`, a place once every step on from it is counted. Of
/// ways as cheap through the Safari Zone, the one that keeps to a quarter (ADR-0042).
fn fewest<'a>(
    came: &HashMap<Node<'a>, Vec<Node<'a>>>,
    onward: &HashMap<Node<'a>, Vec<Node<'a>>>,
    end: &Node<'a>,
    part: &dyn Fn(Cell) -> Result<i64>,
) -> Result<HashMap<Node<'a>, Vec<Node<'a>>>> {
    let crossed = |was: &Node, node: &Node| -> Result<i64> {
        Ok(i64::from(*node != ARRIVED && part(was.0)? != part(node.0)?))
    };

    let mut fewest: HashMap<Node, i64> = HashMap::from([(end.clone(), 0)]);
    let mut left: HashMap<Node, i64> = onward
        .iter()
        .map(|(node, nexts)| (node.clone(), nexts.len() as i64))
        .collect();
    let mut todo: Vec<Node> = vec![end.clone()];
    while let Some(node) = todo.pop() {
        for was in came.get(&node).into_iter().flatten() {
            let through = fewest
                .get(&node)
                .copied()
                .ok_or_else(|| Error::key(format!("{node:?}")))?
                + crossed(was, &node)?;
            if fewest.get(was).copied().unwrap_or(through) >= through {
                fewest.insert(was.clone(), through);
            }
            let count = left
                .get_mut(was)
                .ok_or_else(|| Error::key(format!("{was:?}")))?;
            *count -= 1;
            if *count == 0 {
                todo.push(was.clone());
            }
        }
    }
    let mut out: HashMap<Node, Vec<Node>> = HashMap::new();
    for (was, nexts) in onward {
        let mut kept: Vec<Node> = Vec::new();
        for node in nexts {
            let (here, there) = (
                fewest
                    .get(was)
                    .copied()
                    .ok_or_else(|| Error::key(format!("{was:?}")))?,
                fewest
                    .get(node)
                    .copied()
                    .ok_or_else(|| Error::key(format!("{node:?}")))?,
            );
            if here == there + crossed(was, node)? {
                kept.push(node.clone());
            }
        }
        out.insert(was.clone(), kept);
    }
    Ok(out)
}

/// Each move from `cell` as `find` takes them: its way, where it lands, and how many cells
/// on, two for a jump over a ledge or the shore. On a current, the one cell it carries the
/// player to, where that can be walked, and on ice the player is `sliding` on, the one cell on
/// that way, where they slide on (`_ahead`). After the four straight moves, each diagonal one
/// `slants` allows. Handed to `each` one at a time, as Python's generator yields them, so a move is taken
/// before the next is tried.
#[allow(clippy::too_many_arguments)]
pub fn moves(
    cell: Cell,
    can_walk: &dyn Fn(Cell) -> Result<bool>,
    r#box: &Box,
    down: &dyn Fn(Cell) -> Result<Option<&'static str>>,
    over: &dyn Fn(Cell) -> Result<bool>,
    joined: &dyn Fn(Cell, Cell) -> Result<bool>,
    carry: &dyn Fn(Cell) -> Result<Option<&'static str>>,
    slants: &dyn Fn(Cell, Cell) -> Result<bool>,
    sliding: &'static str,
    each: &mut dyn FnMut(&'static str, Cell, i64) -> Result<()>,
) -> Result<()> {
    let carried = carry(cell)?.unwrap_or(sliding);
    if let Some(ahead) = ahead(cell, carried, can_walk, slants)? {
        return each(carried, ahead, 1);
    }
    for (direction, (dx, dz)) in STEPS {
        let step = (cell.0 + dx, cell.1 + dz);
        let fits = |way: Option<&str>| way.is_none_or(|way| way == direction);
        let walked = can_walk(step)?;
        if walked && fits(down(step)?) && fits(down(cell)?) && joined(cell, step)? {
            each(direction, step, 1)?;
        }
        // What `over` says is jumped may be open, as the floor between two of Victory Road's
        // stones is: hopped over all the same.
        if r#box.holds(step) && (over(step)? || (!walked && down(step)? == Some(direction))) {
            let landing = (step.0 + dx, step.1 + dz);
            if can_walk(landing)? {
                each(direction, landing, 2)?;
            }
        }
    }
    for (direction, (dx, dz)) in DIAGONALS {
        let step = (cell.0 + dx, cell.1 + dz);
        if can_walk(step)? && slants(cell, step)? {
            each(direction, step, 1)?;
        }
    }
    Ok(())
}

/// The cell a player carried or sliding `way` on `cell` goes on onto, or None where they stop
/// on it, as they do with no way: the next cell that way where it can be walked, and on a
/// diagonal where `slants` allows the step too.
fn ahead(
    cell: Cell,
    way: &str,
    can_walk: &dyn Fn(Cell) -> Result<bool>,
    slants: &dyn Fn(Cell, Cell) -> Result<bool>,
) -> Result<Option<Cell>> {
    if way.is_empty() {
        return Ok(None);
    }
    let (dx, dz) = match WAYS.iter().find(|(known, _)| *known == way) {
        Some(&(_, step)) => step,
        None => return Err(Error::key(py::repr(way))),
    };
    let ahead = (cell.0 + dx, cell.1 + dz);
    let straight = STEPS.iter().any(|(known, _)| *known == way);
    Ok(if can_walk(ahead)? && (straight || slants(cell, ahead)?) {
        Some(ahead)
    } else {
        None
    })
}

/// Each move a search takes from `cell` in state `now`, `find`'s and `reached`'s alike: its
/// way, where it lands, how many cells on, and the state after it (`through`), as it was
/// over a jump; a move `through` refuses is not taken. Where `leap` carries the player, that is
/// the one move, with no way; where `hop` puts them, those are moves besides the steps, with no
/// way, as many cells on as they are put.
#[allow(clippy::too_many_arguments)]
fn onward(
    cell: Cell,
    now: &[i64],
    can_walk: &dyn Fn(Cell) -> Result<bool>,
    r#box: &Box,
    down: &dyn Fn(Cell) -> Result<Option<&'static str>>,
    over: &dyn Fn(Cell) -> Result<bool>,
    joined: &dyn Fn(Cell, Cell) -> Result<bool>,
    carry: &dyn Fn(Cell, &[i64]) -> Result<Option<&'static str>>,
    through: Option<&dyn Fn(&[i64], Cell, Cell) -> Result<Option<State>>>,
    slants: &dyn Fn(Cell, Cell) -> Result<bool>,
    sliding: &'static str,
    leap: Option<&dyn Fn(&[i64], Cell) -> Option<Cell>>,
    hop: Option<&dyn Fn(&[i64], Cell) -> Result<Vec<Cell>>>,
    each: &mut dyn FnMut(&'static str, Cell, i64, State) -> Result<()>,
) -> Result<()> {
    if let Some(leap) = leap
        && let Some(to) = leap(now, cell)
    {
        let after = match through {
            None => Some(now.to_vec()),
            Some(through) => through(now, cell, to)?,
        };
        if let Some(after) = after
            && can_walk(to)?
        {
            each("", to, 1, after)?;
        }
        return Ok(());
    }
    moves(
        cell,
        can_walk,
        r#box,
        down,
        over,
        joined,
        &|one| carry(one, now),
        slants,
        sliding,
        &mut |direction, step, steps| {
            let after = match through {
                Some(through) if steps != 2 => through(now, cell, step)?,
                _ => Some(now.to_vec()),
            };
            if let Some(after) = after {
                each(direction, step, steps, after)?;
            }
            Ok(())
        },
    )?;
    let hops = match hop {
        Some(hop) if sliding.is_empty() => hop(now, cell)?,
        _ => Vec::new(),
    };
    for to in hops {
        let after = match through {
            None => Some(now.to_vec()),
            Some(through) => through(now, cell, to)?,
        };
        if let Some(after) = after
            && can_walk(to)?
        {
            each("", to, (to.0 - cell.0).abs() + (to.1 - cell.1).abs(), after)?;
        }
    }
    Ok(())
}

/// `reached`'s keyword arguments, each as the Python defaults it.
#[derive(Default)]
pub struct Reach<'a> {
    pub ledge: Option<&'a dyn Fn(Cell) -> Result<Option<&'static str>>>,
    pub joined: Option<&'a dyn Fn(Cell, Cell) -> Result<bool>>,
    pub over: Option<&'a dyn Fn(Cell) -> Result<bool>>,
    pub ends: Option<&'a dyn Fn(Cell) -> Result<bool>>,
    pub carry: Option<&'a dyn Fn(Cell, &[i64]) -> Result<Option<&'static str>>>,
    pub state: State,
    pub through: Option<&'a dyn Fn(&[i64], Cell, Cell) -> Result<Option<State>>>,
    pub slants: Option<&'a dyn Fn(Cell, Cell) -> Result<bool>>,
    pub slide: Option<&'a dyn Fn(Cell) -> Result<bool>>,
    pub stops: Option<&'a dyn Fn(Cell, &[i64]) -> Result<bool>>,
    pub leap: Option<&'a dyn Fn(&[i64], Cell) -> Option<Cell>>,
    pub hop: Option<&'a dyn Fn(&[i64], Cell) -> Result<Vec<Cell>>>,
}

/// Every cell inside `box` a way from `start` can end on, by `find`'s moves, with each
/// `node` it can be reached in (`through`, as `find` has them): a cell that can be walked, or
/// one of `ends`, which a way may step into and not on from, as `find` steps into a goal it would
/// walk round on the way to anything else. What `find` would reach from `start`, found once for
/// every goal at a time. On ice (`slide`), the way the player slides is part of where they are,
/// and a way ends only where a slide stops, as `find`'s does; nor where `stops` says the player
/// cannot, along a grind rail, though a thing beside one has a goal on its cell (spike 247).
/// Where `leap` carries the player, it does here too, and where `hop` puts them.
pub fn reached(
    start: Cell,
    walkable: &dyn Fn(Cell) -> Result<bool>,
    r#box: Box,
    options: &Reach,
) -> Result<IndexMap<Cell, HashSet<State>>> {
    let down_cache: Cached<Cell, Option<&'static str>> = Cached::new();
    let walk_cache: Cached<Cell, bool> = Cached::new();
    let walked_cache: Cached<Cell, bool> = Cached::new();
    let carry_cache: Cached<(Cell, State), Option<&'static str>> = Cached::new();
    let slants_cache: Cached<(Cell, Cell), bool> = Cached::new();
    let slide_cache: Cached<Cell, bool> = Cached::new();
    let down = |cell: Cell| {
        down_cache.get(cell, || match options.ledge {
            Some(ledge) => ledge(cell),
            None => Ok(None),
        })
    };
    let carry = |cell: Cell, state: &[i64]| {
        carry_cache.get((cell, state.to_vec()), || match options.carry {
            Some(carry) => carry(cell, state),
            None => Ok(None),
        })
    };
    let slants = |cell: Cell, step: Cell| {
        slants_cache.get((cell, step), || match options.slants {
            Some(slants) => slants(cell, step),
            None => Ok(false),
        })
    };
    let slide = |cell: Cell| {
        slide_cache.get(cell, || match options.slide {
            Some(slide) => slide(cell),
            None => Ok(false),
        })
    };
    let walk = |cell: Cell| walk_cache.get(cell, || walkable(cell));
    let can_walk = |cell: Cell| {
        walked_cache.get(cell, || {
            Ok(r#box.holds(cell)
                && (walk(cell)?
                    || match options.ends {
                        Some(ends) => ends(cell)?,
                        None => false,
                    }))
        })
    };
    let over = |cell: Cell| match options.over {
        Some(over) => over(cell),
        None => Ok(false),
    };
    let joined = |cell: Cell, step: Cell| match options.joined {
        Some(joined) => joined(cell, step),
        None => Ok(true),
    };
    let mut out: IndexMap<Cell, HashSet<State>> =
        IndexMap::from([(start, HashSet::from([options.state.clone()]))]);
    let mut seen: HashSet<(Cell, State, &'static str)> =
        HashSet::from([(start, options.state.clone(), "")]);
    let mut todo: Vec<(Cell, State, &'static str)> = vec![(start, options.state.clone(), "")];
    let mut at = 0;
    while at < todo.len() {
        let (cell, now, sliding) = todo[at].clone();
        at += 1;
        check_stopped()?;
        if cell != start && !walk(cell)? {
            continue;
        }
        onward(
            cell,
            &now,
            &can_walk,
            &r#box,
            &down,
            &over,
            &joined,
            &carry,
            options.through,
            &slants,
            sliding,
            options.leap,
            options.hop,
            &mut |direction, step, _, after| {
                let way = any_way(direction);
                let on = if !way.is_empty() && slide(step)? {
                    way
                } else {
                    ""
                };
                let node = (step, after.clone(), on);
                if seen.contains(&node) {
                    return Ok(());
                }
                seen.insert(node.clone());
                todo.push(node);
                // A cell slid over is no end: the player is past it before they can stop. Nor is a
                // rail's, ridden.
                let past = ahead(step, on, &can_walk, &slants)?.is_some();
                if !past
                    && match options.stops {
                        None => true,
                        Some(stops) => stops(step, &after)?,
                    }
                {
                    out.entry(step).or_default().insert(after);
                }
                Ok(())
            },
        )?;
    }
    Ok(out)
}

/// A way from `start` that steps on every cell of `once` exactly once and ends on one of
/// `ends`, crossing `free` cells as often as it likes, both ends included; None where there is
/// none, or where `COVER_LIMIT` cells have been tried without finding one. Thin ice, which cracks
/// under a step and gives way under the next, is crossed so, solid floor among it free.
///
/// A search in depth, the next cell taken first where it is furthest from `ends`, then where it
/// has the fewest ways on (Warnsdorff's rule), and turned back where what is left can no longer
/// be walked in one go: a cell of `once` with no way in, cut off from the player, or a second
/// with only one way, which only the last can have. By Warnsdorff's rule alone the Gym's top
/// room was not crossed in 400,000 cells tried; furthest first, every room is crossed from
/// every way onto it in a few hundred (spike 167).
pub fn cover(
    start: Cell,
    once: impl IntoIterator<Item = Cell>,
    free: impl IntoIterator<Item = Cell>,
    ends: impl IntoIterator<Item = Cell>,
) -> Option<Vec<Cell>> {
    cover_with(start, once, free, ends, COVER_LIMIT)
}

/// `cover(start, once, free, ends, limit)`.
pub fn cover_with(
    start: Cell,
    once: impl IntoIterator<Item = Cell>,
    free: impl IntoIterator<Item = Cell>,
    ends: impl IntoIterator<Item = Cell>,
    limit: i64,
) -> Option<Vec<Cell>> {
    let mut search = Cover {
        left: once.into_iter().collect(),
        free: free.into_iter().collect(),
        ends: ends.into_iter().collect(),
        tried: 0,
        limit,
    };
    search.left.remove(&start);
    let found = search.walk(start);
    found.map(|found| {
        let mut path = vec![start];
        path.extend(found);
        path
    })
}

/// `cover`'s sets and its count of the cells tried, which Python's nested functions share. The
/// sets are only tested and counted, never iterated into an answer, so a hash set's order is
/// never seen.
struct Cover {
    left: HashSet<Cell>,
    free: HashSet<Cell>,
    ends: HashSet<Cell>,
    tried: i64,
    limit: i64,
}

impl Cover {
    fn beside(cell: Cell) -> Vec<Cell> {
        STEPS
            .iter()
            .map(|&(_, (dx, dz))| (cell.0 + dx, cell.1 + dz))
            .collect()
    }

    fn away(&self, cell: Cell) -> i64 {
        self.ends
            .iter()
            .map(|end| (cell.0 - end.0).abs() + (cell.1 - end.1).abs())
            .min()
            .unwrap_or(0)
    }

    /// The free cells walked to from `cell` through free cells alone, each with the cell before
    /// it, in the order they were reached.
    fn reach(&self, cell: Cell) -> IndexMap<Cell, Option<Cell>> {
        let mut came: IndexMap<Cell, Option<Cell>> = IndexMap::from([(cell, None)]);
        let mut queue = vec![cell];
        let mut at = 0;
        while at < queue.len() {
            let here = queue[at];
            at += 1;
            for near in Cover::beside(here) {
                if self.free.contains(&near) && !came.contains_key(&near) {
                    came.insert(near, Some(here));
                    queue.push(near);
                }
            }
        }
        came
    }

    /// The ways into and out of a cell still to step on: one for each such cell beside it, two
    /// for free floor beside it, which is entered and left as often as needed, and one for the
    /// player beside it.
    fn links(&self, cell: Cell, near_player: &HashSet<Cell>) -> i64 {
        let around = Cover::beside(cell);
        around
            .iter()
            .filter(|near| self.left.contains(near))
            .count() as i64
            + 2 * around.iter().any(|near| self.free.contains(near)) as i64
            + around.iter().any(|near| near_player.contains(near)) as i64
    }

    fn stuck(&self, near_player: &HashSet<Cell>) -> bool {
        let ways: Vec<(Cell, i64)> = self
            .left
            .iter()
            .map(|&cell| (cell, self.links(cell, near_player)))
            .collect();
        if ways.iter().any(|&(_, count)| count == 0) {
            return true;
        }
        let ends_here: Vec<Cell> = ways
            .iter()
            .filter(|&&(cell, count)| {
                count == 1
                    && !Cover::beside(cell)
                        .iter()
                        .any(|near| near_player.contains(near))
            })
            .map(|&(cell, _)| cell)
            .collect();
        if ends_here.len() > 1 || (!ends_here.is_empty() && !self.ends.contains(&ends_here[0])) {
            return true;
        }
        let mut seen: HashSet<Cell> = near_player.clone();
        let mut queue: Vec<Cell> = seen.iter().copied().collect();
        let mut at = 0;
        while at < queue.len() {
            let here = queue[at];
            at += 1;
            for near in Cover::beside(here) {
                if (self.left.contains(&near) || self.free.contains(&near)) && !seen.contains(&near)
                {
                    seen.insert(near);
                    queue.push(near);
                }
            }
        }
        !self.left.is_subset(&seen)
    }

    fn walk(&mut self, cell: Cell) -> Option<Vec<Cell>> {
        if self.left.is_empty() {
            return if self.ends.contains(&cell) {
                Some(Vec::new())
            } else {
                None
            };
        }
        self.tried += 1;
        if self.tried > self.limit {
            return None;
        }
        let came = self.reach(cell);
        if self.stuck(&came.keys().copied().collect()) {
            return None;
        }
        let mut options: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
        for &here in came.keys() {
            for near in Cover::beside(here) {
                if self.left.contains(&near) && !options.contains_key(&near) {
                    let mut route = vec![near];
                    let mut back = Some(here);
                    while let Some(at) = back
                        && at != cell
                    {
                        route.push(at);
                        back = came[&at];
                    }
                    route.reverse();
                    options.insert(near, route);
                }
            }
        }
        let none = HashSet::new();
        let mut order: Vec<(i64, i64, Cell)> = options
            .keys()
            .map(|&near| (-self.away(near), self.links(near, &none), near))
            .collect();
        order.sort();
        for (_, _, step) in order {
            self.left.remove(&step);
            let rest = self.walk(step);
            self.left.insert(step);
            if let Some(rest) = rest {
                let mut way = options[&step].clone();
                way.extend(rest);
                return Some(way);
            }
        }
        None
    }
}

fn back(came: &HashMap<Node, Node>, node: &Node) -> Vec<Step> {
    let mut node = node;
    let mut steps = vec![Step {
        cell: node.0,
        state: node.2.clone(),
        moved: None,
        standing: None,
    }];
    while let Some(was) = came.get(node) {
        // A jump comes two cells from the last, in a line: the ledge between goes in too, in the
        // state the jump keeps. A diagonal step is two cells off by the same count and jumps
        // nothing, nor a leap, which has no way.
        let ((x, z), (x0, z0)) = (node.0, was.0);
        if !node.1.is_empty() && (x - x0).abs() + (z - z0).abs() == 2 && (x == x0 || z == z0) {
            steps.push(Step {
                cell: (py::floordiv(x + x0, 2), py::floordiv(z + z0, 2)),
                state: node.2.clone(),
                moved: None,
                standing: None,
            });
        }
        node = was;
        steps.push(Step {
            cell: node.0,
            state: node.2.clone(),
            moved: None,
            standing: None,
        });
    }
    steps.reverse();
    steps
}

/// A way's cells, its states left out.
pub fn cells(way: &[Step]) -> Vec<Cell> {
    way.iter().map(|step| step.cell).collect()
}

/// `legs(path, how)`, with no step walked by a key other than its way's.
pub fn legs(path: &[Cell], how: Option<&dyn Fn(Cell, Cell) -> Result<String>>) -> Result<Vec<Leg>> {
    legs_with(path, how, None, None)
}

/// A path's straight runs, in order. `how` says what each step is walked with, and a run
/// ends where that changes as well as where the path turns: "3 south, Surf 12 south". `key` is
/// the key that walks a step where that is not its way, as up walks a street northwest.
/// `placed` says what a step is walked with by its place in the path, the index of its last
/// cell, over `how`, where its two cells do not say: in Coumarine Gym the way climbs the vine
/// from (59, 73) to (59, 72) at 0 and later walks over the same two cells at 720 (spike 250).
pub fn legs_with(
    path: &[Cell],
    how: Option<&dyn Fn(Cell, Cell) -> Result<String>>,
    key: Option<&dyn Fn(Cell, Cell) -> Option<&'static str>>,
    placed: Option<&IndexMap<i64, String>>,
) -> Result<Vec<Leg>> {
    let mut out: Vec<Leg> = Vec::new();
    for i in 1..path.len() {
        let walked = match placed.and_then(|placed| placed.get(&(i as i64))) {
            Some(walked) => walked.clone(),
            None => match how {
                Some(how) => how(path[i - 1], path[i])?,
                None => String::new(),
            },
        };
        let mut direction = key.and_then(|key| key(path[i - 1], path[i])).unwrap_or("");
        if direction.is_empty() {
            direction = towards(path[i - 1], path[i]);
        }
        if direction.is_empty() {
            direction = slant((path[i].0 - path[i - 1].0, path[i].1 - path[i - 1].1)).unwrap_or("");
        }
        match out.last_mut() {
            Some(last) if last.direction == direction && last.how == walked => {
                *last = Leg {
                    how: walked,
                    ..Leg::new(direction, last.steps + 1, i as i64)
                };
            }
            _ => out.push(Leg {
                how: walked,
                ..Leg::new(direction, 1, i as i64)
            }),
        }
    }
    Ok(out)
}

/// The compass's eight ways, clockwise.
pub const EIGHTHS: [&str; 8] = [
    NORTH,
    "north-east",
    EAST,
    "south-east",
    SOUTH,
    "south-west",
    WEST,
    "north-west",
];

thread_local! {
    /// Quarters clockwise from the way the pad's up walks to north (`walked`).
    ///
    /// Python's `_turn`, renamed since `TURN` is taken, and the module's own where this is a
    /// thread's, as `core::words`' words are, so tests running side by side do not turn each
    /// other's compass. The runtime has one thread.
    static TURNED: Slot<i64> = const { Slot::new(0) };
    /// Eighths clockwise past its quarter the way up walks, where a camera rests between two
    /// (`leaning`).
    static LEAN: Slot<i64> = const { Slot::new(0) };
    /// Degrees clockwise past its quarter the way up walks, where a bearing is said along the pad's
    /// own eight ways (`leaning`, `split`); None, along the compass.
    static PAST: Slot<Option<f64>> = const { Slot::new(None) };
    /// What a bearing's two ways are said apart by (`pausing`).
    static APART: Slot<&'static str> = const { Slot::new(" ") };
}

/// The compass as a thread says it (`walked`, `leaning`, `pausing`): Python's is the module's,
/// every thread's, and here P's thread says ways as the main loop does (`Compass::here`,
/// `Compass::put`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Compass {
    turned: i64,
    lean: i64,
    past: Option<f64>,
    apart: &'static str,
}

impl Compass {
    /// This thread's.
    pub fn here() -> Compass {
        Compass {
            turned: TURNED.with(Slot::get),
            lean: LEAN.with(Slot::get),
            past: PAST.with(Slot::get),
            apart: APART.with(Slot::get),
        }
    }

    /// Made this thread's from here on.
    pub fn put(self) {
        TURNED.with(|held| held.set(self.turned));
        LEAN.with(|held| held.set(self.lean));
        PAST.with(|held| held.set(self.past));
        APART.with(|held| held.set(self.apart));
    }
}

/// Say every way by the compass, north up, and a bearing's two ways apart as `pauses` says
/// (`pausing`), whatever the game played before in this run left: as a game's session starts. A
/// pa3ds that played X with up walking west, Parfum Palace's garden, then Sun said every Sun way
/// turned three quarters: gen 6's session put back the lean alone, Sun's neither.
pub fn start(pauses: bool) {
    walked(0);
    leaning(0, None);
    pausing(pauses);
}

/// Say a bearing's two ways a comma apart from here on, "4 northeast, 1 north", under
/// `[pa3ds.ui] pauses`, or a space apart, "4 northeast 1 north".
pub fn pausing(pauses: bool) {
    APART.with(|held| held.set(if pauses { ", " } else { " " }));
}

/// A bearing's ways said together (`pausing`).
pub fn apart(ways: &[String]) -> String {
    ways.join(APART.with(Slot::get))
}

/// Say every way of the compass from here on as the pad key that walks it, where up walks the
/// player `turn` quarters clockwise from north: in Parfum Palace's garden right walked the
/// player north and up west, 3 (x_route-6-4.ctm, 2026-10-20). North is the way up walks, as in
/// Sun.
pub fn walked(turn: i64) {
    TURNED.with(|held| held.set(py::modulo(turn, 4)));
}

/// Say every way of the compass from here on as the one of the pad's eight ways walking
/// nearest it, where up walks `eighths` eighths clockwise past its quarter; and a bearing along
/// the pad's own ways, up walking `past` degrees past its quarter (`split`). Sun's camera rests
/// anywhere: on Route 1 up walked 41 degrees west of north, -1 eighth, and a leg north is said
/// "northeast", up and right together, 4 degrees off it. None for `past`: a bearing along the
/// compass, as gen 6's.
pub fn leaning(eighths: i64, past: Option<f64>) {
    LEAN.with(|held| held.set(eighths));
    PAST.with(|held| held.set(past));
}

/// `way(direction)`: by the camera now.
pub fn way(direction: &str) -> String {
    way_with(direction, None)
}

/// A way of the compass, `north` or `northeast`, or of a player's own frame, `ahead`, as
/// it is said: a way of the compass as the key that walks it (`walked`, `leaning`), or where
/// the pad's up is turned `lean` eighths past its quarter (`Leg.lean`).
pub fn way_with(direction: &str, lean: Option<i64>) -> String {
    let shift = 2 * TURNED.with(Slot::get) + lean.unwrap_or_else(|| LEAN.with(Slot::get));
    let mut direction = direction;
    if shift != 0
        && let Some(at) = EIGHTHS.iter().position(|&known| known == direction)
    {
        direction = EIGHTHS[py::modulo(at as i64 - shift, EIGHTHS.len() as i64) as usize];
    }
    own(&format!("way-{direction}"), &[])
}

/// How far a thing `dx` cells east and `dz` south is along the two of the pad's eight ways
/// either side of it, as the keys walk them at the camera's angle (`leaning`), the longer first:
/// "5 northeast", "1 north"; none where it is here. None where bearings are said along the
/// compass (gen 6).
pub fn split(dx: i64, dz: i64) -> Result<Option<Vec<String>>> {
    let Some(past) = PAST.with(Slot::get) else {
        return Ok(None);
    };
    let length = py::hypot(dx as f64, dz as f64);
    if length == 0.0 {
        return Ok(Some(Vec::new()));
    }
    // The bearing from the pad's up, clockwise, and the pad's way at or just before it.
    // Python's `-dz` is an int, so a dz of 0 is 0.0 and never -0.0.
    let bearing = (dx as f64).atan2((-dz) as f64).to_degrees() - past;
    let first = py::floor(bearing / 45.0)?;
    let beyond = (bearing - (first * 45) as f64).to_radians();
    let eighth = 45.0f64.to_radians();
    let counts = [
        (
            py::round(length * (eighth - beyond).sin() / eighth.sin())?,
            first,
        ),
        (py::round(length * beyond.sin() / eighth.sin())?, first + 1),
    ];
    Ok(Some(
        py::sorted_by_lt(counts.to_vec(), |a, b| -a.0 < -b.0)
            .into_iter()
            .filter(|&(steps, _)| steps != 0)
            .map(|(steps, at)| {
                own(
                    "steps",
                    &[
                        ("count", &steps),
                        (
                            "way",
                            &own(
                                &format!(
                                    "way-{}",
                                    EIGHTHS[py::modulo(at, EIGHTHS.len() as i64) as usize]
                                ),
                                &[],
                            ),
                        ),
                    ],
                )
            })
            .collect(),
    ))
}

/// Legs as they are said: "5 east, 2 north".
pub fn spoken(runs: &[Leg]) -> String {
    runs.iter()
        .map(|leg| leg.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Legs as they are said to a player whose keys work from a camera behind them, as on
/// Lumiose's boulevards: up walks the way the camera looks, down walks back from it without
/// turning it, and left and right turn the player a quarter, the camera following only while
/// the key is held (spike 105). So a leg to one side is a hold, then the steps forward, and a
/// leg behind is steps back: "hold right, 5 forward, 3 back", "hold left, 4 forward".
///
/// `angled` is a camera a tap left pointing between two ways, where neither up nor down walks
/// a leg straight. A hold always settles it on a way, the one a quarter from the way it is
/// nearest, so a first leg to one side is said as ever, and one ahead or behind after holding
/// one way and back: "camera angled, hold left, hold right, 5 forward".
///
/// `turning` is a camera that turns with the player, as in Glittering Cave: left and right turn
/// them a quarter and down turns them round, the camera swinging after them, and only up walks
/// (spike 239). So every leg not ahead is a turn, then the steps forward: "turn left, 5 forward",
/// "turn around, 1 forward". The camera settles on its own, so `angled` is ignored.
pub fn turned(runs: &[Leg], heading: &str, angled: bool, turning: bool) -> Result<String> {
    let mut heading = heading;
    let mut words: Vec<String> = Vec::new();
    for (i, leg) in runs.iter().enumerate() {
        let turn = py::modulo(
            compass_index(leg.direction)? - compass_index(heading)?,
            COMPASS.len() as i64,
        );
        if turning {
            if turn != 0 {
                words.push(own(
                    ["turn-right", "turn-around", "turn-left"][turn as usize - 1],
                    &[],
                ));
            }
            words.push(own("rail-forward", &[("steps", &leg.steps)]));
            heading = leg.direction;
            continue;
        }
        if i == 0 && angled && (turn == 0 || turn == 2) {
            words.push(own("rail-angled", &[]));
        }
        if turn == 2 {
            words.push(own("rail-back", &[("steps", &leg.steps)]));
            continue;
        }
        if turn != 0 {
            words.push(own(
                if turn == 1 {
                    "rail-hold-right"
                } else {
                    "rail-hold-left"
                },
                &[],
            ));
        }
        words.push(own("rail-forward", &[("steps", &leg.steps)]));
        heading = leg.direction;
    }
    Ok(words.join(", "))
}

/// The way of the compass nearest a bearing in degrees clockwise from north.
pub fn nearest(bearing: f64) -> Result<&'static str> {
    Ok(COMPASS[py::modulo(py::round(bearing / 90.0)?, COMPASS.len() as i64) as usize])
}

/// How far a bearing in degrees clockwise from north is turned from `heading`, clockwise
/// positive, between -180 and 180.
pub fn off(bearing: f64, heading: &str) -> Result<f64> {
    Ok(py::modulo_f(
        bearing - 90.0 * compass_index(heading)? as f64 + 180.0,
        360.0,
    ) - 180.0)
}

/// Where `cell` is from `origin` for a player heading one way: "9 ahead 8 left", "3 behind",
/// or "here".
pub fn facing(origin: Cell, cell: Cell, heading: &str) -> Result<String> {
    let (dx, dz) = (cell.0 - origin.0, cell.1 - origin.1);
    let (ahead_x, ahead_z) = step_of(heading)?;
    let (right_x, right_z) =
        step_of(COMPASS[py::modulo(compass_index(heading)? + 1, COMPASS.len() as i64) as usize])?;
    let (ahead, right) = (dx * ahead_x + dz * ahead_z, dx * right_x + dz * right_z);
    let mut parts: Vec<String> = Vec::new();
    if ahead != 0 {
        parts.push(own(
            "steps",
            &[
                ("count", &ahead.abs()),
                ("way", &way(if ahead > 0 { AHEAD } else { BEHIND })),
            ],
        ));
    }
    if right != 0 {
        parts.push(own(
            "steps",
            &[
                ("count", &right.abs()),
                ("way", &way(if right > 0 { RIGHT } else { LEFT })),
            ],
        ));
    }
    Ok(if parts.is_empty() {
        own("here", &[])
    } else {
        apart(&parts)
    })
}

/// Which way `cell` lies from `origin` in a straight line, or "" when it is not in one.
pub fn towards(origin: Cell, cell: Cell) -> &'static str {
    let (dx, dz) = (cell.0 - origin.0, cell.1 - origin.1);
    if dx != 0 && dz == 0 {
        return if dx > 0 { EAST } else { WEST };
    }
    if dz != 0 && dx == 0 {
        return if dz > 0 { SOUTH } else { NORTH };
    }
    ""
}
