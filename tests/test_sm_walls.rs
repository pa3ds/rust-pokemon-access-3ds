//! Sun's walls: an area's map blocks read from its block table, their floor and walls turned into
//! cells, in small fakes laid out as spike 114 read the ROM.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use indexmap::IndexMap;

use super::test_sm_zones::{event_data, f32s, part, record, u32le};
use crate::core::pathfind::{self, Options};
use crate::games::common::field::chunk::{CHUNK, Chunk};
use crate::games::common::field::ground::Ground;
use crate::games::sm::field::walls::{self, AreaWalls, Side, SunWalls};
use crate::games::sm::field::zones::{
    ACTION_RECORD, ACTION_SHAPE, ACTION_TYPE, ACTIONS, AREA_FILES, EVENTS, LEDGE, LINE, LedgeLine,
};
use crate::py::{Error, Kind, Result};

const CELL: f64 = 50.0;
/// A block's side in the fakes: twenty cells.
const SIZE: i64 = 1000;
const UP: (f64, f64, f64) = (0.0, 1.0, 0.0);
const EAST: (f64, f64, f64) = (1.0, 0.0, 0.0);
const WEST: (f64, f64, f64) = (-1.0, 0.0, 0.0);
const SOUTH: (f64, f64, f64) = (0.0, 0.0, 1.0);
const NORTH: (f64, f64, f64) = (0.0, 0.0, -1.0);

type Corner = (f64, f64, f64);
type Tri = (Corner, Corner, Corner, (f64, f64, f64), i64);

fn mesh(triangles: &[Tri]) -> Vec<u8> {
    let mut out = walls::MESH.to_vec();
    out.extend((triangles.len() as u32).to_le_bytes());
    for &(a, b, c, normal, kind) in triangles {
        let values = [
            a.0, a.1, a.2, 1.0, b.0, b.1, b.2, 1.0, c.0, c.1, c.2, 1.0, normal.0, normal.1,
            normal.2, 0.0,
        ];
        for value in values {
            out.extend((value as f32).to_le_bytes());
        }
        out.extend((kind as u32).to_le_bytes());
        out.extend(0xFFFFFFu32.to_le_bytes());
    }
    out
}

fn pack(magic: &[u8], entries: &[Vec<u8>]) -> Vec<u8> {
    let head = 4 + 4 * (entries.len() as i64 + 1);
    let mut offsets = vec![head];
    for entry in entries {
        offsets.push(offsets[offsets.len() - 1] + entry.len() as i64);
    }
    let mut out = magic.to_vec();
    out.extend((entries.len() as u16).to_le_bytes());
    for offset in offsets {
        out.extend((offset as u32).to_le_bytes());
    }
    out.extend(entries.concat());
    out
}

fn floor(west: f64, north: f64, east: f64, south: f64) -> Vec<Tri> {
    floor_at(west, north, east, south, 1, 0.0)
}

/// `floor(west, north, east, south, kind, y=...)`.
fn floor_at(west: f64, north: f64, east: f64, south: f64, kind: i64, y: f64) -> Vec<Tri> {
    vec![
        (
            (west, y, north),
            (east, y, north),
            (west, y, south),
            UP,
            kind,
        ),
        (
            (east, y, north),
            (east, y, south),
            (west, y, south),
            UP,
            kind,
        ),
    ]
}

/// A floor from its four corners, (x, y, z), which may be at different heights.
fn slope(nw: Corner, ne: Corner, se: Corner, sw: Corner) -> Vec<Tri> {
    vec![(nw, ne, sw, UP, 1), (ne, se, sw, UP, 1)]
}

/// An upright wall from `a` to `b`, seen from above as (x, z), facing `facing`, from y -25 to
/// 425.
fn wall(a: (f64, f64), b: (f64, f64), facing: (f64, f64, f64)) -> Vec<Tri> {
    wall_over(a, b, facing, -25.0, 425.0)
}

/// An upright wall from `a` to `b`, seen from above as (x, z), facing `facing`, from y `low`
/// to `high`.
fn wall_over(
    a: (f64, f64),
    b: (f64, f64),
    facing: (f64, f64, f64),
    low: f64,
    high: f64,
) -> Vec<Tri> {
    let ((ax, az), (bx, bz)) = (a, b);
    vec![
        (
            (ax, low, az),
            (bx, low, bz),
            (ax, high, az),
            facing,
            0xFFFFFFFF,
        ),
        (
            (bx, low, bz),
            (bx, high, bz),
            (ax, high, az),
            facing,
            0xFFFFFFFF,
        ),
    ]
}

/// `block(floor_, walls_)`: no barriers, no shore and no edge.
fn block(floor_: &[Tri], walls_: &[Tri]) -> Vec<u8> {
    block_with(floor_, walls_, &[], &[], &[])
}

/// A map block's file: its model, five empty entries, the floor and a pack of four wall
/// meshes, the second the shore's, the third the story's barriers and the fourth rough
/// ground's edge.
fn block_with(
    floor_: &[Tri],
    walls_: &[Tri],
    barriers: &[Tri],
    shore: &[Tri],
    edge: &[Tri],
) -> Vec<u8> {
    let wall_meshes = pack(
        walls::PACK,
        &[mesh(walls_), mesh(shore), mesh(barriers), mesh(edge)],
    );
    pack(
        walls::PACK,
        &[
            b"gfmodel".to_vec(),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            mesh(floor_),
            wall_meshes,
        ],
    )
}

/// `table(width, height, files)`: no alternates.
fn table(width: i64, height: i64, files: &IndexMap<(i64, i64), i64>) -> Vec<u8> {
    table_with(width, height, files, &IndexMap::new())
}

/// An area's block table, a 'TR' pack of one, with its alternates: a block's file in each
/// variant.
fn table_with(
    width: i64,
    height: i64,
    files: &IndexMap<(i64, i64), i64>,
    alternates: &IndexMap<((i64, i64), i64), i64>,
) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    for value in [width, height, SIZE, 0, alternates.len() as i64] {
        body.extend((value as u32).to_le_bytes());
    }
    for z in 0..height {
        for x in 0..width {
            let file = files.get(&(x, z)).copied().unwrap_or(walls::NO_FILE);
            body.extend((file as u16).to_le_bytes());
            body.extend(0xFFFFu16.to_le_bytes());
            body.extend(0xFFFFu16.to_le_bytes());
            body.extend(0u16.to_le_bytes());
            body.extend(0u32.to_le_bytes());
        }
    }
    for (&((x, z), number), &file) in alternates {
        for value in [x, z, number, file] {
            body.extend((value as u16).to_le_bytes());
        }
        body.extend(0xFFFFFFFFu32.to_le_bytes());
    }
    pack(walls::TABLE, &[body])
}

