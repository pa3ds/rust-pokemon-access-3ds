//! Landforms: each kind of special ground in P's way, one thing on `Game` (GLOSSARY: Landform).
//!
//! A landform says what it works out once a map from plain data, the ROM's chunks and the zone it
//! is in (`found`), what of it is listed (`listed`), and what it gives the ground the search walks:
//! its traversal or its rules (`laid`). One that changes as the player walks, as Fortree Gym's
//! doors turn, reads it through a **watch** of its own, an object a sweep finds (`watch`): the
//! field reader builds each once, sweeps for its classes and hands it back (`Here.watch`), as a
//! landform is one instance shared by every reader and keeps nothing. Gen 6's own, which every
//! game's chunks can hold, are `GEN6`; a game's `Game.landforms` starts from them and adds its own,
//! as X's climbing walls. The field reader works each out once a map and keeps it
//! (`FieldReader._found`); it names one only where more than the ground reads it: who rides and
//! what they smash, the boulders' holes, and the belts' switch.
//!
//! Bound by:
//! - ADR-0006: a landform names no game's kinds; a game's own data is given to it on its `Game`.

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::u16;
use crate::core::memory::Memory;
use crate::core::pathfind::{self, Cell};
use crate::games::common::field::boulder::{Boulder, Boulders};
use crate::games::common::field::chunk::HOLE as BOULDER_HOLE;
use crate::games::common::field::chunk::{
    BIKE_RAILS, BUMPY_SLOPES, CHUNK, CURRENTS, Chunk, DIVE, FALLS, ICE, SHORE, SLOPES,
};
use crate::games::common::field::climb::Walls;
use crate::games::common::field::grind::GrindRails;
use crate::games::common::field::ground::{Ground, STRENGTH, StepWords, WATERFALL};
use crate::games::common::field::guide::{BELT, BUNNY_HOP, CURRENT as CURRENT_WORD, HOP, SLIDE};
use crate::games::common::field::pasture::dismounts;
use crate::games::common::field::things::{
    ARROW_SOURCE, ARROWS, BIKE, BIKE_SOURCE, CLIMB_SOURCE, CLIMBING, CURRENT_SOURCE,
    CURRENTS_CATEGORY, DIVE_SOURCE, FALLS_SOURCE, Field, Interactable, OBSTACLES, RIDE_SOURCE,
    RIDING, TILE_SOURCE, VINE_SOURCE, WATER_SOURCE, place_source,
};
use crate::games::common::field::vines::{End, Vines, paired};
use crate::games::gen6::field::conveyors::GymFloor;
use crate::games::gen6::field::features::Tracked;
use crate::games::gen6::field::rail::Rails;
use crate::games::gen6::field::terrain::Terrain;
use crate::games::gen6::field::zonedata::{
    FURNITURE, FURNITURE_SCRIPT, ZoneData, read_furniture, read_records,
};
use crate::games::gen6::field::zonetable::{
    INFO_KIND, INFO_MATRIX, INFO_NAME, INFO_PARENT, INFO_SIZE, NAME_MASK, UNDERWATER, ZONE_LIMIT,
    ZoneTable,
};
use crate::games::gen6::rom::archives::GameText;
use crate::py::{self, Error, Result};

pub const SLOPE: &str = "slope";
pub const BUMPY_SLOPE: &str = "bumpy slope";
/// What a sandy slope only the Mach Bike rides up, a rocky step only the Acro Bike hops up, and an
/// end of a rail only the Acro Bike crosses, are called: the game names none of them, and its words
/// for the bikes are their items' (spike 159).
pub const BIKE_RAIL: &str = "rail";

/// What a hole a big boulder drops into is called, listed under obstacles with the boulders until
/// one fills it (spike 202): its cells are of a kind of their own (`chunk.HOLE`).
pub const HOLE: &str = "hole";

/// What a patch of the deep water Dive goes down through is called: the game draws it darker than
/// the sea and asks about diving there, but never names it (spike 164).
pub const DIVE_SPOT: &str = "dive spot";

/// What the sea's currents that let the player go round one place are called, listed at the cell
/// of them nearest the player and said with where it lets them go: the game never names one.
pub const CURRENT: &str = "current";

pub const WATER_KIND: &str = "water";
/// What a patch of the water Surf goes onto and a waterfall are called, listed under obstacles
/// beside Cut's bushes, Rock Smash's rocks and Strength's boulders: the game names the moves, never
/// the water (2026-11-12, from a player asking for an HMs section).
pub const WATERFALL_KIND: &str = "waterfall";

/// The kinds of the water Surf goes onto (`chunk.WATER`): the sea, `0x42` between it and walls,
/// the deep water Dive goes down through and the currents; with the strip of shore Surf jumps, so
/// that a patch's cell nearest a player on land is the shore they face to Surf.
///
/// Python's is the frozenset `SURFED`, `{0x3D, 0x42, DIVE, SHORE, *CURRENTS}`, only tested; a
/// test here, `CURRENTS` being pairs.
pub fn surfed(kind: i64) -> bool {
    [0x3D, 0x42, DIVE, SHORE].contains(&kind) || CURRENTS.iter().any(|&(known, _)| known == kind)
}

/// What a patch of the flat ground a ridden Pokémon is got on and off on is called, listed at its
/// cell nearest the player: the game never names it (spike 238).
pub const FLAT_GROUND: &str = "flat ground";

/// What an arrow tile is called, with the way it pushes the player, "arrow east": the game draws
/// it and never names it (spike 265).
pub const ARROW: &str = "arrow";

/// What a run of the blue spots a climbing wall is climbed from is called, and one on a ledge at
/// its side, where it is got off: the Gym's guide says "start from one of those blue spots", and the
/// game names neither (spike 245).
pub const BLUE_SPOT: &str = "blue spot";
pub const WALL_LEDGE: &str = "wall ledge";

/// Cells apart the places two currents let the player go may be and the two still be listed as
/// one current. Route 133's currents let the player go at 152 cells, 71 groups of them side by side,
/// 28 within 5 cells of each other; Routes 132 and 134 have 20 and 16, Seafloor Cavern's two rooms 4
/// each (spike 208).
pub const LANDING_REACH: i64 = 5;

/// What a landform worked out (`Landform.found`), given back to `listed` and `laid`: Python's
/// `Any`, each landform downcasting its own.
pub type Found = Rc<dyn Any>;

/// The map a landform is worked out on: the zone the player is in, and every chunk of its
/// matrix, the ROM's, or the loaded ones alone without the ROM.
pub struct Matrix<'a> {
    pub zone: i64,
    /// Each chunk by its key, (column, row).
    pub chunks: IndexMap<(i64, i64), Arc<Chunk>>,
    /// The zone the field map puts a cell in, None where it is not read.
    pub zone_at: &'a dyn Fn(Cell) -> Result<Option<i64>>,
    pub terrain: &'a Terrain,
    pub zones: &'a ZoneTable,
}

impl Matrix<'_> {
    /// Each cell of the zone, or of no zone the field map says, whose kind `kinds` takes, with
    /// its kind.
    pub fn cells(&self, kinds: &dyn Fn(i64) -> bool) -> Result<IndexMap<Cell, i64>> {
        let mut out: IndexMap<Cell, i64> = IndexMap::new();
        for chunk in self.chunks.values() {
            for (cell, kind) in chunk.kinds() {
                if kinds(kind) && {
                    let at = (self.zone_at)(cell)?;
                    at == Some(self.zone) || at.is_none()
                } {
                    out.insert(cell, kind);
                }
            }
        }
        Ok(out)
    }

    /// Whether the cell is blocked, or no chunk holds it.
    pub fn shut(&self, cell: Cell) -> Result<bool> {
        match self
            .chunks
            .get(&(py::floordiv(cell.0, CHUNK), py::floordiv(cell.1, CHUNK)))
        {
            None => Ok(true),
            Some(chunk) => Ok(!chunk.walkable(cell)?),
        }
    }
}

