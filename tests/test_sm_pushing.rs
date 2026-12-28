//! Sun's pushing puzzles as their boulders stand now (`sm.field.pushing`), and the ways through them
//! (`sm.field.lattice.Search.push`), in the Ruins of Hope's as the ROM has it (spike 351).

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::pathfind::{self, Cell, EAST, NORTH, Step};
use crate::games::common::field::boulder::{Boulder, pushed_from};
use crate::games::common::field::ground::{Ground, STRENGTH};
use crate::games::common::field::guide::Guide;
use crate::games::common::field::things::{Field, Interactable, OBSTACLES};
use crate::games::sm::field::lattice::{Body, CELL, Lattice, Search};
use crate::games::sm::field::pushing::{FIRST, Pushing, boulder, start};
use crate::games::sm::field::walls::{Level, Point, RADIUS, Side, Walls};
use crate::games::sm::field::zones::{Puzzle, WALL_SQUARE};
use crate::py::{self, Result};

const BOULDER: i64 = 0xCC;
const STARTS: [(f64, f64); 3] = [(1150.0, 950.0), (1450.0, 1550.0), (1150.0, 2150.0)];

/// `HOPE`.
fn hope() -> Arc<Puzzle> {
    let squares = [
        [0, 0, 0],
        [0, 0, 0],
        [3, 1, 2],
        [0, 1, 0],
        [0, 3, 0],
        [0, 1, 0],
        [3, 1, 0],
        [0, 0, 0],
        [0, 0, 0],
    ];
    Arc::new(Puzzle {
        code: BOULDER,
        x: 1150.0,
        y: 0.0,
        z: 350.0,
        side: 300,
        squares: squares.map(|row| row.to_vec()).to_vec(),
    })
}

/// Whether the player can stand at a place of the Ruins of Hope's room, its walls rock.
fn walled(point: Point) -> Result<bool> {
    let hope = hope();
    let square = hope.square(point.0, point.1)?;
    Ok(square.is_some_and(|square| hope.kind(square) != Some(WALL_SQUARE)))
}

/// The puzzle with a boulder at each of `places`, and one in the hole at `dropped`.
fn standing(places: &[(f64, f64)], dropped: Option<(f64, f64)>) -> Pushing {
    let mut models: Vec<(f64, f64, f64)> = places.iter().map(|&(x, z)| (x, 0.0, z)).collect();
    models.extend(dropped.map(|(x, z)| (x, -296.0, z)));
    let hope = [hope()];
    let found = models
        .into_iter()
        .filter_map(|place| boulder(&hope, BOULDER, place).unwrap());
    Pushing::of(&hope, found.collect())
}

#[test]
fn test_a_model_is_a_boulder_only_drawn_as_the_puzzle_s_and_on_its_squares() {
    let at = |code: i64, x: f64, z: f64| boulder(&[hope()], code, (x, 0.0, z)).unwrap();
    assert_eq!(at(0xCB, 1150.0, 950.0), None);
    assert_eq!(at(BOULDER, 4000.0, 950.0), None);
    let one = at(BOULDER, 1150.0, 950.0).unwrap();
    assert_eq!(
        (one.square, one.moving(), one.dropped()),
        ((0, 2), false, false)
    );
    let on_its_way = at(BOULDER, 1150.0, 900.0).unwrap();
    assert!(on_its_way.moving());
    assert!(
        standing(&[(1150.0, 900.0)], None)
            .boulders(0)
            .unwrap()
            .moving
    );
}

/// The Ruins of Hope's three are 3001 to 3003 from the north (sun_machamp_shove), and the one
/// of Ultra Sun's area 284's second puzzle follows its first's two.
#[test]
fn test_a_boulder_s_number_says_where_it_starts_on_through_the_area_s_puzzles() {
    let hope = hope();
    let other = Arc::new(Puzzle {
        code: 0xCD,
        squares: vec![vec![0, 3]],
        ..(*hope).clone()
    });
    let puzzles = [hope.clone(), other.clone()];
    let starts: Vec<_> = (-1..5).map(|n| start(&puzzles, FIRST + n)).collect();
    let first = |square| Some((hope.clone(), square));
    assert_eq!(
        starts,
        [
            None,
            first((0, 2)),
            first((1, 4)),
            first((0, 6)),
            Some((other, (1, 0))),
            None
        ]
    );
    let middles: Vec<Point> = starts[..4]
        .iter()
        .flatten()
        .map(|(puzzle, square)| puzzle.middle(*square))
        .collect();
    assert_eq!(middles, STARTS);
}