/// A block of floor with a room walled in from x and z 110 to 890, facing in; a door in its
/// south wall from 475 to 575, which leaves one cell open between its sides; and a bed from
/// (610, 160) to (810, 360), walled all round and facing out, with floor under it.
fn room() -> Vec<u8> {
    let size = SIZE as f64;
    block(
        &floor(0.0, 0.0, size, size),
        &[
            wall((110.0, 110.0), (890.0, 110.0), SOUTH),
            wall((110.0, 110.0), (110.0, 890.0), EAST),
            wall((890.0, 110.0), (890.0, 890.0), WEST),
            wall((110.0, 890.0), (475.0, 890.0), NORTH),
            wall((575.0, 890.0), (890.0, 890.0), NORTH),
            wall((475.0, 890.0), (475.0, 960.0), EAST),
            wall((575.0, 890.0), (575.0, 960.0), WEST),
            wall((610.0, 160.0), (810.0, 160.0), NORTH),
            wall((610.0, 160.0), (610.0, 360.0), WEST),
            wall((810.0, 160.0), (810.0, 360.0), EAST),
            wall((610.0, 360.0), (810.0, 360.0), SOUTH),
        ]
        .concat(),
    )
}

fn area(files: &IndexMap<(i64, i64), Vec<u8>>) -> AreaWalls {
    area_with(files, true, &[])
}

/// `area(files, heights=..., lines=...)`.
fn area_with(
    files: &IndexMap<(i64, i64), Vec<u8>>,
    heights: bool,
    lines: &[LedgeLine],
) -> AreaWalls {
    let numbered: IndexMap<(i64, i64), i64> = files
        .keys()
        .enumerate()
        .map(|(index, &place)| (place, index as i64))
        .collect();
    let grid = walls::block_table(&table(3, 3, &numbered)).unwrap();
    let blocks: IndexMap<(i64, i64), Vec<u8>> = grid
        .files
        .keys()
        .map(|&place| (place, files[&place].clone()))
        .collect();
    walls::rasterize(&grid, &blocks, CELL, heights, lines).unwrap()
}

fn ground_of(chunks: Vec<Chunk>) -> Ground {
    Ground {
        chunks: chunks.into_iter().map(Arc::new).collect(),
        ..Ground::default()
    }
}

fn places(files: Vec<((i64, i64), Vec<u8>)>) -> IndexMap<(i64, i64), Vec<u8>> {
    files.into_iter().collect()
}

/// The way P finds from a player standing at `height`, on the chunks the area gives it.
fn way(
    ground: &AreaWalls,
    start: (i64, i64),
    goal: (i64, i64),
    height: f64,
) -> Option<Vec<(i64, i64)>> {
    let land = ground_of(
        ground
            .chunks(None, 0, Some(start), 0, Some(height), None, &[])
            .unwrap(),
    );
    let goals = IndexMap::from([(goal, None)]);
    let found = pathfind::find(
        start,
        &goals,
        &|cell| land.passable(cell),
        land.r#box(start, [goal]).unwrap(),
        &Options::default(),
    )
    .unwrap();
    found.map(|found| pathfind::cells(&found))
}

#[test]
fn test_a_mesh_is_its_triangles_corners_normal_and_kind() {
    let triangles = walls::mesh(&mesh(&[(
        (1.0, 2.0, 3.0),
        (4.0, 5.0, 6.0),
        (7.0, 8.0, 9.0),
        UP,
        31,
    )]))
    .unwrap();
    assert_eq!(triangles.len(), 1);
    let triangle = &triangles[0];

    assert_eq!(
        triangle.corners,
        [(1.0, 2.0, 3.0), (4.0, 5.0, 6.0), (7.0, 8.0, 9.0)]
    );
    assert_eq!(triangle.normal, UP);
    assert_eq!(triangle.kind, 31);
    assert!(walls::mesh(b"BG\x00\x00").unwrap_err().is(Kind::RomError));
}

#[test]
fn test_a_block_table_places_each_block_by_its_record_row_by_row() {
    let files = IndexMap::from([((0, 0), 220), ((2, 0), 231), ((1, 1), 228)]);
    let read = walls::block_table(&table(3, 2, &files)).unwrap();

    assert_eq!((read.width, read.height, read.size), (3, 2, SIZE));
    assert_eq!(read.files, files);
}

#[test]
fn test_a_cell_is_open_on_floor_and_more_than_half_a_cell_from_a_wall() {
    let ground = area(&places(vec![((0, 0), room())]));

    assert_eq!(ground.open((6, 12)), Some(true));
    assert_eq!(
        ground.open((2, 12)),
        Some(false),
        "15 units from the west wall"
    );
    assert_eq!(ground.open((3, 12)), Some(true), "65 units from it");
    assert_eq!(
        ground.open((10, 18)),
        Some(true),
        "in the door, 50 units from either side"
    );
    assert_eq!(ground.open((9, 18)), Some(false), "on the door's side");
    assert_eq!(ground.open((25, 5)), None, "no block of the area holds it");
}

#[test]
fn test_a_cell_with_no_floor_under_it_is_closed() {
    let ground = area(&places(vec![(
        (0, 0),
        block(&floor(0.0, 0.0, 250.0, SIZE as f64), &[]),
    )]));

    assert_eq!(ground.open((4, 4)), Some(true));
    assert_eq!(ground.open((6, 4)), Some(false));
}

#[test]
fn test_a_wall_on_the_line_between_two_cells_closes_the_one_behind_it() {
    let size = SIZE as f64;
    let ground = area(&places(vec![(
        (0, 0),
        block(
            &floor(0.0, 0.0, size, size),
            &wall((0.0, 200.0), (size, 200.0), SOUTH),
        ),
    )]));

    assert_eq!(
        ground.open((4, 4)),
        Some(true),
        "in front of the wall, which faces south"
    );
    assert_eq!(ground.open((4, 3)), Some(false), "behind it");
}

