//! P: the way on foot to whatever the navigation keys are on, said as its legs, and guiding,
//! the player followed along it (GLOSSARY: Pathfinding, Guiding).
//!
//! Bound by:
//! - ADR-0024: P's way is said as legs and guided turn by turn; a player who leaves it is given a
//!   new one quietly.

use std::any::Any;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use indexmap::{IndexMap, IndexSet};

use crate::core::config::Navigation;
use crate::core::lock;
use crate::core::pathfind::{self, Cell, Compass, Event, Leg, Step};
use crate::core::words::{InPlace, listed, own};
use crate::games::common::field::arrow::ARROW;
use crate::games::common::field::boulder::{Boulders, Standing};
use crate::games::common::field::chunk::ANY_FLOOR;
use crate::games::common::field::climb;
use crate::games::common::field::grind::GRIND;
use crate::games::common::field::ground::{
    CUT, GALLOP, Ground, IceRoom, JET, NO_ZONE, Of, ROCK_SMASH, SOLID, STRENGTH, SURF, StepWords,
    WATERFALL, WHOLE,
};
use crate::games::common::field::ride;
use crate::games::common::field::things::{self as field, Circling, Field, Interactable};
// Python's `math.remainder`, which `py` lacks: Sun's cameras have the one that raises.
use crate::games::sm::field::camera_regions::remainder;
use crate::py::{self, Error, Kind, Log, Result};

/// How far from a room of thin ice's exits a way may stop short and be taken over the ice
/// instead: Sootopolis Gym's shut corridors stop it two cells up from the first room's exit, one up
/// from the middle's, and on the top's (spike 167).
pub const ICE_REACH: i64 = 3;

/// What a leg a current in the sea carries the player along is said with, a run of them as one
/// by where it leaves the player: "Surf 3 south, ride the current 28 west 4 north" (spike 208);
/// "ride the current" was asked for over "current", which sounded wrong (2026-10-13). The game
/// names no such thing.
pub const CURRENT: &str = "ride the current";

/// What a leg down a climbing wall's slide is said with, "slide 5 south": in Cyllage Gym the player
/// stepped onto one's top and was carried down it (x_gym_2_slide, spike 245). Never said as a current
/// (`CURRENT`). So is a leg onto, over or off Shoal Cave's ice, "slide 11 west", which the player
/// slides along once on it (`Ground.slide`, spike 246). The game names no such thing.
pub const SLIDE: &str = "slide";

/// What a run of steps up or down a ramp is said with, as one leg by the way it starts, the key
/// held all along it (`_ramps`): the rail carries the player round the ramp's curve. In the Tower
/// of Mastery the player held right round the whole second lap, under three cameras
/// (x_tower_of_mastery), and where each curve was said as legs of its own, "4 southeast, 9 south,
/// 5 southwest, 11 west", pressed each leg's key in turn (x_tower_2, spike 248). The game names
/// no such thing.
pub const RAMP_UP: &str = "up the ramp";
pub const RAMP_DOWN: &str = "down the ramp";
/// How far a run of steps on a ramp may rise or fall and be said as steps, not up or down it: a
/// stair's step, `chunk.CLIMB`. Along the Tower of Mastery's ramp a step climbs 6 to 10, one across
/// it 2 at most, and a step off its foot alone was said "down the ramp 1 southwest" (spike 248).
pub const LEVEL: f64 = 18.0;

/// What a leg a conveyor belt carries the player along is said with, a run of them as one by where
/// it leaves them: "3 north, ride the belt 7 west 4 north". In X's Poké Ball Factory the player stepped
/// north onto (15, 20) and was carried up its column and west along a walkway to (8, 16), turning a
/// corner, with up held all the way (spike 259). The game names no such thing.
pub const BELT: &str = "ride the belt";

/// The legs a player is carried along rather than walks, each with the message a run of them is
/// said by, where it leaves them (`_spoken`).
pub const CARRIED: [(&str, &str); 4] = [
    (CURRENT, "p-current"),
    (GRIND, "p-grind"),
    (BELT, "p-belt"),
    (ARROW, "p-arrow"),
];

/// A carried leg's way -> its step: a rail's bends are diagonal (Python's `_CARRIED_STEPS`, the
/// two tables one after the other).
fn carried_step(direction: &str) -> Option<Cell> {
    pathfind::STEPS
        .iter()
        .chain(pathfind::DIAGONALS.iter())
        .find(|(known, _)| *known == direction)
        .map(|&(_, step)| step)
}

/// `CARRIED.get(how)`: the message a run of legs carried so is said by, or None for a leg walked.
fn carried(how: &str) -> Option<&'static str> {
    CARRIED
        .iter()
        .find(|(known, _)| *known == how)
        .map(|&(_, message)| message)
}

/// `dict(ground.floors(cell)).get(floor)`: the height of the cell's open floor `floor`, or None
/// where it is not open or has no height there.
fn height_on(ground: &Ground, cell: Cell, floor: i64) -> Result<Option<f64>> {
    Ok(ground
        .floors(cell)?
        .into_iter()
        .find(|&(k, _)| k == floor)
        .and_then(|(_, height)| height))
}

/// Each step of a path up or down a ramp, with what it is said with, and each run of them by
/// where along the path it starts, with the way the ramp goes there (`ramped`).
type Ramped = (
    HashMap<(Cell, Cell), &'static str>,
    HashMap<i64, &'static str>,
);

/// Each step of `path` up or down a ramp, with what it is said with, and each run of them by
/// where along `path` it starts, with the way the ramp goes there (`_uphill`): a run of steps
/// between cells walked on a ramp's floor (`Ground.on_ramp`), up the ramp where it ends higher
/// than it starts and down it where lower, but for one rising or falling no more than `LEVEL`,
/// across the ramp. A step along the ramp's curve can rise or fall less than one across it, and
/// a way zig-zags across the ramp's three or four cells as it likes: from the same cell on the
/// Tower of Mastery's first lap, its run's longest leg said "up the ramp 11 south" to the roof
/// and "up the ramp 12 east" to the first landing (spike 248).
fn ramped(ground: &Ground, path: &[Cell], floors: &[i64]) -> Result<Ramped> {
    let mut steps: HashMap<(Cell, Cell), &'static str> = HashMap::new();
    let mut ways: HashMap<i64, &'static str> = HashMap::new();
    if !ground.raised {
        return Ok((steps, ways));
    }
    let mut on = Vec::new();
    for (&cell, &floor) in path.iter().zip(floors) {
        on.push(ground.on_ramp(cell, floor)?);
    }
    let mut heights = Vec::new();
    for (&cell, &floor) in path.iter().zip(floors) {
        heights.push(height_on(ground, cell, floor)?.unwrap_or(0.0));
    }
    let mut start = 0;
    while start + 1 < path.len() {
        let mut end = start;
        while end + 1 < path.len() && on[end] && on[end + 1] {
            end += 1;
        }
        let rise = heights[end] - heights[start];
        if rise.abs() > LEVEL {
            let how = if rise > 0.0 { RAMP_UP } else { RAMP_DOWN };
            for pair in path[start..=end].windows(2) {
                steps.insert((pair[0], pair[1]), how);
            }
            ways.insert(
                start as i64,
                uphill(ground, path[start], floors[start], rise > 0.0)?,
            );
        }
        start = end.max(start + 1);
    }
    Ok((steps, ways))
}

/// The way a ramp goes up from `cell`, walked on `floor`, or down it where not `up`: towards
/// the cell round it on the same floor that rises, or falls, most for the distance to it.
fn uphill(ground: &Ground, cell: Cell, floor: i64, up: bool) -> Result<&'static str> {
    let here = height_on(ground, cell, floor)?.unwrap_or(0.0);
    let (mut best, mut way) = (f64::NEG_INFINITY, "");
    // `_CARRIED_STEPS`: the compass's four, then the diagonals.
    for &(name, (dx, dz)) in pathfind::STEPS.iter().chain(pathfind::DIAGONALS.iter()) {
        if let Some(there) = height_on(ground, (cell.0 + dx, cell.1 + dz), floor)? {
            let rise =
                (if up { there - here } else { here - there }) / py::hypot(dx as f64, dz as f64);
            if rise > best {
                (best, way) = (rise, name);
            }
        }
    }
    Ok(way)
}

/// `legs` with each run of them up or down a ramp one leg (`RAMP_UP`), said the way the ramp
/// goes where the run starts (`_ramped`).
fn ramps(legs: Vec<Leg>, ways: &HashMap<i64, &'static str>) -> Vec<Leg> {
    let mut out: Vec<Leg> = Vec::new();
    for leg in legs {
        let ramp = leg.how == RAMP_UP || leg.how == RAMP_DOWN;
        match out.last_mut() {
            Some(last) if ramp && last.how == leg.how => {
                last.steps += leg.steps;
                last.end = leg.end;
            }
            _ => {
                let way = if ramp {
                    ways.get(&(leg.end - leg.steps)).copied()
                } else {
                    None
                };
                out.push(match way {
                    Some(way) if !way.is_empty() => Leg {
                        direction: way,
                        ..leg
                    },
                    _ => leg,
                });
            }
        }
    }
    out
}

/// What is left of the `i`th of a path's `legs` from its `at`th cell: a player past its first
/// cell has climbed its handholds already. Sun's path has two places to a step, and each leg was
/// said twice as long once the player reached it: "5 northwest, 3 northeast, 7 north", and then
/// "6 northeast".
pub(crate) fn rest(legs: &[Leg], i: usize, at: i64) -> Result<Leg> {
    let leg = &legs[i];
    let cells = leg.end - if i > 0 { legs[i - 1].end } else { 0 };
    let ahead = leg.end - at;
    let mut left = Leg {
        steps: ahead.min(py::ceil((leg.steps * ahead) as f64 / cells as f64)?),
        ..leg.clone()
    };
    if let Some(held) = left.held
        && at > leg.end - leg.steps
    {
        left.held = Some(climb::Held { before: 0, ..held });
    }
    Ok(left)
}

/// What a leg is said with where the ROM's move names cannot be read: pa3ds's own word for where
/// the leg goes.
pub const OWN_MOVE_WORDS: [(i64, &str); 7] = [
    (SURF, "water"),
    (CUT, "bush"),
    (STRENGTH, "boulder"),
    (ROCK_SMASH, "rock"),
    (JET, "rock"),
    (WATERFALL, "waterfall"),
    (GALLOP, "rough ground"),
];

/// What a leg up a sandy slope is said with where the ROM's name for the Mach Bike cannot be
/// read.
pub const OWN_SLOPE_WORD: &str = "slope";

/// What a hop up a bumpy slope is said with where the ROM's name for the Acro Bike cannot be
/// read.
pub const OWN_HOP_WORD: &str = "bumpy slope";

/// What a leg onto, along or off a rail is said with where the ROM's name for the Acro Bike cannot
/// be read.
pub const OWN_RAIL_WORD: &str = "rail";

/// What a hop sideways from one of the Acro Bike's rails onto the next beside it is said with,
/// "hop 3 south": B and the way pressed together, a press a hop (spike 267). The game names no such
/// thing.
pub const HOP: &str = "hop";

/// What a hop up a bumpy slope is said with, "bunny hop 2 north": B held until the bike bounces in
/// place, then the way with B still held. Said with the Acro Bike's name, as a ride along a rail
/// is, it told the player nothing of B, and up alone rode them into the slope and no further
/// (or_safari_zone, spike 267). The game names no such thing.
pub const BUNNY_HOP: &str = "bunny hop";

/// Degrees the camera may be turned off a way of Lumiose's streets and still be said to look
/// along it. A tap of left or right leaves it 6 to 70 degrees round, and up then walks the player
/// across the street at that angle; a hold settles it within a degree of the way the player was
/// turned to. The corridor's frame is the line's where the player stands, which on a curving line
/// is up to 15 degrees from the ways the game turns the player to, so less would call a settled
/// camera angled (spike 105).
pub const ANGLED: f64 = 20.0;

/// Degrees the camera may drift and still be the same: walking a street eases it by a few.
pub const STILL: f64 = 0.5;

/// Seconds the camera must stay still to have stopped turning. A hold turns it about 150 degrees
/// a second and eases it to a stop over a fifth of a second (spike 105).
pub const SETTLE: f64 = 0.3;

/// Degrees the camera must have turned since the way was last said for it to be said again.
pub const MOVED: f64 = 3.0;

/// How far off a cell's centre the player may stand and be lined up with a leg, in cells: half
/// the seventh of a cell the circle pad moves them a frame. Off by 0.18 a step past a wall's corner
/// was refused, and off by 0.01 it went (movie38, spike 202); between the two is not known.
pub const LINED_UP: f64 = 0.07;

/// Cells from someone's own a way may be stopped by their body on ground searched by its shapes,
/// Sun's: in the Ruins of Hope someone stands behind the boulder to push, and the way there ended at
/// the edge of them, the cell beside theirs, nobody named (sun_machamp_shove).
pub const BODY: f64 = 1.5;

/// Cells of a way back from the player a big boulder may still stand as it did there and be where
/// the way has it: Sun's player is taken to be on a cell of the way up to two cells off it, with two
/// or three nodes of the way to a cell.
pub const LAGS: usize = 6;

/// Seconds the player must stand still off a leg's line before being told which way to line up:
/// a tap of the circle pad moves them for about a fifth of a second (movie38, spike 202).
pub const STOPPED: f64 = 0.25;

/// What an item is kept by: `Interactable::key`.
pub type Key = (String, String, i64, Option<i64>);

/// A path being walked, and how far along it the player has got.
///
/// Shared between the navigator and the call that is holding it (`Guide::to`'s `held`), as
/// one object in Python, so it is an `Rc<RefCell<Guidance>>` where it is passed about.
#[derive(Debug, Clone, PartialEq)]
pub struct Guidance {
    /// What the path leads to, by which it is found again when the path has to be.
    pub key: Key,
    pub name: String,
    /// The field's `visit` when the path was found: a warp changes it.
    pub visit: Option<(i64, i64)>,
    pub path: Vec<Cell>,
    pub legs: Vec<Leg>,
    /// The floor each cell of the path is walked on (`Ground.walked`): a way through Laverre Gym
    /// walks (1, 1) on two floors, and a teleporter off the way can put the player on a cell of it
    /// on another floor, which is off it.
    pub floors: Vec<i64>,
    /// Where the player was last seen.
    pub cell: Cell,
    /// The leg last said: the whole path is said first, so the first leg is said already.
    /// Python's default is 0.
    pub leg: i64,
    /// On a rail, where the camera looked when the way was last said (`Field.bearing`); in Sun,
    /// the eighth the ways were said by. Python's default is None.
    pub camera: Option<f64>,
    /// Where it looked when it last moved, and `since` when that was: it has stopped turning
    /// once it has stayed there `SETTLE` seconds. Python's default is None.
    pub seen: Option<f64>,
    /// Python's default is 0.0.
    pub since: f64,
    /// Whether the way was found with HMs, as it is found again whenever it has to be. Python's
    /// default is False.
    pub hm: bool,
    /// Whether it ends on the last tile of a room of thin ice, which clears the room: said as
    /// "and the ice is cleared", and "ice cleared" on arriving (spike 167). Python's default is
    /// False.
    pub ice: bool,
    /// Whether it ends short of the thing, as near as the player can get, where they hear that
    /// they can't continue. Python's default is False.
    pub short: bool,
    /// What stops it where it ends short, said after "can't continue": who stands in the way,
    /// ", Team Magma Grunt in the way", what Shift and P's way needs, and who stands in that, ",
    /// requires Acro Bike and Surf, Team Magma Grunt in the way", or under the water where to dive
    /// again, ", surface and go to the dive spot 29 east 16 south"; "" where it is none of them.
    /// Python's default is "".
    pub blocker: String,
    /// Whether a key asked for it. One found for the player unasked (`Navigator.found`) is found
    /// again quietly when they leave it: walking away from a hidden Pokémon the DexNav found, a new
    /// way was said at every step (movie26's replay, 2026-10-06). Python's default is True.
    pub asked: bool,
    /// For a big boulder, the way it is to be pushed, whose side the path ends on and is found
    /// again to.
    pub push: Option<&'static str>,
    /// Where in the world the player was last seen (`Field.place`), and `still` since when.
    pub place: Option<(f64, f64)>,
    pub still: f64,
    /// The place last told whether it is lined up with the next leg, so a player standing still
    /// hears it once.
    pub judged: Option<(f64, f64)>,
    /// The way the player was last told to step to line up, `west` for "a little west", until
    /// they are.
    pub nudge: Option<&'static str>,
    /// Each leg that ends in another place than it starts in, by its end, with that place
    /// (`_crossings`).
    pub crossings: IndexMap<i64, String>,
    /// Where the big boulders stand at each cell of the path, on a way with HMs past any
    /// (`Ground.standings`).
    pub boulders: Vec<Arc<Standing>>,
    /// Whether a way past big boulders is to be found again once the game lets the player go: it
    /// holds them while a boulder moves, and one pushed off the way had nothing said until they
    /// stepped on (or_seafloor_boulder_paths).
    pub waiting: bool,
}

