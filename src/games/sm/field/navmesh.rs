//! Sun's ways over a **navigation mesh**, P's search, the lattice walking what it does not
//! (ADR-0024 as amended 2026-12-08; spike 328).
//!
//! The lattice (`sm.field.lattice`) walks every half step round the player until it reaches the
//! goal: a way across Hau'oli City looked at tens of thousands of nodes, half a second and more,
//! and most of any way is open ground walked straight. So an area's open cells are drawn, once,
//! into rectangles, each of one pocket (`AreaWalls.pockets`): Hau'oli City's 27,283 cells in a
//! tenth of a second. A way is looked for over the rectangles first, from each to the next through
//! the side they share, off a ledge or through a crossing (the corridor); pulled tight through the
//! sides, the body's radius off their ends (the funnel); and each straight piece cut into one leg
//! of each of the two keys of the pad either side of it, at the camera's angle, and walked as the
//! lattice walks a move (`Lattice.walked`). What is not walked so, a corner cut too near a wall or
//! a person in the way, is walked by a small lattice from where the player has got to (a fill); so
//! is every ledge and crossing, and the last six steps, to the goal as P's goals are, faced and in
//! reach. Where no fill walks a piece, the rectangles are searched again without the joins it
//! crosses, and at the last the way is left to the lattice whole (`Search.find`).
//!
//! The rectangles are the walls' cells, which pa3ds reads from the ROM: nothing of them is kept
//! between areas, and nothing that comes and goes, the people and the props, is in them.
//!
//! Bound by:
//! - ADR-0024: the mesh plans and the lattice walks; where the mesh gives up, the lattice finds
//!   the way whole, so P finds every way the lattice alone finds.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncRefCell;
use crate::core::clips::sum;
use crate::core::pathfind::{Cell, check_stopped};
use crate::games::sm::field::lattice::{
    Body, CELL, CROSS, KEYS, Lattice, PITCH, cell_of, centre, dist, half_over, less, more,
};
use crate::games::sm::field::walls::{AreaWalls, Level, Point, RADIUS, nearest, whole_range};
use crate::py::{self, PySet, Result};

/// Nodes a fill looks at before it gives up: `lattice.SEAL`'s, a house's floor.
pub const FILL: i64 = 4_000;
/// Nodes the fills of one way look at in all before it is left to the lattice whole: the ways
/// no fill walked spent 0.6 s first, some 2.7 s (spike 328), and at twice this a way to a goal no way
/// reached spent 0.8 s on its fills before the lattice found so (spike 329).
pub const SPEND: i64 = 4_000;
/// Corners on that a corner is left out for, where the line to one is walked: tried to the
/// stretch's end, a way no way reached spent 0.37 s on it, a line a millisecond and more (spike
/// 329).
pub const AHEAD: usize = 3;
/// Corners on from a piece not walked a fill aims at, before it aims at the stretch's end.
pub const TRIES: usize = 2;
/// Times the straight line to the corner it aims at, two steps more, that a fill's way may walk
/// before it is taken for no way at all: the corridor runs past where the body fits, and is looked
/// for again (`REPLANS`). A body slid along walls, a fill in Kukui's house walked 1,069 units round
/// to a corner 189 off, where it had found none, and the way to the door said "2 south, 2
/// southeast, 5 northwest" in a 33-step way the corridor looked for again walks in 26
/// (sun_kukui_catching_tutorial). The fills before, over that tape's first 50 seconds, walked 2.9
/// times the line at most.
pub const DETOUR: f64 = 4.0;
/// Times the corridor is looked for again, without the joins a piece no fill walked crosses:
/// each walks the whole way again. Over the census's tapes 156 ways were walked after one, 14 after
/// two (spike 328).
pub const REPLANS: i64 = 1;
/// World units from P's goals, as the search's estimate measures them, where the mesh leaves the
/// rest of the way to a fill and P's goal: six steps. The floor before a counter, where the player
/// talks to the clerk, is in no open cell, and the corridor ends in the nearest that is; left to
/// the fill three steps short of the corridor's end, the way to the Poké Mart's clerk went by a
/// row two cells south of the counter and back, 29 steps where the lattice's were 20
/// (sun_pokemart). From the stretch's last corner, however far, ways took twice as long (spike
/// 328).
pub const FINAL: f64 = 6.0 * CELL;
/// Cells round the player and round each goal whose rectangles a corridor may start and end in:
/// a body 37 round stands nearer a wall than the centre of any open cell beside it. Six led 270
/// more ways to the lattice in the end, the corridor ending in rectangles on the far side of a
/// wall from the goal (spike 329).
pub const ROOM: i64 = 2;
/// World units a straight piece walked, but not as two legs, is halved over: a long one walled
/// either way was walked as two.
pub const HALVED: f64 = CELL;

/// A pocket, and the west, north, east and south cells of a rectangle of it, inclusive.
pub type Rect = (i64, i64, i64, i64, i64);
/// Where a run along one of the pad's keys ends, and the key.
pub type Corner = (Point, i64);
/// Each rectangle's neighbours, by their numbers. Python's are `frozenset`s of ints, iterated.
pub type Joins = Vec<PySet>;

/// An area's rectangles, each one's neighbours, the ledges between two, each with the cell it
/// is jumped from and the one it lands in, the rectangles of each cell, a floor each, and the
/// jumps onto the water, Lapras called, between two, which `near` leaves out: only a way that
/// surfs takes them (`AreaWalls.shores`). The jumps back off it are ledges. And the pocket of
/// each cell of rough ground (`patches_of`).
pub(crate) struct Mesh {
    pub(crate) rects: Vec<Rect>,
    pub(crate) near: Joins,
    pub(crate) ledges: HashMap<(usize, usize), Vec<(Cell, Cell)>>,
    pub(crate) owner: HashMap<Cell, Vec<usize>>,
    /// A dict in Python, iterated in the order its pairs were first added.
    pub(crate) boards: IndexMap<(usize, usize), Vec<(Cell, Cell)>>,
    pub(crate) patches: HashMap<Cell, i64>,
}

/// What a fill walked: its points after the first, each with the key walked into it, and
/// the floor and the place it ends on.
struct Filled {
    nodes: Vec<(Point, i64)>,
    level: Level,
    end: Point,
}

/// `Navmesh.way`, a trait so that a test can stand a mesh of its own in for `Search`, as
/// Python's subclasses it.
pub trait Ways: Send + Sync {
    /// The way from where `laid` starts to a point `goal` says a way may end at, as
    /// `Lattice.search` finds it and with what it is given, each point with the key walked into
    /// it: `goals` the middles of the goals' cells, `crossings` each place a crossing is pressed
    /// at with where it puts the player, in world units; with `surf`, across the jumps onto the
    /// water too; with `rocks`, boulders stand in the area. None where the mesh leaves the way
    /// to the lattice: no rectangle near the player or the goals, no corridor, or none walked.
    /// Python's `surf` and `rocks` default to False.
    #[allow(clippy::too_many_arguments)]
    fn way(
        &self,
        laid: &Lattice,
        bodies: &[Body],
        walkable: &dyn Fn(Point) -> Result<bool>,
        goal: &dyn Fn(Point, i64) -> Result<bool>,
        estimate: &dyn Fn(Point) -> f64,
        goals: &[Point],
        crossings: &[(Point, Point)],
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
        surf: bool,
        rocks: bool,
    ) -> Result<Option<Vec<(Point, i64)>>>;