/// Brooklet Hill's pond as its block has it (sun_brooklet_hill_3): floor of kind 21 below
/// the path's, and between them a wall of the second mesh, the shore, closing a row of the
/// path's cells. The shore is part of the water, and where it meets the path is the edge P walks
/// up to. A rock in the water closes cells and parts nothing, as Kala'e Bay's do not; a deck
/// over it is no water; a shore wall on dry land, with no water by it, is none; nor is a strip
/// of water a wall closes all along, as Kala'e Bay's at the foot of its western cliff; and nor
/// is a pool with no shore, which Lapras is never called onto, as the one west of the pond.
#[test]
fn test_water_is_a_patch_with_its_shore_round_a_rock_and_not_under_a_deck() {
    let size = SIZE as f64;
    let shore = [
        wall((0.0, 525.0), (size, 525.0), NORTH),
        wall((125.0, 125.0), (125.0, 275.0), EAST),
    ]
    .concat();
    let rocks = [
        wall((325.0, 825.0), (375.0, 825.0), NORTH),
        wall((375.0, 825.0), (375.0, 875.0), EAST),
        wall((375.0, 875.0), (325.0, 875.0), SOUTH),
        wall((325.0, 875.0), (325.0, 825.0), WEST),
        wall((975.0, 0.0), (975.0, 300.0), WEST),
    ]
    .concat();
    let pond = [
        floor(0.0, 0.0, 950.0, 550.0),
        floor(950.0, 300.0, size, 550.0),
        floor_at(950.0, 0.0, size, 300.0, 21, -30.0),
        floor_at(0.0, 550.0, size, size, 21, -30.0),
        floor_at(800.0, 700.0, 900.0, 800.0, 1, 80.0),
    ]
    .concat();
    let pool = block(
        &[
            floor(2000.0, 0.0, 3000.0, 500.0),
            floor_at(2000.0, 500.0, 3000.0, size, 21, -30.0),
        ]
        .concat(),
        &[],
    );
    let ground = area(&places(vec![
        ((0, 0), block_with(&pond, &rocks, &[], &shore, &[])),
        ((2, 0), pool),
    ]));

    let [water] = &ground.waters[..] else {
        panic!("{:?}", ground.waters)
    };
    assert!(
        ground.open((45, 15)) == Some(true) && !water.inside.contains(&(45, 15)),
        "a pool, no shore"
    );
    assert_eq!(ground.open((5, 10)), Some(false), "the shore");
    assert!(water.edge.contains(&(5, 10)));
    assert!(!water.inside.contains(&(5, 9)), "the path");
    assert!(water.inside.contains(&(5, 12)) && !water.edge.contains(&(5, 12)));
    assert!(
        !water.inside.contains(&(16, 14)) && water.edge.contains(&(15, 14)),
        "the deck and beside it"
    );
    assert!(
        ground.open((6, 16)) == Some(false) && water.inside.contains(&(6, 16)),
        "the rock"
    );
    assert!(
        ground.open((2, 3)) == Some(false) && !water.inside.contains(&(2, 3)),
        "a shore with no water"
    );
    assert!(
        ground.open((19, 3)) == Some(false) && !water.inside.contains(&(19, 3)),
        "water walled in"
    );
    // Lapras is called from the path across the shore's row, and ridden back the same way; the
    // rock has no land by it, and the shore with no water nothing to jump to. It lands where its
    // body fits: the water's first row is 50 off the shore's wall, the next 100.
    assert!(ground.shores.contains(&((5, 9), (5, 12))));
    let lands: HashSet<i64> = ground.shores.iter().map(|(land, _water)| land.1).collect();
    assert_eq!(lands, HashSet::from([9]));
    let lands: HashSet<i64> = ground.shores.iter().map(|(_land, water)| water.1).collect();
    assert_eq!(lands, HashSet::from([12]));
    let tile = &ground.chunks(None, 0, None, 0, None, None, &[]).unwrap()[0];
    let any = crate::games::common::field::chunk::ANY_FLOOR;
    assert!(
        tile.water((5, 11), any).unwrap()
            && tile.water((5, 12), any).unwrap()
            && !tile.water((5, 9), any).unwrap()
    );
}

/// Route 12's rough ground: floor of kind 20 inside walls of the fourth mesh, which stop a
/// walker and Mudsdale rides over (spike 346). Mudsdale is called from the path and lands
/// where its body fits, kept off every wall but the edge's; and the edge's cells beside the
/// path are not rough ground, where a walker kept off the edge stands.
#[test]
fn test_rough_ground_is_its_floor_inside_its_edge_which_mudsdale_jumps_and_rides_over() {
    let size = SIZE as f64;
    let edge = wall((0.0, 525.0), (size, 525.0), NORTH);
    let floors = [
        floor(0.0, 0.0, size, 550.0),
        floor_at(0.0, 550.0, size, size, 20, 0.0),
    ]
    .concat();
    let ground = area(&places(vec![(
        (0, 0),
        block_with(&floors, &[], &[], &[], &edge),
    )]));

    let [rough] = &ground.roughs[..] else {
        panic!("{:?}", ground.roughs)
    };
    assert!(ground.waters.is_empty());
    assert!(
        ground.open((5, 10)) == Some(false) && rough.inside.contains(&(5, 10)),
        "the edge"
    );
    assert!(rough.inside.contains(&(5, 12)) && !rough.inside.contains(&(5, 9)));
    assert!(
        ground.rough((5, 12)) && !ground.rough((5, 10)),
        "the edge beside the path"
    );
    assert!(ground.shores.contains(&((5, 9), (5, 11))));
    assert!(ground.galloped.len() < ground.sides.len());
    let chunks = ground.chunks(None, 0, None, 0, None, None, &[]).unwrap();
    assert!(!chunks[0].water((5, 12), 0).unwrap(), "no water");
}

/// Route 1's barrier beside the house was walked through once the story had moved on, and
/// taken as a wall P said there was no way out of the cell before it (spike 317).
#[test]
fn test_a_barrier_leaves_its_cells_open_and_is_kept_apart_as_a_box() {
    let size = SIZE as f64;
    let r#box = [
        wall((200.0, 200.0), (300.0, 200.0), NORTH),
        wall((300.0, 200.0), (300.0, 300.0), EAST),
        wall((300.0, 300.0), (200.0, 300.0), SOUTH),
        wall((200.0, 300.0), (200.0, 200.0), WEST),
    ]
    .concat();
    let ground = area(&places(vec![(
        (0, 0),
        block_with(&floor(0.0, 0.0, size, size), &[], &r#box, &[], &[]),
    )]));

    assert_eq!(ground.open((5, 5)), Some(true), "inside the box");
    assert_eq!(ground.open((3, 5)), Some(true), "beside it");
    assert_eq!(
        ground.barriers,
        [HashSet::from([(4, 4), (4, 5), (5, 4), (5, 5)])]
    );
}

#[test]
fn test_a_way_is_found_round_the_walls_and_out_through_the_door() {
    let ground = area(&places(vec![((0, 0), room())]));
    let land = ground_of(ground.chunks(None, 0, None, 0, None, None, &[]).unwrap());
    let goal = IndexMap::from([((10, 19), None)]);

    let found = pathfind::find(
        (6, 12),
        &goal,
        &|cell| land.passable(cell),
        land.r#box((6, 12), [(10, 19)]).unwrap(),
        &Options::default(),
    )
    .unwrap();

    let path = pathfind::cells(&found.expect("a way"));
    assert!(path.contains(&(10, 18)), "through the door");
    assert!(path.iter().all(|&cell| land.open(cell).unwrap()));
}