/// Python's `Container[int]` of places along a path: None is every one, its `range(len(path))`.
type Among = Option<HashSet<i64>>;

/// `at in among`.
fn holds(among: &Among, at: i64) -> bool {
    among.as_ref().is_none_or(|among| among.contains(&at))
}

impl Guidance {
    /// How far along the path `cell` is, on `floor` where it is known, and `among` the places
    /// given: where the path crosses it more than once, as a way over Sootopolis Gym's thin ice
    /// crosses its floor, the first time from the leg being walked on.
    ///
    /// Python's `floor` defaults to `ANY_FLOOR` and `among` to None.
    pub fn at(&self, cell: Cell, floor: i64, among: &Among) -> Result<Option<i64>> {
        let start = if self.leg != 0 {
            let at = self.leg - 1;
            usize::try_from(at)
                .ok()
                .and_then(|at| self.legs.get(at))
                .ok_or_else(|| Error::index("list index out of range"))?
                .end
        } else {
            0
        };
        let mut on: Vec<i64> = Vec::new();
        for (i, &walked) in self.path.iter().enumerate() {
            if walked != cell || !holds(among, i as i64) {
                continue;
            }
            if floor != ANY_FLOOR {
                let there = *self
                    .floors
                    .get(i)
                    .ok_or_else(|| Error::index("tuple index out of range"))?;
                if there != ANY_FLOOR && there != floor {
                    continue;
                }
            }
            on.push(i as i64);
        }
        Ok(on
            .iter()
            .copied()
            .find(|&i| i >= start)
            .or_else(|| on.first().copied()))
    }

    /// The places along the path where the big boulders stand as the way has them there: before
    /// its last push or after it, or after the next, a boulder moving before the player steps up
    /// after it. Pushed a cell further than the way said, one shut the way on, and P went on
    /// saying it; and a way back past where a boulder was pushed from was taken up as the push
    /// began (sun_machamp_shove).
    fn placed(&self, boulders: &Boulders) -> Among {
        if self.boulders.is_empty() {
            return None;
        }
        let layout = boulders.layout();
        let here = |(at, state): &(usize, &Arc<Standing>)| {
            let next = state.after.as_ref();
            next.is_some_and(|after| after.boulders == layout)
                || self.boulders[at.saturating_sub(LAGS)..at + 1]
                    .iter()
                    .any(|one| one.boulders == layout)
        };
        let placed = self.boulders.iter().enumerate().filter(here);
        Some(placed.map(|(at, _state)| at as i64).collect())
    }
}

/// A way through the belts' switch, waiting at the switch for it to be pressed (`Guide.to`).
#[derive(Debug, Clone, PartialEq)]
struct After {
    /// What the way goes on to once the switch is pressed.
    key: Key,
    /// The belts as the switch turns them: the way goes on once the ground has them so.
    belts: IndexMap<Cell, &'static str>,
    hm: bool,
    /// The field's `visit` when the way was found: a warp leaves it.
    visit: Option<(i64, i64)>,
}

/// Seconds between looks, while a way waits at the switch, at whether it has been pressed.
pub const AFTER_EVERY: f64 = 0.5;

/// Cells of a path either side of one that say which way it bends there (`round`): fewer say the
/// eighths the cells step by, and up Megalo Tower, 24 cells from its middle, many more would say the
/// far side of the bend.
pub const BEND: i64 = 12;

/// Degrees a path may turn off the key held before another walks it (`round`): the 22.5 to the
/// eighth's edge, and 10 for a path that crosses from one side of the ramp to the other.
pub const KEPT: f64 = 32.5;

/// Seconds a search in a player's run goes on before it is given up, saying no path was found in
/// time: on P's thread (`Guide.searched`), and on the main loop too (`Guide.seek`), where pa3ds
/// answers no key until it ends, so nothing else could stop it. P to Hau'oli City's Shopping Mall,
/// shuttered, from the way out to Route 2 held pa3ds 29 s (spike 336).
pub const SEARCH_LIMIT: f64 = 10.0;

/// `NotReadyError`: an answer still being worked out on P's thread (`Guide.later`): the key that
/// asked for it waits, pressed again each poll until it comes (`Navigator.press`).
pub fn not_ready() -> Error {
    Error::new(Kind::NotReadyError, "")
}

/// Work on P's thread, given up when `stop` is set (`pathfind.stopping`).
pub(crate) struct Job<T> {
    /// What it answers: asked anything else, it is given up (`Guide.later`).
    asked: Box<dyn Any>,
    pub(crate) stop: Arc<Event>,
    pub(crate) done: Arc<Event>,
    /// What it answered or raised, raised again on the main loop, where a reader's errors are
    /// caught; None, given up. Python's `value` and `error`.
    answer: Arc<Mutex<Option<Result<T>>>>,
}

/// Sets its event once dropped: Python's `finally`, the work answering, raising or panicking.
struct SetOnDrop(Arc<Event>);

impl Drop for SetOnDrop {
    fn drop(&mut self) {
        self.0.set();
    }
}

impl<T: Send + 'static> Job<T> {
    /// `_job(asked)`.
    fn new(asked: Box<dyn Any>) -> Self {
        Job {
            asked,
            stop: Arc::new(Event::new()),
            done: Arc::new(Event::new()),
            answer: Arc::new(Mutex::new(None)),
        }
    }

    /// Run `work` on a thread of its own, named P, keeping what it answers or raises.
    fn start(&self, work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<()> {
        let (stop, done, answer) = (self.stop.clone(), self.done.clone(), self.answer.clone());
        std::thread::Builder::new()
            .name("P".to_string())
            .spawn(move || {
                let _done = SetOnDrop(done);
                pathfind::stopping(Some(stop));
                match work() {
                    Err(error) if error.is(Kind::StoppedError) => {}
                    answered => *lock(&answer) = Some(answered),
                }
            })?;
        Ok(())
    }

    /// What it answered, or raised, once it is done: none where it was given up, or panicked,
    /// which Python's `value` of None would have raised over in its asker.
    fn taken(&self) -> Result<T> {
        lock(&self.answer)
            .take()
            .unwrap_or_else(|| Err(Error::new(Kind::RuntimeError, "P's thread gave no answer")))
    }
}

/// A search on P's thread (`Guide.seek`), taken up by the first poll after it finishes.
pub(crate) struct Search {
    say: Rc<dyn Fn(&str)>,
    /// The field's `visit` as it began: a way found on a map the player has warped off is
    /// dropped.
    visit: Option<(i64, i64)>,
    since: f64,
    pub(crate) job: Job<Searched>,
    /// Whether a key waits on it, the working sound playing (`Guide.searched`).
    waited: bool,
}

/// What a search on P's thread leaves: Python's `_Search.worker`, the copy of the guide it ran in,
/// whose way is followed once it has finished, and `said`, what it said, to say once it has
/// finished.
pub(crate) struct Searched {
    guidance: Option<Guidance>,
    after: Option<After>,
    said: Vec<String>,
}

/// A copy of the guide to work on P's thread (`Guide._worker`): Python's `copy.copy(self)`, made
/// again on the thread out of what can go there. The field stays on the main loop: the copy is
/// handed the `visit` it had and the ground read there, all that `to`, `_pushes` and
/// `_reachable` ask of it. What it tells and logs goes nowhere, as they do neither, and what
/// waits at the switch starts empty, as `to` drops it first. The way being walked is a copy, as
/// it was when the work began, where Python's is the one the main loop goes on with.
struct Worker {
    played: bool,
    visit: Option<(i64, i64)>,
    place: Place,
    label: Label,
    name_of: NameOf,
    wording: Navigation,
    clock: Clock,
    moves: IndexMap<i64, String>,
    words: StepWords,
    routes: bool,
    slack: i64,
    guidance: Option<Guidance>,
    ground: Ground,
    /// The main loop's words and compass, put in place on P's thread, which has its own.
    in_place: InPlace,
    compass: Compass,
}

/// The field P's thread is handed: the `visit` it had, and nothing it can read.
struct Visited(Option<(i64, i64)>);

impl Visited {
    fn unread() -> Error {
        Error::new(Kind::RuntimeError, "the field is read on the main loop")
    }
}

impl FieldSource for Visited {
    fn visit(&self) -> Option<(i64, i64)> {
        self.0
    }

    fn poll(&self) -> Result<Option<Field>> {
        Err(Visited::unread())
    }

    fn interactables(&self, _where: &Field) -> Result<Field> {
        Err(Visited::unread())
    }

    fn ground(&self, _where: &Field) -> Result<Ground> {
        Err(Visited::unread())
    }

    fn held(&self) -> Result<bool> {
        Err(Visited::unread())
    }
}

impl Worker {
    /// The copy, on P's thread, with the main loop's words and compass.
    fn guide(self) -> Result<Guide> {
        self.in_place.put()?;
        self.compass.put();
        Ok(Guide {
            played: self.played,
            threaded: false,
            search: None,
            jobs: RefCell::new(IndexMap::new()),
            #[cfg(test)]
            instead_of_to: None,
            field: Rc::new(Visited(self.visit)),
            place: self.place,
            label: self.label,
            name_of: self.name_of,
            tell: Rc::new(|_text: &str| {}),
            log: Rc::new(|_line: &str| {}),
            wording: self.wording,
            clock: self.clock,
            moves: self.moves,
            words: self.words,
            routes: self.routes,
            slack: self.slack,
            guidance: self
                .guidance
                .map(|guidance| Rc::new(RefCell::new(guidance))),
            drift: Vec::new(),
            reached: RefCell::new(None),
            after: None,
            after_next: 0.0,
            ground: Some(self.ground),
        })
    }
}

/// What the navigator reads the map through: ORAS's `field.FieldReader`, or Sun's reader.
pub trait FieldSource {
    /// `visit`, a property in Python.
    fn visit(&self) -> Option<(i64, i64)>;

    fn poll(&self) -> Result<Option<Field>>;