    /// Whether the rectangles round `goals` are joined to none a way from where `laid`
    /// starts may start in, on foot: across a ledge or a crossing, `crossings` as `way` has
    /// them, but no jump onto water or rough ground. False where there are no such rectangles.
    /// A way on foot is looked for over the lattice whole where the mesh finds none, as through
    /// a gap the cells close; but past rough ground every search on foot looked at the whole of
    /// Route 12 the player could walk to, two seconds each, and P to Secluded Shore's path made
    /// five (spike 346).
    fn parted(&self, laid: &Lattice, goals: &[Point], crossings: &[(Point, Point)])
    -> Result<bool>;
}

/// The rectangles a way may start in, and those it may end in, each with where in it the way ends
/// and how far the goals are from there (`Navmesh.ends`).
type Ends = (Vec<usize>, IndexMap<usize, (Point, f64)>);

/// An area's navigation mesh, drawn the first time a way is asked for: on P's thread, where
/// P has one (`guide.Guide.seek`).
pub struct Navmesh {
    walls: Arc<AreaWalls>,
    mesh: SyncRefCell<Option<Arc<Mesh>>>,
}

impl Navmesh {
    pub fn new(walls: Arc<AreaWalls>) -> Navmesh {
        Navmesh {
            walls,
            mesh: SyncRefCell::new(None),
        }
    }

    /// The mesh, drawn the first time it is asked for: in Python's `way` and `parted` both.
    fn mesh(&self) -> Arc<Mesh> {
        let mut held = self.mesh.borrow_mut();
        match &*held {
            Some(mesh) => mesh.clone(),
            None => {
                let mesh = Arc::new(drawn(&self.walls));
                *held = Some(mesh.clone());
                mesh
            }
        }
    }

    /// The rectangles a way from where `laid` starts may start in, and those it may end in
    /// round `goals`, each with where in it the way ends and how far the goals are from there
    /// (`_corridor`).
    fn ends(&self, mesh: &Mesh, laid: &Lattice, goals: &[Point]) -> Result<Ends> {
        let standing = cell_of(laid.start)?;
        let pockets: HashSet<i64> = match mesh.patches.get(&standing) {
            Some(&patch) => HashSet::from([patch]),
            None => self
                .walls
                .pockets(standing)
                .into_iter()
                .filter(|&(level, _pocket)| level == laid.level)
                .map(|(_level, pocket)| pocket)
                .collect(),
        };
        let mut starts: Vec<usize> = Vec::new();
        for ring in 0..ROOM + 1 {
            let mut found: IndexSet<usize> = IndexSet::new();
            for dx in -ring..ring + 1 {
                for dz in -ring..ring + 1 {
                    for &i in owned(mesh, (standing.0 + dx, standing.1 + dz)) {
                        if pockets.is_empty() || pockets.contains(&mesh.rects[i].0) {
                            found.insert(i);
                        }
                    }
                }
            }
            starts = found.into_iter().collect();
            if !starts.is_empty() {
                break;
            }
        }
        if starts.is_empty() && self.walls.open(standing).is_none() {
            // Off the area's blocks, where the ground runs on (`Lattice.under`), the corridor
            // starts in the nearest rectangles of the pockets that are the player's there
            // (`AreaWalls.reachable`): beside Hau'oli City's way out to Route 2 they stand 10
            // cells north of them, and every way was left to the lattice whole, a second and
            // more each (spike 336).
            let mine = self.walls.reachable(
                standing,
                Some(laid.level.0 as f64),
                Some((laid.start.0 / CELL, laid.start.1 / CELL)),
            );
            let mut apart: IndexMap<usize, f64> = IndexMap::new();
            for (i, &(pocket, west, north, east, south)) in mesh.rects.iter().enumerate() {
                if mine.contains(&pocket) {
                    let across = (west - standing.0).max(0).max(standing.0 - east);
                    let down = (north - standing.1).max(0).max(standing.1 - south);
                    apart.insert(i, py::hypot(across as f64, down as f64));
                }
            }
            let nearest = apart.values().copied().reduce(less).unwrap_or(0.0);
            starts = apart
                .iter()
                .filter(|&(_i, &far)| far <= nearest + ROOM as f64)
                .map(|(&i, _far)| i)
                .collect();
        }
        let mut around = PySet::new();
        for &goal_at in goals {
            let (gx, gz) = cell_of(goal_at)?;
            for dx in -ROOM..ROOM + 1 {
                for dz in -ROOM..ROOM + 1 {
                    for &i in owned(mesh, (gx + dx, gz + dz)) {
                        around.add(i as i64);
                    }
                }
            }
        }
        let mut ends: IndexMap<usize, (Point, f64)> = IndexMap::new();
        for i in around.iter() {
            let i = i as usize;
            let (ex, ez) = end(mesh.rects[i], goals);
            let left = goals
                .iter()
                .map(|&point| dist((ex, ez), point))
                .reduce(less);
            ends.insert(
                i,
                (
                    (ex / CELL, ez / CELL),
                    left.expect("goals is not empty") / CELL,
                ),
            );
        }
        Ok((starts, ends))
    }
}