#[test]
fn test_chunks_close_the_cells_the_player_cannot_walk_to() {
    let ground = area(&places(vec![((0, 0), room())]));

    let anywhere = ground_of(ground.chunks(None, 0, None, 0, None, None, &[]).unwrap());
    let in_the_room = ground_of(
        ground
            .chunks(None, 0, Some((6, 12)), 0, None, None, &[])
            .unwrap(),
    );

    assert!(
        anywhere.open((14, 5)).unwrap(),
        "floor in the middle of the bed"
    );
    assert!(!in_the_room.open((14, 5)).unwrap());
    assert!(
        in_the_room.open((10, 19)).unwrap(),
        "outside, through the door"
    );
    assert!(
        in_the_room.open((25, 5)).unwrap(),
        "no block holds it: not known, so open"
    );
    let inside = ground.reachable((6, 12), None, None);
    let near_the_wall = ground.reachable((2, 12), None, None);
    assert!(
        inside.is_subset(&near_the_wall) && inside != near_the_wall,
        "too near a wall to be open, the player may be either side of it"
    );
}

/// Pressed against a Pokémon Center's counter, the player stood in its cell, and the floor
/// behind it was kept as theirs: P led them 1 north, into the counter
/// (us_pokemon_center_pathfinding_glitch). Their place says which side they are on, the body
/// keeping them 0.75 cells from the face; the room's west wall is at x 2.2.
#[test]
fn test_a_player_against_a_wall_keeps_only_their_own_side() {
    let ground = area(&places(vec![((0, 0), room())]));
    let inside = ground.reachable((6, 12), None, None);
    let outside = ground.reachable((0, 12), None, None);

    assert!(inside.is_disjoint(&outside));
    assert_eq!(ground.reachable((2, 12), None, Some((2.95, 12.5))), inside);
    assert_eq!(ground.reachable((2, 12), None, Some((1.45, 12.5))), outside);
    let chunks = ground
        .chunks(None, 0, Some((2, 12)), 0, None, Some((2.95, 12.5)), &[])
        .unwrap();
    assert!(!ground_of(chunks).open((1, 12)).unwrap());
}

/// Beside Hau'oli City's way out to Route 2 the player stands 10 cells north of the city's
/// blocks, in the next area's: with no pocket theirs every floor was open, and P aimed at
/// cells within the Tourist Bureau's doorway that no way reaches (spike 336).
#[test]
fn test_a_player_off_the_area_s_blocks_keeps_the_ground_nearest_them() {
    let ground = area(&places(vec![((0, 0), room())]));

    assert!(ground.open((25, 5)).is_none());
    assert_eq!(
        ground.reachable((25, 5), None, None),
        ground.reachable((19, 5), None, None),
        "the ground east of the room"
    );
    let chunks = ground
        .chunks(None, 0, Some((25, 5)), 0, None, None, &[])
        .unwrap();
    assert!(!ground_of(chunks).open((14, 5)).unwrap(), "the bed's floor");
    assert!(
        ground.reachable((45, 5), None, None).is_empty(),
        "further off than a block's side"
    );
}

/// Ten Carat Hill's ramp up to its shelf starts at a gap one cell wide that runs across the
/// cells, two open cells touching at a corner with every wall 37 or more from the line through
/// their centres: the shelf was a pocket of its own, and P said "no path" to its two item balls
/// (spike 339). A wall across the corner keeps them two, and so do walls nobody knows the sides
/// of.
#[test]
fn test_two_pockets_meeting_at_a_corner_are_one_where_a_body_walks_between_them() {
    let side = 6;
    let mut cells = vec![0u8; side * side];
    for (x, z) in [
        (0, 0),
        (1, 0),
        (0, 1),
        (1, 1),
        (2, 2),
        (3, 2),
        (2, 3),
        (3, 3),
    ] {
        cells[z * side + x] = 1;
    }

    let ground = |sides: &[Side]| -> AreaWalls {
        AreaWalls::with_faces(
            side as i64,
            IndexMap::from([((0, 0), cells.clone())]),
            None,
            Vec::new(),
            &[],
            50.0,
            sides.to_vec(),
            Default::default(),
        )
        .unwrap()
    };

    let gap = ground(&[
        (160.0, 0.0, 160.0, 60.0, -10.0, 300.0),
        (0.0, 160.0, 60.0, 160.0, -10.0, 300.0),
    ]);
    assert_ne!(gap.pocket((1, 1), None), gap.pocket((2, 2), None));
    let both: HashSet<i64> = [gap.pocket((1, 1), None), gap.pocket((2, 2), None)]
        .into_iter()
        .map(|pocket| pocket.expect("a pocket"))
        .collect();
    assert_eq!(gap.reachable((0, 0), None, None), both);
    assert_eq!(gap.reachable((3, 3), None, None), both);
    assert!(
        ground_of(
            gap.chunks(None, 0, Some((0, 0)), 0, None, None, &[])
                .unwrap()
        )
        .open((3, 3))
        .unwrap()
    );
    let walled = ground(&[(120.0, 80.0, 80.0, 120.0, -10.0, 300.0)]);
    assert!(
        walled
            .reachable((0, 0), None, None)
            .is_disjoint(&walled.reachable((3, 3), None, None))
    );
    assert!(
        ground(&[])
            .reachable((0, 0), None, None)
            .is_disjoint(&ground(&[]).reachable((3, 3), None, None))
    );
}

/// On Route 12 a line of cells one wide meets the ground either side at corners whose
/// centres a body walks between kept 25 to 35 off the walls, where Sun's own walk goes through:
/// the cells closed the ground past them, and P said "no path" to the route's signs, paths and
/// items (the save mudsdale_gallop_pathfinding_glitch). A wall 25 off the line through the
/// centres leaves a line a quarter cell over 42 off it.
#[test]
fn test_two_pockets_meeting_at_a_corner_are_one_where_a_body_walks_off_their_centres() {
    let side = 6;
    let mut cells = vec![0u8; side * side];
    for (x, z) in [
        (0, 0),
        (1, 0),
        (0, 1),
        (1, 1),
        (2, 2),
        (3, 2),
        (2, 3),
        (3, 3),
    ] {
        cells[z * side + x] = 1;
    }
    let off = 25.0 / 2f64.sqrt();
    let near = AreaWalls::with_faces(
        side as i64,
        IndexMap::from([((0, 0), cells)]),
        None,
        Vec::new(),
        &[],
        50.0,
        vec![(
            80.0 + off,
            80.0 - off,
            120.0 + off,
            120.0 - off,
            -10.0,
            300.0,
        )],
        Default::default(),
    )
    .unwrap();

    assert_ne!(near.pocket((1, 1), None), near.pocket((2, 2), None));
    assert_eq!(
        near.reachable((0, 0), None, None),
        near.reachable((3, 3), None, None)
    );
}

