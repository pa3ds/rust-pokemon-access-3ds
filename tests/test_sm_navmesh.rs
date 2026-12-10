//! Sun's navigation mesh: an area's open cells drawn into rectangles, and P's way found over
//! them, the lattice walking what they do not (`sm.navmesh`).

use std::collections::HashSet;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncRefCell;
use crate::core::pathfind::{Box, Cell};
use crate::games::common::field::cross::Hops;
use crate::games::sm::lattice::{self, Body, Lattice, Point, Search, Walls};
use crate::games::sm::navmesh::{self, Navmesh, Ways};
use crate::games::sm::walls::{AreaWalls, Level, Side};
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
    )
    .unwrap();
    (Arc::new(walls), sides)
}

/// A mesh that keeps what it last answered.
struct Spy {
    mesh: Navmesh,
    answered: SyncRefCell<Option<Option<Vec<(Point, i64)>>>>,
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
    ) -> Result<Option<Vec<(Point, i64)>>> {
        let answered = self.mesh.way(
            laid, bodies, walkable, goal, estimate, goals, crossings, hops, landed, jumps,
        )?;
        *self.answered.borrow_mut() = Some(answered.clone());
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

#[test]
fn test_a_way_round_a_wall_is_found_over_the_mesh_and_walked_as_the_lattice_walks() {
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
            (125.0, 125.0),
            FLOOR,
            0.0,
            Arc::new(Walls::new(&sides).unwrap()),
            under.clone(),
        )
    };
    let spy = Arc::new(Spy {
        mesh: Navmesh::new(walls.clone()),
        answered: SyncRefCell::new(None),
    });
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
    );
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
        )
        .unwrap();
    let way = way.expect("a way");
    assert_eq!(way[way.len() - 1].cell, (2, 17));
    let answered = spy.answered.borrow().clone().expect("asked");
    let answered = answered.expect("answered");
    let points: Vec<Point> = answered.iter().map(|&(point, _key)| point).collect();
    // Python's walks over the search's own lattice, which `Search` owns here: one laid alike,
    // `walked` reading nothing a search keeps.
    let over = laid();
    for (n, pair) in points.windows(2).enumerate() {
        assert!(
            over.walked(pair[0], pair[1], FLOOR, &[], &|_point| Ok(true), n == 0)
                .unwrap()
                .is_some(),
            "{n}"
        );
    }
    // Round the wall's open end, east of x 750, and never through the closed row.
    assert!(points.iter().any(|&(x, _z)| x > 750.0 + lattice::RADIUS));
}