impl Ways for Navmesh {
    fn way(
        &self,
        laid: &Lattice,
        bodies: &[Body],
        walkable: &dyn Fn(Point) -> Result<bool>,
        goal: &dyn Fn(Point, i64) -> Result<bool>,
        estimate: &dyn Fn(Point) -> f64,
        goals: &[Point],
        crossings: &[(Point, Point)],
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
        surf: bool,
        rocks: bool,
    ) -> Result<Option<Vec<(Point, i64)>>> {
        // A goal outside the cells the search may walk, the box round the loaded ground, is
        // reached by no way the mesh walks.
        let mut kept: Vec<Point> = Vec::new();
        for &point in goals {
            if walkable(point)? {
                kept.push(point);
            }
        }
        let goals = kept;
        if goals.is_empty() {
            return Ok(None);
        }
        let mesh = self.mesh();
        let mut near: Joins = mesh.near.clone();
        // Python's `{**mesh.ledges, **mesh.boards}`: a pair in both is the boards'.
        let merged: HashMap<(usize, usize), Vec<(Cell, Cell)>>;
        let mut leaps = &mesh.ledges;
        if surf && !mesh.boards.is_empty() {
            let mut all = mesh.ledges.clone();
            all.extend(
                mesh.boards
                    .iter()
                    .map(|(&pair, jumps)| (pair, jumps.clone())),
            );
            merged = all;
            leaps = &merged;
            for &(a, b) in mesh.boards.keys() {
                near[a] = near[a].union(&PySet::of([b as i64]));
            }
        }
        let mut crossed: HashMap<(usize, usize), (Point, Point)> = HashMap::new();
        for &(off, lands) in crossings {
            for &i in owned(&mesh, cell_of(off)?) {
                for &j in owned(&mesh, cell_of(lands)?) {
                    if i != j {
                        near[i] = near[i].union(&PySet::of([j as i64]));
                        crossed.insert((i, j), (off, lands));
                    }
                }
            }
        }
        let (starts, ends) = self.ends(&mesh, laid, &goals)?;
        if starts.is_empty() || ends.is_empty() {
            return Ok(None);
        }
        let count = goals.len() as f64;
        let aim = (
            sum(goals.iter().map(|&(x, _z)| x)) / count / CELL,
            sum(goals.iter().map(|&(_x, z)| z)) / count / CELL,
        );
        let mut walking = Way::new(laid, bodies, walkable);
        for _plan in 0..REPLANS + 1 {
            check_stopped()?;
            let Some(path) = corridor(
                &mesh.rects,
                &near,
                &starts,
                &ends,
                (laid.start.0 / CELL, laid.start.1 / CELL),
                aim,
            ) else {
                return Ok(None);
            };
            let last = end(mesh.rects[path[path.len() - 1]], &goals);
            let nodes = walking.over(
                &mesh, &path, &crossed, leaps, last, goal, estimate, hops, landed, jumps,
            )?;
            if let Some(nodes) = nodes {
                let straight = undoubled(&nodes, goal)?;
                // The mesh has the walls alone: where it doubles back, it went up to a boulder
                // across the way before going round, and the lattice finds the shorter way: "7
                // north, 7 northwest, 7 west" for "3 south, 5 southwest, 1 east, 15 north, 7 west"
                // (sun_machamp_shove).
                return Ok((!rocks || straight.len() >= nodes.len()).then_some(straight));
            }
            let cut = if !walking.cut.is_empty() {
                walking.cut.clone()
            } else {
                match walking.stuck {
                    None => Vec::new(),
                    Some((p, q)) => joins_along(&mesh.rects, &path, &near, &ends, &starts, p, q)?,
                }
            };
            if cut.is_empty() || walking.spent >= SPEND {
                return Ok(None);
            }
            for (a, b) in cut {
                near[a] = near[a].difference(&PySet::of([b as i64]));
            }
        }
        Ok(None)
    }

    fn parted(
        &self,
        laid: &Lattice,
        goals: &[Point],
        crossings: &[(Point, Point)],
    ) -> Result<bool> {
        let mesh = self.mesh();
        let (starts, ends) = self.ends(&mesh, laid, goals)?;
        if starts.is_empty() || ends.is_empty() {
            return Ok(false);
        }
        let mut near: Joins = mesh.near.clone();
        for &(off, lands) in crossings {
            for &i in owned(&mesh, cell_of(off)?) {
                let there = owned(&mesh, cell_of(lands)?);
                near[i] = near[i].union(&PySet::of(there.iter().map(|&j| j as i64)));
            }
        }
        let mut seen: HashSet<usize> = starts.iter().copied().collect();
        let mut todo = starts;
        while let Some(i) = todo.pop() {
            for j in near[i].iter() {
                if seen.insert(j as usize) {
                    todo.push(j as usize);
                }
            }
        }
        Ok(!ends.keys().any(|i| seen.contains(i)))
    }
}

/// `mesh.owner.get(cell, ())`.
fn owned(mesh: &Mesh, cell: Cell) -> &[usize] {
    mesh.owner.get(&cell).map_or(&[], Vec::as_slice)
}

/// Python's `lambda _point: ()` for `hops` and `jumps`, and `lambda _point: False` for `landed`.
fn no_hops(_point: Point) -> Result<Vec<(Point, f64)>> {
    Ok(Vec::new())
}

fn not_landed(_point: Point) -> Result<bool> {
    Ok(false)
}

fn no_jumps(_point: Point) -> Result<Vec<(Point, i64)>> {
    Ok(Vec::new())
}

#[cfg(test)]
thread_local! {
    /// Where a test has a fill of the player's own rows find nothing and spend what is left, and
    /// where every fill began: Python's test wraps `_Way.fill`.
    pub(crate) static STUCK: std::cell::RefCell<(Vec<Point>, Vec<Point>)> =
        const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}

#[cfg(test)]
thread_local! {
    /// What a test has every way over the mesh be: Python's test replaces `_Way.over`.
    pub(crate) static OVER: std::cell::RefCell<Option<Vec<(Point, i64)>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn stuck_here(p: Point, aside: bool) -> bool {
    STUCK.with_borrow_mut(|(stuck, started)| {
        started.push(p);
        stuck.contains(&p) && !aside
    })
}

/// The work of finding one way over the mesh: its walks and fills over the player's
/// lattice, how many nodes the fills have looked at, and where it last stopped short.
struct Way<'a> {
    laid: &'a Lattice,
    bodies: &'a [Body],
    walkable: &'a dyn Fn(Point) -> Result<bool>,
    spent: i64,
    /// The piece no fill walked, from and to.
    stuck: Option<(Point, Point)>,
    /// The join no fill took, a ledge's or a crossing's, both ways.
    cut: Vec<(usize, usize)>,
    /// The way each of the pad's keys walks, a world unit long.
    units: Vec<Point>,
}