/// What a landform is listed and laid on: where the player stands now, and who stands where.
///
/// `terrain` and `zones` are the port's: Python's `DiveSpots` keeps a cache over the matrix it was
/// found on, and works out the sea above from it as the ground is first asked for; here it keeps
/// the cache alone, and is handed the matrix's terrain and zone table then.
pub struct Here<'a> {
    pub r#where: &'a Field,
    /// The zone's move models, as the field reader lists them, whether the listing has them or
    /// not: guiding asks for the ground with nothing listed. Read only where a landform asks, as a
    /// zone with holes does.
    pub people: Box<dyn Fn() -> Result<Vec<Interactable>> + 'a>,
    /// Sprite -> the move that clears the thing drawn as it (`Game.clears`).
    pub clears: &'a IndexMap<i64, i64>,
    pub memory: &'a dyn Memory,
    /// The zone data in use now, read only where a landform asks, as its records are.
    pub data: Box<dyn Fn() -> Result<Option<ZoneData>> + 'a>,
    /// Which zone a zone data file is (`ZoneTable.home`).
    pub home: Box<dyn Fn(&ZoneData) -> Result<Option<i64>> + 'a>,
    /// The cells of the zone's triggers whose (zone, script) is one of those given, each with
    /// it: whether none is given, and whether one is.
    #[allow(clippy::type_complexity)]
    pub trigger_cells:
        Box<dyn Fn(bool, &dyn Fn((i64, i64)) -> bool) -> Result<IndexMap<Cell, (i64, i64)>> + 'a>,
    /// The streets, which the vines' ends are placed on (`Rails.on_grid`).
    pub rails: &'a Rails,
    /// The chunk files the field map lists, which say the matrix.
    pub files: Arc<Vec<i64>>,
    /// (zone, a furniture record's script) -> the native its case hands one constant to, and the
    /// constant (`plates.native_furniture`).
    pub natives: &'a IndexMap<(i64, i64), (i64, i64)>,
    /// What the switches the object of a state keeps have turned, so many bytes of it
    /// (`Switches.turned`).
    #[allow(clippy::type_complexity)]
    pub turned: Box<dyn Fn((&'static str, i64), i64) -> Result<Option<Vec<u8>>> + 'a>,
    /// What a Gym's module turns and shuts (`maps.gym_floor`).
    pub gym_floor: Option<&'a GymFloor>,
    /// The watch a landform built (`Landform.watch`), None for one without.
    #[allow(clippy::type_complexity)]
    pub watch: Box<dyn Fn(&dyn Landform) -> Option<Rc<dyn Tracked>> + 'a>,
    pub terrain: &'a Terrain,
    pub zones: &'a ZoneTable,
    /// The cell tables of the chunks loaded now, for what a landform reads off the map as it is
    /// now rather than off the ROM's chunks: a Secret Base's crumbled cliff and holes.
    pub chunks: Box<dyn Fn() -> Result<Vec<Arc<Chunk>>> + 'a>,
    /// The zone the field map puts a cell in, None where it puts none or is not read.
    pub zone_at: Box<dyn Fn(Cell) -> Result<Option<i64>> + 'a>,
    /// What the furniture record in a cell is called as the field lists it, None where none
    /// stands: a Secret Base's PC and flag, under its decorating cursor.
    pub furniture: Box<dyn Fn(Cell) -> Result<Option<String>> + 'a>,
}

/// One kind of special ground. `found` is worked out once a map and must read no memory: a tape
/// replay asks what it asked before, at the same moments, and a landform reading the game's memory
/// does so in `listed` or `laid`, where the ground or the listing is asked for.
///
/// `Send` and `Sync` because a `Game` lives in a `static`.
pub trait Landform: Any + Debug + Send + Sync {
    /// What it reads the game through as the player walks, an object of the game's a sweep
    /// finds, given the executable's `image` and the ROM's `text`; built once by the field
    /// reader, which sweeps for its classes, and handed back to `listed` and `laid`
    /// (`Here.watch`). None for none.
    fn watch(
        &self,
        _memory: Arc<dyn Memory>,
        _image: &[u8],
        _text: &GameText,
    ) -> Option<Rc<dyn Tracked>> {
        None
    }

    /// What it works out of `matrix`, given back to `listed` and `laid`.
    fn found(&self, _matrix: &Matrix) -> Result<Found> {
        Ok(Rc::new(()))
    }

    /// What of it is listed, in the zone the player stands in.
    fn listed(&self, _found: &Found, _here: &Here) -> Result<Vec<Interactable>> {
        Ok(Vec::new())
    }

    /// `ground` with what it gives the search.
    fn laid(&self, _found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        Ok(ground)
    }

    /// What a step from `cell` to `step`, walked on `floor`, of its own ground is said with, or
    /// None (`Ground.words`).
    fn word(
        &self,
        _ground: &Ground,
        _cell: Cell,
        _step: Cell,
        _floor: i64,
        _words: &StepWords,
    ) -> Result<Option<String>> {
        Ok(None)
    }
}

/// `found`, as the landform that worked it out made it.
fn found_as<T: 'static>(found: &Found) -> &T {
    found
        .downcast_ref::<T>()
        .expect("a landform is handed back what it found")
}

/// The landform as `T`, where it is one: Python's `isinstance`.
pub fn as_form<T: 'static>(form: &Arc<dyn Landform>) -> Option<&T> {
    (form.as_ref() as &dyn Any).downcast_ref::<T>()
}

/// A landform's watch as `T`, where it is one: Python's `isinstance`.
pub fn as_watch<T: 'static>(watch: &dyn Tracked) -> Option<&T> {
    (watch as &dyn Any).downcast_ref::<T>()
}

/// A landform by its identity, which keys its watch: Python's `id`, as one holding a mapping
/// does not hash.
pub fn identity(form: &dyn Landform) -> usize {
    form as *const dyn Landform as *const () as usize
}

/// The cell nearest the player, the first of those as near.
pub fn nearest(cells: impl IntoIterator<Item = Cell>, player: Cell) -> Cell {
    cells
        .into_iter()
        .min_by_key(|cell| ((cell.0 - player.0).abs() + (cell.1 - player.1).abs(), *cell))
        .expect("a patch has a cell")
}

/// A cell as a place's number: `x << 12 | z`, as a use tile's is.
pub fn cell_number(cell: Cell) -> i64 {
    cell.0 << 12 | cell.1
}

/// The northwest corner of the box round the cells, and its size.
pub fn spread(cells: &[Cell]) -> (Cell, (i64, i64)) {
    let xs = cells.iter().map(|cell| cell.0);
    let zs = cells.iter().map(|cell| cell.1);
    let (west, east) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
    let (north, south) = (zs.clone().min().unwrap_or(0), zs.max().unwrap_or(0));
    ((west, north), (east - west + 1, south - north + 1))
}

/// The four cells a step from this one.
pub fn beside(cell: Cell) -> [Cell; 4] {
    pathfind::STEPS.map(|(_, (dx, dz))| (cell.0 + dx, cell.1 + dz))
}

/// `cells` in groups of those that touch side to side, the group with the first cell first.
pub fn touching(cells: &HashSet<Cell>) -> Vec<Vec<Cell>> {
    let mut left: BTreeSet<Cell> = cells.iter().copied().collect();
    let mut out: Vec<Vec<Cell>> = Vec::new();
    while let Some(&first) = left.iter().next() {
        let mut group: Vec<Cell> = Vec::new();
        left.remove(&first);
        let mut edge = vec![first];
        while let Some(cell) = edge.pop() {
            group.push(cell);
            let (x, z) = cell;
            for near in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                if left.remove(&near) {
                    edge.push(near);
                }
            }
        }
        out.push(group);
    }
    out
}