    fn interactables(&self, r#where: &Field) -> Result<Field>;

    fn ground(&self, r#where: &Field) -> Result<Ground>;

    /// Whether an event of the game's holds the player: a script walking them, a talk, a
    /// menu, a battle starting; never while they walk free. Read only as a way is about to be
    /// found again (`Guide._again`), so a replay of a tape that never pressed P reads nothing
    /// new.
    fn held(&self) -> Result<bool>;
}

/// `Callable[[], float]`: `time.monotonic` unless a test or a tape says otherwise.
pub type Clock = Arc<dyn Fn() -> f64 + Send + Sync>;

/// Where a way falls short by a room of thin ice not yet cleared, the way onto it and over every
/// whole tile once, ending on one of its exits, which clears it; None where there is no such
/// room, or no such way. Each of Sootopolis Gym's corridors up to Wallace is shut until the room
/// below it is cleared, and P to him stopped there, "26 north, then can't continue" (spike 167).
/// From inside the room the way goes on from where the player stands; from outside it, onto
/// whichever edge tile it can be crossed from, nearest first.
fn over_ice(
    r#where: &Field,
    ground: &Ground,
    path: &Option<Vec<Step>>,
    heading: &str,
) -> Result<Option<Vec<Step>>> {
    let end = match path {
        None => r#where.cell,
        Some(path) => {
            path.last()
                .ok_or_else(|| Error::index("tuple index out of range"))?
                .cell
        }
    };
    let rooms: Vec<&IceRoom> = ground.ice.iter().filter(|room| !room.cleared).collect();
    let inside = rooms
        .iter()
        .find(|room| room.cells().contains_key(&r#where.cell))
        .copied();

    let off = |room: &IceRoom| -> Result<i64> {
        room.exits
            .iter()
            .map(|&(x, z)| (end.0 - x).abs() + (end.1 - z).abs())
            .min()
            .ok_or_else(|| Error::value("min() iterable argument is empty"))
    };

    let room = match inside {
        Some(room) => Some(room),
        None => {
            let mut best: Option<(&IceRoom, i64)> = None;
            for &room in &rooms {
                let away = off(room)?;
                if best.is_none_or(|(_, least)| away < least) {
                    best = Some((room, away));
                }
            }
            best.map(|(room, _)| room)
        }
    };
    let Some(room) = room else {
        return Ok(None);
    };
    if inside.is_none() && off(room)? > ICE_REACH {
        return Ok(None);
    }
    let cells = room.cells();
    let mut once: HashSet<Cell> = HashSet::new();
    for (&cell, &state) in &cells {
        if state == WHOLE && ground.open_at(cell, Some(room.height))? {
            once.insert(cell);
        }
    }
    let mut free: HashSet<Cell> = HashSet::new();
    for (&cell, &state) in &cells {
        if state == SOLID && ground.open_at(cell, Some(room.height))? {
            free.insert(cell);
        }
    }
    if inside.is_some() {
        let over = pathfind::cover(
            r#where.cell,
            once.iter().copied(),
            free.iter().copied(),
            room.exits.iter().copied(),
        );
        return match over {
            None => Ok(None),
            Some(over) => Ok(Some(ground.follow(&over, None)?)),
        };
    }
    let mut edge: Vec<Cell> = Vec::new();
    for &cell in &once {
        let mut any = false;
        for (_, (dx, dz)) in pathfind::STEPS {
            let near = (cell.0 + dx, cell.1 + dz);
            if !cells.contains_key(&near) && ground.passable_at(near, Some(room.height))? {
                any = true;
                break;
            }
        }
        if any {
            edge.push(cell);
        }
    }
    edge.sort_by_key(|cell| {
        (
            (cell.0 - r#where.cell.0).abs() + (cell.1 - r#where.cell.1).abs(),
            *cell,
        )
    });
    for entry in edge {
        let aim = Interactable {
            height: Some(room.height),
            ..Interactable::new("exits", "ice", entry)
        };
        let goals: IndexMap<Cell, Option<&'static str>> = IndexMap::from([(entry, None)]);
        let onto = ground.find(
            r#where.cell,
            &goals,
            heading,
            Some(&aim),
            false,
            Some(&|cell: Cell| Ok(!cells.contains_key(&cell) && ground.passable(cell)?)),
        )?;
        if !reached(ground, &aim, &goals, &onto)? {
            continue;
        }
        let mut onto = onto.expect("a way that reached the entry was found");
        let across = pathfind::cover(
            entry,
            once.iter().copied(),
            free.iter().copied(),
            room.exits.iter().copied(),
        );
        if let Some(across) = across {
            let followed = ground.follow(&across, onto.last())?;
            onto.extend_from_slice(py::slice_from(&followed, 1));
            return Ok(Some(onto));
        }
    }
    Ok(None)
}

/// Under the water, where the thing is in a pocket walled off from the player's: the way to the
/// nearest deep water the player can reach whose sea above reaches a dive spot over the thing's
/// pocket, to rise to the surface through, and what to do there, said after "can't continue": go
/// to that spot, the nearest, by its bearing from there, which is where the list puts it once they
/// have risen. None above the water, or where no light joins the two. Under Route 126 the player
/// dived into a pocket with no way to Sootopolis City's (omega_ruby_route-126-dive.ctm, spike
/// 165). Where the ground has no light to rise through at all, nothing is searched: Sun has none,
/// and the thing's pocket, found over all of Route 1, held P up 5.7 s to an item ball it could
/// not reach (sun_pathfinding_glitch).
fn dive_again(
    start: Cell,
    ground: &Ground,
    goals: &IndexMap<Cell, Option<&'static str>>,
    heading: &str,
) -> Result<Option<(Vec<Step>, String)>> {
    if ground.surfaces.is_empty() {
        return Ok(None);
    }
    let r#box = ground.r#box(start, goals.keys().copied())?;
    let theirs: HashSet<Cell> = pocket(goals.keys().copied(), ground, &r#box)?
        .into_iter()
        .filter(|cell| ground.surfaces.contains_key(cell))
        .collect();
    if theirs.is_empty() {
        return Ok(None);
    }
    let aim: IndexMap<Cell, Option<&'static str>> = ground
        .surfaces
        .iter()
        .filter(|(_, joined)| joined.iter().any(|cell| theirs.contains(cell)))
        .map(|(&cell, _)| (cell, None))
        .collect();
    let walkable = |cell: Cell| ground.passable(cell);
    let ledge = |cell: Cell| ground.ledge(cell);
    let toll = |cell: Cell, step: Cell| ground.toll(cell, step);
    let found = pathfind::find(
        start,
        &aim,
        &walkable,
        r#box,
        &pathfind::Options {
            heading,
            ledge: Some(&ledge),
            toll: Some(&toll),
            ..pathfind::Options::default()
        },
    )?;
    let Some(found) = found else {
        return Ok(None);
    };
    let up = ground.follow(&pathfind::cells(&found), None)?;
    let rise = up
        .last()
        .ok_or_else(|| Error::index("tuple index out of range"))?
        .cell;
    // ponytail: the spot nearest as the crow flies, the sea's own way there not found; a way with
    // Surf from the light would say it.
    let joined = ground
        .surfaces
        .get(&rise)
        .ok_or_else(|| Error::key(format!("({}, {})", rise.0, rise.1)))?;
    let down = joined
        .iter()
        .filter(|cell| theirs.contains(cell))
        .min_by_key(|cell| ((cell.0 - rise.0).abs() + (cell.1 - rise.1).abs(), **cell))
        .copied()
        .ok_or_else(|| Error::value("min() iterable argument is empty"))?;
    Ok(Some((
        up,
        format!(
            ", {}",
            own("p-surface", &[("bearing", &field::bearing(rise, down)?)])
        ),
    )))
}

/// Every open cell inside `box` joined side to side to any of `cells`, and the cells.
fn pocket(
    cells: impl IntoIterator<Item = Cell>,
    ground: &Ground,
    r#box: &pathfind::Box,
) -> Result<HashSet<Cell>> {
    let mut seen: HashSet<Cell> = cells.into_iter().collect();
    let mut todo: Vec<Cell> = seen.iter().copied().collect();
    while let Some((x, z)) = todo.pop() {
        for (_, (dx, dz)) in pathfind::STEPS {
            let near = (x + dx, z + dz);
            if !seen.contains(&near) && r#box.holds(near) && ground.open(near)? {
                seen.insert(near);
                todo.push(near);
            }
        }
    }
    Ok(seen)
}

/// `up_to`'s answer: the goals, path, and who stands in the way.
type Past = (
    IndexMap<Cell, Option<&'static str>>,
    Vec<Step>,
    Option<Interactable>,
);

/// `_through`'s answer: the way as if nobody stood anywhere, with its goals, how far along it
/// the first who does stands, and who it is.
type Through = (
    IndexMap<Cell, Option<&'static str>>,
    Vec<Step>,
    Option<usize>,
    Option<Interactable>,
);

/// The way to step to line up with the leg from `path[at]`, where the player stands off its
/// line and would catch a wall's corner on it: `west`, said "a little west" (`nudged`). None
/// where they are lined up,
/// or nothing beside the leg is in the way: off the line in open ground, the step is taken.
///
/// In Seafloor Cavern the way north was a gap a cell wide between two pillars, and the player,
/// told "2 north" there, stood 0.18 to 0.46 of a cell east or west of its line and was refused it
/// for a hundred seconds (movie38, spike 202). None on a ground with a search of its own, whose
/// way sets off from where the player stands (`Ground.search`).
fn nudge(
    ground: &Ground,
    place: Option<(f64, f64)>,
    path: &[Cell],
    at: i64,
) -> Result<Option<&'static str>> {
    let Some(place) = place else {
        return Ok(None);
    };
    if at + 1 >= path.len() as i64 || ground.search.is_some() {
        return Ok(None);
    }
    let cell = path[at as usize];
    let next = path[at as usize + 1];
    let (dx, dz) = (next.0 - cell.0, next.1 - cell.1);
    if dx.abs() + dz.abs() != 1 {
        return Ok(None);
    }
    let off = if dx == 0 {
        place.0 - cell.0 as f64
    } else {
        place.1 - cell.1 as f64
    };
    if off.abs() <= LINED_UP {
        return Ok(None);
    }
    let side = if off > 0.0 { 1 } else { -1 };
    let mut ahead: Vec<Cell> = Vec::new();
    for &step in &path[at as usize + 1..] {
        let last = ahead.last().copied().unwrap_or(cell);
        if (step.0 - last.0, step.1 - last.1) != (dx, dz) {
            break;
        }
        ahead.push(step);
    }
    let mut all = true;
    for &(x, z) in &ahead {
        let beside = if dx == 0 {
            (x + side, z)
        } else {
            (x, z + side)
        };
        if !ground.open(beside)? {
            all = false;
            break;
        }
    }
    if all {
        return Ok(None);
    }
    Ok(Some(if dx == 0 {
        if side > 0 {
            pathfind::WEST
        } else {
            pathfind::EAST
        }
    } else if side > 0 {
        pathfind::NORTH
    } else {
        pathfind::SOUTH
    }))
}

/// The way to step, as it is said: "a little west".
fn nudged(nudge: &str) -> String {
    own("p-nudge", &[("way", &pathfind::way(nudge))])
}

/// Whether a player told `nudge` now stands within `LINED_UP` of the line it was for.
fn lined(nudge: &str, place: (f64, f64), cell: Cell) -> bool {
    if nudge == pathfind::WEST || nudge == pathfind::EAST {
        (place.0 - cell.0 as f64).abs() <= LINED_UP
    } else {
        (place.1 - cell.1 as f64).abs() <= LINED_UP
    }
}

/// Whether a way through `cells` breaks a rock in the water, which Sun's Sharpedo Jet does
/// (`JET`).
fn jets(ground: &Ground, cells: &[Cell]) -> bool {
    cells
        .iter()
        .any(|cell| ground.cleared.get(cell) == Some(&JET))
}

/// Whether `ground` takes the step from `cell` to `step`, a step of a way found on another: into
/// a cell it walks, not up a slope it walks only down, or over a ledge or a mud pit's mud it jumps
/// (`Ground.ledge`, `Ground.over`). A ground with a search of its own takes every step of such a
/// way but one into what a move clears, or onto water where it does not surf: Sun's ways go
/// round a body by its shape, through cells closed for it, so P to a rock past another said
/// "then can't continue" and not what it needed.
fn walks(ground: &Ground, cell: Cell, step: Cell) -> Result<bool> {
    if ground.search.is_some() {
        return Ok(!ground.cleared.contains_key(&step)
            && (ground.surf || (!ground.water(step, None)? && !ground.rough.contains(&step))));
    }
    let way = pathfind::towards(cell, step);
    if ground.ledge(step)? == Some(way) || ground.over(step)? {
        return Ok(true);
    }
    Ok(ground.passable(step)?
        && ground.ledge(step)?.is_none_or(|ledge| ledge == way)
        && ground.ledge(cell)?.is_none_or(|ledge| ledge == way)
        && ground.joined(cell, step)?)
}

/// The ways a big boulder is to be pushed, whose sides a way to it ends on: `push` where it
/// can be pushed so, otherwise every way it can be (`Interactable.pushes`); none for anything
/// else, and for a boulder no push moves.
fn sides(item: &Interactable, push: Option<&str>) -> HashSet<&'static str> {
    let ways: HashSet<&'static str> = item.pushes.iter().flatten().map(|&(way, _)| way).collect();
    match push.and_then(|push| ways.get(push).copied()) {
        Some(push) => HashSet::from([push]),
        None => ways,
    }
}

/// `goals` kept to those faced the ways in `sides`: beside a boulder, facing it is the way it
/// is pushed from there (P left the player south of a boulder that moves only east). All of
/// them where none of those is open.
fn aimed(
    goals: IndexMap<Cell, Option<&'static str>>,
    sides: &HashSet<&'static str>,
) -> IndexMap<Cell, Option<&'static str>> {
    let kept: IndexMap<Cell, Option<&'static str>> = goals
        .iter()
        .filter(|(_, way)| way.is_some_and(|way| sides.contains(way)))
        .map(|(&cell, &way)| (cell, way))
        .collect();
    if kept.is_empty() { goals } else { kept }
}

/// Where a way to `item` across `ground` ends: its cells, or beside it, and beside a big
/// boulder a side it is pushed from, `push` where it can be pushed so (`_sides`, `_aimed`).
fn aims(
    ground: &Ground,
    item: &Interactable,
    push: Option<&str>,
) -> Result<IndexMap<Cell, Option<&'static str>>> {
    Ok(aimed(ground.goals(item)?, &sides(item, push)))
}

/// Whether a way found ends at the thing: on one of `goals`, on the floor it was walked to
/// there (`Ground.walked`, `Ground.ends_at`). `path[-1]` raises on an empty path as Python's
/// index does.
fn reached(
    ground: &Ground,
    item: &Interactable,
    goals: &IndexMap<Cell, Option<&'static str>>,
    path: &Option<Vec<Step>>,
) -> Result<bool> {
    let Some(path) = path else {
        return Ok(false);
    };
    let last = path
        .len()
        .checked_sub(1)
        .ok_or_else(|| Error::index("tuple index out of range"))?;
    let end = path[last].cell;
    if !goals.contains_key(&end) {
        return Ok(false);
    }
    let walked = ground.walked(&path[last..])?;
    ground.ends_at(item, end, walked[0])
}

/// `ground` for a way to `item`: to a big boulder, a way round it. Where Strength walks
/// through a boulder on the way to something past it, a way through this one to its far side
/// leaves the boulder pushed ahead of the player, and no side to push it from: Shift and P said
/// "to push east: Strength 2 west, 1 west" from a boulder's east side, on a path it fills
/// (or_boulder_pathfinding_glitch).
fn round_it(ground: Ground, item: &Interactable) -> Ground {
    if item.pushes.is_none() {
        return ground;
    }
    let cells: HashSet<Cell> = item.cells().into_iter().collect();
    Ground {
        boulders: Arc::new(ground.boulders.without(&cells)),
        cleared: ground
            .cleared
            .iter()
            .filter(|(cell, _move)| !cells.contains(*cell))
            .map(|(&cell, &r#move)| (cell, r#move))
            .collect(),
        ..ground
    }
}

/// How far a cell is from the nearest of a thing's, in cells.
fn off(cell: Cell, thing: &Interactable) -> f64 {
    // `math.dist`, which is `hypot` of the differences.
    thing
        .cells()
        .iter()
        .map(|other| py::hypot((cell.0 - other.0) as f64, (cell.1 - other.1) as f64))
        .fold(f64::INFINITY, f64::min)
}

/// The way P finds to a thing, before it is said (`Guide._way`).
struct Way {
    /// The ground it was found on.
    ground: Ground,
    goals: IndexMap<Cell, Option<&'static str>>,
    path: Option<Vec<Step>>,
    /// Whether it ends short of the thing.
    short: bool,
    /// Whether it ends clearing a room of thin ice, the way on.
    ice: bool,
    /// Whether, short, no way reaches the thing even with every move, nobody standing anywhere
    /// and every doorway and scene spot crossed (`Guide._nowhere`): no other search finds one.
    nowhere: bool,
}

/// How far along `path` the cell nearest `cell` is, `among` the places given, when one is
/// within `slack` cells of it either way, the furthest along of the nearest; or None.
fn near(path: &[Cell], cell: Cell, slack: i64, among: &Among) -> Option<i64> {
    let best = path
        .iter()
        .enumerate()
        .filter(|&(at, _cell)| holds(among, at as i64))
        .map(|(at, &(x, z))| ((x - cell.0).abs().max((z - cell.1).abs()), -(at as i64)))
        .min();
    match best {
        Some(best) if best.0 <= slack => Some(-best.1),
        _ => None,
    }
}

/// What is left of the way from its `at`th cell, said from where the player stands: the leg
/// in hand by the camera now, the legs after by where each starts (`leaned`).
fn left(guidance: &Guidance, at: i64, r#where: &Field) -> Result<String> {
    let leg = guidance
        .legs
        .iter()
        .position(|leg| leg.end > at)
        .expect("a leg ends past the cell");
    let rest = rest(&guidance.legs, leg, at)?;
    let mut legs = vec![if r#where.circling.is_some() {
        rest
    } else {
        Leg { lean: None, ..rest }
    }];
    legs.extend_from_slice(&guidance.legs[leg + 1..]);
    spoken(&legs, r#where, &guidance.crossings)
}

/// Each leg after the first said by where the camera's regions say up will walk where it
/// starts (`Field.lean_at`), as the player turns onto it and the game reads the camera again; a
/// held key keeps the angle it set off with, so a leg is never cut where the camera turns
/// along it. The first is walked from where the player stands, by the camera now, or where they
/// walk into another region, by the one the camera eases to (`Field.lean_here`).
fn leaned(legs: Vec<Leg>, cells: &[Cell], r#where: &Field) -> Result<Vec<Leg>> {
    if let Some(circling) = &r#where.circling {
        return round(legs, cells, circling);
    }
    let Some(lean_at) = &r#where.lean_at else {
        return Ok(legs);
    };
    if legs.is_empty() {
        return Ok(legs);
    }
    let first = match &r#where.lean_here {
        None => legs[0].clone(),
        Some(lean_here) => Leg {
            lean: (lean_here.0)()?,
            ..legs[0].clone()
        },
    };
    let mut out = vec![first];
    for pair in legs.windows(2) {
        let (before, leg) = (&pair[0], &pair[1]);
        out.push(Leg {
            lean: (lean_at.0)(cells[before.end as usize])?,
            ..leg.clone()
        });
    }
    Ok(out)
}

/// Legs under a camera that circles with the player (`Field.circling`): the way the path
/// bends (`BEND`) against the way up walks there, and each stretch one key walks a leg. Up
/// Megalo Tower, "2 northeast, 19 north, 20 northeast, 21 north, 18 northwest" and seven more
/// were all up, held. A leg that is more than walking keeps its own words.
pub(crate) fn round(legs: Vec<Leg>, cells: &[Cell], up_at: &Circling) -> Result<Vec<Leg>> {
    let mut out: Vec<Leg> = Vec::new();
    let mut start = 0;
    for leg in legs {
        if !leg.plain() {
            start = leg.end;
            out.push(leg);
            continue;
        }
        let long = leg.end - start;
        for at in start + 1..leg.end + 1 {
            // A step to a corner is two cells of the path, or one: each cell its share.
            let steps = py::floordiv((at - start) * leg.steps, long)
                - py::floordiv((at - 1 - start) * leg.steps, long);
            let (behind, ahead) = ((at - BEND).max(0), (at + BEND).min(cells.len() as i64 - 1));
            let ((x, z), (to_x, to_z)) = (cells[behind as usize], cells[ahead as usize]);
            let off = ((to_x - x) as f64).atan2((z - to_z) as f64).to_degrees()
                - (up_at.0)(cells[py::floordiv(behind + ahead, 2) as usize])?;
            if let Some(last) = out.last_mut()
                && last.plain()
                && last.how == leg.how
            {
                let held = pathfind::EIGHTHS
                    .iter()
                    .position(|&way| way == last.direction)
                    .ok_or_else(|| {
                        Error::new(Kind::ValueError, "tuple.index(x): x not in tuple")
                    })?;
                if remainder(off - (held as i64 * 45) as f64, 360.0)?.abs() <= KEPT {
                    last.steps += steps;
                    last.end = at;
                    continue;
                }
            }
            out.push(Leg {
                direction: pathfind::EIGHTHS[py::modulo(py::round(off / 45.0)?, 8) as usize],
                steps,
                end: at,
                lean: Some(0),
                ..leg.clone()
            });
        }
        start = leg.end;
    }
    Ok(out)
}

