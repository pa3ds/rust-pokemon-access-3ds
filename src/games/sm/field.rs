//! Sun's field: where the player is, and what is on the map worth walking to (spike 113).
//!
//! Sun has no zone file in the memory pa3ds reads, no pool of models at a fixed stride and no
//! chunks of cells: the field is objects, each a small allocation (ADR-0035), and the ROM's event
//! data (`zones`). Everything here is read to the byte, and only where Sun keeps its objects
//! (`heaps.readable`).
//!
//! ```text
//! Field::MoveModel::FieldMoveModelManager  (heap 3)
//!     +0x0c -> the player's model, +0x10 to +0x88 -> the other 31 models
//! Field::MoveModel::FieldMoveModel, FieldMoveModelPlayer
//!     +0x20 -> its scene node, zero while the slot is free
//!     +0x30 f32 x, y, z: where the save put it, and zero all through a new game
//!     +0x6c u32 the model it is drawn as: 0x77, 0x04, 0x21 for the bedroom's three
//!     +0x3a4 f32 x, +0x3a8 y, +0x3ac z: where it stands now; +0x3b0 where it stood a frame
//!            before
//! Field::Fieldmap::State  (heap 32)
//!     +0x14 -> the field, which has no class of its own, in a block of 0x1a0 of heap 0x21,
//!              whose own blocks a walk passes over (`heaps.UNREAD`); the GameManager's +0x2c
//!              too (spike 325):
//!         +0x78 -> the area loaded, which has none either: +0x00 u16 its number in the ROM's
//!                  event data, 21 for the player's house (+0x04 in the Ultra games, 29), the
//!                  two bytes after it never written (the decompile)
//!         +0x7c u16 the zone the player is in: 0x1d in the living room, 0x1a in the bedroom;
//!               copied from +0x7e, the zone the area's zone shapes put the player's place in
//!               (`parts`), set first as they cross a line (spike 330)
//! Field::FieldBgEventActor, FieldMapJumpActor, FieldItemActor  (heap 0x45)
//!     +0x14 f32 x, +0x18 y, +0x1c z: where the record it was built from places it, the
//!     record's own floats; +0x20 -> the record, in the area's event data, a block of 8 KB
//!     that is not read: the ROM has the same file (`zones`)
//! ```
//!
//! What each is comes from its record: a warp's type says a door from the mat out or the path into
//! the next area, a thing's kind a signpost from anything else, and an item actor is a ball still
//! on the ground, the ones picked up having none. The story's steps, each a `FieldPosEventActor`
//! that starts a scene walked onto, are not read: the game shows nothing where one is, so they are
//! neither listed nor walked round (2026-11-29; what they hold is in findings/sun-field.md, spike
//! 317).
//!
//! x is east and z south, as in ORAS: the bedroom's TV is north of the player and the globe on the
//! desk east of it, as the screenshots have them. Sun has no grid: people and the player stand
//! anywhere, and a thing reaches as far as its shape. So a **cell** here is `CELL` world units,
//! about the width of the player: a thing is read from 40 to 100 units from its centre, so a cell
//! that size keeps "here" within reach of it, and the bedroom is 14 cells across, as an ORAS room
//! is about as many. The player walked about 400 units a second across the bedroom in sun_1.ctm,
//! eight cells a second.
//!
//! Measured over sun_1.ctm from 340 s, as the player got out of bed and walked to the desk, and
//! over sun_3.ctm, standing still; the items over sun_4.ctm on Route 1. What a trainer keeps is not
//! measured. Walls are the ROM's meshes (`walls`).
//!
//! Bound by:
//! - ADR-0035: every read is to the byte; a pointer out of Sun's memory is not followed; a prop is
//!   solid only in a scene the player's model is walked against (`PUSHED_BACK`).
//! - ADR-0042: outdoors, an area of more than one zone is listed a zone at a time, each zone it
//!   meets one exit, "path", and a leg into another zone says it (`SunFieldReader.interactables`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncRefCell;
use crate::core::binary::{self, f32, u16, u32};
use crate::core::config::{HIDDEN_ALL, HIDDEN_OFF};
use crate::core::discovery::Found;
use crate::core::heaps::ReadEach;
use crate::core::memory::Memory;
use crate::core::pathfind;
use crate::core::rtti::ClassNames;
use crate::games::common::field::ground::{Ground, Of, ROCK_SMASH, STRENGTH};
use crate::games::common::field::pad::{self, quarter};
use crate::games::common::field::things::{
    CameraSettling, EDGE_SOURCE, FURNITURE_SOURCE, Field, Interactable, LeanAt, LeanHere, LeanRead,
    OBSTACLES, WARP_SOURCE, place_source,
};
use crate::games::sm::camera::{self, turned, turned_box, unturned};
use crate::games::sm::camera_regions::{CameraSource, remainder};
use crate::games::sm::navmesh::Navmesh;
use crate::games::sm::walls::STEP as WALK_UP;
use crate::games::sm::walls::{AreaWalls, Block, SunWalls};
use crate::games::sm::zones::{self as sm_zones, BOULDERS, Record, SunZones};
use crate::games::sm::{SUN_LAYOUT, VersionLayout};
use crate::games::sm::{heaps, lattice};
use crate::py::{self, Result};

pub const MANAGER: &str = "N5Field9MoveModel21FieldMoveModelManagerE";
pub const MODEL: &str = "N5Field9MoveModel14FieldMoveModelE";
pub const PLAYER: &str = "N5Field9MoveModel20FieldMoveModelPlayerE";
pub const STATE: &str = "N5Field8Fieldmap5StateE";
pub const THING: &str = "N5Field17FieldBgEventActorE";
pub const WARP: &str = "N5Field17FieldMapJumpActorE";
pub const ITEM: &str = "N5Field14FieldItemActorE";
/// A photo spot's actor, built from its record (`zones.SPOTS`) with the record's place at +0x14
/// as the others' (the decompile's constructor). The game draws nothing there: a man in Hau'oli City
/// points out the cracked wall that is one, and the game plays a sound as the player walks onto it.
pub const SPOT: &str = "N5Field20FieldPokeFinderActorE";
/// A photo spot, said `kind-photo-spot`, as X and Y say theirs, whose signboards show them. Listed
/// though nothing marks Sun's: what stands round it does, as the cracked wall.
pub const PHOTO_SPOT: &str = "photo spot";
/// A Pokémon Center's PC, said `kind-PC`: the game never names it where it stands.
pub const PC: &str = "PC";
/// A bed (`zones.BEDS`), said `kind-bed`: the game describes one and never names it.
pub const BED: &str = "bed";
/// An item's actor where nothing lies, listed as gen 6 lists what the Dowsing Machine finds.
pub const HIDDEN_ITEM: &str = "hidden item";
/// A byte, 1 while an item's ball is still on the ground: picking one up set it 0 and left the actor
/// where it was until the zone was next loaded, listed (a Potion on Route 1, 2026-11-26,
/// sun-field.md). The three bytes after it are never written (the decompile).
pub const ARMED: i64 = 0x10;
/// A pointer an item's actor holds while its zone is loaded, picked up or not: leaving the zone
/// cleared it with +0x10, and a ball picked up kept it (2026-11-26).
pub const ITEM_LIVE: i64 = 0x08;
/// The actors listed. An item actor is built for each ball in the zone's records: seven on Route
/// 1's second zone in sun_4.ctm, each at its record's place to the bit, those picked up unarmed.
pub const ACTORS: [&str; 4] = [THING, WARP, ITEM, SPOT];
pub const PROP: &str = "11StaticActor";
pub const BOX: &str = "8BoxShape";
/// The collision's objects for what stands still on the field: a prop's body, a box or a
/// cylinder, round a place. The floor and the walls are the ROM's (`walls`); a flower pot, a
/// pillar or a tree is one of these, and wider than the record its thing is read by (sun_5.ctm).
pub const CYLINDER: &str = "13CylinderShape";
/// A map block loaded: +0x04 its x and +0x08 its z in the area's block table, +0x24 u16 the
/// variant it is in (`walls`), the two bytes after it never written (the decompile). Both of Mahalo
/// Trail's blocks were in variant 2 with the Plank Bridge broken, and the blocks of a Pokémon Center
/// and of Ultra Sun's zone 3, (5, 6) and (6, 5) to (8, 5), in 0 (spike 317).
pub const TERRAIN: &str = "N5Field7Terrain12TerrainBlockE";
pub const TERRAIN_X: i64 = 0x04;
pub const TERRAIN_Z: i64 = 0x08;
pub const TERRAIN_VARIANT: i64 = 0x24;
pub const TERRAIN_HEAD: i64 = 0x28;
/// What a sweep looks for. The models are reached from their manager, whose list says which is
/// the player's.
pub const CLASSES: [&str; 8] = [
    MANAGER,
    STATE,
    THING,
    WARP,
    ITEM,
    PROP,
    camera::CLASS,
    TERRAIN,
];
/// The heap the move models, their manager and the area loaded are in, beside the dialogue's: the
/// spike 112 capture read every small block of every heap every 2 s for 100 s of sun_3.ctm, and
/// nothing went down.
pub const HEAPS: [i64; 1] = [3];

/// Sun's own words, for what it never names (ADR-0040): its scenes' timing, and a folder a
/// language. No character's name ships yet, only the words for the passport's photos and the
/// battle's buttons (`pictures.PANE`); the player's own names are kept all the same.
///
/// A function: Python's `NAMES` is a `Path` made as the module loads.
pub fn names() -> PathBuf {
    crate::core::folders::data_path()
        .unwrap_or_default()
        .join("sm")
}

/// The manager to the end of its models: the player at +0x0c, then 31 more.
pub const MANAGER_SLOTS: i64 = 0x88;
pub const MANAGER_PLAYER: i64 = 0x0C;
pub const MANAGER_FIRST: i64 = 0x10;
pub const MODEL_NODE: i64 = 0x20;
/// The number of the record a model was built from, within its area (`zones.NUMBER`): on
/// Route 1 a Youngster's model held 13, a person's record, and another's 102, a trainer's, each
/// standing on that record's place (sun_route_1_zone_line).
pub const MODEL_NUMBER: i64 = 0x28;
/// What the player's model walks as: 1 on foot and 5 on Tauros, from the ride being called to
/// the player getting off (sun_tauros_charge, spike 339).
pub const MODEL_RIDE: i64 = 0x2C;
/// A ride's body, in world units round, by what the player's model walks as on it
/// (`MODEL_RIDE`): on Tauros all six of the player's collision shapes are 100 round, and the walls
/// kept the player 100.1 units off them or more at 82 places of 82 (spikes 339 and 340). A ride not
/// here is walked as on foot.
/// ponytail: one ride measured; what the model holds on Mudsdale, Stoutland and Machamp, and how
/// wide each is, is to be read off a save that has them.
pub const RIDES: [(i64, f64); 1] = [(5, 100.0)];
pub const MODEL_CODE: i64 = 0x6C;
/// Sun's +0x308, the Ultra games' +0x310 (`sm.VersionLayout`): 1 while the model is drawn, 0
/// while its model is not loaded (+0x30c 0xffff): unseen, as the living room's five were, one in the
/// player's own cell, and P led the player to them (sun_4.ctm, spike 117, 2026-09-26); or far from
/// the player, or a Pokémon Center's nurse as the game loads in it, each standing in their range to be
/// talked to from (`_drawn`).
pub const MODEL_SHOWN: i64 = SUN_LAYOUT.model_shown;
/// Sun's +0x3a4, the Ultra games' +0x3b0: where a model stands now, x, y and z. Its +0x30 is
/// where the save put it: in sun_1.ctm it stayed zero while +0x3a4 walked from (2411, 2418) to
/// (2126, 1978), and the field's own copy at its +0x104 followed a frame ahead.
pub const MODEL_PLACE: i64 = SUN_LAYOUT.model_place;
/// -> what holds a move model's drawable node, at its +4 (`HOLDER_NODE`), as the decompile's
/// `FieldMoveModel::RemoveParentNode` reaches it: the same in the Ultra games, whose models move
/// only from +0x2f4 on.
pub const MODEL_DRAWN: i64 = 0xF8;
pub const HOLDER_SIZE: i64 = 8;
pub const HOLDER_NODE: i64 = 0x04;
/// A drawable node's u32, nonzero while it is drawn, as gfl2's `DrawableNode::SetVisible` writes
/// it. A model loaded and standing but not drawn has 0: the three Spearow on the Plank Bridge once
/// Tapu Koko had scattered them, the three starters on Iki Town's stage before Hala sent them out,
/// Hala's three Poké Balls, and Hau in Kukui's lab before he walked in, all listed as people
/// (spike 321, sun_mahalo_trail, sun_getting_starter, sun_kukui_research_lab).
pub const NODE_VISIBLE: i64 = 0xB4;
pub const PLACE_SIZE: i64 = 12;
pub const STATE_FIELD: i64 = 0x14;
pub const FIELD_AREA: i64 = 0x78;
pub const FIELD_ZONE: i64 = 0x7C;
pub const FIELD_HEAD: i64 = 0x80;
/// What gfl2 puts before an object in its block: the field is 0x20 into its block's body.
pub const OBJECT: i64 = 0x20;
pub const ACTOR_X: i64 = 0x14;
pub const ACTOR_Y: i64 = 0x18;
pub const ACTOR_Z: i64 = 0x1C;
pub const ACTOR_HEAD: i64 = 0x20;
/// The collision's group the prop is in, the root it hangs from in its scene (`PUSHED_BACK`),
/// zero while it is in none: the people's bodies and the flower pots are one, the ranges they are
/// talked to from another, warps' lines another (`prop_cells`). The shapes round two people nobody
/// sees were in none, and the player walked through one of them (sun_5.ctm): someone whose shapes
/// are in none is not listed (`left`).
pub const PROP_SCENE: i64 = 0x0C;
/// Whether the game's collision takes the prop: 1 as it is made, 0 once the game puts it out
/// without taking it from its group. A rock a ride breaks keeps its body in the bodies' group, put
/// out, until the field is next loaded, and Tauros had run through four of them still listed
/// (sun_tauros_charge, spike 339). Read of a rock's body alone (`_shapes`): props of a group the
/// player is not pushed back by, in the cells Route 1's two trainers stand in, are put out and back
/// as the player walks, and what the game means by it there is not measured.
pub const PROP_ACTIVE: i64 = 0x20;
/// Where a move model keeps the collision scenes it is pushed back by, each walked against with
/// an actor of the model's own, as `FieldMoveModel::GetHitCntFromOshikaeshiScene` asks them (both
/// decompiles): its +0x74 to +0xb4 are a table of the field's `CollisionSceneDefault`s, and these
/// six the ones it walks against. A scene's +0x0c is the root its standing actors hang from, the
/// props' group, and +0x10 the root of the moving ones'. Live over sun_house_to_iki_town (spike 325,
/// 2026-12-03), the player's +0x78 held the group of the people's bodies and the flower pots, and
/// none of the six the props' other groups.
pub const PUSHED_BACK: [i64; 6] = [0x74, 0x78, 0x7C, 0x9C, 0xB0, 0xB4];
pub const SCENE_ROOT: i64 = 0x0C;
pub const PROP_SHAPE: i64 = 0x28;
pub const PROP_X: i64 = 0x30;
pub const PROP_Z: i64 = 0x38;
pub const PROP_HEAD: i64 = 0x3C;
/// A shape's offset from its actor's place: x at +0x04, z at +0x0c.
pub const SHAPE_X: i64 = 0x04;
pub const SHAPE_Z: i64 = 0x0C;
/// A box's two axes on the ground, each x, y, z: along its width, then its depth.
pub const BOX_AXES: i64 = 0x10;
/// Half the box's width and half its depth, along its axes, then half its height.
pub const BOX_HALVES: i64 = 0x28;
pub const BOX_HEAD: i64 = 0x34;
pub const CYLINDER_RADIUS: i64 = 0x10;
pub const CYLINDER_HEAD: i64 = 0x18;
/// The most cells one prop may close: a shape bigger than a room is not a prop.
pub const PROP_CELLS: i64 = 400;
/// Cells either way off a path the player may be and still be walking it (`Navigator`): a
/// body a cell and a half across, walked by a stick, not a grid.
pub const SLACK: i64 = 2;
/// World units a body's cylinder may be from the person it is round and be theirs.
pub const SAME_PLACE: f64 = 5.0;
/// Cells out from a thing a path may end (`Ground.reach`): a flower pot's box is 104 units a
/// side round a record of a unit, and the player stood 42 units from its box to check it.
pub const REACH: i64 = 3;
/// Nodes the walk out of a nook looks at for the ground it joins (`SunFieldReader._out`): the
/// nook is 16 cells at the most, four nodes each.
/// ponytail: a way out longer than this through cells the walls close reaches no pocket; raise it,
/// at about 20 ms a 400 nodes, if a corridor that narrow turns up.
pub const NOOK_WALK: i64 = 400;
/// An item ball's source: `ITEM_SOURCE | x << 16 | z` of its cell, as a thing's is its cell under
/// `FURNITURE_SOURCE`.
pub const ITEM_SOURCE: i64 = 4 << 32;
/// World units an unloaded model may stand from the record that places it, three cells: it is not
/// loaded, so it has not walked.
pub const PLACED_REACH: f64 = 150.0;
/// More zones than Sun has (295): a zone past it is not a zone, and the field is not up.
pub const ZONES: i64 = 0x400;
pub const AREAS: i64 = 0x400;