impl<'a> Way<'a> {
    fn new(
        laid: &'a Lattice,
        bodies: &'a [Body],
        walkable: &'a dyn Fn(Point) -> Result<bool>,
    ) -> Way<'a> {
        let units = (0..KEYS.len() as i64)
            .map(|key| {
                let angle = laid.up + ((45 * key) as f64).to_radians();
                (angle.sin(), -angle.cos())
            })
            .collect();
        Way {
            laid,
            bodies,
            walkable,
            spent: 0,
            stuck: None,
            cut: Vec::new(),
            units,
        }
    }

    fn walk(&self, p: Point, q: Point, level: Level, first: bool) -> Result<Option<Level>> {
        self.laid
            .walked(p, q, level, self.bodies, self.walkable, first)
    }

    /// How far off a wall the body at `point` keeps (`Walls.on`): Lapras's on water,
    /// Mudsdale's on rough ground, the walker's elsewhere. A side between two rectangles is
    /// kept that far off its ends by the widest of theirs, and a fill to a corner may end that
    /// far from it, a corner pulled tight round a wall lying nearer it than the body stands.
    /// By the walker's alone, across Route 15's water a corner lay 44 units off a wall
    /// Lapras keeps 100 off, which no fill could end at, and P to anything across it was
    /// left to the lattice whole: 10 s a way, and "no path found in time"
    /// (sun_sharpedo_jet).
    fn keep(&self, point: Point) -> Result<f64> {
        Ok(self.laid.walls.on(point, point)?.radius)
    }

    /// The way a small lattice laid where the player has got to, `p` on `level`, walks to
    /// a point `ends` says ends it, or None where it finds none within `FILL` nodes, or what is
    /// left of `SPEND`; with `aside`, the lattice laid half a node over (`half_over`), let
    /// look at `FILL` past `SPEND`. Python's `hops`, `landed`, `jumps` and `aside` default to
    /// none, False, none and False.
    #[allow(clippy::too_many_arguments)]
    fn fill(
        &mut self,
        p: Point,
        level: Level,
        ends: &dyn Fn(Point, i64) -> Result<bool>,
        estimate: &dyn Fn(Point) -> f64,
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
        aside: bool,
    ) -> Result<Option<Filled>> {
        #[cfg(test)]
        if stuck_here(p, aside) {
            self.spent = SPEND;
            return Ok(None);
        }
        let left = SPEND + if aside { FILL } else { 0 } - self.spent;
        if left <= 0 {
            return Ok(None);
        }
        let laid = self.laid;
        let mut sub = Lattice::new(p, level, laid.up, laid.walls.clone(), laid.under.clone());
        if aside {
            sub = half_over(&sub);
        }
        let found = sub.search(
            self.bodies,
            self.walkable,
            ends,
            estimate,
            false,
            hops,
            &[],
            landed,
            jumps,
            FILL.min(left),
        )?;
        self.spent += sub.looked() as i64;
        let Some(found) = found else {
            return Ok(None);
        };
        let end = found[found.len() - 1].0;
        let on = match sub.floor(end)? {
            Some(on) => on,
            None => nearest(
                &(laid.under)(end)?.unwrap_or_default(),
                Some(whole_range(level)),
            )
            .unwrap_or(level),
        };
        Ok(Some(Filled {
            nodes: py::slice_from(&found, 1)
                .iter()
                .map(|&(point, r#move)| (point, r#move.key))
                .collect(),
            level: on,
            end,
        }))
    }

    /// The straight piece from `p` to `q` as one leg of each of the two keys either side of
    /// it, in whichever order is walked, the one going on in the key `after` first; and the
    /// floor it ends on. None where neither is. Python's `after` defaults to -1.
    fn two_keys(
        &self,
        p: Point,
        q: Point,
        level: Level,
        first: bool,
        after: i64,
    ) -> Result<Option<(Vec<Corner>, Level)>> {
        let (dx, dz) = (q.0 - p.0, q.1 - p.1);
        if dx == 0.0 && dz == 0.0 {
            return Ok(Some((Vec::new(), level)));
        }
        let bearing = dx.atan2(-dz) - self.laid.up;
        let one = py::modulo(
            py::floor(py::modulo_f(bearing.to_degrees(), 360.0) / 45.0)?,
            KEYS.len() as i64,
        );
        let other = py::modulo(one + 1, KEYS.len() as i64);
        let ((ax, az), (bx, bz)) = (self.units[one as usize], self.units[other as usize]);
        let det = ax * bz - az * bx;
        let pieces = [
            (one, (dx * bz - dz * bx) / det),
            (other, (ax * dz - az * dx) / det),
        ];
        let backwards = [pieces[1], pieces[0]];
        let orders = if after == other {
            [backwards, pieces]
        } else {
            [pieces, backwards]
        };
        for order in orders {
            let (mut at, mut on, mut out) = (p, Some(level), Vec::<Corner>::new());
            for (key, length) in order {
                if length <= 1.0 {
                    continue;
                }
                let unit = self.units[key as usize];
                let there = (at.0 + unit.0 * length, at.1 + unit.1 * length);
                on = self.walk(
                    at,
                    there,
                    on.expect("walked on so far"),
                    first && out.is_empty(),
                )?;
                if on.is_none() {
                    break;
                }
                out.push((there, key));
                at = there;
            }
            if let Some(on) = on {
                return Ok(Some((out, on)));
            }
        }
        Ok(None)
    }

    /// Each corner left out where the line past it, to one up to `AHEAD` on, is walked.
    fn smoothed(&self, corners: &[Point], mut level: Level) -> Result<Vec<Point>> {
        let mut out = vec![corners[0]];
        let mut i = 0;
        while i < corners.len() - 1 {
            let mut j = (i + AHEAD).min(corners.len() - 1);
            while j > i + 1 && self.walk(corners[i], corners[j], level, i == 0)?.is_none() {
                j -= 1;
            }
            level = self
                .walk(corners[i], corners[j], level, i == 0)?
                .unwrap_or(level);
            out.push(corners[j]);
            i = j;
        }
        Ok(out)
    }

    /// A stretch's straight pieces, each cut into the pad's keys (`two_keys`), halved while
    /// the line is walked and neither order is, and walked by a fill from where the player has
    /// got to, to near its end, else near a corner on, else near the stretch's end, where still
    /// not walked; with the floor it ends on. None where no fill walks a piece, or none but
    /// `DETOUR` round, which is kept (`stuck`).
    fn pad(&mut self, corners: &[Point], mut level: Level) -> Result<Option<(Vec<Corner>, Level)>> {
        let mut corners = corners.to_vec();
        let mut out: Vec<Corner> = Vec::new();
        let (mut at, mut first, mut i) = (corners[0], true, 1);
        while i < corners.len() {
            let q = corners[i];
            if let Some((cut, on)) = self.two_keys(at, q, level, first, -1)? {
                level = on;
                at = cut.last().map_or(at, |&(point, _key)| point);
                out.extend(cut);
                (i, first) = (i + 1, false);
                continue;
            }
            let line = self.walk(at, q, level, first)?;
            if line.is_some() && dist(at, q) > HALVED {
                corners.insert(i, ((at.0 + q.0) / 2.0, (at.1 + q.1) / 2.0));
                continue;
            }
            let mut done: Option<Filled> = None;
            let mut aimed = i;
            let mut tries: IndexSet<usize> = (i..(i + TRIES).min(corners.len())).collect();
            tries.insert(corners.len() - 1);
            for each in tries {
                aimed = each;
                let target = corners[aimed];
                let near = self.keep(target)?;
                done = self.fill(
                    at,
                    level,
                    &|point, _key| Ok(dist(point, target) <= near),
                    &|point| dist(point, target),
                    &no_hops,
                    &not_landed,
                    &no_jumps,
                    false,
                )?;
                done = done.filter(|done| {
                    let points: Vec<Point> = std::iter::once(at)
                        .chain(done.nodes.iter().map(|&(point, _key)| point))
                        .collect();
                    let walked = sum(points.windows(2).map(|pair| dist(pair[0], pair[1])));
                    walked <= DETOUR * dist(at, target) + 2.0 * PITCH
                });
                if done.is_some() {
                    break;
                }
            }
            let Some(done) = done else {
                self.stuck = Some((at, q));
                return Ok(None);
            };
            out.extend(runs(at, &done.nodes));
            (level, at, i, first) = (done.level, done.end, aimed + 1, false);
        }
        Ok(Some((out, level)))
    }

    /// A stretch's legs drawn together: from each leg's start, the legs on to the furthest
    /// end one leg of each of two keys walks to (`two_keys`) become those two; a run tried
    /// longer while it is walked, and one failure more.
    fn tidy(&self, start: Point, corners: &[Corner], level: Level) -> Result<Vec<Corner>> {
        let mut points = vec![start];
        points.extend(corners.iter().map(|&(point, _key)| point));
        let mut out: Vec<Corner> = Vec::new();
        let mut on: Level = level;
        let (mut i, mut first) = (0, true);
        while i < corners.len() {
            let mut best: Option<(usize, Vec<Corner>, Level)> = None;
            let mut misses = 0;
            for j in i + 1..corners.len() {
                let after = out.last().map_or(-1, |&(_point, key)| key);
                let Some((cut, ends)) =
                    self.two_keys(points[i], points[j + 1], on, first, after)?
                else {
                    misses += 1;
                    if misses > 1 {
                        break;
                    }
                    continue;
                };
                best = Some((j, cut, ends));
            }
            let pieces = match best {
                None => {
                    if let Some(walked) = self.walk(points[i], points[i + 1], on, first)? {
                        on = walked;
                    }
                    i += 1;
                    vec![corners[i - 1]]
                }
                Some((j, cut, ends)) => {
                    (on, i) = (ends, j + 1);
                    cut
                }
            };
            first = false;
            for (point, key) in pieces {
                match out.last_mut() {
                    Some(last) if last.1 == key => *last = (point, key),
                    _ => out.push((point, key)),
                }
            }
        }
        Ok(out)
    }

    /// The way along the corridor `path`: pulled straight between stops, a crossing or a
    /// ledge each, or a jump onto the water (`leaps`), walked by a fill from where the stretch
    /// before it ends to where it puts the player; each stretch's pieces cut into legs (`pad`)
    /// and the legs drawn together (`tidy`); and the rest of it, from within `FINAL` of the
    /// goals (`_short`), walked by a fill to where `goal` says. None at the first piece or stop
    /// no fill walks.
    #[allow(clippy::too_many_arguments)]
    fn over(
        &mut self,
        mesh: &Mesh,
        path: &[usize],
        crossed: &HashMap<(usize, usize), (Point, Point)>,
        leaps: &HashMap<(usize, usize), Vec<(Cell, Cell)>>,
        end: Point,
        goal: &dyn Fn(Point, i64) -> Result<bool>,
        estimate: &dyn Fn(Point) -> f64,
        hops: &dyn Fn(Point) -> Result<Vec<(Point, f64)>>,
        landed: &dyn Fn(Point) -> Result<bool>,
        jumps: &dyn Fn(Point) -> Result<Vec<(Point, i64)>>,
    ) -> Result<Option<Vec<(Point, i64)>>> {
        #[cfg(test)]
        if let Some(way) = OVER.with_borrow(Clone::clone) {
            return Ok(Some(way));
        }
        (self.stuck, self.cut) = (None, Vec::new());
        let mut stretches: Vec<Vec<Point>> = vec![Vec::new()];
        let mut stops: Vec<((usize, usize), Point, HashSet<Cell>, Point)> = Vec::new();
        let mut at = self.laid.start;
        let mut portals: Vec<(Point, Point)> = Vec::new();
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (off, aim, toward) = if let Some(&(off, lands)) = crossed.get(&(a, b)) {
                (off, HashSet::from([cell_of(lands)?]), lands)
            } else if let Some(ledges) = leaps.get(&(a, b)) {
                // Python's `min` with a key, the first of the least.
                let from = |ledge: &(Cell, Cell)| dist(centre(ledge.0), at);
                let &(before, after) = ledges
                    .iter()
                    .reduce(|best, ledge| {
                        if from(ledge) < from(best) {
                            ledge
                        } else {
                            best
                        }
                    })
                    .expect("a ledge between the two");
                // Jumped from anywhere in its cell, as the lattice jumps (`Search.find`): from the
                // pier on Route 15, walked first to its cell's middle 22 units off, every way
                // across the water began "1 east, 1 southeast, Sharpedo Jet 5 west"
                // (sun_sharpedo_jet).
                let off = if cell_of(at)? == before && portals.is_empty() {
                    at
                } else {
                    centre(before)
                };
                (
                    off,
                    ledges.iter().map(|&(_up, down)| down).collect(),
                    centre(after),
                )
            } else {
                if let Some(side) = portal(mesh.rects[a], mesh.rects[b]) {
                    let corner = |i: usize| centre((mesh.rects[i].1, mesh.rects[i].2));
                    let keep = more(self.keep(corner(a))?, self.keep(corner(b))?);
                    portals.push(narrowed(side, keep));
                }
                continue;
            };
            let last = stretches.len() - 1;
            stretches[last].extend(funnel(at, off, &portals));
            stops.push(((a, b), off, aim, toward));
            stretches.push(Vec::new());
            (at, portals) = (toward, Vec::new());
        }
        let last = stretches.len() - 1;
        stretches[last].extend(funnel(at, end, &portals));
        let mut nodes: Vec<(Point, i64)> = vec![(self.laid.start, -1)];
        let (mut level, mut at) = (self.laid.level, self.laid.start);
        let count = stretches.len();
        for (k, piece) in stretches.into_iter().enumerate() {
            if k > 0 {
                let ((a, b), _off, aim, toward) = &stops[k - 1];
                let jumped = self.fill(
                    at,
                    level,
                    &|point, _key| Ok(aim.contains(&cell_of(point)?)),
                    &|point| dist(point, *toward),
                    hops,
                    landed,
                    jumps,
                    false,
                )?;
                let Some(jumped) = jumped else {
                    self.cut = vec![(*a, *b), (*b, *a)];
                    return Ok(None);
                };
                nodes.extend(jumped.nodes);
                (level, at) = (jumped.level, jumped.end);
            }
            let last = k == count - 1;
            let mut piece: Vec<Point> = std::iter::once(at)
                .chain(py::slice_from(&piece, 1).iter().copied())
                .collect();
            if last {
                piece = short(&piece, estimate);
            }
            if piece.len() > 1 {
                piece = self.smoothed(&piece, level)?;
            }
            let Some(padded) = self.pad(&piece, level)? else {
                return Ok(None);
            };
            let corners = self.tidy(at, &padded.0, level)?;
            nodes.extend(expanded(at, &corners)?);
            (level, at) = (padded.1, corners.last().map_or(at, |&(point, _key)| point));
            if last {
                // The lattice's start is a goal by its place alone, as the player's is; this
                // one is walked into by the way's last key, and must face the goal so.
                let came = nodes
                    .iter()
                    .rev()
                    .map(|&(_point, key)| key)
                    .find(|&key| key != CROSS)
                    .unwrap_or(-1);
                let begun = at;
                let arrived = |point: Point, key: i64| {
                    goal(
                        point,
                        if key == -1 && dist(point, begun) < 1e-6 {
                            came
                        } else {
                            key
                        },
                    )
                };
                let mut reached = self.fill(
                    at,
                    level,
                    &arrived,
                    estimate,
                    &no_hops,
                    &not_landed,
                    &no_jumps,
                    false,
                )?;
                if reached.is_none() && self.spent >= SPEND && self.keep(at)? > RADIUS {
                    // A gap the body barely fits is walked only by rows that meet it near its
                    // middle (`Search.aside`). On Route 8 the last fill to a rock, laid 3 units
                    // off where it had been, looked at all it was let and found nothing, and P
                    // said "then can't continue"; from half a node over it took 350 nodes
                    // (sun_route8_pathfinding_glitch). Only for Lapras's body and Mudsdale's:
                    // on foot the lattice whole finds such a way, and the mesh's from half a
                    // node over said "17 north, 1 north, 1 northeast, 36 north, 39 northeast,
                    // 6 northwest, 5 north" for its "18 north, 44 north, 40 northeast"
                    // (sun_pokefinder_tutorial). A fill that ran out of ground, not of nodes,
                    // is left to the replan; and one ended where its rows start, half a node
                    // from the player, has walked nowhere.
                    reached = self
                        .fill(
                            at,
                            level,
                            &arrived,
                            estimate,
                            &no_hops,
                            &not_landed,
                            &no_jumps,
                            true,
                        )?
                        .filter(|reached| !reached.nodes.is_empty());
                }
                let Some(reached) = reached else {
                    self.stuck = Some((at, end));
                    return Ok(None);
                };
                nodes.extend(reached.nodes);
            }
        }
        Ok(Some(nodes))
    }
}

