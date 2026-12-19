//! Ways through big boulders, each pushed where its whole size goes (`field.boulder`).

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::pathfind::{self, Cell};
use crate::games::common::field::boulder::{Boulder, Boulders, pushed_from};
use crate::games::common::field::chunk::{BLOCKED, CHUNK, Chunk};
use crate::games::common::field::ground::{Ground, Of, STRENGTH};
use crate::games::common::field::things::{Field, Interactable};
use crate::py;

const BOULDER: i64 = 0x2009;

fn square(at: Cell) -> Boulder {
    [0, 1]
        .into_iter()
        .flat_map(|i| [0, 1].map(|j| (at.0 + i, at.1 + j)))
        .collect()
}

/// Shift and P's ground over `floor`, with a boulder at each of `boulders`.
fn ground(floor: &BTreeSet<Cell>, boulders: &[Cell], holes: &BTreeSet<Cell>) -> Ground {
    let words = (0..CHUNK * CHUNK)
        .map(|i| {
            let cell = (py::modulo(i, CHUNK), py::floordiv(i, CHUNK));
            if floor.contains(&cell) { 0 } else { BLOCKED }
        })
        .collect();
    let items = (1..).zip(boulders).map(|(source, &at)| Interactable {
        size: (2, 2),
        code: BOULDER,
        source,
        move_model: true,
        pushes: Some(Vec::new()),
        ..Interactable::new("obstacles", "object", at)
    });
    let r#where = Field {
        interactables: items.collect(),
        ..Field::new(0x178, (0, 0))
    };
    let made = Ground::of(
        &r#where,
        Of {
            chunks: vec![Arc::new(Chunk::new((0, 0), words))],
            clears: IndexMap::from([(BOULDER, STRENGTH)]),
            ..Of::default()
        },
    )
    .unwrap();
    let boulders = Boulders {
        holes: holes.iter().copied().collect(),
        ..(*made.boulders).clone()
    };
    Ground {
        hm: true,
        boulders: Arc::new(boulders),
        ..made
    }
}

/// Where the boulders stand, and the cells of the holes none fills.
type Room = (BTreeSet<Cell>, BTreeSet<Cell>);

/// The player, the boulders and the holes after a step `way`, by the rule measured in the
/// game, or None where the step is not taken. `floor` has the holes' cells, floor once filled.
fn step(floor: &BTreeSet<Cell>, now: &Room, cell: Cell, way: &str) -> Option<(Cell, Room)> {
    let (mut boulders, mut holes) = now.clone();
    let (dx, dz) = pathfind::step_of(way).unwrap();
    let to = (cell.0 + dx, cell.1 + dz);
    let walked_into = boulders
        .iter()
        .copied()
        .find(|&at| square(at).contains(&to));
    if let Some(at) = walked_into {
        let moved = (at.0 + dx, at.1 + dz);
        boulders.remove(&at);
        let on = square(moved);
        if !on.is_subset(floor)
            || boulders
                .iter()
                .any(|&other| !on.is_disjoint(&square(other)))
        {
            return None;
        }
        if on.is_subset(&holes) {
            holes.retain(|cell| !on.contains(cell));
        } else {
            boulders.insert(moved);
        }
    }
    (floor.contains(&to) && !holes.contains(&to)).then_some((to, (boulders, holes)))
}

/// The fewest pushes from `start` to `goal`, every state looked at in turn.
fn fewest(
    floor: &BTreeSet<Cell>,
    holes: &BTreeSet<Cell>,
    boulders: &[Cell],
    start: Cell,
    goal: Cell,
) -> Option<i64> {
    let whole: BTreeSet<Cell> = floor.union(holes).copied().collect();
    let first = (start, (boulders.iter().copied().collect(), holes.clone()));
    let mut spent: HashMap<(Cell, Room), i64> = HashMap::from([(first.clone(), 0)]);
    let mut todo = VecDeque::from([first]);
    while let Some(state) = todo.pop_front() {
        if state.0 == goal {
            return Some(spent[&state]);
        }
        for (way, _by) in pathfind::STEPS {
            let Some(after) = step(&whole, &state.1, state.0, way) else {
                continue;
            };
            let pushed = after.1 != state.1;
            let cost = spent[&state] + i64::from(pushed);
            if spent.get(&after).is_none_or(|&known| cost < known) {
                spent.insert(after.clone(), cost);
                if pushed {
                    todo.push_back(after);
                } else {
                    todo.push_front(after);
                }
            }
        }
    }
    None
}

/// The rooms' numbers, where Python's are `random.Random(seed)`'s: SplitMix64, whose rooms are
/// others than Python's and as many.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// `rng.random()`.
    fn random(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// `rng.sample(among, count)`.
    fn sample(&mut self, among: &[Cell], count: usize) -> Vec<Cell> {
        let mut left = among.to_vec();
        (0..count)
            .map(|_| left.remove((self.next() % left.len() as u64) as usize))
            .collect()
    }
}

