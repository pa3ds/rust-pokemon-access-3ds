//! Sun's navigation mesh: an area's open cells drawn into rectangles, and P's way found over
//! them, the lattice walking what they do not (`sm.field.navmesh`).

use std::collections::HashSet;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncRefCell;
use crate::core::pathfind::{Box, Cell};
use crate::games::common::field::cross::Hops;
use crate::games::sm::field::lattice::{self, Body, Lattice, Search};
use crate::games::sm::field::navmesh::{self, Navmesh, Ways};
use crate::games::sm::field::walls::{self, AreaWalls, Level, Point, RADIUS, Ridden, Side, Walls};
use crate::py::{self, Result};

const SIDE: i64 = 20;
const FLOOR: Level = (0, 0);

/// A block 20 cells a side, closed along row 10 but for its five easternmost cells, with
/// the walls round the closed row.
fn area() -> (Arc<AreaWalls>, Vec<Side>) {
    let mut cells = vec![1u8; (SIDE * SIDE) as usize];
    for x in 0..15 {
        cells[(10 * SIDE + x) as usize] = 0;
    }
    let sides: Vec<Side> = vec![
        (0.0, 500.0, 750.0, 500.0, -10.0, 300.0),
        (750.0, 500.0, 750.0, 550.0, -10.0, 300.0),
        (0.0, 550.0, 750.0, 550.0, -10.0, 300.0),
    ];
    let walls = AreaWalls::with_faces(
        SIDE,
        IndexMap::from([((0, 0), cells)]),
        None,
        Vec::new(),
        &[],
        1.0,
        sides.clone(),
        Default::default(),
    )
    .unwrap();
    (Arc::new(walls), sides)
}

/// A mesh that keeps what it last answered, and every answer.
struct Spy {
    mesh: Navmesh,
    answered: SyncRefCell<Option<Option<Vec<(Point, i64)>>>>,
    answers: SyncRefCell<Vec<Option<Vec<(Point, i64)>>>>,
}

impl Spy {
    fn new(walls: Arc<AreaWalls>) -> Spy {
        Spy {
            mesh: Navmesh::new(walls),
            answered: SyncRefCell::new(None),
            answers: SyncRefCell::new(Vec::new()),
        }
    }
}

impl Ways for Spy {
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
        let answered = self.mesh.way(
            laid, bodies, walkable, goal, estimate, goals, crossings, hops, landed, jumps, surf,
            rocks,
        )?;
        *self.answered.borrow_mut() = Some(answered.clone());
        self.answers.borrow_mut().push(answered.clone());
        Ok(answered)
    }

    fn parted(
        &self,
        laid: &Lattice,
        goals: &[Point],
        crossings: &[(Point, Point)],
    ) -> Result<bool> {
        self.mesh.parted(laid, goals, crossings)
    }
}

fn cell_of(point: Point) -> Result<Cell> {
    Ok((py::floor(point.0 / 50.0)?, py::floor(point.1 / 50.0)?))
}

#[test]
fn test_every_open_cell_is_in_one_rectangle_and_no_closed_one_in_any() {
    let (walls, _sides) = area();
    let mesh = navmesh::drawn(&walls);
    let mut covered: Vec<Cell> = Vec::new();
    for &(_pocket, west, north, east, south) in &mesh.rects {
        for x in west..east + 1 {
            for z in north..south + 1 {
                covered.push((x, z));
            }
        }
    }
    covered.sort();
    let mut open: Vec<Cell> = walls
        .cells()
        .filter(|&cell| walls.open(cell) == Some(true))
        .collect();
    open.sort();
    assert_eq!(covered, open);
}

