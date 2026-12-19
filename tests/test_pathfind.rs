//! Pathfinding tests, over maps drawn a row a line: `#` cannot be walked, `v` is a ledge
//! jumped down southwards, `>` a slope walked down eastwards, and anything else can be walked.

use std::collections::HashSet;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::pathfind::{
    self, Box, Cell, EAST, Leg, NORTH, Options, Reach, SOUTH, State, Step, WEST, cells, cover,
    facing, find, legs, nearest, off, reached, spoken, towards, turned, walked, way,
};
use crate::py::Result;

type Goals = IndexMap<Cell, Option<&'static str>>;

fn goals(cells: &[(Cell, Option<&'static str>)]) -> Goals {
    cells.iter().copied().collect()
}

fn grid(rows: &[&str]) -> Rc<Vec<Vec<u8>>> {
    Rc::new(rows.iter().map(|row| row.bytes().collect()).collect())
}

/// A map from (0, 0) at the top left, and the box it fills.
fn drawn(rows: &[&str]) -> (Rc<dyn Fn(Cell) -> Result<bool>>, Box) {
    let cells = grid(rows);
    let walkable = move |cell: Cell| Ok(!b"#v".contains(&cells[cell.1 as usize][cell.0 as usize]));
    (
        Rc::new(walkable),
        Box {
            west: 0,
            north: 0,
            east: rows[0].len() as i64 - 1,
            south: rows.len() as i64 - 1,
        },
    )
}

fn ledges(rows: &[&str]) -> Rc<dyn Fn(Cell) -> Result<Option<&'static str>>> {
    let cells = grid(rows);
    Rc::new(
        move |cell: Cell| Ok((cells[cell.1 as usize][cell.0 as usize] == b'v').then_some(SOUTH)),
    )
}

fn said(way: Option<Vec<Step>>) -> Option<String> {
    way.map(|way| spoken(&legs(&cells(&way), None).unwrap()))
}

fn plain() -> Options<'static> {
    Options::default()
}