/// Each patch of cells side by side of one kind, the rails' kinds counting as one, its first cell
/// first.
pub fn patches(found: &IndexMap<Cell, i64>) -> Vec<Vec<Cell>> {
    let mut out: Vec<Vec<Cell>> = Vec::new();
    let mut left: BTreeSet<Cell> = found.keys().copied().collect();
    while let Some(&first) = left.iter().next() {
        left.remove(&first);
        let railed = in_rails(found[&first]);
        let mut patch = vec![first];
        let mut todo = vec![first];
        while let Some(cell) = todo.pop() {
            for near in beside(cell) {
                if left.contains(&near)
                    && if railed {
                        in_rails(found[&near])
                    } else {
                        found[&near] == found[&first]
                    }
                {
                    left.remove(&near);
                    patch.push(near);
                    todo.push(near);
                }
            }
        }
        out.push(patch);
    }
    out
}

/// `in SLOPES`, the kinds of sandy slope.
fn in_slopes(kind: i64) -> bool {
    SLOPES.iter().any(|&(known, _)| known == kind)
}

/// `BIKE_RAILS.get(kind)`, the way a rail of the kind runs.
fn rail_way(kind: i64) -> Option<&'static str> {
    BIKE_RAILS
        .iter()
        .find(|&&(known, _)| known == kind)
        .map(|&(_, way)| way)
}

/// `in BIKE_RAILS`, the kinds of the Acro Bike's rails.
fn in_rails(kind: i64) -> bool {
    rail_way(kind).is_some()
}

/// The ground the bikes cross and walking does not: the Mach Bike's slopes, each patch of one kind
/// a thing; the Acro Bike's rails, each end where the player gets on one, ridden along and hopped
/// across (`Ground.rails`, spike 267); and its bumpy slopes, each bunny hopped up or down from the
/// cell before it to the cell after, as a ledge is jumped (`Ground.hops`, spikes 159 and 267).
/// Listed under bike.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bike;

/// What `Bike` finds: its things, the bumpy slopes' ways up, and the rails' ways.
type BikeFound = (
    Vec<Interactable>,
    IndexMap<Cell, &'static str>,
    IndexMap<Cell, &'static str>,
);

impl Landform for Bike {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        // Every zone's rails: the Safari Zone's four zones split them, and a way along one into
        // the next zone ran into a wall, where a rail's end was listed (or_safari_zone, spike 267).
        let mut rails: IndexMap<Cell, i64> = IndexMap::new();
        for chunk in matrix.chunks.values() {
            for (cell, kind) in chunk.kinds() {
                if in_rails(kind) {
                    rails.insert(cell, kind);
                }
            }
        }
        let mut kinds = matrix.cells(&|kind| in_slopes(kind) || BUMPY_SLOPES.contains(&kind))?;
        kinds.extend(rails.iter().map(|(&cell, &kind)| (cell, kind)));
        let mut out: Vec<Interactable> = Vec::new();
        for patch in patches(&kinds) {
            if BUMPY_SLOPES.contains(&kinds[&patch[0]]) {
                for &cell in &patch {
                    out.push(Interactable {
                        code: kinds[&cell],
                        source: place_source(BIKE_SOURCE, cell_number(cell))?,
                        home: Some(matrix.zone),
                        ..Interactable::new(BIKE, BUMPY_SLOPE, cell)
                    });
                }
            } else if in_slopes(kinds[&patch[0]]) {
                let (first, size) = spread(&patch);
                // The box's corner is not one of an L-shaped patch's cells: its kind is the patch's.
                out.push(Interactable {
                    size,
                    code: kinds[&patch[0]],
                    source: place_source(BIKE_SOURCE, cell_number(first))?,
                    home: Some(matrix.zone),
                    ..Interactable::new(BIKE, SLOPE, first)
                });
            } else {
                let held: HashSet<Cell> = patch.iter().copied().collect();
                for &cell in &patch {
                    if beside(cell)
                        .iter()
                        .filter(|near| held.contains(*near))
                        .count()
                        <= 1
                        && {
                            let at = (matrix.zone_at)(cell)?;
                            at == Some(matrix.zone) || at.is_none()
                        }
                    {
                        out.push(Interactable {
                            code: kinds[&cell],
                            source: place_source(BIKE_SOURCE, cell_number(cell))?,
                            home: Some(matrix.zone),
                            ..Interactable::new(BIKE, BIKE_RAIL, cell)
                        });
                    }
                }
            }
        }
        let found: BikeFound = (
            out,
            matrix.terrain.rises(&BUMPY_SLOPES)?,
            rails
                .iter()
                .filter_map(|(&cell, &kind)| rail_way(kind).map(|way| (cell, way)))
                .collect(),
        );
        Ok(Rc::new(found))
    }

    fn listed(&self, found: &Found, _here: &Here) -> Result<Vec<Interactable>> {
        Ok(found_as::<BikeFound>(found).0.clone())
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        let found = found_as::<BikeFound>(found);
        Ok(Ground {
            hops: found.1.clone(),
            rails: found.2.clone(),
            ..ground
        })
    }

    /// A hop across from rail to rail is "hop 3 south", the legs onto, along and off a rail
    /// are said with the Acro Bike, "Acro Bike 9 east", and a hop up a bumpy slope is "bunny
    /// hop 2 north".
    fn word(
        &self,
        ground: &Ground,
        cell: Cell,
        step: Cell,
        _floor: i64,
        words: &StepWords,
    ) -> Result<Option<String>> {
        if ground.across(cell, step)? {
            return Ok(Some(HOP.to_string()));
        }
        if ground.on_rails(cell, step) {
            return Ok(Some(words.rail.clone()));
        }
        if ground.hopping(cell, step) {
            return Ok(Some(BUNNY_HOP.to_string()));
        }
        Ok(if !ground.bike && ground.climbs(cell, step)? {
            Some(words.bike.clone())
        } else {
            None
        })
    }
}

/// The holes a big boulder Strength pushes drops into, each listed under obstacles; one lying
/// wholly in a hole is floor the player walks over (`Ground.filled`, spike 202).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Holes;

impl Landform for Holes {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let mut out: Vec<Interactable> = Vec::new();
        for patch in patches(&matrix.cells(&|kind| kind == BOULDER_HOLE)?) {
            let (first, size) = spread(&patch);
            out.push(Interactable {
                size,
                code: BOULDER_HOLE,
                source: place_source(TILE_SOURCE, cell_number(first))?,
                home: Some(matrix.zone),
                ..Interactable::new(OBSTACLES, HOLE, first)
            });
        }
        Ok(Rc::new(out))
    }

    fn listed(&self, found: &Found, _here: &Here) -> Result<Vec<Interactable>> {
        Ok(found_as::<Vec<Interactable>>(found).clone())
    }

    fn laid(&self, found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        let cells = holes(found_as::<Vec<Interactable>>(found));
        if cells.is_empty() {
            return Ok(ground);
        }
        let people = (here.people)()?;
        let lying = dropped(&cells, &people, here.clears);
        let filled: HashSet<Cell> = lying.iter().flat_map(|item| item.cells()).collect();
        // The field may be listed, without those in holes, or not: the ones over holes are taken
        // from the models either way.
        let mut standing: Vec<Boulder> = ground
            .boulders
            .standing
            .iter()
            .filter(|one| !one.iter().all(|cell| filled.contains(cell)))
            .cloned()
            .collect();
        standing.extend(
            people
                .iter()
                .filter(|item| {
                    here.clears.get(&item.code) == Some(&STRENGTH)
                        && item.move_model
                        && !lying.contains(item)
                        && item.cells().iter().all(|cell| filled.contains(cell))
                })
                .map(|item| item.cells().into_iter().collect()),
        );
        let boulders = Boulders {
            standing,
            holes: cells.difference(&filled).copied().collect(),
            ..(*ground.boulders).clone()
        };
        Ok(Ground {
            filled,
            boulders: Arc::new(boulders),
            ..ground
        })
    }
}

