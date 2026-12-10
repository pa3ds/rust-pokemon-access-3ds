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
use crate::games::sm::field::walls::{AreaWalls, Level, Point, RADIUS, Side, Walls};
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
        &IndexMap::new(),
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
    ) -> Result<Option<Vec<(Point, i64)>>> {
        let answered = self.mesh.way(
            laid, bodies, walkable, goal, estimate, goals, crossings, hops, landed, jumps, surf,
        )?;
        *self.answered.borrow_mut() = Some(answered.clone());
        self.answers.borrow_mut().push(answered.clone());
        Ok(answered)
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
    let (laid, spy, search, _sides) = searched((2, 2));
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
    for (n, pair) in points.windows(2).enumerate() {
        assert!(
            laid.walked(pair[0], pair[1], FLOOR, &[], &|_point| Ok(true), n == 0)
                .unwrap()
                .is_some(),
            "{n}"
        );
    }
    // Round the wall's open end, east of x 750, and never through the closed row.
    assert!(points.iter().any(|&(x, _z)| x > 750.0 + RADIUS));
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
            &wet,
            shore,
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
    let search = Search::new(
        Lattice::new(
            (125.0, 125.0),
            FLOOR,
            0.0,
            Arc::new(Walls::new(&[], RADIUS).unwrap()),
            under,
        ),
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
    // The way that surfs found over the mesh; the one that does not, to set beside it, none.
    let answered: Vec<bool> = spy
        .answers
        .borrow()
        .iter()
        .map(|answer| answer.is_some())
        .collect();
    assert_eq!(answered, [false, true, false]);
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