#[test]
fn test_a_boulder_is_pushed_only_where_its_next_square_and_the_one_behind_it_are_free() {
    let pushes = |puzzles: &Pushing| -> Vec<Vec<(&'static str, bool)>> {
        let standing = puzzles.standing.iter();
        standing
            .map(|one| puzzles.pushes(one, 0, &walled).unwrap())
            .collect()
    };
    // The northwest one, the middle and the southwest.
    assert_eq!(
        pushes(&standing(&STARTS, None)),
        [
            [("north", false), ("south", false)],
            [("east", false), ("west", false)],
            [("north", false), ("south", false)],
        ]
    );
    // Under the hole, the one push north drops it in; against another, none moves it that way.
    let under = standing(&[(1150.0, 950.0), (1750.0, 1250.0), (1150.0, 1250.0)], None);
    assert_eq!(pushes(&under), [vec![], vec![("north", true)], vec![]]);
}

/// Mount Lanakila's in Ultra Sun: a wall square is where no boulder goes, and behind each of its
/// boulders one is open ground. They were said to be "immoveable" where P led the player to push
/// them (us_mount_lanakila_boulder_glitch). The player stands 275 behind a boulder's middle.
#[test]
fn test_a_boulder_is_pushed_from_a_wall_square_the_player_can_stand_in() {
    let puzzle = [Arc::new(Puzzle {
        squares: vec![vec![1, 3, 0, 1]],
        ..(*hope()).clone()
    })];
    let one = boulder(&puzzle, BOULDER, (1450.0, 0.0, 350.0))
        .unwrap()
        .unwrap();
    let asked: RefCell<Vec<Point>> = RefCell::new(Vec::new());
    let open = |point: Point| {
        asked.borrow_mut().push(point);
        Ok(true)
    };
    let puzzles = Pushing::of(&puzzle, vec![one.clone()]);
    assert_eq!(puzzles.pushes(&one, 0, &open).unwrap(), [("east", false)]);
    assert_eq!(*asked.borrow(), [(1175.0, 350.0)]);
    assert_eq!(puzzles.pushes(&one, 0, &|_point| Ok(false)).unwrap(), []);
}

#[test]
fn test_a_hole_is_open_until_a_boulder_lies_in_it_and_is_floor_then() {
    let open = standing(&STARTS, None);
    let squares: Vec<(i64, i64)> = open.holes.iter().map(|(_puzzle, square)| *square).collect();
    assert_eq!(squares, [(2, 2)]);
    let filled = standing(&STARTS[..2], Some((1750.0, 950.0)));
    assert_eq!(filled.holes, []);
    assert_eq!(filled.standing.len(), 2);
    assert!(filled.boulders(0).unwrap().holes.is_empty());
}

fn wall(ax: f64, az: f64, bx: f64, bz: f64) -> Side {
    (ax, az, bx, bz, -10.0, 300.0)
}

fn r#box(x: f64, z: f64) -> Body {
    Body {
        axes: Some(((1.0, 0.0), (0.0, 1.0))),
        halves: (150.0, 150.0),
        ..Body::new(x, z, 0.0)
    }
}

fn cell_of(point: Point) -> Result<Cell> {
    Ok((py::floor(point.0 / CELL)?, py::floor(point.1 / CELL)?))
}

fn at(point: Point) -> Cell {
    cell_of(point).unwrap()
}