/// The cells of the holes `Holes` found.
pub fn holes(found: &[Interactable]) -> HashSet<Cell> {
    found.iter().flat_map(|item| item.cells()).collect()
}

/// The cells of the holes a reader's `Holes` found, `found` being what it handed back.
pub fn holes_found(found: &Found) -> HashSet<Cell> {
    holes(found_as::<Vec<Interactable>>(found))
}

/// Every big boulder among `items` lying wholly in `holes`: pushed into one, it is floor the
/// player walks over, its model still there (spike 202). A hole holds one: another over the same
/// cells was pushed onto it and stands there.
///
/// ponytail: which of two over a hole lies in it is not known, both as high, and the first of
/// them is taken; only how far each has been pushed could then be said of the other.
pub fn dropped(
    holes: &HashSet<Cell>,
    items: &[Interactable],
    clears: &IndexMap<i64, i64>,
) -> Vec<Interactable> {
    let mut lying: Vec<Interactable> = Vec::new();
    for item in items {
        if item.move_model
            && clears.get(&item.code) == Some(&STRENGTH)
            && item.cells().iter().all(|cell| holes.contains(cell))
            && !lying
                .iter()
                .any(|one| one.cells().iter().any(|cell| item.cells().contains(cell)))
        {
            lying.push(item.clone());
        }
    }
    lying
}

/// Each patch of the deep water Dive goes down through, listed under exits at its cell nearest
/// the player, so the way there ends on deep water: Route 128's biggest is a band running
/// diagonally through a box of 37 by 36, mostly plain sea (spike 164). Under the sea, each cell of
/// deep water with every one the sea above joins it to (`Ground.surfaces`, spike 165).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DiveSpots;

/// What `DiveSpots` finds: each patch, and the zone it was found in with the sea above, worked
/// out once as the ground is first asked for.
struct DiveFound {
    dives: Vec<Vec<Cell>>,
    zone: i64,
    surfaces: RefCell<Option<IndexMap<Cell, Arc<HashSet<Cell>>>>>,
}