#[test]
fn test_open_ground_is_crossed_in_two_legs() {
    let (walkable, box_) = drawn(&["......"; 3]);
    let path = find(
        (0, 2),
        &goals(&[((5, 0), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("5 east, 2 north"));
}

/// A diagonal step closes a cell each way for one step's price: an estimate counting both
/// overstated, and this way came back "1 northeast, 1 northwest, 1 north, 2 northwest", a
/// turn dearer than the cheapest.
#[test]
fn test_where_steps_can_be_diagonal_the_way_is_still_the_cheapest() {
    let (walkable, box_) = drawn(&[".....", "##..#", "###.#", "..#..", "..##.", "....#"]);
    let slants = |_cell: Cell, _step: Cell| Ok(true);
    let options = Options {
        slants: Some(&slants),
        diagonal: true,
        ..plain()
    };
    let way = find(
        (3, 5),
        &goals(&[((1, 0), None)]),
        &*walkable,
        box_,
        &options,
    )
    .unwrap();
    assert_eq!(
        said(way).as_deref(),
        Some("1 northeast, 1 north, 3 northwest")
    );
}

/// Of ways that cost the same, the one going on the way the player goes, else the one whose
/// first leg runs furthest, else the first of north, east, south and west: a rule, not the
/// order the search went in.
#[test]
fn test_of_ways_as_cheap_the_one_whose_legs_run_longest_first_is_said() {
    let (walkable, box_) = drawn(&["....."; 5]);
    let path = find(
        (0, 0),
        &goals(&[((3, 3), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("3 east, 3 south"));
    let south = Options {
        heading: SOUTH,
        ..plain()
    };
    let path = find((0, 0), &goals(&[((3, 3), None)]), &*walkable, box_, &south).unwrap();
    assert_eq!(said(path).as_deref(), Some("3 south, 3 east"));
    let path = find(
        (0, 0),
        &goals(&[((4, 2), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("4 east, 2 south"));
}

/// ADR-0042: "3 east, 3 south" would go into the zone along the top and out of it again; of
/// ways that cost the same, the one keeping to the player's zone comes first, and of those
/// crossing as few, the rest of the rule chooses. Never a dearer way, to cross fewer.
#[test]
fn test_of_ways_as_cheap_the_one_crossing_fewest_zones_is_said_before_any_other_rule() {
    let (walkable, box_) = drawn(&["....."; 5]);
    let top = |cell: Cell| -> Result<i64> { Ok(i64::from(cell.1 == 0 && cell.0 >= 1)) };
    let parted = Options {
        part: Some(&top),
        ..plain()
    };
    let path = find((0, 0), &goals(&[((3, 3), None)]), &*walkable, box_, &parted).unwrap();
    assert_eq!(said(path).as_deref(), Some("3 south, 3 east"));
    let path = find((0, 2), &goals(&[((3, 0), None)]), &*walkable, box_, &parted).unwrap();
    assert_eq!(said(path).as_deref(), Some("3 east, 2 north"));
    let one = |cell: Cell| -> Result<i64> { Ok(i64::from(cell == (2, 0))) };
    let through = Options {
        part: Some(&one),
        ..plain()
    };
    let path = find(
        (0, 0),
        &goals(&[((4, 0), None)]),
        &*walkable,
        box_,
        &through,
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("4 east"));
}

/// Every cell a way can end on, by `find`'s moves, an end stepped into and not on from.
#[test]
fn test_reached_is_where_find_goes_a_ledge_down_and_never_up() {
    let rows = ["...#.", "vv###", "...E."];
    let (walkable, box_) = drawn(&rows);
    let ledge = ledges(&rows);
    let ends: HashSet<Cell> = HashSet::from([(3, 2)]);
    let is_end = |cell: Cell| Ok(ends.contains(&cell));
    let below = reached(
        (0, 2),
        &|cell: Cell| Ok(walkable(cell)? && !ends.contains(&cell)),
        box_,
        &Reach {
            ledge: Some(&*ledge),
            ends: Some(&is_end),
            ..Reach::default()
        },
    )
    .unwrap();
    assert_eq!(
        below.keys().copied().collect::<HashSet<Cell>>(),
        HashSet::from([(0, 2), (1, 2), (2, 2), (3, 2)])
    );
    let above = reached(
        (0, 0),
        &*walkable,
        box_,
        &Reach {
            ledge: Some(&*ledge),
            ..Reach::default()
        },
    )
    .unwrap();
    assert_eq!(
        above.keys().copied().collect::<HashSet<Cell>>(),
        HashSet::from([
            (0, 0),
            (1, 0),
            (2, 0),
            (0, 2),
            (1, 2),
            (2, 2),
            (3, 2),
            (4, 2)
        ])
    );
}

/// The way to a door ends facing the door, so the last step is the one that goes in.
#[test]
fn test_a_goal_asking_to_be_faced_a_way_is_reached_going_that_way() {
    let (walkable, box_) = drawn(&["......"; 3]);
    let path = find(
        (0, 2),
        &goals(&[((5, 0), Some(EAST))]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("2 north, 5 east"));
    let path = find(
        (0, 2),
        &goals(&[((5, 0), Some(NORTH))]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("5 east, 2 north"));
}

#[test]
fn test_a_player_already_walking_one_way_goes_on_that_way_first() {
    let (walkable, box_) = drawn(&["......"; 3]);
    let north = Options {
        heading: NORTH,
        ..plain()
    };
    let path = find((0, 2), &goals(&[((5, 0), None)]), &*walkable, box_, &north).unwrap();
    assert_eq!(said(path).as_deref(), Some("2 north, 5 east"));
    let path = find(
        (0, 2),
        &goals(&[((5, 0), Some(NORTH))]),
        &*walkable,
        box_,
        &north,
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("2 north, 5 east"));
}

#[test]
fn test_a_wall_is_gone_round() {
    let (walkable, box_) = drawn(&["......", ".####.", "......"]);
    let path = find(
        (2, 2),
        &goals(&[((2, 0), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("2 west, 2 north, 2 east"));
}

/// The shortest way weaves between the top two rows round their walls, 11 steps and 5
/// turns; the open row at the bottom is 13 steps and 2 turns.
#[test]
fn test_a_turn_costs_a_step_so_a_little_further_with_fewer_turns_wins() {
    let rows = ["..#...#..", "....#....", ".#######.", "........."];
    let (walkable, box_) = drawn(&rows);
    let path = find(
        (0, 0),
        &goals(&[((8, 1), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("3 south, 8 east, 2 north"));
    let (walled, walled_box) = drawn(&[rows[0], rows[1], "#########"]);
    let path = find(
        (0, 0),
        &goals(&[((8, 1), None)]),
        &*walled,
        walled_box,
        &plain(),
    )
    .unwrap();
    assert_eq!(
        said(path).as_deref(),
        Some("1 south, 3 east, 1 north, 2 east, 1 south, 3 east")
    );
}

/// A door is walked round on the way elsewhere and into as the goal: a door no loaded chunk
/// held had "no path" from the rig (poke_center_pc.ctm, 2026-09-24).
#[test]
fn test_a_goal_is_walked_into_even_where_nothing_else_may_go() {
    let (walkable, box_) = drawn(&["..#.."]);
    let path = find(
        (0, 0),
        &goals(&[((2, 0), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("2 east"));
}

/// Spike 160: Fortree City's platforms and the ground beside them are both open, 108 apart,
/// and P walked the player off one, "9 south" into nothing.
#[test]
fn test_a_step_off_a_drop_is_not_taken() {
    let (walkable, box_) = drawn(&["...", "...", "..."]);
    let drop: HashSet<(Cell, Cell)> = HashSet::from([((1, 0), (1, 1)), ((1, 1), (1, 0))]);
    let joined = |cell: Cell, step: Cell| Ok(!drop.contains(&(cell, step)));
    let way = find(
        (1, 0),
        &goals(&[((1, 2), None)]),
        &*walkable,
        box_,
        &Options {
            joined: Some(&joined),
            ..plain()
        },
    )
    .unwrap();
    assert_eq!(said(way).as_deref(), Some("1 east, 2 south, 1 west"));
}

#[test]
fn test_nothing_is_found_where_no_way_leads() {
    let (walkable, box_) = drawn(&["...#.", "...#.", "...#."]);
    assert_eq!(
        find(
            (0, 0),
            &goals(&[((4, 1), None)]),
            &*walkable,
            box_,
            &plain()
        )
        .unwrap(),
        None
    );
    assert_eq!(
        find((0, 0), &goals(&[]), &*walkable, box_, &plain()).unwrap(),
        None
    );
}

/// The shore round a pond holds the pond in its box: measured to the box, a way to it that
/// fell short could end anywhere across the pond's width, nowhere near the shore
/// (or_water_pathfinding_weirdness).
#[test]
fn test_a_way_that_falls_short_ends_nearest_a_goal_not_the_box_round_them() {
    let (walkable, box_) = drawn(&[
        ".........",
        "#########",
        ".........",
        ".........",
        ".........",
    ]);
    let closest = Options {
        closest: true,
        ..plain()
    };
    let way = find(
        (4, 4),
        &goals(&[((0, 0), None), ((8, 0), None)]),
        &*walkable,
        box_,
        &closest,
    )
    .unwrap()
    .unwrap();
    let end = way.last().unwrap().cell;
    assert!(end == (0, 2) || end == (8, 2), "{end:?}");
}

/// Issue 3: a ledge was walked round like a wall, and "no path" where a jump was the only
/// way down. The ledge's cell is in the path, so each cell is a step from the last.
#[test]
fn test_a_ledge_is_jumped_down_and_never_climbed() {
    let rows = ["......", "vvvvv.", "......"];
    let (walkable, box_) = drawn(&rows);
    let ledge = ledges(&rows);
    let ledged = Options {
        ledge: Some(&*ledge),
        ..plain()
    };
    let down = find((0, 0), &goals(&[((0, 2), None)]), &*walkable, box_, &ledged).unwrap();
    assert_eq!(
        down.map(|down| cells(&down)),
        Some(vec![(0, 0), (0, 1), (0, 2)])
    );
    let up = find((0, 2), &goals(&[((0, 0), None)]), &*walkable, box_, &ledged).unwrap();
    assert_eq!(said(up).as_deref(), Some("5 east, 2 north, 5 west"));
    let walled = ["......", "vvvvvv", "......"];
    let (walkable, box_) = drawn(&walled);
    let ledge = ledges(&walled);
    let ledged = Options {
        ledge: Some(&*ledge),
        ..plain()
    };
    let path = find((2, 0), &goals(&[((0, 2), None)]), &*walkable, box_, &ledged).unwrap();
    assert_eq!(said(path).as_deref(), Some("2 west, 2 south"));
    assert_eq!(
        find((0, 2), &goals(&[((0, 0), None)]), &*walkable, box_, &ledged).unwrap(),
        None
    );
}

/// Spike 223: Santalune Gym's floor is a web whose strands run corner to corner.
#[test]
fn test_a_diagonal_step_is_taken_only_where_slants_allows_it_and_said_by_its_corner() {
    let rows = ["###.", "##.#", "#.##", ".###"];
    let (walkable, box_) = drawn(&rows);
    let to = goals(&[((3, 0), None)]);
    assert_eq!(find((0, 3), &to, &*walkable, box_, &plain()).unwrap(), None);
    let any = |_: Cell, _: Cell| Ok(true);
    let slanted = Options {
        slants: Some(&any),
        ..plain()
    };
    let way = find((0, 3), &to, &*walkable, box_, &slanted).unwrap();
    assert_eq!(
        way.as_deref().map(cells),
        Some(vec![(0, 3), (1, 2), (2, 1), (3, 0)])
    );
    assert_eq!(said(way).as_deref(), Some("3 northeast"));
    let back = find(
        (3, 0),
        &goals(&[((0, 3), None)]),
        &*walkable,
        box_,
        &slanted,
    )
    .unwrap();
    assert_eq!(said(back).as_deref(), Some("3 southwest"));
    let alone = reached((0, 3), &*walkable, box_, &Reach::default()).unwrap();
    assert_eq!(
        alone.keys().copied().collect::<HashSet<Cell>>(),
        HashSet::from([(0, 3)])
    );
    let all = reached(
        (0, 3),
        &*walkable,
        box_,
        &Reach {
            slants: Some(&any),
            ..Reach::default()
        },
    )
    .unwrap();
    assert_eq!(
        all.keys().copied().collect::<HashSet<Cell>>(),
        HashSet::from([(0, 3), (1, 2), (2, 1), (3, 0)])
    );
}

#[test]
fn test_a_ledge_is_not_jumped_onto_a_wall() {
    let rows = ["...", "vvv", "###", "..."];
    let (walkable, box_) = drawn(&rows);
    let ledge = ledges(&rows);
    let ledged = Options {
        ledge: Some(&*ledge),
        ..plain()
    };
    assert_eq!(
        find((0, 0), &goals(&[((0, 3), None)]), &*walkable, box_, &ledged).unwrap(),
        None
    );
}

/// Granite Cave 1F: P said "3 west" up a sandy slope the game never lets the player onto on
/// foot (omega_ruby_cave.ctm). A slope is open, and is walked only the way it goes down.
#[test]
fn test_a_slope_is_walked_down_and_never_up() {
    let rows = ["..>>..", "######"];
    let (walkable, box_) = drawn(&rows);
    let slope_rows = grid(&rows);
    let slopes = move |cell: Cell| -> Result<Option<&'static str>> {
        Ok((slope_rows[cell.1 as usize][cell.0 as usize] == b'>').then_some(EAST))
    };
    let sloped = Options {
        ledge: Some(&slopes),
        ..plain()
    };
    let path = find((0, 0), &goals(&[((5, 0), None)]), &*walkable, box_, &sloped).unwrap();
    assert_eq!(said(path).as_deref(), Some("5 east"));
    assert_eq!(
        find((5, 0), &goals(&[((0, 0), None)]), &*walkable, box_, &sloped).unwrap(),
        None
    );
    let rows = ["..>>..", "......"];
    let (walkable, box_) = drawn(&rows);
    let path = find((5, 0), &goals(&[((0, 0), None)]), &*walkable, box_, &sloped).unwrap();
    assert_eq!(said(path).as_deref(), Some("1 south, 5 west, 1 north"));
}

/// Route 132: the player surfed south onto a current running west and was carried west, a
/// cell at a time, wherever they meant to go (movie43, spike 208). A current is entered any way
/// and left only its own, and lets go where its way is shut.
#[test]
fn test_a_current_carries_the_player_its_way_until_that_way_is_shut() {
    let rows = ["#.....", "<<<<<<", "......"];
    let (walkable, box_) = drawn(&rows);
    let cells = grid(&rows);
    let carry = move |cell: Cell| -> Result<Option<&'static str>> {
        Ok((cells[cell.1 as usize][cell.0 as usize] == b'<').then_some(WEST))
    };
    let runs = |way: Option<Vec<Step>>| -> Option<String> {
        let how = |cell: Cell, step: Cell| -> Result<String> {
            Ok(if carry(cell)? == Some(towards(cell, step)) {
                "current".to_string()
            } else {
                String::new()
            })
        };
        way.map(|way| spoken(&legs(&pathfind::cells(&way), Some(&how)).unwrap()))
    };

    let turned = |cell: Cell, _turns: &[i64]| carry(cell);
    let carried = Options {
        carry: Some(&turned),
        ..plain()
    };
    assert_eq!(
        runs(
            find(
                (4, 0),
                &goals(&[((4, 2), None)]),
                &*walkable,
                box_,
                &carried
            )
            .unwrap()
        )
        .as_deref(),
        Some("1 south, current 4 west, 1 south, 4 east")
    );
    assert_eq!(
        find(
            (4, 2),
            &goals(&[((4, 0), None)]),
            &*walkable,
            box_,
            &carried
        )
        .unwrap(),
        None
    );
    let expected: HashSet<Cell> = (0..6).flat_map(|x| [(x, 1), (x, 2)]).collect();
    assert_eq!(
        reached(
            (4, 2),
            &*walkable,
            box_,
            &Reach {
                carry: Some(&turned),
                ..Reach::default()
            }
        )
        .unwrap()
        .keys()
        .copied()
        .collect::<HashSet<Cell>>(),
        expected
    );
}

/// Shoal Cave: on its ice the player slides the way they stepped onto it, a cell at a time,
/// onto the floor past it or against a wall, where they stop on the ice (or_shoal_cave_ice_cavern,
/// spike 246). A way turns only where a slide stops, and ends only there.
#[test]
fn test_on_ice_the_player_slides_the_way_they_came_until_a_wall_or_the_floor_stops_them() {
    let rows = ["#.#.##", ".~~~~.", "......"];
    let (walkable, box_) = drawn(&rows);
    let cells = grid(&rows);
    let slide =
        move |cell: Cell| -> Result<bool> { Ok(cells[cell.1 as usize][cell.0 as usize] == b'~') };
    let sliding = Options {
        slide: Some(&slide),
        ..plain()
    };
    // West along the ice the player slides past the gap at (1, 0) onto the floor at (0, 1), so
    // the way goes round below and slides north into the gap.
    assert_eq!(
        said(
            find(
                (5, 1),
                &goals(&[((1, 0), None)]),
                &*walkable,
                box_,
                &sliding
            )
            .unwrap()
        )
        .as_deref(),
        Some("1 south, 4 west, 2 north")
    );
    assert_eq!(
        said(
            find(
                (5, 1),
                &goals(&[((1, 0), None)]),
                &*walkable,
                box_,
                &plain()
            )
            .unwrap()
        )
        .as_deref(),
        Some("4 west, 1 north")
    );
    // (2, 1) is stopped on only against the wall north of it, from the floor below.
    assert_eq!(
        said(
            find(
                (5, 1),
                &goals(&[((2, 1), None)]),
                &*walkable,
                box_,
                &sliding
            )
            .unwrap()
        )
        .as_deref(),
        Some("1 south, 3 west, 1 north")
    );
    let ends = reached(
        (5, 1),
        &*walkable,
        box_,
        &Reach {
            slide: Some(&slide),
            ..Reach::default()
        },
    )
    .unwrap();
    assert!(ends.contains_key(&(2, 1)) && ends.contains_key(&(4, 1)));
    // Without the floor below, the ice is only slid along, end to end, past both gaps.
    let along = reached(
        (0, 1),
        &*walkable,
        Box {
            west: 0,
            north: 0,
            east: 5,
            south: 1,
        },
        &Reach {
            slide: Some(&slide),
            ..Reach::default()
        },
    )
    .unwrap();
    assert_eq!(
        along.keys().copied().collect::<HashSet<Cell>>(),
        HashSet::from([(0, 1), (5, 1)])
    );
}

/// Going onto water to surf costs more than a step: the way on foot is taken unless the
/// way over the water saves more than the toll.
#[test]
fn test_a_toll_is_paid_only_where_the_way_it_saves_is_longer() {
    let rows = ["......", "~~~~~.", "......"];
    let (walkable, box_) = drawn(&rows);
    let toll_rows = grid(&rows);
    let toll = move |cell: Cell, step: Cell| -> Result<i64> {
        Ok(
            if toll_rows[step.1 as usize][step.0 as usize] == b'~'
                && toll_rows[cell.1 as usize][cell.0 as usize] != b'~'
            {
                10
            } else {
                0
            },
        )
    };
    let tolled = Options {
        toll: Some(&toll),
        ..plain()
    };
    let path = find((0, 0), &goals(&[((0, 2), None)]), &*walkable, box_, &tolled).unwrap();
    assert_eq!(said(path).as_deref(), Some("2 south"));
    let path = find(
        (4, 0),
        &goals(&[((4, 2), None)]),
        &*walkable,
        box_,
        &plain(),
    )
    .unwrap();
    assert_eq!(said(path).as_deref(), Some("2 south"));
    let path = find((4, 0), &goals(&[((4, 2), None)]), &*walkable, box_, &tolled).unwrap();
    assert_eq!(said(path).as_deref(), Some("1 east, 2 south, 1 west"));
}

#[test]
fn test_a_leg_ends_where_what_it_is_walked_with_changes() {
    let path = [(0, 0), (0, 1), (0, 2), (0, 3), (1, 3)];
    let water: HashSet<Cell> = HashSet::from([(0, 2), (0, 3), (1, 3)]);
    let how =
        |_cell: Cell, step: Cell| Ok(if water.contains(&step) { "Surf" } else { "" }.to_string());
    let runs = legs(&path, Some(&how)).unwrap();
    assert_eq!(
        runs,
        vec![
            Leg::new(SOUTH, 1, 1),
            Leg {
                how: "Surf".to_string(),
                ..Leg::new(SOUTH, 2, 3)
            },
            Leg {
                how: "Surf".to_string(),
                ..Leg::new(EAST, 1, 4)
            },
        ]
    );
    assert_eq!(spoken(&runs), "1 south, Surf 2 south, Surf 1 east");
}

#[test]
fn test_a_search_stays_inside_its_box() {
    let (walkable, _) = drawn(&["......"; 3]);
    let inside = Box {
        west: 0,
        north: 0,
        east: 3,
        south: 2,
    };
    assert_eq!(
        find(
            (0, 0),
            &goals(&[((5, 0), None)]),
            &*walkable,
            inside,
            &plain()
        )
        .unwrap(),
        None
    );
}

#[test]
fn test_standing_on_a_goal_is_a_path_of_one_cell() {
    let (walkable, box_) = drawn(&["..."]);
    assert_eq!(
        find(
            (1, 0),
            &goals(&[((1, 0), Some(EAST))]),
            &*walkable,
            box_,
            &plain()
        )
        .unwrap(),
        Some(vec![Step {
            cell: (1, 0),
            state: Vec::new(),
            moved: None,
            standing: None,
        }])
    );
}

/// The search gives back each step with its state, so nothing walks the way again to learn it;
/// a jump keeps the state it starts with, the ledge's cell too.
#[test]
fn test_each_cell_of_a_way_has_the_state_the_search_found_there() {
    let rows = ["......", "vvvvv.", "......"];
    let (walkable, box_) = drawn(&rows);
    let counted = |state: &[i64], _cell: Cell, _step: Cell| -> Result<Option<State>> {
        Ok(Some(vec![state[0] + 1]))
    };
    let walked = find(
        (0, 0),
        &goals(&[((2, 0), None)]),
        &*walkable,
        box_,
        &Options {
            state: vec![0],
            through: Some(&counted),
            ..plain()
        },
    )
    .unwrap()
    .unwrap();
    let states: Vec<State> = walked.into_iter().map(|step| step.state).collect();
    assert_eq!(states, [vec![0], vec![1], vec![2]]);
    let ledge = ledges(&rows);
    let jumped = find(
        (0, 0),
        &goals(&[((0, 2), None)]),
        &*walkable,
        box_,
        &Options {
            ledge: Some(&*ledge),
            state: vec![0],
            through: Some(&counted),
            ..plain()
        },
    )
    .unwrap();
    let step = |cell: Cell| Step {
        cell,
        state: vec![0],
        moved: None,
        standing: None,
    };
    assert_eq!(jumped, Some(vec![step((0, 0)), step((0, 1)), step((0, 2))]));
}

#[test]
fn test_legs_say_where_along_the_path_each_ends() {
    let path = [(0, 2), (1, 2), (2, 2), (2, 1), (2, 0)];
    assert_eq!(
        legs(&path, None).unwrap(),
        vec![Leg::new(EAST, 2, 2), Leg::new(NORTH, 2, 4)]
    );
    assert_eq!(spoken(&legs(&path, None).unwrap()), "2 east, 2 north");
    assert_eq!(legs(&path[..1], None).unwrap(), vec![]);
}

/// Lumiose's boulevards (spike 105): up walks the way the camera looks, a held left or right
/// turns it a quarter, and down walks back without turning it, so a leg to one side is a hold
/// and one behind is steps back, the camera still looking the way it did.
#[test]
fn test_a_way_is_said_from_the_camera_for_a_player_whose_keys_work_from_it() {
    let way = [
        Leg::new(NORTH, 3, 3),
        Leg::new(EAST, 5, 8),
        Leg::new(NORTH, 2, 10),
        Leg::new(SOUTH, 1, 11),
        Leg::new(WEST, 2, 13),
    ];
    assert_eq!(
        turned(&way, NORTH, false, false).unwrap(),
        "3 forward, hold right, 5 forward, hold left, 2 forward, 1 back, hold left, 2 forward"
    );
    assert_eq!(
        turned(&[Leg::new(WEST, 4, 4)], NORTH, false, false).unwrap(),
        "hold left, 4 forward"
    );
}

/// A tap leaves the camera anywhere, and up walks across the street at its angle; a hold
/// always settles it a quarter from the way it is nearest, so one each way lines it up, and a
/// first leg to one side needs only its own hold (spike 105).
#[test]
fn test_a_camera_left_between_two_ways_is_straightened_before_walking_ahead_or_back() {
    assert_eq!(
        turned(&[Leg::new(NORTH, 5, 5)], NORTH, true, false).unwrap(),
        "camera angled, hold left, hold right, 5 forward"
    );
    assert_eq!(
        turned(
            &[Leg::new(SOUTH, 2, 2), Leg::new(EAST, 1, 3)],
            NORTH,
            true,
            false
        )
        .unwrap(),
        "camera angled, hold left, hold right, 2 back, hold right, 1 forward"
    );
    assert_eq!(
        turned(&[Leg::new(EAST, 4, 4)], NORTH, true, false).unwrap(),
        "hold right, 4 forward"
    );
}

/// Glittering Cave (spike 239): left and right turn the player a quarter and down turns them
/// round, the camera swinging after them, and only up walks, so every leg not ahead is a turn and
/// its steps forward. The camera settles on its own: an angle adds nothing.
#[test]
fn test_a_way_is_said_as_turns_for_a_player_the_camera_turns_with() {
    let way = [
        Leg::new(NORTH, 3, 3),
        Leg::new(EAST, 5, 8),
        Leg::new(NORTH, 2, 10),
        Leg::new(SOUTH, 1, 11),
        Leg::new(WEST, 2, 13),
    ];
    let said = "3 forward, turn right, 5 forward, turn left, 2 forward, turn around, 1 forward, \
                turn right, 2 forward";
    assert_eq!(turned(&way, NORTH, false, true).unwrap(), said);
    assert_eq!(turned(&way, NORTH, true, true).unwrap(), said);
}

#[test]
fn test_a_bearing_is_the_way_it_is_nearest_and_how_far_off_it() {
    let ways: Vec<&str> = [10.0, 50.0, 181.0, 314.0, 316.0]
        .into_iter()
        .map(|bearing| nearest(bearing).unwrap())
        .collect();
    assert_eq!(ways, [NORTH, EAST, SOUTH, WEST, NORTH]);
    assert!(
        off(80.0, EAST).unwrap() == -10.0
            && off(10.0, NORTH).unwrap() == 10.0
            && off(350.0, NORTH).unwrap() == -10.0
    );
}

#[test]
fn test_a_place_is_said_from_the_way_the_player_faces() {
    assert_eq!(facing((0, 0), (8, -9), NORTH).unwrap(), "9 ahead 8 right");
    assert_eq!(facing((0, 0), (8, -9), EAST).unwrap(), "8 ahead 9 left");
    assert_eq!(facing((0, 0), (0, 3), NORTH).unwrap(), "3 behind");
    assert_eq!(facing((2, 2), (2, 2), WEST).unwrap(), "here");
}

/// Spike 167: each of Sootopolis Gym's rooms of thin ice is cleared by stepping on every tile
/// once and last on an exit, the top row's middle three, the blocks of floor among the ice
/// crossed as often as wanted. Its first room, 5 by 5, cannot be done from a corner's colour,
/// and its top room, 78 tiles round three blocks, was not done by Warnsdorff's rule alone.
#[test]
fn test_thin_ice_is_crossed_over_every_tile_once_and_left_by_an_exit() {
    type Room = (HashSet<Cell>, HashSet<Cell>, Vec<Cell>);

    fn room(corner: Cell, size: (i64, i64), blocks: &[Cell]) -> Room {
        let cells: HashSet<Cell> = (0..size.0)
            .flat_map(|x| (0..size.1).map(move |z| (corner.0 + x, corner.1 + z)))
            .collect();
        let free: HashSet<Cell> = blocks
            .iter()
            .flat_map(|&(x, z)| (0..3).flat_map(move |dx| (0..3).map(move |dz| (x + dx, z + dz))))
            .collect();
        (
            cells.difference(&free).copied().collect(),
            free,
            [17, 18, 19].iter().map(|&x| (x, corner.1)).collect(),
        )
    }

    let rooms: [(Room, Cell); 3] = [
        (room((16, 48), (5, 5), &[]), (18, 52)),
        (room((15, 36), (7, 7), &[(17, 38)]), (17, 42)),
        (
            room((11, 24), (15, 7), &[(13, 26), (17, 26), (21, 26)]),
            (19, 30),
        ),
    ];
    for ((once, free, exits), entry) in &rooms {
        let way = cover(
            *entry,
            once.iter().copied(),
            free.iter().copied(),
            exits.iter().copied(),
        )
        .expect("a way over the ice");
        assert!(exits.contains(&way[way.len() - 1]));
        assert!(
            once.iter()
                .all(|cell| way.iter().filter(|c| *c == cell).count() == 1)
        );
        assert!(
            way.iter()
                .all(|cell| once.contains(cell) || free.contains(cell))
        );
        assert!(
            way.windows(2)
                .all(|pair| (pair[0].0 - pair[1].0).abs() + (pair[0].1 - pair[1].1).abs() == 1)
        );
    }
    let (first, free, exits) = room((16, 48), (5, 5), &[]);
    assert_eq!(
        cover(
            (17, 52),
            first.iter().copied(),
            free.iter().copied(),
            exits.iter().copied()
        ),
        None
    );
}

/// Where up walks west, as in Parfum Palace's garden (spike 230), the world's north is right's
/// way, said "east", and its west up's.
#[test]
fn test_a_way_of_the_compass_is_said_as_the_key_that_walks_it() {
    walked(3);
    // Python's `finally`: the compass is turned back before anything is asserted.
    let said = (
        spoken(&[Leg::new("north", 39, 39), Leg::new("west", 6, 45)]),
        way("south-west"),
    );
    walked(0);
    assert_eq!(said.0, "39 east, 6 north");
    assert_eq!(said.1, "northwest");
    assert_eq!(way("north"), "north");
}

/// X left up walking west and Sun's camera leaning: the next game's ways are the compass's.
#[test]
fn test_a_session_starts_with_ways_by_the_compass_whatever_the_last_game_left() {
    use crate::core::pathfind::{leaning, start};

    walked(3);
    leaning(-1, Some(-41.4));
    start(false);
    assert_eq!(way("north"), "north");
    assert_eq!(spoken(&[Leg::new("north", 39, 39)]), "39 north");
}

/// ADR-0013: "4 east, 1 north" under `[pa3ds.ui] pauses`, as screen text is; a space apart
/// without, as it ships.
#[test]
fn test_a_bearing_s_two_ways_are_a_comma_apart_under_pauses() {
    use crate::core::pathfind::pausing;
    use crate::games::common::field::things::bearing;

    assert_eq!(bearing((0, 0), (4, -1)).unwrap(), "4 east 1 north");
    pausing(true);
    // Python's `finally`: the pauses are turned back off before anything is asserted.
    let said = (
        bearing((0, 0), (4, -1)),
        facing((0, 0), (1, -9), "north"),
        bearing((0, 0), (0, 0)),
    );
    pausing(false);
    assert_eq!(said.0.unwrap(), "4 east, 1 north");
    assert_eq!(said.1.unwrap(), "9 ahead, 1 right");
    assert_eq!(said.2.unwrap(), "here");
}

/// Route 1's camera: up walked 41 degrees west of north (spike 119), and a leg north on the
/// map, said "north", walked the player into the boulders west (sun_pathfinding_glitch). Up and
/// right together walk 4 degrees east of north.
#[test]
fn test_a_way_is_said_by_the_pad_s_eighth_walking_nearest_it() {
    use crate::core::pathfind::leaning;

    leaning(-1, Some(-41.4));
    assert_eq!(
        spoken(&[Leg::new("north", 9, 9), Leg::new("west", 3, 12)]),
        "9 northeast, 3 northwest"
    );
    assert_eq!(way("south-east"), "south");
    // A leg the camera's regions say up will walk otherwise at its start is said by them.
    assert_eq!(
        spoken(&[
            Leg {
                lean: Some(0),
                ..Leg::new("north", 9, 9)
            },
            Leg {
                lean: Some(1),
                ..Leg::new("north", 2, 11)
            },
        ]),
        "9 north, 2 northwest"
    );
}

/// Under Route 1's camera a thing 6 north is walked 6 up and right, then 1 up: "6 northeast 1
/// north", the longer first. Under a camera looking straight north a thing 4 east and 1 north is
/// 3 east and 1 northeast, the pad's two ways either side of it.
#[test]
fn test_a_bearing_is_split_along_the_pad_s_two_ways_either_side_of_it() {
    use crate::core::pathfind::leaning;
    use crate::games::common::field::things::bearing;

    leaning(-1, Some(-41.4));
    assert_eq!(bearing((0, 0), (0, -6)).unwrap(), "6 northeast 1 north");
    leaning(0, Some(0.0));
    assert_eq!(bearing((0, 0), (4, -1)).unwrap(), "3 east 1 northeast");
    assert_eq!(bearing((0, 0), (0, 5)).unwrap(), "5 south");
    assert_eq!(bearing((0, 0), (0, 0)).unwrap(), "here");
}

/// P searches on a thread of its own, which only a flag the search looks at can stop: a new
/// P press, or a search too long.
#[test]
fn test_a_search_given_up_from_outside_stops_where_it_stands() {
    use std::sync::{Arc, Mutex};

    use crate::core::pathfind::{Event, stopping};
    use crate::py::Kind;

    let given_up = Arc::new(Event::new());
    given_up.set();
    let ended: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    let search = {
        let (given_up, ended) = (given_up.clone(), ended.clone());
        move || {
            stopping(Some(given_up));
            let (walkable, box_) = drawn(&["....", "...."]);
            match find(
                (0, 0),
                &goals(&[((3, 1), None)]),
                &*walkable,
                box_,
                &plain(),
            ) {
                Err(error) if error.is(Kind::StoppedError) => {
                    ended.lock().unwrap().push("stopped".to_string());
                }
                Err(error) => panic!("{error:?}"),
                Ok(_) => {}
            }
        }
    };

    let thread = std::thread::spawn(search);
    thread.join().unwrap();
    assert_eq!(*ended.lock().unwrap(), ["stopped"]);
    let (walkable, box_) = drawn(&["....", "...."]);
    assert!(
        find(
            (0, 0),
            &goals(&[((3, 1), None)]),
            &*walkable,
            box_,
            &plain()
        )
        .unwrap()
        .is_some()
    );
}