#[test]
fn test_the_last_stretch_is_left_to_the_lattice_where_it_first_comes_near_the_goal() {
    let estimate = |point: Point| py::hypot(point.0 - 1000.0, point.1);
    let piece = [(0.0, 0.0), (500.0, 0.0), (1000.0, 0.0)];
    let cut = navmesh::short(&piece, &estimate);
    assert_eq!(cut[..2], piece[..2]);
    assert!((cut[2].0 - (1000.0 - navmesh::FINAL)).abs() <= 1.0);
    assert_eq!(
        navmesh::short(&[(900.0, 0.0), (1000.0, 0.0)], &estimate),
        vec![(900.0, 0.0)]
    );
}

/// A search from the middle of the cell `start` over `area`, with the mesh it asks first;
/// Python's `laid` is the search's own lattice, which `Search` owns here, so the first is one
/// laid alike, `walked` reading nothing a search keeps.
fn searched(start: Cell) -> (Lattice, Arc<Spy>, Search, Vec<Side>) {
    let (walls, sides) = area();
    let under: lattice::Under = {
        let walls = walls.clone();
        Arc::new(move |point: Point| {
            let cell = cell_of(point)?;
            Ok(walls.open(cell).map(|_open| walls.under(cell)))
        })
    };
    let laid = || {
        Lattice::new(
            ((start.0 as f64 + 0.5) * 50.0, (start.1 as f64 + 0.5) * 50.0),
            FLOOR,
            0.0,
            Arc::new(Walls::new(&sides, RADIUS).unwrap()),
            under.clone(),
        )
    };
    let spy = Arc::new(Spy::new(walls.clone()));
    let search = Search::new(
        laid(),
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(|cell: Cell| ((cell.0 as f64 + 0.5) * 50.0, (cell.1 as f64 + 0.5) * 50.0)),
        0,
        0,
        IndexMap::new(),
        Some(spy.clone()),
        IndexMap::new(),
        None,
        IndexMap::new(),
    );
    (laid(), spy, search, sides)
}