impl Landform for DiveSpots {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let dives = patches(&matrix.cells(&|kind| kind == DIVE)?);
        // The zone table is the game's memory, read once a zone and only as the ground is asked
        // for, as before landforms were.
        Ok(Rc::new(DiveFound {
            dives,
            zone: matrix.zone,
            surfaces: RefCell::new(None),
        }))
    }

    fn listed(&self, found: &Found, here: &Here) -> Result<Vec<Interactable>> {
        let mut out: Vec<Interactable> = Vec::new();
        for patch in &found_as::<DiveFound>(found).dives {
            out.push(Interactable {
                code: DIVE,
                source: place_source(DIVE_SOURCE, cell_number(patch[0]))?,
                home: Some(here.r#where.zone),
                ..Interactable::new(
                    "exits",
                    DIVE_SPOT,
                    nearest(patch.iter().copied(), here.r#where.cell),
                )
            });
        }
        Ok(out)
    }

    fn laid(&self, found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        let found = found_as::<DiveFound>(found);
        // `functools.cache`: an answer kept once made, a raise not.
        if found.surfaces.borrow().is_none() {
            let made = surfaces(here.terrain, here.zones, found.zone, &found.dives)?;
            *found.surfaces.borrow_mut() = Some(made);
        }
        let surfaces = found.surfaces.borrow().clone().unwrap_or_default();
        Ok(Ground { surfaces, ..ground })
    }
}

/// Under the water, each cell of deep water in the zone with every one the sea above joins it to;
/// none above the water, or where the sea above is not found. The sea above is the zone of the
/// same place that is its own parent and is not under the water (`Terrain.surfaces`).
fn surfaces(
    terrain: &Terrain,
    zones: &ZoneTable,
    zone: i64,
    dives: &[Vec<Cell>],
) -> Result<IndexMap<Cell, Arc<HashSet<Cell>>>> {
    let (row, rows) = (zones.row(zone)?, zones.rows()?);
    let (Some(row), Some(rows)) = (row, rows) else {
        return Ok(IndexMap::new());
    };
    if u16(&row, INFO_KIND)? != UNDERWATER || !terrain.known() {
        return Ok(IndexMap::new());
    }
    let mut below: IndexSet<Cell> = IndexSet::new();
    for patch in dives {
        below.extend(patch.iter().copied());
    }
    let mut seas: Vec<i64> = Vec::new();
    for other in 0..ZONE_LIMIT {
        let info = py::slice(&rows, other * INFO_SIZE, (other + 1) * INFO_SIZE);
        if !info.is_empty()
            && other != zone
            && u16(info, INFO_PARENT)? == other
            && u16(info, INFO_KIND)? != UNDERWATER
            && u16(info, INFO_NAME)? & NAME_MASK == u16(&row, INFO_NAME)? & NAME_MASK
        {
            seas.push(u16(info, INFO_MATRIX)?);
        }
    }
    terrain.surfaces(&below, &seas)
}

/// The sea's currents, those that let the player go round one place a thing, listed under
/// currents at its cell nearest the player and said with where it lets them go there (spike
/// 208). The search reads a current off the chunks itself (`Ground.carry`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Currents;

impl Landform for Currents {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let mut flows: IndexMap<Cell, &'static str> = IndexMap::new();
        for chunk in matrix.chunks.values() {
            for (cell, kind) in chunk.kinds() {
                if let Some(&(_, way)) = CURRENTS.iter().find(|(known, _)| *known == kind) {
                    flows.insert(cell, way);
                }
            }
        }
        let landings = landings(&flows, &|cell| matrix.shut(cell))?;
        let mut mine: Vec<Cell> = Vec::new();
        for &cell in flows.keys() {
            let at = (matrix.zone_at)(cell)?;
            if at == Some(matrix.zone) || at.is_none() {
                mine.push(cell);
            }
        }
        let gathered = gathered(
            &mine.iter().map(|cell| landings[cell]).collect(),
            LANDING_REACH,
        );
        let mut which: std::collections::HashMap<Cell, usize> = std::collections::HashMap::new();
        for (i, group) in gathered.iter().enumerate() {
            for &landing in group {
                which.insert(landing, i);
            }
        }
        let mut currents: Vec<IndexMap<Cell, Cell>> = vec![IndexMap::new(); gathered.len()];
        for &cell in &mine {
            currents[which[&landings[&cell]]].insert(cell, landings[&cell]);
        }
        Ok(Rc::new(currents))
    }

    fn listed(&self, found: &Found, here: &Here) -> Result<Vec<Interactable>> {
        let mut out: Vec<Interactable> = Vec::new();
        for current in found_as::<Vec<IndexMap<Cell, Cell>>>(found) {
            let at = nearest(current.keys().copied(), here.r#where.cell);
            let first = *current.keys().min().expect("a current has a cell");
            out.push(Interactable {
                source: place_source(CURRENT_SOURCE, cell_number(first))?,
                home: Some(here.r#where.zone),
                arrival: Some(current[&at]),
                ..Interactable::new(CURRENTS_CATEGORY, CURRENT, at)
            });
        }
        Ok(out)
    }

    fn word(
        &self,
        ground: &Ground,
        cell: Cell,
        step: Cell,
        _floor: i64,
        _words: &StepWords,
    ) -> Result<Option<String>> {
        Ok(
            if ground.current(cell)? == Some(pathfind::towards(cell, step)) {
                Some(CURRENT_WORD.to_string())
            } else {
                None
            },
        )
    }
}

/// Where a current lets the player go from each of its cells, as `Ground.drift` carries them
/// with nobody in the way: the first cell it carries them to that is no current, or the last
/// before the way is shut. Each cell's is the next's, so each is followed once.
fn landings(
    flows: &IndexMap<Cell, &'static str>,
    shut: &dyn Fn(Cell) -> Result<bool>,
) -> Result<IndexMap<Cell, Cell>> {
    let mut out: IndexMap<Cell, Cell> = IndexMap::new();
    for &start in flows.keys() {
        let mut cell = start;
        let mut carried: Vec<Cell> = Vec::new();
        while let Some(&way) = flows.get(&cell)
            && !out.contains_key(&cell)
        {
            carried.push(cell);
            let (dx, dz) = pathfind::STEPS
                .iter()
                .find(|(known, _)| *known == way)
                .map(|&(_, step)| step)
                .ok_or_else(|| Error::key(py::repr(way)))?;
            let ahead = (cell.0 + dx, cell.1 + dz);
            if shut(ahead)? || carried.contains(&ahead) {
                break;
            }
            cell = ahead;
        }
        let landing = out.get(&cell).copied().unwrap_or(cell);
        for one in carried {
            out.insert(one, landing);
        }
    }
    Ok(out)
}

/// `cells` in groups, each cell within `reach` cells either way of another of its group.
fn gathered(cells: &HashSet<Cell>, reach: i64) -> Vec<Vec<Cell>> {
    let mut left: BTreeSet<Cell> = cells.iter().copied().collect();
    let mut out: Vec<Vec<Cell>> = Vec::new();
    while let Some(&first) = left.iter().next() {
        left.remove(&first);
        let mut group = vec![first];
        let mut at = 0;
        while at < group.len() {
            let (x, z) = group[at];
            at += 1;
            let near: Vec<Cell> = left
                .iter()
                .copied()
                .filter(|cell| (cell.0 - x).abs() <= reach && (cell.1 - z).abs() <= reach)
                .collect();
            for cell in near {
                left.remove(&cell);
                group.push(cell);
            }
        }
        out.push(group);
    }
    out
}

/// Each patch of the water Surf goes onto, with its shore (`SURFED`), listed under obstacles
/// at its cell nearest the player. Not the patch the player is on. Under the sea the dive spots
/// up are water alone, and are no patch (`DiveSpots` lists them).
///
/// The whole of its edge is the thing, walked up to and faced (`Interactable.faced`): P and
/// Shift and P alike go to the edge nearest the player can reach, facing the shore Surf jumps or
/// the water, where A starts Surf. In Ever Grande City the edge nearest was water beside a rock
/// in a pond, which nobody stands beside: P said "then can't continue, requires Surf" and Shift
/// and P "Surf 2 east" where the shore was walked up to (or_water_pathfinding_weirdness). The
/// nearest cell is always on a patch's edge, so only its edge is kept.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Water;

/// What `Water` finds: each patch's first cell, its edge and all its cells.
type WaterFound = Vec<(Cell, Vec<Cell>, HashSet<Cell>)>;

impl Landform for Water {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let kinds = matrix.cells(&surfed)?;
        let mut out: WaterFound = Vec::new();
        for patch in patches(&kinds.keys().map(|&cell| (cell, 0)).collect()) {
            if patch.iter().all(|cell| kinds[cell] == DIVE) {
                continue;
            }
            let inside: HashSet<Cell> = patch.iter().copied().collect();
            let edge: Vec<Cell> = patch
                .iter()
                .copied()
                .filter(|&cell| !beside(cell).iter().all(|near| inside.contains(near)))
                .collect();
            out.push((patch[0], edge, inside));
        }
        Ok(Rc::new(out))
    }

    fn listed(&self, found: &Found, here: &Here) -> Result<Vec<Interactable>> {
        let player = here.r#where.cell;
        let mut out: Vec<Interactable> = Vec::new();
        for (first, edge, inside) in found_as::<WaterFound>(found) {
            if inside.contains(&player) {
                continue;
            }
            out.push(Interactable {
                shape: edge.clone(),
                faced: true,
                source: place_source(WATER_SOURCE, cell_number(*first))?,
                home: Some(here.r#where.zone),
                ..Interactable::new(OBSTACLES, WATER_KIND, nearest(edge.iter().copied(), player))
            });
        }
        Ok(out)
    }
}

/// What `Waterfalls` finds: each cell with the way it is climbed, and the patches of falls.
type FallsFound = (IndexMap<Cell, &'static str>, Vec<Vec<Cell>>);

/// The waterfalls, each cell with the way it is climbed, between the water below and above
/// (`Ground.falls`, spike 170); each of the zone's listed under obstacles at its cell nearest
/// the player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Waterfalls;

impl Landform for Waterfalls {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let rises = matrix.terrain.rises(&[FALLS])?;
        let falls = patches(&matrix.cells(&|kind| kind == FALLS)?);
        Ok(Rc::new((rises, falls) as FallsFound))
    }

    fn listed(&self, found: &Found, here: &Here) -> Result<Vec<Interactable>> {
        let mut out: Vec<Interactable> = Vec::new();
        for patch in &found_as::<FallsFound>(found).1 {
            out.push(Interactable {
                source: place_source(FALLS_SOURCE, cell_number(patch[0]))?,
                home: Some(here.r#where.zone),
                ..Interactable::new(
                    OBSTACLES,
                    WATERFALL_KIND,
                    nearest(patch.iter().copied(), here.r#where.cell),
                )
            });
        }
        Ok(out)
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        Ok(Ground {
            falls: found_as::<FallsFound>(found).0.clone(),
            ..ground
        })
    }

    fn word(
        &self,
        ground: &Ground,
        cell: Cell,
        step: Cell,
        _floor: i64,
        words: &StepWords,
    ) -> Result<Option<String>> {
        if !ground.climbing(cell, step) {
            return Ok(None);
        }
        Ok(Some(
            words
                .moves
                .get(&WATERFALL)
                .cloned()
                .ok_or_else(|| Error::key(WATERFALL.to_string()))?,
        ))
    }
}

/// Shoal Cave's ice, which a player on foot slides across the way they stepped (`Ground.slide`,
/// spike 246): read off the chunks by the search itself, and neither found nor listed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ice {
    /// Whether the player slides diagonally on it too (`Ground.glides`), where the map has any.
    pub diagonal: bool,
}

impl Landform for Ice {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let found = self.diagonal
            && matrix
                .chunks
                .values()
                .any(|chunk| chunk.kinds().any(|(_cell, kind)| kind == ICE));
        Ok(Rc::new(found))
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        Ok(if *found_as::<bool>(found) {
            Ground {
                glides: true,
                ..ground
            }
        } else {
            ground
        })
    }

    fn word(
        &self,
        ground: &Ground,
        cell: Cell,
        step: Cell,
        _floor: i64,
        _words: &StepWords,
    ) -> Result<Option<String>> {
        Ok(if ground.slide(cell)? || ground.slide(step)? {
            Some(SLIDE.to_string())
        } else {
            None
        })
    }
}

/// The ground only a Pokémon the player rides crosses, as X's Rhyhorn crosses Route 9's spiky
/// ground and its Mamoswine Route 17's deep snow: a wall on foot, got onto from the flat ground
/// beside it, where the Pokémon waits to be ridden and is got off (`Ground.mounted`, spikes 238
/// and 263). Each patch of the flat ground is listed under riding, at its cell nearest the
/// player, in a zone with ground to ride over. Each field holds every route's, as no zone has
/// two.
///
/// Its `frozenset`s are `HashSet`s: they are only tested.
#[derive(Debug, Clone, PartialEq)]
pub struct Rides {
    /// The cell kinds only a player riding crosses.
    pub ground: HashSet<i64>,
    /// The kinds of the flat ground it is got on and off on, walked on foot and riding.
    pub stops: HashSet<i64>,
    /// The characters of the Pokémon ridden.
    pub mounts: HashSet<i64>,
    /// The sprites of the things the ridden Pokémon smashes with A, in the way on foot.
    pub smashes: HashSet<i64>,
    /// How many cells square the ridden Pokémon's body is (`Ground.body`).
    pub body: i64,
}

impl Default for Rides {
    fn default() -> Self {
        Rides {
            ground: HashSet::new(),
            stops: HashSet::new(),
            mounts: HashSet::new(),
            smashes: HashSet::new(),
            body: 1,
        }
    }
}

impl Landform for Rides {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let kinds =
            matrix.cells(&|kind| self.ground.contains(&kind) || self.stops.contains(&kind))?;
        let found = patches(&kinds);
        // Vaniville Town's pen round Mom's Rhyhorn is flat ground too, with nothing to ride over.
        if !found
            .iter()
            .any(|patch| self.ground.contains(&kinds[&patch[0]]))
        {
            return Ok(Rc::new(Vec::<Vec<Cell>>::new()));
        }
        let flats: Vec<Vec<Cell>> = found
            .into_iter()
            .filter(|patch| self.stops.contains(&kinds[&patch[0]]))
            .collect();
        Ok(Rc::new(flats))
    }

    fn listed(&self, found: &Found, here: &Here) -> Result<Vec<Interactable>> {
        let mut out: Vec<Interactable> = Vec::new();
        for patch in found_as::<Vec<Vec<Cell>>>(found) {
            out.push(Interactable {
                source: place_source(RIDE_SOURCE, cell_number(patch[0]))?,
                home: Some(here.r#where.zone),
                ..Interactable::new(
                    RIDING,
                    FLAT_GROUND,
                    nearest(patch.iter().copied(), here.r#where.cell),
                )
            });
        }
        Ok(out)
    }

    fn laid(&self, found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        // Where no flat ground lies, nothing is got on or off, and no search carries a ride.
        if found_as::<Vec<Vec<Cell>>>(found).is_empty() {
            return Ok(ground);
        }
        ground.mounted(
            here.r#where,
            &self.ground,
            &self.stops,
            &self.mounts,
            &self.smashes,
            self.body,
        )
    }
}

/// A pasture, open ground a Pokémon is ridden over that keeps to it and jumps its ledges, as
/// Y's Route 12's Skiddo (`Ground.pastured`, spike 332): walked on foot too, and the Pokémon got
/// off with B where the way on is on foot. Found only on a map with the strip at a ledge's
/// foot, its other kinds being Route 9's flat ground and every route's tall grass; nothing of
/// it is listed, the Pokémon being people.
///
/// Its `frozenset`s are `HashSet`s: they are only tested.
#[derive(Debug, Clone, PartialEq)]
pub struct Pastures {
    /// The cell kinds the ridden Pokémon keeps to.
    pub ground: HashSet<i64>,
    /// The one of them only a pasture has, at the foot of its ledges.
    pub strip: i64,
    /// The characters of the Pokémon ridden.
    pub mounts: HashSet<i64>,
    /// How many cells square the ridden Pokémon's body is (`Ground.body`).
    pub body: i64,
    /// What the game numbers riding it (`Field.ride`): the bike sets the same bits and is ridden
    /// over the same ground, and over a ledge mid-jump the ground under the player is no pasture's.
    pub ride: i64,
    /// How many steps over the pasture from plain ground beside it B may put a player getting
    /// off (`pasture.dismounts`): Route 12's way to the Shiny Stone, a gap one cell wide the
    /// Pokémon must be left clear of, walks five. Python's default is 6.
    pub reach: i64,
}

impl Pastures {
    /// Whether the player rides the pasture's Pokémon.
    pub fn riding(&self, r#where: &Field) -> bool {
        r#where.on_bike && r#where.ride == Some(self.ride)
    }
}

impl Landform for Pastures {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let cells = matrix.cells(&|kind| self.ground.contains(&kind))?;
        if !cells.values().any(|&kind| kind == self.strip) {
            return Ok(Rc::new(Arc::new(HashMap::<Cell, i64>::new())));
        }
        let cells: HashSet<Cell> = cells.keys().copied().collect();
        let found = dismounts(&cells, &|cell| matrix.shut(cell), self.reach)?;
        Ok(Rc::new(Arc::new(found)))
    }

    fn laid(&self, found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        let found = found_as::<Arc<HashMap<Cell, i64>>>(found);
        if found.is_empty() {
            return Ok(ground);
        }
        ground.pastured(
            here.r#where,
            self.riding(here.r#where),
            &self.ground,
            &self.mounts,
            self.body,
            found.clone(),
        )
    }
}

/// The arrow tiles that push the player, by cell kind, as X's Lysandre Labs' (`arrow.Arrows`,
/// spike 265): each listed under arrows with where its push sets the player down, and the ground
/// pushing only in a zone with one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArrowTiles {
    /// The cell kinds of the arrow tiles, each with the way it pushes.
    pub ways: IndexMap<i64, &'static str>,
}

impl Landform for ArrowTiles {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let mut arrows: IndexMap<Cell, i64> = IndexMap::new();
        for chunk in matrix.chunks.values() {
            for (cell, kind) in chunk.kinds() {
                if self.ways.contains_key(&kind) && chunk.walkable(cell)? {
                    arrows.insert(cell, kind);
                }
            }
        }
        let ways: IndexMap<Cell, &'static str> = arrows
            .iter()
            .map(|(&cell, kind)| (cell, self.ways[kind]))
            .collect();
        let landed = pushed(&ways, &|cell| matrix.shut(cell))?;
        let mut out: Vec<Interactable> = Vec::new();
        for (&cell, &kind) in &arrows {
            let at = (matrix.zone_at)(cell)?;
            if at == Some(matrix.zone) || at.is_none() {
                out.push(Interactable {
                    code: kind,
                    source: place_source(ARROW_SOURCE, cell_number(cell))?,
                    home: Some(matrix.zone),
                    arrival: Some(landed[&cell]),
                    ..Interactable::new(ARROWS, &format!("{ARROW} {}", ways[&cell]), cell)
                });
            }
        }
        Ok(Rc::new(out))
    }

    fn listed(&self, found: &Found, _here: &Here) -> Result<Vec<Interactable>> {
        Ok(found_as::<Vec<Interactable>>(found).clone())
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        // Only where the zone has arrows does a search carry a push.
        if found_as::<Vec<Interactable>>(found).is_empty() {
            return Ok(ground);
        }
        Ok(Ground {
            arrows: self.ways.clone(),
            ..ground
        })
    }
}

/// Where a push from each arrow sets the player down, as the search walks it with nobody in the
/// way (`Ground._walk`): its way a cell at a time over any floor, turned by each arrow it crosses,
/// to the last cell before the way is shut. Stops on an arrow crossed twice, a ring.
fn pushed(
    arrows: &IndexMap<Cell, &'static str>,
    shut: &dyn Fn(Cell) -> Result<bool>,
) -> Result<IndexMap<Cell, Cell>> {
    let mut out: IndexMap<Cell, Cell> = IndexMap::new();
    for (&start, &way) in arrows {
        let (mut cell, mut way) = (start, way);
        // A set only tested.
        let mut crossed: HashSet<Cell> = HashSet::from([start]);
        loop {
            let (dx, dz) = pathfind::step_of(way)?;
            let ahead = (cell.0 + dx, cell.1 + dz);
            if shut(ahead)? {
                break;
            }
            cell = ahead;
            if let Some(&turned) = arrows.get(&cell) {
                if crossed.contains(&cell) {
                    break;
                }
                crossed.insert(cell);
                way = turned;
            }
        }
        out.insert(start, cell);
    }
    Ok(out)
}

/// The walls a player climbs, by the cell kinds of the ROM's chunks, as X's Cyllage Gym's
/// (`climb.Walls`, spike 245): each run of blue spots side by side on one face at one height
/// listed under climbing, a blue spot where a wall is got onto from the floor and a wall ledge
/// where it is got off onto a ledge at its side. Its sideways kinds shut the step onto a ramp
/// sideways where they stand at a ramp's sides, as in the Poké Ball Factory (`Terrain.sides`).
#[derive(Debug, Clone, PartialEq)]
pub struct Climbing {
    /// Where a face meets the floor, blocked.
    pub face: i64,
    /// The kinds of the step off a face sideways onto a ledge, each with its way.
    pub sideways: IndexMap<i64, &'static str>,
    /// The kinds of the top of a slide down a wall, open: a slide only where the cells past
    /// it fall. Python's is a `frozenset`, only tested.
    pub slides: HashSet<i64>,
}

/// What `Climbing` finds: the walls, their sideways steps, and the spots listed.
type ClimbingFound = (Arc<Walls>, Arc<HashSet<(Cell, Cell)>>, Vec<Interactable>);

impl Landform for Climbing {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let walls = matrix.terrain.walls(self)?;
        let mut spots: Vec<Interactable> = Vec::new();
        for (cells, ledge) in walls.spots() {
            for (first, size) in runs(cells) {
                let at = (matrix.zone_at)(first)?;
                if at.is_some_and(|at| at != matrix.zone) {
                    continue;
                }
                spots.push(Interactable {
                    size,
                    source: place_source(CLIMB_SOURCE, cell_number(first))?,
                    home: Some(matrix.zone),
                    ..Interactable::new(CLIMBING, if ledge { WALL_LEDGE } else { BLUE_SPOT }, first)
                });
            }
        }
        let found: ClimbingFound = (walls, matrix.terrain.sides(self)?, spots);
        Ok(Rc::new(found))
    }

    fn listed(&self, found: &Found, _here: &Here) -> Result<Vec<Interactable>> {
        Ok(found_as::<ClimbingFound>(found).2.clone())
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        let (walls, sides, _) = found_as::<ClimbingFound>(found);
        let mut cliffs = ground.cliffs.clone();
        cliffs.extend(sides.iter().copied());
        Ok(Ground {
            walls: walls.clone(),
            cliffs,
            ..ground
        })
    }

    fn word(
        &self,
        ground: &Ground,
        cell: Cell,
        step: Cell,
        _floor: i64,
        _words: &StepWords,
    ) -> Result<Option<String>> {
        let slides = ground.walls.slides.get(&cell) == Some(&pathfind::towards(cell, step));
        Ok(if slides {
            Some(SLIDE.to_string())
        } else {
            None
        })
    }
}