#[test]
fn test_chunks_near_cells_are_only_those_round_them() {
    let ground = area(&places(vec![((0, 0), room()), ((2, 2), room())]));

    let near = ground
        .chunks(Some(&[(6, 12)]), 2, None, 0, None, None, &[])
        .unwrap();

    assert_eq!(
        near.iter().map(|chunk| chunk.origin).collect::<Vec<_>>(),
        [(0, 0)]
    );
    assert_eq!(
        ground
            .chunks(None, 0, None, 0, None, None, &[])
            .unwrap()
            .iter()
            .map(|chunk| chunk.origin)
            .collect::<Vec<_>>(),
        [(0, 0), (40, 40)]
    );
    assert!(
        near.iter()
            .all(|chunk| chunk.words.len() as i64 == CHUNK * CHUNK)
    );
}

/// Ground at y 0, and a bridge 200 above it from z 400 to 600, all the way across, its
/// railings from 200 to 300.
fn bridge() -> Vec<u8> {
    let size = SIZE as f64;
    block(
        &[
            floor(0.0, 0.0, size, size),
            floor_at(0.0, 400.0, size, 600.0, 1, 200.0),
        ]
        .concat(),
        &[
            wall_over((0.0, 400.0), (size, 400.0), SOUTH, 200.0, 300.0),
            wall_over((0.0, 600.0), (size, 600.0), NORTH, 200.0, 300.0),
        ]
        .concat(),
    )
}

#[test]
fn test_a_path_under_a_bridge_is_not_closed_by_the_bridges_railings() {
    let ground = area(&places(vec![((0, 0), bridge())]));
    let flat = area_with(&places(vec![((0, 0), bridge())]), false, &[]);

    assert_eq!(ground.floors((5, 9)), [(0, 0), (200, 200)]);
    let under = ground.pocket((5, 9), Some(0.0));
    assert!(
        ground.pocket((5, 2), Some(0.0)) == under && under == ground.pocket((5, 17), Some(0.0))
    );
    assert_ne!(ground.pocket((5, 9), Some(200.0)), under);
    assert!(way(&ground, (5, 2), (5, 17), 0.0).is_some());
    assert_ne!(
        flat.pocket((5, 2), None),
        flat.pocket((5, 17), None),
        "every wall closes every floor"
    );
}

#[test]
fn test_a_player_on_the_bridge_is_not_given_the_path_under_it() {
    let ground = area(&places(vec![((0, 0), bridge())]));

    let on = ground_of(
        ground
            .chunks(None, 0, Some((5, 9)), 0, Some(200.0), None, &[])
            .unwrap(),
    );
    let under = ground_of(
        ground
            .chunks(None, 0, Some((5, 9)), 0, Some(0.0), None, &[])
            .unwrap(),
    );

    assert!(on.open((15, 10)).unwrap() && !on.open((5, 2)).unwrap());
    assert!(under.open((5, 2)).unwrap());
}

/// Ground at y 0; a porch 80 above it from x and z 200 to 600, with no rail; and stairs
/// down its south side from x 350 to 450, a slope to the ground at z 760.
fn porch() -> Vec<u8> {
    let size = SIZE as f64;
    block(
        &[
            floor(0.0, 0.0, size, size),
            floor_at(200.0, 200.0, 600.0, 600.0, 1, 80.0),
            slope(
                (350.0, 80.0, 600.0),
                (450.0, 80.0, 600.0),
                (450.0, 0.0, 760.0),
                (350.0, 0.0, 760.0),
            ),
        ]
        .concat(),
        &[],
    )
}

/// The ground runs on under Route 1's porch 41 to 76 units below its deck (spike 120).
#[test]
fn test_the_ground_under_a_porch_is_not_stood_on() {
    let ground = area(&places(vec![((0, 0), porch())]));

    assert_eq!(ground.floors((5, 8)), [(80, 80)]);
    assert_eq!(
        ground.floors((7, 12)),
        [(61, 74)],
        "the top of the stairs, over the ground"
    );
}

#[test]
fn test_a_way_off_a_porch_goes_down_its_stairs() {
    let ground = area(&places(vec![((0, 0), porch())]));
    let flat = area_with(&places(vec![((0, 0), porch())]), false, &[]);

    let path = way(&ground, (5, 8), (5, 17), 80.0).expect("a way");
    let straight = way(&flat, (5, 8), (5, 17), 80.0);

    assert!(
        path.contains(&(7, 12)) || path.contains(&(8, 12)),
        "down the stairs"
    );
    assert!(!path.contains(&(5, 12)));
    assert!(
        straight.is_some_and(|straight| straight.contains(&(5, 12))),
        "heights not read: off the edge"
    );
}

/// A plateau at y 200 west of x 500 and ground at 0 east of it, with no wall between them
/// as along Iki Town's edge over Route 1, joined south of z 800 by a slope from x 300 to 700;
/// walled on the other three sides, so no way goes round through cells no block holds.
fn cliff() -> Vec<u8> {
    let size = SIZE as f64;
    block(
        &[
            floor_at(0.0, 0.0, 500.0, 800.0, 1, 200.0),
            floor(500.0, 0.0, size, 800.0),
            floor_at(0.0, 800.0, 300.0, size, 1, 200.0),
            floor(700.0, 800.0, size, size),
            slope(
                (300.0, 200.0, 800.0),
                (700.0, 0.0, 800.0),
                (700.0, 0.0, size),
                (300.0, 200.0, size),
            ),
        ]
        .concat(),
        &[
            wall((0.0, 25.0), (size, 25.0), SOUTH),
            wall((25.0, 0.0), (25.0, size), EAST),
            wall((975.0, 0.0), (975.0, size), WEST),
        ]
        .concat(),
    )
}

#[test]
fn test_a_cliff_with_no_wall_is_walked_round_from_either_side() {
    let ground = area(&places(vec![((0, 0), cliff())]));

    let above = ground_of(
        ground
            .chunks(None, 0, Some((8, 5)), 0, Some(200.0), None, &[])
            .unwrap(),
    );
    let below = ground_of(
        ground
            .chunks(None, 0, Some((12, 5)), 0, Some(0.0), None, &[])
            .unwrap(),
    );
    let path = way(&ground, (8, 5), (12, 5), 200.0);

    assert_eq!(
        ground.pocket((5, 5), Some(200.0)),
        ground.pocket((15, 5), Some(0.0)),
        "joined by the slope"
    );
    assert!(
        above.open((9, 5)).unwrap() && !above.open((10, 5)).unwrap(),
        "the cell further from the player"
    );
    assert!(below.open((10, 5)).unwrap() && !below.open((9, 5)).unwrap());
    assert!(
        path.is_some_and(|path| path.iter().map(|&(_, z)| z).max().unwrap() >= 16),
        "round by the slope"
    );
}