/// World units a cell (the module's docstring says why this size).
pub const CELL: f64 = 50.0;
/// How far the angle up is turned by moves between two polls for the camera to be turning.
/// Python's `math.radians(0.5)`, multiplied as it does.
pub const TURNED: f64 = 0.5 * (std::f64::consts::PI / 180.0);
/// Seconds the camera holds still, the player standing, for P to say a way by it.
pub const STILL: f64 = 0.3;
/// Seconds since the player's place last changed within which they are walking, a key held.
pub const WALKING: f64 = 0.2;

/// `Callable[[float, float], int | None]`: the lean the camera's regions give a place of the
/// world's (`SunFieldReader.leaner`).
type LeanOf = Arc<dyn Fn(f64, f64) -> Result<Option<i64>> + Send + Sync>;
/// What reads every work an area's camera regions may ask for (`Field.lean_read`).
type ReadWorks = Arc<dyn Fn() -> Result<()> + Send + Sync>;

/// What the reader asks of Sun's walls: `SunWalls`, or a stand-in in a test (Python's tests hand
/// it any object with these two methods).
pub trait Walls {
    /// Start reading the area's walls, so the first P in it does not wait for them.
    fn prefetch(&self, area: i64);
    /// The area's walls with its blocks in these variants, or None where they cannot be read.
    fn area(
        &self,
        area: i64,
        variants: Option<&IndexMap<Block, i64>>,
    ) -> Result<Option<Arc<AreaWalls>>>;
}

impl Walls for SunWalls {
    fn prefetch(&self, area: i64) {
        SunWalls::prefetch(self, area)
    }

    fn area(
        &self,
        area: i64,
        variants: Option<&IndexMap<Block, i64>>,
    ) -> Result<Option<Arc<AreaWalls>>> {
        SunWalls::area_with(self, area, variants)
    }
}

/// A prop's shape: (group, x, z, its class, its data).
type Shaped = (i64, f64, f64, String, Vec<u8>);

/// (zone, area, the player's model, where it stands).
type Where = (i64, i64, i64, (f64, f64));

/// An item's `key`: (category, kind, source, home).
type Key = (String, String, i64, Option<i64>);

/// Where a zone meets each other zone of its area: the cells either side of the line, by the
/// other zone (`line_cells`).
type Lines = IndexMap<i64, Vec<((i64, i64), (i64, i64))>>;

/// A model's head and where it stands, (x, z).
type Standing = (Vec<u8>, (f64, f64));

/// `fieldmap: Callable[[], int]`: the field as the GameManager holds it, 0 while there is none.
pub type Fieldmap = Rc<dyn Fn() -> Result<i64>>;

/// `held: Callable[[], bool]`: whether an event of the game's holds the player.
pub type Held = Rc<dyn Fn() -> Result<bool>>;

/// `holding: Callable[[], bool]`: whether an event of the game's held the player as the chains
/// last read it, with no read of its own.
pub type Holding = Rc<dyn Fn() -> bool>;

/// `works: Callable[[int], int | None]`: the save's event works (`savedata.EventWorks.work`).
pub type Works = Rc<dyn Fn(i64) -> Result<Option<i64>>>;

/// What the sweeps found.
#[derive(Default)]
struct Tracked {
    managers: Vec<i64>,
    states: Vec<i64>,
    actors: IndexMap<i64, String>,
    props: Vec<i64>,
    cameras: Vec<i64>,
    terrains: Vec<i64>,
}

/// The area's things as last seen, by key, in the world's cells (`things`).
#[derive(Default)]
struct Kept {
    items: IndexMap<Key, Interactable>,
    area: Option<i64>,
    /// The balls the last listing found picked up, by key (`ARMED`). A set only tested.
    taken: HashSet<Key>,
}

/// The player's zone and cell, and the people, things and exits around them.
pub struct SunFieldReader {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    fieldmap: Option<Fieldmap>,
    held: Option<Held>,
    /// In a cell so a test can stand one in, as Python's monkeypatches it.
    pub holding: RefCell<Option<Holding>>,
    camera_regions: Option<Arc<dyn CameraSource>>,
    works: Option<Works>,
    clock: Rc<dyn Fn() -> f64>,
    zones: Option<Arc<SunZones>>,
    walls: Option<Rc<dyn Walls>>,
    /// Python looks for `read_each` on the memory it is given and uses it where it has one, as
    /// `ExactCache` does and `RpcMemory` does not; here it is given on its own.
    read_each: Option<ReadEach>,
    tracked: RefCell<Tracked>,
    kept: RefCell<Kept>,
    /// Where each zone of an area meets the others, by (area, zone), once each (`line_cells`).
    lines: RefCell<HashMap<(i64, i64), Lines>>,
    /// Where the props in no collision group stand, as `shapes` last read them.
    loose: RefCell<Vec<(f64, f64)>>,
    /// The groups of the scenes the player is pushed back by, as `shapes` last read them
    /// (`PUSHED_BACK`). A set only tested.
    solid: RefCell<HashSet<i64>>,
    /// The player's y as `where` last read it, None where it is not a number.
    standing_height: Cell<Option<f64>>,
    /// The area and the player's place when last read, to tell a model not yet placed in
    /// an area just loaded (`r#where`).
    stood: Cell<Option<(i64, (f64, f64))>>,
    /// The quarters the camera looked from north at the last poll: every cell said is turned
    /// by it (`camera`).
    turn: Cell<i64>,
    /// Whether a camera's angle has been read: until then no quarter is held, and the first is
    /// the nearest (`quarter`).
    angled: Cell<bool>,
    /// The angle up was turned by at the last poll, None without a camera (`quarter`).
    angle: Cell<Option<f64>>,
    /// The eighths past its quarter up walked at the last poll (`pad.lean`).
    lean: Cell<i64>,
    /// The area's walls the last way was found over, with their sides in buckets and their
    /// navigation mesh, drawn when the first way is looked for: made once an area
    /// (`search`).
    sided: RefCell<Option<(Arc<AreaWalls>, Arc<lattice::Walls>, Arc<Navmesh>)>>,
    /// How wide the ride's body is, the player riding as `where` last read them; None on
    /// foot (`RIDES`).
    ride: Cell<Option<f64>>,
    /// The area's walls the last way ridden was found over, their sides in buckets as a
    /// ride's body keeps off them: made once an area ridden in (`search`).
    rode: RefCell<Option<(Arc<AreaWalls>, Arc<lattice::Walls>)>>,
    /// The walls and the cell the player last stood in a nook of, with the cells their walk
    /// out of it reached (`out`).
    #[allow(clippy::type_complexity)]
    nook: RefCell<Option<(Arc<AreaWalls>, (i64, i64), Vec<(i64, i64)>)>>,
    /// When the angle up is turned by last moved (`TURNED`).
    turned_at: Cell<f64>,
    stood_at: Cell<Option<(f64, f64)>>,
    /// Where the player stood at the last poll, and when that last changed (`WALKING`).
    moved_at: Cell<f64>,
    visit: Cell<Option<(i64, i64)>>,
    /// The area the player was last polled in, whose walls have been asked for.
    area: Cell<Option<i64>>,
    /// Whether the last listing left out a model whose drawable node was not set yet
    /// (`_drawn`).
    unsure: Cell<bool>,
    hidden: bool,
    /// What the shipped table calls a thing by the shared script it runs (`_thing`).
    furniture: IndexMap<i64, String>,
    /// What the shipped table calls a rock by the model it is drawn as (`_rocks`).
    models: IndexMap<i64, String>,
    /// The props' shapes as the last listing's people read them (`_people`).
    shaped: RefCell<Vec<Shaped>>,
    shown: i64,
    place: i64,
    area_number: i64,
    /// A model from its start to where it stands, in one read.
    head: i64,
}

