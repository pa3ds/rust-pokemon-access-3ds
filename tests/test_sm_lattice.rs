//! Sun's lattice of the pad's ways: walls kept a body's radius off, bodies walked round by their
//! shapes, legs counted in the game's steps, rounded up (`sm.field.lattice`).

use std::collections::HashSet;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::pathfind::{self, Box, Cell, EAST, Leg, NORTH};
use crate::games::common::field::cross::{Crossings, Hops};
use crate::games::common::field::ground::{Ground, ROCK_SMASH};
use crate::games::common::field::things::{Interactable, OBSTACLES, TELEPORTER};
use crate::games::common::field::traversal::Traversal;
use crate::games::sm::field::castle::{PANEL, Pad};
use crate::games::sm::field::lattice::{self, Balls, Body, Lattice, Move, Search};
use crate::games::sm::field::walls::{self, Level, Point, RADIUS, Side, Walls};
use crate::py::{self, Result};

const FLOOR: Level = (0, 0);
const OPEN: Box = Box {
    west: -100,
    north: -100,
    east: 100,
    south: 100,
};

fn r#box(west: i64, north: i64, east: i64, south: i64) -> Box {
    Box {
        west,
        north,
        east,
        south,
    }
}

fn wall(ax: f64, az: f64, bx: f64, bz: f64) -> Side {
    (ax, az, bx, bz, -10.0, 300.0)
}

fn laid(sides: &[Side], start: Point, up: f64) -> Lattice {
    Lattice::new(
        start,
        FLOOR,
        up,
        Arc::new(Walls::new(sides, RADIUS).unwrap()),
        Arc::new(|_point| Ok(Some(vec![FLOOR]))),
    )
}

/// `laid(sides)`: Python's `start` and `up` default to (25.0, 25.0) and 0.0.
fn laid_at(sides: &[Side]) -> Lattice {
    laid(sides, (25.0, 25.0), 0.0)
}

fn cell_of(point: Point) -> Result<Cell> {
    Ok((py::floor(point.0 / 50.0)?, py::floor(point.1 / 50.0)?))
}

fn centre(cell: Cell) -> Point {
    ((cell.0 as f64 + 0.5) * 50.0, (cell.1 as f64 + 0.5) * 50.0)
}

/// Python's `bodies`, `lean` and `turn` default to none, 0 and 0.
fn search(over: Lattice, bodies: Vec<(Body, Cell)>, lean: i64, turn: i64) -> Search {
    Search::new(
        over,
        bodies,
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(centre),
        turn,
        lean,
        IndexMap::new(),
        None,
        IndexMap::new(),
        None,
        IndexMap::new(),
    )
}

fn plain(over: Lattice) -> Search {
    search(over, Vec::new(), 0, 0)
}

fn cells(cells: &[Cell]) -> IndexSet<Cell> {
    cells.iter().copied().collect()
}

