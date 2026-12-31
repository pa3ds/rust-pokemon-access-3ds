//! Sun's walls out of the player's ROM: which cells of an area can be walked on foot (spike 114).
//!
//! Sun has no cell table. What the player walks on and walks into are triangle meshes, one set to a
//! **map block** of the world, 4,200 world units square, and an area lists the blocks the game
//! keeps loaded while the player is in it: its own and those around it, so the tables of two areas
//! side by side share blocks.
//!
//! **Block table** — an area's third file of `a/0/8/2` ('TR'), a pack of one:
//!
//! ```text
//! +0x00 u32 width and u32 height in blocks, u32 a block's side in world units (4,200), u32 0,
//!       u32 how many alternates follow the table
//! +0x14 width x height records of 12 bytes, a row at a time from the northwest:
//!       +0x00 u16 the block's file in `a/0/8/6`, 0xffff for none; the rest is not read
//! then the **alternates**, 12 bytes each: u16 a block's x and u16 its z, u16 the variant's
//!       number (1 to 3), u16 the file the block is read from in that variant
//! ```
//!
//! Block (x, z) of the table starts at world x times 4,200 and z times 4,200. The player's bedroom
//! is block (0, 0) of area 21's table, Route 1 beside the house block (6, 4) of area 0's, and Iki
//! Town block (4, 3) of area 1's.
//!
//! **Variants** are the story's changes to a block. Sun has alternates in two areas, Ultra Sun in
//! five: Mahalo Trail (Sun's area 9, Ultra Sun's 14 and 15) has three for each of its two blocks,
//! and the second closes the Plank Bridge the story breaks (spike 317). Which variant a block is in
//! is the field's to say (`field.TERRAIN`), and a block in variant 0, or one with no file for its
//! variant, is read from its first file.
//!
//! **Map block** — a file of `a/0/8/6`, a 'BG' pack of eight: 0 the block's model (`gfmodel`), 1 to
//! 5 empty, 6 the floor mesh, 7 a 'BG' pack of four wall meshes. Wall mesh 0 is every wall, fence
//! and cliff; 1 runs along the edge of the sea; 2 is short boxes with lids, the story's barriers,
//! one of them round a warp a person stands in the way of; 3 was empty in every block read.
//!
//! A **barrier** (mesh 2) is not a wall: it holds while the story keeps someone standing in it,
//! and then the player walks through it as through open ground. Route 1's beside the house, from
//! (584, 336) to (588, 339) with nobody in it, was walked through from north to south in Sun after
//! Iki Town's festival, and taken as a wall P said there was no way out of the cell before it
//! (spike 317). So an area keeps each barrier's cells apart (`AreaWalls.barriers`), and the field
//! closes those of a barrier a person stands in (`field`).
//!
//! **Mesh** — `00 05 12 14`, u32 count, then that many triangles of 0x48 bytes: three corners (f32
//! x, y, z, 1), the normal (f32 x, y, z, 0), u32 the ground's kind (tall grass 31 and the open sea
//! 8 outdoors, 0xffffffff on a wall), and a u32 of flags that is not read.
//!
//! A cell is `field.CELL` world units, so a block is 84 cells a side. A cell is **open** where some
//! floor lies under it, at any of nine points spread over it, and no wall comes within half a cell
//! of its centre. Half a cell is the least that keeps a way from stepping through a wall: a wall
//! between two cells' centres is less than half a cell from one of them, unless it crosses exactly
//! halfway. A cell of the area's blocks with no floor under it is closed; a cell in none of them is
//! not known.
//!
//! **Heights** (spike 120). A cell can hold more than one **floor**, each a range of heights: the
//! ground and a porch's deck over it, a town's edge and the route below it. Floors under one point
//! less than `STEP` apart are one floor; a floor with another less than `HEADROOM` above it is
//! covered, and not stood on, as the ground under a deck is. A wall closes only the floors it rises
//! above and starts below `HEADROOM` over: outdoors every wall runs from y -1,600 to 1,700 and
//! closes them all, indoors 0 to 400 or 600. Two neighbouring cells' floors are walked between
//! only where they come within `STEP` of each other, so a drop with no wall along it — Iki Town's
//! edge above Route 1, 189 units — joins nothing, and a **pocket** is the floors so joined. Where
//! two cells side by side hold floors of one pocket that do not join — the way down to the route
//! runs round by the stairs — one of the two is closed in the chunks P walks: the one whose floor
//! is further from the player's.
//!
//! **Ledges** (spike 318). A ledge is a floor triangle far steeper than a stair (`SLANT`), falling
//! `STEP` or more, with a wall along its foot facing down: the cell under the face is closed, the
//! floor above it is a pocket of its own and the floor below another. Most fall about 70; Verdant
//! Cavern's from its northwest chamber onto the terrace below falls 50, the only way onto it, and
//! taken as none it left a den and an item ball no way led to (sun_verdant_cavern_pathfinding_glitch,
//! spike 334). The player walks off it and
//! lands a cell past the face, and walking back up stops at its foot: on Route 1 south of the
//! house, from (572, 404) down to (572, 413), and back up only as far as (575, 408). Each ledge's
//! cell is laid out as ORAS's are, blocked and of the kind jumped its way, and a player's pockets
//! take in every pocket their ledges drop into. Route 1's yard by the Advanced Tips sign is walled
//! all round and jumped into from the west and out of to the south. A ledge has a wall along its
//! top too, and where the two walls close two cells it lands two past the first: half of every
//! ledge's cells, Route 1's south of the house among them, whose foot at (575, 408) is two past
//! (575, 406) (`_ledges`).
//!
//! **Ground cut off.** Pockets join side to side, and a wall within half a cell of a cell's centre
//! closes it where a body 37 across walks by, so cells against a wall may be a pocket of their own,
//! shut from the ground they are part of. The cells cannot say which ground that is: Sun's own walk
//! over the walls' sides from where the player stands says (`field.SunFieldReader._out`).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use indexmap::IndexMap;

use crate::core::binary::{self, u16, u32};
use crate::core::pathfind::Box;
use crate::core::rom::{Rom, pack, pack_with, unpacked};
use crate::games::common::field::chunk::WATER as WATER_BIT;
use crate::games::common::field::chunk::{BLOCKED, CHUNK, Chunk, KIND_SHIFT};
use crate::games::common::garc::garc_spans;
use crate::games::sm::field::camera::{turned, turned_box, unturned};
use crate::games::sm::field::zones::{AREA_FILES, EVENTS, LedgeLine, events, ledge_lines};
use crate::py::hypot;
use crate::py::{self, Error, Kind, Result};

pub type Cell = (i64, i64);
pub type Block = (i64, i64);
/// One floor of a cell: the lowest and the highest of it, in world units.
pub type Level = (i64, i64);
/// One side of a wall's triangle seen from above, in world units: x and z of one end, x and z of
/// the other, and the lowest and highest the triangle reaches (`AreaWalls.sides`).
pub type Side = (f64, f64, f64, f64, f64, f64);
pub type Point = (f64, f64);

pub const MAPS: &str = "a/0/8/6";
/// The area's file in `EVENTS` that is its block table, counted from its events.
pub const BLOCK_TABLE: i64 = 2;
pub const TABLE: &[u8] = b"TR";
pub const TABLE_HEAD: i64 = 0x14;
pub const TABLE_RECORD: i64 = 12;
pub const TABLE_ALTERNATES: i64 = 0x10;
pub const NO_FILE: i64 = 0xFFFF;
pub const PACK: &[u8] = b"BG";
pub const FLOOR: i64 = 6;
pub const WALLS: i64 = 7;
/// The wall mesh of the story's barriers, kept apart from the walls.
pub const BARRIERS: usize = 2;
/// The wall mesh along the water's edge, which a walker is stopped by and Lapras Paddle jumps
/// both ways: at Brooklet Hill it closes (83, 111) and (84, 111) between the path and the pond, and
/// the player calling Lapras from (84, 110) is next on the water at (84, 113)
/// (sun_brooklet_hill_2, sun_brooklet_hill_3). In Sun it stands only in areas with water, at
/// Kala'e Bay between the shore and the sea and between the sea and the island's shallows (spike
/// 338, spike 343 `kinds`).
pub const SHORE: usize = 1;
/// The floor kinds of the water Lapras Paddle rides over: the sea, 8, at Kala'e Bay and along
/// the routes, and inland water, 21, Brooklet Hill's pond, Seaward Cave's and Vast Poni Canyon's,
/// in both games (spike 343 `kinds`). Not 7, which lies past Kala'e Bay's shore wall under the
/// island's shallows, and in Malie Garden and the two lakes with no shore round it.
///
/// A `frozenset`, only tested.
pub const WATER: [i64; 2] = [8, 21];
/// The wall mesh along the edge of rough ground (`ROUGH`), which a walker is stopped by and
/// Mudsdale Gallop rides over: on Route 12 the player was kept 60 or more off it on foot and came
/// within 4 of it on Mudsdale, whose body the first mesh kept 100 off (sun_mudsdale_gallop, spike
/// 346). In Sun it stands in five areas, every one with floor of kind 20 inside it: Route 11, Route
/// 12, Haina Desert, Vast Poni Canyon and Resolution Cave; in Ultra Sun those, Ula'ula Beach and
/// Ultra Desert.
pub const EDGE: usize = 3;
/// The floor kinds of the rough ground Mudsdale Gallop rides over, inside walls of `EDGE`.
///
/// A `frozenset`, only tested.
pub const ROUGH: [i64; 1] = [20];
/// Mudsdale's body, in world units round: on Route 12 the first mesh kept it 100.2 off and no
/// nearer (sun_mudsdale_gallop, spike 346).
pub const MUDSDALE: f64 = 100.0;
/// Closed cells of a shore, in a line, that a jump onto the water or off it crosses at the most
/// (`AreaWalls.shores`). Brooklet Hill's and Kala'e Bay's close one; the jump lands about three
/// past the shore's wall: the player calling Lapras from (84.93, 110.66), the wall at z 111.4,
/// was next read on the water at (84.54, 114.38), and riding back into it landed at (83.71,
/// 108.30) (spike 344, sun_brooklet_hill_3).
pub const LEAP: i64 = 3;
/// Lapras's body, in world units round, which a way over water keeps off the walls (`Walls.on`):
/// as Tauros's, the walls kept it 100.0 to 109.9 off at 114 of the 330 places it was read in
/// Brooklet Hill, and none nearer (sun_brooklet_hill_3, spike 344).
pub const LAPRAS: f64 = 100.0;
/// Open cells of the water past its first, in a jump's line, looked along for one Lapras's body
/// fits in (`AreaWalls.shores`). The first was no place to ride on from: at Brooklet Hill's
/// south pond, two closed cells deep, its centre at (89, 229) was 60 from the shore's wall, and
/// from there six ways to things across it went one move and no further
/// (sun_brooklet_hill_finale).
pub const FIT: i64 = 2;
/// Cells within which two of a barrier's triangles touch and are one box.
pub const TOUCH: f64 = 0.01;
/// World units within which a wall's side seen from above is a point: an upright triangle's side
/// seen end on.
pub const POINT: f64 = 0.5;
pub const MESH: &[u8] = b"\x00\x05\x12\x14";
pub const TRIANGLE: i64 = 0x48;
pub const KIND: i64 = 0x40;
/// How near a wall, in cells, a cell's centre may not come and be open (the docstring says why).
pub const REACH: f64 = 0.5;
/// How much further, in cells, the nearest open cell of a pocket may be from a player standing in
/// a closed cell than the nearest of all, and the pocket still be theirs (`AreaWalls.reachable`).
/// The player's body keeps them 0.75 cells from a wall's face: walking north into a Pokémon
/// Center's counter, whose face is at z 44.20 there, they stopped at 44.94 and 44.95, three times
/// (us_pokemon_center_pathfinding_glitch). A closed cell's centre is less than `REACH` from a face,
/// so a player standing in one is at least a quarter cell past its centre on their own side, and
/// the open cells across the face are at least half a cell further from them than their own side's.
/// At that counter they were 0.70 from the floor on their side and 1.36 from the floor behind it.
pub const ACROSS: f64 = 0.5;
/// Cells within which a wall counts as lying exactly on the line between two cells.
pub const EXACT: f64 = 1e-6;
/// Where in a cell, each way, floor is looked for: nine points, any of which will do.
pub const SAMPLES: [f64; 3] = [0.25, 0.5, 0.75];
/// `len(SAMPLES) ** 2`.
pub const POINTS: i64 = (SAMPLES.len() * SAMPLES.len()) as i64;
/// How far apart, in world units, two floors may be and still be walked between, and two
/// floors under one point be one. Stairs are ramps of 34 to 36 degrees, whose cells' floors come
/// within 20 of their neighbours'; a drop with no wall along it is 59 (the edge of Iki Town's
/// wooden platforms) to 250 (spike 120). Whether the game lets a player up 59 is not known.
pub const STEP: i64 = 50;
/// How much room, in world units, a floor needs above it to be stood on. The ground runs on under
/// a porch's deck 41 to 76 units below it (spike 120).
pub const HEADROOM: i64 = 100;
/// World units within which a floor found again under a point is the one already found there:
/// two triangles meet along their shared side.
pub const SAME: f64 = 1.0;
/// How far up a floor triangle's normal points, at most, for it to be a ledge's face: stairs, at
/// 34 to 36 degrees, point 0.8 up; Route 1's ledges 0.24 to 0.5.
pub const SLANT: f64 = 0.6;