/// A yard `rise` above the ground from x 200 to 600 and z 200 to `edge`, walled west, north
/// and east, and on its south a ledge: a face falling to the ground by 17 past `edge`, with a
/// wall along its foot facing south, as Route 1's yard by the Advanced Tips sign has (spike
/// 318). With `lip`, a wall along the ledge's top as well, at that z; with `table`, one round the
/// cell the ledge lands in at (6, 11). Python's `rise`, `edge`, `lip` and `table` default to 100,
/// 500, None and False.
fn yard(rise: f64, edge: f64, lip: Option<f64>, table: bool) -> Vec<u8> {
    let (face, foot) = ((0.0, 0.17, 0.99), edge + 17.0);
    let size = SIZE as f64;
    block(
        &[
            floor(0.0, 0.0, size, 200.0),
            floor(0.0, foot, size, size),
            floor(0.0, 200.0, 200.0, foot),
            floor(600.0, 200.0, size, foot),
            floor_at(200.0, 200.0, 600.0, edge, 1, rise),
            vec![
                (
                    (200.0, rise, edge),
                    (600.0, rise, edge),
                    (200.0, 0.0, foot),
                    face,
                    5,
                ),
                (
                    (600.0, rise, edge),
                    (600.0, 0.0, foot),
                    (200.0, 0.0, foot),
                    face,
                    5,
                ),
            ],
        ]
        .concat(),
        &[
            wall_over((200.0, 200.0), (600.0, 200.0), SOUTH, -200.0, 600.0),
            wall_over((200.0, 200.0), (200.0, foot), EAST, -200.0, 600.0),
            wall_over((600.0, 200.0), (600.0, foot), WEST, -200.0, 600.0),
            wall_over((200.0, foot), (600.0, foot), SOUTH, -200.0, 600.0),
            match lip {
                None => Vec::new(),
                Some(lip) => wall_over((200.0, lip), (600.0, lip), SOUTH, -200.0, 600.0),
            },
            if table {
                [
                    wall_over((295.0, 517.0), (295.0, 610.0), WEST, -200.0, 600.0),
                    wall_over((355.0, 517.0), (355.0, 610.0), EAST, -200.0, 600.0),
                    wall_over((295.0, 610.0), (355.0, 610.0), SOUTH, -200.0, 600.0),
                ]
                .concat()
            } else {
                Vec::new()
            },
        ]
        .concat(),
    )
}

/// One that falls a step and no more is a ledge too: Verdant Cavern's onto its west
/// terrace falls 50, and taken as none it left the terrace's den and item ball no way
/// (sun_verdant_cavern_pathfinding_glitch).
#[test]
fn test_a_ledge_is_jumped_down_and_never_up() {
    for rise in [100.0, walls::STEP as f64] {
        a_ledge_is_jumped_down_and_never_up(rise);
    }
}

fn a_ledge_is_jumped_down_and_never_up(rise: f64) {
    let ground = area(&places(vec![((0, 0), yard(rise, 500.0, None, false))]));

    let way_of = |start: (i64, i64), goal: (i64, i64), height: f64| -> Option<Vec<(i64, i64)>> {
        let land = ground_of(
            ground
                .chunks(None, 0, Some(start), 0, Some(height), None, &[])
                .unwrap(),
        );
        let found = land
            .find(
                start,
                &IndexMap::from([(goal, None)]),
                "",
                None,
                false,
                None,
            )
            .unwrap();
        found.map(|found| pathfind::cells(&found))
    };

    let (down, up) = (way_of((6, 6), (6, 14), rise), way_of((6, 14), (6, 6), 0.0));

    assert_eq!(ground.ledges[&(6, 10)], ((6, 9), (6, 11)), "rise {rise}");
    assert!(
        ground
            .reachable((6, 6), Some(rise), None)
            .contains(&ground.pocket((6, 14), None).unwrap()),
        "rise {rise}"
    );
    assert!(
        down.is_some_and(|down| down[down.len() - 1] == (6, 14)),
        "jumped down, rise {rise}"
    );
    assert!(up.is_none(), "no way up into the yard, rise {rise}");
}

/// A ledge has a wall along its top and another along its foot. Melemele Meadow's by its
/// Sightseer has them at z 25.68 and 26.08, either side of the line between two cells, and
/// both cells are closed: taken as no ledge, it left a player beside Cosmog no path to Lillie
/// below it (the save melemele_meadow_ledges). It is jumped from the cell before the first to
/// the cell past the second, and what lies below is the player's.
#[test]
fn test_a_ledge_whose_walls_close_two_cells_lands_past_the_second() {
    let ground = area(&places(vec![(
        (0, 0),
        yard(100.0, 540.0, Some(535.0), false),
    )]));
    assert!(ground.open((6, 10)) == Some(false) && ground.open((6, 11)) == Some(false));
    assert_eq!(ground.ledges[&(6, 10)], ((6, 9), (6, 12)));
    assert!(!ground.ledges.contains_key(&(6, 11)));
    assert!(
        ground
            .reachable((6, 6), Some(100.0), None)
            .contains(&ground.pocket((6, 14), None).unwrap())
    );
    assert!(
        !ground
            .chunks(None, 0, Some((6, 6)), 0, Some(100.0), None, &[])
            .unwrap()
            .is_empty(),
        "its kind is the way from before it"
    );
}

/// The Battle Tree's PC stands on a table before its temple's edge, walled round with open floor
/// under it: P led up the temple's stairs to the back of the PC from in front of it (the save
/// battle_tree_pathfinding_glitch).
#[test]
fn test_a_ledge_is_not_jumped_into_a_cell_nobody_could_leave() {
    let ground = area(&places(vec![((0, 0), yard(100.0, 500.0, None, true))]));
    assert_eq!(ground.open((6, 11)), Some(true));
    for cell in [(5, 11), (7, 11), (6, 10), (6, 12)] {
        assert_ne!(ground.open(cell), Some(true), "{cell:?}");
    }
    assert!(!ground.ledges.contains_key(&(6, 10)) && ground.ledges.contains_key(&(9, 10)));
    assert!(
        !ground
            .reachable((6, 6), Some(100.0), None)
            .contains(&ground.pocket((6, 11), None).unwrap())
    );
}