/// What a leg is walked with, and the way it is said.
fn key(leg: &Leg) -> (&str, String) {
    (&leg.how, pathfind::way_with(leg.direction, leg.lean))
}

/// Each leg of `path` that ends in another place than it starts in, by its end, with what
/// the game calls that place. From Verdanturf Town's east end the way to its houses goes out
/// onto Route 117 and back, and said bare, "10 east" led the player out of the town with no
/// word of why (or_pathfinding_through_multiple_entrances); asked for instead: "10
/// east into Route 117, ..., 23 west into Verdanturf Town"). Two zones of one place, as Route
/// 119's, are one place. The zone is the grid's block's, or where there is none the ground's
/// own (`Ground.zone_of`), Sun's.
fn crossings(
    ground: &Ground,
    path: &[Cell],
    legs: &[Leg],
    place: &Place,
) -> Result<IndexMap<i64, String>> {
    let zone_of: Box<dyn Fn(Cell) -> Result<Option<i64>> + '_> =
        match (&ground.zone_of, &ground.grid) {
            (Some(zone_of), _) => Box::new(|cell| Ok(zone_of(cell))),
            (None, Some(grid)) => Box::new(|cell| grid.of(cell).map(Some)),
            (None, None) => return Ok(IndexMap::new()),
        };
    let mut out: IndexMap<i64, String> = IndexMap::new();
    let mut start = 0;
    for leg in legs {
        let cell = |i: i64| -> Result<Cell> {
            usize::try_from(i)
                .ok()
                .and_then(|i| path.get(i))
                .copied()
                .ok_or_else(|| Error::index("tuple index out of range"))
        };
        let here = zone_of(cell(start)?)?;
        let there = zone_of(cell(leg.end)?)?;
        if here != there
            && let (Some(here), Some(there)) = (here, there)
            && here != NO_ZONE
            && there != NO_ZONE
        {
            let into = place(there)?;
            if let Some(into) = into
                && Some(&into) != place(here)?.as_ref()
            {
                out.insert(leg.end, into);
            }
        }
        start = leg.end;
    }
    Ok(out)
}

/// Legs as the player's keys walk them: by the compass on the grid, and on a rail or under a
/// camera behind the player, where the keys work from it, from the way it looks (spikes 105 and
/// 239). A run of legs a current, a grind rail or a belt carries the player along is said as one,
/// by where it leaves them (`CARRIED`). A leg into another place says it (`_crossings`). The way
/// is said as far as its first vine, then how many more it rides: up Coumarine Gym, every
/// press said all 17 vines and the legs between, again at each step. So is
/// a way through Laverre Gym's teleporters, "6 north, teleporter, then 3 more teleporters".
fn spoken(legs: &[Leg], r#where: &Field, crossings: &IndexMap<i64, String>) -> Result<String> {
    if let Some(heading) = r#where.heading {
        let angled = match r#where.bearing {
            Some(bearing) => pathfind::off(bearing, heading)?.abs() > ANGLED,
            None => false,
        };
        return pathfind::turned(legs, heading, angled, r#where.turning);
    }
    // Python's `legs.index(jumps[0])`: the first leap, as no plain leg equals one.
    let jumps: Vec<usize> = (0..legs.len())
        .filter(|&i| legs[i].more().is_some())
        .collect();
    let more = jumps.len() as i64 - 1;
    let legs = if more > 0 {
        &legs[..jumps[0] + 1]
    } else {
        legs
    };
    let mut parts: Vec<String> = Vec::new();
    let (mut drift, mut how) = ((0, 0), "");
    for leg in legs.iter().map(Some).chain([None]) {
        if drift != (0, 0) && leg.is_none_or(|leg| leg.how != how) {
            let message = carried(how).ok_or_else(|| Error::key(py::repr(how)))?;
            parts.push(own(
                message,
                &[("bearing", &field::bearing((0, 0), drift)?)],
            ));
            drift = (0, 0);
        }
        if let Some(leg) = leg
            && carried(&leg.how).is_some()
        {
            let (dx, dz) =
                carried_step(leg.direction).ok_or_else(|| Error::key(py::repr(leg.direction)))?;
            drift = (drift.0 + dx * leg.steps, drift.1 + dz * leg.steps);
            how = &leg.how;
            continue;
        }
        if let Some(leg) = leg {
            parts.push(match crossings.get(&leg.end) {
                None => leg.to_string(),
                Some(into) => own("p-into", &[("leg", &leg.to_string()), ("place", into)]),
            });
        }
    }
    if more > 0 {
        let tail = legs[jumps[0]].more().unwrap_or_default();
        parts.push(own(tail, &[("count", &more)]));
    }
    Ok(parts.join(", "))
}