/// Each cell Mudsdale is on rough ground in (`AreaWalls.rough_cells`), with a pocket of its
/// patch's own, numbered down from -1: rough ground's edge stands inside it too, closing cells
/// across it, which Mudsdale rides over. On Route 12 those cells part each patch into many
/// pockets, and every way across one was left to the lattice whole: 8 s to Secluded Shore's
/// path (spike 346).
/// ponytail: a patch is one floor; read the floors of rough ground under a bridge, if one is
/// ever found. Python's `_patches`.
fn patches_of(walls: &AreaWalls) -> HashMap<Cell, i64> {
    let mut out: HashMap<Cell, i64> = HashMap::new();
    for (number, patch) in walls.roughs.iter().enumerate() {
        for &cell in patch.inside.iter().filter(|&&cell| walls.rough(cell)) {
            out.insert(cell, -1 - number as i64);
        }
    }
    out
}

/// The pockets of the cell's floors, its patch's for a cell of rough ground (`patches_of`).
/// Python's `_pockets`.
fn pockets_of(walls: &AreaWalls, patches: &HashMap<Cell, i64>, cell: Cell) -> Vec<i64> {
    match patches.get(&cell) {
        Some(&patch) => vec![patch],
        None => walls
            .pockets(cell)
            .into_iter()
            .map(|(_level, pocket)| pocket)
            .collect(),
    }
}