impl SunFieldReader {
    /// `SunFieldReader(memory, names)`: no `zones`, `walls` or `read_each`, and Sun's layout.
    pub fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>) -> Self {
        SunFieldReader::with(memory, names, None, None, None, SUN_LAYOUT)
    }

    /// `memory` should read exactly what it is asked for (`heaps`); `zones` is the ROM's,
    /// without which exits lead nowhere named and things are a cell wide. `fieldmap` gives the
    /// field as the GameManager holds it, 0 while there is none (`anchors.SunAnchors.fieldmap`),
    /// tried before the states a sweep found; `held` whether an event of the game's holds the
    /// player (`anchors.SunAnchors.held`), and `holding` the same as the chains last read it,
    /// with no read of its own (`anchors.SunAnchors.holding`); `cameras` the ROM's camera
    /// regions, without which each leg of a way is said by the camera now; `works` the save's
    /// event works (`savedata.EventWorks.work`), read as P lays out a way, without which every
    /// crossing is crossed; `clock` times the camera's turns and the player's steps
    /// (`Field.camera_settling`).
    ///
    /// `read_each` is `memory`'s own where it has one (see the field). Hidden items off
    /// (`with_hidden` says otherwise).
    pub fn with(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        zones: Option<Arc<SunZones>>,
        walls: Option<Rc<dyn Walls>>,
        read_each: Option<ReadEach>,
        layout: VersionLayout,
    ) -> Self {
        SunFieldReader::with_hidden(memory, names, zones, walls, read_each, layout, HIDDEN_OFF)
    }

    /// `with`, and `hidden_items` the setting `[pa3ds.extras] hidden_items`.
    #[allow(clippy::too_many_arguments)]
    pub fn with_hidden(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        zones: Option<Arc<SunZones>>,
        walls: Option<Rc<dyn Walls>>,
        read_each: Option<ReadEach>,
        layout: VersionLayout,
        hidden_items: &str,
    ) -> Self {
        SunFieldReader::with_furniture(
            memory,
            names,
            zones,
            walls,
            read_each,
            layout,
            hidden_items,
            IndexMap::new(),
            IndexMap::new(),
            None,
            None,
            None,
            None,
            None,
            Rc::new(py::time::monotonic),
        )
    }

    /// `with_hidden`, and `furniture` the shipped table's names for a thing by the shared script
    /// it runs, `models` its names for a rock by the model it is drawn as, `fieldmap`, `held`,
    /// `holding`, `cameras`, `works` and `clock` (`py::time::monotonic` in Python's default).
    #[allow(clippy::too_many_arguments)]
    pub fn with_furniture(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        zones: Option<Arc<SunZones>>,
        walls: Option<Rc<dyn Walls>>,
        read_each: Option<ReadEach>,
        layout: VersionLayout,
        hidden_items: &str,
        furniture: IndexMap<i64, String>,
        models: IndexMap<i64, String>,
        fieldmap: Option<Fieldmap>,
        held: Option<Held>,
        holding: Option<Holding>,
        cameras: Option<Arc<dyn CameraSource>>,
        works: Option<Works>,
        clock: Rc<dyn Fn() -> f64>,
    ) -> Self {
        // A move model's fields from +0x2f4 on are where its version keeps them
        // (`sm.VersionLayout`).
        let (shown, place) = (layout.model_shown, layout.model_place);
        SunFieldReader {
            // An Extra (ADR-0017): Sun has no Dowsing Machine and no sea floor, so its hidden items
            // are listed only where every one is asked for.
            hidden: hidden_items == HIDDEN_ALL,
            furniture,
            models,
            shaped: RefCell::new(Vec::new()),
            shown,
            place,
            area_number: layout.area_number,
            head: place + PLACE_SIZE,
            memory,
            names,
            fieldmap,
            held,
            holding: RefCell::new(holding),
            camera_regions: cameras,
            works,
            clock,
            zones,
            walls,
            read_each,
            tracked: RefCell::new(Tracked::default()),
            kept: RefCell::new(Kept::default()),
            lines: RefCell::new(HashMap::new()),
            loose: RefCell::new(Vec::new()),
            solid: RefCell::new(HashSet::new()),
            standing_height: Cell::new(None),
            stood: Cell::new(None),
            turn: Cell::new(0),
            angled: Cell::new(false),
            angle: Cell::new(None),
            lean: Cell::new(0),
            sided: RefCell::new(None),
            ride: Cell::new(None),
            rode: RefCell::new(None),
            nook: RefCell::new(None),
            turned_at: Cell::new(f64::NEG_INFINITY),
            stood_at: Cell::new(None),
            moved_at: Cell::new(f64::NEG_INFINITY),
            visit: Cell::new(None),
            area: Cell::new(None),
            unsure: Cell::new(false),
        }
    }

    /// Take in what a sweep found. A sweep of the blocks just allocated says what is new and
    /// nothing of what is gone, so what it found is added to what is known; every object is
    /// checked for its class before it is read.
    pub fn track(&self, found: &Found) {
        let mut tracked = self.tracked.borrow_mut();
        let Tracked {
            managers,
            states,
            actors,
            props,
            cameras,
            terrains,
        } = &mut *tracked;
        let mut known: [(&str, &mut Vec<i64>); 5] = [
            (MANAGER, managers),
            (STATE, states),
            (PROP, props),
            (camera::CLASS, cameras),
            (TERRAIN, terrains),
        ];
        if !found.partial {
            actors.clear();
            for (_name, kept) in known.iter_mut() {
                kept.clear();
            }
        }
        for (&address, name) in &found.heap {
            if ACTORS.contains(&name.as_str()) {
                actors.insert(address, name.clone());
            }
        }
        for (name, kept) in known.iter_mut() {
            let new: Vec<i64> = found
                .of(&[*name])
                .into_iter()
                .filter(|at| !kept.contains(at))
                .collect();
            kept.extend(new);
        }
    }

    /// The player's model and the zone, as the last poll read them.
    pub fn visit(&self) -> Option<(i64, i64)> {
        self.visit.get()
    }

    /// Whether the last listing left out a model it could not yet tell drawn or hidden: list
    /// again soon.
    pub fn unsure(&self) -> bool {
        self.unsure.get()
    }

    /// The player's zone and cell, or None while the field is not up.
    pub fn poll(&self) -> Result<Option<Field>> {
        let Some((zone, area, player, (x, z))) = self.r#where()? else {
            return Ok(None);
        };
        // Turned here alone: the ground and the listing are given a cell this poll turned. Turned
        // again as they read the field, with the camera swinging round as Hau ran up on Route 1,
        // they were turned otherwise than the player's cell, and a way found from it said
        // "831 north" after 224 s (us_meeting_hau).
        let now = (self.clock)();
        let angle = self.angle.get();
        self.turn.set(self.quarter(self.turn.get())?);
        if let Some(turned_to) = self.angle.get()
            && match angle {
                None => true,
                Some(angle) => remainder(turned_to - angle, TAU)?.abs() > TURNED,
            }
        {
            self.turned_at.set(now);
        }
        // The camera rests anywhere, and the pad walks eight ways: every way is said by the one
        // walking nearest it, and a bearing along the pad's own ways at the camera's angle.
        let past = match self.angle.get() {
            None => 0.0,
            Some(angle) => pad::past(angle, self.turn.get()),
        };
        self.lean.set(pad::lean(past, Some(self.lean.get()))?);
        pathfind::leaning(self.lean.get(), Some(past));
        // A warp is a new area, or the player's model built again: Route 1's two zones are one
        // area, and walking from one to the other left the way home as though through a door
        // (sun_6.ctm, 2026-09-26).
        self.visit.set(Some((player, area)));
        if Some(area) != self.area.get()
            && let Some(walls) = &self.walls
        {
            self.area.set(Some(area));
            walls.prefetch(area);
        }
        let height = self.height(player)?;
        if self.stood_at.get() != Some((x, z)) {
            self.stood_at.set(Some((x, z)));
            self.moved_at.set(now);
        }
        let walking = now - self.moved_at.get() < WALKING;
        let turning = now - self.turned_at.get() < STILL;
        let (turn, lean) = (self.turn.get(), self.lean.get());
        let leaner = self.leaner(zone, area, height);
        let (lean_of, lean_read) = match leaner {
            None => (None, None),
            Some((lean_of, read)) => (Some(lean_of), Some(LeanRead(read))),
        };

        let lean_at = lean_of.clone().map(|lean_of| {
            LeanAt(Arc::new(move |cell| {
                let (east, south) = unturned(cell, turn);
                lean_of((east as f64 + 0.5) * CELL, (south as f64 + 0.5) * CELL)
            }))
        });

        let lean_here = {
            let lean_of = lean_of.clone();
            // Held, the pad keeps the angle it set off with, whatever the camera does: the next
            // key walks by where the regions have eased it to.
            LeanHere(Arc::new(move || match &lean_of {
                Some(lean_of) if walking => lean_of(x, z),
                _ => Ok(None),
            }))
        };

        let camera_settling = CameraSettling(Arc::new(move || {
            // Standing still, the pad follows the camera: turning where the regions do not say it
            // is easing to, a scene or the regions not known, P waits for it.
            Ok(turning
                && !walking
                && match &lean_of {
                    None => true,
                    Some(lean_of) => lean_of(x, z)? != Some(lean),
                })
        }));

        // A key waits out the models the last listing could not yet tell drawn or hidden, as it
        // waits for gen 6's to be set up (`Field.settling`). The bearing is the eighth the ways
        // are said by, which a way being walked is said again by as it changes; none while an
        // event holds the player, its camera cutting from one speaker to the next in a scene.
        let held = self
            .holding
            .borrow()
            .as_ref()
            .is_some_and(|holding| holding());
        let eighth = py::modulo(turn * 2 + lean, pathfind::EIGHTHS.len() as i64);
        let at = turned(cell(x, z)?, self.turn.get());
        Ok(Some(Field {
            height,
            climb: Some(WALK_UP as f64),
            settling: self.unsure.get(),
            bearing: if held {
                None
            } else {
                Some((eighth * 45) as f64)
            },
            lean_at,
            lean_here: Some(lean_here),
            lean_read,
            camera_settling: Some(camera_settling),
            ..Field::new(zone, at)
        }))
    }

    /// Where the camera's regions say the pad's up will walk at a place of the world's, in
    /// eighths past the quarter of this poll (`Field.lean_at`): kept to the lean now while the
    /// angle is within its hysteresis, so a way under one camera says one key. Each work a
    /// region asks for is read once a press. With it, what reads every work the area's regions
    /// may ask for, called on the main loop before P's thread asks (`Field.lean_read`). The
    /// player's height stands in for the place's, choosing between regions one above the
    /// other.
    fn leaner(&self, zone: i64, area: i64, height: Option<f64>) -> Option<(LeanOf, ReadWorks)> {
        let (Some(cameras), Some(zones)) = (&self.camera_regions, &self.zones) else {
            return None;
        };
        let (cameras, zones) = (cameras.clone(), zones.clone());
        let (turn, lean) = (self.turn.get(), self.lean.get());
        // Python's `functools.cache(cameras.works)`.
        let works = {
            let cameras = cameras.clone();
            let known: SyncRefCell<HashMap<i64, Option<i64>>> = SyncRefCell::new(HashMap::new());
            Arc::new(move |number: i64| -> Result<Option<i64>> {
                let held = known.borrow().get(&number).copied();
                if let Some(held) = held {
                    return Ok(held);
                }
                let held = cameras.works(number)?;
                known.borrow_mut().insert(number, held);
                Ok(held)
            })
        };

        let lean_of: LeanOf = {
            let (cameras, works) = (cameras.clone(), works.clone());
            Arc::new(move |x, z| -> Result<Option<i64>> {
                let Some(regions) = cameras.regions(area)? else {
                    return Ok(None);
                };
                let angle = regions.angle(
                    x,
                    z,
                    height,
                    &*works,
                    cameras.default(&zones.rows, zone).as_ref(),
                )?;
                Ok(match angle {
                    None => None,
                    Some(angle) => Some(pad::lean(pad::past(angle, turn), Some(lean))?),
                })
            })
        };

        let read: ReadWorks = Arc::new(move || -> Result<()> {
            let regions = cameras.regions(area)?;
            for view in regions.iter().flat_map(|regions| regions.views.iter()) {
                if view.work != 0 {
                    works(view.work)?;
                }
            }
            Ok(())
        });

        Some((lean_of, read))
    }

    /// Whether an event of the game's holds the player (`guide.FieldSource.held`).
    pub fn held(&self) -> Result<bool> {
        match &self.held {
            Some(held) => held(),
            None => Ok(false),
        }
    }

    /// How high a model stands, its y, or None where it is not a number.
    fn height(&self, model: i64) -> Result<Option<f64>> {
        let standing = self.standing(model)?;
        let height = match &standing {
            None => None,
            Some(standing) => Some(f32(&standing.0, self.place + 4)?),
        };
        Ok(height.filter(|height| height.is_finite()))
    }

    /// Where the player can walk in the area loaded, out of the ROM's meshes (`walls`), with
    /// the cells they cannot walk to from where they stand closed: floor runs on under a bed
    /// and a house, walled all round. Nothing is known without the ROM's walls. Always at the
    /// player's own height.
    pub fn ground(&self, r#where: &Field) -> Result<Ground> {
        let found = self.r#where()?;
        let (Some(found), Some(walls)) = (found, &self.walls) else {
            return Ground::of(r#where, Of::default());
        };
        let Some(walls) = walls.area(found.1, Some(&self.variants()?))? else {
            return Ground::of(r#where, Of::default());
        };
        let turn = self.turn.get();
        let standing = unturned(r#where.cell, turn);
        // The whole area is the ground, its other parts' people, doors and gates too: a way may
        // cross into another part and back (ADR-0042).
        let whole = Field {
            interactables: r#where
                .interactables
                .iter()
                .chain(&r#where.beyond)
                .cloned()
                .collect(),
            beyond: Vec::new(),
            ..r#where.clone()
        };
        let r#where = &whole;
        // A gate whose paint is still wet moves nobody: it is pressed A at for its sign alone.
        let wet = self.shut(found.1)?;
        let dried;
        let r#where = if wet.is_empty() {
            r#where
        } else {
            dried = Field {
                interactables: r#where
                    .interactables
                    .iter()
                    .map(|item| {
                        if !item.crosses.is_empty() && wet.contains(&unturned(item.cell, turn)) {
                            Interactable {
                                crosses: Vec::new(),
                                ..item.clone()
                            }
                        } else {
                            item.clone()
                        }
                    })
                    .collect(),
                ..r#where.clone()
            };
            &dried
        };
        // The player's height says which of a cell's floors they are on: a deck over the ground,
        // the top of the hill outside the house or the path below it (spike 120).
        let height = self.height(found.2)?;
        let at = (found.3.0 / CELL, found.3.1 / CELL);
        // The floor past a crossing is the player's too, though no walk reaches it (`cross`),
        // and what the walk out of a nook reaches, which the cells close off (`_out`).
        let mut joined = past(&r#where.interactables, turn);
        joined.extend(self.out(&walls, standing, found.3, height, turn)?);
        let chunks = walls.chunks(
            None,
            0,
            Some(standing),
            turn,
            height,
            Some(at),
            &joined,
        )?;
        let ground = Ground::of(
            r#where,
            Of {
                chunks: chunks.into_iter().map(Arc::new).collect(),
                ..Of::default()
            },
        )?;
        let drawn = self.drawn(found.2, found.1, found.0)?;
        let area = self
            .zones
            .as_ref()
            .and_then(|zones| zones.areas.get(&found.1));
        let rocks: Vec<&Record> = match area {
            None => Vec::new(),
            Some(area) => each(&area.rocks),
        };
        // A pushing puzzle's boulder where it stands now, and its gaps (`zones.BOULDERS`).
        let mut pushed: Vec<(f64, f64)> = match area {
            None => Vec::new(),
            Some(area) => area.gaps.iter().map(|gap| (gap.x, gap.z)).collect(),
        };
        for (_model, head, place) in &drawn {
            if BOULDERS.contains(&u32(head, MODEL_CODE)?) {
                pushed.push(*place);
            }
        }
        let (closed, bodies, broken, shoved) =
            self.prop_cells(standing, found.2, &rocks, &pushed)?;
        let props: IndexSet<(i64, i64)> =
            closed.into_iter().map(|cell| turned(cell, turn)).collect();
        // A story's barrier holds while someone stands in it or beside it, and is open ground
        // once the story has moved them (`walls.BARRIERS`).
        let mut people: HashSet<(i64, i64)> = HashSet::new();
        for &(_model, _, (x, z)) in &drawn {
            let (x, z) = cell(x, z)?;
            for dx in [-1, 0, 1] {
                for dz in [-1, 0, 1] {
                    people.insert((x + dx, z + dz));
                }
            }
        }
        let held: IndexSet<(i64, i64)> = walls
            .barriers
            .iter()
            .filter(|r#box| !r#box.is_disjoint(&people))
            .flat_map(|r#box| r#box.iter().copied())
            .filter(|&cell| cell != standing)
            .map(|cell| turned(cell, turn))
            .collect();
        // ponytail: no cell's height is given the ground, so where a thing's own floor cannot
        // be walked to the way ends on the nearest floor beside it, whatever its height. A
        // thing's height is not its floor's here (a person not yet placed is at 0, an exit at
        // the middle of its box, a shelf 108 over its floor), and checked against the floor's
        // it took real ways away (spike 334); compare the floors beside a thing if one misleads.
        let mut closed = ground.standing.clone();
        closed.extend(props.iter().copied());
        closed.extend(held);
        // A rock's cells are cleared by its ride, which a way with HMs goes through and P's own
        // says is needed (`guide._needs`): the game's name for it stands where ORAS has Rock
        // Smash's (`profile`), and a boulder's and its gap's by Machamp Shove, where ORAS has
        // Strength's.
        let mut cleared: IndexMap<(i64, i64), i64> = IndexMap::new();
        for cell in shoved {
            cleared.insert(turned(cell, turn), STRENGTH);
        }
        for cell in broken {
            cleared.insert(turned(cell, turn), ROCK_SMASH);
        }
        let mut ground = Ground {
            standing: closed,
            reach: REACH,
            stands_off: match self.ride.get() {
                None => 0,
                Some(ride) => py::ceil((ride - lattice::RADIUS) / CELL)?,
            },
            cleared,
            ..ground
        };
        if let Some(zones) = &self.zones
            && zones.parts.contains_key(&found.1)
        {
            // A leg into another part says it, "5 north into Hau'oli City Marina" (ADR-0042).
            let (zones, area) = (zones.clone(), found.1);
            ground.zone_of = Some(Arc::new(move |cell| {
                let (x, z) = unturned(cell, turn);
                zones.parts[&area].zone_at((x as f64 + 0.5) * CELL, (z as f64 + 0.5) * CELL)
            }));
        }
        // A way to a door ends at the place before it, walked there towards the door.
        let mut spots: IndexMap<(i64, i64), (lattice::Point, lattice::Point)> = IndexMap::new();
        if let Some(area) = area {
            for record in area.warps.iter().flatten() {
                if let Some(front) = record.front {
                    spots.insert(
                        turned(cell(front.0, front.1)?, turn),
                        (front, (record.x, record.z)),
                    );
                }
            }
        }
        let search = self.search(
            &walls,
            found.3,
            height,
            turn,
            bodies
                .into_iter()
                .map(|(body, cell)| (body, turned(cell, turn)))
                .collect(),
            props.into_iter().collect(),
            spots,
        )?;
        Ok(match search {
            None => ground,
            Some(search) => Ground {
                search: Some(Arc::new(search)),
                ..ground
            },
        })
    }

    /// The world's cells of the area's crossings the story has not opened yet, by the works
    /// they wait on, read now (`zones.Record.opens`); none where a work is not read. A set only
    /// tested.
    fn shut(&self, area: i64) -> Result<HashSet<(i64, i64)>> {
        let (Some(zones), Some(works)) = (&self.zones, &self.works) else {
            return Ok(HashSet::new());
        };
        let Some(found) = zones.areas.get(&area) else {
            return Ok(HashSet::new());
        };
        // Python's `functools.cache(self._works)`.
        let mut read: HashMap<i64, Option<i64>> = HashMap::new();
        let mut out: HashSet<(i64, i64)> = HashSet::new();
        for record in found.things.iter().flatten() {
            let Some((work, least)) = record.opens else {
                continue;
            };
            let held = match read.get(&work) {
                Some(&held) => held,
                None => {
                    let held = works(work)?;
                    read.insert(work, held);
                    held
                }
            };
            if held.is_some_and(|held| held < least) {
                out.insert(cell(record.x, record.z)?);
            }
        }
        Ok(out)
    }

    /// The way-finding of Sun's own over `walls`, from the player's `place` on the floor
    /// nearest `height`, along the pad's ways as the camera turns them now (`sm.lattice`): round
    /// `bodies`, each with its cell turned, and not round the cells closed for them, `shaped`;
    /// to a door at the place before it, by its cell turned, facing the door (`spots`).
    /// None where no floor is known under the player. For a player on a ride, with the same
    /// lattice over walls that keep its body off them (`RIDES`, `lattice.Search`).
    ///
    /// Where no block of the area holds the player's cell, the floor is their own height, as
    /// the lattice runs the ground on there (`Lattice.under`): beside Hau'oli City's way out to
    /// Route 2, 13 cells of the next area's blocks, there was no search of Sun's, and the
    /// cells' took 14 s each time nothing reached the thing, 29 s to say the way to the
    /// shuttered Shopping Mall and 41 s to a boy in a yard (spike 336).
    fn search(
        &self,
        walls: &Arc<AreaWalls>,
        place: (f64, f64),
        height: Option<f64>,
        turn: i64,
        bodies: Vec<(lattice::Body, (i64, i64))>,
        shaped: HashSet<(i64, i64)>,
        spots: IndexMap<(i64, i64), (lattice::Point, lattice::Point)>,
    ) -> Result<Option<lattice::Search>> {
        let laid = self.laid(walls, place, height, turn)?;
        let navmesh = self
            .sided
            .borrow()
            .as_ref()
            .map(|(_walls, _sides, navmesh)| navmesh.clone());
        let (Some(laid), Some(navmesh)) = (laid, navmesh) else {
            return Ok(None);
        };
        let mut ledges: IndexMap<(i64, i64), Vec<(i64, i64)>> = IndexMap::new();
        for &(before, after) in walls.ledges.values() {
            ledges
                .entry(turned(before, turn))
                .or_default()
                .push(turned(after, turn));
        }
        let mut rider = None;
        if let Some(ride) = self.ride.get() {
            let made = match &*self.rode.borrow() {
                Some((rode, sides)) => !Arc::ptr_eq(rode, walls) || sides.radius != ride,
                None => true,
            };
            if made {
                *self.rode.borrow_mut() = Some((
                    walls.clone(),
                    Arc::new(lattice::Walls::new(&walls.sides, ride)?),
                ));
            }
            let sides = self
                .rode
                .borrow()
                .as_ref()
                .map(|(_walls, sides)| sides.clone())
                .expect("made above");
            rider = Some(lattice::Lattice::new(
                laid.start,
                laid.level,
                laid.up,
                sides,
                laid.under.clone(),
            ));
        }
        Ok(Some(lattice::Search::new(
            laid,
            bodies,
            shaped,
            Arc::new(move |point| Ok(turned(cell(point.0, point.1)?, turn))),
            Arc::new(move |at| centre(unturned(at, turn))),
            turn,
            self.lean.get(),
            ledges,
            Some(navmesh),
            spots,
            rider,
        )))
    }

    /// Sun's lattice over `walls` from the player's `place`, on the floor nearest `height`,
    /// the pad's up as the camera turns it now; None where no floor is known under them
    /// (`_search`).
    fn laid(
        &self,
        walls: &Arc<AreaWalls>,
        place: (f64, f64),
        height: Option<f64>,
        turn: i64,
    ) -> Result<Option<lattice::Lattice>> {
        let at = cell(place.0, place.1)?;
        let mut levels = walls.under(at);
        if let Some(height) = height
            && levels.is_empty()
            && walls.open(at).is_none()
        {
            levels = vec![(py::round(height)?, py::round(height)?)];
        }
        if levels.is_empty() {
            return Ok(None);
        }
        let level = match height {
            None => levels[levels.len() - 1],
            Some(height) => {
                // Python's `max(0.0, low - height, height - high)`, and `min` the first of
                // the least.
                let off = |level: &(i64, i64)| {
                    let mut off = 0.0;
                    for value in [level.0 as f64 - height, height - level.1 as f64] {
                        if value > off {
                            off = value;
                        }
                    }
                    off
                };
                levels
                    .iter()
                    .copied()
                    .reduce(|least, level| {
                        if off(&level) < off(&least) {
                            level
                        } else {
                            least
                        }
                    })
                    .expect("levels is not empty")
            }
        };
        let made = match &*self.sided.borrow() {
            Some((sided, _, _)) => !Arc::ptr_eq(sided, walls),
            None => true,
        };
        if made {
            let sides = Arc::new(lattice::Walls::new(&walls.sides, lattice::RADIUS)?);
            let navmesh = Arc::new(Navmesh::new(walls.clone()));
            *self.sided.borrow_mut() = Some((walls.clone(), sides, navmesh));
        }
        let sides = self
            .sided
            .borrow()
            .as_ref()
            .map(|(_walls, sides, _navmesh)| sides.clone())
            .expect("made above");
        let past = match self.angle.get() {
            None => 0.0,
            Some(angle) => pad::past(angle, turn),
        };
        let under: lattice::Under = {
            let walls = walls.clone();
            Arc::new(move |point| {
                let cell = cell(point.0, point.1)?;
                Ok(walls.open(cell).map(|_open| walls.under(cell)))
            })
        };
        Ok(Some(lattice::Lattice::new(
            place,
            level,
            ((turn * 90) as f64 + past).to_radians(),
            sides,
            under,
        )))
    }

    /// Where the cells put the player in a nook (`AreaWalls.nook`), the open cells Sun's own
    /// walk reaches from their place, as one more group of cells whose pockets are one to them
    /// (`AreaWalls.chunks`); nothing anywhere else.
    ///
    /// Against Route 3's southern wall, by its path to Route 1, the player's pocket was three
    /// cells, and with every other closed P said "no path" to the route's paths, signs, Berry
    /// tree and items: all but its people, whom a way is found to by their bodies. A few steps
    /// east or north it found them (the save route3_pathfinding_glitch). The walk out went
    /// north through a cell the walls close, and `NOOK_WALK` nodes of it reached 141 cells,
    /// all the route's or the nook's and none of the 495 past the wall beside it, in 20 to
    /// 30 ms; a room that is all a nook is walked whole in less. Kept for the cell stood in:
    /// the ground is asked for at every poll while P guides.
    ///
    /// Only a cell with one floor under it is given: which of two the walk was on, the cell
    /// does not say.
    fn out(
        &self,
        walls: &Arc<AreaWalls>,
        standing: (i64, i64),
        place: (f64, f64),
        height: Option<f64>,
        turn: i64,
    ) -> Result<Vec<Vec<(i64, i64)>>> {
        let at = (place.0 / CELL, place.1 / CELL);
        if !walls.nook(standing, height, Some(at)) {
            return Ok(Vec::new());
        }
        let stale = match &*self.nook.borrow() {
            None => true,
            Some((kept, stood, _cells)) => !Arc::ptr_eq(kept, walls) || *stood != standing,
        };
        if stale {
            let laid = self.laid(walls, place, height, turn)?;
            let cells: RefCell<HashSet<(i64, i64)>> = RefCell::new(HashSet::new());
            // `estimate` cannot raise here, where Python's `_cell` may: the first error is kept
            // and raised once the walk is done.
            let failed: RefCell<Option<py::Error>> = RefCell::new(None);
            let reached = |point: lattice::Point| -> f64 {
                match cell(point.0, point.1) {
                    Ok(cell) => {
                        if walls.open(cell) == Some(true) && walls.under(cell).len() == 1 {
                            cells.borrow_mut().insert(cell);
                        }
                    }
                    Err(error) => {
                        failed.borrow_mut().get_or_insert(error);
                    }
                }
                0.0
            };
            if let Some(laid) = laid {
                laid.search(
                    &[],
                    &|_point| Ok(true),
                    &|_point, _key| Ok(false),
                    &reached,
                    false,
                    &|_point| Ok(Vec::new()),
                    &[],
                    &|_point| Ok(false),
                    &|_point| Ok(Vec::new()),
                    NOOK_WALK,
                )?;
                if let Some(error) = failed.into_inner() {
                    return Err(error);
                }
            }
            let mut sorted: Vec<(i64, i64)> = cells.into_inner().into_iter().collect();
            sorted.sort();
            *self.nook.borrow_mut() = Some((walls.clone(), standing, sorted));
        }
        let nook = self.nook.borrow();
        let cells = &nook.as_ref().expect("kept above").2;
        Ok(if cells.is_empty() {
            Vec::new()
        } else {
            vec![cells.clone()]
        })
    }

    /// The cells a solid prop's body stands in: those whose centre is less than half a cell
    /// from its box or its cylinder, as the walls' cells are closed (`walls`), but for a prop
    /// round the player's own cell, `standing`, which cannot be solid to them; each solid
    /// prop's shape, with the cell its centre is in, as the lattice walks round it (`search`);
    /// those of the cells closed that a prop round one of `rocks` closes (`rock_cells`); and
    /// those a prop round one of the places `pushed` closes, a pushing puzzle's.
    ///
    /// A prop is solid when it is in a scene the player's model is pushed back by, as the game
    /// walks it (`PUSHED_BACK`): the people's bodies and the flower pots. The other groups hold
    /// the range a person is talked to from, the lines of warps, the camera's boxes, and a box
    /// 950 units long across Route 1 that the player had walked into to start Kukui's scene:
    /// taken as solid, they walled the player in at their own door and sent them round Route 1
    /// to get home (sun_6.ctm, 2026-09-26). Until 2026-12-03 the bodies' group was learnt from
    /// a cylinder where a drawn person stood, and until someone was drawn no prop was solid.
    /// Python's `rocks` defaults to none.
    #[allow(clippy::type_complexity)]
    fn prop_cells(
        &self,
        standing: (i64, i64),
        player: i64,
        rocks: &[&Record],
        pushed: &[(f64, f64)],
    ) -> Result<(
        IndexSet<(i64, i64)>,
        Vec<(lattice::Body, (i64, i64))>,
        IndexSet<(i64, i64)>,
        IndexSet<(i64, i64)>,
    )> {
        let shapes = self.shapes(player, rocks)?;
        let mut closed: IndexSet<(i64, i64)> = IndexSet::new();
        let mut bodies: Vec<(lattice::Body, (i64, i64))> = Vec::new();
        for (group, x, z, kind, data) in &shapes {
            if !self.solid.borrow().contains(group) {
                continue;
            }
            let cells = if kind == BOX {
                box_cells(*x, *z, data, CELL / 2.0)?
            } else {
                cylinder_cells(*x, *z, data, CELL / 2.0)?
            };
            let Some(cells) = cells else {
                continue;
            };
            if cells.len() as i64 > PROP_CELLS {
                continue;
            }
            if !cells.contains(&standing) {
                closed.extend(cells);
            }
            let body = body(*x, *z, kind, data)?;
            let at = cell(body.x, body.z)?;
            bodies.push((body, at));
        }
        let mut broken: IndexSet<(i64, i64)> = IndexSet::new();
        for record in rocks {
            broken.extend(self.rock_cells(record.x, record.z, &shapes)?);
        }
        let mut shoved: IndexSet<(i64, i64)> = IndexSet::new();
        for &(x, z) in pushed {
            shoved.extend(self.rock_cells(x, z, &shapes)?);
        }
        let broken = broken
            .into_iter()
            .filter(|cell| closed.contains(cell))
            .collect();
        let shoved = shoved
            .into_iter()
            .filter(|cell| closed.contains(cell))
            .collect();
        Ok((closed, bodies, broken, shoved))
    }

    /// Every prop's shape in a group, as (group, x, z, its class, its data), and the groups
    /// `player`'s model is pushed back by (`solid`). But for the body of one of `rocks` the
    /// game has put out (`PROP_ACTIVE`), a rock broken: read all the same, so that what is
    /// read of the field is the same whether one is. Python's `rocks` defaults to none.
    fn shapes(&self, player: i64, rocks: &[&Record]) -> Result<Vec<Shaped>> {
        let head = self.read(player, self.head)?;
        let mut scenes: Vec<i64> = Vec::new();
        if let Some(head) = &head {
            for at in PUSHED_BACK {
                let scene = u32(head, at)?;
                if scene != 0 {
                    scenes.push(scene);
                }
            }
        }
        self.fetch(&scenes, SCENE_ROOT + 4)?;
        let mut solid: HashSet<i64> = HashSet::new();
        for &scene in &scenes {
            if let Some(root) = self.read(scene, SCENE_ROOT + 4)? {
                solid.insert(u32(&root, SCENE_ROOT)?);
            }
        }
        *self.solid.borrow_mut() = solid;
        let mut shapes: Vec<Shaped> = Vec::new();
        self.loose.borrow_mut().clear();
        let props = self.tracked.borrow().props.clone();
        for prop in props {
            if self.class(prop)?.as_deref() != Some(PROP) {
                continue;
            }
            let Some(head) = self.read(prop, PROP_HEAD)? else {
                continue;
            };
            let (x, z) = (f32(&head, PROP_X)?, f32(&head, PROP_Z)?);
            let group = u32(&head, PROP_SCENE)?;
            if group == 0 {
                self.loose.borrow_mut().push((x, z));
                continue;
            }
            let shape = u32(&head, PROP_SHAPE)?;
            if shape == 0 {
                continue;
            }
            let kind = self.class(shape)?;
            let size = match kind.as_deref() {
                Some(BOX) => Some(BOX_HEAD),
                Some(CYLINDER) => Some(CYLINDER_HEAD),
                _ => None,
            };
            let data = match size {
                None => None,
                Some(size) => self.read(shape, size)?,
            };
            if head[PROP_ACTIVE as usize] == 0
                && rocks
                    .iter()
                    .any(|rock| (rock.x - x).abs() < SAME_PLACE && (rock.z - z).abs() < SAME_PLACE)
            {
                continue;
            }
            if let (Some(kind), Some(data)) = (kind, data) {
                shapes.push((group, x, z, kind, data));
            }
        }
        Ok(shapes)
    }

    /// Whether someone drawn at (x, z) has left the field: their shapes, their body and the
    /// range they are talked to from, are still round them but in no collision group. Kukui
    /// walks off after his catching lesson as the screen fades; his model stayed drawn where he
    /// stopped, and the player walked through his cell (sun_10.ctm, 2026-11-26). Someone whose
    /// shapes no sweep has found yet is still there.
    fn left(&self, x: f64, z: f64, shapes: &[Shaped]) -> bool {
        let near = |sx: f64, sz: f64| (sx - x).abs() < SAME_PLACE && (sz - z).abs() < SAME_PLACE;
        self.loose.borrow().iter().any(|&(sx, sz)| near(sx, sz))
            && !shapes
                .iter()
                .any(|(_group, sx, sz, _kind, _data)| near(*sx, *sz))
    }

    /// Where someone standing at (x, z) is talked to from: the cells of the range the game
    /// gives them, a shape round them in a group of its own beside the bodies', facing any way,
    /// and each cell beside it with the way to face into it. The lottery clerk's in Festival
    /// Plaza reaches over her stall's counter, and the game spoke to her from (65, 99) facing
    /// east, its first cell (66, 99) (spike 318); a Pokémon Center nurse's reaches over hers to
    /// the cell before it, and the game spoke to her there (us_cafe). A range is a cylinder, or
    /// where they have none a box: the café's Old man's runs along his counter, deeper than any
    /// cylinder reaches over (us_cafe). None where no range is known.
    fn talked_from(
        &self,
        x: f64,
        z: f64,
        shapes: &[Shaped],
    ) -> Result<Vec<((i64, i64), Option<&'static str>)>> {
        if self.solid.borrow().is_empty() {
            return Ok(Vec::new());
        }
        // Python's `{CYLINDER: [], BOX: []}`.
        let mut cylinders: Vec<IndexSet<(i64, i64)>> = Vec::new();
        let mut boxes: Vec<IndexSet<(i64, i64)>> = Vec::new();
        for (group, sx, sz, kind, data) in shapes {
            if self.solid.borrow().contains(group)
                || (kind != CYLINDER && kind != BOX)
                || (sx - x).abs() >= SAME_PLACE
                || (sz - z).abs() >= SAME_PLACE
            {
                continue;
            }
            let cells = if kind == CYLINDER {
                cylinder_cells(*sx, *sz, data, 0.0)?
            } else {
                box_cells(*sx, *sz, data, 0.0)?
            };
            if let Some(cells) = cells
                && !cells.is_empty()
                && cells.len() as i64 <= PROP_CELLS
            {
                if kind == CYLINDER {
                    cylinders.push(cells);
                } else {
                    boxes.push(cells);
                }
            }
        }
        let found = if cylinders.is_empty() {
            boxes
        } else {
            cylinders
        };
        // `max(found, key=len)`: the first of the largest.
        let Some(largest) = found.iter().fold(
            None,
            |best: Option<&IndexSet<(i64, i64)>>, cells| match best {
                Some(best) if cells.len() <= best.len() => Some(best),
                _ => Some(cells),
            },
        ) else {
            return Ok(Vec::new());
        };
        let turn = self.turn.get();
        let talk: HashSet<(i64, i64)> = largest.iter().map(|&cell| turned(cell, turn)).collect();
        let mut beside: Vec<((i64, i64), &'static str)> = Vec::new();
        for cell in &talk {
            for (direction, (dx, dz)) in pathfind::STEPS {
                let next = (cell.0 - dx, cell.1 - dz);
                if !talk.contains(&next) {
                    beside.push((next, direction));
                }
            }
        }
        beside.sort();
        beside.dedup();
        let mut cells: Vec<(i64, i64)> = talk.into_iter().collect();
        cells.sort();
        let mut out: Vec<((i64, i64), Option<&'static str>)> = beside
            .into_iter()
            .map(|(cell, direction)| (cell, Some(direction)))
            .collect();
        out.extend(cells.into_iter().map(|cell| (cell, None)));
        Ok(out)
    }

    /// `where` with the people, the things read by facing them and the exits of the field
    /// listed. Outdoors, where the area is more than one zone, those of the player's zone, its
    /// part of the place, alone (ADR-0042): in Hau'oli City's Shopping District a worker in the
    /// Marina was listed (2026-12-06). Each zone it meets is one exit, "path to Hau'oli City
    /// Marina", over the cells of the line between them the player can walk to
    /// (`part_exits`); the rest of the area is `Field.beyond`, for the guide to find.
    pub fn interactables(&self, r#where: &Field) -> Result<Field> {
        let Some((_zone, area, player, at)) = self.r#where()? else {
            return Ok(r#where.clone());
        };
        let mut items = self.people(player, area, r#where.zone)?;
        items.extend(self.things(area, r#where.zone)?);
        items.extend(self.rocks(area, r#where.zone)?);
        let parted = match &self.zones {
            Some(zones) if zones.outdoors(r#where.zone)? => zones.parts.get(&area),
            _ => None,
        };
        let Some(parted) = parted else {
            return Ok(Field {
                interactables: items,
                ..r#where.clone()
            });
        };
        let reach = self.reach(area, r#where.cell, at, &items)?;
        for &zone in parted.zones.keys() {
            items.extend(self.part_exits(area, zone, &reach)?);
        }
        let mut listed: Vec<Interactable> = Vec::new();
        let mut beyond: Vec<Interactable> = Vec::new();
        for item in items {
            let home = match item.home {
                Some(home) => Some(home),
                None => {
                    let (x, z) = unturned(item.cell, self.turn.get());
                    parted.zone_at((x as f64 + 0.5) * CELL, (z as f64 + 0.5) * CELL)
                }
            };
            if home.is_none() || home == Some(r#where.zone) {
                listed.push(item);
            } else {
                beyond.push(item);
            }
        }
        Ok(Field {
            interactables: listed,
            beyond,
            ..r#where.clone()
        })
    }

    /// Whether the player, standing in `cell` (turned) at `at`, can get to a world's cell:
    /// by the area's walls (`AreaWalls.reachable`) and through the crossings of `items`, as
    /// the ground P walks has them (`ground`); every cell where the walls are not read.
    /// Between two of Hau'oli City's gates the walls alone reach no line, and the Marina's
    /// path was "gone" once P had led the player through the first (sun_parts_glitch). No
    /// read of its own: the walls are the area's as `prefetch` read them, every block in its
    /// first variant, and the height the one `where` read.
    /// ponytail: a block the story has changed (Mahalo Trail's Plank Bridge) counts as it first
    /// was; read the variants (`variants`) if a part's line ever crosses one. A gate whose
    /// paint is still wet counts as crossed; read `shut` if a line is ever reached only
    /// through one: Hau'oli City's is walked to from its streets.
    fn reach(
        &self,
        area: i64,
        cell: (i64, i64),
        at: (f64, f64),
        items: &[Interactable],
    ) -> Result<Box<dyn Fn((i64, i64)) -> bool>> {
        let walls = match &self.walls {
            None => None,
            Some(walls) => walls.area(area, None)?,
        };
        let Some(walls) = walls else {
            return Ok(Box::new(|_cell| true));
        };
        let pockets = walls.joined(
            walls.reachable(
                unturned(cell, self.turn.get()),
                self.standing_height.get(),
                Some((at.0 / CELL, at.1 / CELL)),
            ),
            &past(items, self.turn.get()),
        );
        Ok(Box::new(move |cell| {
            walls
                .pockets(cell)
                .iter()
                .any(|(_level, pocket)| pockets.contains(pocket))
        }))
    }

    /// The ways from `zone` into each other zone of the area it meets, one exit each, "path"
    /// as an edge is (ADR-0042): the cells just over the line, in the other zone, where both
    /// sides `reach`. Route 1's line runs from the hill over the road and onto the beach, 294
    /// cells, of which the player on the road reaches 163 (spike 330). None where it reaches
    /// none: the Haina Desert's quarters meet only where walls close both sides.
    fn part_exits(
        &self,
        area: i64,
        zone: i64,
        reach: &dyn Fn((i64, i64)) -> bool,
    ) -> Result<Vec<Interactable>> {
        let known = self.lines.borrow().get(&(area, zone)).cloned();
        let lines = match known {
            Some(lines) => lines,
            None => {
                let lines = self.line_cells(area, zone)?;
                self.lines.borrow_mut().insert((area, zone), lines.clone());
                lines
            }
        };
        let mut others: Vec<(&i64, &Vec<((i64, i64), (i64, i64))>)> = lines.iter().collect();
        others.sort();
        let mut out: Vec<Interactable> = Vec::new();
        for (&other, pairs) in others {
            let mut cells: Vec<(i64, i64)> = pairs
                .iter()
                .filter(|&&(mine, theirs)| reach(mine) && reach(theirs))
                .map(|&(_mine, theirs)| theirs)
                .collect::<HashSet<(i64, i64)>>()
                .into_iter()
                .collect();
            cells.sort_by_key(|cell| (cell.1, cell.0));
            if !cells.is_empty() {
                let shape: Vec<(i64, i64)> = cells
                    .iter()
                    .map(|&cell| turned(cell, self.turn.get()))
                    .collect();
                out.push(Interactable {
                    zone: Some(other),
                    shape: shape.clone(),
                    home: Some(zone),
                    source: place_source(EDGE_SOURCE, other << 16)?,
                    ..Interactable::new("exits", "path", shape[0])
                });
            }
        }
        Ok(out)
    }

    /// Where `zone` meets each other zone of the area (`AreaParts.lines`), each pair's second
    /// cell one whose centre is in the other zone, the first one whose centre is in `zone`.
    fn line_cells(&self, area: i64, zone: i64) -> Result<Lines> {
        let Some(parted) = self.zones.as_ref().and_then(|zones| zones.parts.get(&area)) else {
            return Ok(IndexMap::new());
        };
        let zone_of = |cell: (i64, i64)| {
            parted.zone_at((cell.0 as f64 + 0.5) * CELL, (cell.1 as f64 + 0.5) * CELL)
        };
        let mut out: Lines = IndexMap::new();
        for (other, pairs) in parted.lines(zone, CELL)? {
            let kept: Vec<((i64, i64), (i64, i64))> = pairs
                .into_iter()
                .filter(|&(mine, theirs)| {
                    zone_of(mine) == Some(zone) && zone_of(theirs) == Some(other)
                })
                .collect();
            if !kept.is_empty() {
                out.insert(other, kept);
            }
        }
        Ok(out)
    }

    /// The things, exits and item balls of the area, turned as the pad walks them: those
    /// of the zones loaded now, and outdoors those last seen in the area's other zones and the
    /// ROM's records for the rest.
    ///
    /// The field keeps only the actors of the zone the player is in, and Route 1's two zones
    /// are one area, its line between them walked across without a door: stepping over it, the
    /// thing P was leading to was "gone" (sun_6.ctm, 2026-09-26). What is kept is dropped with
    /// the area, and a thing of a zone loaded now that is no longer there is gone: a ball
    /// picked up.
    fn things(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let live = self.placed(area, zone)?;
        let mut kept = self.kept.borrow_mut();
        if Some(area) != kept.area {
            kept.items = IndexMap::new();
            kept.area = Some(area);
        }
        // A zone's exits, or its things or its balls, are loaded while any of them is: the
        // actors change over a sweep before the field's zone does, and the game keeps some of a
        // zone's actors and not others, so a zone taken as loaded whole had its paths "gone".
        let loaded: HashSet<(String, Option<i64>)> = live
            .iter()
            .map(|item| (item.category.clone(), item.home))
            .collect();
        let keys: HashSet<Key> = live.iter().map(|item| item.key()).collect();
        // A ball picked up keeps its actor, unarmed: kept from before, it would stay listed where
        // it was the last of its zone's balls.
        let Kept { items, taken, .. } = &mut *kept;
        items.retain(|key, item| {
            !taken.contains(key)
                && (keys.contains(key) || !loaded.contains(&(item.category.clone(), item.home)))
        });
        for item in &live {
            kept.items.insert(item.key(), item.clone());
        }
        // Only an outdoor area is one ground. The player's house is an area too, its rooms four
        // zones laid out far apart, and from the porch the other rooms' mats were listed 150 to
        // 330 cells away: indoors, the player's own zone is the map.
        let outdoors = match &self.zones {
            Some(zones) => zones.outdoors(zone)?,
            None => false,
        };
        let shown: IndexMap<Key, Interactable> = if outdoors {
            let mut shown = kept.items.clone();
            let mut seen: HashSet<(String, Option<i64>)> = shown
                .values()
                .map(|item| (item.category.clone(), item.home))
                .collect();
            seen.extend(loaded);
            for item in self.recorded(area, &seen)? {
                shown.entry(item.key()).or_insert(item);
            }
            shown
        } else {
            kept.items
                .iter()
                .filter(|(_key, item)| item.home == Some(zone))
                .map(|(key, item)| (key.clone(), item.clone()))
                .collect()
        };
        let mut out: Vec<Interactable> = Vec::new();
        for item in shown.values() {
            let (first, size) = turned_box(item.cell, item.size, self.turn.get());
            out.push(Interactable {
                cell: first,
                size,
                crosses: item
                    .crosses
                    .iter()
                    .map(|&(lands, height)| (turned(lands, self.turn.get()), height))
                    .collect(),
                pressed_from: item
                    .pressed_from
                    .iter()
                    .map(|&cell| turned(cell, self.turn.get()))
                    .collect(),
                ..item.clone()
            });
        }
        Ok(out)
    }

    pub fn sweep_wanted(&self) -> bool {
        false
    }

    /// (zone, area, the player's model, where it stands), or None.
    fn r#where(&self) -> Result<Option<Where>> {
        let zone_area = self.zone()?;
        let player = self.player()?;
        let (Some(zone_area), Some(player)) = (zone_area, player) else {
            return Ok(None);
        };
        let Some(standing) = self.standing(player)? else {
            return Ok(None);
        };
        // Through a door the area loaded changes before the player's model is placed in it: it
        // stood where it had in the house for two seconds, and everything was said from there,
        // "39 west 219 north" (sun_4.ctm, 2026-09-26). The field is up once it has moved.
        let (area, place) = (zone_area.1, standing.1);
        if let Some(stood) = self.stood.get()
            && area != stood.0
            && place == stood.1
        {
            return Ok(None);
        }
        self.stood.set(Some((area, place)));
        let height = f32(&standing.0, self.place + 4)?;
        self.standing_height.set(if height.is_finite() {
            Some(height)
        } else {
            None
        });
        let ride = u32(&standing.0, MODEL_RIDE)?;
        self.ride.set(
            RIDES
                .iter()
                .find(|&&(model, _)| model == ride)
                .map(|&(_, round)| round),
        );
        Ok(Some((zone_area.0, area, player, place)))
    }

    /// The quarters from north the camera looks now (`camera`), north without one; `current`
    /// while the camera has no angle yet. Its angle is kept (`angle`).
    fn quarter(&self, current: i64) -> Result<i64> {
        let cameras = self.tracked.borrow().cameras.clone();
        for translator in cameras {
            if self.class(translator)?.as_deref() != Some(camera::CLASS) {
                continue;
            }
            let Some(head) = self.read(translator, camera::HEAD)? else {
                continue;
            };
            if u32(&head, camera::SET)? == 0 {
                return Ok(current);
            }
            // The quarter held keeps until the camera looks well past its edge, but none is held
            // before a first angle: started on Route 1 with the camera 50 degrees west of north,
            // P said "9 north" and the stick walked the player into the boulders west (spike 317).
            let held = if self.angled.get() {
                Some(current)
            } else {
                None
            };
            self.angled.set(true);
            let angle = f32(&head, camera::ANGLE)?;
            self.angle.set(Some(angle));
            return quarter(angle, held);
        }
        self.angle.set(None);
        Ok(0)
    }

    /// The variant each map block loaded is in, by its place in the area's block table: P
    /// led across the Plank Bridge the story had broken, its blocks read whole (spike 317).
    fn variants(&self) -> Result<IndexMap<Block, i64>> {
        let mut variants: IndexMap<Block, i64> = IndexMap::new();
        let terrains = self.tracked.borrow().terrains.clone();
        for block in terrains {
            if self.class(block)?.as_deref() != Some(TERRAIN) {
                continue;
            }
            let head = self.read(block, TERRAIN_HEAD)?;
            if let Some(head) = head {
                variants.insert(
                    (u32(&head, TERRAIN_X)?, u32(&head, TERRAIN_Z)?),
                    u16(&head, TERRAIN_VARIANT)?,
                );
            }
        }
        Ok(variants)
    }

    /// The zone and the area loaded: the field the GameManager holds, else the first state a
    /// sweep found that leads to one. A map loaded in the field's own run, as Kukui walks the
    /// player on towards Iki Town, builds another state, and until a sweep found it the keys
    /// said "no map" for 13 s (us_getting_starter).
    fn zone(&self) -> Result<Option<(i64, i64)>> {
        let mut fields: Vec<i64> = match &self.fieldmap {
            None => Vec::new(),
            Some(fieldmap) => vec![fieldmap()?],
        };
        let states = self.tracked.borrow().states.clone();
        for state in states {
            if self.class(state)?.as_deref() != Some(STATE) {
                continue;
            }
            if let Some(link) = self.read(state + STATE_FIELD, 4)? {
                fields.push(u32(&link, 0)?);
            }
        }
        for field in fields {
            let head = if field != 0 { self.field(field)? } else { None };
            let Some(head) = head else {
                continue;
            };
            let zone = u16(&head, FIELD_ZONE)?;
            let area_link = u32(&head, FIELD_AREA)?;
            let area = if area_link != 0 {
                self.read(area_link + self.area_number, 4)?
            } else {
                None
            };
            if zone < ZONES
                && let Some(area) = area
                && u16(&area, 0)? < AREAS
            {
                return Ok(Some((zone, u16(&area, 0)?)));
            }
        }
        Ok(None)
    }

    /// The field's head. It is in heap 0x21, whose own blocks a walk does not read; until
    /// 2026-11-29 it was read only where its block's header, 0x30 before it, said 'UD' and a
    /// small block that held the head (sun_4.ctm, 2026-09-26).
    fn field(&self, at: i64) -> Result<Option<Vec<u8>>> {
        self.read(at, FIELD_HEAD)
    }

    fn player(&self) -> Result<Option<i64>> {
        let managers = self.tracked.borrow().managers.clone();
        for manager in managers {
            if self.class(manager)?.as_deref() != Some(MANAGER) {
                continue;
            }
            let Some(slots) = self.read(manager, MANAGER_SLOTS)? else {
                continue;
            };
            let player = u32(&slots, MANAGER_PLAYER)?;
            if self.class(player)?.as_deref() == Some(PLAYER) {
                return Ok(Some(player));
            }
        }
        Ok(None)
    }

    /// Every model standing on the field but the player's: its model code names it, and a
    /// trainer is the area's trainer record of the number the model keeps (`MODEL_NUMBER`),
    /// drawn as the same model, which names that one alone (`Interactable.own`). By the number
    /// and not by where they stand: a trainer who walks about, looked for within a cell of
    /// their record's place, lost their name a step off it, and P its way to them.
    fn people(&self, player: i64, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let trainers: Vec<&Record> = match found {
            None => Vec::new(),
            Some(found) => found.trainers.iter().flatten().collect(),
        };
        let mut out: Vec<Interactable> = Vec::new();
        let drawn = self.drawn(player, area, zone)?;
        let rocks = match found {
            None => Vec::new(),
            Some(found) => each(&found.rocks),
        };
        let shapes = self.shapes(player, &rocks)?;
        *self.shaped.borrow_mut() = shapes.clone();
        for (model, head, (x, z)) in drawn {
            if self.left(x, z, &shapes) {
                continue;
            }
            let (code, number) = (u32(&head, MODEL_CODE)?, u32(&head, MODEL_NUMBER)?);
            if BOULDERS.contains(&code) {
                // A pushing puzzle's boulder is a model as a person is, and was listed as one.
                // ponytail: its source is its place, so a name the player gives it is lost once
                // it is pushed; name it by its puzzle's record if a player pushes one.
                out.extend(self.obstacle(code, &self.rock_cells(x, z, &shapes)?, (x, z), zone)?);
                continue;
            }
            let record = trainers.iter().find(|record| {
                record.code == code && record.zone.is_some() && record.number == number
            });
            let height = f32(&head, self.place + 4)?;
            let at = turned(cell(x, z)?, self.turn.get());
            out.push(Interactable {
                code,
                source: model,
                move_model: true,
                height: height.is_finite().then_some(height),
                record: record.and_then(|record| record.zone.map(|zone| (zone, record.number))),
                talked_from: self.talked_from(x, z, &shapes)?,
                ..Interactable::new("people", "person", at)
            });
        }
        Ok(out)
    }

    /// The area's rocks a ride breaks (`zones.Area.rocks`) that still stand, each over the
    /// cells its body closes: one is listed while a solid prop is round its record's place,
    /// which is what P's way goes round (`prop_cells`). A rock's record outlasts the rock, and
    /// no save has broken one to say what else does. Out of the shapes the listing's people
    /// read (`people`), with no read of its own.
    fn rocks(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let mut out: Vec<Interactable> = Vec::new();
        let Some(found) = found else {
            return Ok(out);
        };
        let shaped = self.shaped.borrow().clone();
        for records in &found.rocks {
            for record in records {
                out.extend(self.obstacle(
                    record.code,
                    &self.rock_cells(record.x, record.z, &shaped)?,
                    (record.x, record.z),
                    record.zone.unwrap_or(zone),
                )?);
            }
        }
        Ok(out)
    }

    /// What stands in the player's way at `place` over `cells`, named by its model (`models`),
    /// or nothing where it closes no cell.
    fn obstacle(
        &self,
        code: i64,
        cells: &IndexSet<(i64, i64)>,
        place: (f64, f64),
        zone: i64,
    ) -> Result<Vec<Interactable>> {
        if cells.is_empty() {
            return Ok(Vec::new());
        }
        let west = cells.iter().map(|&(x, _z)| x).min().expect("cells");
        let north = cells.iter().map(|&(_x, z)| z).min().expect("cells");
        let size = (
            cells.iter().map(|&(x, _z)| x).max().expect("cells") - west + 1,
            cells.iter().map(|&(_x, z)| z).max().expect("cells") - north + 1,
        );
        let (first, size) = turned_box((west, north), size, self.turn.get());
        // Its own cells, not its box: a round rock leaves the box's corners open, and a way to
        // it ended in one, on its far side where the near ones were walled.
        let mut shape: Vec<(i64, i64)> = cells
            .iter()
            .map(|&cell| turned(cell, self.turn.get()))
            .collect();
        shape.sort();
        let kind = self.models.get(&code).map_or("object", String::as_str);
        Ok(vec![Interactable {
            size,
            code,
            source: place_of(FURNITURE_SOURCE, place.0, place.1)?,
            home: Some(zone),
            shape,
            ..Interactable::new(OBSTACLES, kind, first)
        }])
    }

    /// The cells closed by the solid prop round a rock's place (x, z), none where none
    /// stands there: as `prop_cells` closes them.
    fn rock_cells(&self, x: f64, z: f64, shapes: &[Shaped]) -> Result<IndexSet<(i64, i64)>> {
        for (group, sx, sz, kind, data) in shapes {
            if self.solid.borrow().contains(group)
                && (sx - x).abs() < SAME_PLACE
                && (sz - z).abs() < SAME_PLACE
            {
                let cells = if kind == BOX {
                    box_cells(*sx, *sz, data, CELL / 2.0)?
                } else {
                    cylinder_cells(*sx, *sz, data, CELL / 2.0)?
                };
                if let Some(cells) = cells
                    && !cells.is_empty()
                    && cells.len() as i64 <= PROP_CELLS
                {
                    return Ok(cells);
                }
            }
        }
        Ok(IndexSet::new())
    }

    /// Every model on the field but the player's that the game shows or would: its address,
    /// head and place. A model whose drawable node is not set yet is left out, and the field is
    /// `unsure`. Read only in the blocks the last walk found, as until 2026-11-29, every node of
    /// an area just loaded was in blocks not yet swept, and counted as drawn, the starters on
    /// Iki Town's stage, Hau in the lab before he comes in and Rowlet, Cosmog and the other
    /// starters back from the Pokédex were listed as people (sun_getting_starter,
    /// sun_kukui_research_lab).
    fn drawn(&self, player: i64, area: i64, zone: i64) -> Result<Vec<(i64, Vec<u8>, (f64, f64))>> {
        self.unsure.set(false);
        let managers = self.tracked.borrow().managers.clone();
        let mut out: Vec<(i64, Vec<u8>, (f64, f64))> = Vec::new();
        for manager in managers {
            let Some(slots) = self.read(manager, MANAGER_SLOTS)? else {
                continue;
            };
            let mut starts: Vec<i64> = Vec::new();
            for at in (MANAGER_FIRST..MANAGER_SLOTS).step_by(4) {
                starts.push(u32(&slots, at)?);
            }
            self.fetch(&starts, self.head)?;
            let mut standing: Vec<(i64, Vec<u8>, (f64, f64))> = Vec::new();
            for at in (MANAGER_FIRST..MANAGER_SLOTS).step_by(4) {
                let model = u32(&slots, at)?;
                if model == player || self.class(model)?.as_deref() != Some(MODEL) {
                    continue;
                }
                if let Some((head, place)) = self.standing(model)? {
                    standing.push((model, head, place));
                }
            }
            let mut holders: Vec<i64> = Vec::new();
            for (_model, head, _place) in &standing {
                holders.push(u32(head, MODEL_DRAWN)?);
            }
            self.fetch(&holders, HOLDER_SIZE)?;
            // The Python hands `_fetch` a generator, read only where the memory has `read_each`:
            // without it the holders are not read here.
            if self.read_each.is_some() {
                let mut nodes: Vec<i64> = Vec::new();
                for &at in &holders {
                    if let Some(holder) = self.read(at, HOLDER_SIZE)? {
                        nodes.push(u32(&holder, HOLDER_NODE)?);
                    }
                }
                self.fetch(&nodes, NODE_VISIBLE + 4)?;
            }
            let mut seen: Vec<(i64, Vec<u8>, (f64, f64), Option<bool>)> = Vec::new();
            for (model, head, place) in standing {
                let visible = self.visible(&head)?;
                seen.push((model, head, place, visible));
            }
            let mut loaded: Vec<&(i64, Vec<u8>, (f64, f64), Option<bool>)> = Vec::new();
            for one in &seen {
                if u32(&one.1, self.shown)? != 0 {
                    loaded.push(one);
                }
            }
            self.unsure
                .set(loaded.iter().any(|(_, _, _, visible)| visible.is_none()));
            for (model, head, place, visible) in loaded {
                if *visible == Some(true) {
                    out.push((*model, head.clone(), *place));
                }
            }
            // Sun loads a person's model only near the player, and the nurse of a Pokémon Center
            // the game loads in not at all till the player walks in again: someone set visible
            // whose model is not loaded stands there all the same where the area places a person
            // or trainer drawn as them (`_persons_placed`) and gives them a range to be talked to
            // from (us_pokemon_center_pathfinding_glitch). The living room's unseen models have no
            // range (spike 117), and the starters it places for a scene nothing to say ("Rowlet 20
            // east 23 south" in the living room, sun_kukui_research_lab).
            let mut unloaded: Vec<(i64, Vec<u8>, (f64, f64))> = Vec::new();
            for (model, head, place, visible) in &seen {
                if *visible == Some(true) && u32(head, self.shown)? == 0 {
                    unloaded.push((*model, head.clone(), *place));
                }
            }
            let placed = if unloaded.is_empty() {
                Vec::new()
            } else {
                self.persons_placed(area, zone)?
            };
            if !placed.is_empty() {
                let shapes = self.shapes(player, &[])?;
                for (model, head, (x, z)) in unloaded {
                    let code = u32(&head, MODEL_CODE)?;
                    if placed.iter().any(|&(placed_code, px, pz)| {
                        placed_code == code && py::hypot(px - x, pz - z) <= PLACED_REACH
                    }) && !self.talked_from(x, z, &shapes)?.is_empty()
                    {
                        out.push((model, head, (x, z)));
                    }
                }
            }
            return Ok(out);
        }
        Ok(out)
    }

    /// Each person with something to say and each trainer the area's records place in `zone`,
    /// or outdoors in any of its outdoor zones: the model drawn as, and where. The three
    /// starters the living room's records stand beyond its walls for a scene run nothing when
    /// talked to (script 0); a Pokémon Center's nurse runs case 5030.
    fn persons_placed(&self, area: i64, zone: i64) -> Result<Vec<(i64, f64, f64)>> {
        let Some(zones) = &self.zones else {
            return Ok(Vec::new());
        };
        let Some(found) = zones.areas.get(&area) else {
            return Ok(Vec::new());
        };
        let outdoors = zones.outdoors(zone)?;
        let people = found
            .people
            .iter()
            .flatten()
            .filter(|record| record.script != 0);
        let trainers = found.trainers.iter().flatten();
        let mut out: Vec<(i64, f64, f64)> = Vec::new();
        for record in people.chain(trainers) {
            let placed = record.zone == Some(zone)
                || (outdoors
                    && match record.zone {
                        Some(at) => zones.outdoors(at)?,
                        None => false,
                    });
            if placed {
                out.push((record.code, record.x, record.z));
            }
        }
        Ok(out)
    }

    /// Whether a move model's drawable node is set visible, or None where it is not set yet.
    fn visible(&self, head: &[u8]) -> Result<Option<bool>> {
        let holder = self.read(u32(head, MODEL_DRAWN)?, HOLDER_SIZE)?;
        let node = match holder {
            None => None,
            Some(holder) => self.read(u32(&holder, HOLDER_NODE)?, NODE_VISIBLE + 4)?,
        };
        Ok(match node {
            None => None,
            Some(node) => Some(u32(&node, NODE_VISIBLE)? != 0),
        })
    }

    /// A model's head and where it stands, (x, z), or None for a free slot or a place that
    /// is not a number.
    fn standing(&self, model: i64) -> Result<Option<Standing>> {
        let Some(head) = self.read(model, self.head)? else {
            return Ok(None);
        };
        if u32(&head, MODEL_NODE)? == 0 {
            return Ok(None);
        }
        let (x, z) = (f32(&head, self.place)?, f32(&head, self.place + 8)?);
        if !(x.is_finite() && z.is_finite()) {
            return Ok(None);
        }
        // A model is at the world's corner until the area it is in has placed it: walking out of
        // the house, every person was "39 west 219 north" for a listing (sun_4.ctm, 2026-09-26).
        if x == 0.0 && z == 0.0 {
            return Ok(None);
        }
        Ok(Some((head, (x, z))))
    }

    /// The things, exits and item balls the field has built actors for, where their records
    /// put them in the world and as wide as the ROM's shapes say. Two things at one place are
    /// one thing: Iki Town has five of its things twice over, one for each of two scripts. One
    /// over another is two: the stairs' foot and top in Kukui's lab stand on one place, 248
    /// apart, and upstairs the foot's "stairs up" was the one listed.
    fn placed(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let mut said: HashSet<(String, (i64, i64), i64)> = HashSet::new();
        self.kept.borrow_mut().taken = HashSet::new();
        let starts: Vec<i64> = self.tracked.borrow().actors.keys().copied().collect();
        self.fetch(&starts, ACTOR_HEAD)?;
        let mut actors: Vec<(i64, String)> = self
            .tracked
            .borrow()
            .actors
            .iter()
            .map(|(&actor, name)| (actor, name.clone()))
            .collect();
        actors.sort();
        let mut out: Vec<Interactable> = Vec::new();
        for (actor, name) in actors {
            if self.class(actor)?.as_deref() != Some(name.as_str()) {
                continue;
            }
            let Some(head) = self.read(actor, ACTOR_HEAD)? else {
                continue;
            };
            // A zone left tears its balls down, +0x08 cleared with +0x10: neither listed nor taken,
            // so the balls kept from it stay (sun_route_1_zone_line).
            if name == ITEM && u32(&head, ITEM_LIVE)? == 0 {
                continue;
            }
            let taken = name == ITEM && head[ARMED as usize] != 1;
            let (x, y, z) = (
                f32(&head, ACTOR_X)?,
                f32(&head, ACTOR_Y)?,
                f32(&head, ACTOR_Z)?,
            );
            if !(x.is_finite() && y.is_finite() && z.is_finite())
                || said.contains(&(name.clone(), cell(x, z)?, py::round(y)?))
            {
                continue;
            }
            let record = match &self.zones {
                None => None,
                Some(zones) => {
                    let section = match name.as_str() {
                        WARP => sm_zones::WARPS,
                        ITEM => sm_zones::ITEMS,
                        SPOT => sm_zones::SPOTS,
                        _ => sm_zones::THINGS,
                    };
                    zones.record(area, section, x, z)?
                }
            };
            // An actor the loaded area has no record of is the last area's, still there until the
            // next sweep: walking back into the house, Route 1's doors were listed there as six
            // warps (sun_1.ctm, 2026-09-26).
            if self.zones.is_some() && record.is_none() {
                continue;
            }
            let Some(item) = made(
                &name,
                x,
                z,
                record.as_ref(),
                zone,
                self.hidden,
                Some(y),
                &self.furniture,
            )?
            else {
                continue;
            };
            // Only what is listed takes its cell: in Heahea City a thing that runs nothing stands
            // on the cell of one that does, and comes first (`zones.NO_CASE`).
            said.insert((name.clone(), cell(x, z)?, py::round(y)?));
            if taken {
                self.kept.borrow_mut().taken.insert(item.key());
            } else {
                out.push(item);
            }
        }
        Ok(out)
    }

    /// The exits and things the ROM places in the area's zones where the field has built
    /// none of that category's actors, `seen` holding (category, zone) where it has: it builds
    /// only the zone the player is in, and Route 1's two are one ground with a line between
    /// them the player cannot see (sun_7.ctm, 2026-09-26). Item balls are left to their
    /// actors, since a ball in the ROM may have been picked up.
    fn recorded(
        &self,
        area: i64,
        seen: &HashSet<(String, Option<i64>)>,
    ) -> Result<Vec<Interactable>> {
        let found = match &self.zones {
            None => None,
            Some(zones) => zones.areas.get(&area),
        };
        let Some(found) = found else {
            return Ok(Vec::new());
        };
        let mut said: HashSet<(&str, (i64, i64))> = HashSet::new();
        let mut out: Vec<Interactable> = Vec::new();
        let sections = [
            ("exits", WARP, &found.warps),
            ("signs", THING, &found.things),
        ];
        for (category, actor, lists) in sections {
            for records in lists {
                for record in records {
                    let at = cell(record.x, record.z)?;
                    let Some(zone) = record.zone else {
                        continue;
                    };
                    if seen.contains(&(category.to_string(), Some(zone)))
                        || said.contains(&(actor, at))
                    {
                        continue;
                    }
                    if let Some(item) = made(
                        actor,
                        record.x,
                        record.z,
                        Some(record),
                        zone,
                        false,
                        None,
                        &self.furniture,
                    )? {
                        said.insert((actor, at));
                        out.push(item);
                    }
                }
            }
        }
        Ok(out)
    }

    /// The class `address` was built as, read only where Sun keeps its objects.
    fn class(&self, address: i64) -> Result<Option<String>> {
        if heaps::readable(address, 4) {
            self.names.of_object(address)
        } else {
            Ok(None)
        }
    }

    /// Read `size` bytes from each of these starts in one burst, where the memory can, for
    /// the reads after it to be answered from: an area loading answers each read in about 5 ms,
    /// and the listing on arriving on Route 1, a read or two an actor and a model, held polling
    /// up 1.35 s (sun_10.ctm, spike 60).
    fn fetch(&self, starts: &[i64], size: i64) -> Result<()> {
        if let Some(read_each) = &self.read_each {
            let reads: Vec<(i64, i64)> = starts
                .iter()
                .filter(|&&start| heaps::readable(start, size))
                .map(|&start| (start, size))
                .collect();
            read_each(&reads)?;
        }
        Ok(())
    }

    /// These bytes, or None where they are not all where Sun keeps its objects: a pointer not
    /// set yet, or one out of memory since freed.
    fn read(&self, address: i64, size: i64) -> Result<Option<Vec<u8>>> {
        if heaps::readable(address, size) {
            Ok(Some(self.memory.read(address, size)?))
        } else {
            Ok(None)
        }
    }
}

/// What an actor, or a record without one, of the class `name` is, in the world's cells: an
/// exit, a thing or an item ball, as wide as its record's shape, keyed by its
/// cell. A hidden item only where `hidden` asks for them, None otherwise, and None for a thing
/// that runs no case or is Zygarde's (`zones.NO_CASE`, `zones.ZYGARDE`). `height` is the
/// actor's y, and None for a record alone.
#[allow(clippy::too_many_arguments)]
pub(crate) fn made(
    name: &str,
    x: f64,
    z: f64,
    record: Option<&Record>,
    zone: i64,
    hidden: bool,
    height: Option<f64>,
    furniture: &IndexMap<i64, String>,
) -> Result<Option<Interactable>> {
    let at = cell(x, z)?;
    // A crossing is where it stands, not its range: each of a pair has a box six cells wide
    // leaning to its own side, and the way to one is to the cells before it (`cross`).
    let (first, size) = match record {
        Some(record) if !record.crosses.is_empty() => (at, (1, 1)),
        _ => reach(at, record)?,
    };
    // A thing's zone is its record's, not the player's: Route 1's two zones are one area, and
    // walking from one to the other made the thing P led to "gone", and would have lost the name
    // given it (sun_6.ctm, 2026-09-26).
    let home = match record {
        Some(Record {
            zone: Some(zone), ..
        }) => *zone,
        _ => zone,
    };
    if name == WARP {
        // A door is where it stands, not its box: walking into it does nothing, and A opens it
        // from before it, faced; and so every other warp A takes the player through (spike 337).
        let front = record.and_then(|record| record.front);
        let (first, size) = match front {
            Some(_) => (at, (1, 1)),
            None => (first, size),
        };
        return Ok(Some(Interactable {
            size,
            zone: record.and_then(|record| record.leads_to),
            code: record.map_or(0, |record| record.kind),
            source: place_of(WARP_SOURCE, x, z)?,
            home: Some(home),
            height,
            pressed_from: match front {
                None => Vec::new(),
                Some(front) => vec![cell(front.0, front.1)?],
            },
            ..Interactable::new("exits", exit(record), first)
        }));
    }
    if name == ITEM {
        // The field builds an actor for a hidden item too, where nothing is seen: three of the
        // seven beside the house, and P led the player onto one (sun_4.ctm). Hidden items are an
        // extra the game does not show (parity), listed only under the setting.
        if let Some(record) = record
            && record.kind != sm_zones::ITEM_BALL
        {
            if !hidden {
                return Ok(None);
            }
            return Ok(Some(Interactable {
                size,
                code: record.code,
                source: place_of(ITEM_SOURCE, x, z)?,
                home: Some(home),
                height,
                ..Interactable::new("items", HIDDEN_ITEM, first)
            }));
        }
        return Ok(Some(Interactable {
            size,
            code: record.map_or(0, |record| record.code),
            source: place_of(ITEM_SOURCE, x, z)?,
            home: Some(home),
            height,
            ..Interactable::new("items", "item ball", first)
        }));
    }
    // A photo spot is walked onto: R opens the Poké Finder standing on it.
    if name == SPOT {
        return Ok(Some(Interactable {
            size,
            source: place_of(FURNITURE_SOURCE, x, z)?,
            home: Some(home),
            height,
            ..Interactable::new("signs", PHOTO_SPOT, first)
        }));
    }
    // A thing facing which runs nothing, or a Zygarde Cell the game does not show yet, is not
    // worth walking to.
    if let Some(record) = record
        && (record.code == sm_zones::NO_CASE || sm_zones::ZYGARDE.contains(&record.code))
    {
        return Ok(None);
    }
    Ok(Some(Interactable {
        size,
        code: record.map_or(0, |record| record.script),
        source: place_of(FURNITURE_SOURCE, x, z)?,
        home: Some(home),
        height,
        crosses: match record {
            None => Vec::new(),
            Some(record) => record
                .crosses
                .iter()
                .map(|&(to_x, to_y, to_z)| Ok((cell(to_x, to_z)?, to_y)))
                .collect::<Result<_>>()?,
        },
        ..Interactable::new("signs", &thing(record, furniture), first)
    }))
}

/// The world's cells each crossing of `items` puts the player in, one a side of what it
/// stands in: their floors are one to the player (`AreaWalls.joined`). One that puts them in
/// one place alone, an end of Verdant Cavern's tunnel, joins it to where it stands.
pub(crate) fn past(items: &[Interactable], turn: i64) -> Vec<Vec<(i64, i64)>> {
    items
        .iter()
        .filter(|item| !item.crosses.is_empty())
        .map(|item| {
            let own = (item.crosses.len() == 1).then_some(item.cell);
            own.into_iter()
                .chain(item.crosses.iter().map(|&(lands, _height)| lands))
                .map(|cell| unturned(cell, turn))
                .collect()
        })
        .collect()
}

/// What a warp is, in ORAS's words, by its type: a door, the mat out of a building, stairs, or
/// the path into the next area, walked through where no door is. "warp" for a type not seen.
fn exit(record: Option<&Record>) -> &'static str {
    let Some(record) = record else {
        return "warp";
    };
    match record.kind {
        sm_zones::WARP_DOOR => "door",
        sm_zones::WARP_OUT => "way out",
        sm_zones::WARP_EDGE => "path",
        sm_zones::WARP_OPENING => "path",
        sm_zones::WARP_UP => "stairs up",
        sm_zones::WARP_DOWN => "stairs down",
        sm_zones::WARP_HOLE => "hole",
        _ => "warp",
    }
}

/// A signpost as a sign, a Pokémon Center's PC as the PC, a bed as a bed, a thing running one
/// of the game's shared scripts as the shipped table calls it (`names.FURNITURE`), every
/// house's TV one of them, and anything else read by facing it as an object, as ORAS says
/// them.
pub(crate) fn thing(record: Option<&Record>, furniture: &IndexMap<i64, String>) -> String {
    if let Some(record) = record
        && record.script == 0
        && sm_zones::SIGNS.contains(&record.kind)
    {
        return "sign".to_string();
    }
    if let Some(record) = record
        && record.script == 0
        && record.kind == sm_zones::PC
    {
        return PC.to_string();
    }
    if let Some(record) = record
        && sm_zones::BEDS.contains(&record.kind)
    {
        return BED.to_string();
    }
    if let Some(record) = record
        && let Some(said) = furniture.get(&record.code)
    {
        return said.clone();
    }
    "object".to_string()
}

/// A little-endian f32 each four bytes of what `struct.unpack_from` took, as the floats they are.
fn floats(raw: &[u8]) -> Vec<f64> {
    raw.as_chunks::<4>()
        .0
        .iter()
        .map(|word| f32::from_le_bytes(*word) as f64)
        .collect()
}

/// The cells within `margin`, half a cell, of a box shape round (x, z), or None for one
/// that is not a number. Python's `margin` defaults to `CELL / 2`.
fn box_cells(x: f64, z: f64, data: &[u8], margin: f64) -> Result<Option<IndexSet<(i64, i64)>>> {
    let values = floats(&binary::take::<48>(data, SHAPE_X)?);
    if !values.iter().all(|value| value.is_finite()) {
        return Ok(None);
    }
    let (cx, cz) = (x + values[0], z + values[2]);
    let axes = [(values[3], values[5]), (values[6], values[8])];
    let halves = [values[9] + margin, values[10] + margin];
    let reach = py::hypot(halves[0], halves[1]);
    if reach > CELL * PROP_CELLS as f64 {
        return Ok(None);
    }
    let mut out: IndexSet<(i64, i64)> = IndexSet::new();
    let (low, high) = (
        py::floor((cx - reach) / CELL)?,
        py::floor((cx + reach) / CELL)?,
    );
    for gx in low..=high {
        let (low, high) = (
            py::floor((cz - reach) / CELL)?,
            py::floor((cz + reach) / CELL)?,
        );
        for gz in low..=high {
            let (dx, dz) = ((gx as f64 + 0.5) * CELL - cx, (gz as f64 + 0.5) * CELL - cz);
            if axes
                .iter()
                .zip(halves.iter())
                .all(|(&(ax, az), &half)| (dx * ax + dz * az).abs() < half)
            {
                out.insert((gx, gz));
            }
        }
    }
    Ok(Some(out))
}

/// The cells within `margin`, half a cell, of a cylinder shape round (x, z), or None.
fn cylinder_cells(
    x: f64,
    z: f64,
    data: &[u8],
    margin: f64,
) -> Result<Option<IndexSet<(i64, i64)>>> {
    let values = floats(&binary::take::<16>(data, SHAPE_X)?);
    let (ox, _oy, oz, radius) = (values[0], values[1], values[2], values[3]);
    if !(ox.is_finite() && oz.is_finite() && radius.is_finite()) || radius > CELL * 20.0 {
        return Ok(None);
    }
    let (cx, cz, reach) = (x + ox, z + oz, radius + margin);
    let mut out: IndexSet<(i64, i64)> = IndexSet::new();
    let (low, high) = (
        py::floor((cx - reach) / CELL)?,
        py::floor((cx + reach) / CELL)?,
    );
    for gx in low..=high {
        let (low, high) = (
            py::floor((cz - reach) / CELL)?,
            py::floor((cz + reach) / CELL)?,
        );
        for gz in low..=high {
            if py::hypot((gx as f64 + 0.5) * CELL - cx, (gz as f64 + 0.5) * CELL - cz) < reach {
                out.insert((gx, gz));
            }
        }
    }
    Ok(Some(out))
}

/// Every record of an area's parts, one list each zone's (`zones.Area.rocks`).
fn each(parts: &[Vec<Record>]) -> Vec<&Record> {
    parts.iter().flatten().collect()
}

/// A prop's shape round (x, z) as the lattice walks round it: its box or its cylinder, whose
/// numbers `box_cells` and `cylinder_cells` have found finite.
fn body(x: f64, z: f64, kind: &str, data: &[u8]) -> Result<lattice::Body> {
    if kind == BOX {
        let values = floats(&binary::take::<48>(data, SHAPE_X)?);
        return Ok(lattice::Body {
            axes: Some(((values[3], values[5]), (values[6], values[8]))),
            halves: (values[9], values[10]),
            ..lattice::Body::new(x + values[0], z + values[2], 0.0)
        });
    }
    let values = floats(&binary::take::<16>(data, SHAPE_X)?);
    let (ox, _oy, oz, radius) = (values[0], values[1], values[2], values[3]);
    Ok(lattice::Body::new(x + ox, z + oz, radius))
}

/// The middle of a cell of the world, in world units.
fn centre(cell: (i64, i64)) -> (f64, f64) {
    ((cell.0 as f64 + 0.5) * CELL, (cell.1 as f64 + 0.5) * CELL)
}

/// The first cell and the size of what a record's shape covers, or the actor's own cell.
fn reach(at: (i64, i64), record: Option<&Record>) -> Result<((i64, i64), (i64, i64))> {
    let Some(shape) = record.and_then(|record| record.shape.as_ref()) else {
        return Ok((at, (1, 1)));
    };
    let (west, north) = cell(shape.west, shape.north)?;
    let (east, south) = cell(shape.east, shape.south)?;
    Ok(((west, north), (east - west + 1, south - north + 1)))
}

/// The source a place at (x, z) is keyed by, a name given it among them: its kind's tag over
/// its cell, `x << 16 | z`. A record's place and its actor's are the same floats, so the ROM's
/// records key what the field lists.
pub fn place_of(kind: i64, x: f64, z: f64) -> Result<i64> {
    let cell = cell(x, z)?;
    place_source(kind, (cell.0 & 0xFFFF) << 16 | cell.1 & 0xFFFF)
}

fn cell(x: f64, z: f64) -> Result<(i64, i64)> {
    Ok((py::floor(x / CELL)?, py::floor(z / CELL)?))
}