/// The rails a player on roller skates grinds along, by the cell kinds of the ROM's chunks, as
/// X's Shalour City Gym's (`grind.GrindRails`, spike 247). Not listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grinding {
    /// The kinds of a rail's cells, blocked.
    ///
    /// Python's is a frozenset, only tested: a slice here.
    pub rail: &'static [i64],
    /// The cell past a rail's end that it is skated onto from, open.
    pub end: i64,
}

impl Landform for Grinding {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        Ok(Rc::new(matrix.terrain.grind_rails(self)?))
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        Ok(Ground {
            grind_rails: found_as::<Arc<GrindRails>>(found).clone(),
            ..ground
        })
    }
}

/// The vines a player grabs, by the natives the zone script's case of a vine's end hands one
/// constant to, as X's Coumarine City Gym's (`vines.Vines`, `Script.native`, spike 250): each end
/// a furniture record on the Gym's streets, on its one cell of the grid, as high as its line's
/// start, with the spot it is grabbed from (`Rails.on_grid`, `Rails.height`, `Rails.spot`), read
/// once a zone. Each end is listed under climbing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vining {
    /// A vine swung on across a gap.
    pub swing: i64,
    /// A vine climbed, up from its lower end and down from its upper.
    pub climb: i64,
}

/// What `Vining` finds: the zone's vines' ends and its vines, by the zone its data is, filled in
/// as they are asked for. None for Python's `NO_VINES`.
type Vined = RefCell<HashMap<Option<i64>, (Rc<Vec<End>>, Option<Arc<Vines>>)>>;