/// A shelf `rise` above the ground from x 200 to 600 and z 200 to 517, walled all round: its
/// south edge is wall and no face, as Ten Carat Hill's is (spike 339). Python's `rise` defaults
/// to 78.
fn shelf(rise: f64) -> Vec<u8> {
    let size = SIZE as f64;
    block(
        &[
            floor(0.0, 0.0, size, 200.0),
            floor(0.0, 517.0, size, size),
            floor(0.0, 200.0, 200.0, 517.0),
            floor(600.0, 200.0, size, 517.0),
            floor_at(200.0, 200.0, 600.0, 517.0, 1, rise),
        ]
        .concat(),
        &[
            wall_over((200.0, 200.0), (600.0, 200.0), SOUTH, -200.0, 600.0),
            wall_over((200.0, 200.0), (200.0, 517.0), EAST, -200.0, 600.0),
            wall_over((600.0, 200.0), (600.0, 517.0), WEST, -200.0, 600.0),
            wall_over((200.0, 517.0), (600.0, 517.0), SOUTH, -200.0, 600.0),
        ]
        .concat(),
    )
}

/// The line the game draws along the shelf's south edge, and the way down it.
const EDGE: LedgeLine = ((200.0, 78.0, 510.0), (600.0, 78.0, 510.0), (0.0, 1.0));

/// Ten Carat Hill's shelf ends in a wall 78 over the cave's floor, with no floor steep
/// enough to be a ledge's face, and pa3ds knew no ledge there, as at 6 more of Sun's 78: the
/// game's own line along its top says it is one, jumped down the way the line looks.
#[test]
fn test_a_ledge_with_no_face_is_the_line_the_game_draws_along_its_top() {
    let (bare, drawn) = (
        area(&places(vec![((0, 0), shelf(78.0))])),
        area_with(&places(vec![((0, 0), shelf(78.0))]), true, &[EDGE]),
    );

    assert!(bare.open((6, 10)) == Some(false) && bare.ledges.is_empty());
    assert_eq!(drawn.ledges[&(6, 10)], ((6, 9), (6, 11)));
    assert!(
        drawn
            .reachable((6, 6), Some(78.0), None)
            .contains(&drawn.pocket((6, 14), None).unwrap())
    );
    assert!(
        !drawn
            .reachable((6, 14), Some(0.0), None)
            .contains(&drawn.pocket((6, 6), None).unwrap()),
        "never jumped up"
    );
    // A line ending 0.4 of a cell into a column makes no ledge of it: its centre is past the end.
    let short = area_with(
        &places(vec![((0, 0), shelf(78.0))]),
        true,
        &[(EDGE.0, (420.0, 78.0, 510.0), EDGE.2)],
    );
    assert!(
        short.ledges.contains_key(&(7, 10))
            && !short.ledges.contains_key(&(8, 10))
            && drawn.ledges.contains_key(&(8, 10))
    );
}

/// Verdant Cavern's tunnel puts the player at its mouth, in a cell the rock closes: its
/// floor is the one the open cells round it are on.
#[test]
fn test_a_place_past_a_crossing_nearer_a_wall_than_half_a_cell_joins_the_floor_beside_it() {
    let ground = area(&places(vec![((0, 0), yard(100.0, 500.0, None, false))]));
    let (inside, outside) = (ground.pocket((6, 6), None), ground.pocket((1, 1), None));
    let (Some(inside), Some(outside)) = (inside, outside) else {
        panic!("both pockets");
    };
    assert_ne!(inside, outside);
    assert_eq!(
        ground.open((6, 3)),
        Some(false),
        "against the yard's north wall, inside it"
    );
    assert!(
        !ground
            .joined(HashSet::from([outside]), &[vec![(1, 1)]])
            .contains(&inside)
    );
    assert!(
        ground
            .joined(HashSet::from([outside]), &[vec![(1, 1), (6, 3)]])
            .contains(&inside)
    );
}

/// A ROM's two archives by file number, counting what is read.
struct Archives {
    files: HashMap<String, HashMap<i64, Vec<u8>>>,
    reads: Mutex<Vec<(String, Vec<i64>)>>,
}

impl Archives {
    fn new(events: HashMap<i64, Vec<u8>>, maps: HashMap<i64, Vec<u8>>) -> Archives {
        Archives {
            files: HashMap::from([
                (EVENTS.to_string(), events),
                (walls::MAPS.to_string(), maps),
            ]),
            reads: Mutex::new(Vec::new()),
        }
    }

    fn call(&self, archive: &str, files: &[i64]) -> Result<Vec<Vec<u8>>> {
        self.reads
            .lock()
            .unwrap()
            .push((archive.to_string(), files.to_vec()));
        files
            .iter()
            .map(|file| match self.files[archive].get(file) {
                Some(data) => Ok(data.clone()),
                None => Err(Error::new(Kind::RomError, format!("no file {file}"))),
            })
            .collect()
    }

    fn reads(&self) -> Vec<(String, Vec<i64>)> {
        self.reads.lock().unwrap().clone()
    }
}

fn reader(archives: &Arc<Archives>) -> walls::Read {
    let archives = Arc::clone(archives);
    Arc::new(move |archive, files| archives.call(archive, files))
}

fn rom(areas: &[i64]) -> Arc<Archives> {
    let mut events: HashMap<i64, Vec<u8>> = areas
        .iter()
        .map(|area| {
            (
                area * AREA_FILES + walls::BLOCK_TABLE,
                table(1, 1, &IndexMap::from([((0, 0), 7)])),
            )
        })
        .collect();
    events.extend(areas.iter().map(|area| (area * AREA_FILES, Vec::new())));
    Arc::new(Archives::new(events, HashMap::from([(7, room())])))
}

/// What area 21 is read from: its events, for their ledges' lines, its block table, its blocks.
fn reads() -> Vec<(String, Vec<i64>)> {
    vec![
        (
            EVENTS.to_string(),
            vec![21 * AREA_FILES, 21 * AREA_FILES + walls::BLOCK_TABLE],
        ),
        (walls::MAPS.to_string(), vec![7]),
    ]
}

#[test]
fn test_an_area_is_read_the_first_time_it_is_asked_for_and_then_kept() {
    let archives = rom(&[21, 0]);
    let walls_ = SunWalls::new(reader(&archives), CELL);

    let first = walls_.area(21).unwrap();
    let again = walls_.area(21).unwrap();

    let (first, again) = (first.expect("walls"), again.expect("walls"));
    assert!(Arc::ptr_eq(&first, &again));
    assert_eq!(archives.reads(), reads());
    assert_eq!(first.open((6, 12)), Some(true));
}

#[test]
fn test_only_the_areas_asked_for_last_are_kept() {
    let archives = rom(&[1, 2, 3]);
    let walls_ = SunWalls::with_keep(reader(&archives), CELL, 2);

    walls_.area(1).unwrap();
    walls_.area(2).unwrap();
    walls_.area(1).unwrap();
    walls_.area(3).unwrap();
    let before = archives.reads().len();
    walls_.area(1).unwrap();
    walls_.area(2).unwrap();

    assert_eq!(
        archives.reads().len(),
        before + 2,
        "2 was dropped for 3, 1 was not"
    );
}