/// The area's open cells of each pocket drawn together into rectangles, east first, then
/// south; each joined to those of its pocket it shares a side with, and to those a ledge from it
/// drops into, or Lapras ridden into the shore lands on; and the jumps onto the water kept
/// apart (`Mesh`). Rough ground's cells are each patch's, closed or not (`patches_of`).
pub(crate) fn drawn(walls: &AreaWalls) -> Mesh {
    let patches = patches_of(walls);
    // Python's `defaultdict(set)`: its sets are only tested and sorted.
    let mut pockets: IndexMap<i64, HashSet<Cell>> = IndexMap::new();
    for cell in walls.cells() {
        for pocket in pockets_of(walls, &patches, cell) {
            pockets.entry(pocket).or_default().insert(cell);
        }
    }
    let mut rects: Vec<Rect> = Vec::new();
    for (&pocket, cells) in &pockets {
        let mut free = cells.clone();
        let mut sorted: Vec<Cell> = cells.iter().copied().collect();
        sorted.sort_by_key(|&(x, z)| (z, x));
        for (x, z) in sorted {
            if !free.contains(&(x, z)) {
                continue;
            }
            let mut east = x;
            while free.contains(&(east + 1, z)) {
                east += 1;
            }
            let mut south = z;
            while (x..east + 1).all(|i| free.contains(&(i, south + 1))) {
                south += 1;
            }
            for i in x..east + 1 {
                for j in z..south + 1 {
                    free.remove(&(i, j));
                }
            }
            rects.push((pocket, x, z, east, south));
        }
    }
    let mut owner: HashMap<(i64, Cell), usize> = HashMap::new();
    let mut by_cell: HashMap<Cell, Vec<usize>> = HashMap::new();
    for (i, &(pocket, west, north, east, south)) in rects.iter().enumerate() {
        for x in west..east + 1 {
            for z in north..south + 1 {
                owner.insert((pocket, (x, z)), i);
                by_cell.entry((x, z)).or_default().push(i);
            }
        }
    }
    let mut near: Vec<PySet> = rects.iter().map(|_rect| PySet::new()).collect();
    for (i, &(pocket, west, north, east, south)) in rects.iter().enumerate() {
        let sides = (west..east + 1)
            .map(|x| (x, north - 1))
            .chain((west..east + 1).map(|x| (x, south + 1)))
            .chain((north..south + 1).map(|z| (west - 1, z)))
            .chain((north..south + 1).map(|z| (east + 1, z)));
        for cell in sides {
            if let Some(&j) = owner.get(&(pocket, cell)) {
                near[i].add(j as i64);
            }
        }
    }
    let mut ledges: HashMap<(usize, usize), Vec<(Cell, Cell)>> = HashMap::new();
    for &(before, after) in walls.ledges.values() {
        for top in pockets_of(walls, &patches, before) {
            for bottom in pockets_of(walls, &patches, after) {
                let (a, b) = (owner.get(&(top, before)), owner.get(&(bottom, after)));
                if let (Some(&a), Some(&b)) = (a, b)
                    && a != b
                {
                    near[a].add(b as i64);
                    ledges.entry((a, b)).or_default().push((before, after));
                }
            }
        }
    }
    let mut boards: IndexMap<(usize, usize), Vec<(Cell, Cell)>> = IndexMap::new();
    for &(land, water) in &walls.shores {
        for dry in pockets_of(walls, &patches, land) {
            for wet in pockets_of(walls, &patches, water) {
                let (a, b) = (owner.get(&(dry, land)), owner.get(&(wet, water)));
                if let (Some(&a), Some(&b)) = (a, b)
                    && a != b
                {
                    boards.entry((a, b)).or_default().push((land, water));
                    near[b].add(a as i64);
                    ledges.entry((b, a)).or_default().push((water, land));
                }
            }
        }
    }
    Mesh {
        rects,
        near: near.iter().map(PySet::copy).collect(),
        ledges,
        owner: by_cell,
        boards,
        patches,
    }
}

/// One entry of the corridor's heap, `(guess, cost, i, finished)`, popped least first as
/// `heapq` pops its tuples.
struct Entry {
    guess: f64,
    cost: f64,
    rect: usize,
    finished: bool,
}