/// Whether a warp put the player in the zone the way was found in, on the cell the way's next
/// teleport puts them: a teleporter pad's is a warp, which may build the player a new model (not
/// measured, spike 265), and the way goes on from where it lands them as across a teleport that
/// keeps it.
fn landed(r#where: &Field, guidance: &Guidance, visit: Option<(i64, i64)>) -> bool {
    let (Some(visit), Some(was)) = (visit, guidance.visit) else {
        return false;
    };
    if visit.1 != was.1 {
        return false;
    }
    let leg = guidance
        .legs
        .get(guidance.leg as usize..)
        .unwrap_or(&[])
        .iter()
        .find(|one| one.teleported);
    leg.is_some_and(|leg| guidance.path[leg.end as usize] == r#where.cell)
}

/// Degrees between two bearings, the short way round.
fn apart(one: f64, other: f64) -> f64 {
    (py::modulo_f(one - other + 180.0, 360.0) - 180.0).abs()
}

/// `Callable[[Interactable, int], str]`: what a thing is said as (`Navigator.label`).
pub type Label = Arc<dyn Fn(&Interactable, i64) -> Result<String> + Send + Sync>;
/// `Callable[[Interactable, int], str]`: what a thing is called (`Navigator.name_of`).
pub type NameOf = Arc<dyn Fn(&Interactable, i64) -> Result<String> + Send + Sync>;
/// `Callable[[str], None]`: say something about the way unasked (`Navigator._tell`).
pub type Tell = Rc<dyn Fn(&str)>;
/// `Callable[[int], str | None]`: what the game calls the place a zone is in. It reads the
/// game's words, so it can raise.
pub type Place = Arc<dyn Fn(i64) -> Result<Option<String>> + Send + Sync>;

/// P and guiding: the way on foot to a thing, said as its legs, and the player followed along
/// it, the next leg said at each turn and the thing on arriving.
pub struct Guide {
    /// Whether a player is at the keys, a search given up after `SEARCH_LIMIT` (`seek`). A
    /// replay presses no keys, and finds what ways it finds where they are asked for, however
    /// long each takes, so that it says the same whatever the machine (ADR-0041).
    played: bool,
    /// Whether P searches on a thread of its own (`seek`).
    threaded: bool,
    /// The search running on P's thread, or None.
    pub(crate) search: Option<Search>,
    /// The other work on P's thread, by its kind, until its answer is taken (`later`).
    pub(crate) jobs: RefCell<IndexMap<&'static str, Job<Box<dyn Any + Send>>>>,
    /// What P's thread does in place of `to`, as Python's tests monkeypatch `Guide.to`.
    #[cfg(test)]
    pub(crate) instead_of_to: Option<Arc<dyn Fn() + Send + Sync>>,
    field: Rc<dyn FieldSource>,
    /// What the game calls the place a zone is in.
    place: Place,
    label: Label,
    name_of: NameOf,
    /// Says what is said unasked as the player walks (`Navigator._tell`).
    pub(crate) tell: Tell,
    log: Log,
    /// Whether a way is followed turn by turn (`[pa3ds.navigation]`).
    wording: Navigation,
    clock: Clock,
    /// What a leg on water, through a bush or through a rock is said with, by the move's
    /// number: the game's name for the move, out of the ROM's move names, or `OWN_MOVE_WORDS`
    /// when there is no ROM to read it from.
    moves: IndexMap<i64, String>,
    /// The game's words a landform says its steps with (`Ground.words`): what a leg up a sandy
    /// slope is said with, the game's name for the Mach Bike, where the player is not on it; and
    /// a hop up a bumpy slope and a leg along a rail, its name for the Acro Bike, said on it too
    /// (spikes 159, 267 and 271).
    words: StepWords,
    /// Whether the field's walls are read, so P can find a way: a way found without them
    /// would lead through them.
    routes: bool,
    /// Cells either way a player may be off the path and still be walking it. None in ORAS,
    /// where every step lands in a cell of the grid. Sun's player walks anywhere, a body a cell
    /// and a half across, and drifts a cell off a straight leg as a matter of course: counted
    /// as leaving the path, every such step found a new one and said it, several times a second
    /// (sun_6.ctm, 2026-09-26).
    slack: i64,
    /// The way being walked, or None. Shared with the call that is holding it (`to`'s `held`),
    /// as one object in Python, so it is an `Rc<RefCell<Guidance>>`.
    pub guidance: Option<Rc<RefCell<Guidance>>>,
    /// Where the player was last looked at on the water and every cell a current carries them
    /// through from there, so it is said once (`swept`).
    drift: Vec<Cell>,
    /// What `reachable` last answered, where and on which visit, with the things it judged:
    /// the keys walk the list a category at a time, and asked again for every listing, whose
    /// people walk about, each press judged it all again.
    reached: RefCell<Option<(Asked, HashSet<Key>, HashSet<Key>)>>,
    /// The thing a way through the belts' switch goes on to once it is pressed, or None.
    after: Option<After>,
    /// When to look next at whether the switch has been pressed.
    after_next: f64,
    /// The ground the census reads once for every way it finds (`ways`), and a search on P's
    /// thread reads before it starts (`seek`); None, where each way reads the field's afresh.
    ground: Option<Ground>,
}

/// What `reachable` is asked: the zone, the player's cell and the visit.
type Asked = (i64, Cell, Option<(i64, i64)>);

/// What `pushes` is asked: the zone, the player's cell, the visit, and the boulder's key and cell.
type PushesAsked = (i64, Cell, Option<(i64, i64)>, Key, Cell);

impl Guide {
    /// `label` and `name_of` say a thing as the navigator does; `tell` says what is said
    /// unasked, as the player walks; `place` what the game calls the place a zone is in.
    /// Python's `clock` defaults to `time.monotonic`, `routes` to True, `slack` to 0 and
    /// `played` to False.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        field: Rc<dyn FieldSource>,
        label: Label,
        name_of: NameOf,
        tell: Tell,
        log: Log,
        wording: Navigation,
        clock: Clock,
        routes: bool,
        slack: i64,
        moves: Option<IndexMap<i64, String>>,
        bike: Option<String>,
        acro: Option<String>,
        place: Option<Place>,
        played: bool,
    ) -> Self {
        let mut own: IndexMap<i64, String> = OWN_MOVE_WORDS
            .iter()
            .map(|&(clear, word)| (clear, word.to_string()))
            .collect();
        own.extend(moves.unwrap_or_default());
        Guide {
            played,
            threaded: played && wording.search_in_background,
            search: None,
            jobs: RefCell::new(IndexMap::new()),
            #[cfg(test)]
            instead_of_to: None,
            field,
            place: place.unwrap_or_else(|| Arc::new(|_zone| Ok(None))),
            label,
            name_of,
            tell,
            log,
            wording,
            clock,
            words: StepWords {
                moves: own.clone(),
                bike: match bike {
                    Some(bike) if !bike.is_empty() => bike,
                    _ => OWN_SLOPE_WORD.to_string(),
                },
                acro: match &acro {
                    Some(acro) if !acro.is_empty() => acro.clone(),
                    _ => OWN_HOP_WORD.to_string(),
                },
                rail: match acro {
                    Some(acro) if !acro.is_empty() => acro,
                    _ => OWN_RAIL_WORD.to_string(),
                },
            },
            moves: own,
            routes,
            slack,
            guidance: None,
            drift: Vec::new(),
            reached: RefCell::new(None),
            after: None,
            after_next: 0.0,
            ground: None,
        }
    }

    /// Find the way as `to` does; where P searches on a thread of its own (a player's run
    /// under `[pa3ds.navigation] search_in_background`), on that thread, giving up any search
    /// still running there. Keys, dialogue and menus are answered however long it takes, and
    /// what it says is said, and its way followed, by the first poll after it finishes
    /// (`searched`). `waited` where a key waits on it, with the working sound: a way found
    /// again as the player walked off it sounded each time in Hau'oli City, so it, the DexNav's
    /// find and the way on past the belts' switch are looked for unheard.
    ///
    /// On the main loop, in a player's run, no key is answered until the search ends, so it
    /// gives itself up after `SEARCH_LIMIT` as the thread's is given up, saying the same, and
    /// leaves no way to follow.
    ///
    /// Python's `heading`, `hm`, `held`, `named`, `asked`, `push` and `waited` default to "",
    /// False, None, False, True, None and False.
    #[allow(clippy::too_many_arguments)]
    pub fn seek(
        &mut self,
        r#where: &Field,
        item: &Interactable,
        say: Rc<dyn Fn(&str)>,
        heading: &str,
        hm: bool,
        held: Option<Rc<RefCell<Guidance>>>,
        named: bool,
        asked: bool,
        push: Option<&str>,
        waited: bool,
    ) -> Result<()> {
        if !self.threaded {
            if self.played {
                pathfind::stopping(Some(Arc::new(pathfind::Deadline {
                    clock: self.clock.clone(),
                    at: (self.clock)() + SEARCH_LIMIT,
                })));
            }
            // Python's `finally`: the main loop's searches are given up by nothing after.
            struct Unstop;
            impl Drop for Unstop {
                fn drop(&mut self) {
                    pathfind::stopping(None);
                }
            }
            let _unstop = Unstop;
            return match self.to(r#where, item, &*say, heading, hm, held, named, asked, push) {
                Err(error) if error.is(Kind::StoppedError) => {
                    say(&own("p-too-long", &[]));
                    Ok(())
                }
                found => found,
            };
        }
        self.stop();
        let worker = self.worker(r#where)?;
        let search = Search {
            say,
            visit: self.field.visit(),
            since: (self.clock)(),
            job: Job::new(Box::new(())),
            waited,
        };
        let (r#where, item, heading) = (r#where.clone(), item.clone(), heading.to_string());
        let held = held.map(|held| held.borrow().clone());
        let push = push.map(str::to_string);
        #[cfg(test)]
        let instead = self.instead_of_to.clone();
        let started = search.job.start(move || {
            #[cfg(test)]
            if let Some(instead) = instead {
                instead();
                return Ok(Searched {
                    guidance: None,
                    after: None,
                    said: Vec::new(),
                });
            }
            let mut worker = worker.guide()?;
            let said: RefCell<Vec<String>> = RefCell::new(Vec::new());
            worker.to(
                &r#where,
                &item,
                &|text| said.borrow_mut().push(text.to_string()),
                &heading,
                hm,
                held.map(|held| Rc::new(RefCell::new(held))),
                named,
                asked,
                push.as_deref(),
            )?;
            Ok(Searched {
                guidance: worker.guidance.map(|guidance| {
                    Rc::try_unwrap(guidance)
                        .map(RefCell::into_inner)
                        .unwrap_or_else(|shared| shared.borrow().clone())
                }),
                after: worker.after,
                said: said.into_inner(),
            })
        });
        self.search = Some(search);
        started
    }

    /// A copy of this guide to work on P's thread, the ground of `where` read here, on the
    /// main loop, with every event work the camera's regions there may ask for. What the thread
    /// still reads, the place a leg goes into and an exit's, waits for the poll's phase to end
    /// (`memory.PageCache`).
    fn worker(&self, r#where: &Field) -> Result<Worker> {
        let ground = self.field.ground(r#where)?;
        if let Some(lean_read) = &r#where.lean_read {
            (lean_read.0)()?;
        }
        Ok(Worker {
            played: self.played,
            visit: self.field.visit(),
            place: self.place.clone(),
            label: self.label.clone(),
            name_of: self.name_of.clone(),
            wording: self.wording.clone(),
            clock: self.clock.clone(),
            moves: self.moves.clone(),
            words: self.words.clone(),
            routes: self.routes,
            slack: self.slack,
            guidance: self
                .guidance
                .as_ref()
                .map(|guidance| guidance.borrow().clone()),
            ground,
            in_place: InPlace::here(),
            compass: Compass::here(),
        })
    }

    /// `work`'s answer for `asked`, worked out by a guide over the ground of `where`: this
    /// one, at once, where P searches inline; and otherwise a copy on P's thread
    /// (`_worker`), `NotReadyError` raised until it has finished, the key that asked held and
    /// pressed again each poll. One job of a `kind` at a time: asked anything else, the one
    /// running is given up.
    fn later<A: PartialEq + 'static, T: Send + 'static>(
        &self,
        kind: &'static str,
        asked: A,
        r#where: &Field,
        work: impl FnOnce(&Guide, &Field) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        if !self.threaded {
            return work(self, r#where);
        }
        {
            let mut jobs = self.jobs.borrow_mut();
            if let Some(job) = jobs.get(kind)
                && job.asked.downcast_ref::<A>() == Some(&asked)
            {
                if !job.done.is_set() {
                    return Err(not_ready());
                }
                let job = jobs.shift_remove(kind).expect("just found");
                let value = job.taken()?;
                return Ok(*value
                    .downcast::<T>()
                    .expect("a kind's work answers one type"));
            }
            if let Some(job) = jobs.get(kind) {
                job.stop.set();
            }
        }
        let worker = self.worker(r#where)?;
        let job = Job::new(Box::new(asked));
        let r#where = r#where.clone();
        let started = job.start(move || {
            let worker = worker.guide()?;
            work(&worker, &r#where).map(|value| Box::new(value) as Box<dyn Any + Send>)
        });
        self.jobs.borrow_mut().insert(kind, job);
        started?;
        Err(not_ready())
    }

    /// Whether a search runs on P's thread (`seek`).
    pub fn searching(&self) -> bool {
        self.search.is_some()
    }

    /// Take up the search on P's thread once it has finished: what it found said, and its way
    /// followed, unless the player has warped off the map it was found on; or give it up once it
    /// has run `SEARCH_LIMIT` seconds, saying so. Whether one a key waits on is still running.
    /// Every poll; with none, nothing is read and the clock is not asked.
    pub fn searched(&mut self) -> Result<bool> {
        let Some(search) = &self.search else {
            return Ok(false);
        };
        if !search.job.done.is_set() {
            if (self.clock)() - search.since < SEARCH_LIMIT {
                return Ok(search.waited);
            }
            let say = search.say.clone();
            self.stop();
            say(&own("p-too-long", &[]));
            return Ok(false);
        }
        let search = self.search.take().expect("just found");
        let found = search.job.taken()?;
        if self.field.visit() != search.visit {
            (self.log)("path: a warp as P searched, its way is left");
            return Ok(false);
        }
        self.guidance = found
            .guidance
            .map(|guidance| Rc::new(RefCell::new(guidance)));
        self.after = found.after;
        for text in &found.said {
            (search.say)(text);
        }
        Ok(false)
    }

    /// What P and Shift and P say of the way to each thing listed in `where`, from where the
    /// player stands, as `to` would: the ground read once for them all, and the way being
    /// walked, if any, left as it was (ADR-0041's census). Python yields each thing with what is
    /// said of it; here each is handed to `each` as it is found.
    pub fn ways(
        &mut self,
        r#where: &Field,
        each: &mut dyn FnMut(&Interactable, String, String) -> Result<()>,
    ) -> Result<()> {
        let kept = (self.guidance.take(), self.after.take());
        let found = self.census(r#where, each);
        (self.guidance, self.after) = kept;
        self.ground = None;
        found
    }

    /// The ways a big boulder can be pushed that the player can get to the side of, without
    /// going through it: from the east side of a boulder filling a path, "moveable west", though
    /// it would move east too for someone west of it (or_boulder_pathfinding_glitch). Every way
    /// it moves where they can get to no side of it, or no way can be found here. Worked out on
    /// P's thread in a player's run (`later`).
    pub fn pushes(
        &self,
        r#where: &Field,
        item: &Interactable,
    ) -> Result<Vec<(&'static str, bool)>> {
        let ways = item.pushes.clone().unwrap_or_default();
        if ways.is_empty() || !self.routes || r#where.on_rail || r#where.steer.is_some() {
            return Ok(ways);
        }
        let asked: PushesAsked = (
            r#where.zone,
            r#where.cell,
            self.field.visit(),
            item.key(),
            item.cell,
        );
        let item = item.clone();
        self.later("pushes", asked, r#where, move |guide, r#where| {
            guide.pushes_of(r#where, &item, ways)
        })
    }

    /// `_pushes`: `pushes`' answer, worked out.
    fn pushes_of(
        &self,
        r#where: &Field,
        item: &Interactable,
        ways: Vec<(&'static str, bool)>,
    ) -> Result<Vec<(&'static str, bool)>> {
        let ground = round_it(self.ground(r#where, true)?, item);
        let sides = aimed(
            ground.goals(item)?,
            &ways.iter().map(|&(way, _)| way).collect(),
        );
        let cells: Vec<Cell> = sides.keys().copied().collect();
        let reached = ground.reached(r#where.cell, &cells)?;
        let mut open_ways: HashSet<Option<&'static str>> = HashSet::new();
        for (&cell, &way) in &sides {
            for &floor in reached.get(&cell).into_iter().flatten() {
                if ground.ends_at(item, cell, floor)? {
                    open_ways.insert(way);
                    break;
                }
            }
        }
        let open: Vec<(&'static str, bool)> = ways
            .iter()
            .copied()
            .filter(|push| open_ways.contains(&Some(push.0)))
            .collect();
        Ok(if open.is_empty() { ways } else { open })
    }

    /// `ways`' walk over the things listed, inside its `try`.
    fn census(
        &mut self,
        r#where: &Field,
        each: &mut dyn FnMut(&Interactable, String, String) -> Result<()>,
    ) -> Result<()> {
        self.ground = Some(self.field.ground(r#where)?);
        for item in &r#where.interactables {
            let mut said: [String; 2] = Default::default();
            for (hm, words) in [false, true].into_iter().zip(said.iter_mut()) {
                let heard: RefCell<Vec<String>> = RefCell::new(Vec::new());
                self.to(
                    r#where,
                    item,
                    &|text: &str| heard.borrow_mut().push(text.to_string()),
                    "",
                    hm,
                    None,
                    false,
                    true,
                    None,
                )?;
                *words = heard.into_inner().join(" ");
            }
            let [on_foot, with_hms] = said;
            each(item, on_foot, with_hms)?;
        }
        Ok(())
    }

    /// The keys of the things listed in `where` that Shift and P finds a way to, ending at
    /// them and not short of them: every one where no way is found on this ground (the rails',
    /// the sky); on Sun's, whose search is its own, every one a way has an open cell to end on
    /// (`_reachable`). Judged as Shift and P judges its own way, with the same pieces: the
    /// same ground, the same cells at each thing, a side a big boulder is
    /// pushed from (`_aims`), the same moves from floor to floor (`Ground.reached`, one walk out
    /// to every thing at once where Shift and P searches for one), the same end at it
    /// (`Ground.ends_at`), and over thin ice Shift and P's own way (`_way`). Only the rotating
    /// doors are not followed, so what lies past them is kept (`Ground.reached`).
    ///
    /// In Team Magma's Hideout the list held every teleporter of the place,
    /// most of them in rooms the player was not in. Walked a cell at a time, any floor of it,
    /// Victory Road's stacked 1F kept all 13 things listed, 8 of them short of Shift and P's
    /// reach (movie47, spike 215).
    ///
    /// Judged again once the player has moved a cell, and in a player's run on P's thread
    /// (`later`); kept while they stand there, though people walk about, and anything listed
    /// since shown.
    pub fn reachable(&self, r#where: &Field) -> Result<HashSet<Key>> {
        let everything: HashSet<Key> = r#where
            .interactables
            .iter()
            .map(|item| item.key())
            .collect();
        if !self.routes || r#where.on_rail || r#where.steer.is_some() {
            return Ok(everything);
        }
        let asked: Asked = (r#where.zone, r#where.cell, self.field.visit());
        let known = matches!(&*self.reached.borrow(), Some((last, _, _)) if *last == asked);
        if !known {
            let all = everything.clone();
            let (judged, out) =
                self.later("reachable", asked, r#where, move |guide, r#where| {
                    Ok((all, guide.reachable_of(r#where)?))
                })?;
            *self.reached.borrow_mut() = Some((asked, judged, out));
        }
        let reached = self.reached.borrow();
        let (_asked, judged, out) = reached.as_ref().expect("just judged");
        Ok(out
            .iter()
            .chain(everything.iter().filter(|key| !judged.contains(*key)))
            .cloned()
            .collect())
    }

    /// `_reachable`: `reachable`'s answer, worked out.
    fn reachable_of(&self, r#where: &Field) -> Result<HashSet<Key>> {
        let mut out: HashSet<Key> = HashSet::new();
        let ground = self.ground(r#where, true)?;
        let mut goals: Vec<(&Interactable, IndexMap<Cell, Option<&'static str>>)> = Vec::new();
        for item in &r#where.interactables {
            goals.push((item, aims(&ground, item, None)?));
        }
        if ground.search.is_some() {
            // Sun's ways are its own walk's (`Ground.search`), which goes through the corner of
            // two cells and down corridors the cells close, where theirs, side to side, does not:
            // beside Rising Star Leilani on Route 12, P found ways to Punk Girl Yoko and Punk Guy
            // Lane that the cells' walk never reached, and Ctrl and P left them out (the save
            // mudsdale_gallop_pathfinding_glitch). The ground has closed every pocket nothing
            // joins to the player's (`AreaWalls.chunks`), so whatever has a cell open for a way
            // to end on is kept, and only what is surely out of reach is left out.
            return Ok(goals
                .iter()
                .filter(|(_item, cells)| !cells.is_empty())
                .map(|(item, _cells)| item.key())
                .collect());
        }
        // ponytail: a walk over the whole matrix each time the player has moved a cell, 0.9 s on
        // one of 8 by 8 chunks and tens of milliseconds in a cave.
        let cells: Vec<Cell> = goals
            .iter()
            .flat_map(|(_, cells)| cells.keys().copied())
            .collect();
        let reached = ground.reached(r#where.cell, &cells)?;
        for (item, cells) in &goals {
            let mut any = false;
            'cells: for &cell in cells.keys() {
                for &floor in reached.get(&cell).into_iter().flatten() {
                    if ground.ends_at(item, cell, floor)? {
                        any = true;
                        break 'cells;
                    }
                }
            }
            if any {
                out.insert(item.key());
            }
        }
        let switch = r#where.interactables.iter().find(|one| {
            ground
                .switch
                .is_some_and(|switch| one.cells().contains(&switch))
        });
        let spot = match switch {
            Some(switch) if out.contains(&switch.key()) => aims(&ground, switch, None)?
                .into_keys()
                .find(|cell| reached.contains_key(cell)),
            _ => None,
        };
        if let Some(spot) = spot
            && !ground.switched.is_empty()
        {
            // What a way reaches past the belts' switch, pressed, is reached too (`to`).
            let turned = ground.turned();
            let past = turned.reached(spot, &cells)?;
            for (item, cells) in &goals {
                let mut any = false;
                'past: for &cell in cells.keys() {
                    for &floor in past.get(&cell).into_iter().flatten() {
                        if turned.ends_at(item, cell, floor)? {
                            any = true;
                            break 'past;
                        }
                    }
                }
                if any {
                    out.insert(item.key());
                }
            }
        }
        if !ground.ice.is_empty() {
            // A way over thin ice steps on every tile once, which no walk out follows.
            let mut over: HashSet<Key> = HashSet::new();
            for item in &r#where.interactables {
                if !out.contains(&item.key())
                    && let Some(way) = self.way(r#where, item, true, "", None)?
                    && !way.short
                {
                    over.insert(item.key());
                }
            }
            out.extend(over);
        }
        Ok(out)
    }

    /// The belts' switch, where the way to `item` falls short and goes there past it: listed
    /// in `where`, reached on this ground, and from beside it a way reaching `item` with the
    /// belts as it turns them (`Ground.turned`). In the Poké Ball Factory a Team Flare Grunt
    /// stands on the walkway to the northeast room, and the way there goes by the switch, down to
    /// the belt it turns, and up the stairs past the room it sets the player down in (spike
    /// 259).
    fn switch_first(
        &self,
        r#where: &Field,
        item: &Interactable,
        ground: &Ground,
        heading: &str,
    ) -> Result<Option<Interactable>> {
        let Some(at) = ground.switch else {
            return Ok(None);
        };
        if ground.switched.is_empty() {
            return Ok(None);
        }
        let Some(switch) = r#where
            .interactables
            .iter()
            .find(|one| one.cells().contains(&at))
        else {
            return Ok(None);
        };
        if switch.key() == item.key() {
            return Ok(None);
        }
        let to_switch = aims(ground, switch, None)?;
        let there = ground.find(r#where.cell, &to_switch, heading, Some(switch), false, None)?;
        if there.is_none() || !reached(ground, switch, &to_switch, &there)? {
            return Ok(None);
        }
        let end = there
            .as_ref()
            .and_then(|there| there.last())
            .ok_or_else(|| Error::index("tuple index out of range"))?
            .cell;
        let turned = ground.turned();
        let goals = aims(&turned, item, None)?;
        let on = turned.find(end, &goals, "", Some(item), false, None)?;
        Ok(if reached(&turned, item, &goals, &on)? {
            Some(switch.clone())
        } else {
            None
        })
    }

    /// Walk no way, wait at no switch, and give up a search on P's thread.
    pub fn stop(&mut self) {
        self.guidance = None;
        self.after = None;
        if let Some(search) = self.search.take() {
            search.job.stop.set();
        }
    }

    /// Whether a way waits at the belts' switch for it to be pressed (`_pressed`).
    pub fn waiting(&self) -> bool {
        self.after.is_some()
    }

    /// Where a way waits at the belts' switch, the way on to the thing once it is pressed:
    /// looked at every `AFTER_EVERY` seconds, and left on a warp.
    fn pressed(&mut self, r#where: &Field) -> Result<()> {
        let Some(after) = self.after.clone() else {
            return Ok(());
        };
        if (self.clock)() < self.after_next {
            return Ok(());
        }
        self.after_next = (self.clock)() + AFTER_EVERY;
        if self.field.visit() != after.visit {
            self.after = None;
            return Ok(());
        }
        if self.ground(r#where, after.hm)?.conveyors != after.belts {
            return Ok(());
        }
        self.after = None;
        let listed = self.field.interactables(r#where)?;
        let item = listed
            .interactables
            .iter()
            .find(|one| one.key() == after.key)
            .cloned();
        if let Some(item) = item {
            let tell = self.tell.clone();
            self.seek(
                &listed, &item, tell, "", after.hm, None, false, true, None, false,
            )?;
        }
        Ok(())
    }

    /// The way from where the player stands to `item`, as `to` says it and `reachable`
    /// judges it, or None off the rails the game has loaded: to its cells, a side a big boulder
    /// is pushed from (`_aims`), and where it falls short, over a room of thin ice instead,
    /// which clears it (`_over_ice`).
    ///
    /// Python's `heading` and `push` default to "" and None.
    fn way(
        &self,
        r#where: &Field,
        item: &Interactable,
        hm: bool,
        heading: &str,
        push: Option<&str>,
    ) -> Result<Option<Way>> {
        let mut ground = round_it(self.ground(r#where, hm)?, item);
        if r#where.on_rail && ground.corridor.is_none() {
            return Ok(None);
        }
        let mut goals = aims(&ground, item, push)?;
        let ranged = ground.ranged(item);
        if let Some(&way) = ranged.get(&r#where.cell) {
            // Where the game's own range for talking to them reaches, the player is there: at a
            // Pokémon Center's counter, in the nurse's range, P said "1 south" to the cell
            // straight before her (us_pokemon_center_pathfinding_glitch, us_cafe).
            goals.insert(r#where.cell, way);
        }
        let mut path = ground.find(r#where.cell, &goals, heading, Some(item), true, None)?;
        let mut short = !reached(&ground, item, &goals, &path)?;
        if short && !ranged.is_empty() {
            // Walled in, they are talked to from where the game's own range for it reaches.
            let over = ground.find(r#where.cell, &ranged, heading, Some(item), true, None)?;
            if reached(&ground, item, &ranged, &over)? {
                (goals, path, short) = (ranged, over, false);
            }
        }
        // Come through a warp, the player stands in its own cells, which are walked round: Sun's
        // are cells deep, and from Iki Town's houses no first step was left. A warp fires walked
        // into, not walked out of, so its cells are crossed on the way out. A door of Sun's is
        // no longer one of them: it is one cell, pressed A at (`Interactable.pressed_from`).
        let doorway: HashSet<Cell> = r#where
            .interactables
            .iter()
            .filter(|thing| thing.place_kind() == Some(field::WARP_SOURCE))
            .map(|thing| thing.cells())
            .filter(|cells| cells.contains(&r#where.cell))
            .flatten()
            .collect();
        // A scene spot is walked round, unless the only way crosses one: Sun's Iki Town has one
        // over the whole stair up to Mahalo Trail, and P led into a dead end. Where one is
        // crossed, it is stood on too: at the festival every cell beside Hau was his, left no
        // cell to talk to him from, and P said "no path to Pokémon Trainer Hau"
        // (sun_iki_town_festival).
        let spots: HashSet<Cell> = r#where
            .interactables
            .iter()
            .filter(|thing| thing.place_kind() == Some(field::TRIGGER_SOURCE))
            .flat_map(|thing| thing.cells())
            .collect();
        let both: HashSet<Cell> = doorway.union(&spots).copied().collect();
        // Each search after a way falls short is the whole ground over again where nothing
        // reaches the thing: on Sun's Route 1 five of them took 10 s to say "then can't
        // continue". Where the widest finds nothing, none of the others is made.
        let nowhere = short && self.nowhere(r#where, item, &ground, heading, push, &both)?;
        // Where the way never left the doorway, the nearest approach is looked for over its cells
        // whether or not anything gets there: from the path into Hau'oli City's Beachfront, P to
        // the shut mall said "no path", and from a step further on it led to the shutter.
        let mut stuck = short
            && path
                .as_ref()
                .is_none_or(|path| doorway.contains(&path[path.len() - 1].cell));
        for crossed in [&doorway, &both] {
            if !short
                || (nowhere && !stuck)
                || !ground.stepped.iter().any(|cell| crossed.contains(cell))
            {
                continue;
            }
            let freer = Ground {
                stepped: ground
                    .stepped
                    .iter()
                    .copied()
                    .filter(|cell| !crossed.contains(cell))
                    .collect(),
                ..ground.clone()
            };
            let aims = aims(&freer, item, push)?;
            let over = freer.find(r#where.cell, &aims, heading, Some(item), true, None)?;
            if reached(&freer, item, &aims, &over)? {
                (ground, goals, path, short) = (freer, aims, over, false);
            } else if stuck && over.is_some() {
                (ground, goals, path, stuck) = (freer, aims, over, false);
            }
        }
        let over = if short {
            over_ice(r#where, &ground, &path, heading)?
        } else {
            None
        };
        let ice = over.is_some();
        if let Some(over) = over {
            path = Some(over);
            short = false;
        }
        Ok(Some(Way {
            ground,
            goals,
            path,
            short,
            ice,
            nowhere: nowhere && short,
        }))
    }

    /// Whether no way reaches `item` on the widest ground P ever searches: with every move,
    /// nobody listed standing anywhere (`_through`) and the `crossed` cells, doorways and scene
    /// spots, walked over. Every search `to` makes where a way falls short is on a ground no
    /// wider, so where this finds nothing they would find nothing either.
    fn nowhere(
        &self,
        r#where: &Field,
        item: &Interactable,
        ground: &Ground,
        heading: &str,
        push: Option<&str>,
        crossed: &HashSet<Cell>,
    ) -> Result<bool> {
        let widest = if ground.hm {
            ground.clone()
        } else {
            round_it(self.ground(r#where, true)?, item)
        };
        let widest = Ground {
            stepped: widest
                .stepped
                .iter()
                .copied()
                .filter(|cell| !crossed.contains(cell))
                .collect(),
            ..widest
        };
        let through = Guide::through(r#where, item, &widest, heading, &sides(item, push), false)?;
        Ok(through.is_none())
    }

    /// Find the way from where the player stands to `item`, say it, and follow the player
    /// along it; or say why there is nothing to follow. `hm` finds it over water too.
    ///
    /// Where nothing leads there, the way goes as near as the player can get, said with ", then
    /// can't continue", and "no path" only where nowhere is nearer than where they stand.
    ///
    /// `heading` is the way a player who has left the path was walking. A new path that starts
    /// that way is taken quietly, and its next turn said when they reach it: a player who took
    /// a way of their own as short as ours heard the whole way again at every step, north
    /// first where ours went east first (poke_center_pc.ctm, 2026-09-24).
    ///
    /// `held` is the way being walked when P is pressed again. Where no new way is found and the
    /// player is on that one to the same thing, it is kept and what is left of it said: P again
    /// halfway up Route 110 said "no path to path" and left nothing to follow, while the way
    /// being walked still went on (omega_ruby_movil.ctm, spike 142).
    ///
    /// `named` says what the way leads to before it, for a way nobody asked for (`found`), and
    /// `asked` is whether a key asked for it (`_Guidance.asked`).
    ///
    /// A big boulder is gone to on a side it is pushed from, the way `push` says where it can be
    /// pushed so and the nearest otherwise, and the way is said with the push: "to push east:
    /// 3 west, 2 north".
    ///
    #[allow(clippy::too_many_arguments)]
    pub fn to(
        &mut self,
        r#where: &Field,
        item: &Interactable,
        say: &dyn Fn(&str),
        heading: &str,
        hm: bool,
        held: Option<Rc<RefCell<Guidance>>>,
        named: bool,
        asked: bool,
        push: Option<&str>,
    ) -> Result<()> {
        // Round a tower the compass way walked changes all along, and the key held does not.
        let walked_on = self
            .guidance
            .take()
            .filter(|_| r#where.circling.is_some() && !heading.is_empty());
        self.after = None;
        let name = (self.name_of)(item, r#where.zone)?;
        if !self.routes {
            let text = format!(
                "{}, {}, {}",
                (self.label)(item, r#where.zone)?,
                item.bearing(r#where.cell, r#where.heading)?,
                own("p-no-route-in-game", &[])
            );
            say(&text);
            return Ok(());
        }
        let Some(way) = self.way(r#where, item, hm, heading, push)? else {
            // Off the rails the game has loaded, the walls are not known, and the chunks there
            // mark every cell a wall: a way found on them would be nonsense.
            let text = format!(
                "{name}, {}, {}",
                item.bearing(r#where.cell, r#where.heading)?,
                own("p-no-route-on-streets", &[])
            );
            say(&text);
            return Ok(());
        };
        let Way {
            ground,
            goals,
            mut path,
            short,
            ice,
            nowhere,
        } = way;
        let sides = sides(item, push);
        if short {
            let at = match &held {
                Some(held) if held.borrow().key == item.key() && held.borrow().hm == hm => {
                    held.borrow().at(
                        r#where.cell,
                        ground.floor(r#where.cell, r#where.height)?,
                        &None,
                    )?
                }
                _ => None,
            };
            if let Some(held) = &held
                && let Some(at) = at
                && at < held.borrow().path.len() as i64 - 1
            {
                self.guidance = Some(held.clone());
                let mut text = left(&held.borrow(), at, r#where)?;
                if held.borrow().short {
                    text += &format!(
                        ", {}{}",
                        own("p-then-cant-continue", &[]),
                        held.borrow().blocker
                    );
                }
                say(&text);
                return Ok(());
            }
        }
        if short && let Some(switch) = self.switch_first(r#where, item, &ground, heading)? {
            let label = (self.label)(&switch, r#where.zone)?;
            if aims(&ground, &switch, None)?.contains_key(&r#where.cell) {
                // Beside it already: where it is, not its name twice.
                say(&own(
                    "p-switch-first",
                    &[
                        ("thing", &label),
                        ("way", &switch.bearing(r#where.cell, r#where.heading)?),
                    ],
                ));
            } else {
                self.to(
                    r#where,
                    &switch,
                    &|text| say(&own("p-switch-first", &[("thing", &label), ("way", &text)])),
                    heading,
                    hm,
                    None,
                    false,
                    asked,
                    None,
                )?;
            }
            self.after = Some(After {
                key: item.key(),
                belts: ground.switched.clone(),
                hm,
                visit: self.field.visit(),
            });
            return Ok(());
        }
        let mut blocker = String::new();
        let past = if short && !nowhere {
            self.up_to(r#where, item, &ground, heading, &sides)?
        } else {
            None
        };
        let in_the_way = past.as_ref().and_then(|past| past.2.as_ref());
        if in_the_way.is_some_and(|stood| stood.pushes.is_some())
            && let Some(pushed) = self.needs(r#where, item, &ground, heading, &sides)?
        {
            // A big boulder Shift and P pushes out of the way needs the move, as a bush does.
            let (_goals, way, why) = pushed;
            path = Some(way);
            blocker = format!(", {why}");
        } else if let Some(past) = past {
            // Python also rebinds `goals` here, and reads it again only where not short.
            let (_goals, way, stood) = past;
            path = Some(way);
            blocker = match stood {
                None => String::new(),
                Some(stood) => {
                    let thing = (self.label)(&stood, r#where.zone)?;
                    format!(", {}", own("p-in-the-way", &[("thing", &thing)]))
                }
            };
        } else if short && let Some(again) = dive_again(r#where.cell, &ground, &goals, heading)? {
            let (way, text) = again;
            path = Some(way);
            blocker = text;
        } else if short
            && !nowhere
            && let Some(needed) = self.needs(r#where, item, &ground, heading, &sides)?
        {
            // Python also rebinds `goals` here, and reads it again only where not short.
            let (_goals, way, why) = needed;
            path = Some(way);
            blocker = format!(", {why}");
        }
        let path = match path {
            Some(path) if !(short && path.len() == 1) => path,
            _ => {
                say(&(own("p-no-path-to", &[("thing", &name)]) + &blocker));
                return Ok(());
            }
        };
        let pushing = if short || sides.is_empty() {
            None
        } else {
            path.last()
                .and_then(|end| goals.get(&end.cell).copied().flatten())
        };
        let to_push = match pushing {
            None => String::new(),
            Some(pushing) => own("p-to-push", &[("way", &pathfind::way(pushing))]) + " ",
        };
        if path.len() == 1 {
            // Before an exit A takes the player through already, the way's last words still:
            // without them a step from a door said less than three steps from it did. Where the
            // search says the way to face, that: Sun's door is opened from anywhere before it.
            let bearing = match ground.faced(&path) {
                None => item.bearing(r#where.cell, r#where.heading)?,
                Some(toward) => pathfind::way(toward),
            };
            let mut text = format!("{to_push}{name}, {bearing}");
            if !item.pressed_from.is_empty() {
                text += &format!(", {}", own("p-then-interact", &[]));
            }
            say(&text);
            return Ok(());
        }
        // A player already surfing needs no telling that the water is crossed with Surf, nor one
        // on Mudsdale that rough ground is crossed with Mudsdale Gallop.
        let surfing = ground.water(r#where.cell, None)?;
        let galloping = ground.galloping || ground.rough.contains(&r#where.cell);
        let (cells, walked) = (pathfind::cells(&path), ground.walked(&path)?);
        // A way that breaks a rock in the water rides Sharpedo across all of its water, as the
        // jet crosses water as Lapras does: not Lapras Paddle up to the rock and after it.
        let afloat = if jets(&ground, &cells) { JET } else { SURF };

        let standing = |cells: &HashSet<Cell>| -> Result<String> {
            // Someone first, a Pokémon to ride, and then anything else: a crossing.
            let there: Vec<&Interactable> = r#where
                .interactables
                .iter()
                .filter(|thing| thing.cells().iter().any(|cell| cells.contains(cell)))
                .collect();
            // Python's stable sort by `not thing.move_model`: the first move model, or else the
            // first of them.
            match there
                .iter()
                .find(|thing| thing.move_model)
                .or(there.first())
            {
                Some(thing) => (self.label)(thing, r#where.zone),
                None => Ok(String::new()),
            }
        };

        let (ramped, ramp_ways) = self::ramped(&ground, &cells, &walked)?;
        let pushed = ground.pushed(&path);
        let worded = |number: i64| -> Result<String> {
            self.moves
                .get(&number)
                .cloned()
                .ok_or_else(|| Error::key(number.to_string()))
        };
        let floor = |i: usize| -> Result<i64> {
            walked
                .get(i)
                .copied()
                .ok_or_else(|| Error::index("list index out of range"))
        };

        let word = |i: usize| -> Result<String> {
            // By the step's place in the way, each cell on the floor it is walked on there: on
            // Route 119 Shift and P's way crossed a bridge's deck and later surfed back under it,
            // and the deck's cell over the river said "Surf 1 east" (or_acro_bike_pathfinding).
            let (cell, step) = (cells[i - 1], cells[i]);
            if let Some(word) = ramped.get(&(cell, step)) {
                return Ok(word.to_string());
            }
            for one in &ground.words {
                // The floor the step is walked from: a belt carries only on its own floor.
                if let Some(said) = one(&ground, cell, step, floor(i - 1)?, &self.words)?
                    && !said.is_empty()
                {
                    return Ok(said);
                }
            }
            if pushed.contains(&(i as i64)) {
                return worded(STRENGTH);
            }
            // Where a boulder stood is floor once the way has pushed it on.
            if let Some(&clear) = ground.cleared.get(&step)
                && clear != STRENGTH
            {
                return worded(clear);
            }
            // The jump over the shore is one move, said with the side it lands on, the next
            // cell: "Surf 30 east, 2 north", not "Surf 30 east, Surf 1 north, 1 north".
            let lands = if ground.shore(step)? && i + 1 < cells.len() {
                i + 1
            } else {
                i
            };
            let wet = ground.water(cells[lands], Some(floor(lands)?))?;
            let ride = if ground.rough.contains(&cells[lands]) {
                (!galloping).then_some(GALLOP)
            } else {
                (!surfing && wet).then_some(afloat)
            };
            match ride {
                None => Ok(String::new()),
                Some(ride) => worded(ride),
            }
        };

        let key = |cell: Cell, step: Cell| ground.key(cell, step);
        let placed = ground.named(&path, &standing)?;
        let placed: IndexMap<i64, String> = (1..cells.len())
            .map(|i| -> Result<(i64, String)> {
                let said = match placed.get(&(i as i64)) {
                    Some(said) => said.clone(),
                    None => word(i)?,
                };
                Ok((i as i64, said))
            })
            .collect::<Result<_>>()?;
        let legs = ground.legs(
            &path,
            ramps(
                pathfind::legs_with(&cells, None, Some(&key), Some(&placed))?,
                &ramp_ways,
            ),
        )?;
        let legs = leaned(legs, &cells, r#where)?;
        let visit = self.field.visit();
        let nudge = nudge(&ground, r#where.place, &cells, 0)?;
        let crossings = crossings(&ground, &cells, &legs, &self.place)?;
        let boulders = ground.standings(&path);
        let path = cells;
        let floors = walked;
        let since = (self.clock)();
        self.guidance = Some(Rc::new(RefCell::new(Guidance {
            key: item.key(),
            name,
            visit,
            path,
            legs: legs.clone(),
            floors,
            cell: r#where.cell,
            leg: 0,
            camera: r#where.bearing,
            seen: r#where.bearing,
            since,
            hm,
            ice,
            short,
            blocker: blocker.clone(),
            asked,
            push: pushing,
            place: r#where.place,
            still: (self.clock)(),
            judged: r#where.place,
            nudge,
            crossings: crossings.clone(),
            boulders,
            waiting: false,
        })));
        let first = legs
            .first()
            .ok_or_else(|| Error::index("list index out of range"))?;
        let anew = match &walked_on {
            None => first.direction != heading,
            Some(walked_on) => {
                let walked_on = walked_on.borrow();
                let on = walked_on
                    .legs
                    .get(walked_on.leg as usize)
                    .ok_or_else(|| Error::index("list index out of range"))?;
                self::key(first) != self::key(on)
            }
        };
        if anew {
            // Short of the thing, the way goes as near as it can, which the player hears the
            // end of: they asked for that over "no path".
            let mut text = if named {
                format!("{}, ", (self.label)(item, r#where.zone)?)
            } else {
                String::new()
            };
            text += &to_push;
            if let Some(nudge) = nudge {
                text += &(own("p-nudge-then", &[("nudge", &nudged(nudge))]) + " ");
            }
            text += &spoken(&legs, r#where, &crossings)?;
            if short {
                text += &format!(", {}{blocker}", own("p-then-cant-continue", &[]));
            }
            // An exit A takes the player through, which walking into does not: the game
            // draws its A over one faced, and the way says so, by no key's name.
            if !item.pressed_from.is_empty() && !short {
                text += &format!(", {}", own("p-then-interact", &[]));
            }
            if ice {
                text += &format!(", {}", own("p-and-ice-cleared", &[]));
            }
            say(&text);
        }
        if !self.wording.turn_by_turn {
            // Said once and not followed: P again says it from wherever the player has got to.
            self.guidance = None;
        }
        Ok(())
    }

    /// Keep up with the player along the path being walked: the next leg as they reach each
    /// turn, the thing itself when they arrive, and a new path when they leave this one. A
    /// teleporter on the way says nothing as they step onto it, and the leg after it once it
    /// has put them where the way goes on, on its floor; one that puts them elsewhere puts them
    /// off the way (ADR-0024). A warp leaves the way, but a teleporter pad's that lands them
    /// where the way goes on (`_landed`). A way waiting at the belts' switch goes on once it is
    /// pressed (`_pressed`).
    pub fn follow(&mut self, r#where: &Field) -> Result<()> {
        let Some(guidance) = self.guidance.clone() else {
            return self.pressed(r#where);
        };
        let visit = self.field.visit();
        let settled = self.settled(r#where, &mut guidance.borrow_mut());
        let seen = guidance.borrow().cell;
        if r#where.cell == seen {
            // The field rebuilt around a player standing still is not a warp: nothing moved.
            guidance.borrow_mut().visit = visit;
            let waiting = guidance.borrow().waiting;
            if waiting && !self.field.held()? {
                guidance.borrow_mut().waiting = false;
                return self.again(r#where, &guidance, "");
            }
            if settled
                && let Some(bearing) = r#where.bearing
                && r#where.circling.is_none()
            {
                self.turned(r#where, &guidance, bearing)?;
            }
            return self.line_up(r#where, &guidance);
        }
        if visit != guidance.borrow().visit {
            if !landed(r#where, &guidance.borrow(), visit) {
                self.guidance = None;
                (self.log)(&format!(
                    "path: a warp, the way to {} is left",
                    guidance.borrow().name
                ));
                return Ok(());
            }
            guidance.borrow_mut().visit = visit;
        }
        let push = {
            let guidance = guidance.borrow();
            (guidance.leg..(guidance.leg + 2).min(guidance.legs.len() as i64))
                .find(|&i| guidance.legs[i as usize].pushed.is_some())
        };
        if let Some(push) = push
            && self.field.held()?
        {
            // Over floor the way may walk later: a leg to come was said there, and the thing itself
            // as if reached. A tile catches the player at its rim, before the way's cell on it.
            let (caught, text) = {
                let guidance = guidance.borrow();
                let at = if push != 0 {
                    guidance.legs[push as usize - 1].end
                } else {
                    0
                };
                (
                    guidance.path[at as usize],
                    guidance.legs[push as usize].to_string(),
                )
            };
            let off = (caught.0 - r#where.cell.0)
                .abs()
                .max((caught.1 - r#where.cell.1).abs());
            if push != guidance.borrow().leg && off <= 1 {
                guidance.borrow_mut().leg = push;
                (self.tell)(&text);
            }
            return Ok(());
        }
        let was = std::mem::replace(&mut guidance.borrow_mut().cell, r#where.cell);
        {
            let mut guidance = guidance.borrow_mut();
            guidance.place = r#where.place;
            guidance.still = (self.clock)();
            guidance.nudge = None;
        }
        let hm = guidance.borrow().hm;
        // The player's poll lists nothing, and where the big boulders stand is asked of the list.
        let ground = if guidance.borrow().boulders.is_empty() {
            self.ground(r#where, hm)?
        } else {
            self.ground(&self.field.interactables(r#where)?, hm)?
        };
        if !ground.vines.vines.is_empty() && !ground.open_at(r#where.cell, r#where.height)? {
            // On a vine or in the air on its ride, nothing is said until it lands the player on
            // floor, and the way goes on from there, found again where it is not the way's.
            return Ok(());
        }
        // A teleport puts the player further than any step or jump, walking no way at all.
        let jumped = (r#where.cell.0 - was.0).abs() + (r#where.cell.1 - was.1).abs() > 2;
        let heading = if jumped {
            ""
        } else {
            pathfind::towards(was, r#where.cell)
        };
        let placed = guidance.borrow().placed(&ground.boulders);
        let floor = ground.floor(r#where.cell, r#where.height)?;
        let mut at = guidance.borrow().at(r#where.cell, floor, &placed)?;
        // A step along a diagonal street lands up to a cell off the diagonal the way was laid on
        // the grid by (the tape of x_route-6-2.ctm, 2026-10-20).
        let slack = if self.slack != 0 {
            self.slack
        } else {
            i64::from(
                guidance
                    .borrow()
                    .path
                    .windows(2)
                    .any(|pair| pair[0].0 != pair[1].0 && pair[0].1 != pair[1].1),
            )
        };
        if at.is_none() && slack != 0 {
            at = near(&guidance.borrow().path, r#where.cell, slack, &placed);
        }
        let Some(at) = at else {
            return self.again(r#where, &guidance, heading);
        };
        let last = guidance.borrow().path.len() as i64 - 1;
        // A ride stops as near a thing as its body gets, short of the cell a walker stands in.
        // ponytail: so a rider that near the end of a way whose last cells are walked has
        // arrived too; ask the search which cells are ridden if a walk that short is missed.
        let near_end = ground.stands_off != 0
            && guidance.borrow().path[at as usize..].iter().all(|&(x, z)| {
                (x - r#where.cell.0).abs().max((z - r#where.cell.1).abs()) <= ground.stands_off
            });
        if at == last || near_end {
            self.guidance = None;
            let listed = self.field.interactables(r#where)?;
            let item = self.find(&listed, &guidance.borrow());
            if let Some(item) = item {
                let mut text = format!(
                    "{}{}{}, {}",
                    if guidance.borrow().short {
                        format!(
                            "{}{}, ",
                            own("p-cant-continue", &[]),
                            guidance.borrow().blocker
                        )
                    } else {
                        String::new()
                    },
                    if guidance.borrow().ice {
                        format!("{}, ", own("p-ice-cleared", &[]))
                    } else {
                        String::new()
                    },
                    guidance.borrow().name,
                    item.bearing(r#where.cell, r#where.heading)?
                );
                if !item.pressed_from.is_empty() && !guidance.borrow().short {
                    text += &format!(", {}", own("p-then-interact", &[]));
                }
                (self.tell)(&text);
            }
            return Ok(());
        }
        // A chunk loaded since the path was found can show a wall where nothing was known. A
        // ledge on the way is not one, nor the shore or a waterfall: they are jumped. Nor is a
        // hole the way fills.
        let mut all = true;
        let pushes = !guidance.borrow().boulders.is_empty();
        for &cell in py::slice_from(&guidance.borrow().path, at + 1) {
            if !(ground.open(cell)?
                || ground.ledge(cell)?.is_some()
                || ground.over(cell)?
                || (pushes && ground.boulders.holes.contains(&cell)))
            {
                all = false;
                break;
            }
        }
        if !all {
            return self.again(r#where, &guidance, heading);
        }
        let leg = guidance
            .borrow()
            .legs
            .iter()
            .position(|leg| leg.end > at)
            .expect("a leg ends past the cell") as i64;
        if leg != guidance.borrow().leg {
            // A current's or a rail's run of legs was said whole as it began, where it leaves the
            // player.
            let riding = {
                let guidance = guidance.borrow();
                py::slice(&guidance.legs, guidance.leg, leg + 1)
                    .iter()
                    .all(|one| carried(&one.how).is_some())
            };
            let (now, first, rest) = {
                let mut guidance = guidance.borrow_mut();
                guidance.leg = leg;
                // Unread for a moment as a push lets the player go, it is no turn once read again.
                guidance.camera = r#where.bearing.or(guidance.camera);
                let now = guidance.legs[leg as usize].clone();
                let first = self::rest(&guidance.legs, leg as usize, at)?;
                let rest: Vec<Leg> = if carried(&now.how).is_some() {
                    py::slice_from(&guidance.legs, leg + 1).to_vec()
                } else {
                    Vec::new()
                };
                (now, first, rest)
            };
            let mut run = vec![first];
            run.extend(rest.into_iter().take_while(|one| one.how == now.how));
            if !riding && !now.teleported {
                let text = spoken(&run, r#where, &guidance.borrow().crossings)?;
                (self.tell)(&text);
            }
        }
        Ok(())
    }

    /// Say where a current takes the player as it catches them, "ride the current 28 west",
    /// unless the way being guided says it: it says each current on it as it begins. On Route
    /// 132 the player cannot turn on one, and is carried a cell at a time to calm water or onto
    /// a sandbar, wherever they had meant to go (movie43, spike 208). Only a player surfing is
    /// looked at, once a cell.
    pub fn swept(&mut self, r#where: &Field) -> Result<()> {
        if !r#where.surfing {
            self.drift = Vec::new();
        }
        if !r#where.surfing || self.drift.contains(&r#where.cell) {
            return Ok(());
        }
        let drift = self.ground(r#where, false)?.drift(r#where.cell)?;
        self.drift = drift.clone();
        let guidance = self.guidance.clone();
        let off_the_way = match &guidance {
            None => true,
            Some(guidance) => guidance
                .borrow()
                .at(r#where.cell, ANY_FLOOR, &None)?
                .is_none(),
        };
        if drift.len() > 1 && off_the_way {
            let text = own(
                "p-current",
                &[(
                    "bearing",
                    &field::bearing(r#where.cell, drift[drift.len() - 1])?,
                )],
            );
            (self.tell)(&text);
        }
        Ok(())
    }

    /// Within a cell of the way, tell a player who has stopped off the next leg's line, where
    /// a corner would catch them on it, which way to step, "a little west"; and once they come
    /// within `LINED_UP` of it, moving or not, "lined up" (asked for by a player who lined up
    /// by sneaking: a gentle tilt of the circle pad moves them a little at a time).
    fn line_up(&self, r#where: &Field, guidance: &Rc<RefCell<Guidance>>) -> Result<()> {
        let Some(place) = r#where.place else {
            return Ok(());
        };
        let now = (self.clock)();
        if Some(place) != guidance.borrow().place {
            let lined_up = {
                let mut guidance = guidance.borrow_mut();
                guidance.place = Some(place);
                guidance.still = now;
                match guidance.nudge {
                    Some(nudge) if lined(nudge, place, r#where.cell) => {
                        guidance.nudge = None;
                        true
                    }
                    _ => false,
                }
            };
            if lined_up {
                (self.tell)(&own("p-lined-up", &[]));
            }
            return Ok(());
        }
        {
            let mut guidance = guidance.borrow_mut();
            if now - guidance.still < STOPPED || Some(place) == guidance.judged {
                return Ok(());
            }
            guidance.judged = Some(place);
        }
        let Some(at) = guidance.borrow().at(r#where.cell, ANY_FLOOR, &None)? else {
            return Ok(());
        };
        let hm = guidance.borrow().hm;
        let ground = self.ground(r#where, hm)?;
        let nudge = nudge(&ground, Some(place), &guidance.borrow().path, at)?;
        if let Some(nudge) = nudge {
            guidance.borrow_mut().nudge = Some(nudge);
            (self.tell)(&nudged(nudge));
        }
        Ok(())
    }

    /// Where somebody stands in the way on `ground`: the way there as if nobody stood
    /// anywhere, as far as the first who does, with its goals, path and who it is; or None
    /// where nobody is what stops it (`through`).
    fn up_to(
        &self,
        r#where: &Field,
        item: &Interactable,
        ground: &Ground,
        heading: &str,
        sides: &HashSet<&'static str>,
    ) -> Result<Option<Past>> {
        let Some((goals, way, at, stood)) =
            Guide::through(r#where, item, ground, heading, sides, true)?
        else {
            return Ok(None);
        };
        let Some(at) = at else {
            return Ok(None);
        };
        Ok(Some((goals, way[..at].to_vec(), stood)))
    }

    /// The way to `item` on `ground` as if nobody stood anywhere, with its goals, how far
    /// along it the first who does stands, and who it is, None where nobody does; or None
    /// where there is no such way. In Fortree City the invisible
    /// Kecleon stands in the one way to the Gym until the Devon Scope shows it, and the way as
    /// near as the player could get as the crow flies ended behind a wall from the Gym, on a
    /// walkway 7 cells south of its door (spike 160). What stands unlisted stays: Sootopolis
    /// Gym's invisible blockers shut the corridors up to Wallace, and cleared away, the Lass
    /// pacing the lower floor was said to be in the way up to him (spike 167). Whoever can be
    /// walked round is: on Route 7 the way west went through Shauna, standing in the open, on
    /// its way to the Snorlax filling the road, and she was said to be in the way (2026-10-19).
    ///
    /// A big boulder is in the way only where no pushes open one with nobody else standing
    /// anywhere: then the first the way meets is. `pushing` off, only whether a way is there is
    /// looked for, with no pushes and nobody named for shutting it by their body alone. Python's
    /// `pushing` defaults to True, and its `self` is asked nothing.
    pub(crate) fn through(
        r#where: &Field,
        item: &Interactable,
        ground: &Ground,
        heading: &str,
        sides: &HashSet<&'static str>,
        pushing: bool,
    ) -> Result<Option<Through>> {
        let own: HashSet<Cell> = item.cells().into_iter().collect();
        let listed: HashSet<Cell> = r#where
            .interactables
            .iter()
            .filter(|thing| thing.move_model)
            .flat_map(|thing| thing.cells())
            .collect();
        // A boulder a push will not move that way is in the way too (movie46, spike 213), and to
        // a player on foot a rock only a ridden Pokémon smashes (spike 238).
        let no_smashes = HashSet::new();
        let smashes = if ground.riding {
            &no_smashes
        } else {
            &ground.smashed
        };
        // A big boulder is in its own way too, to a side of it nothing else leads round to.
        let its_own = ground.hm && item.pushes.is_some();
        let everyone: HashSet<Cell> = ground
            .standing
            .iter()
            .chain(smashes.iter())
            .filter(|cell| listed.contains(cell) && (its_own || !own.contains(cell)))
            .copied()
            .collect();
        let rocks: HashSet<Cell> = ground.boulders.standing.iter().flatten().copied().collect();
        let people: HashSet<Cell> = everyone.difference(&rocks).copied().collect();
        let walked = Arc::new(ground.boulders.walked_through());
        // Each crowd with the boulders as they are, or walked through: Python's `boulders is
        // walked`.
        let mut tries = Vec::new();
        if pushing && ground.hm && !people.is_empty() && !rocks.is_disjoint(&everyone) {
            tries.push((people, ground.boulders.clone(), false));
        }
        tries.push((everyone, walked, true));
        // `standing` with those of `cells` the ground has standing, after it.
        let with = |standing: &IndexSet<Cell>, cells: &HashSet<Cell>| -> IndexSet<Cell> {
            let mut with = standing.clone();
            with.extend(ground.standing.iter().filter(|cell| cells.contains(*cell)));
            with
        };
        let mut found = None;
        for (crowd, boulders, through) in tries {
            let clear = Ground {
                // `standing - crowd`, in `standing`'s order.
                standing: ground
                    .standing
                    .iter()
                    .filter(|cell| !crowd.contains(*cell))
                    .copied()
                    .collect(),
                shoves: IndexMap::new(),
                smashed: ground.smashed.difference(&crowd).copied().collect(),
                crowd,
                boulders,
                ..ground.clone()
            };
            let still = Ground {
                standing: with(&clear.standing, &own),
                ..clear.clone()
            };
            let goals = aimed(still.goals(item)?, sides);
            let way = clear.find(r#where.cell, &goals, heading, Some(item), false, None)?;
            if let Some(way) = way {
                found = Some((clear, still, goals, way, through));
                break;
            }
        }
        let Some((clear, still, goals, way, through)) = found else {
            return Ok(None);
        };
        let cells = pathfind::cells(&way);
        let (floors, rode) = (clear.walked(&way)?, ride::rode(ground, &cells)?);
        // Not the player's own cell, which the body of someone beside them may close.
        let mut at: Option<usize> = None;
        for (i, &cell) in cells.iter().enumerate().skip(1) {
            if ground.stands(cell, floors[i])?
                || (through && rocks.contains(&cell))
                || !ground.joined(cells[i - 1], cell)?
                || rode[i].is_none()
            {
                at = Some(i);
                break;
            }
        }

        let nearest = |cell: Cell, but: Option<&Interactable>| -> Option<&Interactable> {
            let within = if ground.search.is_none() { 0.0 } else { BODY };
            // Python's `min` with a key, the first of the least.
            let mut nearest: Option<(f64, &Interactable)> = None;
            for thing in &r#where.interactables {
                if !thing.move_model || but.is_some_and(|but| thing.key() == but.key()) {
                    continue;
                }
                let off = off(cell, thing);
                if off <= within && nearest.is_none_or(|(least, _thing)| off < least) {
                    nearest = Some((off, thing));
                }
            }
            nearest.map(|(_off, thing)| thing)
        };

        if at.is_none() && pushing && ground.search.is_some() {
            // A body shuts more than the cell it stands in, and the way keeps to the rest. Not
            // everyone it passes shuts it: whoever does, shuts it standing there alone.
            // ponytail: somebody whose own cell it crosses is taken to shut it, above, with no
            // search: ask after them too if one who can be walked round is named.
            let mut passed: IndexMap<Key, (usize, &Interactable)> = IndexMap::new();
            for (i, &cell) in cells.iter().enumerate().skip(1) {
                if let Some(thing) = nearest(cell, Some(item)) {
                    passed.entry(thing.key()).or_insert((i, thing));
                }
            }
            for &(i, thing) in passed.values() {
                let alone = Ground {
                    standing: with(&still.standing, &thing.cells().into_iter().collect()),
                    ..still.clone()
                };
                if alone
                    .find(r#where.cell, &goals, heading, Some(item), false, None)?
                    .is_none()
                {
                    at = Some(i);
                    break;
                }
            }
        }
        if let Some(found) = at
            && found > 0
            && cells[..found].iter().all(|cell| *cell == cells[0])
        {
            at = Some(1);
        }
        let stood = at.and_then(|at| nearest(cells[at], None)).cloned();
        Ok(Some((goals, way, at, stood)))
    }

    /// Where P's way on `ground` falls short and Shift and P's reaches `item`, or would with
    /// nobody in the way: Shift and P's way, as far as its first step `ground` cannot take or
    /// whoever stands in it first, with its goals and what is said after "can't continue":
    /// every move or bike a step of the whole way needs, in the order they are needed, and who
    /// stands in it, "requires Acro Bike and Surf, Team Magma Grunt in the way". None on a
    /// ground with HMs already, where Shift and P's falls short with nobody in the way, or where
    /// what stops P first is no such step nor anybody.
    ///
    /// In the Cave of Origin P to Steven, across the water, went the other way, to where the
    /// cave came nearest him as the crow flies, and the way to where Surf is needed was asked
    /// for instead (2026-10-30). In the Safari Zone it said the Acro Bike alone where Surf was
    /// needed further on, and everything the way needs was asked for before setting out, and
    /// who stands in it too (2026-11-01).
    #[allow(clippy::type_complexity)]
    fn needs(
        &self,
        r#where: &Field,
        item: &Interactable,
        ground: &Ground,
        heading: &str,
        sides: &HashSet<&'static str>,
    ) -> Result<Option<(IndexMap<Cell, Option<&'static str>>, Vec<Step>, String)>> {
        if ground.hm {
            return Ok(None);
        }
        let hm = round_it(self.ground(r#where, true)?, item);
        let mut goals = aimed(hm.goals(item)?, sides);
        let mut way = hm.find(r#where.cell, &goals, heading, Some(item), false, None)?;
        let mut stop: Option<usize> = None;
        let mut stood: Option<Interactable> = None;
        if way.is_none() || !reached(&hm, item, &goals, &way)? {
            // Nobody standing anywhere, the way as far as the first who does.
            let Some(through) = Guide::through(r#where, item, &hm, heading, sides, true)? else {
                return Ok(None);
            };
            if through.2.is_none() {
                return Ok(None);
            }
            (goals, way, stop, stood) = (through.0, Some(through.1), through.2, through.3);
        }
        let way = way.unwrap_or_default();
        let cells = pathfind::cells(&way);
        if item.pushes.is_some() && item.cells().iter().any(|cell| cells.contains(cell)) {
            // In its own way, a big boulder needs no move: none gets the player past it.
            return Ok(None);
        }
        let mut moves: Vec<String> = Vec::new();
        let (jets, pushed) = (jets(&hm, &cells), hm.pushed(&way));
        let strength = self.moves.get(&STRENGTH).cloned();
        for i in 1..cells.len() {
            let pushes = pushed.contains(&(i as i64));
            if !pushes && walks(ground, cells[i - 1], cells[i])? {
                continue;
            }
            // Sun's player is behind a boulder before its cells begin, two of them off its face.
            let mut r#move = if pushes {
                strength.clone()
            } else {
                self.r#move(ground, &hm, cells[i - 1], cells[i])?
            };
            if jets && r#move.as_ref() == self.moves.get(&SURF) {
                r#move = self.moves.get(&JET).cloned();
            }
            if r#move == strength && stood.as_ref().is_some_and(|one| one.pushes.is_some()) {
                // No push opens the way past it: the boulder is in the way, whatever is brought.
                continue;
            }
            if r#move.is_none() && moves.is_empty() && stood.is_none() {
                return Ok(None);
            }
            if let Some(r#move) = r#move
                && !moves.contains(&r#move)
            {
                if moves.is_empty() && stop.is_none_or(|stop| i < stop) {
                    stop = Some(i);
                }
                moves.push(r#move);
            }
        }
        let Some(stop) = stop else {
            return Ok(None);
        };
        let mut said: Vec<String> = Vec::new();
        if !moves.is_empty() {
            said.push(own(
                "p-requires",
                &[("move", &listed(moves.iter().map(String::as_str)))],
            ));
        }
        if let Some(stood) = &stood {
            let thing = (self.label)(stood, r#where.zone)?;
            said.push(own("p-in-the-way", &[("thing", &thing)]));
        }
        Ok(Some((goals, way[..stop].to_vec(), said.join(", "))))
    }

    /// What a step `ground` cannot take and `hm` can is said to need: the move, or the bike
    /// it is ridden on; None for any other step.
    fn r#move(
        &self,
        ground: &Ground,
        hm: &Ground,
        cell: Cell,
        step: Cell,
    ) -> Result<Option<String>> {
        let word = |number: i64| -> Result<String> {
            self.moves
                .get(&number)
                .cloned()
                .ok_or_else(|| Error::key(number.to_string()))
        };
        Ok(if let Some(&clear) = ground.cleared.get(&step) {
            Some(word(clear)?)
        } else if hm.climbing(cell, step) {
            Some(word(WATERFALL)?)
        } else if hm.water(step, None)? || hm.shore(step)? {
            Some(word(SURF)?)
        } else if hm.rough.contains(&step) {
            Some(word(GALLOP)?)
        } else if hm.on_rails(cell, step) {
            Some(self.words.rail.clone())
        } else if hm.hopping(cell, step) {
            Some(self.words.acro.clone())
        } else if hm.climbs(cell, step)? {
            Some(self.words.bike.clone())
        } else {
            None
        })
    }

    /// Whether the camera has stopped turning: it has stayed within `STILL` of one bearing
    /// for `SETTLE` seconds. False where no camera is behind the player: off the rails, but in
    /// Glittering Cave (spike 239).
    fn settled(&self, r#where: &Field, guidance: &mut Guidance) -> bool {
        let Some(bearing) = r#where.bearing else {
            guidance.seen = None;
            return false;
        };
        let now = (self.clock)();
        if guidance
            .seen
            .is_none_or(|seen| apart(bearing, seen) > STILL)
        {
            guidance.seen = Some(bearing);
            guidance.since = now;
            return false;
        }
        now - guidance.since >= SETTLE
    }

    /// The way on from here again, when the camera has stopped somewhere new with the
    /// player standing still. On a rail or under a camera behind the player the way is said
    /// from the camera. On a rail left and right turn it only while held: a tap turns the player
    /// and leaves the camera where it was, or between two ways, and the way said before is
    /// wrong for it, and a hold makes a turn said done, which is worth hearing (spike 105). In
    /// Glittering Cave a turn swings the camera after the player, and the way on is said from
    /// where it settles (spike 239). In Sun, where the ways are said in the keys and the camera
    /// settles on another eighth, the leg in hand is said again in the new keys.
    fn turned(
        &self,
        r#where: &Field,
        guidance: &Rc<RefCell<Guidance>>,
        bearing: f64,
    ) -> Result<()> {
        if guidance
            .borrow()
            .camera
            .is_some_and(|camera| apart(bearing, camera) < MOVED)
        {
            return Ok(());
        }
        let at = guidance.borrow().at(r#where.cell, ANY_FLOOR, &None)?;
        let last = guidance.borrow().path.len() as i64 - 1;
        let Some(at) = at else {
            return Ok(());
        };
        if at == last {
            return Ok(());
        }
        guidance.borrow_mut().camera = Some(bearing);
        let text = left(&guidance.borrow(), at, r#where)?;
        (self.tell)(&text);
        Ok(())
    }

    /// Find the way again from where the player has got to, walking `heading`.
    fn again(
        &mut self,
        r#where: &Field,
        guidance: &Rc<RefCell<Guidance>>,
        heading: &str,
    ) -> Result<()> {
        if self.field.held()? {
            // Not while the game holds the player: a script walking them off the way had a new
            // way said at every cell, "5 north. 6 north. 7 north." out of Seafloor Cavern, and
            // through Hau's scene on Ultra Sun's Route 1 the camera swinging round turned the
            // compass and had the way said six times between his lines. Found again, and said
            // once, when the game lets them go and they step on.
            let mut guidance = guidance.borrow_mut();
            guidance.waiting = !guidance.boulders.is_empty();
            return Ok(());
        }
        let listed = self.field.interactables(r#where)?;
        if Ground::of(&listed, Of::default())?
            .stepped
            .contains(&r#where.cell)
        {
            // On a door that is not the way's end, or the hidden Pokémon: what the cell does is
            // about to happen, and a path said now would be for a map the player is leaving. The
            // game walks the player into a door's own cell before the warp (poke_center_pc.ctm).
            return Ok(());
        }
        let hm = guidance.borrow().hm;
        let ground = self.ground(r#where, hm)?;
        if ground.boulders.moving {
            // Nor while a boulder of Sun's is on its way: it stops only in its next square.
            guidance.borrow_mut().waiting = true;
            return Ok(());
        }
        if ground.falls.contains_key(&r#where.cell) {
            // Halfway up or down a waterfall, the player lands a cell on: going down Ever Grande
            // City's, the way found there was "Waterfall 1 north", back up (spike 170).
            return Ok(());
        }
        if ground.drift(r#where.cell)?.len() > 1 {
            // A current is carrying the player where they cannot turn, and the way is found
            // where it leaves them: on Route 133 a new way was said at every cell of 63 (movie43).
            return Ok(());
        }
        if ground.grind_rails.cells.contains(&r#where.cell) {
            // So is a grind rail, from end to end, and no search starts on one (`GrindRails.hold`).
            return Ok(());
        }
        if ground.pushing(r#where.cell, heading)? {
            // And an arrow's push, until it sets the player down: in Lysandre Labs the way to a
            // Grunt was said again at each cell one pushed them, "4 north", "5 north"
            // (x_lysandre_labs, spike 265).
            return Ok(());
        }
        let ahead = pathfind::STEPS
            .iter()
            .find(|(way, _)| *way == heading)
            .map(|&(_, step)| step);
        if let Some(ahead) = ahead
            && ground.slide(r#where.cell)?
            && ground.passable((r#where.cell.0 + ahead.0, r#where.cell.1 + ahead.1))?
        {
            // Sliding on ice, the player cannot turn either: in Shoal Cave's ice room the way was
            // found again at each cell of a slide, counting up "4 west" to "14 west" (spike 246).
            return Ok(());
        }
        let Some(item) = self.find(&listed, &guidance.borrow()) else {
            self.guidance = None;
            return Ok(());
        };
        let (hm, asked, push) = {
            let guidance = guidance.borrow();
            (guidance.hm, guidance.asked, guidance.push)
        };
        let say: Rc<dyn Fn(&str)> = if asked {
            self.tell.clone()
        } else {
            let log = self.log.clone();
            Rc::new(move |text: &str| log(&format!("path, quietly: {text}")))
        };
        self.seek(
            &listed, &item, say, heading, hm, None, false, asked, push, false,
        )
    }

    /// The field's ground, crossing water for a way with HMs and for a player already on it:
    /// P from the water keeps to it, or there is no first step to take. So is Sun's rough ground
    /// for a player on Mudsdale, called anywhere (`Ground.galloping`). Only a way with HMs cuts
    /// through a bush. A slope is ridden up with HMs and by a player on the Mach Bike, and a
    /// rail or a bumpy slope by one on the Acro Bike, either where which bike is not known, but
    /// not on a Pokémon they ride, which sets the bike's bits too (`Ground.riding`, spike
    /// 238).
    pub fn ground(&self, r#where: &Field, hm: bool) -> Result<Ground> {
        let mut ground = match &self.ground {
            Some(ground) => ground.clone(),
            None => self.field.ground(r#where)?,
        };
        let bike = r#where.on_bike && !ground.riding;
        ground.surf = hm
            || ground.water(r#where.cell, None)?
            || ground.galloping
            || ground.rough.contains(&r#where.cell);
        ground.hm = hm;
        ground.bike = bike && r#where.acro != Some(true);
        ground.acro = bike && r#where.acro != Some(false);
        Ok(ground)
    }

    /// What the path leads to, where it is now, or None, said, when it has gone: a person
    /// walks, and a ball is picked up. Found in another part of the player's place too
    /// (`Field.beyond`): a way in Sun's Hau'oli City may cross into the Marina and back, and the
    /// way to a path into the Marina ends in it.
    fn find(&self, listed: &Field, guidance: &Guidance) -> Option<Interactable> {
        let item = listed
            .interactables
            .iter()
            .chain(&listed.beyond)
            .find(|item| item.key() == guidance.key)
            .cloned();
        if item.is_none() {
            (self.tell)(&own("p-gone", &[("thing", &guidance.name)]));
        }
        item
    }
}