/// Mahalo Trail's blocks each have three variants, the second the Plank Bridge broken (spike
/// 317): a block the field says is in one is read from its file, and in 0 from its first.
#[test]
fn test_a_block_in_a_variant_is_read_from_that_variant_s_file() {
    let size = SIZE as f64;
    let events = HashMap::from([
        (9 * AREA_FILES, Vec::new()),
        (
            9 * AREA_FILES + walls::BLOCK_TABLE,
            table_with(
                1,
                1,
                &IndexMap::from([((0, 0), 7)]),
                &IndexMap::from([(((0, 0), 2), 8)]),
            ),
        ),
    ]);
    let archives = Arc::new(Archives::new(
        events,
        HashMap::from([(7, room()), (8, block(&floor(0.0, 0.0, size, size), &[]))]),
    ));
    let walls_ = SunWalls::new(reader(&archives), CELL);

    let whole = walls_
        .area_with(9, Some(&IndexMap::from([((0, 0), 0)])))
        .unwrap();
    let broken = walls_
        .area_with(9, Some(&IndexMap::from([((0, 0), 2)])))
        .unwrap();

    let (whole, broken) = (whole.expect("walls"), broken.expect("walls"));
    assert_eq!(
        (whole.open((2, 12)), broken.open((2, 12))),
        (Some(false), Some(true))
    );
    let maps: Vec<(String, Vec<i64>)> = archives.reads().into_iter().skip(1).step_by(2).collect();
    assert_eq!(
        maps,
        [
            (walls::MAPS.to_string(), vec![7]),
            (walls::MAPS.to_string(), vec![8])
        ]
    );
}

#[test]
fn test_an_area_s_ledges_are_those_its_events_draw_a_line_along_too() {
    let mut action = record(
        ACTION_RECORD,
        5,
        400.0,
        510.0,
        0x191,
        &[(ACTION_TYPE, "<I", LEDGE)],
    );
    // Turned north, up the shelf.
    action[0x10..0x20].copy_from_slice(&f32s(&[0.0, 1.0, 0.0, 0.0]));
    let ((ax, ay, az), (bx, by, bz), _down) = EDGE;
    let line = [
        u32le(1),
        u32le(LINE),
        f32s(&[ax, ay, az, bx, by, bz, 200.0]),
    ]
    .concat();
    let events = HashMap::from([
        (
            21 * AREA_FILES,
            event_data(&IndexMap::from([(
                ACTIONS,
                vec![part(vec![(action, Some(line), Some(ACTION_SHAPE))])],
            )])),
        ),
        (
            21 * AREA_FILES + walls::BLOCK_TABLE,
            table(1, 1, &IndexMap::from([((0, 0), 7)])),
        ),
    ]);

    let archives = Arc::new(Archives::new(events, HashMap::from([(7, shelf(78.0))])));
    let found = SunWalls::new(reader(&archives), CELL).area(21).unwrap();

    let found = found.expect("walls");
    assert_eq!(found.ledges[&(6, 10)], ((6, 9), (6, 11)));
}

#[test]
fn test_an_area_the_rom_cannot_give_has_no_walls_and_says_why() {
    let walls_ = SunWalls::new(reader(&rom(&[21])), CELL);

    assert!(walls_.area(22).unwrap().is_none());
    assert!(walls_.errors()[&22].contains("no file"));
}

/// Route 1's walls took 0.8 s to read, and its first P 2 s: they are read as the player
/// arrives, and a P pressed meanwhile waits for them (sun_4.ctm, 2026-09-26).
#[test]
fn test_an_area_read_ahead_is_read_once_when_p_asks_for_it_meanwhile() {
    let archives = rom(&[21]);
    let walls_ = SunWalls::new(reader(&archives), CELL);
    walls_.prefetch(21);
    assert!(walls_.area(21).unwrap().is_some());
    assert_eq!(archives.reads(), reads());
}

#[test]
fn test_an_upright_wall_s_sides_seen_from_above_are_its_line_and_not_its_ends() {
    // Upright, from (0, 0) to (100, 0) and 200 high: seen from above a line, its side up the
    // wall's end a point, which is no side.
    let upright = walls::Triangle {
        corners: [(0.0, 0.0, 0.0), (100.0, 0.0, 0.0), (100.0, 200.0, 0.0)],
        normal: (0.0, 0.0, 1.0),
        kind: 0,
    };
    assert_eq!(
        walls::sides_of(&upright),
        [
            (0.0, 0.0, 100.0, 0.0, 0.0, 200.0),
            (0.0, 0.0, 100.0, 0.0, 0.0, 200.0)
        ]
    );
}

/// `Walls.clear` skips the sides of a move that keeps inside its bucket's room: it says what
/// looking at each side standing in the way would, near walls and far from them, and a wall
/// overhead makes the room smaller and never wrongly clear.
#[test]
fn test_a_move_inside_a_bucket_s_room_is_clear_as_every_side_would_say() {
    // Python's `random.Random(7)`: any spread of numbers will do, here Knuth's generator.
    let mut state: u64 = 7;
    let mut uniform = |low: f64, high: f64| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        low + (high - low) * ((state >> 11) as f64 / (1u64 << 53) as f64)
    };
    let mut sides: Vec<Side> = Vec::new();
    for _ in 0..12 {
        let (ax, az) = (uniform(-300.0, 300.0), uniform(-300.0, 300.0));
        let (bx, bz) = (ax + uniform(-80.0, 80.0), az + uniform(-80.0, 80.0));
        sides.push((ax, az, bx, bz, 0.0, 200.0));
    }
    sides.push((-50.0, 0.0, 50.0, 0.0, 1000.0, 1200.0));
    let over = walls::Walls::new(&sides, walls::RADIUS).unwrap();
    let level = (0, 0);
    let mut said = [0, 0];
    for number in 0..4000 {
        let p = (uniform(-400.0, 400.0), uniform(-400.0, 400.0));
        let q = (p.0 + uniform(-36.0, 36.0), p.1 + uniform(-36.0, 36.0));
        let keep = [walls::RADIUS, walls::RADIUS - 5.0, 10.0][number % 3];
        let every = sides
            .iter()
            .filter(|side| side.5 > 0.0 && side.4 < walls::HEADROOM as f64)
            .all(|&(ax, az, bx, bz, _low, _high)| {
                walls::segments_apart(p, q, (ax, az), (bx, bz)) >= keep
            });
        assert_eq!(over.clear(p, q, level, keep).unwrap(), every, "{p:?} {q:?}");
        said[every as usize] += 1;
    }
    assert!(said[0] > 0 && said[1] > 0, "{said:?}");
}