impl Landform for Vining {
    fn found(&self, _matrix: &Matrix) -> Result<Found> {
        // The ends are read off the zone's records, the game's memory, where they are asked for.
        let found: Vined = RefCell::new(HashMap::new());
        Ok(Rc::new(found))
    }

    fn listed(&self, found: &Found, here: &Here) -> Result<Vec<Interactable>> {
        let mut out: Vec<Interactable> = Vec::new();
        for (end, _, ride) in paired(&self.ends(found_as::<Vined>(found), here)?.0) {
            out.push(Interactable {
                height: Some(end.height),
                home: Some(here.r#where.zone),
                source: place_source(VINE_SOURCE, end.number)?,
                ..Interactable::new(CLIMBING, ride, end.cell)
            });
        }
        Ok(out)
    }

    fn laid(&self, found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        Ok(match self.ends(found_as::<Vined>(found), here)?.1 {
            None => ground,
            Some(vines) => Ground { vines, ..ground },
        })
    }
}

impl Vining {
    /// The zone's vines' ends, and its vines (`Vines.found`), by the zone its data is, once a
    /// zone; none without its zone data.
    fn ends(&self, found: &Vined, here: &Here) -> Result<(Rc<Vec<End>>, Option<Arc<Vines>>)> {
        let Some(data) = (here.data)()? else {
            return Ok((Rc::new(Vec::new()), None));
        };
        let home = (here.home)(&data)?;
        if let Some(got) = found.borrow().get(&home) {
            return Ok(got.clone());
        }
        let mut ends: Vec<End> = Vec::new();
        for record in read_records(here.memory, &data, FURNITURE)? {
            let number = u16(&record, FURNITURE_SCRIPT)?;
            let native = home.and_then(|home| here.natives.get(&(home, number)).copied());
            let cells = here.rails.on_grid(&record, &here.files)?;
            let height = here.rails.height(&record, &here.files)?;
            let spot = here.rails.spot(&record, &here.files)?;
            if let (Some(native), Some(cells), Some(height), Some((stand, faces))) =
                (native, cells, height, spot)
                && (native.0 == self.swing || native.0 == self.climb)
                && cells.len() == 1
            {
                let mut cell = cells[0];
                if cell == stand {
                    // Within a cell of each other, as the northwest climb's top at (53.8, 49.9)
                    // and its spot at (53.2, 49.0) are: the vine is the cell faced.
                    let ahead = pathfind::step_of(faces)?;
                    cell = (stand.0 + ahead.0, stand.1 + ahead.1);
                }
                ends.push(End {
                    number,
                    cell,
                    height,
                    swing: native.0 == self.swing,
                    stand,
                    faces,
                });
            }
        }
        let vines = if ends.is_empty() {
            None
        } else {
            Some(Arc::new(Vines::found(&ends)))
        };
        let got = (Rc::new(ends), vines);
        found.borrow_mut().insert(home, got.clone());
        Ok(got)
    }
}

/// Conveyor belts that are triggers, walked only the way they run, as a slope is, and over rather
/// than round: Dewford Gym's (spike 132). Nothing in a trigger's record says it is a belt, so each
/// is known one by one. Listed with the zone's triggers (`Game.triggers`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Belts {
    /// (zone, a trigger's script) -> the way the belt that trigger is runs.
    pub ways: IndexMap<(i64, i64), &'static str>,
}