/// The chunks' kind of a ledge jumped down each way (`chunk.LEDGES`), by the step it drops.
/// `LEDGE_KINDS`, a dict in the Python, whose lookup of any other step raises a KeyError.
pub fn ledge_kind(step: Cell) -> Result<i64> {
    match step {
        (0, -1) => Ok(0x74),
        (0, 1) => Ok(0x75),
        (-1, 0) => Ok(0x73),
        (1, 0) => Ok(0x72),
        _ => Err(Error::key(format!("({}, {})", step.0, step.1))),
    }
}
/// Areas kept once loaded: the one the player is in and the last few they came from, since a
/// door is often walked back through.
pub const KEEP: i64 = 4;
/// Sets of an area's tiles kept, each for the pockets a player stood in (`AreaWalls.chunks`).
pub const TILE_SETS: i64 = 4;
/// The player's body, in world units: all six of the player's collision actors are 37 round
/// (spike 325, sun_boutique).
pub const RADIUS: f64 = 37.0;
/// Where in each of two cells diagonal to each other a body may stand to walk from one to the
/// other (`AreaWalls._corner_pockets`): their centres first, then a quarter of a cell off them each
/// way. A cell is open with a wall half a cell from its centre, nearer than a body's 37, and on
/// Route 12 a line of cells one wide meets the ground either side at corners whose centres a body
/// walks between kept 25 to 35 off the walls, never 37, where Sun's own walk goes through; from the
/// quarter points it keeps 37. Taken from the centres alone, the cells closed the ground past them,
/// and from beside Rising Star Leilani P said "no path" to the route's signs, paths and items
/// (the save mudsdale_gallop_pathfinding_glitch). Route 12 joins 54 pairs of pockets at a corner,
/// from 17, Wela Volcano Park 42 from 17 and Route 1 41 from 18, in 0.24, 0.07 and 0.57 s
/// against 0.03, 0.01 and 0.08, on the thread that reads an area's walls (`SunWalls.prefetch`).
/// ponytail: every pair of points of a corner no body walks through, 81 tests; look nearer the
/// corner first if an area's walls come too slowly.
pub const CORNER_POINTS: [(f64, f64); 9] = [
    (0.5, 0.5),
    (0.5, 0.25),
    (0.5, 0.75),
    (0.25, 0.5),
    (0.25, 0.25),
    (0.25, 0.75),
    (0.75, 0.5),
    (0.75, 0.25),
    (0.75, 0.75),
];
/// World units square a bucket of wall sides covers (`Walls`).
pub const BUCKET: f64 = 50.0;
/// World units past the body's radius a bucket's room is looked for (`Walls._room`): a move
/// from the bucket's corner, half a bucket and more off its middle, a step and more long.
pub const ROOM: f64 = 2.0 * BUCKET;
/// World units past its radius off a wall the game pushes a body it finds in one: by as far as it
/// went in and this more (`CollisionSolverDefault`'s mesh case, `FUN_106c3d60`; spike 318's
/// decompile).
pub const PUSHED: f64 = 0.5;
/// Rounds of pushes out of every wall near a body before it counts as stuck (`Walls.push`): in a
/// gap narrower than the body the pushes out of its two sides undo each other.
pub const PUSHES: i64 = 4;

/// One triangle of a mesh, in world units.
#[derive(Debug, Clone, PartialEq)]
pub struct Triangle {
    pub corners: [(f64, f64, f64); 3],
    pub normal: (f64, f64, f64),
    pub kind: i64,
}

/// Which map blocks an area loads, by where each lies.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockTable {
    pub width: i64,
    pub height: i64,
    /// A block's side in world units.
    pub size: i64,
    /// Each block (x, z) that has one, its file in `MAPS`.
    pub files: IndexMap<Block, i64>,
    /// A block's file in each variant the table lists for it, by the block and the variant.
    pub alternates: IndexMap<(Block, i64), i64>,
}

impl BlockTable {
    /// Each block's file with the blocks in these variants.
    pub fn files_in(&self, variants: &IndexMap<Block, i64>) -> IndexMap<Block, i64> {
        self.files
            .iter()
            .map(|(&block, &file)| {
                let variant = variants.get(&block).copied().unwrap_or(0);
                (
                    block,
                    self.alternates
                        .get(&(block, variant))
                        .copied()
                        .unwrap_or(file),
                )
            })
            .collect()
    }
}

/// A map block's floor mesh and its wall meshes.
pub type Meshes = (Vec<Triangle>, Vec<Vec<Triangle>>);