#[test]
fn test_a_way_round_a_wall_is_found_over_the_mesh_and_walked_as_the_lattice_walks() {
    let (laid, spy, search, sides) = searched((2, 2));
    let way = search
        .find(
            &IndexSet::new(),
            &IndexSet::new(),
            Box {
                west: 0,
                north: 0,
                east: SIDE - 1,
                south: SIDE - 1,
            },
            (2, 2),
            &IndexMap::from([((2, 17), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let way = way.expect("a way");
    assert_eq!(way[way.len() - 1].cell, (2, 17));
    let answered = spy.answered.borrow().clone().expect("asked");
    let answered = answered.expect("answered");
    let points: Vec<Point> = answered.iter().map(|&(point, _key)| point).collect();
    // Each piece walked as the lattice walks a move: straight, or along a wall it pushes the body
    // out of (`lattice.SLIP`).
    let sides = Walls::new(&sides, RADIUS).unwrap();
    for (n, pair) in points.windows(2).enumerate() {
        assert!(
            laid.walked(pair[0], pair[1], FLOOR, &[], &|_point| Ok(true), n == 0)
                .unwrap()
                .is_some()
                || sides
                    .clear(pair[0], pair[1], FLOOR, RADIUS - lattice::SLIP)
                    .unwrap(),
            "{n}"
        );
    }
    // Round the wall's open end, east of x 750, and never through the closed row.
    assert!(points.iter().any(|&(x, _z)| x > 750.0 + RADIUS));
}

/// To the TV in Kukui's house the mesh said "3 northeast, 2 north, 2 south, 5 east"
/// (us_kukui_catching_tutorial): each leg walked back over leaves the difference. A last step
/// out and back stays where the thing is only faced so, and so does a way over a crossing.
#[test]
fn test_a_way_out_and_straight_back_is_the_leg_between() {
    const EAST: i64 = 2;
    const WEST: i64 = 6;
    const NORTH: i64 = 0;

    /// A way from (0, 0) of runs along a key, each so many half steps of 25 long.
    fn legs(runs: &[(i64, f64)]) -> Vec<(Point, i64)> {
        let mut out: Vec<(Point, i64)> = vec![((0.0, 0.0), -1)];
        for &(key, steps) in runs {
            let (dx, dz) = match key {
                EAST => (25.0, 0.0),
                WEST => (-25.0, 0.0),
                _ => (0.0, -25.0),
            };
            let ((x, z), whole) = (out[out.len() - 1].0, steps.ceil());
            out.extend((1..=whole as i64).map(|n| {
                let part = steps * n as f64 / whole;
                ((x + dx * part, z + dz * part), key)
            }));
        }
        out
    }

    /// The legs left, each its key and how many world units it walks; with `faced`, for a
    /// thing only the key faces.
    fn said(way: &[(Point, i64)], faced: Option<i64>) -> Vec<(i64, i64)> {
        let goal = |_point: Point, key: i64| Ok(faced.is_none_or(|faced| key == faced));
        let left = navmesh::undoubled(way, &goal).unwrap();
        let (end, aim) = (left[left.len() - 1].0, way[way.len() - 1].0);
        assert!(lattice::dist(end, aim) <= 1e-6);
        let mut moves = lattice::moves(&left);
        moves.push(((0.0, 0.0), lattice::Move::new(-1, -1, 0.0)));
        moves
            .windows(2)
            .filter(|pair| pair[1].1.leg != pair[0].1.leg && pair[0].1.key >= 0)
            .map(|pair| (pair[0].1.key, py::round(pair[0].1.along).unwrap()))
            .collect()
    }

    assert_eq!(
        said(&legs(&[(EAST, 20.0), (WEST, 70.0), (NORTH, 4.0)]), None),
        [(WEST, 1250), (NORTH, 100)]
    );
    assert_eq!(
        said(&legs(&[(EAST, 10.0), (WEST, 4.5), (NORTH, 4.0)]), None),
        [(EAST, 138), (NORTH, 100)]
    );
    let between = [(NORTH, 4.0), (EAST, 6.0), (WEST, 6.0), (NORTH, 4.0)];
    assert_eq!(said(&legs(&between), None), [(NORTH, 200)]);
    let last = legs(&[(NORTH, 4.0), (EAST, 2.0), (WEST, 2.0)]);
    assert_eq!(said(&last, None), [(NORTH, 100)]);
    assert_eq!(
        said(&last, Some(WEST)),
        [(NORTH, 100), (EAST, 50), (WEST, 50)]
    );
    let crossed = [
        ((0.0, 0.0), -1),
        ((25.0, 0.0), EAST),
        ((300.0, 0.0), lattice::CROSS),
        ((275.0, 0.0), WEST),
    ];
    assert_eq!(
        navmesh::undoubled(&crossed, &|_point, _key| Ok(true)).unwrap(),
        crossed
    );
}

/// The mesh goes up to a boulder it knows nothing of and back before going round it, and what
/// was left of the way once straightened went round the far side (sun_machamp_shove).
#[test]
fn test_a_way_that_doubles_back_is_the_lattices_to_find_where_boulders_stand() {
    let (laid, spy, _search, _sides) = searched((2, 2));
    let (x, z) = laid.start;
    let doubled = vec![
        ((x, z), -1),
        ((x - 25.0, z), 6),
        ((x, z), 2),
        ((x, z + 25.0), 4),
    ];
    navmesh::OVER.set(Some(doubled.clone()));
    let way = |rocks: bool| {
        let way = spy.mesh.way(
            &laid,
            &[],
            &|_point| Ok(true),
            &|_point, _key| Ok(true),
            &|_point| 0.0,
            &[(x, z + 500.0)],
            &[],
            &|_point| Ok(Vec::new()),
            &|_point| Ok(false),
            &|_point| Ok(Vec::new()),
            false,
            rocks,
        );
        way.unwrap()
    };
    let (found, rocky) = (way(false), way(true));
    navmesh::OVER.set(None);
    assert_eq!(found, Some(vec![doubled[0], doubled[3]]));
    assert_eq!(rocky, None);
}

/// Land north of row 9 and south of row 14, each row a shore, closed, and water between:
/// the mesh joins the land to the water by the jumps Lapras makes, onto it only for a way
/// that surfs (`AreaWalls.shores`), so a way across is not left to the lattice whole.
#[test]
fn test_a_way_across_water_is_found_over_the_mesh_only_by_a_way_that_surfs() {
    let mut cells = vec![1u8; (SIDE * SIDE) as usize];
    for x in 0..SIDE {
        cells[(9 * SIDE + x) as usize] = 0;
        cells[(14 * SIDE + x) as usize] = 0;
    }
    let wet: IndexMap<Cell, f64> = (0..SIDE)
        .flat_map(|x| (9..15).map(move |z| ((x, z), 0.0)))
        .collect();
    let shore: HashSet<Cell> = (0..SIDE).flat_map(|x| [9, 14].map(|z| (x, z))).collect();
    let walls = Arc::new(
        AreaWalls::with_faces(
            SIDE,
            IndexMap::from([((0, 0), cells)]),
            None,
            Vec::new(),
            &[],
            1.0,
            Vec::new(),
            Ridden {
                wet,
                shore,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let under: lattice::Under = {
        let walls = walls.clone();
        Arc::new(move |point: Point| Ok(Some(walls.under(cell_of(point)?))))
    };
    let mut ledges: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
    let mut boards: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
    for &(land, water) in &walls.shores {
        boards.entry(land).or_default().push(water);
        ledges.entry(water).or_default().push(land);
    }
    let spy = Arc::new(Spy::new(walls.clone()));
    // Python's test asks `parted` of the search's own lattice, which `Search` owns here: one laid
    // alike.
    let laid = || {
        Lattice::new(
            (125.0, 125.0),
            FLOOR,
            0.0,
            Arc::new(Walls::new(&[], RADIUS).unwrap()),
            under.clone(),
        )
    };
    let search = Search::new(
        laid(),
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(|cell: Cell| ((cell.0 as f64 + 0.5) * 50.0, (cell.1 as f64 + 0.5) * 50.0)),
        0,
        0,
        ledges,
        Some(spy.clone()),
        IndexMap::new(),
        None,
        boards,
    );
    let r#box = Box {
        west: 0,
        north: 0,
        east: SIDE - 1,
        south: SIDE - 1,
    };
    let goals = IndexMap::from([((2, 17), None)]);
    let find = |surf: bool| {
        search
            .find(
                &IndexSet::new(),
                &IndexSet::new(),
                r#box,
                (2, 2),
                &goals,
                false,
                &Hops::new(),
                None,
                surf,
            )
            .unwrap()
    };
    assert!(find(false).is_none());
    let way = find(true).expect("a way");
    assert_eq!(way[way.len() - 1].cell, (2, 17));
    // The way that surfs found over the mesh; the one that does not, to set beside it, not
    // looked for, the mesh joining no way on foot (`Navmesh.parted`).
    let answered: Vec<bool> = spy
        .answers
        .borrow()
        .iter()
        .map(|answer| answer.is_some())
        .collect();
    assert_eq!(answered, [false, true]);
    assert!(spy.parted(&laid(), &[(125.0, 875.0)], &[]).unwrap());
    assert!(!spy.parted(&laid(), &[(125.0, 375.0)], &[]).unwrap());
}

/// A side of `zigzag`'s block, in cells.
const ZIGZAG: i64 = 40;

/// A search from `start` over land north of row 6 and south of row 30, each row a shore,
/// and water between, crossed by walls along rows 12, 18 and 24, each open at one end, east,
/// west and east, with Lapras's body on the water; and the mesh it asks first.
fn zigzag(start: Point) -> (Arc<Spy>, Search) {
    let side = ZIGZAG;
    let mut cells = vec![1u8; (side * side) as usize];
    for x in 0..side {
        cells[(6 * side + x) as usize] = 0;
        cells[(30 * side + x) as usize] = 0;
    }
    let mut sides: Vec<Side> = Vec::new();
    for (row, west, east) in [(12, 0, 34), (18, 5, 39), (24, 0, 34)] {
        for x in west..east + 1 {
            cells[(row * side + x) as usize] = 0;
        }
        let (top, bottom) = (row as f64 * 50.0, (row + 1) as f64 * 50.0);
        let (from, to) = (west as f64 * 50.0, (east + 1) as f64 * 50.0);
        let end = if west == 0 { to } else { from };
        sides.extend([
            (from, top, to, top, -10.0, 300.0),
            (from, bottom, to, bottom, -10.0, 300.0),
            (end, top, end, bottom, -10.0, 300.0),
        ]);
    }
    let walls = Arc::new(
        AreaWalls::with_faces(
            side,
            IndexMap::from([((0, 0), cells)]),
            None,
            Vec::new(),
            &[],
            1.0,
            sides.clone(),
            Ridden {
                wet: (0..side)
                    .flat_map(|x| (6..31).map(move |z| ((x, z), 0.0)))
                    .collect(),
                shore: (0..side).flat_map(|x| [6, 30].map(|z| (x, z))).collect(),
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let under: lattice::Under = {
        let walls = walls.clone();
        Arc::new(move |point: Point| Ok(Some(walls.under(cell_of(point)?))))
    };
    let mut ledges: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
    let mut boards: IndexMap<Cell, Vec<Cell>> = IndexMap::new();
    for &(land, water) in &walls.shores {
        boards.entry(land).or_default().push(water);
        ledges.entry(water).or_default().push(land);
    }
    let wet: walls::Afloat = {
        let walls = walls.clone();
        Arc::new(move |p, q| Ok(walls.wet(cell_of(p)?) || walls.wet(cell_of(q)?)))
    };
    let lapras = Arc::new(Walls::new(&sides, 100.0).unwrap());
    let afloat = Walls::afloat(&sides, RADIUS, vec![(wet, lapras)]).unwrap();
    let spy = Arc::new(Spy::new(walls.clone()));
    let search = Search::new(
        Lattice::new(start, FLOOR, 0.0, Arc::new(afloat), under),
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(|cell: Cell| ((cell.0 as f64 + 0.5) * 50.0, (cell.1 as f64 + 0.5) * 50.0)),
        0,
        0,
        ledges,
        Some(spy.clone()),
        IndexMap::new(),
        None,
        boards,
    );
    (spy, search)
}

/// `search`'s way over a block of `side` cells from the cell `start` to `goal`, which Python's
/// tests write out each time: the cell it ends in.
fn ends_in(search: &Search, side: i64, start: Cell, goal: Cell, surf: bool) -> Cell {
    let way = search
        .find(
            &IndexSet::new(),
            &IndexSet::new(),
            Box {
                west: 0,
                north: 0,
                east: side - 1,
                south: side - 1,
            },
            start,
            &IndexMap::from([(goal, None)]),
            false,
            &Hops::new(),
            None,
            surf,
        )
        .unwrap()
        .expect("a way");
    way[way.len() - 1].cell
}

/// The way that surfs zigzags round the walls' ends, Lapras's 100 off them. Pulled round
/// them by the walker's 37, no fill came near enough a corner, and the way was left to the
/// lattice whole: on Route 15, whose water thin walls cross so, 10 s a way
/// (sun_sharpedo_jet).
#[test]
fn test_on_water_the_mesh_keeps_lapras_s_body_off_the_walls() {
    let (spy, search) = zigzag((125.0, 125.0));
    assert_eq!(ends_in(&search, ZIGZAG, (2, 2), (2, 35), true), (2, 35));
    let answers = spy.answers.borrow();
    assert!(answers[answers.len() - 1].is_some());
}

/// From a cell Lapras is called from, the way's first move is the jump: walked first to the
/// cell's middle, 22 units off on Route 15's pier, every way across the water began "1 east,
/// 1 southeast" (sun_sharpedo_jet).
#[test]
fn test_lapras_is_called_from_where_the_player_stands_in_the_cell_it_is_called_from() {
    let (spy, search) = zigzag((105.0, 280.0));
    assert_eq!(ends_in(&search, ZIGZAG, (2, 5), (2, 35), true), (2, 35));
    let answers = spy.answers.borrow();
    let answered = answers[answers.len() - 1].as_ref().expect("answered");
    let (landed, _jumped) = answered[1];
    assert!(landed.1 > 7.0 * 50.0);
}

/// Beside Hau'oli City's way out to Route 2 the player stands 10 cells north of the city's
/// blocks: with no rectangle within two cells, every way was left to the lattice whole, a
/// second and more each (spike 336). Further off than a block's side no pocket is
/// theirs, and the lattice finds the way as before.
#[test]
fn test_a_way_from_off_the_area_s_blocks_starts_in_the_nearest_rectangles() {
    let (_laid, spy, search, _sides) = searched((24, 2));
    let way = search
        .find(
            &IndexSet::new(),
            &IndexSet::new(),
            Box {
                west: 0,
                north: 0,
                east: 30,
                south: SIDE - 1,
            },
            (24, 2),
            &IndexMap::from([((2, 17), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let way = way.expect("a way");
    assert_eq!(way[way.len() - 1].cell, (2, 17));
    assert!(matches!(*spy.answered.borrow(), Some(Some(_))));
    let (_laid, far, search, _sides) = searched((45, 2));
    let way = search
        .find(
            &IndexSet::new(),
            &IndexSet::new(),
            Box {
                west: 0,
                north: 0,
                east: 50,
                south: SIDE - 1,
            },
            (45, 2),
            &IndexMap::from([((2, 17), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let way = way.expect("a way");
    assert_eq!(way[way.len() - 1].cell, (2, 17));
    // Python's `far.answered is None`: a slot read before it is set raises, so it was asked.
    assert!(matches!(*far.answered.borrow(), Some(None)));
}

/// A gap the body barely fits is walked only by rows that meet it near its middle. On
/// Route 8 the last fill to a rock, laid 3 units off where it had been, looked at all it was
/// let and found nothing, where from half a node over it took 350 nodes, and P said "then
/// can't continue" (sun_route8_pathfinding_glitch). Here the rows laid from the player find
/// nothing, as there: on the water they are tried again half a node over, and on foot the way
/// is left to the lattice whole, whose words the mesh's from half a node over were worse than
/// (sun_pokefinder_tutorial).
#[test]
fn test_lapras_s_last_fill_that_finds_nothing_is_tried_again_half_a_node_over() {
    navmesh::STUCK.set((vec![(125.0, 425.0), (425.0, 425.0)], Vec::new()));
    let (spy, search) = zigzag((125.0, 425.0));
    assert_eq!(ends_in(&search, ZIGZAG, (2, 8), (6, 8), true), (6, 8));
    let started = navmesh::STUCK.with_borrow(|(_stuck, started)| started.clone());
    assert_eq!(started[..2], [(125.0, 425.0), (125.0, 425.0)]);
    {
        let answers = spy.answers.borrow();
        let answered = answers[0].as_ref().expect("answered");
        // Walked along the rows half a node over, from where the player stands.
        assert_eq!(answered[0].0, (125.0, 425.0));
        assert_eq!(answered[1].0.1, 437.5);
    }
    // Where those rows' own start ends the way, they have walked nowhere: the lattice's way.
    let (spy, search) = zigzag((125.0, 425.0));
    assert_eq!(ends_in(&search, ZIGZAG, (2, 8), (2, 9), true), (2, 9));
    assert!(spy.answers.borrow()[0].is_none());
    // On foot, the lattice's way.
    let (_laid, afoot, search, _sides) = searched((8, 8));
    assert_eq!(ends_in(&search, SIDE, (8, 8), (12, 8), false), (12, 8));
    assert!(matches!(*afoot.answered.borrow(), Some(None)));
    navmesh::STUCK.set(Default::default());
}