impl Landform for Belts {
    fn laid(&self, _found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        let belts: IndexMap<Cell, &'static str> =
            (here.trigger_cells)(self.ways.is_empty(), &|key| self.ways.contains_key(&key))?
                .into_iter()
                .map(|(cell, key)| (cell, self.ways[&key]))
                .collect();
        if belts.is_empty() {
            return Ok(ground);
        }
        let mut stepped = ground.stepped.clone();
        stepped.retain(|cell| !belts.contains_key(cell));
        Ok(Ground {
            belts,
            stepped,
            ..ground
        })
    }
}

/// One zone's conveyor belts that carry the player (`Ground.conveyors`), and the switch that turns
/// some of them round, as X's Poké Ball Factory's, whose belts a native of the game's runs with
/// nothing in the zone, its chunks or the trigger saying where (spike 259). Its switch and the
/// triggers it is stepped onto at are listed as the zone's furniture and triggers
/// (`Game.furniture`, `Game.triggers`).
#[derive(Debug, Clone, PartialEq)]
pub struct Conveyors {
    pub zone: i64,
    /// Each cell of a belt with the way it carries the player while the switch has turned none.
    pub ways: IndexMap<Cell, &'static str>,
    /// The cells the switch turns round, each with the way it carries the player once turned.
    pub turned: IndexMap<Cell, &'static str>,
    /// The script of the furniture record that is the switch, pressed with A at it.
    pub switch: i64,
    /// The class of the object, and where in it, that points at the byte saying whether the
    /// switch has turned the belts, 0 for not: the save keeps it.
    pub state: (&'static str, i64),
}

impl Landform for Conveyors {
    /// The belts as the switch has them now, the other way it has them, and the switch's cell
    /// (`Ground.conveyors`, `Ground.switched`, `Ground.switch`); the belts as they run untouched
    /// until a sweep finds whether they are turned.
    fn laid(&self, _found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        if here.r#where.zone != self.zone {
            return Ok(ground);
        }
        let mut flipped = self.ways.clone();
        flipped.extend(self.turned.iter().map(|(&cell, &way)| (cell, way)));
        // From the zone's own records, not the listing: guiding asks with nothing listed.
        let data = (here.data)()?;
        let switch = match &data {
            None => None,
            Some(data) => read_furniture(here.memory, data)?
                .into_iter()
                .find(|item| item.code == self.switch)
                .map(|item| item.cell),
        };
        let turned = (here.turned)(self.state, 1)?;
        let (now, other) = if turned.is_some_and(|turned| turned.first().is_some_and(|&b| b != 0)) {
            (flipped, self.ways.clone())
        } else {
            (self.ways.clone(), flipped)
        };
        Ok(Ground {
            conveyors: now,
            switched: other,
            switch,
            ..ground
        })
    }

    fn word(
        &self,
        ground: &Ground,
        cell: Cell,
        step: Cell,
        floor: i64,
        _words: &StepWords,
    ) -> Result<Option<String>> {
        Ok(
            if ground.conveyed(cell, floor) == Some(pathfind::towards(cell, step)) {
                Some(BELT.to_string())
            } else {
                None
            },
        )
    }
}

/// One zone's floor strips, each turned about its middle by a switch, whose gaps the player
/// cannot step into, though the chunk has them open: Snowbelle City Gym's four, where P walked
/// into them (x_eighth_gym, spike 286). The gaps of each strip are its module's (`Here.gym_floor`)
/// for the times its switch has turned it, as on entering until a sweep finds the Gym's object,
/// laid on the ground floor alone (`Ground.gaps`). The ends of the ice up the middle are shut on
/// every floor while the byte after the counts is 0: a player says the ice is slid only once
/// Wulfric is beaten, the byte was 0 in both movies, before him, and the module's code tests
/// it; that it is the leader beaten is not seen.
#[derive(Debug, Clone, PartialEq)]
pub struct TurningFloor {
    pub zone: i64,
    /// The class of the Gym's object, and where in it, that points at a u32 a strip saying how
    /// many times its switch has turned it, and a byte after them (`conveyors`).
    pub state: (&'static str, i64),
}

impl Landform for TurningFloor {
    fn laid(&self, _found: &Found, ground: Ground, here: &Here) -> Result<Ground> {
        let floor = here.gym_floor;
        let Some(floor) = floor.filter(|_| here.r#where.zone == self.zone) else {
            return Ok(ground);
        };
        let size = 4 * floor.strips.len() as i64;
        // Python's `or`: None, and no bytes, are the counts all 0.
        let turned = (here.turned)(self.state, size + 1)?
            .filter(|turned| !turned.is_empty())
            .unwrap_or_else(|| vec![0; size as usize + 1]);
        let mut gaps: HashSet<Cell> = HashSet::new();
        for (i, strip) in floor.strips.iter().enumerate() {
            let i = i as i64;
            gaps.extend(strip.at(little(py::slice(&turned, 4 * i, 4 * i + 4))));
        }
        let shut = if *turned
            .get(size as usize)
            .ok_or_else(|| Error::index("index out of range"))?
            != 0
        {
            HashSet::new()
        } else {
            floor.shut.clone()
        };
        Ok(Ground {
            gaps,
            shut,
            ..ground
        })
    }
}

/// `int.from_bytes(data, "little")`.
fn little(data: &[u8]) -> i64 {
    data.iter().rev().fold(0, |n, &byte| n << 8 | byte as i64)
}

/// The strands a player walks diagonally between, by a bit of a cell's word, as X's Santalune Gym
/// is a web of them (`Ground.strands`, spike 223): laid only on a matrix with a cell that carries
/// the bit, so that a search elsewhere knows no step there is diagonal (`Ground.diagonal`). Not
/// listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strands {
    pub bit: i64,
}

impl Landform for Strands {
    fn found(&self, matrix: &Matrix) -> Result<Found> {
        let found = matrix
            .chunks
            .values()
            .any(|chunk| chunk.words.iter().any(|word| word & self.bit != 0));
        Ok(Rc::new(found))
    }

    fn laid(&self, found: &Found, ground: Ground, _here: &Here) -> Result<Ground> {
        Ok(if *found_as::<bool>(found) {
            Ground {
                strands: self.bit,
                ..ground
            }
        } else {
            ground
        })
    }
}

/// Each run of cells adjacent along a row or a column, as its first cell and its size.
pub fn runs(cells: impl IntoIterator<Item = Cell>) -> Vec<(Cell, (i64, i64))> {
    let mut left: Vec<Cell> = cells.into_iter().collect();
    left.sort();
    left.dedup();
    let mut out: Vec<(Cell, (i64, i64))> = Vec::new();
    while !left.is_empty() {
        let first = left.remove(0);
        let mut last = first;
        for step in [(1, 0), (0, 1)] {
            while let Some(at) = left
                .iter()
                .position(|&cell| cell == (last.0 + step.0, last.1 + step.1))
            {
                last = left.remove(at);
            }
            if last != first {
                break;
            }
        }
        out.push((first, (last.0 - first.0 + 1, last.1 - first.1 + 1)));
    }
    out
}

/// Gen 6's own landforms, which every game's chunks can hold, in the order they are listed and
/// laid: a game's own come after them (`Game.landforms`). A function, as `Arc`s are no const.
pub fn gen6() -> Vec<Arc<dyn Landform>> {
    vec![
        Arc::new(Bike),
        Arc::new(Holes),
        Arc::new(DiveSpots),
        Arc::new(Currents),
        Arc::new(Water),
        Arc::new(Waterfalls),
        Arc::new(Ice::default()),
    ]
}