fn goals(goals: &[(Cell, Option<&'static str>)]) -> IndexMap<Cell, Option<&'static str>> {
    goals.iter().copied().collect()
}

fn walled(west: f64, north: f64, east: f64, south: f64) -> [Side; 4] {
    [
        wall(west, north, east, north),
        wall(west, south, east, south),
        wall(west, north, west, south),
        wall(east, north, east, south),
    ]
}

/// The way from the start to `goals` by a search keeping round `pads`, its legs said.
fn led(over: Lattice, pads: Vec<Pad>, stepped: &[Cell], goal: Cell) -> Option<Vec<String>> {
    let found = plain(over).with_pads(pads, Balls::new());
    let steps = found
        .find(
            &cells(&[]),
            &cells(stepped),
            OPEN,
            (0, 0),
            &goals(&[(goal, None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()?;
    let legs = found.legs(&steps, &[]).unwrap().unwrap_or_default();
    Some(legs.iter().map(Leg::to_string).collect())
}

fn move_of(r#move: pathfind::Moved) -> Move {
    Move::of(r#move)
}

/// Route 12's, in a passage a cell wide: its body leaves next to nothing of the cell beside it,
/// and a way ends as near as A takes it, not in that cell. To a rock the other side of the cell the
/// ball is nothing, as in Vast Poni Canyon.
#[test]
fn test_a_ball_in_a_passage_is_come_to_wherever_the_way_begins() {
    let (ball, cell) = ((25.0, -250.1), (0, -6));
    for off in (0..25).step_by(5) {
        let over = || {
            let start = (25.0, 25.0 + off as f64);
            laid(&walled(-25.0, -500.0, 75.0, 200.0), start, 0.0)
        };
        let find = |found: Search, standing: &[Cell]| {
            found
                .find(
                    &cells(standing),
                    &cells(&[]),
                    OPEN,
                    (0, 0),
                    &goals(&[((0, -5), Some(NORTH))]),
                    false,
                    &Hops::new(),
                    None,
                    false,
                )
                .unwrap()
        };
        let bodies = vec![(Body::new(ball.0, ball.1, 30.0), cell)];
        let balls = Balls::from([(((0, -5), NORTH), (ball, 92.0))]);
        let way = find(
            search(over(), bodies, 0, 0).with_pads(Vec::new(), balls),
            &[cell],
        );
        assert_eq!(way.expect("a way").last().unwrap().cell, (0, -5), "{off}");
        let balls = Balls::from([(((0, -5), EAST), ((-300.0, -225.0), 92.0))]);
        let way = find(plain(over()).with_pads(Vec::new(), balls), &[]);
        assert!(way.is_some());
    }
}

#[test]
fn test_a_passage_wider_than_the_body_is_walked_and_a_narrower_one_is_not() {
    // Two walls running north from z 0, 100 apart and then 70 apart, the body 74 across.
    for (apart, through) in [(100.0, true), (70.0, false)] {
        let (west, east) = (25.0 - apart / 2.0, 25.0 + apart / 2.0);
        let over = laid(
            &[
                wall(west, -400.0, west, -50.0),
                wall(east, -400.0, east, -50.0),
                wall(-400.0, -50.0, west, -50.0),
                wall(east, -50.0, 400.0, -50.0),
            ],
            (25.0, 25.0),
            0.0,
        );
        // Kept to ten steps round, a search that finds nothing ends soon.
        let way = plain(over)
            .find(
                &cells(&[]),
                &cells(&[]),
                r#box(-10, -10, 10, 10),
                (0, 0),
                &goals(&[((0, -6), None)]),
                false,
                &Hops::new(),
                None,
                false,
            )
            .unwrap();
        assert_eq!(way.is_some(), through, "{apart}");
    }
}

/// The player stands inside the box round goals along two sides of them, walled off: the way
/// to the water along the line to Melemele Sea ended where they stood, "no path".
#[test]
fn test_a_way_that_falls_short_ends_nearest_one_goal_and_not_the_box_round_them_all() {
    let over = laid(
        &[
            wall(-400.0, -200.0, 400.0, -200.0),
            wall(-400.0, -200.0, -400.0, 400.0),
        ],
        (25.0, 25.0),
        0.0,
    );
    let (north, west) = ((-12..1).map(|x| (x, -10)), (-10..8).map(|z| (-12, z)));
    let goals: IndexMap<Cell, Option<&'static str>> =
        north.chain(west).map(|cell| (cell, None)).collect();
    let way = plain(over)
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-7, -7, 7, 7),
            (0, 0),
            &goals,
            true,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let way = way.expect("a way");
    assert!(way.len() > 1);
    let (x, z) = way[way.len() - 1].cell;
    // Up to a wall, the body's radius off it.
    assert!(x == -7 || z == -4, "({x}, {z})");
}

/// The coloured tiles and the way on in Team Rocket's Castle; and never into a statue's sight,
/// though one of a thing's places lies in it: P led from beside one statue through its sight to
/// a place the next is talked to from.
#[test]
fn test_a_way_goes_round_floor_that_does_something_but_to_it() {
    let sight = Pad::new(25.0, -225.0, 50.0, 50.0);
    let tile = Pad {
        round: true,
        ..sight
    };
    for (pad, places, crosses) in [
        (tile, vec![(0, -10)], false),
        (tile, vec![(0, -5)], true),
        (sight, vec![(0, -10)], false),
        (sight, vec![(0, -5), (0, -10)], false),
    ] {
        let over = laid_at(&walled(-400.0, -600.0, 400.0, 200.0));
        let found = plain(over).with_pads(vec![pad], Balls::new());
        let way = found
            .find(
                &cells(&[]),
                &cells(&[]),
                OPEN,
                (0, 0),
                &places.into_iter().map(|cell| (cell, None)).collect(),
                false,
                &Hops::new(),
                None,
                false,
            )
            .unwrap()
            .expect("a way");
        assert_eq!(way.iter().any(|step| step.cell == (0, -5)), crosses);
    }
}

/// The last teleporter of the last room of statues: walked onto beside the sight across its
/// middle, the player was seen all the same.
#[test]
fn test_a_panel_a_statue_looks_across_is_not_led_to_by_its_rim() {
    let panel = Pad {
        round: true,
        ..Pad::new(25.0, -225.0, PANEL, PANEL)
    };
    for (middle, led_to) in [(25.0, false), (125.0, true)] {
        let over = laid_at(&walled(-400.0, -600.0, 400.0, 200.0));
        let pads = vec![panel, Pad::new(middle, -225.0, 15.0, 200.0)];
        let way = led(over, pads, &[(0, -5)], (0, -5));
        assert_eq!(way.is_some(), led_to);
    }
}

/// A tile across a passage carries the way to where it lets the player go, and past it nothing
/// is reached, not even a goal its rim is beside.
#[test]
fn test_a_spin_tile_is_a_push_of_the_way_and_never_crossed_or_ended_on() {
    let spin = Pad {
        lands: Some((300.0, 1000.0)),
        pushes: true,
        ..Pad::new(300.0, 0.0, 50.0, 50.0)
    };
    let sides = [
        walled(-200.0, -60.0, 800.0, 60.0),
        walled(100.0, 800.0, 900.0, 1200.0),
    ]
    .concat();
    let way = |goal: Cell| led(laid_at(&sides), vec![spin], &[], goal);

    let pushed = way((12, 20)).expect("a way");
    let pushes: Vec<bool> = pushed
        .iter()
        .map(|leg| leg.starts_with("arrow pushes"))
        .collect();
    assert_eq!(pushes, [false, true, false]);
    assert!(pushed[1].ends_with("south") && pushed[2].ends_with("east"));
    assert_eq!(way((9, 0)), None);
}

/// Beside a statue's sight a way 13 off is one, where there is none further off. Beside a tile
/// it is not: between two of them P led the player onto one, and they were pushed out of the
/// room.
#[test]
fn test_no_way_is_squeezed_past_a_spin_tile() {
    for (pushes, led_past) in [(false, true), (true, false)] {
        let over = laid_at(&walled(-200.0, -60.0, 800.0, 100.0));
        let pad = Pad {
            lands: pushes.then_some((300.0, 1000.0)),
            pushes,
            ..Pad::new(300.0, 0.0, 50.0, 50.0)
        };
        let way = led(over, vec![pad], &[], (12, 0));
        assert_eq!(way.is_some(), led_past);
    }
}

/// The ball of the castle's last room of spin tiles: every way to it ends in the push onto the
/// panel to the next room, whose panel there leads back onto it. Not where that panel leads
/// nowhere back, nor to the panel itself, nor where a way needs it not.
#[test]
fn test_a_way_goes_out_of_the_room_by_a_panel_and_back_where_nothing_else_does() {
    let place = (300.0, 1000.0);
    let spin = Pad {
        lands: Some(place),
        pushes: true,
        ..Pad::new(300.0, 0.0, 50.0, 50.0)
    };
    let way = |over: Lattice, goal: Cell, back: bool, pads: &[Pad]| {
        let panel = Pad {
            round: true,
            back,
            ..Pad::new(place.0, place.1, PANEL, PANEL)
        };
        led(over, [&[panel], pads].concat(), &[(6, 20)], goal)
    };

    let out = "through the teleporter and back";
    let outs = |way: &[String]| -> Vec<bool> { way.iter().map(|leg| leg == out).collect() };
    let sides = [
        walled(-200.0, -60.0, 800.0, 60.0),
        walled(200.0, 700.0, 900.0, 1100.0),
    ]
    .concat();
    let pushed = way(laid_at(&sides), (12, 20), true, &[spin]).expect("a way");
    assert_eq!(outs(&pushed), [false, false, true, false]);
    assert_eq!(way(laid_at(&sides), (12, 20), false, &[spin]), None);
    let onto = way(laid_at(&sides), (6, 20), true, &[spin]).expect("a way");
    assert_eq!(outs(&onto), [false, false]);

    let over = laid(&walled(-200.0, 940.0, 800.0, 1060.0), (0.0, 1000.0), 0.0);
    let walked = way(over, (12, 20), true, &[]).expect("a way");
    assert_eq!(outs(&walked), [false, true, false]);
    let over = laid(&walled(-200.0, 700.0, 800.0, 1060.0), (0.0, 1000.0), 0.0);
    let round_it = way(over, (12, 20), true, &[]).expect("a way");
    assert!(!round_it.iter().any(|leg| leg == out));
}

/// The largest room of the castle: a panel fills the passage, and the way past it is out by it
/// and in again, off the other panel and back onto it.
#[test]
fn test_a_warp_panel_carries_the_way_and_one_put_down_on_is_walked_off() {
    let (first, second) = ((300.0, 0.0), (300.0, 1000.0));
    let panel = |at: Point, lands: Point| Pad {
        round: true,
        lands: Some(lands),
        ..Pad::new(at.0, at.1, PANEL, PANEL)
    };
    let pads = [panel(first, second), panel(second, first)];
    let sides = [
        walled(-200.0, -100.0, 800.0, 100.0),
        walled(100.0, 800.0, 500.0, 1200.0),
    ]
    .concat();
    let way =
        |goal: Cell| led(laid_at(&sides), pads.to_vec(), &[(6, 0), (6, 20)], goal).expect("a way");

    let (beside, past) = (way((8, 22)), way((12, 0)));
    assert_eq!(beside[1], TELEPORTER);
    assert!(!beside[2..].iter().any(|leg| leg == TELEPORTER));
    assert_eq!(past.iter().filter(|leg| *leg == TELEPORTER).count(), 2);
    assert!(past.last().unwrap().ends_with("east"));
}

fn passage(start: Point) -> Lattice {
    // A passage 80 across, the body 74, its middle at x 37.5, from z 0 north: the player's rows
    // at x 25 and 50 each come 9.5 too near a wall, the rows half a node over run down its middle.
    let (west, east) = (-2.5, 77.5);
    laid(
        &[wall(west, -400.0, west, 0.0), wall(east, -400.0, east, 0.0)],
        start,
        0.0,
    )
}

#[test]
fn test_a_player_wedged_in_a_passage_walks_out_along_the_rows_half_a_node_over() {
    // Standing in it at x 25, as in a Pokémon Center's doorway: their rows go nowhere past the
    // first move.
    let found = plain(passage((25.0, -125.0)));
    let way = found
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-10, -10, 10, 10),
            (0, -3),
            &goals(&[((0, -6), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert!(found.lattice().looked() as i64 <= lattice::WEDGED);
    // Said from where the player stands.
    assert_eq!(
        found.legs(&way, &[]).unwrap(),
        Some(vec![Leg::new(NORTH, 3, way.len() as i64 - 1)])
    );
}

#[test]
fn test_a_passage_the_player_s_rows_miss_from_outside_it_is_not_searched_again() {
    // South of it in the open, the rows half a node over would walk it; searched wherever the
    // player's own reached no goal, they doubled every "no path". The open ground here, under
    // 2,000 nodes, stands for a city's. The player's own rows go into the passage only as its
    // walls push them, which this keeps from them.
    lattice::WEDGED_NOW.with(|wedged| wedged.set(100));
    lattice::SLID_NOW.with(|slid| slid.set(f64::INFINITY));
    let way = plain(passage((25.0, 25.0)))
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-10, -10, 10, 10),
            (0, 0),
            &goals(&[((0, -6), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    lattice::WEDGED_NOW.with(|wedged| wedged.set(lattice::WEDGED));
    lattice::SLID_NOW.with(|slid| slid.set(lattice::SLID));
    assert!(way.is_none());
}

#[test]
fn test_a_player_wedged_walks_out_whatever_a_wider_ground_s_search_looked_at() {
    // The passage with a gap in its west wall beside the player, onto open ground: with the
    // gap's cells walked onto, a doorway's, their own rows go nowhere; with them crossed, as a
    // way out of a door is looked for, they walk the open ground. After that search every way
    // in the listing was found without the rows half a node over, and the way north was not
    // (us_pokemon_center_pathfinding_glitch).
    lattice::WEDGED_NOW.with(|wedged| wedged.set(50));
    let (west, east) = (-2.5, 77.5);
    let over = laid(
        &[
            wall(west, -400.0, west, -175.0),
            wall(west, -75.0, west, 0.0),
            wall(east, -400.0, east, 0.0),
        ],
        (25.0, -125.0),
        0.0,
    );
    let found = plain(over);
    let r#box = r#box(-10, -10, 10, 10);
    let out = found
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box,
            (0, -3),
            &goals(&[((-8, -3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(out.is_some());
    assert!(found.lattice().looked() as i64 > 50);
    let doorway: Vec<Cell> = (-10..11).map(|z| (-1, z)).collect();
    let north = found
        .find(
            &cells(&[]),
            &cells(&doorway),
            r#box,
            (0, -3),
            &goals(&[((0, -6), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    lattice::WEDGED_NOW.with(|wedged| wedged.set(lattice::WEDGED));
    assert!(north.is_some());
}

#[test]
fn test_a_way_keeps_a_body_s_radius_and_its_own_off_a_person() {
    // Someone 40 round stands straight north, three steps off: the way goes round them, never
    // within the two radii, 77, of their middle.
    let person = Body::new(25.0, -125.0, 40.0);
    let over = laid_at(&[]);
    let found = over
        .search(
            std::slice::from_ref(&person),
            &|_point| Ok(true),
            &|point, _key| Ok(cell_of(point)? == (0, -5)),
            &|point| {
                let dist = py::hypot(point.0 - 25.0, point.1 + 225.0) - 25.0;
                if dist > 0.0 { dist } else { 0.0 }
            },
            None,
            &|_point| Ok(Vec::new()),
            &[],
            &|_point| Ok(false),
            &|_point| Ok(Vec::new()),
            lattice::LIMIT,
        )
        .unwrap();
    let found = found.expect("a way");
    let points: Vec<Point> = found.iter().map(|&(point, _move)| point).collect();
    assert!(
        points
            .windows(2)
            .all(|pair| person.apart(pair[0], pair[1]) >= RADIUS)
    );
}

#[test]
fn test_a_box_is_walked_round_by_its_turned_shape() {
    // A box turned 45 degrees, its sides 40 out from its middle along each axis.
    let half = 0.5f64.sqrt();
    let r#box = Body {
        axes: Some(((half, half), (-half, half))),
        halves: (40.0, 40.0),
        ..Body::new(0.0, 0.0, 0.0)
    };
    assert!(r#box.apart((0.0, -100.0), (0.0, -60.0)) > 0.0);
    assert_eq!(r#box.apart((-100.0, 0.0), (100.0, 0.0)), 0.0);
    // Its corner points north, 56.6 from its middle.
    let apart = r#box.apart((0.0, -100.0), (0.0, -100.0));
    assert!((apart - (100.0 - 40.0 * 2f64.sqrt())).abs() <= 1e-6);
}

#[test]
fn test_a_player_pressed_against_a_wall_can_walk_off_it() {
    // The player stands 30 from a wall to the north, nearer than their radius.
    let over = laid(&[wall(-400.0, -5.0, 400.0, -5.0)], (25.0, 25.0), 0.0);
    let way = plain(over)
        .find(
            &cells(&[]),
            &cells(&[]),
            OPEN,
            (0, 0),
            &goals(&[((0, 3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(way.is_some());
}

#[test]
fn test_legs_are_counted_in_steps_rounded_up_and_said_by_the_key() {
    let searched = search(laid_at(&[]), Vec::new(), 1, 0);
    let way = searched
        .find(
            &cells(&[]),
            &cells(&[]),
            OPEN,
            (0, 0),
            &goals(&[((3, 0), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let legs = searched.legs(&way, &[]).unwrap();
    // Two and a half steps east, said "3" by the key the compass's way an eighth on from east
    // walks: `pathfind.way` takes the lean back off.
    assert_eq!(
        legs,
        Some(vec![Leg::new("south-east", 3, way.len() as i64 - 1)])
    );
}

/// A search up a channel 80 across, the body 74, running 30 degrees east of north from the
/// player at (25, 25), shut behind them: Wela Volcano Park's up to an item ball.
fn channel(up: f64) -> Search {
    let ((dx, dz), (nx, nz)) = ((0.5, -(3.0_f64.sqrt()) / 2.0), (3.0_f64.sqrt() / 2.0, 0.5));
    let mut sides: Vec<Side> = [-1.0, 1.0]
        .iter()
        .map(|side| {
            wall(
                25.0 + side * 40.0 * nx - 50.0 * dx,
                25.0 + side * 40.0 * nz - 50.0 * dz,
                25.0 + side * 40.0 * nx + 600.0 * dx,
                25.0 + side * 40.0 * nz + 600.0 * dz,
            )
        })
        .collect();
    sides.push(wall(
        25.0 - 40.0 * nx - 50.0 * dx,
        25.0 - 40.0 * nz - 50.0 * dz,
        25.0 + 40.0 * nx - 50.0 * dx,
        25.0 + 40.0 * nz - 50.0 * dz,
    ));
    plain(laid(&sides, (25.0, 25.0), up.to_radians()))
}

/// The walls push a body walked into them out again, so a key held at a slant up the channel
/// goes on along it, one leg: at 13 of 31 camera angles Wela Volcano Park's was walked while
/// every move ended its body's radius off the walls, and up it P said "1 northeast, 1 north, 1
/// northeast, 1 north" (sun_volcano_park_pathfinding).
#[test]
fn test_a_way_up_a_channel_barely_wider_than_the_body_slides_along_its_walls() {
    let way = |up: i64| {
        let found = channel(up as f64);
        let way = found
            .find(
                &cells(&[]),
                &cells(&[]),
                r#box(-10, -15, 15, 5),
                (0, 0),
                &goals(&[((5, -8), None)]),
                false,
                &Hops::new(),
                None,
                false,
            )
            .unwrap();
        (found, way)
    };
    let ups = || (-45..46).step_by(5);
    for up in ups() {
        assert!(way(up).1.is_some(), "{up}");
    }
    let (found, walked) = way(0);
    let legs: Vec<String> = found
        .legs(&walked.expect("a way"), &[])
        .unwrap()
        .unwrap_or_default()
        .iter()
        .map(|leg| leg.to_string())
        .collect();
    assert_eq!(legs, ["9 northeast"]);
    lattice::SLID_NOW.with(|slid| slid.set(f64::INFINITY));
    let kept = ups().any(|up| way(up).1.is_none());
    lattice::SLID_NOW.with(|slid| slid.set(lattice::SLID));
    assert!(kept, "every move kept its radius off the walls");
}

#[test]
fn test_a_fence_is_crossed_from_the_cell_before_it_to_where_it_puts_the_player() {
    // A fence across the passage at z -125, in the crossing's own cell (0, -3): pressed A at from
    // (0, -2), it puts the player in (0, -5).
    let passage = r#box(-5, -10, 5, 2);
    let hops: Hops = IndexMap::from([((0, -2), vec![((0, -5), (0, -3), 0.0)])]);
    let fenced = || plain(laid_at(&[wall(-400.0, -125.0, 400.0, -125.0)]));
    let blocked = fenced()
        .find(
            &cells(&[]),
            &cells(&[]),
            passage,
            (0, 0),
            &goals(&[((0, -7), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(blocked.is_none());
    let way = fenced()
        .find(
            &cells(&[]),
            &cells(&[]),
            passage,
            (0, 0),
            &goals(&[((0, -7), None)]),
            false,
            &hops,
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let at = way
        .iter()
        .position(|step| move_of(step.moved.unwrap()).key == lattice::CROSS)
        .unwrap();
    assert_eq!((way[at - 1].cell, way[at].cell), ((0, -2), (0, -5)));
    let crossed = Leg {
        how: "through the fence".to_string(),
        ..Leg::new("", 1, at as i64)
    };
    let legs = fenced().legs(&way, &[crossed]).unwrap().expect("legs");
    let hows: Vec<&str> = legs.iter().map(|leg| leg.how.as_str()).collect();
    assert_eq!(hows, ["", "through the fence", ""]);
    assert_eq!(legs[1].end, at as i64);
}

/// Wela Volcano Park's path at (110, 168) puts the player beside its partner, and P's way to
/// that one through the first ended "12 north, 1 way-" (sun_wela_volcano_park_full): a way
/// ending within reach of a goal ends in the goal's cell, here the cell beside where the
/// crossing puts the player.
#[test]
fn test_a_way_ending_where_a_crossing_puts_the_player_says_the_crossing() {
    let over = || plain(laid_at(&[wall(-400.0, -125.0, 400.0, -125.0)]));
    let hops: Hops = IndexMap::from([((0, -2), vec![((0, -5), (0, -3), 0.0)])]);
    let way = over()
        .find(
            &cells(&[]),
            &cells(&[(1, -5)]),
            r#box(-5, -10, 5, 2),
            (0, 0),
            &goals(&[((1, -5), None)]),
            false,
            &hops,
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let last = &way[way.len() - 1];
    assert_eq!(move_of(last.moved.unwrap()).key, lattice::CROSS);
    assert_eq!(last.cell, (1, -5));
    let crossings = Crossings { hops_from: hops };
    let ground = Ground::default();
    assert_eq!(
        crossings
            .said(&ground, &way, &[], &|_cells| Ok("path".to_string()))
            .unwrap(),
        IndexMap::from([(way.len() as i64 - 1, "through the path".to_string())])
    );
    let walked = over().legs(&way, &[]).unwrap().unwrap_or_default();
    let legs = crossings.legs(&ground, &way, &[], walked).unwrap();
    let last = &legs[legs.len() - 1];
    assert!(last.crossed.is_some() && last.direction == NORTH);
}

/// Hau'oli City's gate at (237, 428) puts the player north of it at a height 123 above the
/// ground there, where they fall to it: the way out of the yard behind it, from the Echoed
/// Voice TM's ball to the Pokémon Center, was "no path".
#[test]
fn test_a_crossing_putting_the_player_above_the_floor_drops_them_onto_it() {
    let over = laid_at(&[wall(-400.0, -125.0, 400.0, -125.0)]);
    let hops: Hops = IndexMap::from([((0, -2), vec![((0, -5), (0, -3), 123.0)])]);
    let way = plain(over)
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -10, 5, 2),
            (0, 0),
            &goals(&[((0, -7), None)]),
            false,
            &hops,
            None,
            false,
        )
        .unwrap();
    assert!(way.is_some_and(|way| way[way.len() - 1].cell == (0, -7)));
}

#[test]
fn test_a_goal_beside_a_wall_is_reached_from_a_node_just_outside_its_cell() {
    // A wall along z -100, the goal's cell from z -100 to -50 before it: the body stands only in
    // its last 13 units, between nodes at -65 and -40, and the way ends at -40, in its cell.
    let over = laid(&[wall(-400.0, -100.0, 400.0, -100.0)], (25.0, 35.0), 0.0);
    let way = plain(over)
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (0, 0),
            &goals(&[((0, -2), Some(NORTH))]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert_eq!(way[way.len() - 1].cell, (0, -2));
}

#[test]
fn test_a_cell_walked_onto_is_reached_where_the_body_comes_near_touching_it() {
    // Stairs at the end of a well 70 across off the top of a passage, narrower than the body by
    // the walls read, as the player's house's: no node stands in it, on the player's own rows or
    // those half a node over, and the way ends at its mouth, 45 off the stairs' cell, which a
    // goal not walked onto is not reached from.
    let pocket = [
        wall(-100.0, -121.0, 150.0, -121.0),
        wall(-100.0, -51.0, 0.0, -51.0),
        wall(-100.0, -121.0, -100.0, -51.0),
        wall(0.0, -51.0, 0.0, 400.0),
        wall(150.0, -121.0, 150.0, 400.0),
    ];
    let wanted = goals(&[((-1, -2), None)]);
    let way = plain(laid(&pocket, (70.0, 90.0), 0.0))
        .find(
            &cells(&[]),
            &cells(&[(-1, -2)]),
            r#box(-5, -5, 5, 5),
            (1, 1),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert_eq!(way[way.len() - 1].cell, (-1, -2));
    let unreached = plain(laid(&pocket, (70.0, 90.0), 0.0))
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (1, 1),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(unreached.is_none());
}

#[test]
fn test_a_way_to_a_door_ends_at_the_place_before_it_walked_towards_the_door() {
    // A opens a door faced from near it, and walking into it does nothing (spike 337): the door
    // west of the place the game stands a player come out of it, reached from the northwest.
    let (stand, door) = ((200.0, 260.0), (130.0, 260.0));
    // Python's one `over`, which each `Search` owns here: one laid alike for each.
    let to = |over: Lattice| {
        Search::new(
            over,
            Vec::new(),
            HashSet::new(),
            Arc::new(cell_of),
            Arc::new(centre),
            0,
            0,
            IndexMap::new(),
            None,
            IndexMap::from([((4, 5), (stand, door))]),
            None,
            IndexMap::new(),
        )
    };
    let wanted = goals(&[((4, 5), None)]);
    let find = |search: &Search, start: Cell| {
        search
            .find(
                &cells(&[]),
                &cells(&[]),
                OPEN,
                start,
                &wanted,
                false,
                &Hops::new(),
                None,
                false,
            )
            .unwrap()
    };
    let way = find(&to(laid_at(&[])), (0, 0)).expect("a way");
    assert_eq!(way[way.len() - 1].cell, (4, 5));
    let r#move = way[way.len() - 1].moved.expect("a move");
    assert!([5, 6, 7].contains(&r#move.0));
    // Without the door's place, any node of the cell ends the way, walked into going southeast.
    let plain = find(&plain(laid_at(&[])), (0, 0)).expect("a way");
    let last = plain[plain.len() - 1].moved.expect("a move");
    assert!(![5, 6, 7].contains(&last.0));
    // Standing on the place, the player has arrived, whichever way they face.
    let arrived = find(&to(laid(&[], stand, 0.0)), (4, 5)).expect("a way");
    assert_eq!(arrived.len(), 1);
}

#[test]
fn test_a_door_is_reached_from_anywhere_before_it_within_reach_and_faced_by_its_key() {
    // The door faces east, the place before it 70 out: A opens it faced from anywhere before it
    // within `OPENS` (spike 337), and P says the way to face it, by the key nearest.
    let (stand, door) = ((200.0, 260.0), (130.0, 260.0));
    let wanted = goals(&[((4, 5), None)]);
    let from = |place: Point| {
        let over = Search::new(
            laid(&[], place, 0.0),
            Vec::new(),
            HashSet::new(),
            Arc::new(cell_of),
            Arc::new(centre),
            0,
            0,
            IndexMap::new(),
            None,
            IndexMap::from([((4, 5), (stand, door))]),
            None,
            IndexMap::new(),
        );
        let found = over
            .find(
                &cells(&[]),
                &cells(&[]),
                OPEN,
                cell_of(place).unwrap(),
                &wanted,
                false,
                &Hops::new(),
                None,
                false,
            )
            .unwrap()
            .expect("a way");
        (over, found)
    };
    // Within a cell of the door, northeast of it, and in the corner north of it: face it.
    for (place, way) in [
        ((170.0, 220.0), "south-west"),
        ((140.0, 205.0), "south"),
        ((195.0, 262.0), "west"),
    ] {
        let (over, found) = from(place);
        assert!(found.len() == 1 && found[0].cell == (4, 5), "{place:?}");
        assert_eq!(over.faced(&found), Some(way), "{place:?}");
    }
    // Further off, the way goes on to the place before it, and says no way to face.
    let (over, found) = from((300.0, 260.0));
    assert!(found.len() > 1 && found[found.len() - 1].cell == (4, 5));
    assert_eq!(over.faced(&found), None);
    // Behind its wall, within reach of it, the door is not reached.
    let (_over, found) = from((100.0, 260.0));
    assert!(found.len() > 1);
}

#[test]
fn test_a_player_on_a_door_s_cell_walks_out_of_it() {
    // Standing in the middle of the door's cell, walked onto, with something standing in every
    // cell round it but north: every node but those in the door's cell is shut.
    let around = cells(&[(1, -1), (1, 0), (1, 1), (0, 1), (-1, 1)]);
    let way = plain(laid_at(&[]))
        .find(
            &around,
            &cells(&[(0, 0)]),
            r#box(-5, -5, 5, 5),
            (0, 0),
            &goals(&[((0, -3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(way.is_some());
}

#[test]
fn test_a_ledge_is_jumped_down_from_the_cell_before_it_by_the_key_walking_off_it() {
    // Ground 240 high north of z -50, the ledge's face from z -50 to 0, and ground 0 high
    // south of it: the ledge's cell (0, -1) is jumped from (0, -2) to (0, 0).
    let under = |point: Point| -> Result<Option<Vec<Level>>> {
        Ok(Some(if point.1 < -50.0 {
            vec![(240, 240)]
        } else if point.1 < 0.0 {
            vec![(120, 120)]
        } else {
            vec![(0, 0)]
        }))
    };
    let over = || {
        Lattice::new(
            (25.0, -75.0),
            (240, 240),
            0.0,
            Arc::new(Walls::new(&[], RADIUS).unwrap()),
            Arc::new(under),
        )
    };
    let ledges: IndexMap<Cell, Vec<Cell>> = IndexMap::from([((0, -2), vec![(0, 0)])]);
    let jumping = Search::new(
        over(),
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(centre),
        0,
        0,
        ledges,
        None,
        IndexMap::new(),
        None,
        IndexMap::new(),
    );
    let unjumped = plain(over())
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (0, -2),
            &goals(&[((0, 3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let way = jumping
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (0, -2),
            &goals(&[((0, 3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(unjumped.is_none());
    let way = way.expect("a way");
    let legs = jumping.legs(&way, &[]).unwrap().expect("legs");
    let directions: Vec<&str> = legs.iter().map(|leg| leg.direction).collect();
    assert_eq!(directions, ["south"]);
}

#[test]
fn test_a_ledge_is_jumped_from_a_node_within_reach_of_the_cell_before_it() {
    // The same ledge with the wall along its top, at z -50: the body stands in the last 13
    // units of the cell before it, z -100 to -87, and the player's rows at z -105 and -80 miss
    // them. Verdant Cavern's ledge down to a den was not jumped from 5 of 25 places tried, the
    // cave too wide for the rows half a node over to be searched (`WEDGED`).
    let under = |point: Point| -> Result<Option<Vec<Level>>> {
        Ok(Some(if point.1 < -50.0 {
            vec![(240, 240)]
        } else if point.1 < 0.0 {
            vec![(120, 120)]
        } else {
            vec![(0, 0)]
        }))
    };

    lattice::WEDGED_NOW.with(|wedged| wedged.set(-1));
    let over = Lattice::new(
        (25.0, -105.0),
        (240, 240),
        0.0,
        Arc::new(Walls::new(&[wall(-400.0, -50.0, 400.0, -50.0)], RADIUS).unwrap()),
        Arc::new(under),
    );
    let walls = over.walls.clone();
    let ledges = || IndexMap::from([((0, -2), vec![(0, 0)])]);
    let cells_of = Search::new(
        over,
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(centre),
        0,
        0,
        ledges(),
        None,
        IndexMap::new(),
        None,
        IndexMap::new(),
    );
    let way = cells_of
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (0, -3),
            &goals(&[((0, 3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let way = way.expect("a way");
    let legs = cells_of.legs(&way, &[]).unwrap().expect("legs");
    let directions: Vec<&str> = legs.iter().map(|leg| leg.direction).collect();
    assert_eq!(directions, ["south"]);
    // Behind the cell alone: not from beside it, past the ledge's end, where the cells west of
    // x 0 are shut and the rows at z -105 and -80 lie as near the ledge's cell.
    let beside = Search::new(
        Lattice::new((-5.0, -105.0), (240, 240), 0.0, walls, Arc::new(under)),
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(centre),
        0,
        0,
        ledges(),
        None,
        IndexMap::new(),
        None,
        IndexMap::new(),
    );
    let mut shut: Vec<Cell> = (-5..0).map(|z| (0, z)).collect();
    shut.extend((-5..0).map(|z| (1, z)));
    let found = beside
        .find(
            &cells(&shut),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (-1, -3),
            &goals(&[((0, 3), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    lattice::WEDGED_NOW.with(|wedged| wedged.set(lattice::WEDGED));
    assert!(found.is_none());
}

#[test]
fn test_a_ledge_is_jumped_from_its_face_cells_and_a_shore_only_from_behind_it() {
    // A body pushed along the wall on a ledge's top, from (0, -3) down to (0, 0), into a cell
    // over its face jumps it from there; a jump over a shore's cells is no wall's top.
    let ledge: IndexMap<Cell, Vec<Cell>> = IndexMap::from([((0, -3), vec![(0, 0)])]);
    let faced = lattice::brinks(&ledge, &HashSet::new());
    assert_eq!(faced[&(0, -2)], [((0, -2), (0, 0))]);
    assert_eq!(faced[&(0, -1)], [((0, -1), (0, 0))]);
    let shore = lattice::brinks(&ledge, &HashSet::from([((0, -3), (0, 0))]));
    assert_eq!(shore, IndexMap::from([((0, -4), vec![((0, -3), (0, 0))])]));
}

/// What a ride left at the end of its way is walked on from, and a fill of the mesh goes on
/// from (`Lattice.floor`): only nodes walked into had a floor, and the foot of a ledge had none,
/// so the ride's walk on was laid on the floor the ride set off from.
#[test]
fn test_the_floor_a_way_ends_on_is_the_one_a_ledge_put_the_player_on() {
    let under = |point: Point| -> Result<Option<Vec<Level>>> {
        Ok(Some(vec![if point.1 < -50.0 {
            (240, 240)
        } else if point.1 < 0.0 {
            (120, 120)
        } else {
            (0, 0)
        }]))
    };
    let (start, foot) = ((25.0, -75.0), (25.0, 25.0));
    let over = Lattice::new(
        start,
        (240, 240),
        0.0,
        Arc::new(Walls::new(&[], RADIUS).unwrap()),
        Arc::new(under),
    );
    let way = over
        .search(
            &[],
            &|_point| Ok(true),
            &|point, _key| Ok(lattice::dist(point, foot) < 1.0),
            &|point| lattice::dist(point, foot),
            None,
            &|_point| Ok(Vec::new()),
            &[],
            &|_point| Ok(false),
            &|point| {
                Ok(if lattice::dist(point, start) < 1.0 {
                    vec![(foot, 4)]
                } else {
                    Vec::new()
                })
            },
            lattice::LIMIT,
        )
        .unwrap();
    let way = way.expect("a way");
    assert!(lattice::dist(way[way.len() - 1].0, foot) < 1.0);
    assert_eq!(over.floor(foot).unwrap(), Some((0, 0)));
}

#[test]
fn test_ground_no_block_holds_runs_on_at_the_floor_walked_from() {
    let over = Lattice::new(
        (25.0, 25.0),
        FLOOR,
        0.0,
        Arc::new(Walls::new(&[], RADIUS).unwrap()),
        Arc::new(|point: Point| Ok((point.1 > -50.0).then(|| vec![FLOOR]))),
    );
    let way = plain(over)
        .find(
            &cells(&[]),
            &cells(&[]),
            OPEN,
            (0, 0),
            &goals(&[((0, -5), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(way.is_some());
}

#[test]
fn test_a_goal_faced_is_reached_walking_towards_its_way() {
    let way = plain(laid_at(&[]))
        .find(
            &cells(&[]),
            &cells(&[]),
            OPEN,
            (0, 0),
            &goals(&[((0, -3), Some(NORTH))]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let r#move = move_of(way[way.len() - 1].moved.expect("a move"));
    assert!([7, 0, 1].contains(&r#move.key));
}

#[test]
fn test_a_goal_faced_one_way_is_reached_that_way_though_walked_to_sooner_from_another() {
    // Three steps down a passage 125 wide and faced east, at its east wall: every node of the
    // goal is walked into first going south or southwest, and it is still found from its west.
    let over = laid(
        &[
            wall(-40.0, -400.0, -40.0, 400.0),
            wall(85.0, -400.0, 85.0, 400.0),
        ],
        (30.0, 30.0),
        0.0,
    );
    let way = plain(over)
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-5, -5, 5, 5),
            (0, 0),
            &goals(&[((0, 3), Some(EAST))]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let r#move = move_of(way[way.len() - 1].moved.expect("a move"));
    assert!([1, 2, 3].contains(&r#move.key));
}

#[test]
fn test_a_body_whose_cell_is_left_standing_in_is_walked_round_and_not_once_it_is_taken_out() {
    // A person three steps north, in a passage 160 wide: walked round while their cell is in
    // `standing`, straight through once `Guide._through` takes it out.
    let person = Body::new(25.0, -125.0, 40.0);
    let over = laid_at(&[
        wall(-55.0, -400.0, -55.0, 100.0),
        wall(105.0, -400.0, 105.0, 100.0),
    ]);
    let found = search(over, vec![(person, (0, -3))], 0, 0);
    let wanted = goals(&[((0, -6), None)]);
    // The search kept to the passage, not round the ends of its walls.
    let passage = r#box(-1, -10, 1, 2);
    let blocked = found
        .find(
            &cells(&[(0, -3)]),
            &cells(&[]),
            passage,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    let walked = found
        .find(
            &cells(&[]),
            &cells(&[]),
            passage,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap();
    assert!(blocked.is_none());
    assert!(walked.is_some());
}

#[test]
fn test_a_ground_s_way_with_hms_goes_through_what_a_move_clears() {
    // A rock in a passage 160 wide, shut at both ends: its cell is stood in and a ride clears
    // it, so the way with HMs alone is found (Verdant Cavern's last chamber, spike 335).
    let rock = Body::new(25.0, -125.0, 40.0);
    let over = laid_at(&[
        wall(-55.0, -400.0, -55.0, 100.0),
        wall(105.0, -400.0, 105.0, 100.0),
        wall(-55.0, -400.0, 105.0, -400.0),
        wall(-55.0, 100.0, 105.0, 100.0),
    ]);
    let ground = Ground {
        search: Some(Arc::new(search(over, vec![(rock, (0, -3))], 0, 0))),
        standing: cells(&[(0, -3)]),
        cleared: IndexMap::from([((0, -3), ROCK_SMASH)]),
        ..Ground::default()
    };
    let goals = goals(&[((0, -6), None)]);
    assert!(
        ground
            .find((0, 0), &goals, "", None, false, None)
            .unwrap()
            .is_none()
    );
    let with_hms = Ground {
        hm: true,
        ..ground.clone()
    };
    let way = with_hms
        .find((0, 0), &goals, "", None, false, None)
        .unwrap()
        .expect("a way");
    // Shift and P led into the rock unsaid: the run north is cut at the rock's cell, whose steps
    // are said with what breaks it, as the cells' legs say them. From the middle of a cell the
    // rock's begins two and a half steps on, said 3.
    let cells = pathfind::cells(&way);
    let placed: IndexMap<i64, String> = (1..cells.len())
        .map(|at| {
            let how = if ground.cleared.contains_key(&cells[at]) {
                "Tauros Charge"
            } else {
                ""
            };
            (at as i64, how.to_string())
        })
        .collect();
    let stepped = pathfind::legs_with(&cells, None, None, Some(&placed)).unwrap();
    let said: Vec<(&str, i64, String)> = ground
        .legs(&way, stepped)
        .unwrap()
        .into_iter()
        .map(|leg| (leg.direction, leg.steps, leg.how))
        .collect();
    assert_eq!(
        said,
        [
            (NORTH, 3, String::new()),
            (NORTH, 1, "Tauros Charge".to_string()),
            (NORTH, 2, String::new())
        ]
    );
    // The rock a way leads to is not gone through, with HMs either: it is walked up to and
    // broken from there, where Shift and P to one ended on its far side.
    let itself = Interactable::new(OBSTACLES, "rock", (0, -3));
    assert!(
        with_hms
            .find((0, 0), &goals, "", Some(&itself), false, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn test_with_hms_a_rock_is_gone_through_only_where_it_saves_more_than_five_steps() {
    let rock = Body::new(25.0, -125.0, 40.0);
    let goals = goals(&[((0, -6), None)]);

    let ground = |sides: &[Side]| -> Ground {
        Ground {
            search: Some(Arc::new(search(
                laid_at(sides),
                vec![(rock.clone(), (0, -3))],
                0,
                0,
            ))),
            standing: cells(&[(0, -3)]),
            cleared: IndexMap::from([((0, -3), ROCK_SMASH)]),
            ..Ground::default()
        }
    };
    let with_hms = |ground: &Ground| Ground {
        hm: true,
        ..ground.clone()
    };

    // In the open the way round it is a step or two longer, and is the way with HMs too: with
    // HMs a way led through two rocks on Route 1 that was no shorter than P's round them.
    let opened = ground(&[]);
    let on_foot = opened
        .find((0, 0), &goals, "", None, false, None)
        .unwrap()
        .expect("a way");
    assert_eq!(
        with_hms(&opened)
            .find((0, 0), &goals, "", None, false, None)
            .unwrap(),
        Some(on_foot)
    );
    // In the one gap of a wall whose ends lie four steps off, it is gone through.
    let walled = ground(&[
        wall(-200.0, -125.0, -55.0, -125.0),
        wall(105.0, -125.0, 200.0, -125.0),
    ]);
    let round_it = walled
        .find((0, 0), &goals, "", None, false, None)
        .unwrap()
        .expect("a way round");
    let through = with_hms(&walled)
        .find((0, 0), &goals, "", None, false, None)
        .unwrap()
        .expect("a way through");
    assert!(!pathfind::cells(&round_it).contains(&(0, -3)));
    assert!(pathfind::cells(&through).contains(&(0, -3)));
    // A cell a rock stands in is somewhere to stand once it is broken, and no end of the way
    // round: to a rock on Route 1 with another beside it, Shift and P ended a node off the
    // other's body, in a cell of the other's, "Tauros Charge 1 west", where P walked up to it.
    let wide = Ground {
        search: Some(Arc::new(search(
            laid_at(&[]),
            vec![(rock.clone(), (0, -3))],
            0,
            0,
        ))),
        standing: cells(&[(0, -3), (1, -3)]),
        cleared: IndexMap::from([((0, -3), ROCK_SMASH), ((1, -3), ROCK_SMASH)]),
        ..Ground::default()
    };
    let beside = with_hms(&wide)
        .find(
            (0, 0),
            &self::goals(&[((1, -3), None), ((5, -3), None)]),
            "",
            None,
            false,
            None,
        )
        .unwrap()
        .expect("a way");
    assert_eq!(beside[beside.len() - 1].cell, (5, -3));
}

#[test]
fn test_a_ground_with_a_search_of_its_own_finds_and_says_its_ways_by_it() {
    let ground = Ground {
        search: Some(Arc::new(plain(laid_at(&[])))),
        ..Ground::default()
    };
    let way = ground
        .find((0, 0), &goals(&[((0, -2), None)]), "", None, false, None)
        .unwrap()
        .expect("a way");
    assert_eq!(
        ground.legs(&way, Vec::new()).unwrap(),
        [Leg::new(NORTH, 2, way.len() as i64 - 1)]
    );
    assert_ne!(EAST, NORTH);
}

/// A ride's body: Tauros's (`sm.field.reader.RIDES`).
const TAUROS: f64 = 100.0;

/// A search for a player on a ride standing at `start`. Python's `bodies` and `start` default
/// to none and (25.0, 25.0).
fn riding(sides: &[Side], bodies: Vec<(Body, Cell)>, start: Point) -> Search {
    let under: lattice::Under = Arc::new(|_point| Ok(Some(vec![FLOOR])));
    Search::new(
        Lattice::new(
            start,
            FLOOR,
            0.0,
            Arc::new(Walls::new(sides, RADIUS).unwrap()),
            under.clone(),
        ),
        bodies,
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(|cell: Cell| ((cell.0 as f64 + 0.5) * 50.0, (cell.1 as f64 + 0.5) * 50.0)),
        0,
        0,
        IndexMap::new(),
        None,
        IndexMap::new(),
        Some(Lattice::new(
            start,
            FLOOR,
            0.0,
            Arc::new(Walls::new(sides, TAUROS).unwrap()),
            under,
        )),
        IndexMap::new(),
    )
}

/// Whether each node of a way is ridden to.
fn ridden(way: &[pathfind::Step]) -> Vec<bool> {
    way.iter()
        .map(|step| !move_of(step.moved.expect("a move")).afoot)
        .collect()
}

/// An alley 150 across running north from z -100, which a walker's 74 fits and a ride's 200
/// does not, a wall running west from its mouth.
fn alley() -> Vec<Side> {
    vec![
        wall(-50.0, -400.0, -50.0, -100.0),
        wall(100.0, -400.0, 100.0, -100.0),
        wall(-400.0, -100.0, -50.0, -100.0),
    ]
}

#[test]
fn test_a_ride_is_left_where_its_body_no_longer_fits_and_the_way_walked_on() {
    // The ride keeps 100 off the two corners of the alley's mouth, 75 either side of it: it is
    // ridden a step north, to z -25, and the alley walked.
    let mut sides = alley();
    sides.push(wall(100.0, -100.0, 400.0, -100.0));
    let found = riding(&sides, Vec::new(), (25.0, 25.0));
    let way = found
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-8, -12, 8, 3),
            (0, 0),
            &goals(&[((0, -9), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let rode = ridden(&way);
    let off = rode.iter().position(|&rode| !rode).expect("a node walked");
    assert!(
        way[way.len() - 1].cell == (0, -9)
            && rode[..off].iter().all(|&rode| rode)
            && !rode[off..].iter().any(|&rode| rode)
    );
    assert_eq!(way[off - 1].cell, (0, -1));
    let legs = found.legs(&way, &[]).unwrap();
    assert_eq!(
        legs,
        Some(vec![
            Leg::new(NORTH, 1, off as i64 - 1),
            Leg {
                afoot: true,
                ..Leg::new(NORTH, 8, way.len() as i64 - 1)
            },
        ])
    );
    assert_eq!(
        pathfind::spoken(&legs.unwrap_or_default()),
        "1 north, dismount, 8 north"
    );
    // On foot the same way says nothing of it.
    let walked = plain(laid_at(&sides))
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-8, -12, 8, 3),
            (0, 0),
            &goals(&[((0, -9), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert!(ridden(&walked).iter().all(|&rode| rode));
    assert_eq!(
        plain(laid_at(&sides)).legs(&walked, &[]).unwrap(),
        Some(vec![Leg::new(NORTH, 9, walked.len() as i64 - 1)])
    );
}

#[test]
fn test_a_ride_reaches_a_thing_from_as_much_further_off_as_its_body_is_wider() {
    // Someone 40 round stands four steps north, talked to from the cell south of them, facing
    // north. A walker stops 77 from their middle, in reach of that cell; a ride 140 from it, and
    // is as near as it gets: no word of getting off.
    let person = Body::new(25.0, -225.0, 40.0);
    let standing = cells(&[(0, -5)]);
    let wanted = goals(&[((0, -4), Some(NORTH))]);
    let found = riding(&[], vec![(person.clone(), (0, -5))], (25.0, 25.0));
    let way = found
        .find(
            &standing,
            &cells(&[]),
            OPEN,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert!(ridden(&way).iter().all(|&rode| rode) && way[way.len() - 1].cell == (0, -4));
    assert_eq!(
        found.legs(&way, &[]).unwrap(),
        Some(vec![Leg::new(NORTH, 2, way.len() as i64 - 1)])
    );
    let on_foot = search(laid_at(&[]), vec![(person, (0, -5))], 0, 0);
    let walked = on_foot
        .find(
            &standing,
            &cells(&[]),
            OPEN,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    let steps: i64 = on_foot
        .legs(&walked, &[])
        .unwrap()
        .unwrap_or_default()
        .iter()
        .map(|leg| leg.steps)
        .sum();
    assert_eq!(steps, 4);
}

#[test]
fn test_a_ride_rides_onto_what_is_walked_onto() {
    // A way out three and a half steps north, walked across: the ride goes as far onto it as
    // a walker does, where to something talked to it would stop 63 sooner, a step short.
    let wanted = goals(&[((0, -4), None)]);
    let stepped = cells(&[(0, -4)]);
    let found = riding(&[], Vec::new(), (25.0, 25.0));
    let way = found
        .find(
            &cells(&[]),
            &stepped,
            OPEN,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert!(ridden(&way).iter().all(|&rode| rode) && way[way.len() - 1].cell == (0, -4));
    assert_eq!(
        found.legs(&way, &[]).unwrap(),
        Some(vec![Leg::new(NORTH, 3, way.len() as i64 - 1)])
    );
    let walked = plain(laid_at(&[]))
        .find(
            &cells(&[]),
            &stepped,
            OPEN,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert_eq!(walked.len(), way.len());
    let talked = found
        .find(
            &cells(&[]),
            &cells(&[]),
            OPEN,
            (0, 0),
            &wanted,
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert_eq!(
        found.legs(&talked, &[]).unwrap(),
        Some(vec![Leg::new(NORTH, 2, talked.len() as i64 - 1)])
    );
}

#[test]
fn test_a_ride_goes_round_a_gap_it_does_not_fit_where_one_beside_it_is_wider() {
    // A wall across the way with two gaps: one 150 across straight north, which the walker
    // takes, and one 250 across five steps east of it. The ride goes round by the wider.
    let sides = vec![
        wall(-400.0, -100.0, -50.0, -100.0),
        wall(100.0, -100.0, 150.0, -100.0),
        wall(400.0, -100.0, 800.0, -100.0),
    ];
    let bounds = r#box(-8, -8, 16, 3);
    let found = riding(&sides, Vec::new(), (25.0, 25.0));
    let way = found
        .find(
            &cells(&[]),
            &cells(&[]),
            bounds,
            (0, 0),
            &goals(&[((0, -6), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert!(ridden(&way).iter().all(|&rode| rode) && way[way.len() - 1].cell == (0, -6));
    let points: Vec<Point> = pathfind::cells(&way)
        .iter()
        .map(|cell| ((cell.0 as f64 + 0.5) * 50.0, (cell.1 as f64 + 0.5) * 50.0))
        .collect();
    assert!(points.iter().any(|&(x, _z)| x > 150.0));
    let walked = plain(laid_at(&sides))
        .find(
            &cells(&[]),
            &cells(&[]),
            bounds,
            (0, 0),
            &goals(&[((0, -6), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert!(pathfind::cells(&walked).iter().all(|&(x, _z)| x == 0));
}

#[test]
fn test_a_ride_is_not_left_behind_a_wall_from_the_way_it_is_walked_on_by() {
    // The alley again, 500 long, with open ground east of it that ends at a wall level with the
    // alley's far end. The ride gets up that ground to within four steps of the goal as the crow
    // flies, a wall from the alley: it is left at the alley's mouth all the same.
    let sides = vec![
        wall(-50.0, -600.0, -50.0, -100.0),
        wall(100.0, -600.0, 100.0, -100.0),
        wall(-400.0, -100.0, -50.0, -100.0),
        wall(100.0, -600.0, 800.0, -600.0),
    ];
    let found = riding(&sides, Vec::new(), (25.0, 25.0));
    let way = found
        .find(
            &cells(&[]),
            &cells(&[]),
            r#box(-8, -16, 15, 3),
            (0, 0),
            &goals(&[((0, -14), None)]),
            false,
            &Hops::new(),
            None,
            false,
        )
        .unwrap()
        .expect("a way");
    assert_eq!(way[way.len() - 1].cell, (0, -14));
    let off = ridden(&way)
        .iter()
        .position(|&rode| !rode)
        .expect("a node walked");
    assert_eq!(way[off - 1].cell, (0, -1));
    assert!(
        py::slice_from(&way, off as i64)
            .iter()
            .all(|step| step.cell.0 == 0)
    );
}

/// Lapras's body (`sm.field.reader.LAPRAS`).
const LAPRAS: f64 = 100.0;

/// A search from `start` beside water north of z -100, the cells of z -3 and on north, whose
/// shore is the row of cells z -2, no floor under them: called onto from z -1 and ridden off
/// back to it (`walls.AreaWalls.shores`). Python's `sides` and `start` default to none and
/// (25.0, 25.0).
fn ashore(sides: &[Side], start: Point) -> Search {
    let under: lattice::Under = Arc::new(|point: Point| {
        Ok(Some(if cell_of(point)?.1 == -2 {
            Vec::new()
        } else {
            vec![FLOOR]
        }))
    });
    let wet: walls::Afloat = Arc::new(|p: Point, q: Point| Ok(p.1 < -100.0 || q.1 < -100.0));
    let lapras = Arc::new(Walls::new(sides, LAPRAS).unwrap());
    let walls = Walls::afloat(sides, RADIUS, vec![(wet, lapras)]).unwrap();
    let xs = -12..13;
    Search::new(
        Lattice::new(start, FLOOR, 0.0, Arc::new(walls), under),
        Vec::new(),
        HashSet::new(),
        Arc::new(cell_of),
        Arc::new(centre),
        0,
        0,
        xs.clone().map(|x| ((x, -3), vec![(x, -1)])).collect(),
        None,
        IndexMap::new(),
        None,
        xs.map(|x| ((x, -1), vec![(x, -3)])).collect(),
    )
}

#[test]
fn test_the_shore_is_jumped_onto_the_water_by_a_way_that_surfs_and_off_it_by_any() {
    let found = ashore(&[], (25.0, 25.0));
    let find = |search: &Search, start: Cell, goal: Cell, surf: bool| {
        search
            .find(
                &cells(&[]),
                &cells(&[]),
                r#box(-8, -12, 8, 3),
                start,
                &goals(&[(goal, None)]),
                false,
                &Hops::new(),
                None,
                surf,
            )
            .unwrap()
    };
    assert!(find(&found, (0, 0), (0, -6), false).is_none());
    let way = find(&found, (0, 0), (0, -6), true).expect("a way");
    assert_eq!(way[way.len() - 1].cell, (0, -6));
    let walked: Vec<Cell> = way.iter().map(|step| step.cell).collect();
    // Called from the land before the shore, landing past it, in one move.
    let onto = walked.iter().position(|&cell| cell == (0, -3)).unwrap();
    assert!(walked[onto - 1].1 >= -1);
    // Ridden back off from the water, surfing or not.
    let afloat = ashore(&[], (25.0, -275.0));
    let back = find(&afloat, (0, -6), (0, 1), false).expect("a way back");
    assert_eq!(back[back.len() - 1].cell, (0, 1));
    let walked: Vec<Cell> = back.iter().map(|step| step.cell).collect();
    let off = walked.iter().position(|&cell| cell == (0, -3)).unwrap();
    assert!(walked[off + 1].1 >= -1);
}

#[test]
fn test_on_water_the_way_keeps_lapras_s_body_off_the_walls() {
    // The alley's mouth moved out onto the water, at z -200: 150 across, which a walker's 74
    // fits and Lapras's 200 does not.
    let sides = [
        wall(-50.0, -500.0, -50.0, -200.0),
        wall(100.0, -500.0, 100.0, -200.0),
        wall(-400.0, -200.0, -50.0, -200.0),
        wall(100.0, -200.0, 400.0, -200.0),
    ];
    let find = |search: Search| {
        search
            .find(
                &cells(&[]),
                &cells(&[]),
                r#box(-8, -12, 8, 3),
                (0, -3),
                &goals(&[((0, -9), None)]),
                false,
                &Hops::new(),
                None,
                false,
            )
            .unwrap()
    };
    assert!(find(ashore(&sides, (25.0, -125.0))).is_none());
    let walked = find(plain(laid(&sides, (25.0, -125.0), 0.0))).expect("a way");
    assert_eq!(walked[walked.len() - 1].cell, (0, -9));
}