impl Entry {
    fn order(&self, other: &Self) -> Ordering {
        self.guess
            .partial_cmp(&other.guess)
            .unwrap_or(Ordering::Equal)
            .then(
                self.cost
                    .partial_cmp(&other.cost)
                    .unwrap_or(Ordering::Equal),
            )
            .then(self.rect.cmp(&other.rect))
            .then(self.finished.cmp(&other.finished))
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

/// The rectangles an A* walks from any of `starts` to any of `ends`, in cells, each entered
/// at the middle of the side it shares with the last (`_portal`), or else at its middle: of
/// `ends`, each with where in it the way ends and how far the goal is from there, the one whose
/// way on to the goal is the shortest: the first of them reached may lie `ROOM` cells to the
/// side of the goal.
fn corridor(
    rects: &[Rect],
    near: &Joins,
    starts: &[usize],
    ends: &IndexMap<usize, (Point, f64)>,
    start: Point,
    goal: Point,
) -> Option<Vec<usize>> {
    let mut spent: HashMap<usize, f64> = starts.iter().map(|&i| (i, 0.0)).collect();
    let mut entry: HashMap<usize, Point> = starts.iter().map(|&i| (i, start)).collect();
    let mut came: HashMap<usize, usize> = HashMap::new();
    let mut heap: BinaryHeap<Entry> = starts
        .iter()
        .map(|&i| Entry {
            guess: dist(start, goal),
            cost: 0.0,
            rect: i,
            finished: false,
        })
        .collect();
    while let Some(Entry {
        cost,
        rect: i,
        finished,
        ..
    }) = heap.pop()
    {
        if finished {
            let mut path = vec![i];
            while let Some(&before) = came.get(&path[path.len() - 1]) {
                path.push(before);
            }
            path.reverse();
            return Some(path);
        }
        if cost > spent[&i] {
            continue;
        }
        if let Some(&(at, left)) = ends.get(&i) {
            let whole = cost + dist(entry[&i], at) + left;
            heap.push(Entry {
                guess: whole,
                cost: whole,
                rect: i,
                finished: true,
            });
        }
        for j in near[i].iter() {
            let j = j as usize;
            let side = portal(rects[i], rects[j]);
            let mut middle = (
                (rects[j].1 + rects[j].3 + 1) as f64 / 2.0,
                (rects[j].2 + rects[j].4 + 1) as f64 / 2.0,
            );
            if let Some(((lx, lz), (rx, rz))) = side {
                middle = ((lx + rx) / 2.0 / CELL, (lz + rz) / 2.0 / CELL);
            }
            let step = cost + dist(entry[&i], middle);
            if step < spent.get(&j).copied().unwrap_or(f64::INFINITY) {
                spent.insert(j, step);
                came.insert(j, i);
                entry.insert(j, middle);
                heap.push(Entry {
                    guess: step + dist(middle, goal),
                    cost: step,
                    rect: j,
                    finished: false,
                });
            }
        }
    }
    None
}

/// The joins of the corridor `path` the line from `p` to `q` crosses, both ways; where it
/// stays in one rectangle, neither the way's first nor its last, that rectangle's every
/// join.
fn joins_along(
    rects: &[Rect],
    path: &[usize],
    near: &Joins,
    ends: &IndexMap<usize, (Point, f64)>,
    starts: &[usize],
    p: Point,
    q: Point,
) -> Result<Vec<(usize, usize)>> {
    let n = py::ceil(dist(p, q) / (PITCH / 2.0))?.max(1);
    let mut seen: Vec<usize> = Vec::new();
    for k in 0..n + 1 {
        let (x, z) = cell_of((
            p.0 + (q.0 - p.0) * k as f64 / n as f64,
            p.1 + (q.1 - p.1) * k as f64 / n as f64,
        ))?;
        let inside = path
            .iter()
            .copied()
            .find(|&i| rects[i].1 <= x && x <= rects[i].3 && rects[i].2 <= z && z <= rects[i].4);
        if let Some(inside) = inside
            && seen.last() != Some(&inside)
        {
            seen.push(inside);
        }
    }
    let mut cut: Vec<(usize, usize)> = seen
        .windows(2)
        .filter(|pair| {
            near[pair[0]].contains(pair[1] as i64) || near[pair[1]].contains(pair[0] as i64)
        })
        .map(|pair| (pair[0], pair[1]))
        .collect();
    if cut.is_empty()
        && seen.len() == 1
        && !ends.contains_key(&seen[0])
        && !starts.contains(&seen[0])
    {
        cut = near[seen[0]]
            .iter()
            .map(|j| (seen[0], j as usize))
            .collect();
    }
    let back: Vec<(usize, usize)> = cut.iter().map(|&(a, b)| (b, a)).collect();
    cut.extend(back);
    Ok(cut)
}

/// The side `a` shares with `b`, in world units, as (left, right) walking from `a` into
/// `b`, x east and z south; None where they share none.
fn portal(a: Rect, b: Rect) -> Option<(Point, Point)> {
    if a.3 + 1 == b.1 || b.3 + 1 == a.1 {
        let x = a.1.max(b.1) as f64 * CELL;
        let (north, south) = (a.2.max(b.2) as f64 * CELL, (a.4.min(b.4) + 1) as f64 * CELL);
        if north >= south {
            return None;
        }
        return Some(if b.1 > a.1 {
            ((x, north), (x, south))
        } else {
            ((x, south), (x, north))
        });
    }
    if a.4 + 1 == b.2 || b.4 + 1 == a.2 {
        let z = a.2.max(b.2) as f64 * CELL;
        let (west, east) = (a.1.max(b.1) as f64 * CELL, (a.3.min(b.3) + 1) as f64 * CELL);
        if west >= east {
            return None;
        }
        return Some(if b.2 > a.2 {
            ((east, z), (west, z))
        } else {
            ((west, z), (east, z))
        });
    }
    None
}

/// A side kept `keep` off each end; its middle where it is narrower than twice that.
fn narrowed(side: (Point, Point), keep: f64) -> (Point, Point) {
    let ((lx, lz), (rx, rz)) = side;
    let length = py::hypot(rx - lx, rz - lz);
    if length <= 2.0 * keep {
        let middle = ((lx + rx) / 2.0, (lz + rz) / 2.0);
        return (middle, middle);
    }
    let t = keep / length;
    (
        (lx + (rx - lx) * t, lz + (rz - lz) * t),
        (rx - (rx - lx) * t, rz - (rz - lz) * t),
    )
}

fn area2(a: Point, b: Point, c: Point) -> f64 {
    // With z south, the world is the mirror of the funnel's usual plane, y up.
    (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)
}

/// The way from `start` to `end` pulled tight through the sides it crosses, corner to
/// corner: the simple stupid funnel.
fn funnel(start: Point, end: Point, portals: &[(Point, Point)]) -> Vec<Point> {
    let mut sides: Vec<(Point, Point)> = vec![(start, start)];
    sides.extend_from_slice(portals);
    sides.push((end, end));
    let mut out = vec![start];
    let (mut apex, mut left, mut right) = (start, start, start);
    // Python's `at_apex` starts at 0 as well, and is never read before it is set again.
    let mut at_apex: usize;
    let (mut at_left, mut at_right) = (0, 0);
    let mut i = 1;
    while i < sides.len() {
        let (new_left, new_right) = sides[i];
        if area2(apex, right, new_right) <= 0.0 {
            if apex == right || area2(apex, left, new_right) > 0.0 {
                (right, at_right) = (new_right, i);
            } else {
                out.push(left);
                (apex, at_apex) = (left, at_left);
                (left, right) = (apex, apex);
                (at_left, at_right) = (at_apex, at_apex);
                i = at_apex + 1;
                continue;
            }
        }
        if area2(apex, left, new_left) >= 0.0 {
            if apex == left || area2(apex, right, new_left) < 0.0 {
                (left, at_left) = (new_left, i);
            } else {
                out.push(right);
                (apex, at_apex) = (right, at_right);
                (left, right) = (apex, apex);
                (at_left, at_right) = (at_apex, at_apex);
                i = at_apex + 1;
                continue;
            }
        }
        i += 1;
    }
    if out[out.len() - 1] != end {
        out.push(end);
    }
    out
}

/// Where in the corridor's last rectangle its way ends: as near the nearest goal as the body
/// stands in it.
fn end(rect: Rect, goals: &[Point]) -> Point {
    let (west, north) = (rect.1 as f64 * CELL, rect.2 as f64 * CELL);
    let (east, south) = ((rect.3 + 1) as f64 * CELL, (rect.4 + 1) as f64 * CELL);

    let within = |value: f64, low: f64, high: f64| -> f64 {
        if low > high {
            (low + high) / 2.0
        } else {
            less(more(value, low), high)
        }
    };

    // Python's `min` with a key, the first of the least.
    let off = |g: Point| dist(g, (within(g.0, west, east), within(g.1, north, south)));
    let (gx, gz) = goals
        .iter()
        .copied()
        .reduce(|best, g| if off(g) < off(best) { g } else { best })
        .expect("goals is not empty");
    (
        within(gx, west + RADIUS, east - RADIUS),
        within(gz, north + RADIUS, south - RADIUS),
    )
}

/// A fill's points from `start` as the corners of its runs, each run along one key, and a
/// corner wherever the walls bend one, pushing the body along them (`lattice.SLID`): drawn
/// straight from its start to its end, a run along a wall at a slant cut through it.
fn runs(start: Point, nodes: &[(Point, i64)]) -> Vec<Corner> {
    let mut out: Vec<Corner> = Vec::new();
    let mut before = start;
    for &(point, key) in nodes {
        match out.last_mut() {
            Some(last) if last.1 == key && on(before, last.0, point) => *last = (point, key),
            last => {
                if let Some(last) = last {
                    before = last.0;
                }
                out.push((point, key));
            }
        }
    }
    out
}

/// Whether `c` lies on along the line from `a` through `b`.
fn on(a: Point, b: Point, c: Point) -> bool {
    let (ux, uz, vx, vz) = (b.0 - a.0, b.1 - a.1, c.0 - b.0, c.1 - b.1);
    (ux * vz - uz * vx).abs() <= 1e-6 * py::hypot(ux, uz) * py::hypot(vx, vz)
}

/// `piece` up to where it first comes within `FINAL` of the goals by `estimate`; its first
/// point alone where that is already so. The estimate is a distance to a box, so along a line
/// it falls and then rises, and halving finds where it crosses.
pub(crate) fn short(piece: &[Point], estimate: &dyn Fn(Point) -> f64) -> Vec<Point> {
    if estimate(piece[0]) <= FINAL {
        return piece[..1].to_vec();
    }
    for (i, pair) in piece.windows(2).enumerate() {
        let (p, q) = (pair[0], pair[1]);
        if estimate(q) > FINAL {
            continue;
        }
        let (mut far, mut near) = (0.0, 1.0);
        for _ in 0..12 {
            let t = (far + near) / 2.0;
            if estimate((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)) <= FINAL {
                near = t;
            } else {
                far = t;
            }
        }
        let mut out = piece[..i + 1].to_vec();
        out.push((p.0 + (q.0 - p.0) * near, p.1 + (q.1 - p.1) * near));
        return out;
    }
    // `piece[:-1] or piece[:1]`.
    if piece.len() > 1 {
        piece[..piece.len() - 1].to_vec()
    } else {
        piece[..1].to_vec()
    }
}

/// A way's nodes without what it walks twice over: a leg followed at once by one straight
/// back along it leaves the one leg between its start and the other's end, whose nodes the two
/// have walked. The corridor goes by its rectangles, which the player need not cross, and to the
/// TV in Kukui's house it said "3 northeast, 2 north, 2 south, 5 east"
/// (us_kukui_catching_tutorial). Kept where the way ends so and `goal` would not take it ended
/// by the leg left: a step out and back to face a thing. A crossing or a jump is in no leg
/// looked at.
pub(crate) fn undoubled(
    nodes: &[(Point, i64)],
    goal: &dyn Fn(Point, i64) -> Result<bool>,
) -> Result<Vec<(Point, i64)>> {
    let last = |run: &[(Point, i64)]| run[run.len() - 1];
    let mut runs: Vec<Vec<(Point, i64)>> = vec![nodes[..1].to_vec()];
    for &node in &nodes[1..] {
        let before = (runs.len() > 1).then(|| last(&runs[runs.len() - 2]).0);
        let here = last(&runs[runs.len() - 1]);
        match before {
            Some(before)
                if node.1 != -1
                    && node.1 != CROSS
                    && here.1 == node.1
                    && dist(here.0, node.0) <= 1.5 * PITCH
                    && on(before, here.0, node.0) =>
            {
                let n = runs.len();
                runs[n - 1].push(node);
            }
            _ => runs.push(vec![node]),
        }
    }
    let count = runs.len();
    let mut out: Vec<Vec<(Point, i64)>> = Vec::new();
    for (at, run) in (1..).zip(runs) {
        out.push(run);
        while out.len() > 2 {
            let n = out.len();
            let (began, there, back) = (last(&out[n - 3]).0, &out[n - 2], &out[n - 1]);
            let ((turn, out_by), (end, back_by)) = (last(there), last(back));
            let (far, home) = (dist(began, turn), dist(turn, end));
            if out_by == CROSS
                || back_by == CROSS
                || py::modulo(out_by + 4, KEYS.len() as i64) != back_by
                || dist(began, there[0].0) > 1.5 * PITCH
                || dist(turn, back[0].0) > 1.5 * PITCH
                || (dist(began, end) - (far - home).abs()).abs() > 1e-3
            {
                break;
            }
            let mut left: Vec<(Point, i64)> = Vec::new();
            if far - home >= 1.0 {
                left.extend(
                    there
                        .iter()
                        .filter(|node| dist(began, node.0) < far - home - 1e-3),
                );
                left.push((end, out_by));
            } else if home - far >= 1.0 {
                left.extend(back.iter().filter(|node| dist(turn, node.0) > far + 1e-3));
            }
            if at == count {
                let by = last(if left.is_empty() { &out[n - 3] } else { &left }).1;
                if !goal(end, by)? {
                    break;
                }
            }
            out.truncate(n - 2);
            if !left.is_empty() {
                out.push(left);
            }
        }
    }
    Ok(out.into_iter().flatten().collect())
}

/// Corners from `start` as points no more than half a step apart, as the lattice's are.
fn expanded(start: Point, corners: &[Corner]) -> Result<Vec<(Point, i64)>> {
    let mut out: Vec<(Point, i64)> = Vec::new();
    let mut at = start;
    for &(point, key) in corners {
        let n = py::ceil(dist(at, point) / PITCH - 1e-9)?.max(1);
        for m in 1..n + 1 {
            out.push((
                (
                    at.0 + (point.0 - at.0) * m as f64 / n as f64,
                    at.1 + (point.1 - at.1) * m as f64 / n as f64,
                ),
                key,
            ));
        }
        at = point;
    }
    Ok(out)
}