/// A small room's floor, its hole, its boulders, and a start and an end that a walk round the
/// boulders does not join.
fn room(rng: &mut Random, hole: bool) -> (Room, Vec<Cell>, Cell, Cell) {
    let spots: Vec<Cell> = (1..9).flat_map(|x| (1..9).map(move |z| (x, z))).collect();
    loop {
        let mut floor: BTreeSet<Cell> = BTreeSet::new();
        for x in 1..10 {
            for z in 1..10 {
                if rng.random() > 0.2 {
                    floor.insert((x, z));
                }
            }
        }
        let holes = if hole {
            square(rng.sample(&spots, 1)[0])
        } else {
            BTreeSet::new()
        };
        floor.retain(|cell| !holes.contains(cell));
        let mut boulders: Vec<Cell> = Vec::new();
        for at in rng.sample(&spots, spots.len()) {
            let apart = |&one: &Cell| square(at).is_disjoint(&square(one));
            if boulders.len() < 4 && square(at).is_subset(&floor) && boulders.iter().all(apart) {
                boulders.push(at);
            }
        }
        let shut: HashSet<Cell> = boulders.iter().flat_map(|&at| square(at)).collect();
        let free: Vec<Cell> = floor
            .iter()
            .copied()
            .filter(|cell| !shut.contains(cell))
            .collect();
        if free.len() < 2 {
            continue;
        }
        let ends = rng.sample(&free, 2);
        let (start, goal) = (ends[0], ends[1]);
        let (mut beside, mut todo) = (HashSet::from([start]), vec![start]);
        while let Some((x, z)) = todo.pop() {
            for (_way, (dx, dz)) in pathfind::STEPS {
                let near = (x + dx, z + dz);
                if free.contains(&near) && beside.insert(near) {
                    todo.push(near);
                }
            }
        }
        if !beside.contains(&goal) {
            return ((floor, holes), boulders, start, goal);
        }
    }
}

/// A Trick House puzzle's way was blocked by a boulder it had pushed itself: each was taken for
/// gone once walked into. In a small room of any shape the way found makes the fewest pushes there
/// can be, every step of it is taken, and none is found only where there is none.
#[test]
fn test_a_way_through_boulders_has_the_fewest_pushes_and_can_be_walked() {
    let mut found = 0;
    for seed in 0..200 {
        let ((floor, holes), boulders, start, goal) = room(&mut Random(seed), seed % 2 == 1);
        let made = ground(&floor, &boulders, &holes);
        let goals = IndexMap::from([(goal, None)]);
        let way = made.find(start, &goals, "", None, false, None).unwrap();
        let pushes = fewest(&floor, &holes, &boulders, start, goal);
        assert_eq!(way.is_none(), pushes.is_none(), "seed {seed}");
        let Some(way) = way else {
            continue;
        };
        found += 1;
        let whole: BTreeSet<Cell> = floor.union(&holes).copied().collect();
        let cells = pathfind::cells(&way);
        let mut at = start;
        let mut standing: Room = (boulders.iter().copied().collect(), holes.clone());
        let made_pushes = made.pushed(&way);
        for (i, &cell) in (1..).zip(&cells[1..]) {
            let after = step(&whole, &standing, at, pathfind::towards(at, cell));
            let after = after.unwrap_or_else(|| panic!("seed {seed}, step {i}"));
            assert_eq!(after.0, cell, "seed {seed}");
            let pushed = made_pushes.contains(&i);
            assert_eq!(after.1 != standing, pushed, "seed {seed}, step {i}");
            (at, standing) = after;
        }
        assert_eq!(at, goal, "seed {seed}");
        assert_eq!(Some(made_pushes.len() as i64), pushes, "seed {seed}");
    }
    // Rooms with a way through are among them, whatever the numbers draw.
    assert!(found > 20, "{found} rooms with a way");
}

/// One of 60,000 rooms: a boulder pushed half over the hole from the south was pushed back
/// from the north, the player stepping onto the half of the hole it left open.
#[test]
fn test_no_push_steps_the_player_onto_the_hole_a_boulder_lay_half_over() {
    let drawn = [
        "#...#..", "#.AAS.#", "#.AAHH.", "##..HHG", "#.#.BB.", "#CC.BB.", "#CC#...",
    ];
    let (mut floor, mut holes) = (BTreeSet::new(), BTreeSet::new());
    for (z, row) in (1..).zip(drawn) {
        for (x, kind) in (0..).zip(row.chars()) {
            match kind {
                '#' => false,
                'H' => holes.insert((x, z)),
                _ => floor.insert((x, z)),
            };
        }
    }
    let boulders = [(4, 5), (2, 2), (1, 6)];
    let made = ground(&floor, &boulders, &holes);
    assert_eq!(fewest(&floor, &holes, &boulders, (4, 2), (6, 4)), None);
    let goals = IndexMap::from([((6, 4), None)]);
    let way = made.find((4, 2), &goals, "", None, false, None).unwrap();
    assert!(way.is_none());
}

/// Sun's boulders are six cells across, and one pushed at from a cell off the middle of its side
/// does not move; gen 6's, two across, move from either.
#[test]
fn test_a_wide_boulder_is_pushed_from_the_middle_of_its_side() {
    let small = square((4, 4));
    assert_eq!(pushed_from(&small, "east", 1).unwrap(), [(3, 4), (3, 5)]);
    let wide: Boulder = (0..6).flat_map(|x| (0..6).map(move |z| (x, z))).collect();
    assert_eq!(pushed_from(&wide, "north", 3).unwrap(), [(2, 8), (3, 8)]);
}