/// Shift and P's ground in the Ruins of Hope's room, the player at its south end: walls round
/// the puzzle and round each wall square of it, a solid box for each boulder and open hole, and
/// `people` standing about.
fn room(puzzles: &Pushing, people: &[Body]) -> Ground {
    let floor: Level = (0, 0);
    let mut sides = vec![
        wall(1000.0, 0.0, 1000.0, 2900.0),
        wall(1900.0, 0.0, 1900.0, 2900.0),
        wall(1000.0, 0.0, 1900.0, 0.0),
        wall(1000.0, 2900.0, 1900.0, 2900.0),
    ];
    let mut shut: IndexSet<Cell> = (17..41)
        .flat_map(|x| (-3..61).map(move |z| (x, z)))
        .filter(|&(x, z)| !((20..38).contains(&x) && (0..58).contains(&z)))
        .collect();
    let hope = hope();
    for square in hope.squares_of(WALL_SQUARE) {
        let (x, z) = hope.middle(square);
        shut.extend(hope.cells(square, CELL).unwrap());
        let (west, north, east, south) = (x - 150.0, z - 150.0, x + 150.0, z + 150.0);
        sides.extend([
            wall(west, north, east, north),
            wall(west, south, east, south),
            wall(west, north, west, south),
            wall(east, north, east, south),
        ]);
    }
    let boulders = puzzles.boulders(0).unwrap();
    let mut rocks: IndexSet<Cell> = boulders.holes.iter().copied().collect();
    rocks.extend(boulders.standing.iter().flatten().copied());
    let stood: IndexSet<Cell> = people.iter().map(|one| at((one.x, one.z))).collect();
    let mut bodies: Vec<(Body, Cell)> = puzzles
        .bodies()
        .into_iter()
        .map(|(x, z)| (r#box(x, z), at((x - 149.0, z - 149.0))))
        .collect();
    bodies.extend(people.iter().map(|one| (one.clone(), at((one.x, one.z)))));
    let walls = |round: f64| Arc::new(Walls::new(&sides, round).unwrap());
    let search = Search::new(
        Lattice::new(
            START,
            floor,
            0.0,
            walls(RADIUS),
            Arc::new(move |_point| Ok(Some(vec![floor]))),
        ),
        bodies,
        rocks.union(&stood).copied().collect(),
        Arc::new(cell_of),
        Arc::new(|cell| ((cell.0 as f64 + 0.5) * CELL, (cell.1 as f64 + 0.5) * CELL)),
        0,
        0,
        IndexMap::new(),
        None,
        IndexMap::new(),
        None,
        IndexMap::new(),
    )
    .with_rocks(
        boulders.standing.clone(),
        puzzles.middles(0).unwrap(),
        Some(walls(100.0)),
    );
    shut.extend(rocks.iter().copied());
    shut.extend(stood);
    Ground {
        search: Some(Arc::new(search)),
        standing: shut,
        hm: true,
        cleared: rocks.into_iter().map(|cell| (cell, STRENGTH)).collect(),
        boulders: Arc::new(boulders),
        ..Ground::default()
    }
}

const START: Point = (1175.0, 2625.0);

/// `NORTH_END`.
fn north_end() -> IndexMap<Cell, Option<&'static str>> {
    IndexMap::from([((34, 2), None)])
}

/// The legs of a way that push a boulder.
fn shoves(ground: &Ground, way: &[Step]) -> Vec<(&'static str, i64)> {
    let (cells, pushed) = (pathfind::cells(way), ground.pushed(way));
    let placed: IndexMap<i64, String> = (1..cells.len() as i64)
        .map(|at| {
            let how = if pushed.contains(&at) {
                "Machamp Shove"
            } else {
                ""
            };
            (at, how.to_string())
        })
        .collect();
    let legs = pathfind::legs_with(&cells, None, None, Some(&placed)).unwrap();
    ground
        .legs(way, legs)
        .unwrap()
        .iter()
        .filter(|leg| !leg.how.is_empty())
        .map(|leg| (leg.direction, leg.steps))
        .collect()
}

/// From the south end to the north: the southwest boulder three squares north out of the way to
/// the middle one, that one east, and north twice into the hole, then over it.
#[test]
fn test_a_way_through_the_ruins_of_hope_pushes_their_boulders_and_goes_over_the_hole() {
    let ground = room(&standing(&STARTS, None), &[]);
    let way = ground
        .find(at(START), &north_end(), "", None, false, None)
        .unwrap()
        .expect("a way");
    assert_eq!(way[way.len() - 1].cell, (34, 2));
    assert_eq!(shoves(&ground, &way), [(NORTH, 18), (EAST, 6), (NORTH, 12)]);
    let states = ground.standings(&way);
    let pushed: Vec<i64> = states
        .windows(2)
        .filter(|pair| !Arc::ptr_eq(&pair[0], &pair[1]))
        .map(|pair| pair[0].done)
        .collect();
    assert_eq!(pushed, [0, 1, 2, 3, 4, 5]);
    let last = &states[states.len() - 1];
    let stood: HashSet<Cell> = last.boulders.iter().flatten().copied().collect();
    assert_eq!(last.shut, stood);
}

/// The push that drops the boulder in leaves the player at the hole's side, with nothing more to
/// walk: P said "Machamp Shove 6 north, then can't continue" (sun_machamp_shove).
#[test]
fn test_a_way_to_a_hole_a_push_fills_gets_there_where_the_push_leaves_the_player() {
    let places = [(1150.0, 950.0), (1150.0, 1250.0), (1750.0, 1250.0)];
    let ground = room(&standing(&places, None), &[]);
    let hole = Interactable {
        size: (6, 6),
        ..Interactable::new(OBSTACLES, "hole", (32, 16))
    };
    let goals = ground.goals(&hole).unwrap();
    let way = ground
        .find(at(START), &goals, "", Some(&hole), false, None)
        .unwrap()
        .expect("a way");
    assert!(goals.contains_key(&way[way.len() - 1].cell));
    assert_eq!(shoves(&ground, &way), [(NORTH, 6)]);
}

/// `ground` with the boulder standing in `cells` none a push moves, nor a move clears.
fn beside(ground: &Ground, cells: &HashSet<Cell>) -> Ground {
    Ground {
        boulders: Arc::new(ground.boulders.without(cells)),
        cleared: ground
            .cleared
            .iter()
            .filter(|(cell, _move)| !cells.contains(*cell))
            .map(|(&cell, &r#move)| (cell, r#move))
            .collect(),
        ..ground.clone()
    }
}

/// The middle boulder is no wall the pushes move when it is what the way leads to, and is stood
/// behind on its middle line all the same: one begun 50 off it moved nothing (spike 351).
#[test]
fn test_a_way_to_a_boulder_past_others_ends_on_the_line_it_is_pushed_along() {
    let ground = room(&standing(&STARTS, None), &[]);
    let item = Interactable {
        size: (6, 6),
        move_model: true,
        pushes: Some(vec![(EAST, false), ("west", false)]),
        ..Interactable::new(OBSTACLES, "object", (26, 28))
    };
    let middle = beside(&ground, &item.cells().into_iter().collect());
    let goals: IndexMap<Cell, Option<&'static str>> = middle
        .goals(&item)
        .unwrap()
        .into_iter()
        .filter(|(_cell, way)| *way == Some(EAST))
        .collect();
    let way = middle
        .find(at(START), &goals, "", Some(&item), false, None)
        .unwrap()
        .expect("a way");
    assert_eq!(shoves(&middle, &way), [(NORTH, 18)]);
    assert!(goals.contains_key(&way[way.len() - 1].cell));
    // Nor is another pushed into it: nothing leads to the northwest one's south side.
    let cells: Boulder = (20..26)
        .flat_map(|x| (16..22).map(move |z| (x, z)))
        .collect();
    let behind = beside(&ground, &cells.iter().copied().collect());
    let goals = pushed_from(&cells, NORTH, 3)
        .unwrap()
        .into_iter()
        .map(|cell| (cell, Some(NORTH)))
        .collect();
    let way = behind.find(at(START), &goals, "", None, false, None);
    assert!(way.unwrap().is_none());
}

/// A body shuts cells the way keeps to beside its own, so whoever stands within a cell or two of
/// the way is asked after: the first may be walked round, the second fills the passage.
#[test]
fn test_only_somebody_whose_body_shuts_the_way_is_in_it_not_one_it_passes() {
    let passed = Body::new(1240.0, 2400.0, 40.0);
    let filling = Body::new(1230.0, 1500.0, 160.0);
    let people = [("passed", &passed), ("filling", &filling)].map(|(name, one)| Interactable {
        move_model: true,
        ..Interactable::new("people", name, at((one.x, one.z)))
    });
    let item = Interactable::new("exits", "path", (34, 2));
    let ground = room(&standing(&[], None), &[passed, filling]);
    let goals = ground.goals(&item).unwrap();
    let way = ground.find(at(START), &goals, "", Some(&item), false, None);
    assert!(way.unwrap().is_none());
    let mut interactables = people.to_vec();
    interactables.push(item.clone());
    let r#where = Field {
        interactables,
        ..Field::new(0, at(START))
    };
    let through = Guide::through(&r#where, &item, &ground, "", &HashSet::new(), true)
        .unwrap()
        .expect("a way through");
    assert_eq!(through.3.as_ref(), Some(&people[1]));
}

/// One boulder behind another in the west passage, the third gone: neither moves, and nothing
/// fills the hole in the east one.
#[test]
fn test_no_way_is_found_where_no_push_opens_one() {
    let ground = room(&standing(&[(1150.0, 950.0), (1150.0, 1250.0)], None), &[]);
    let way = ground.find(at(START), &north_end(), "", None, false, None);
    assert!(way.unwrap().is_none());
}