/// `min(a, b)`: `a`, unless `b` is less, so a NaN keeps whichever came first as Python's does.
fn least(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// `max(a, b)`, as `least` is `min`.
fn greatest(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// `min(values)`, which keeps the first of equal or unordered values.
fn least_of(values: &[f64]) -> f64 {
    values[1..]
        .iter()
        .fold(values[0], |best, &x| least(best, x))
}

/// `max(values)`, as `least_of` is `min`.
fn greatest_of(values: &[f64]) -> f64 {
    values[1..]
        .iter()
        .fold(values[0], |best, &x| greatest(best, x))
}

/// `sorted(values)` for floats: stable, and -0.0 and 0.0 are equal.
fn sorted(values: &[f64]) -> Vec<f64> {
    let mut ordered = values.to_vec();
    ordered.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ordered
}

/// The 32-bit float at word `index` of a triangle's bytes, as the float Python reads it.
fn float(raw: &[u8; 64], index: usize) -> f64 {
    f32::from_le_bytes(raw[index * 4..index * 4 + 4].try_into().expect("4 bytes")) as f64
}

/// A mesh's triangles. A RomError if it is not a mesh.
pub fn mesh(data: &[u8]) -> Result<Vec<Triangle>> {
    if py::slice(data, 0, 4) != MESH {
        return Err(Error::new(Kind::RomError, "not a collision mesh"));
    }
    let count = u32(data, 4)?;
    if 8 + count * TRIANGLE > data.len() as i64 {
        return Err(Error::new(
            Kind::RomError,
            format!("a mesh of {count} triangles runs past its end"),
        ));
    }
    let mut triangles: Vec<Triangle> = Vec::new();
    for at in (8..8 + count * TRIANGLE).step_by(TRIANGLE as usize) {
        let values = binary::take::<64>(data, at)?;
        let corners = [
            (float(&values, 0), float(&values, 1), float(&values, 2)),
            (float(&values, 4), float(&values, 5), float(&values, 6)),
            (float(&values, 8), float(&values, 9), float(&values, 10)),
        ];
        triangles.push(Triangle {
            corners,
            normal: (float(&values, 12), float(&values, 13), float(&values, 14)),
            kind: u32(data, at + KIND)?,
        });
    }
    Ok(triangles)
}

/// An area's block table, from its 'TR' pack. A RomError if it is not one.
pub fn block_table(data: &[u8]) -> Result<BlockTable> {
    let mut entries = pack_with(data, TABLE, 1)?;
    if entries.len() != 1 {
        return Err(Error::value(format!(
            "too many values to unpack (expected 1, got {})",
            entries.len()
        )));
    }
    let table = entries.remove(0);
    let (width, height, size) = (u32(&table, 0)?, u32(&table, 4)?, u32(&table, 8)?);
    // A product of two u32 and a record's size can pass an i64 where Python's int does not.
    let after =
        TABLE_HEAD.saturating_add(width.saturating_mul(height).saturating_mul(TABLE_RECORD));
    let count = u32(&table, TABLE_ALTERNATES)?;
    if width == 0
        || height == 0
        || size == 0
        || after.saturating_add(count * TABLE_RECORD) > table.len() as i64
    {
        return Err(Error::new(
            Kind::RomError,
            format!(
                "a block table of {width} by {height} blocks of {size} and {count} \
                 alternates does not fit"
            ),
        ));
    }
    let mut files: IndexMap<Block, i64> = IndexMap::new();
    for index in 0..width * height {
        let file = u16(&table, TABLE_HEAD + index * TABLE_RECORD)?;
        if file != NO_FILE {
            files.insert((index % width, index / width), file);
        }
    }
    let mut alternates: IndexMap<(Block, i64), i64> = IndexMap::new();
    for at in (after..after + count * TABLE_RECORD).step_by(TABLE_RECORD as usize) {
        let (x, z, number, file) = (
            u16(&table, at)?,
            u16(&table, at + 2)?,
            u16(&table, at + 4)?,
            u16(&table, at + 6)?,
        );
        if file != NO_FILE {
            alternates.insert(((x, z), number), file);
        }
    }
    Ok(BlockTable {
        width,
        height,
        size,
        files,
        alternates,
    })
}

/// A map block's floor and its wall meshes, from its 'BG' pack. A RomError if it is not one.
pub fn block_meshes(data: &[u8]) -> Result<Meshes> {
    let entries = pack_with(data, PACK, WALLS + 1)?;
    let floor = if !entries[FLOOR as usize].is_empty() {
        mesh(&entries[FLOOR as usize])?
    } else {
        Vec::new()
    };
    let mut walls: Vec<Vec<Triangle>> = Vec::new();
    for part in pack(&entries[WALLS as usize], PACK)? {
        if !part.is_empty() {
            walls.push(mesh(&part)?);
        }
    }
    Ok((floor, walls))
}

/// The heights of an area's open cells' floors, in world units (`rasterize`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Floors {
    /// Each block's cells, a row at a time from the northwest: its lowest open floor's bottom.
    pub low: IndexMap<Block, Vec<i16>>,
    /// And that floor's top.
    pub high: IndexMap<Block, Vec<i16>>,
    /// The open floors above the lowest, lowest first, of each cell that has more than one.
    pub more: IndexMap<Cell, Vec<Level>>,
    /// Every floor, lowest first, of each cell a wall closes a floor of: what lies under a body
    /// kept off the wall by its radius rather than by half a cell (`AreaWalls.under`).
    pub walled: IndexMap<Cell, Vec<Level>>,
}

/// `functools.lru_cache(maxsize=size)`: the entries least recently used first, the one asked for
/// last moved to the end, and the first dropped when a new one would pass `size`.
struct Lru<K, V> {
    size: usize,
    entries: Vec<(K, V)>,
}

impl<K: PartialEq, V> Lru<K, V> {
    fn new(size: i64) -> Self {
        Lru {
            size: size.max(0) as usize,
            entries: Vec::new(),
        }
    }

    fn get(&mut self, key: &K) -> Option<&mut V> {
        let at = self.entries.iter().position(|(held, _)| held == key)?;
        let entry = self.entries.remove(at);
        self.entries.push(entry);
        self.entries.last_mut().map(|(_, value)| value)
    }

    fn insert(&mut self, key: K, value: V) {
        if self.size == 0 {
            return;
        }
        if self.entries.len() >= self.size {
            self.entries.remove(0);
        }
        self.entries.push((key, value));
    }
}

/// The tiles made, by the pockets they leave open (None for all) and the quarter they are turned
/// by, the last used kept.
type TileSets = Lru<(Option<Vec<i64>>, i64), IndexMap<Block, Option<Chunk>>>;

/// `mutex.lock()`, which a Python `with lock:` is: released when the block ends in an exception,
/// so a read that panicked does not leave the lock held for good.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A patch of water and its shore (`AreaWalls.waters`), or of rough ground and its edge
/// (`AreaWalls.roughs`).
#[derive(Debug, Clone, PartialEq)]
pub struct Water {
    /// Python's `frozenset`, only tested and its least taken.
    pub inside: HashSet<Cell>,
    /// Its cells beside a cell not of it, where it is walked up to: on a shore, the shore's.
    pub edge: Vec<Cell>,
}

/// The ground a ride alone goes over, the last five of the arguments Python's `AreaWalls` is made
/// from, each of them none by default.
#[derive(Debug, Clone, Default)]
pub struct Ridden {
    /// The cells over water, with its height (`AreaWalls.waters`).
    pub wet: IndexMap<Cell, f64>,
    /// Those of the closed cells the shore's walls alone reach.
    pub shore: HashSet<Cell>,
    /// The cells over rough ground, with its height (`AreaWalls.roughs`).
    pub rough: IndexMap<Cell, f64>,
    /// Those its edge's walls alone reach.
    pub edge: HashSet<Cell>,
    /// Those walls' sides.
    pub edges: Vec<Side>,
}

/// One area's ground: which cells of its blocks the player can stand in, on which floors,
/// and which floors are joined side to side into one **pocket**, all of it walked to from any
/// of it.
pub struct AreaWalls {
    /// Each two pockets that are one to a body, joined at a corner (`_corner_pockets`).
    corners: Vec<(i64, i64)>,
    floors: Floors,
    labels: IndexMap<Block, Vec<i32>>,
    more: IndexMap<Cell, Vec<i64>>,
    open: IndexMap<Block, Vec<u8>>,
    seams: Vec<(Cell, Cell)>,
    side: i64,
    /// The tiles made, by the pockets they leave open (None for all) and the quarter they are
    /// turned by, the last used kept.
    tile_sets: Mutex<TileSets>,
    /// The cells of each of the story's barriers. Python's are `frozenset`s, only tested and
    /// gathered into another set.
    pub barriers: Vec<HashSet<Cell>>,
    /// Each closed cell a ledge is jumped over, with the cell it is jumped from, a step
    /// before it, and the one it lands on: a step past it, or two where the cell past it is
    /// closed as well (`_ledges`).
    pub ledges: IndexMap<Cell, (Cell, Cell)>,
    /// What a body is kept its radius off (`sm.field.lattice`).
    pub sides: Vec<Side>,
    /// What Mudsdale's body is kept off on rough ground: the sides but those of its edge,
    /// which it rides over (`EDGE`).
    pub galloped: Vec<Side>,
    /// Each patch of water with its shore (`_waters`).
    pub waters: Vec<Water>,
    /// Every cell of a patch of water (`wet`). Python's `frozenset`, only tested.
    wet: HashSet<Cell>,
    /// Each patch of rough ground with its edge, which Mudsdale Gallop rides over as Lapras
    /// Paddle rides over water (`_waters`, `EDGE`).
    pub roughs: Vec<Water>,
    /// The cells Mudsdale is on rough ground in: every one of `roughs` but those of its edge
    /// beside open ground of no patch. A walker kept off the edge stands in one of those on its
    /// near side, and counted on rough ground there, stepped over the edge: on Route 12 the way
    /// from the path into the rough ground's corner went 31 cells across it on foot (spike
    /// 346). Python's `frozenset`, only tested.
    pub rough_cells: HashSet<Cell>,
    /// Each open cell Lapras is called from, facing the water, with the cell of the water
    /// it lands in; and riding back into the shore, landing in the first (`_shores`). And the
    /// same across rough ground's edge, on Mudsdale.
    pub shores: Vec<(Cell, Cell)>,
    /// The pockets each patch of water joins, its own and those of the land it is called
    /// from: one to a player who rides Lapras (`joined`); and each patch of rough ground, on
    /// Mudsdale. Python's `frozenset`s, only tested and joined into another.
    afloat: Vec<HashSet<i64>>,
}

impl AreaWalls {
    /// `side` cells to a block's side; `cells` each block's cells, a byte each, a row at a
    /// time from the northwest, 1 where open; `floors` the heights of the open cells' floors,
    /// or None for one floor a cell, every one at the same height; `barriers` the cells of each
    /// of the story's barriers, which `cells` leaves open. No ledges: `with_faces` gives them,
    /// nor sides, and so no corners (`_corner_pockets`), nor water, nor rough ground.
    pub fn new(
        side: i64,
        cells: IndexMap<Block, Vec<u8>>,
        floors: Option<Floors>,
        barriers: Vec<HashSet<Cell>>,
    ) -> AreaWalls {
        AreaWalls::made(
            side,
            cells,
            floors,
            barriers,
            Vec::new(),
            1.0,
            Ridden::default(),
        )
        .expect("no sides, so no corner is looked at, which alone may raise")
    }

    /// Python's `__init__` but for the ledges: the cells numbered into pockets, and with
    /// `sides`, the pockets a corner joins, and the water and the rough ground (`_waters`), which
    /// no ledge changes.
    fn made(
        side: i64,
        cells: IndexMap<Block, Vec<u8>>,
        floors: Option<Floors>,
        barriers: Vec<HashSet<Cell>>,
        sides: Vec<Side>,
        cell: f64,
        ridden: Ridden,
    ) -> Result<AreaWalls> {
        let floors = floors.unwrap_or_default();
        let (labels, more, seams, corners) = label(&cells, &floors, side);
        let edges: HashSet<[u64; 6]> = ridden.edges.iter().map(|&side| side_key(side)).collect();
        let galloped = sides
            .iter()
            .copied()
            .filter(|&found| !edges.contains(&side_key(found)))
            .collect();
        let mut walls = AreaWalls {
            corners: Vec::new(),
            barriers,
            ledges: IndexMap::new(),
            sides,
            galloped,
            floors,
            labels,
            more,
            open: cells,
            seams,
            side,
            tile_sets: Mutex::new(Lru::new(TILE_SETS)),
            waters: Vec::new(),
            wet: HashSet::new(),
            roughs: Vec::new(),
            rough_cells: HashSet::new(),
            shores: Vec::new(),
            afloat: Vec::new(),
        };
        walls.corners = walls.corner_pockets(&corners, cell)?;
        walls.waters = walls.waters_of(&ridden.wet, ridden.shore);
        walls.wet = walls
            .waters
            .iter()
            .flat_map(|water| water.inside.iter().copied())
            .collect();
        walls.roughs = walls.waters_of(&ridden.rough, ridden.edge);
        let inside: HashSet<Cell> = walls
            .roughs
            .iter()
            .flat_map(|patch| patch.inside.iter().copied())
            .collect();
        let beside = |(x, z): Cell| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dz| {
                    let near = (x + dx, z + dz);
                    walls.open(near) == Some(true) && !inside.contains(&near)
                })
            })
        };
        let rough_cells = inside
            .iter()
            .copied()
            .filter(|&cell| walls.open(cell) == Some(true) || !beside(cell))
            .collect();
        walls.rough_cells = rough_cells;
        let mut shores =
            walls.shores_of(cell, &walls.waters, &Walls::new(&walls.sides, LAPRAS)?)?;
        shores.extend(walls.shores_of(
            cell,
            &walls.roughs,
            &Walls::new(&walls.galloped, MUDSDALE)?,
        )?);
        walls.shores = shores;
        let mut afloat: Vec<HashSet<i64>> = Vec::new();
        for patch in walls.waters.iter().chain(&walls.roughs) {
            let found: HashSet<i64> = walls
                .shores
                .iter()
                .filter(|(_land, water)| patch.inside.contains(water))
                .flat_map(|&(land, water)| [land, water])
                .flat_map(|cell| walls.near(cell))
                .collect();
            if !found.is_empty() {
                afloat.push(found);
            }
        }
        walls.afloat = afloat;
        Ok(walls)
    }

    /// `AreaWalls(side, cells, floors, barriers, faces, cell, sides, wet, shore, rough, edge,
    /// edges)`: `faces` the floor's triangles steep enough to be a ledge's face, in world units,
    /// `cell` of them to a cell (`ledges`); `sides` every side of the walls' triangles seen from
    /// above, the barriers' left out; `ridden` the rest (`Ridden`): `wet` the cells over water,
    /// with its height, and `shore` those the shore's walls alone reach (`waters`); `rough` the
    /// cells over rough ground, `edge` those its edge's walls alone reach, and `edges` those walls'
    /// sides (`roughs`). Python's `cell` defaults to 1.0, and `sides` and the rest to none.
    #[allow(clippy::too_many_arguments)]
    pub fn with_faces(
        side: i64,
        cells: IndexMap<Block, Vec<u8>>,
        floors: Option<Floors>,
        barriers: Vec<HashSet<Cell>>,
        faces: &[Triangle],
        cell: f64,
        sides: Vec<Side>,
        ridden: Ridden,
    ) -> Result<AreaWalls> {
        let mut walls = AreaWalls::made(side, cells, floors, barriers, sides, cell, ridden)?;
        walls.ledges = walls.ledges_of(faces, cell)?;
        Ok(walls)
    }

    /// Each patch of the water Lapras Paddle rides over: the cells side by side over water
    /// (`WATER`), and the closed ones of its shore, which Lapras jumps, as ORAS's shore is part
    /// of the sea it lies along (`chunk.SHORE`). A cell with a floor more than `STEP` above the
    /// water is no water, as Kala'e Bay's sand 57 above the sea floor under it is not (spike
    /// 338). A wall in the water does not part it: walls of the first mesh close cells across
    /// Kala'e Bay's sea, which taken out made it eleven patches. A patch with no open water is
    /// none, as a strip of sea floor at the foot of its western cliff, which nobody can be on;
    /// nor is one with no shore, which Lapras is never called onto, as nine in Sun lie at a
    /// map's edge or past its walls, among them Route 17's two and the pool west of Brooklet
    /// Hill's pond. Python's `_waters`.
    fn waters_of(&self, wet: &IndexMap<Cell, f64>, shore: HashSet<Cell>) -> Vec<Water> {
        let water: HashSet<Cell> = wet
            .iter()
            .filter(|&(&cell, &height)| {
                !self
                    .under(cell)
                    .iter()
                    .any(|&(low, _high)| low as f64 > height + STEP as f64)
            })
            .map(|(&cell, _height)| cell)
            .collect();
        let shore: HashSet<Cell> = shore
            .into_iter()
            .filter(|&cell| self.open(cell) == Some(false))
            .collect();
        let mut left: HashSet<Cell> = water.union(&shore).copied().collect();
        let mut out: Vec<Water> = Vec::new();
        while let Some(&first) = left.iter().min() {
            left.remove(&first);
            let (mut patch, mut todo) = (vec![first], vec![first]);
            while let Some((x, z)) = todo.pop() {
                for near in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                    if left.remove(&near) {
                        patch.push(near);
                        todo.push(near);
                    }
                }
            }
            let inside: HashSet<Cell> = patch.into_iter().collect();
            if inside.iter().any(|cell| shore.contains(cell))
                && inside
                    .iter()
                    .any(|cell| water.contains(cell) && self.open(*cell) == Some(true))
            {
                let mut edge: Vec<Cell> = inside
                    .iter()
                    .copied()
                    .filter(|&(x, z)| {
                        ![(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
                            .iter()
                            .all(|near| inside.contains(near))
                    })
                    .collect();
                edge.sort();
                out.push(Water { inside, edge });
            }
        }
        out
    }

    /// The pocket of an open cell's highest floor, else those of the open cells nearest round
    /// it (`_round`).
    fn near(&self, cell: Cell) -> Vec<i64> {
        match self.pocket(cell, None) {
            None => self.round(cell, None, None, 3).into_iter().collect(),
            Some(found) => vec![found],
        }
    }

    /// Whether the cell is of a patch of water (`waters`).
    pub fn wet(&self, cell: Cell) -> bool {
        self.wet.contains(&cell)
    }

    /// Whether Mudsdale is on rough ground in the cell (`rough_cells`).
    pub fn rough(&self, cell: Cell) -> bool {
        self.rough_cells.contains(&cell)
    }

    /// Each jump over a shore (`shores`): from an open cell beside a patch of water, across
    /// the patch's closed cells in a line, `LEAP` or fewer, the way the cell before them looks,
    /// to the first open cell past them that the ride's body fits in, kept off `walls`, `FIT`
    /// or fewer past the first; none where none fits. Lapras is called facing the water, and
    /// lands past the shore's wall; it is ridden back into it and the player lands on its far
    /// side. Mudsdale rides over rough ground's edge, `walls` all but the edge's. `cell` world
    /// units to a cell. Python's `_shores`.
    fn shores_of(&self, cell: f64, patches: &[Water], walls: &Walls) -> Result<Vec<(Cell, Cell)>> {
        let mut found: Vec<(Cell, Cell)> = Vec::new();

        let fits = |at: Cell| -> Result<bool> {
            let middle = ((at.0 as f64 + 0.5) * cell, (at.1 as f64 + 0.5) * cell);
            for (level, _pocket) in self.pockets(at) {
                if walls.apart(middle, middle, level)? >= walls.radius {
                    return Ok(true);
                }
            }
            Ok(false)
        };

        for water in patches {
            let mut inside: Vec<Cell> = water.inside.iter().copied().collect();
            inside.sort();
            for (x, z) in inside {
                if self.open((x, z)) != Some(false) {
                    continue;
                }
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let land = (x - dx, z - dz);
                    if water.inside.contains(&land) || self.open(land) != Some(true) {
                        continue;
                    }
                    for out in 1..LEAP + 1 {
                        let first = (x + dx * out, z + dz * out);
                        if !water.inside.contains(&first) {
                            break;
                        }
                        if self.open(first) != Some(true) {
                            continue;
                        }
                        for past in 0..FIT + 1 {
                            let at = (first.0 + dx * past, first.1 + dz * past);
                            if !water.inside.contains(&at) || self.open(at) != Some(true) {
                                break;
                            }
                            if fits(at)? {
                                found.push((land, at));
                                break;
                            }
                        }
                        break;
                    }
                }
            }
        }
        Ok(found)
    }

    /// These pockets and every one their ledges drop into, and theirs in turn: a player who
    /// can walk to a ledge can be below it. And every pocket a corner joins to one of them
    /// (`_corner_pockets`).
    fn below(&self, mut pockets: HashSet<i64>) -> HashSet<i64> {
        let mut grew = !self.ledges.is_empty() || !self.corners.is_empty();
        while grew {
            grew = false;
            for &(before, after) in self.ledges.values() {
                let into = self.pocket(after, None);
                if let Some(into) = into
                    && !pockets.contains(&into)
                    && self
                        .levels(before)
                        .iter()
                        .any(|(_level, pocket)| pockets.contains(pocket))
                {
                    pockets.insert(into);
                    grew = true;
                }
            }
            for &(one, other) in &self.corners {
                if pockets.contains(&one) != pockets.contains(&other) {
                    pockets.insert(one);
                    pockets.insert(other);
                    grew = true;
                }
            }
        }
        pockets
    }

    /// Each two pockets joined at a corner: two open cells diagonal to each other, the two
    /// cells beside both closed, whose floors come within `STEP` and between a point of one and
    /// a point of the other a body walks straight, its radius off every wall (`CORNER_POINTS`).
    /// The cells join floors side to side alone, and close a cell a wall comes within half a
    /// cell of the centre of: a gap one cell wide that runs across the cells is to them no gap.
    ///
    /// In Ten Carat Hill's cave the ramp up to a shelf 78 over the floor starts at such a gap,
    /// (130, 34) to (129, 33) to (128, 32), every wall 37 or more from the line through their
    /// centres: the shelf was a pocket of its own, and P said "no path" to its two item balls
    /// (the save ten_carat_hill_pathfinding_glitch_maybe, spike 339). A body walks through the
    /// corners of 1,755 pairs of pockets in Sun and 2,048 in Ultra Sun, most of them a cell or two
    /// along a wall that runs across the cells; from the centres alone it was 751 and 873.
    ///
    /// Only cells of one floor each: which of two a corner is on, its cells do not say. None
    /// where the walls' sides are not known, as nothing then says a wall is not in the way.
    fn corner_pockets(&self, corners: &[(Cell, Cell)], cell: f64) -> Result<Vec<(i64, i64)>> {
        if self.sides.is_empty() {
            return Ok(Vec::new());
        }
        let mut found: HashSet<(i64, i64)> = HashSet::new();
        let mut sided: Option<Walls> = None;
        for &(a, b) in corners {
            let (mine, theirs) = (self.levels(a), self.levels(b));
            if mine.len() != 1 || theirs.len() != 1 {
                continue;
            }
            let ((level, one), (there, other)) = (mine[0], theirs[0]);
            let pair = (one.min(other), one.max(other));
            if one == other
                || found.contains(&pair)
                || apart(whole_range(level), whole_range(there)) > STEP as f64
            {
                continue;
            }
            if sided.is_none() {
                sided = Some(Walls::new(&self.sides, RADIUS)?);
            }
            let sided = sided.as_ref().expect("made above");
            let at =
                |(x, z): Cell, (dx, dz): Point| ((x as f64 + dx) * cell, (z as f64 + dz) * cell);
            'walked: for p in CORNER_POINTS {
                for q in CORNER_POINTS {
                    if sided.clear(at(a, p), at(b, q), level, RADIUS)? {
                        found.insert(pair);
                        break 'walked;
                    }
                }
            }
        }
        let mut found: Vec<(i64, i64)> = found.into_iter().collect();
        found.sort();
        Ok(found)
    }

    /// These pockets and every pocket of `joined`'s cells where one of the same cells is in
    /// them, and every one those drop into, and theirs in turn (`_below`); and the water and
    /// the land round it, where Lapras is called from one of them (`shores`). A cell that is
    /// not open counts as the open cells nearest round it (`_round`): Verdant Cavern's tunnel
    /// puts the player at its mouth, nearer the rock than half a cell.
    pub fn joined(&self, pockets: HashSet<i64>, joined: &[Vec<Cell>]) -> HashSet<i64> {
        let mut groups: Vec<HashSet<i64>> = self.afloat.clone();
        groups.extend(
            joined
                .iter()
                .map(|cells| cells.iter().flat_map(|&cell| self.near(cell)).collect()),
        );
        let mut out = pockets;
        let mut grew = !groups.is_empty();
        while grew {
            grew = false;
            for group in &groups {
                if !group.is_disjoint(&out) && !group.is_subset(&out) {
                    out = self.below(out.union(group).copied().collect());
                    grew = true;
                }
            }
        }
        out
    }

    /// The ledges, a closed cell each (`ledges`). A ledge's face is a floor triangle steeper
    /// than `SLANT` that falls `STEP` or more, with a wall along its foot: the cell it covers
    /// is closed, and the cell above it, the way the face looks up, open on a floor higher than
    /// the cell below it by `STEP` or more. On Route 1 the yard by the Advanced Tips sign is
    /// walled all round, and jumped into east from (440, 336) and out of it south from (449,
    /// 344) (spike 318). A face that leaves no closed cell between its two floors is not one.
    ///
    /// A ledge has a wall along its top as well as its foot, and where they fall either side of
    /// the line between two cells both are closed, and the floor below is the cell past the
    /// second: Melemele Meadow's ledge by its Sightseer, walled at z 25.68 and 26.08, drops
    /// from z 24 to z 27 (the save melemele_meadow_ledges). Taken as none, half the ledges'
    /// cells were missed, 329 of Sun's 667 and 346 of Ultra Sun's 737, dropping what the rest
    /// drop, 50 to 90 for all but ten.
    /// ponytail: the cells' own search jumps one cell and takes no ledge two deep; Sun's ways
    /// are its lattice's, which lands where the ledge says.
    ///
    /// A face with no area is the game's own line along a ledge's top (`rasterize`), and makes
    /// a ledge only of a cell whose centre is beside it, not past its end: Route 1's long ledge
    /// ends 0.2 of a cell into the column west of its last, where a Little boy stands at its
    /// top, and the way to Kukui's lab jumped down through him (sun_meeting_hau, spike 339).
    ///
    /// One that lands in a single cell shut on every side is none: nobody could leave it. The
    /// Battle Tree's temple has a wall round its PC's table, open floor under it, and P led round
    /// to the back of the PC, up the stairs, from in front of it (the save
    /// battle_tree_pathfinding_glitch). No other in Sun or Ultra Sun lands in one cell.
    fn ledges_of(&self, faces: &[Triangle], cell: f64) -> Result<IndexMap<Cell, (Cell, Cell)>> {
        let mut found: IndexMap<Cell, (Cell, Cell)> = IndexMap::new();
        for face in faces {
            let (nx, _ny, nz) = face.normal;
            let (dx, dz) = if nx.abs() > nz.abs() {
                (if nx > 0.0 { 1 } else { -1 }, 0)
            } else {
                (0, if nz > 0.0 { 1 } else { -1 })
            };
            let corners = flat(face, cell);
            let [(ax, az), (bx, bz), last] = corners;
            let along = (last == (bx, bz)).then_some((bx - ax, bz - az));
            let xs = [corners[0].0, corners[1].0, corners[2].0];
            let zs = [corners[0].1, corners[1].1, corners[2].1];
            for row in py::floor(least_of(&zs) - REACH)?..py::floor(greatest_of(&zs) + REACH)? + 1 {
                for column in
                    py::floor(least_of(&xs) - REACH)?..py::floor(greatest_of(&xs) + REACH)? + 1
                {
                    if found.contains_key(&(column, row)) || self.open((column, row)) != Some(false)
                    {
                        continue;
                    }
                    if distance((column as f64 + 0.5, row as f64 + 0.5), &corners) >= REACH {
                        continue;
                    }
                    if let Some(along) = along {
                        let on = (column as f64 + 0.5 - ax) * along.0
                            + (row as f64 + 0.5 - az) * along.1;
                        if !(0.0 <= on && on <= along.0.powf(2.0) + along.1.powf(2.0)) {
                            continue;
                        }
                    }
                    let (before, mut after) = ((column - dx, row - dz), (column + dx, row + dz));
                    if self.open(after) == Some(false) {
                        after = (after.0 + dx, after.1 + dz);
                    }
                    let (above, below) = (self.floors(before), self.floors(after));
                    if let (Some(top), Some(bottom)) = (above.last(), below.last())
                        && top.0 - bottom.1 >= STEP
                        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .into_iter()
                            .any(|(out_x, out_z)| {
                                self.open((after.0 + out_x, after.1 + out_z)) == Some(true)
                            })
                    {
                        found.insert((column, row), (before, after));
                    }
                }
            }
        }
        Ok(found)
    }

    pub fn blocks(&self) -> HashSet<Block> {
        self.open.keys().copied().collect()
    }

    /// Whether the player can stand in the cell, on any of its floors, or None where no block
    /// of the area holds it.
    pub fn open(&self, cell: Cell) -> Option<bool> {
        let block = (
            py::floordiv(cell.0, self.side),
            py::floordiv(cell.1, self.side),
        );
        let cells = self.open.get(&block)?;
        let (x, z) = (cell.0 - block.0 * self.side, cell.1 - block.1 * self.side);
        Some(cells[(z * self.side + x) as usize] != 0)
    }

    /// The floors of the cell the player can stand on, lowest first: none where it is not
    /// open.
    pub fn floors(&self, cell: Cell) -> Vec<Level> {
        self.levels(cell)
            .into_iter()
            .map(|(level, _pocket)| level)
            .collect()
    }

    /// The floors of the cell the player can stand on, lowest first, each with its pocket.
    pub fn pockets(&self, cell: Cell) -> Vec<(Level, i64)> {
        self.levels(cell)
    }

    /// Every cell of the area's blocks, a block at a time, a row at a time.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        let side = self.side;
        self.open.keys().flat_map(move |&(bx, bz)| {
            (bz * side..(bz + 1) * side)
                .flat_map(move |z| (bx * side..(bx + 1) * side).map(move |x| (x, z)))
        })
    }

    /// Every floor of the cell, lowest first, open or not: a wall within half a cell of its
    /// centre closes it to the cells, while a body 37 across may still stand on it.
    pub fn under(&self, cell: Cell) -> Vec<Level> {
        match self.floors.walled.get(&cell) {
            Some(walled) => walled.clone(),
            None => self.floors(cell),
        }
    }

    /// The pocket an open cell's floor is in, numbered from 1, or None for any other cell: the
    /// floor nearest `height`, or the highest.
    pub fn pocket(&self, cell: Cell, height: Option<f64>) -> Option<i64> {
        let levels = self.levels(cell);
        if levels.is_empty() {
            None
        } else {
            Some(nearest_with(&levels, height).1)
        }
    }

    /// The pockets a player standing in the cell can walk to: its own, or where the cell is
    /// not open — the player in bed, or nearer a wall than half a cell — those of the open cells
    /// nearest round it, up to two cells away, which may be either side of the wall. Choosing
    /// one would close the player's own pocket whenever it chose wrong, and the cell does not
    /// say which side of the wall the player is on. None at all further than that.
    ///
    /// Where the player's own place is known, `at` in cells, a pocket whose nearest open cell is
    /// `ACROSS` further from it than the nearest of all is across the wall, and left out. At the
    /// counter of a Pokémon Center the player talking to the nurse stands in its cell, and the
    /// floor behind it was kept as theirs: P led them 1 north, into the counter
    /// (us_pokemon_center_pathfinding_glitch).
    ///
    /// With `height`, the player's y, only the floors within `STEP` of it: the route below a
    /// town's edge is not where a player standing on the edge is. Every floor where none of
    /// those cells has one there, as when the player is in the air.
    ///
    /// A cell no block of the area holds is ground run on from the area's own, and the pockets
    /// are those of the open cells nearest it, up to a block's side away. Beside Hau'oli City's
    /// way out to Route 2 the player stands 10 cells north of the city's blocks: with no pocket
    /// theirs, every floor was open to them, a house's behind its door and a walled yard's, and
    /// P's way to the Tourist Bureau aimed at cells within its doorway that no way reaches
    /// (spike 336).
    pub fn reachable(
        &self,
        standing: Cell,
        height: Option<f64>,
        at: Option<(f64, f64)>,
    ) -> HashSet<i64> {
        let rings = if self.open(standing).is_some() {
            3
        } else {
            self.side + 1
        };
        self.below(self.round(standing, height, at, rings))
    }

    /// The pockets of the cell, or of the open cells nearest round it, looked for in `rings`
    /// rings of cells (`reachable`). Python's `rings` defaults to 3.
    fn round(
        &self,
        standing: Cell,
        height: Option<f64>,
        at: Option<(f64, f64)>,
        rings: i64,
    ) -> HashSet<i64> {
        let wanteds: Vec<Option<f64>> = match height {
            Some(height) => vec![Some(height), None],
            None => vec![None],
        };
        for wanted in wanteds {
            for ring in 0..rings {
                // Python's is a set of (pocket, centre), iterated only to take each pocket's
                // nearest, which no order changes.
                let mut found: Vec<(i64, (f64, f64))> = Vec::new();
                for dx in -ring..=ring {
                    for dz in -ring..=ring {
                        if dx.abs().max(dz.abs()) != ring {
                            continue;
                        }
                        for (level, pocket) in self.levels((standing.0 + dx, standing.1 + dz)) {
                            if wanted.is_none_or(|wanted| {
                                apart(whole_range(level), (wanted, wanted)) <= STEP as f64
                            }) {
                                let centre = (
                                    (standing.0 + dx) as f64 + 0.5,
                                    (standing.1 + dz) as f64 + 0.5,
                                );
                                found.push((pocket, centre));
                            }
                        }
                    }
                }
                if found.is_empty() {
                    continue;
                }
                let Some(at) = at else {
                    return found.iter().map(|&(pocket, _centre)| pocket).collect();
                };
                let mut near: IndexMap<i64, f64> = IndexMap::new();
                for (pocket, centre) in found {
                    let far = py::hypot(at.0 - centre.0, at.1 - centre.1);
                    let held = near.get(&pocket).copied().unwrap_or(f64::INFINITY);
                    // Python's `min(held, far)`: `held` unless `far` is less.
                    near.insert(pocket, if far < held { far } else { held });
                }
                // `min(near.values())`: the first kept unless another is less.
                let nearest = near
                    .values()
                    .copied()
                    .reduce(|nearest, far| if far < nearest { far } else { nearest })
                    .unwrap_or(f64::INFINITY);
                return near
                    .into_iter()
                    .filter(|&(_pocket, far)| far <= nearest + ACROSS)
                    .map(|(pocket, _far)| pocket)
                    .collect();
            }
        }
        HashSet::new()
    }

    /// The area's cells as ORAS's chunks, which is what `field.Ground` walks: 40 cells a
    /// side, a closed cell's blocked bit set, and a cell no block holds left open, as a cell no
    /// loaded chunk holds is. Every chunk the area has, or only those `margin` cells or less
    /// from the box round `near`: the pathfinder searches the box round every chunk it is given,
    /// and a whole area's is up to 400 cells across.
    ///
    /// With `standing`, the player's cell, an open cell they cannot walk to from there is
    /// closed as well. Floor runs on under a bed and under a house seen from outdoors, walled
    /// all round, and a thing on the bed would otherwise be a goal to walk onto that no way
    /// reaches, where it should be walked up to. With `height` as well, the player's y (their
    /// model's), only the pockets of the floors at that height are theirs, and with `at`, their
    /// place in cells, only those on their side of a wall they stand against (`reachable`).
    /// Each of `joined` is cells whose pockets are one to the player: a crossing's places, one
    /// each side of the fence it puts them past (`cross`).
    ///
    /// A chunk has one floor a cell. Where two cells side by side hold floors that do not join
    /// — a drop with no wall along it — one of the two is closed, never `standing`: the one
    /// whose floor is further from `height`, or without it the lower. ORAS's pathfinding walks
    /// round a ledge in the same way, as it does a tree.
    ///
    /// With `turn`, the chunks are the area's cells turned that many quarters (`camera`), as the
    /// pad walks them: `near` is in those cells, and `standing` in the world's.
    pub fn chunks(
        &self,
        near: Option<&[Cell]>,
        margin: i64,
        standing: Option<Cell>,
        turn: i64,
        height: Option<f64>,
        at: Option<(f64, f64)>,
        joined: &[Vec<Cell>],
    ) -> Result<Vec<Chunk>> {
        let keep: Option<HashSet<i64>> = match standing {
            None => None,
            Some(standing) => {
                let found = self.reachable(standing, height, at);
                if found.is_empty() { None } else { Some(found) }
            }
        };
        let keep = keep.map(|keep| self.joined(keep, joined));
        // A player walking along a wall stands in its pocket and the one behind it by turns, and
        // the navigator asks for the ground every poll while it guides: making Route 1's 111
        // tiles again at each turn took 0.14 s.
        let key = (
            keep.as_ref().map(|keep| {
                let mut pockets: Vec<i64> = keep.iter().copied().collect();
                pockets.sort();
                pockets
            }),
            turn,
        );
        let mut tile_sets = locked(&self.tile_sets);
        if tile_sets.get(&key).is_none() {
            tile_sets.insert(key.clone(), IndexMap::new());
        }
        let made = tile_sets.get(&key).expect("the set just made");
        let side = CHUNK;
        let spans: Vec<(i64, i64, i64, i64)> = match near {
            None => {
                let mut spans = Vec::new();
                for &(bx, bz) in self.open.keys() {
                    let ((west, north), (width, depth)) = turned_box(
                        (bx * self.side, bz * self.side),
                        (self.side, self.side),
                        turn,
                    );
                    spans.push((west, north, west + width - 1, north + depth - 1));
                }
                spans
            }
            Some(cells) => {
                if cells.is_empty() {
                    return Ok(Vec::new());
                }
                let r#box = Box::around(cells.iter().copied(), margin)?;
                vec![(r#box.west, r#box.north, r#box.east, r#box.south)]
            }
        };
        let mut found: HashSet<(i64, i64)> = HashSet::new();
        for &(west, north, east, south) in &spans {
            for tz in py::floordiv(north, side)..py::floordiv(south, side) + 1 {
                for tx in py::floordiv(west, side)..py::floordiv(east, side) + 1 {
                    found.insert((tx, tz));
                }
            }
        }
        let mut tiles: Vec<(i64, i64)> = found.into_iter().collect();
        tiles.sort_by_key(|tile| (tile.1, tile.0));
        // Which cell of a seam is closed changes with the player's height, which changes on
        // every step up a stair, while a whole area holds a few hundred seams at most: they are
        // laid over the tiles kept rather than kept in them.
        let mut cut: IndexMap<Block, Vec<(i64, i64)>> = IndexMap::new();
        for cell in self.cut(keep.as_ref(), standing, height) {
            let (x, z) = turned(cell, turn);
            cut.entry((py::floordiv(x, side), py::floordiv(z, side)))
                .or_default()
                .push((py::modulo(z, side) * side + py::modulo(x, side), BLOCKED));
        }
        // A ledge is a blocked cell of the kind jumped down its way, as ORAS's are: the way
        // steps from the cell before it to the cell after in one move (`pathfind`). Its way is
        // the step onto it from the cell before, the cell it lands on being one past it or two.
        for (&ledge, &(before, after)) in &self.ledges {
            if let Some(keep) = &keep
                && !(self.kept(before, keep) && self.kept(after, keep))
            {
                continue;
            }
            let (x, z) = turned(ledge, turn);
            let (bx, bz) = turned(before, turn);
            let word = BLOCKED | ledge_kind((x - bx, z - bz))? << KIND_SHIFT;
            cut.entry((py::floordiv(x, side), py::floordiv(z, side)))
                .or_default()
                .push((py::modulo(z, side) * side + py::modulo(x, side), word));
        }
        let mut chunks: Vec<Chunk> = Vec::new();
        for tile in tiles {
            let Some(mut chunk) = self.tile(tile, keep.as_ref(), made, turn) else {
                continue;
            };
            if let Some(ats) = cut.get(&tile) {
                let mut words = chunk.words.clone();
                for &(index, word) in ats {
                    words[index as usize] |= word;
                }
                chunk = Chunk::new(chunk.origin, words);
            }
            chunks.push(chunk);
        }
        Ok(chunks)
    }

    /// The cells closed where two side by side hold floors of the pockets kept that do not
    /// join (`chunks` says which).
    fn cut(
        &self,
        keep: Option<&HashSet<i64>>,
        standing: Option<Cell>,
        height: Option<f64>,
    ) -> HashSet<Cell> {
        let mut closed: HashSet<Cell> = HashSet::new();
        for &(a, b) in &self.seams {
            let kept = |found: &(Level, i64)| keep.is_none_or(|keep| keep.contains(&found.1));
            let ours: Vec<(Level, i64)> = self.levels(a).into_iter().filter(kept).collect();
            let theirs: Vec<(Level, i64)> = self.levels(b).into_iter().filter(kept).collect();
            if ours.is_empty() || theirs.is_empty() {
                continue;
            }
            let (first, second) = (
                nearest_with(&ours, height).0,
                nearest_with(&theirs, height).0,
            );
            if apart(whole_range(first), whole_range(second)) <= STEP as f64 {
                continue;
            }
            let mut shut = match height {
                None => {
                    if first < second {
                        a
                    } else {
                        b
                    }
                }
                Some(height) => {
                    if apart(whole_range(first), (height, height))
                        > apart(whole_range(second), (height, height))
                    {
                        a
                    } else {
                        b
                    }
                }
            };
            if Some(shut) == standing {
                shut = if shut == a { b } else { a };
            }
            closed.insert(shut);
        }
        closed
    }

    fn tile(
        &self,
        tile: Block,
        keep: Option<&HashSet<i64>>,
        made: &mut IndexMap<Block, Option<Chunk>>,
        turn: i64,
    ) -> Option<Chunk> {
        if !made.contains_key(&tile) {
            let origin = (tile.0 * CHUNK, tile.1 * CHUNK);
            let mut words: Vec<i64> = Vec::new();
            let mut known = false;
            for z in origin.1..origin.1 + CHUNK {
                for x in origin.0..origin.0 + CHUNK {
                    let world = unturned((x, z), turn);
                    let mut walkable = self.open(world);
                    known = known || walkable.is_some();
                    if walkable == Some(true)
                        && let Some(keep) = keep
                    {
                        walkable = Some(self.kept(world, keep));
                    }
                    words.push(if walkable == Some(false) {
                        BLOCKED
                    } else if self.wet.contains(&world) {
                        WATER_BIT
                    } else {
                        0
                    });
                }
            }
            made.insert(
                tile,
                if known {
                    Some(Chunk::new(origin, words))
                } else {
                    None
                },
            );
        }
        made[&tile].clone()
    }

    /// Whether an open cell has a floor in one of the pockets kept.
    fn kept(&self, cell: Cell, keep: &HashSet<i64>) -> bool {
        let side = self.side;
        let (bx, bz) = (py::floordiv(cell.0, side), py::floordiv(cell.1, side));
        if keep.contains(
            &(self.labels[&(bx, bz)][((cell.1 - bz * side) * side + cell.0 - bx * side) as usize]
                as i64),
        ) {
            return true;
        }
        self.more
            .get(&cell)
            .is_some_and(|pockets| pockets.iter().any(|pocket| keep.contains(pocket)))
    }

    /// The open floors of the cell, lowest first, each with its pocket.
    fn levels(&self, cell: Cell) -> Vec<(Level, i64)> {
        let side = self.side;
        let block = (py::floordiv(cell.0, side), py::floordiv(cell.1, side));
        let Some(opened) = self.open.get(&block) else {
            return Vec::new();
        };
        let at = ((cell.1 - block.1 * side) * side + cell.0 - block.0 * side) as usize;
        if opened[at] == 0 {
            return Vec::new();
        }
        let first = match self.floors.low.get(&block) {
            Some(low) => (low[at] as i64, self.floors.high[&block][at] as i64),
            None => (0, 0),
        };
        let mut found = vec![(first, self.labels[&block][at] as i64)];
        if let Some(more) = self.floors.more.get(&cell)
            && !more.is_empty()
        {
            let pockets = &self.more[&cell];
            assert_eq!(
                more.len(),
                pockets.len(),
                "zip() argument 2 is not as long as argument 1"
            );
            found.extend(more.iter().copied().zip(pockets.iter().copied()));
        }
        found
    }
}

/// `Callable[[Point, Point], bool]`: whether a move is on a ride's ground (`Walls.on`). A Python
/// `cell_of` raises on a NaN, so this may too.
pub type Afloat = Arc<dyn Fn(Point, Point) -> Result<bool> + Send + Sync>;

/// An area's wall sides seen from above (`AreaWalls.sides`), each in every bucket within the
/// body's `radius` of it, so a move looks at only those in the buckets it crosses: the
/// player's on foot, or a ride's. With `afloat`, whether a move is on a ride's ground, each with
/// the walls the ride's body keeps off there (`on`): Lapras's off every wall to or from water,
/// and Mudsdale's off all but rough ground's edge across rough ground, and off every wall to or
/// from it, which only a jump over the edge crosses (`AreaWalls.shores`).
pub struct Walls {
    afloat: Vec<(Afloat, Arc<Walls>)>,
    buckets: HashMap<(i64, i64), Vec<usize>>,
    /// Each bucket a move was checked from, with how near a side comes to its middle
    /// (`_room`).
    rooms: Mutex<HashMap<(i64, i64), f64>>,
    sides: Vec<Side>,
    /// How far off a wall, and off another's body, the body walked over these keeps: every
    /// lattice over them is that body's (`lattice.Lattice.search`).
    pub radius: f64,
}

impl Walls {
    /// Python's `radius` defaults to `RADIUS`, and `afloat` to none.
    pub fn new(sides: &[Side], radius: f64) -> Result<Walls> {
        Walls::afloat(sides, radius, Vec::new())
    }

    /// `Walls(sides, radius, afloat)`.
    pub fn afloat(sides: &[Side], radius: f64, afloat: Vec<(Afloat, Arc<Walls>)>) -> Result<Walls> {
        let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (number, &(ax, az, bx, bz, _low, _high)) in sides.iter().enumerate() {
            for gx in py::floor((least(ax, bx) - radius) / BUCKET)?
                ..py::floor((greatest(ax, bx) + radius) / BUCKET)? + 1
            {
                for gz in py::floor((least(az, bz) - radius) / BUCKET)?
                    ..py::floor((greatest(az, bz) + radius) / BUCKET)? + 1
                {
                    buckets.entry((gx, gz)).or_default().push(number);
                }
            }
        }
        Ok(Walls {
            afloat,
            buckets,
            rooms: Mutex::new(HashMap::new()),
            sides: sides.to_vec(),
            radius,
        })
    }

    /// The walls a move from `p` to `q` keeps its body off: Lapras's where either is on
    /// water, which only a jump over the shore takes a walker onto (`AreaWalls.shores`), and
    /// Mudsdale's where both are on rough ground, the first of `afloat` the move is on.
    pub fn on(&self, p: Point, q: Point) -> Result<&Walls> {
        for (on, walls) in &self.afloat {
            if on(p, q)? {
                return Ok(walls);
            }
        }
        Ok(self)
    }

    /// The widest body a move over these keeps off them: a ride's where there is its
    /// ground.
    pub fn widest(&self) -> f64 {
        self.afloat
            .iter()
            .fold(self.radius, |widest, (_on, walls)| {
                greatest(widest, walls.radius)
            })
    }

    /// How near the segment from `p` to `q` comes to a wall standing in the way on `level`, a
    /// floor: one rising above it and starting under `HEADROOM` over it, as the cells' walls
    /// close a floor (`closes`). The body's `radius` where none comes nearer.
    pub fn apart(&self, p: Point, q: Point, level: Level) -> Result<f64> {
        let mut near = self.radius;
        for (ax, az, bx, bz) in self.standing(p, q, level, near)? {
            near = least(near, segments_apart(p, q, (ax, az), (bx, bz)));
        }
        Ok(near)
    }

    /// Whether the segment from `p` to `q` keeps `keep` off every wall standing in the way on
    /// `level` (`apart`). One whose ends lie `keep` or more inside the room of the middle of
    /// `p`'s bucket (`_room`) does, and no side is looked at: with a body slid off the lattice's
    /// rows, more than half the moves P's searches looked at did (sun_kukui_catching_tutorial).
    pub fn clear(&self, p: Point, q: Point, level: Level, keep: f64) -> Result<bool> {
        let (gx, gz) = (py::floor(p.0 / BUCKET)?, py::floor(p.1 / BUCKET)?);
        let held = locked(&self.rooms).get(&(gx, gz)).copied();
        let room = match held {
            Some(room) => room,
            None => {
                let room = self.room(gx, gz)?;
                locked(&self.rooms).insert((gx, gz), room);
                room
            }
        };
        let (cx, cz) = ((gx as f64 + 0.5) * BUCKET, (gz as f64 + 0.5) * BUCKET);
        let off = greatest(hypot(p.0 - cx, p.1 - cz), hypot(q.0 - cx, q.1 - cz));
        if room - off >= keep {
            return Ok(true);
        }
        Ok(self
            .standing(p, q, level, keep)?
            .into_iter()
            .all(|(ax, az, bx, bz)| segments_apart(p, q, (ax, az), (bx, bz)) >= keep))
    }

    /// How near a side comes to the middle of the bucket (gx, gz), at any height, up to
    /// `ROOM` past the body's `radius`: every segment within that, less `keep`, of the middle
    /// keeps `keep` off every wall (`clear`).
    fn room(&self, gx: i64, gz: i64) -> Result<f64> {
        let cap = self.radius + ROOM;
        let middle = ((gx as f64 + 0.5) * BUCKET, (gz as f64 + 0.5) * BUCKET);
        let mut near = cap;
        let span = py::ceil(cap / BUCKET)?;
        for x in gx - span..gx + span + 1 {
            for z in gz - span..gz + span + 1 {
                for &number in self.buckets.get(&(x, z)).into_iter().flatten() {
                    let (ax, az, bx, bz, _low, _high) = self.sides[number];
                    near = least(near, to_segment(middle, (ax, az), (bx, bz)));
                }
            }
        }
        Ok(near)
    }

    /// Where the game puts a body walked to `point` on `level`, a floor: out of each wall
    /// standing in the way that it comes within `radius` of, away from the wall's nearest point,
    /// by as far as it went in and `PUSHED` more, as the game's "push back" does. A body walked
    /// at a slant into a wall goes on along it. None where it is still in one after `PUSHES`
    /// rounds: a gap narrower than the body.
    pub fn push(&self, point: Point, level: Level) -> Result<Option<Point>> {
        let (mut x, mut z) = point;
        for _ in 0..PUSHES {
            let mut pushed = false;
            for (ax, az, bx, bz) in self.standing((x, z), (x, z), level, self.radius)? {
                let (cx, cz) = nearest_on((x, z), (ax, az), (bx, bz));
                let off = hypot(x - cx, z - cz);
                if off >= self.radius {
                    continue;
                }
                if off == 0.0 {
                    return Ok(None);
                }
                let by = (self.radius - off + PUSHED) / off;
                (x, z, pushed) = (x + (x - cx) * by, z + (z - cz) * by, true);
            }
            if !pushed {
                return Ok(Some((x, z)));
            }
        }
        Ok(None)
    }

    /// The sides of walls standing in the way on `level` whose bounds come within `keep` of
    /// the segment's, some twice: a move crosses a bucket's edge now and then.
    fn standing(
        &self,
        p: Point,
        q: Point,
        level: Level,
        keep: f64,
    ) -> Result<Vec<(f64, f64, f64, f64)>> {
        let (west, east) = (least(p.0, q.0) - keep, greatest(p.0, q.0) + keep);
        let (north, south) = (least(p.1, q.1) - keep, greatest(p.1, q.1) + keep);
        let mut out = Vec::new();
        for gx in py::floor(least(p.0, q.0) / BUCKET)?..py::floor(greatest(p.0, q.0) / BUCKET)? + 1
        {
            for gz in
                py::floor(least(p.1, q.1) / BUCKET)?..py::floor(greatest(p.1, q.1) / BUCKET)? + 1
            {
                let Some(numbers) = self.buckets.get(&(gx, gz)) else {
                    continue;
                };
                for &number in numbers {
                    let (ax, az, bx, bz, low, high) = self.sides[number];
                    if closes((low, high), whole_range(level))
                        && greatest(ax, bx) >= west
                        && least(ax, bx) <= east
                        && greatest(az, bz) >= north
                        && least(az, bz) <= south
                    {
                        out.push((ax, az, bx, bz));
                    }
                }
            }
        }
        Ok(out)
    }
}

/// An area's walls from its block table and each block's file (`MAPS`), a block whose file
/// is empty left unknown. A RomError where a block is not one. With `heights` False, a cell's
/// floors are one and every wall near it closes it, as spike 114 read them, which is what
/// spike 120 measures heights against. `lines` are the ledges the area's events draw a line
/// along (`zones.ledge_lines`). Python's `heights` defaults to True and `lines` to none.
pub fn rasterize(
    table: &BlockTable,
    blocks: &IndexMap<Block, Vec<u8>>,
    cell: f64,
    heights: bool,
    lines: &[LedgeLine],
) -> Result<AreaWalls> {
    if cell == 0.0 {
        return Err(Error::new(Kind::ZeroDivisionError, "division by zero"));
    }
    let side = table.size as f64 / cell;
    if side != py::int(side)? as f64 {
        return Err(Error::new(
            Kind::RomError,
            format!(
                "a block of {} is not a whole number of cells of {}",
                table.size,
                py::float_repr(cell)
            ),
        ));
    }
    let mut raster = Raster::new(py::int(side)?, heights);
    let mut meshes: IndexMap<Block, Meshes> = IndexMap::new();
    let mut barriers: Vec<HashSet<Cell>> = Vec::new();
    for (&block, data) in blocks {
        let data = unpacked(data)?;
        if !data.is_empty() {
            meshes.insert(block, block_meshes(&data)?);
            raster.add(block);
        }
    }
    let mut faces: Vec<Triangle> = Vec::new();
    // Python's `dict.fromkeys`: each side once, in the order first seen.
    let mut sides: IndexMap<[u64; 6], Side> = IndexMap::new();
    for (floor, _walls) in meshes.values() {
        for triangle in floor {
            let [a, b, c] = triangle.corners;
            let corners = [
                (a.0 / cell, a.1, a.2 / cell),
                (b.0 / cell, b.1, b.2 / cell),
                (c.0 / cell, c.1, c.2 / cell),
            ];
            raster.floor(corners)?;
            if WATER.contains(&triangle.kind) {
                Raster::water(corners, &mut raster.wet)?;
            } else if ROUGH.contains(&triangle.kind) {
                Raster::water(corners, &mut raster.rough)?;
            }
            let ys = [a.1, b.1, c.1];
            if triangle.normal.1 < SLANT && greatest_of(&ys) - least_of(&ys) >= STEP as f64 {
                faces.push(triangle.clone());
            }
        }
    }
    // Every block's shore and rough ground's edge first: a cell another wall reaches too is
    // neither (`AreaWalls`).
    let mut edges: IndexMap<[u64; 6], Side> = IndexMap::new();
    for rims in [true, false] {
        for (_floor, walls) in meshes.values() {
            for (index, wall) in walls.iter().enumerate() {
                if [SHORE, EDGE].contains(&index) != rims {
                    continue;
                }
                if index == BARRIERS {
                    barriers.extend(boxes(wall, cell)?);
                    continue;
                }
                for triangle in wall {
                    let ys = [
                        triangle.corners[0].1,
                        triangle.corners[1].1,
                        triangle.corners[2].1,
                    ];
                    raster.wall(
                        flat(triangle, cell),
                        triangle.normal,
                        (least_of(&ys), greatest_of(&ys)),
                        rims.then_some(index),
                    )?;
                    for side in sides_of(triangle) {
                        sides.entry(side_key(side)).or_insert(side);
                        if index == EDGE {
                            edges.entry(side_key(side)).or_insert(side);
                        }
                    }
                }
            }
        }
    }
    // The game's own line along a ledge's top is a face with no area that looks the way down:
    // a ledge whose face is wall and no floor has no other (`AreaWalls._ledges`).
    faces.extend(lines.iter().map(|&(one, other, (east, south))| Triangle {
        corners: [one, other, other],
        normal: (east, 0.0, south),
        kind: 0,
    }));
    let (cells, floors) = raster.cells()?;
    AreaWalls::with_faces(
        raster.side,
        cells,
        Some(floors),
        barriers,
        if heights { &faces } else { &[] },
        cell,
        sides.into_values().collect(),
        Ridden {
            shore: raster.shore.difference(&raster.walled).copied().collect(),
            edge: raster.edge.difference(&raster.walled).copied().collect(),
            wet: raster.wet,
            rough: raster.rough,
            edges: edges.into_values().collect(),
        },
    )
}

/// A wall triangle's sides seen from above, each with the heights it spans: a side seen end
/// on, shorter than `POINT`, is none. Two triangles of a wall share a side, and an upright
/// wall's triangles are lines seen from above, each side twice.
pub fn sides_of(triangle: &Triangle) -> Vec<Side> {
    let ys = [
        triangle.corners[0].1,
        triangle.corners[1].1,
        triangle.corners[2].1,
    ];
    let (low, high) = (least_of(&ys), greatest_of(&ys));
    let flat: Vec<(f64, f64)> = triangle.corners.iter().map(|&(x, _y, z)| (x, z)).collect();
    let mut out = Vec::new();
    for ((ax, az), (bx, bz)) in [(flat[0], flat[1]), (flat[1], flat[2]), (flat[2], flat[0])] {
        if py::hypot(bx - ax, bz - az) >= POINT {
            // Python's `(ax, az) <= (bx, bz)`, a tuple's order.
            let first = if ax != bx { ax <= bx } else { az <= bz };
            out.push(if first {
                (ax, az, bx, bz, low, high)
            } else {
                (bx, bz, ax, az, low, high)
            });
        }
    }
    out
}

/// A side as a key of Python's dict, where 0.0 and -0.0 are one key.
fn side_key(side: Side) -> [u64; 6] {
    let bits = |value: f64| if value == 0.0 { 0 } else { value.to_bits() };
    let (a, b, c, d, e, f) = side;
    [bits(a), bits(b), bits(c), bits(d), bits(e), bits(f)]
}

/// The cells of each box a mesh's triangles make: triangles whose bounds touch are one box,
/// and a cell is in it where its centre lies within the box's bounds.
fn boxes(triangles: &[Triangle], cell: f64) -> Result<Vec<HashSet<Cell>>> {
    let mut bounds: Vec<[f64; 4]> = Vec::new();
    for triangle in triangles {
        let xs = triangle.corners.map(|(x, _y, _z)| x / cell);
        let zs = triangle.corners.map(|(_x, _y, z)| z / cell);
        let mut new = [
            least_of(&xs),
            greatest_of(&xs),
            least_of(&zs),
            greatest_of(&zs),
        ];
        let touching: Vec<usize> = bounds
            .iter()
            .enumerate()
            .filter(|(_at, r#box)| {
                new[0] <= r#box[1] + TOUCH
                    && new[1] >= r#box[0] - TOUCH
                    && new[2] <= r#box[3] + TOUCH
                    && new[3] >= r#box[2] - TOUCH
            })
            .map(|(at, _box)| at)
            .collect();
        for &at in &touching {
            let r#box = bounds[at];
            new = [
                least(new[0], r#box[0]),
                greatest(new[1], r#box[1]),
                least(new[2], r#box[2]),
                greatest(new[3], r#box[3]),
            ];
        }
        // Removed from the last, so the places of those before it hold.
        for &at in touching.iter().rev() {
            bounds.remove(at);
        }
        bounds.push(new);
    }
    let mut out: Vec<HashSet<Cell>> = Vec::new();
    for [west, east, north, south] in bounds {
        let mut cells: HashSet<Cell> = HashSet::new();
        for x in py::floor(west)?..py::ceil(east)? {
            for z in py::floor(north)?..py::ceil(south)? {
                if west <= x as f64 + 0.5
                    && x as f64 + 0.5 <= east
                    && north <= z as f64 + 0.5
                    && z as f64 + 0.5 <= south
                {
                    cells.insert((x, z));
                }
            }
        }
        out.push(cells);
    }
    Ok(out)
}

/// Files of one archive of the ROM, by their numbers, in the order asked.
///
/// It is read on the thread of `SunWalls.prefetch` as well as the caller's, so it is shared as
/// the thread needs it to be.
pub type Read = Arc<dyn Fn(&str, &[i64]) -> Result<Vec<Vec<u8>>> + Send + Sync>;

/// Every area's walls, each read from the ROM the first time it is asked for.
pub struct SunWalls {
    shared: Arc<Shared>,
}

/// What `SunWalls` and the thread of its `prefetch` hold between them.
struct Shared {
    read: Read,
    cell: f64,
    /// The last `keep` areas asked for, read once each.
    ///
    /// Held while an area is looked up or read: `prefetch` reads on a thread of its own, and a
    /// P pressed meanwhile waits for it rather than reading the area a second time.
    area: Mutex<Lru<(i64, Variants), Option<Arc<AreaWalls>>>>,
    /// Why an area has no walls, for each that failed to read.
    errors: Mutex<IndexMap<i64, String>>,
}

impl SunWalls {
    /// `SunWalls(read, cell)`: `keep` areas kept is `KEEP`; `with_keep` says another.
    pub fn new(read: Read, cell: f64) -> SunWalls {
        SunWalls::with_keep(read, cell, KEEP)
    }

    pub fn with_keep(read: Read, cell: f64, keep: i64) -> SunWalls {
        SunWalls {
            shared: Arc::new(Shared {
                read,
                cell,
                area: Mutex::new(Lru::new(keep)),
                errors: Mutex::new(IndexMap::new()),
            }),
        }
    }

    /// Why an area has no walls, for each that failed to read. A copy: the thread of `prefetch`
    /// may add to it meanwhile.
    pub fn errors(&self) -> IndexMap<i64, String> {
        locked(&self.shared.errors).clone()
    }

    /// Walls read from this ROM, opened again by its path each time an area is first asked
    /// for. The two archives' file tables are read now: a RomError where either is not a
    /// GARC. `EVENTS` reads the event archive of the ROM's version (`zones.events`).
    pub fn from_rom(image: &Rom, cell: f64) -> Result<SunWalls> {
        let path = image.path.clone();
        // Python's `archives` and `tables`, one by the other's key: the archive read, and its files.
        type Table = (&'static str, (i64, Vec<(i64, i64)>));
        let mut tables: IndexMap<&str, Table> = IndexMap::new();
        for (archive, real) in [(EVENTS, events(image)), (MAPS, MAPS)] {
            tables.insert(archive, (real, garc_spans(image, real)?));
        }

        let read = move |archive: &str, files: &[i64]| -> Result<Vec<Vec<u8>>> {
            let Some((real, (data, spans))) = tables.get(archive) else {
                return Err(Error::key(py::repr(archive)));
            };
            if files
                .iter()
                .any(|&file| !(0 <= file && file < spans.len() as i64))
            {
                return Err(Error::new(
                    Kind::RomError,
                    format!(
                        "{real} has {} files, not {}",
                        spans.len(),
                        files.iter().max().expect("a file out of range") + 1
                    ),
                ));
            }
            let again = Rom::new(&path)?;
            files
                .iter()
                .map(|&file| {
                    let (start, end) = spans[file as usize];
                    again.read_part(real, data + start, end - start)
                })
                .collect()
        };

        Ok(SunWalls::new(Arc::new(read), cell))
    }

    /// Read the area's walls on a thread of its own, so the first P in it does not wait for
    /// them: Route 1's took 0.8 s, and its first P 2 s (sun_4.ctm, 2026-09-26).
    pub fn prefetch(&self, area: i64) {
        let shared = Arc::clone(&self.shared);
        // A daemon thread: its handle is dropped, not joined. Python prints a traceback to
        // stderr where the thread's call raises; nothing reads this thread's result here.
        std::thread::spawn(move || {
            let _ = shared.area(area, None);
        });
    }

    /// `area(area)`: every block in its first variant.
    pub fn area(&self, area: i64) -> Result<Option<Arc<AreaWalls>>> {
        self.area_with(area, None)
    }

    /// The area's walls with its blocks in these variants, each block not given in its
    /// first, or None where they cannot be read (`errors` says why).
    pub fn area_with(
        &self,
        area: i64,
        variants: Option<&IndexMap<Block, i64>>,
    ) -> Result<Option<Arc<AreaWalls>>> {
        self.shared.area(area, variants)
    }
}

/// The blocks in a variant other than 0, sorted: what an area's walls are kept by beside it.
type Variants = Vec<(Block, i64)>;

impl Shared {
    fn area(
        &self,
        area: i64,
        variants: Option<&IndexMap<Block, i64>>,
    ) -> Result<Option<Arc<AreaWalls>>> {
        let mut kept: Variants = variants
            .into_iter()
            .flatten()
            .filter(|&(_block, &number)| number != 0)
            .map(|(&block, &number)| (block, number))
            .collect();
        kept.sort();
        let key = (area, kept);
        let mut held = locked(&self.area);
        if let Some(walls) = held.get(&key) {
            return Ok(walls.clone());
        }
        let walls = self.load_or_none(area, &key.1)?;
        held.insert(key, walls.clone());
        Ok(walls)
    }

    fn load_or_none(&self, area: i64, variants: &Variants) -> Result<Option<Arc<AreaWalls>>> {
        match self.load(area, &variants.iter().copied().collect()) {
            Ok(walls) => Ok(Some(Arc::new(walls))),
            Err(error)
                if error.is(Kind::RomError)
                    || error.is(Kind::OsError)
                    || error.is(Kind::StructError)
                    || error.is(Kind::IndexError)
                    || error.is(Kind::ValueError) =>
            {
                locked(&self.errors).insert(area, error.to_string());
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    fn load(&self, area: i64, variants: &IndexMap<Block, i64>) -> Result<AreaWalls> {
        let mut read = (self.read)(
            EVENTS,
            &[area * AREA_FILES, area * AREA_FILES + BLOCK_TABLE],
        )?;
        if read.len() != 2 {
            return Err(Error::value(if read.len() < 2 {
                format!(
                    "not enough values to unpack (expected 2, got {})",
                    read.len()
                )
            } else {
                format!("too many values to unpack (expected 2, got {})", read.len())
            }));
        }
        let packed = read.remove(1);
        let events = read.remove(0);
        let table = block_table(&unpacked(&packed)?)?;
        let chosen = table.files_in(variants);
        let mut files: Vec<i64> = chosen.values().copied().collect();
        files.sort();
        files.dedup();
        let read = (self.read)(MAPS, &files)?;
        if read.len() != files.len() {
            return Err(Error::value(format!(
                "zip() argument 2 is {} than argument 1",
                if read.len() > files.len() {
                    "longer"
                } else {
                    "shorter"
                }
            )));
        }
        let data: IndexMap<i64, Vec<u8>> = files.into_iter().zip(read).collect();
        let blocks: IndexMap<Block, Vec<u8>> = chosen
            .iter()
            .map(|(&block, file)| (block, data[file].clone()))
            .collect();
        let lines = ledge_lines(&unpacked(&events)?)?;
        rasterize(&table, &blocks, self.cell, true, &lines)
    }
}

/// An area's cells as they are marked, a block at a time, in cells: the floors under each of
/// a cell's nine points, and how high the walls near its centre reach.
struct Raster {
    side: i64,
    heights: bool,
    /// Each block's cells' nine points, a cell after another: the first floor's height found
    /// under each, NaN where none is. An array of 32-bit floats in the Python, and a height is
    /// rounded to one as it is stored.
    points: IndexMap<Block, Vec<f32>>,
    /// The other floors found under a point, by its block and its place in `points`.
    more: IndexMap<(Block, i64), Vec<f64>>,
    /// Each block's cells a wall closes, by their place in the block: the lowest and highest
    /// of those walls, overlapping ones as one.
    walls: IndexMap<Block, IndexMap<i64, Vec<(f64, f64)>>>,
    /// The cells whose centre lies over water (`WATER`), each with the water's height there,
    /// the highest where two lie over it.
    wet: IndexMap<Cell, f64>,
    /// The cells the shore's walls reach (`SHORE`).
    shore: HashSet<Cell>,
    /// The cells whose centre lies over rough ground (`ROUGH`), each with its height.
    rough: IndexMap<Cell, f64>,
    /// The cells rough ground's edge reaches (`EDGE`).
    edge: HashSet<Cell>,
    /// Those of `shore` or `edge` another wall reaches as well, marked after them.
    walled: HashSet<Cell>,
}

impl Raster {
    fn new(side: i64, heights: bool) -> Raster {
        Raster {
            side,
            heights,
            points: IndexMap::new(),
            more: IndexMap::new(),
            walls: IndexMap::new(),
            wet: IndexMap::new(),
            shore: HashSet::new(),
            rough: IndexMap::new(),
            edge: HashSet::new(),
            walled: HashSet::new(),
        }
    }

    fn add(&mut self, block: Block) {
        self.points.insert(
            block,
            vec![f32::NAN; (self.side * self.side * POINTS) as usize],
        );
        self.walls.insert(block, IndexMap::new());
    }

    /// The triangle's height under each of the points it covers: x and z in cells, y in
    /// world units.
    fn floor(&mut self, corners: [(f64, f64, f64); 3]) -> Result<()> {
        let [(ax, ay, az), (bx, by, bz), (cx, cy, cz)] = corners;
        let area = (bx - ax) * (cz - az) - (bz - az) * (cx - ax);
        if area == 0.0 {
            return Ok(());
        }
        // Its plane: y = ay + east * (x - ax) + south * (z - az).
        let east = ((by - ay) * (cz - az) - (bz - az) * (cy - ay)) / area;
        let south = ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)) / area;
        let flat = [(ax, az), (bx, bz), (cx, cz)];
        let (low, high) = (least_of(&[az, bz, cz]), greatest_of(&[az, bz, cz]));
        let (side, count) = (self.side, SAMPLES.len() as i64);
        for (down, &dz) in SAMPLES.iter().enumerate() {
            let down = down as i64;
            let (first, stop) = (py::ceil(low - dz)?, py::floor(high - dz)? + 1);
            for row in first..stop {
                let Some(across) = across(&flat, row as f64 + dz) else {
                    continue;
                };
                let (block_z, z) = (py::floordiv(row, side), py::modulo(row, side));
                let level = ay + south * ((row as f64 + dz) - az);
                for (along, &dx) in SAMPLES.iter().enumerate() {
                    let along = along as i64;
                    let (mut column, last) = (py::ceil(across.0 - dx)?, py::floor(across.1 - dx)?);
                    // A block's stretch of the run at a time, the point stepping a cell east.
                    while column <= last {
                        let (block_x, x) = (py::floordiv(column, side), py::modulo(column, side));
                        let end = last.min((block_x + 1) * side - 1);
                        if let Some(points) = self.points.get_mut(&(block_x, block_z)) {
                            let mut at = (z * side + x) * POINTS + down * count + along;
                            let mut y = level + east * ((column as f64 + dx) - ax);
                            for _ in 0..end - column + 1 {
                                let found = points[at as usize] as f64;
                                if found.is_nan() {
                                    points[at as usize] = y as f32;
                                } else if (found - y).abs() > SAME {
                                    self.more
                                        .entry(((block_x, block_z), at))
                                        .or_default()
                                        .push(y);
                                }
                                at += POINTS;
                                y += east;
                            }
                        }
                        column = end + 1;
                    }
                }
            }
        }
        Ok(())
    }

    /// A wall from `span`'s low to its high on every cell whose centre is nearer the
    /// triangle, seen from above, than `REACH`; noted in `shore` where it is the shore's and
    /// in `edge` where it is rough ground's edge, `rim` the mesh it is of.
    fn wall(
        &mut self,
        corners: [(f64, f64); 3],
        normal: (f64, f64, f64),
        span: (f64, f64),
        rim: Option<usize>,
    ) -> Result<()> {
        let xs = [corners[0].0, corners[1].0, corners[2].0];
        let zs = [corners[0].1, corners[1].1, corners[2].1];
        for row in py::floor(least_of(&zs) - REACH)?..py::floor(greatest_of(&zs) + REACH)? + 1 {
            for column in
                py::floor(least_of(&xs) - REACH)?..py::floor(greatest_of(&xs) + REACH)? + 1
            {
                let centre = (column as f64 + 0.5, row as f64 + 0.5);
                let distance = distance(centre, &corners);
                // A wall on the line between two cells is exactly `REACH` from both centres, as
                // the bed's side in the bedroom is, and must still close one of them or a way
                // steps through it: the one behind it, away from the way it faces.
                let behind = ((centre.0 - corners[0].0) * normal.0
                    + (centre.1 - corners[0].1) * normal.2)
                    <= 0.0;
                if distance < REACH || (behind && distance < REACH + EXACT) {
                    self.wall_(row, column, span);
                    let cell = (column, row);
                    if rim == Some(SHORE) {
                        self.shore.insert(cell);
                    } else if rim == Some(EDGE) {
                        self.edge.insert(cell);
                    } else if self.shore.contains(&cell) || self.edge.contains(&cell) {
                        self.walled.insert(cell);
                    }
                }
            }
        }
        Ok(())
    }

    /// The triangle's height at each cell's centre it covers, `into` water's (`wet`) or
    /// rough ground's (`rough`): x and z in cells, y in world units.
    fn water(corners: [(f64, f64, f64); 3], into: &mut IndexMap<Cell, f64>) -> Result<()> {
        let [(ax, ay, az), (bx, by, bz), (cx, cy, cz)] = corners;
        let area = (bx - ax) * (cz - az) - (bz - az) * (cx - ax);
        if area == 0.0 {
            return Ok(());
        }
        let east = ((by - ay) * (cz - az) - (bz - az) * (cy - ay)) / area;
        let south = ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)) / area;
        let flat = [(ax, az), (bx, bz), (cx, cz)];
        let (low, high) = (least_of(&[az, bz, cz]), greatest_of(&[az, bz, cz]));
        for row in py::ceil(low - 0.5)?..py::floor(high - 0.5)? + 1 {
            let Some(across) = across(&flat, row as f64 + 0.5) else {
                continue;
            };
            for column in py::ceil(across.0 - 0.5)?..py::floor(across.1 - 0.5)? + 1 {
                let y = ay + east * (column as f64 + 0.5 - ax) + south * (row as f64 + 0.5 - az);
                let held = into.get(&(column, row)).copied();
                if y > held.unwrap_or(f64::NEG_INFINITY) {
                    into.insert((column, row), y);
                }
            }
        }
        Ok(())
    }

    /// Each block's cells, 1 where some floor of it is open, and the open floors.
    fn cells(&self) -> Result<(IndexMap<Block, Vec<u8>>, Floors)> {
        let side = self.side;
        let mut crowded: IndexMap<Block, HashSet<i64>> = IndexMap::new();
        for &(block, at) in self.more.keys() {
            crowded.entry(block).or_default().insert(at / POINTS);
        }
        let mut cells: IndexMap<Block, Vec<u8>> = IndexMap::new();
        let mut low: IndexMap<Block, Vec<i16>> = IndexMap::new();
        let mut high: IndexMap<Block, Vec<i16>> = IndexMap::new();
        let mut more: IndexMap<Cell, Vec<Level>> = IndexMap::new();
        let mut walled: IndexMap<Cell, Vec<Level>> = IndexMap::new();
        let nothing: HashSet<i64> = HashSet::new();
        for (&block, points) in &self.points {
            let mut opened = vec![0u8; (side * side) as usize];
            let mut lows = vec![0i16; (side * side) as usize];
            let mut highs = vec![0i16; (side * side) as usize];
            let walls = &self.walls[&block];
            let full = crowded.get(&block).unwrap_or(&nothing);
            for index in 0..side * side {
                let start = index * POINTS;
                let ys: Vec<f64> = if full.contains(&index) {
                    self.uncovered(block, points, start)
                } else {
                    points[start as usize..(start + POINTS) as usize]
                        .iter()
                        .filter(|y| !y.is_nan())
                        .map(|&y| y as f64)
                        .collect()
                };
                if ys.is_empty() {
                    continue;
                }
                let (bottom, top) = (least_of(&ys), greatest_of(&ys));
                let mut levels: Vec<(f64, f64)> = if !self.heights || top - bottom <= STEP as f64 {
                    vec![(bottom, top)]
                } else {
                    bands(&ys)
                };
                if let Some(spans) = walls.get(&index)
                    && !spans.is_empty()
                {
                    let every = levels.clone();
                    levels.retain(|&level| {
                        self.heights && !spans.iter().any(|&span| closes(span, level))
                    });
                    if levels.len() < every.len() {
                        let cell = (block.0 * side + index % side, block.1 * side + index / side);
                        let mut whole_of: Vec<Level> = Vec::new();
                        for &level in &every {
                            whole_of.push(whole(level)?);
                        }
                        walled.insert(cell, whole_of);
                    }
                }
                if levels.is_empty() {
                    continue;
                }
                opened[index as usize] = 1;
                let (bottom, top) = whole(levels[0])?;
                lows[index as usize] = bottom as i16;
                highs[index as usize] = top as i16;
                if levels.len() > 1 {
                    let cell = (block.0 * side + index % side, block.1 * side + index / side);
                    let mut rest: Vec<Level> = Vec::new();
                    for &level in &levels[1..] {
                        rest.push(whole(level)?);
                    }
                    more.insert(cell, rest);
                }
            }
            cells.insert(block, opened);
            low.insert(block, lows);
            high.insert(block, highs);
        }
        Ok((
            cells,
            Floors {
                low,
                high,
                more,
                walled,
            },
        ))
    }

    /// The heights of the floors under a cell's points that are not covered by another less
    /// than `HEADROOM` above: the ground under a porch's deck is not stood on.
    fn uncovered(&self, block: Block, points: &[f32], start: i64) -> Vec<f64> {
        let mut ys: Vec<f64> = Vec::new();
        for at in start..start + POINTS {
            if points[at as usize].is_nan() {
                continue;
            }
            let mut found = vec![points[at as usize] as f64];
            if let Some(more) = self.more.get(&(block, at)) {
                found.extend(more);
            }
            let found = sorted(&found);
            if !self.heights {
                ys.extend(found);
                continue;
            }
            let floors = bands(&found);
            for pair in floors.windows(2) {
                let (below, above) = (pair[0], pair[1]);
                if above.0 - below.1 >= HEADROOM as f64 {
                    ys.push(below.0);
                    ys.push(below.1);
                }
            }
            let last = floors[floors.len() - 1];
            ys.push(last.0);
            ys.push(last.1);
        }
        ys
    }

    /// `_wall`: a wall's span marked on one cell. Named for what it marks, since `wall` is the
    /// triangle's.
    fn wall_(&mut self, row: i64, column: i64, span: (f64, f64)) {
        let side = self.side;
        let (block_x, x) = (py::floordiv(column, side), py::modulo(column, side));
        let (block_z, z) = (py::floordiv(row, side), py::modulo(row, side));
        let Some(walls) = self.walls.get_mut(&(block_x, block_z)) else {
            return;
        };
        let spans = walls.entry(z * side + x).or_default();
        let (mut low, mut high) = span;
        // Two walls that overlap close a floor where either would, so they are kept as one:
        // outdoors every wall near a cell runs from y -1,600 to 1,700.
        let overlapping: Vec<(f64, f64)> = spans
            .iter()
            .copied()
            .filter(|other| other.0 <= high && low <= other.1)
            .collect();
        for other in overlapping {
            if let Some(at) = spans.iter().position(|held| *held == other) {
                spans.remove(at);
            }
            low = least(low, other.0);
            high = greatest(high, other.1);
        }
        spans.push((low, high));
    }
}

/// Heights as floors: those less than `STEP` apart one floor, lowest first.
fn bands(ys: &[f64]) -> Vec<(f64, f64)> {
    let ordered = sorted(ys);
    let mut bands = vec![(ordered[0], ordered[0])];
    for &y in &ordered[1..] {
        let last = bands.len() - 1;
        if y - bands[last].1 <= STEP as f64 {
            bands[last] = (bands[last].0, y);
        } else {
            bands.push((y, y));
        }
    }
    bands
}

/// Whether a wall from `span`'s low to its high stands in the way of a player on the floor:
/// it rises above the floor, and starts below `HEADROOM` over it.
fn closes(span: (f64, f64), level: (f64, f64)) -> bool {
    span.1 > level.0 && span.0 < level.1 + HEADROOM as f64
}

/// A floor in whole world units, within what an array of shorts holds.
fn whole(level: (f64, f64)) -> Result<Level> {
    let limit = 0x7FFF;
    Ok((
        (-limit).max(limit.min(py::floor(level.0)?)),
        (-limit).max(limit.min(py::ceil(level.1)?)),
    ))
}

/// A floor's two heights as the floats `apart` compares.
pub fn whole_range(level: Level) -> (f64, f64) {
    (level.0 as f64, level.1 as f64)
}

/// How far apart two ranges of heights are, two floors or a floor and a height (h, h), 0
/// where they overlap.
pub fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    greatest(greatest(0.0, a.0 - b.1), b.0 - a.1)
}

/// Of `floors`, the first of those nearest `to`, a floor or a height (h, h); the last, the
/// highest, where `to` is None; None where there are none. Python's is of any floors; every
/// caller's are `Level`s.
pub fn nearest(floors: &[Level], to: Option<(f64, f64)>) -> Option<Level> {
    if floors.is_empty() {
        return None;
    }
    let Some(to) = to else {
        return Some(floors[floors.len() - 1]);
    };
    let mut best = floors[0];
    for &floor in &floors[1..] {
        if apart(whole_range(floor), to) < apart(whole_range(best), to) {
            best = floor;
        }
    }
    Some(best)
}

/// Of floors each with something, the one nearest `height`, or the highest. Python's `_nearest`,
/// beside `nearest`.
fn nearest_with<T: Copy>(levels: &[(Level, T)], height: Option<f64>) -> (Level, T) {
    let Some(height) = height else {
        return levels[levels.len() - 1];
    };
    let key = |found: &(Level, T)| apart(whole_range(found.0), (height, height));
    let mut best = levels[0];
    for found in &levels[1..] {
        if key(found) < key(&best) {
            best = *found;
        }
    }
    best
}

/// Each open floor numbered by the pocket it is in, from 1: a pocket is every open floor
/// joined to another of a cell beside it, across blocks too, where the two come within `STEP`.
/// The first floor of each block's cells is numbered in an array a block, 0 for a cell that is
/// not open; the rest by cell. And the **seams**: every two cells side by side, west or north
/// first, some floor of which does not join some floor of the other.
fn label(
    cells: &IndexMap<Block, Vec<u8>>,
    floors: &Floors,
    side: i64,
) -> (
    IndexMap<Block, Vec<i32>>,
    IndexMap<Cell, Vec<i64>>,
    Vec<(Cell, Cell)>,
    Vec<(Cell, Cell)>,
) {
    let mut labels: IndexMap<Block, Vec<i32>> = cells
        .keys()
        .map(|&block| (block, vec![0; (side * side) as usize]))
        .collect();
    let (extra, lows, highs) = (&floors.more, &floors.low, &floors.high);
    let mut more: IndexMap<Cell, Vec<i64>> = extra
        .iter()
        .map(|(&cell, levels)| (cell, vec![0; levels.len()]))
        .collect();
    let mut seams: HashSet<(Cell, Cell)> = HashSet::new();
    let mut corners: HashSet<(Cell, Cell)> = HashSet::new();
    let mut blocks: Vec<(&Block, &Vec<u8>)> = cells.iter().collect();
    blocks.sort_by_key(|(block, _)| **block);
    let mut seeds: Vec<(i64, i64, i64)> = Vec::new();
    for (&(bx, bz), block) in blocks {
        for (index, &value) in block.iter().enumerate() {
            if value != 0 {
                let index = index as i64;
                seeds.push((bx * side + index % side, bz * side + index / side, 0));
            }
        }
    }
    let mut extras: Vec<(&Cell, &Vec<Level>)> = extra.iter().collect();
    extras.sort_by_key(|(cell, _)| **cell);
    for (&(x, z), found) in extras {
        for floor in 1..=found.len() as i64 {
            seeds.push((x, z, floor));
        }
    }
    let mut pocket: i64 = 0;
    // Route 1 has 115,000 open cells and 600 with a second floor, so a neighbour's first floor is
    // read straight from its block's arrays rather than through a call: with the raster's loops
    // done likewise, reading Route 1 went from 2.4 s to 1.3 s (spike 120).
    for (x, z, floor) in seeds {
        if floor != 0 {
            let numbers = more.get_mut(&(x, z)).expect("a cell with more floors");
            if numbers[(floor - 1) as usize] != 0 {
                continue;
            }
            numbers[(floor - 1) as usize] = pocket + 1;
        } else {
            let (bx, bz) = (py::floordiv(x, side), py::floordiv(z, side));
            let mine = labels.get_mut(&(bx, bz)).expect("a block of the area");
            let at = ((z - bz * side) * side + x - bx * side) as usize;
            if mine[at] != 0 {
                continue;
            }
            mine[at] = (pocket + 1) as i32;
        }
        pocket += 1;
        let mut queue: Vec<(i64, i64, i64)> = vec![(x, z, floor)];
        while let Some((cx, cz, cf)) = queue.pop() {
            let (bottom, top) = if cf != 0 {
                extra[&(cx, cz)][(cf - 1) as usize]
            } else {
                let (bx, bz) = (py::floordiv(cx, side), py::floordiv(cz, side));
                let at = ((cz - bz * side) * side + cx - bx * side) as usize;
                match lows.get(&(bx, bz)) {
                    Some(found) => (found[at] as i64, highs[&(bx, bz)][at] as i64),
                    None => (0, 0),
                }
            };
            let mut shut = 0;
            for (bit, sx, sz) in [
                (1, cx + 1, cz),
                (2, cx - 1, cz),
                (4, cx, cz + 1),
                (0, cx, cz - 1),
            ] {
                let (bx, bz) = (py::floordiv(sx, side), py::floordiv(sz, side));
                let block = cells.get(&(bx, bz));
                let at = ((sz - bz * side) * side + sx - bx * side) as usize;
                let Some(block) = block else {
                    shut |= bit;
                    continue;
                };
                if block[at] == 0 {
                    shut |= bit;
                    continue;
                }
                let there = match lows.get(&(bx, bz)) {
                    Some(found) => (found[at] as i64, highs[&(bx, bz)][at] as i64),
                    None => (0, 0),
                };
                let others: &[Level] = extra.get(&(sx, sz)).map_or(&[], Vec::as_slice);
                for (index, &(low, high)) in std::iter::once(&there).chain(others).enumerate() {
                    if low - top > STEP || bottom - high > STEP {
                        seams.insert(if (cz, cx) < (sz, sx) {
                            ((cx, cz), (sx, sz))
                        } else {
                            ((sx, sz), (cx, cz))
                        });
                    } else if index != 0 {
                        let numbers = more.get_mut(&(sx, sz)).expect("a cell with more floors");
                        if numbers[index - 1] == 0 {
                            numbers[index - 1] = pocket;
                            queue.push((sx, sz, index as i64));
                        }
                    } else if labels[&(bx, bz)][at] == 0 {
                        labels.get_mut(&(bx, bz)).expect("a block of the area")[at] = pocket as i32;
                        queue.push((sx, sz, 0));
                    }
                }
            }
            if shut & 4 != 0 {
                if shut & 1 != 0 {
                    corners.insert(((cx, cz), (cx + 1, cz + 1)));
                }
                if shut & 2 != 0 {
                    corners.insert(((cx, cz), (cx - 1, cz + 1)));
                }
            }
        }
    }
    let mut seams: Vec<(Cell, Cell)> = seams.into_iter().collect();
    seams.sort();
    let mut corners: Vec<(Cell, Cell)> = corners.into_iter().collect();
    corners.sort();
    (labels, more, seams, corners)
}

/// The triangle seen from above, in cells.
fn flat(triangle: &Triangle, cell: f64) -> [(f64, f64); 3] {
    let [a, b, c] = triangle.corners;
    [
        (a.0 / cell, a.2 / cell),
        (b.0 / cell, b.2 / cell),
        (c.0 / cell, c.2 / cell),
    ]
}

/// Where the line at `z` crosses the triangle, west end and east end, or None.
fn across(corners: &[(f64, f64); 3], z: f64) -> Option<(f64, f64)> {
    let mut xs: Vec<f64> = Vec::new();
    for ((ax, az), (bx, bz)) in [
        (corners[0], corners[1]),
        (corners[1], corners[2]),
        (corners[2], corners[0]),
    ] {
        if az == bz {
            if az == z {
                xs.push(ax);
                xs.push(bx);
            }
        } else if least(az, bz) <= z && z <= greatest(az, bz) {
            xs.push(ax + (z - az) * (bx - ax) / (bz - az));
        }
    }
    if xs.is_empty() {
        None
    } else {
        Some((least_of(&xs), greatest_of(&xs)))
    }
}

/// How far the point is from the triangle, zero inside it.
fn distance(point: (f64, f64), corners: &[(f64, f64); 3]) -> f64 {
    let [a, b, c] = *corners;
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    // An upright wall is a triangle with no area from above: "inside" it would then be anywhere
    // on the line it stands on, however far along, so only its edges are measured.
    if area.abs() > 1e-9 {
        let sides = [(a, b), (b, c), (c, a)]
            .map(|(p, q)| (q.0 - p.0) * (point.1 - p.1) - (q.1 - p.1) * (point.0 - p.0));
        if sides.iter().all(|&side| side >= 0.0) || sides.iter().all(|&side| side <= 0.0) {
            return 0.0;
        }
    }
    least(
        least(to_segment(point, a, b), to_segment(point, b, c)),
        to_segment(point, c, a),
    )
}

/// How far `point` is from the segment `a` to `b`.
pub fn to_segment(point: Point, a: Point, b: Point) -> f64 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dz * dz;
    let t = if length == 0.0 {
        0.0
    } else {
        greatest(
            0.0,
            least(1.0, ((point.0 - a.0) * dx + (point.1 - a.1) * dz) / length),
        )
    };
    hypot(point.0 - a.0 - t * dx, point.1 - a.1 - t * dz)
}

/// The point of the segment `a` to `b` nearest `point`.
pub fn nearest_on(point: Point, a: Point, b: Point) -> Point {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dz * dz;
    let t = if length == 0.0 {
        0.0
    } else {
        greatest(
            0.0,
            least(1.0, ((point.0 - a.0) * dx + (point.1 - a.1) * dz) / length),
        )
    };
    (a.0 + t * dx, a.1 + t * dz)
}

/// How near the segments `a` to `b` and `c` to `d` come: 0 where they cross.
pub fn segments_apart(a: Point, b: Point, c: Point, d: Point) -> f64 {
    let side = |p: Point, q: Point, r: Point| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    if side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0 {
        return 0.0;
    }
    least(
        least(
            least(to_segment(c, a, b), to_segment(d, a, b)),
            to_segment(a, c, d),
        ),
        to_segment(b, c, d),
    )
}
