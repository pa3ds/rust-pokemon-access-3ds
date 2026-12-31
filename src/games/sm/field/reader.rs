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
//! 317). The exceptions are steps on what the game draws, a teleporter's panel, the altar's platform
//! and the Pokémon League's, listed out of the ROM's records while their work arms them
//! (`SunFieldReader._teleporters`, `_platforms`), and a boutique's fitting room, listed always
//! (`_fitting_rooms`).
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
//!   solid only in a scene the player's model is walked against (`props.PUSHED_BACK`).
//! - ADR-0042: outdoors, and in a cave or trail whose zones meet, an area of more than one zone is
//!   listed a zone at a time, each zone it meets one exit, "path", and a leg into another zone
//!   says it (`SunFieldReader.interactables`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncRefCell;
use crate::core::binary::{f32, u16, u32};
use crate::core::config::{HIDDEN_ALL, HIDDEN_OFF};
use crate::core::discovery::Found;
use crate::core::heaps::ReadEach;
use crate::core::memory::Memory;
use crate::core::pathfind;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::field::ground::{Ground, JET, NearFloor, Of, ROCK_SMASH, STRENGTH};
use crate::games::common::field::pad::{self, quarter};
use crate::games::common::field::things::{
    ARROW, ARROW_SOURCE, ARROWS, CameraSettling, Circling, EDGE_SOURCE, FURNITURE_SOURCE, Field,
    Interactable, LeanAt, LeanHere, LeanRead, OBSTACLES, POKEMON, TELEPORTER, WARP_SOURCE,
    WATER_SOURCE, place_source,
};
use crate::games::sm::field::ambush::{self, Ambushes};
use crate::games::sm::field::camera::{self, turned, turned_box, unturned};
use crate::games::sm::field::camera_regions::{CameraSource, circling};
use crate::games::sm::field::castle::{self, Pad, StatueRoom};
use crate::games::sm::field::lattice::{self, cell_of, centre};
use crate::games::sm::field::navmesh::Navmesh;
use crate::games::sm::field::plaza::Plaza;
use crate::games::sm::field::props;
use crate::games::sm::field::pushing::{self, Pushing};
use crate::games::sm::field::walls::STEP as WALK_UP;
use crate::games::sm::field::walls::{
    self, AreaWalls, Block, LAPRAS, MUDSDALE, Point, RADIUS, SunWalls, nearest,
};
use crate::games::sm::field::zones::{
    self as sm_zones, Area, ENCLOSED, OUTDOORS, Record, SunZones, WATER_ROCKS,
};
use crate::games::sm::rom::clothes::Clothes;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::{SUN_LAYOUT, VersionLayout, heaps};
use crate::py::{self, Result};

pub use crate::games::sm::field::lattice::CELL;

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
/// A fishing spot's actor, built from its record (`zones.FISHING`) with the record's place at +0x14
/// as the others' (the decompile's constructor).
pub const FISHING: &str = "N5Field21FieldFishingSpotActorE";
/// A fishing spot, said `kind-fishing-spot`: a pile of rocks in the water, bubbling at times, the
/// only place a rod is cast. The game never names one; its people call them "piles of rocks that
/// have bubbles erupting from them" (story text 608 line 1). Nothing listed them, and a player
/// fished from Lapras at Brooklet Hill not knowing where one was (sun_fishing).
pub const FISHING_SPOT: &str = "fishing spot";
/// What stands still and is drawn, an actor a record of the area's models (`zones.MODELS`):
/// +0x14 f32 x, y, z, the record's place, as the other actors'; +0x10 u8 1 while its model is in
/// the scene, which a model whose flag is set is not put back into as the field loads again;
/// +0x4c -> its record (the decompile's `FieldStaticModelActor`; spike 342).
pub const STATIC: &str = "N5Field21FieldStaticModelActorE";
pub const STATIC_SHOWN: i64 = 0x10;
pub const STATIC_RECORD: i64 = 0x4C;
pub const STATIC_HEAD: i64 = 0x50;
/// A spray of water on Lana's trial's pond, said `kind-spray`, where a Pokémon is: riding into it
/// starts the scene, the first time the fish fleeing and the second a Wishiwashi's battle, and the
/// totem's in its den. Seen, heard as splashing, and in no list, so a player found it by ear over
/// the pond's own sound and the music (sun_brooklet_hill_3). Listed while its model is shown
/// (`STATIC_SHOWN`), the first gone once its Wishiwashi is beaten.
pub const SPRAY: &str = "spray";
/// A square stone platform in a pool at the altar over Vast Poni Canyon, said `kind-platform`,
/// where the player stands to play their flute: "you should stand over there", says Lillie from the
/// one west of it, and a player took six minutes to find it (sun_nebby_story_finale). It is part of
/// the ground's own mesh, so what is listed is the story's step on it.
pub const PLATFORM: &str = "platform";
/// The work and the number of each story step of the Pokémon League's that moves the player to
/// another zone, a round metal plate in the floor, listed as a platform under exits while it is
/// armed: the one in the middle of the hall, which takes them up to the Champion's chamber once the
/// Elite Four are beaten, and the one behind each of the four, which takes them back to the hall once
/// that one is. The only steps of these in Sun's ROM and Ultra Sun's, at the same places; they were
/// in no list (sun_elite4_hala, sun_champion's_chamber).
///
/// A `frozenset`, only tested.
pub const LIFTS: [(i64, i64); 2] = [(0x4038, 5), (0x4001, 2)];
/// The event work the platform's step waits on. No other step of Sun's, Moon's or Ultra Sun's
/// waits on it, and each has the step at one place, twice over, in the altar's two zones
/// (`354_sun_demos.py`'s findings).
pub const PLATFORM_WORK: i64 = 0x4198;
/// A patch of the water Lapras Paddle rides over, said `kind-water` as gen 6's is: seen, and in no
/// list, so a player stumbled round Brooklet Hill's pond looking for where to call Lapras
/// (sun_brooklet_hill_2).
pub const WATER_KIND: &str = "water";
/// The kinds of zone whose water is listed: outdoors, and caves and trails, Seaward Cave's and
/// the totem's den at Brooklet Hill among them, in parts or not. No area of Sun's with water is
/// indoors (`343_sun_brooklet_rom.py kinds`), so a room's listing never waits for its walls.
///
/// A `frozenset`, only tested.
pub const WATERED: [i64; 2] = [OUTDOORS, ENCLOSED];
/// A Pokémon Center's PC, said `kind-PC`: the game never names it where it stands.
pub const PC: &str = "PC";
/// A bed (`zones.BEDS`), said `kind-bed`: the game describes one and never names it.
pub const BED: &str = "bed";
/// A vending machine (`zones.VENDING_MACHINES`), said `kind-vending-machine`: the game never
/// names one, and opens its list of drinks.
pub const VENDING_MACHINE: &str = "vending machine";
/// A hole crawled through on A (`zones.WARP_HOLE`), said `kind-gap`: the game never names one.
/// Not "hole", the word for where a big boulder drops (`HOLE`).
pub const GAP: &str = "gap";
/// A hole of a pushing puzzle (`pushing`), said `kind-hole` as gen 6's are, listed until a boulder
/// fills it.
pub const HOLE: &str = "hole";
/// An item's actor where nothing lies, listed as gen 6 lists what the Dowsing Machine finds.
pub const HIDDEN_ITEM: &str = "hidden item";
/// An item's actor no record of the ROM places: one a broken rock drops, a small speck where the
/// rock stood until it is picked up, the field building it in its list of items dropped (spike 348's
/// sun_sharpedo_jet, a Stardust on Route 15). Said `kind-dropped-item`: the game names it only once
/// it is picked up.
pub const DROPPED_ITEM: &str = "dropped item";
/// A byte, 1 while an item's ball is still on the ground: picking one up set it 0 and left the actor
/// where it was until the zone was next loaded, listed (a Potion on Route 1, 2026-11-26,
/// sun-field.md). A thing's is 1 while the story has it there (`zones.THING_HIDDEN`, spike 370). The
/// three bytes after it are never written (the decompile).
pub const ARMED: i64 = 0x10;
/// A pointer an item's actor holds while its zone is loaded, picked up or not: leaving the zone
/// cleared it with +0x10, and a ball picked up kept it (2026-11-26).
pub const ITEM_LIVE: i64 = 0x08;
/// The actors listed. An item actor is built for each ball in the zone's records: seven on Route
/// 1's second zone in sun_4.ctm, each at its record's place to the bit, those picked up unarmed.
pub const ACTORS: [&str; 5] = [THING, WARP, ITEM, SPOT, FISHING];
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
pub const CLASSES: [&str; 11] = [
    MANAGER,
    STATE,
    THING,
    WARP,
    ITEM,
    SPOT,
    FISHING,
    props::PROP,
    camera::CLASS,
    TERRAIN,
    STATIC,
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
/// What the player's model walks as: 1 on foot, 5 on Tauros, 13 on Mudsdale and 15 on Lapras,
/// from the ride being called to the player getting off (sun_tauros_charge, spike 339;
/// sun_brooklet_hill_3, spike 344; sun_mudsdale_gallop, spike 346).
pub const MODEL_RIDE: i64 = 0x2C;
/// What the player's model walks as on Mudsdale (`MODEL_RIDE`), whose way crosses rough ground
/// (`Ground.galloping`).
pub const GALLOPING: i64 = 13;
/// What the player's model walks as on Machamp (`MODEL_RIDE`, sun_machamp_shove, spike 351).
pub const SHOVING: i64 = 14;
/// A ride's body, in world units round, by what the player's model walks as on it
/// (`MODEL_RIDE`): on Tauros all six of the player's collision shapes are 100 round, and the walls
/// kept the player 100.1 units off them or more at 82 places of 82 (spikes 339 and 340); on
/// Mudsdale the first wall mesh kept it 100.2 off and no nearer, and it rode over rough ground's
/// edge (`walls.MUDSDALE`, spike 346); on Machamp the player stopped 100 units off a boulder's face
/// (spike 351). A ride not here is walked as on foot.
/// ponytail: what the model holds on Stoutland, and how wide it is, is to be read off a save that has
/// it. Lapras is not one: on it the player is only ever on water, whose ways keep its body off the
/// walls (`walls.LAPRAS`).
pub const RIDES: [(i64, f64); 3] = [(5, 100.0), (GALLOPING, MUDSDALE), (SHOVING, SHOVER)];
/// Python's `RIDES[SHOVING]`.
const SHOVER: f64 = 100.0;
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
/// What holds the node of somebody dressed as a player is, as the Festival Plaza's guests are: the
/// game draws their clothes and never the body under them, whose node it sets not visible as it makes
/// it, so the guest Sophocles sends the player to was left out (sun_festival_plaza_tutorial).
pub const DRESSED: &str = "N7poke_3d5model12DressUpModelE";
pub const PARTS: i64 = 14;
pub const PART_NODE: i64 = 0x118;
/// Where a `DRESSED` model keeps the node of each of its parts, 0 for one not worn: drawn while
/// one is, as its vf6 asks them.
pub const PART_SIZE: i64 = 0xD8;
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
/// Cells either way off a path the player may be and still be walking it (`Navigator`): a
/// body a cell and a half across, walked by a stick, not a grid.
pub const SLACK: i64 = 2;
/// Cells out from a thing a path may end (`Ground.reach`): a flower pot's box is 104 units a
/// side round a record of a unit, and the player stood 42 units from its box to check it.
pub const REACH: i64 = 3;
/// Nodes the walk out from the player, or from a thing, looks at for the ground it joins
/// (`SunFieldReader._out`, `_out_to`): about a hundred cells, four nodes each.
/// ponytail: a way out longer than this through cells the walls close reaches no pocket; raise it,
/// at about 20 ms a 400 nodes, if a corridor that narrow turns up.
pub const WALK_OUT: i64 = 400;
/// Nodes the walk out from the first thing on ground the player's does not join looks at
/// (`SunFieldReader._out_to`): 1,431 to 1,817 of them, by the camera's angle, lie between an item
/// ball on Route 14 and the foot of the slope it lies at the top of
/// (us_route14_item_ball_pathfinding_glitch).
pub const WALK_FAR: i64 = 2_000;
/// Where the game keeps someone out of sight for a scene, by zone and cell: Cosmoem behind the
/// chair and the screens of Lusamine's white room, Sun's and the Ultra games', and two of the Ultra
/// Recon Squad behind her bedroom's back wall. Nothing the game keeps of them tells them from people
/// in plain view (sun-field.md), so they are named here, as each is found. A `frozenset` only
/// tested.
pub const PARKED: &[(i64, (i64, i64))] = &[
    (0x118, (43, 8)),
    (0x13C, (4, 3)),
    (0x13C, (6, 3)),
    (0x13D, (43, 8)),
];

thread_local! {
    /// `PARKED` as this thread has it: a test sets it, where Python's monkeypatches the module's
    /// constant, and threads side by side keep their own.
    #[allow(clippy::type_complexity)]
    pub(crate) static PARKED_NOW: Cell<&'static [(i64, (i64, i64))]> = const { Cell::new(PARKED) };
}
/// An item ball's source: `ITEM_SOURCE | x << 16 | z` of its cell, as a thing's is its cell under
/// `FURNITURE_SOURCE`.
pub const ITEM_SOURCE: i64 = 4 << 32;
/// World units an unloaded model may stand from the record that places it, three cells: it is not
/// loaded, so it has not walked.
pub const PLACED_REACH: f64 = 150.0;
/// More zones than Sun has (295): a zone past it is not a zone, and the field is not up.
pub const ZONES: i64 = 0x400;
pub const AREAS: i64 = 0x400;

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

/// `script: Callable[[], int]`: the script the event holding the player runs, 0 for none.
pub type Script = Rc<dyn Fn() -> Result<i64>>;

/// `held: Callable[[], bool]`: whether an event of the game's holds the player.
pub type Held = Rc<dyn Fn() -> Result<bool>>;

/// `holding: Callable[[], bool]`: whether an event of the game's held the player as the chains
/// last read it, with no read of its own.
pub type Holding = Rc<dyn Fn() -> bool>;

/// `works: Callable[[int], int | None]`: the save's event works (`savedata.Save.work`).
pub type Works = Rc<dyn Fn(i64) -> Result<Option<i64>>>;

/// An area's walls with their sides in buckets, and their navigation mesh
/// (`SunFieldReader.search`).
struct Sided {
    walls: Arc<AreaWalls>,
    sides: Arc<walls::Walls>,
    mesh: Arc<Navmesh>,
}

/// An area's walls with their sides in buckets as a ride's body keeps off them
/// (`SunFieldReader.search`).
struct Ridden {
    walls: Arc<AreaWalls>,
    sides: Arc<walls::Walls>,
    /// Whether the ride is Mudsdale, whose body rides over rough ground's edge (`RIDES`).
    galloping: bool,
}

/// Each cell walked out from, with the pad's up then, in degrees, and the cells the walk reached
/// (`SunFieldReader.out_to`).
type WalkedOut = HashMap<((i64, i64), i64), Vec<(i64, i64)>>;

/// Each pocket walked `WALK_FAR` out of, with the pad's up then, in degrees
/// (`SunFieldReader.out_to`).
type WalkedFar = HashSet<(Option<i64>, i64)>;

/// What the sweeps found.
#[derive(Default)]
struct Tracked {
    managers: Vec<i64>,
    states: Vec<i64>,
    actors: IndexMap<i64, String>,
    cameras: Vec<i64>,
    terrains: Vec<i64>,
    statics: Vec<i64>,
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
    script: Option<Script>,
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
    sided: RefCell<Option<Sided>>,
    /// How wide the ride's body is, the player riding as `where` last read them; None on
    /// foot (`RIDES`).
    ride: Cell<Option<f64>>,
    /// Whether the player rides Mudsdale, as `where` last read them (`GALLOPING`).
    galloping: Cell<bool>,
    /// The area's walls the last way ridden was found over, their sides in buckets as a
    /// ride's body keeps off them: made once an area ridden in (`search`).
    rode: RefCell<Option<Ridden>>,
    /// The walls and the cell the player last stood in, with the cells their walk out from
    /// it reached (`out`).
    #[allow(clippy::type_complexity)]
    out_of: RefCell<Option<(Arc<AreaWalls>, (i64, i64), Vec<(i64, i64)>)>>,
    /// The walls things were last walked out from, with each cell walked from with the
    /// pad's up then and the cells the walk reached, and each pocket walked `WALK_FAR` out of
    /// with the pad's up (`out_to`).
    walked: RefCell<Option<(Arc<AreaWalls>, WalkedOut, WalkedFar)>>,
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
    puzzle_aid: bool,
    /// The castle's room of statues last listed, by its zone and the bodies in it
    /// (`_next_step`).
    #[allow(clippy::type_complexity)]
    statues: RefCell<Option<((i64, Vec<lattice::Body>), Rc<StatueRoom>)>>,
    /// The room of statues the player is in, whether they came in by its panel on, and whether
    /// an item ball has been seen lying there (`_next_step`).
    entered: Cell<Option<(i64, bool, bool)>>,
    /// Whether a memory room's tiles were on at the last poll (`lights`).
    showing: Cell<bool>,
    /// The props' shapes as the last listing's people read them (`_people`).
    shaped: RefCell<Vec<props::Shape>>,
    shown: i64,
    place: i64,
    area_number: i64,
    sprays: &'static [i64],
    collected: &'static [i64],
    sparkles: &'static [i64],
    panels: &'static [i64],
    /// The spots a wild Pokémon leaps out at (`_spots`); None without the field.
    ambushes: Option<Ambushes>,
    layout: VersionLayout,
    /// Who the Festival Plaza's people are (`with_plaza`); None without the field, the words or
    /// the clothes.
    plaza: Option<Plaza>,
    /// A model from its start to where it stands, in one read.
    head: i64,
    props: RefCell<props::Props>,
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
    /// event works and flags (`savedata.Save.work`), read as P lays out a way and as an exit the
    /// story places is listed, without which every crossing is crossed and every exit listed;
    /// `clock` times the camera's turns and the player's steps (`Field.camera_settling`).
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
            puzzle_aid: false,
            statues: RefCell::new(None),
            entered: Cell::new(None),
            showing: Cell::new(false),
            shaped: RefCell::new(Vec::new()),
            shown,
            place,
            area_number: layout.area_number,
            sprays: layout.sprays,
            collected: layout.collected,
            sparkles: layout.sparkles,
            panels: layout.panels,
            ambushes: fieldmap.clone().map(|fieldmap| {
                Ambushes::new(
                    {
                        let memory = memory.clone();
                        Rc::new(move |address, size| read_in(&*memory, address, size))
                    },
                    {
                        let names = names.clone();
                        Rc::new(move |address| class_in(&names, address))
                    },
                    fieldmap,
                )
            }),
            layout,
            plaza: None,
            head: place + PLACE_SIZE,
            props: RefCell::new(props::Props::new(
                {
                    let memory = memory.clone();
                    Rc::new(move |address, size| read_in(&*memory, address, size))
                },
                {
                    let read_each = read_each.clone();
                    Rc::new(move |starts: &[i64], size| fetch_in(read_each.as_ref(), starts, size))
                },
                {
                    let names = names.clone();
                    Rc::new(move |address| class_in(&names, address))
                },
                place + PLACE_SIZE,
            )),
            memory,
            names,
            fieldmap,
            script: None,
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
            standing_height: Cell::new(None),
            stood: Cell::new(None),
            turn: Cell::new(0),
            angled: Cell::new(false),
            angle: Cell::new(None),
            lean: Cell::new(0),
            sided: RefCell::new(None),
            ride: Cell::new(None),
            galloping: Cell::new(false),
            rode: RefCell::new(None),
            out_of: RefCell::new(None),
            walked: RefCell::new(None),
            turned_at: Cell::new(f64::NEG_INFINITY),
            stood_at: Cell::new(None),
            moved_at: Cell::new(f64::NEG_INFINITY),
            visit: Cell::new(None),
            area: Cell::new(None),
            unsure: Cell::new(false),
        }
    }

    /// What Team Rocket's Castle's puzzles ask of Python's arguments: `script`, None by default,
    /// the script an event of the game's runs (`anchors.SunAnchors.script`), and `puzzle_aid`,
    /// False, the setting `[pa3ds.extras] puzzle_aid`.
    pub fn with_castle(self, script: Option<Script>, puzzle_aid: bool) -> Self {
        SunFieldReader {
            script,
            puzzle_aid,
            ..self
        }
    }

    /// Python's `text` and `clothes`, None each by default: what the Festival Plaza's people are
    /// told apart by (`plaza`).
    pub fn with_plaza(self, text: Option<Rc<SunText>>, clothes: Option<Rc<Clothes>>) -> Self {
        let (Some(fieldmap), Some(text), Some(clothes)) = (self.fieldmap.clone(), text, clothes)
        else {
            return self;
        };
        let plaza = Plaza::new(
            {
                let memory = self.memory.clone();
                Rc::new(move |address, size| read_in(&*memory, address, size))
            },
            {
                let read_each = self.read_each.clone();
                Rc::new(move |starts: &[i64], size| fetch_in(read_each.as_ref(), starts, size))
            },
            {
                let names = self.names.clone();
                Rc::new(move |address| class_in(&names, address))
            },
            fieldmap,
            text,
            clothes,
            self.layout,
        );
        SunFieldReader {
            plaza: Some(plaza),
            ..self
        }
    }

    /// Take in what a sweep found. A sweep of the blocks just allocated says what is new and
    /// nothing of what is gone, so what it found is added to what is known; every object is
    /// checked for its class before it is read.
    pub fn track(&self, found: &Found) {
        let mut tracked = self.tracked.borrow_mut();
        let mut props = self.props.borrow_mut();
        let Tracked {
            managers,
            states,
            actors,
            cameras,
            terrains,
            statics,
        } = &mut *tracked;
        let mut known: [(&str, &mut Vec<i64>); 6] = [
            (MANAGER, managers),
            (STATE, states),
            (props::PROP, &mut props.found),
            (camera::CLASS, cameras),
            (TERRAIN, terrains),
            (STATIC, statics),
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

    /// The quarters the camera looked from north at the last poll (`camera`).
    pub fn turn(&self) -> i64 {
        self.turn.get()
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
                Some(angle) => pad::remainder(turned_to - angle, TAU)?.abs() > TURNED,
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
            if self.puzzle_aid {
                self.note_way_in(area, zone, (x, z));
            }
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
                let (x, z) = centre((east, south));
                lean_of(x, z)
            }))
        });

        let up_at = move |cell| {
            let (x, z) = centre(unturned(cell, turn));
            Ok(pad::past(circling(x, z)?, turn))
        };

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
        let at = turned(cell_of((x, z))?, self.turn.get());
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
            circling: self
                .camera_regions
                .as_ref()
                .is_some_and(|cameras| cameras.circled() == Some(zone))
                .then(|| Circling(Arc::new(up_at))),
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
        if cameras.circled() == Some(zone) {
            return None;
        }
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
                    cameras.default(&zones, zone).as_ref(),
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
        // and what Sun's own walk out from where they stand reaches, which the cells may close
        // (`_out`).
        let mut joined = past(&r#where.interactables, turn);
        joined.extend(self.out(&walls, standing, found.3, height, turn)?);
        let mine = walls.reachable(standing, height, Some(at));
        joined.extend(self.out_to(&walls, &r#where.interactables, &mine, turn)?);
        let chunks = walls.chunks(None, 0, Some(standing), turn, height, Some(at), &joined)?;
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
        let (shapes, puzzles) = self.shapes(found.2, area, &drawn)?;
        let (closed, bodies, broken) = self.props.borrow().closed(standing, &rocks, &shapes)?;
        let puzzle = puzzles.boulders(turn)?;
        // Python's `shoved` is a `frozenset`; its order reaches only `cleared`'s, only looked up in.
        let mut shoved: IndexSet<(i64, i64)> = puzzle.holes.iter().copied().collect();
        shoved.extend(puzzle.standing.iter().flatten().copied());
        for (x, z) in puzzles.bodies() {
            let cells = self.props.borrow().rock_cells(x, z, &shapes)?;
            shoved.extend(cells.into_iter().map(|cell| turned(cell, turn)));
        }
        let props: IndexSet<(i64, i64)> =
            closed.into_iter().map(|cell| turned(cell, turn)).collect();
        // A story's barrier holds while someone stands in it or beside it, and is open ground
        // once the story has moved them (`walls.BARRIERS`).
        let mut people: HashSet<(i64, i64)> = HashSet::new();
        for &(_model, _, place) in &drawn {
            let (x, z) = cell_of(place)?;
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
        // A thing is walked up to on its own floor where one it is reached from is near its height,
        // and else on any (`Ground.goals`): its height is not always its floor's (a person not yet
        // placed is at 0, an exit at the middle of its box, a shelf 108 over its floor), and held
        // to it with no other, real ways were lost (spike 334).
        // ponytail: a cell with a floor near the thing's height and another over or under it may
        // be come to on the other; hand the search the height if one is ever found so.
        let near_floor: NearFloor = {
            let walls = walls.clone();
            Arc::new(move |cell, height| {
                let floors = walls.floors(unturned(cell, turn));
                (!floors.is_empty()).then(|| {
                    floors.iter().any(|&(low, high)| {
                        ((low - 2 * WALK_UP) as f64) < height
                            && height < (high + 2 * WALK_UP) as f64
                    })
                })
            })
        };
        let mut closed = ground.standing.clone();
        closed.extend(props.iter().copied());
        closed.extend(held);
        closed.extend(shoved.iter().copied());
        // A rock's cells are cleared by its ride, which a way with HMs goes through and P's own
        // says is needed (`guide._needs`): the game's name for it stands where ORAS has Rock
        // Smash's (`profile`), and a boulder's and its hole's by Machamp Shove, where ORAS has
        // Strength's. Rough ground is crossed on Mudsdale, as water is on Lapras (`walls.ROUGH`),
        // and a rock in the water by the Sharpedo Jet, its cells water once it is broken.
        // A boulder or a hole whose solid box is not found yet is in the way by its cells.
        let mut cleared: IndexMap<(i64, i64), i64> = IndexMap::new();
        for cell in shoved {
            cleared.insert(cell, STRENGTH);
        }
        for (cell, code) in broken {
            let by = if WATER_ROCKS.contains(&code) {
                JET
            } else {
                ROCK_SMASH
            };
            cleared.insert(turned(cell, turn), by);
        }
        let mut ground = Ground {
            standing: closed,
            reach: REACH,
            near_floor: Some(near_floor),
            stands_off: match self.ride.get() {
                None => 0,
                Some(ride) => py::ceil((ride - RADIUS) / CELL)?,
            },
            cleared,
            boulders: Arc::new(puzzle),
            shoves: IndexMap::new(),
            rough: walls
                .rough_cells
                .iter()
                .map(|&cell| turned(cell, turn))
                .collect(),
            galloping: self.galloping.get(),
            ..ground
        };
        if let Some(zones) = &self.zones
            && zones.parts.contains_key(&found.1)
        {
            // A leg into another part says it, "5 north into Hau'oli City Marina" (ADR-0042).
            let (zones, area) = (zones.clone(), found.1);
            ground.zone_of = Some(Arc::new(move |cell| {
                let (x, z) = unturned(cell, turn);
                let (x, z) = centre((x, z));
                zones.parts[&area].zone_at(x, z)
            }));
        }
        // A way to a door ends at the place before it, walked there towards the door.
        let mut spots: IndexMap<(i64, i64), (Point, Point)> = IndexMap::new();
        if let Some(area) = area {
            for record in area.warps.iter().chain(&area.things).flatten() {
                if let Some(front) = record.front {
                    spots.insert(turned(cell_of(front)?, turn), (front, (record.x, record.z)));
                }
            }
        }
        // Five units nearer than A works, for a player who stops a little short.
        let mut balls = lattice::Balls::new();
        for record in area.iter().flat_map(|area| each(&area.items)) {
            if record.kind == sm_zones::ITEM_BALL
                && let Some(shape) = &record.shape
            {
                let (x, z) = turned(cell_of((record.x, record.z))?, turn);
                for (way, (dx, dz)) in pathfind::STEPS {
                    balls.insert(
                        ((x - dx, z - dz), way),
                        (
                            (record.x, record.z),
                            (shape.east - shape.west) / 2.0 + RADIUS - 5.0,
                        ),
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
            &puzzles,
            self.pads(found.1, r#where.zone)?,
            balls,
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
                out.insert(cell_of((record.x, record.z))?);
            }
        }
        Ok(out)
    }

    /// Whether the story has a warp or a thing placed now (`zones.Record.when`): the field
    /// builds an actor for one it does not place, and in the world through the altar Vast Poni
    /// Canyon's way on was said to lead to the Altar of the Sunne as it led to the Altar of the
    /// Moone (heard in play). One whose flag or work is not read is.
    fn stands(&self, record: &Record) -> Result<bool> {
        let (Some((number, value)), Some(works)) = (record.when, &self.works) else {
            return Ok(true);
        };
        Ok(works(number)?.is_none_or(|held| held == value))
    }

    /// The way-finding of Sun's own over `walls`, from the player's `place` on the floor nearest
    /// `height`, along the pad's ways as the camera turns them now (`sm.field.lattice`): round
    /// `bodies`, each with its cell turned, and not round the cells closed for them, `shaped`; to a
    /// door at the place before it, by its cell turned, facing the door (`spots`); past the
    /// boulders of `puzzles`, on Machamp once one is pushed; and round `pads`, which the mesh knows
    /// nothing of; and to an item ball as near as A takes it, by the cells beside it (`balls`).
    /// None where no floor is known under the player. For a player on a ride, with the same
    /// lattice over walls that keep its body off them (`RIDES`, `lattice.Search`): on Mudsdale
    /// every wall but rough ground's edge, which it rides over (`AreaWalls.galloped`).
    ///
    /// Where no block of the area holds the player's cell, the floor is their own height, as
    /// the lattice runs the ground on there (`Lattice.under`): beside Hau'oli City's way out to
    /// Route 2, 13 cells of the next area's blocks, there was no search of Sun's, and the
    /// cells' took 14 s each time nothing reached the thing, 29 s to say the way to the
    /// shuttered Shopping Mall and 41 s to a boy in a yard (spike 336).
    ///
    /// Python's `spots`, `pads` and `balls` default to none and `puzzles` to `pushing.NONE`.
    #[allow(clippy::too_many_arguments)]
    fn search(
        &self,
        walls: &Arc<AreaWalls>,
        place: (f64, f64),
        height: Option<f64>,
        turn: i64,
        bodies: Vec<(lattice::Body, (i64, i64))>,
        shaped: HashSet<(i64, i64)>,
        spots: IndexMap<(i64, i64), (Point, Point)>,
        puzzles: &Pushing,
        pads: Vec<Pad>,
        balls: lattice::Balls,
    ) -> Result<Option<lattice::Search>> {
        let laid = self.laid(walls, place, height, turn)?;
        let navmesh = self.sided.borrow().as_ref().map(|sided| sided.mesh.clone());
        let (Some(laid), Some(navmesh)) = (laid, navmesh) else {
            return Ok(None);
        };
        let mut ledges: IndexMap<(i64, i64), Vec<(i64, i64)>> = IndexMap::new();
        let mut boards: IndexMap<(i64, i64), Vec<(i64, i64)>> = IndexMap::new();
        for &(before, after) in walls.ledges.values() {
            ledges
                .entry(turned(before, turn))
                .or_default()
                .push(turned(after, turn));
        }
        for &(land, water) in &walls.shores {
            boards
                .entry(turned(land, turn))
                .or_default()
                .push(turned(water, turn));
            ledges
                .entry(turned(water, turn))
                .or_default()
                .push(turned(land, turn));
        }
        let mut rider = None;
        if let Some(ride) = self.ride.get() {
            rider = Some(lattice::Lattice::new(
                laid.start,
                laid.level,
                laid.up,
                self.ridden(walls, ride, self.galloping.get())?,
                laid.under.clone(),
            ));
        }
        let rocks = puzzles.boulders(turn)?.standing;
        let middles = puzzles.middles(turn)?;
        let shover = if puzzles.standing.is_empty() {
            None
        } else {
            Some(self.ridden(walls, SHOVER, false)?)
        };
        Ok(Some(
            lattice::Search::new(
                laid,
                bodies,
                shaped,
                Arc::new(move |point| Ok(turned(cell_of(point)?, turn))),
                Arc::new(move |at| centre(unturned(at, turn))),
                turn,
                self.lean.get(),
                ledges,
                pads.is_empty().then_some(navmesh as _),
                spots,
                rider,
                boards,
            )
            .with_rocks(rocks, middles, shover)
            .with_pads(pads, balls),
        ))
    }

    /// The area's walls as a ride's body, `ride` round, keeps off them, kept for the last
    /// asked for: built for an area in a tenth of a second.
    fn ridden(
        &self,
        walls: &Arc<AreaWalls>,
        ride: f64,
        galloping: bool,
    ) -> Result<Arc<walls::Walls>> {
        if let Some(rode) = &*self.rode.borrow()
            && Arc::ptr_eq(&rode.walls, walls)
            && rode.sides.radius == ride
            && rode.galloping == galloping
        {
            return Ok(rode.sides.clone());
        }
        let kept = if galloping {
            &walls.galloped
        } else {
            &walls.sides
        };
        let sides = Arc::new(walls::Walls::new(kept, ride)?);
        *self.rode.borrow_mut() = Some(Ridden {
            walls: walls.clone(),
            sides: sides.clone(),
            galloping,
        });
        Ok(sides)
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
        let at = cell_of(place)?;
        let mut levels = walls.under(at);
        if let Some(height) = height
            && levels.is_empty()
            && walls.open(at).is_none()
        {
            levels = vec![(py::round(height)?, py::round(height)?)];
        }
        let Some(level) = nearest(&levels, height.map(|height| (height, height))) else {
            return Ok(None);
        };
        let made = match &*self.sided.borrow() {
            Some(sided) => !Arc::ptr_eq(&sided.walls, walls),
            None => true,
        };
        if made {
            let mut afloat: Vec<(walls::Afloat, Arc<walls::Walls>)> = Vec::new();
            if !walls.waters.is_empty() {
                let held = walls.clone();
                let wet: walls::Afloat =
                    Arc::new(move |p, q| Ok(held.wet(cell_of(p)?) || held.wet(cell_of(q)?)));
                afloat.push((wet, Arc::new(walls::Walls::new(&walls.sides, LAPRAS)?)));
            }
            if !walls.roughs.is_empty() {
                // Mudsdale rides over rough ground's edge only from rough ground to rough ground: a
                // move onto it or off it is stopped by the edge, as a walker is, but for the jumps
                // over it (`AreaWalls.shores`).
                let held = walls.clone();
                let across: walls::Afloat =
                    Arc::new(move |p, q| Ok(held.rough(cell_of(p)?) && held.rough(cell_of(q)?)));
                let held = walls.clone();
                let rough: walls::Afloat =
                    Arc::new(move |p, q| Ok(held.rough(cell_of(p)?) || held.rough(cell_of(q)?)));
                afloat.push((
                    across,
                    Arc::new(walls::Walls::new(&walls.galloped, MUDSDALE)?),
                ));
                afloat.push((rough, Arc::new(walls::Walls::new(&walls.sides, MUDSDALE)?)));
            }
            let sides = Arc::new(walls::Walls::afloat(&walls.sides, RADIUS, afloat)?);
            let mesh = Arc::new(Navmesh::new(walls.clone()));
            *self.sided.borrow_mut() = Some(Sided {
                walls: walls.clone(),
                sides,
                mesh,
            });
        }
        let sides = self
            .sided
            .borrow()
            .as_ref()
            .map(|sided| sided.sides.clone())
            .expect("made above");
        let under: lattice::Under = {
            let walls = walls.clone();
            Arc::new(move |point| {
                let cell = cell_of(point)?;
                Ok(walls.open(cell).map(|_open| walls.under(cell)))
            })
        };
        Ok(Some(lattice::Lattice::new(
            place,
            level,
            self.up(turn).to_radians(),
            sides,
            under,
        )))
    }

    /// Degrees clockwise from north the pad's up walks, the camera's angle at the last poll
    /// with the field's cells turned `turn` quarters.
    fn up(&self, turn: i64) -> f64 {
        (turn * 90) as f64
            + match self.angle.get() {
                None => 0.0,
                Some(angle) => pad::past(angle, turn),
            }
    }

    /// The open cells Sun's own walk reaches from the player's place, as one more group of
    /// cells whose pockets are one to them (`AreaWalls.chunks`).
    ///
    /// Pockets join side to side, and a wall within half a cell of a cell's centre closes it
    /// where a body 37 across walks by, so the cells may cut the player's ground from the rest.
    /// Against Route 3's southern wall, by its path to Route 1, the player's pocket was three
    /// cells, and with every other closed P said "no path" to the route's paths, signs, Berry
    /// tree and items: all but its people, whom a way is found to by their bodies. A few steps
    /// east or north it found them (the save route3_pathfinding_glitch). The walk out went
    /// north through a cell the walls close, and `WALK_OUT` nodes of it reached 141 cells,
    /// all the route's or the nook's and none of the 495 past the wall beside it, in 20 to
    /// 30 ms. It was made only where the player's pockets held 16 cells or fewer, and on Route
    /// 8 they were a strip of 31 joined to the road by a diagonal alone, from which P had no way
    /// to anything (sun_route8_pathfinding_glitch); made from every place, it left Route 8's
    /// places whose walk goes into ground the cells close 61 of 586, from 91, and the most
    /// cells so closed 52, from 1,040 (spike 345's `reach`). Kept for the cell stood in: the
    /// ground is asked for at every poll while P guides.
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
        let stale = match &*self.out_of.borrow() {
            None => true,
            Some((kept, stood, _cells)) => !Arc::ptr_eq(kept, walls) || *stood != standing,
        };
        if stale {
            let laid = self.laid(walls, place, height, turn)?;
            let cells = walk_out(walls, laid, WALK_OUT)?;
            *self.out_of.borrow_mut() = Some((walls.clone(), standing, cells));
        }
        let out_of = self.out_of.borrow();
        let cells = &out_of.as_ref().expect("kept above").2;
        Ok(if cells.is_empty() {
            Vec::new()
        } else {
            vec![cells.clone()]
        })
    }

    /// For each thing whose open cells, or those beside it where it has none, are in none of
    /// the pockets `mine`, the player's (`AreaWalls.reachable`), the open cells Sun's own walk
    /// reaches from the first of them, as `_out` walks out from the player: a group of cells
    /// whose pockets are one to the player where it reaches theirs (`AreaWalls.chunks`).
    ///
    /// An item ball in Wela Volcano Park lies at the north end of a channel at the foot of a
    /// cliff, a cell or two wide and running diagonally across the cells, which cut it into a
    /// dozen pockets of a few cells each; Sun's own walk goes up it from the foot of the slope
    /// beside it. With the channel closed, the way ended on the cliff's top, 3 cells off and 72
    /// units over the ball, and P said the player had arrived (spike 345, the save
    /// volcano_park_pathfinding). The walk from the ball reaches the slope in 400 nodes with
    /// the pad's up 30 degrees west of north, as the camera there has it, but at 14 of 31 ups
    /// from 45 west to 45 east the lattice's nodes fall in none of the channel's narrows and it
    /// stops at the first. Kept for the cell walked from and the pad's up, to the degree:
    /// kept for the quarter alone, the walk made in another part of the park, its
    /// camera's up 30 degrees off, was the one asked by the ball, and P said the player had
    /// arrived on the cliff's top again (sun_wela_volcano_park_full).
    ///
    /// The first thing of each pocket walks out `WALK_FAR`, five times as far. An item ball on
    /// Route 14 lies at the top of a slope of 278 cells, joined to the ground below by a bend at
    /// its foot that the cells cut into pockets of one or two; 400 nodes from the ball are all
    /// slope, and P said "no path" to it from everywhere but beside that bend
    /// (us_route14_item_ball_pathfinding_glitch). Walked so far from every thing, the walks of
    /// five tapes took 2 to 5 times as long; from one a pocket, about as long as they had. A tape
    /// meets 1 to 18 of the camera's angles in a zone. Route 12's Trainer Tips sign, all 16 of its
    /// cells closed, was past such a corridor as well, 1,125 to 1,196 nodes from the cells
    /// beside it (sun_mudsdale_gallop_pathfinding_glitch).
    /// ponytail: from one of the cells beside it alone; walk from each pocket of them if a sign's
    /// first turns out to be a dead end.
    fn out_to(
        &self,
        walls: &Arc<AreaWalls>,
        things: &[Interactable],
        mine: &HashSet<i64>,
        turn: i64,
    ) -> Result<Vec<Vec<(i64, i64)>>> {
        let mut held = self.walked.borrow_mut();
        let (_kept, walked, far) = match &mut *held {
            Some(kept) if Arc::ptr_eq(&kept.0, walls) => kept,
            held => held.insert((walls.clone(), HashMap::new(), HashSet::new())),
        };
        let mut out: Vec<Vec<(i64, i64)>> = Vec::new();
        for item in things {
            let own: Vec<(i64, i64)> = item
                .cells()
                .into_iter()
                .map(|cell| unturned(cell, turn))
                .collect();
            let open = |cell: &(i64, i64)| walls.open(*cell) == Some(true);
            let mut cells: Vec<(i64, i64)> = own.iter().copied().filter(open).collect();
            if cells.is_empty() {
                cells = own
                    .iter()
                    .flat_map(|&(x, z)| {
                        (-1..=1).flat_map(move |dx| (-1..=1).map(move |dz| (x + dx, z + dz)))
                    })
                    .filter(open)
                    .collect();
                cells.sort();
                cells.dedup();
            }
            let theirs = |cell: &(i64, i64)| {
                walls
                    .pocket(*cell, item.height)
                    .is_some_and(|pocket| mine.contains(&pocket))
            };
            if cells.is_empty() || cells.iter().any(theirs) {
                continue;
            }
            let key = (cells[0], py::round(self.up(turn))?);
            let reached = match walked.get(&key) {
                Some(reached) => reached,
                None => {
                    let laid = self.laid(walls, centre(cells[0]), item.height, turn)?;
                    let first = far.insert((walls.pocket(cells[0], item.height), key.1));
                    let limit = if first { WALK_FAR } else { WALK_OUT };
                    walked.entry(key).or_insert(walk_out(walls, laid, limit)?)
                }
            };
            if !reached.is_empty() {
                out.push(reached.clone());
            }
        }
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
        let (parked, turn) = (PARKED_NOW.with(Cell::get), self.turn.get());
        items.retain(|item| {
            item.category != "people"
                || !parked.contains(&(r#where.zone, unturned(item.cell, turn)))
        });
        items.extend(self.rocks(area, r#where.zone)?);
        items.extend(self.shown_list(area, r#where.zone)?);
        items.extend(self.spots()?);
        items.extend(self.teleporters(area, r#where.zone)?);
        items.extend(self.castle_floor(area, r#where.zone)?);
        items.extend(self.platforms(area, r#where.zone)?);
        items.extend(self.fitting_rooms(area, r#where.zone)?);
        items.extend(self.scenery(r#where.zone)?);
        let mut items = self.next_step(items, area, r#where, at)?;
        if let Some(zones) = &self.zones
            && zones
                .zone_kind(r#where.zone)?
                .is_some_and(|kind| WATERED.contains(&kind))
        {
            items.extend(self.water_list(area, r#where.cell)?);
        }
        let parted = match &self.zones {
            Some(zones) if zones.one_ground(r#where.zone)? => zones.parts.get(&area),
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
                    let (x, z) = centre((x, z));
                    parted.zone_at(x, z)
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
            let (x, z) = centre(cell);
            parted.zone_at(x, z)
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
        // it was the last of its zone's balls. An item dropped has no record, and its actor goes
        // as it is picked up: kept, it stayed listed wherever no other item of its zone was
        // loaded.
        let Kept { items, taken, .. } = &mut *kept;
        items.retain(|key, item| {
            !taken.contains(key)
                && (keys.contains(key)
                    || (item.kind != DROPPED_ITEM
                        && !loaded.contains(&(item.category.clone(), item.home))))
        });
        for item in &live {
            kept.items.insert(item.key(), item.clone());
        }
        // Only an outdoor area, or a cave's in parts, is one ground (`SunZones.one_ground`). The
        // player's house is an area too, its rooms four zones laid out far apart, and from the
        // porch the other rooms' mats were listed 150 to 330 cells away: indoors, the player's
        // own zone is the map.
        let whole = match &self.zones {
            Some(zones) => zones.one_ground(zone)?,
            None => false,
        };
        let shown: IndexMap<Key, Interactable> = if whole {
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
        for item in ends(shown.values()) {
            let (first, size) = turned_box(item.cell, item.size, self.turn.get());
            out.push(Interactable {
                cell: first,
                size,
                shape: item
                    .shape
                    .iter()
                    .map(|&cell| turned(cell, self.turn.get()))
                    .collect(),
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
                ..item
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
        self.galloping.set(ride == GALLOPING);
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
    /// trainer or a townsperson is the area's record of the number the model keeps
    /// (`MODEL_NUMBER`), drawn as the same model, which names that one alone
    /// (`Interactable.own`). By the number and not by where they stand: a trainer who walks
    /// about, looked for within a cell of their record's place, lost their name a step off it,
    /// and P its way to them. A townsperson had no record until naming one old man named every
    /// old man, with no "only this one" to choose (2026-12-11).
    fn people(&self, player: i64, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let kept: Vec<&Record> = match found {
            None => Vec::new(),
            Some(found) => found
                .trainers
                .iter()
                .chain(&found.people)
                .flatten()
                .collect(),
        };
        let mut out: Vec<Interactable> = Vec::new();
        let drawn = self.drawn(player, area, zone)?;
        let (shapes, puzzles) = self.shapes(player, found, &drawn)?;
        *self.shaped.borrow_mut() = shapes.clone();
        // No read of its own, as `water_list` has them; ground no block holds is open.
        let walls = match &self.walls {
            Some(walls) if !puzzles.standing.is_empty() => walls.area(area, None)?,
            _ => None,
        };
        let stands = |point: Point| -> Result<bool> {
            Ok(match &walls {
                None => true,
                Some(walls) => walls.open(cell_of(point)?) != Some(false),
            })
        };
        let known = match &self.plaza {
            Some(plaza) if self.layout.plaza.contains(&zone) => plaza.people()?,
            _ => IndexMap::new(),
        };
        for (puzzle, square) in &puzzles.holes {
            let cells = puzzle.cells(*square, CELL)?.into_iter().collect();
            let (x, z) = puzzle.middle(*square);
            let source = place_of(FURNITURE_SOURCE, x, z)?;
            out.extend(self.obstacle(HOLE, &cells, source, zone, 0));
        }
        for (model, head, (x, z)) in drawn {
            let (code, number) = (u32(&head, MODEL_CODE)?, u32(&head, MODEL_NUMBER)?);
            let one = self.boulder(found, &head)?;
            if one.as_ref().is_some_and(pushing::Boulder::dropped)
                || self.props.borrow().left(x, z, &shapes)
            {
                continue;
            }
            if let Some(one) = one {
                // A pushing puzzle's boulder is a model as a person is, and was listed as one. Told
                // by its number within the area, which it keeps as it is pushed.
                let cells = one.puzzle.cells(one.square, CELL)?.into_iter().collect();
                let source = place_source(FURNITURE_SOURCE, number & 0xFFFF)?;
                let began = found.and_then(|found| pushing::start(&found.puzzles, number));
                let start = match began {
                    None => None,
                    Some((puzzle, square)) => {
                        let cells = puzzle.cells(square, CELL)?;
                        cells
                            .into_iter()
                            .map(|cell| turned(cell, self.turn.get()))
                            .min()
                    }
                };
                let item = self.obstacle(self.model(code), &cells, source, zone, code);
                if let Some(item) = item {
                    out.push(Interactable {
                        move_model: true,
                        pushes: Some(puzzles.pushes(&one, self.turn.get(), &stands)?),
                        start,
                        ..item
                    });
                }
                continue;
            }
            let record = kept.iter().find(|record| {
                record.code == code && record.zone.is_some() && record.number == number
            });
            if record.is_none() && ambush::MODELS.contains(&code) {
                continue; // A spot a wild Pokémon leaps out at (`_spots`).
            }
            let height = f32(&head, self.place + 4)?;
            let looks = if code == castle::STATUE {
                self.looks(zone, number)?
            } else {
                None
            };
            let at = turned(cell_of((x, z))?, self.turn.get());
            let category = if code == castle::STATUE {
                "signs"
            } else {
                "people"
            };
            out.push(Interactable {
                code,
                source: model,
                move_model: true,
                way_in: looks.map(|looks| looks.0),
                height: height.is_finite().then_some(height),
                record: record.and_then(|record| record.zone.map(|zone| (zone, record.number))),
                // A statue's button is on its back alone.
                talked_from: if looks.is_none() {
                    self.props
                        .borrow()
                        .talked_from(x, z, &shapes, self.turn.get())?
                } else {
                    Vec::new()
                },
                about: match looks {
                    None => known.get(&model).or_else(|| known.get(&number)).cloned(),
                    Some((now, other)) => Some((
                        "statue-looks".to_string(),
                        own(
                            "statue-ways",
                            &[
                                ("way", &pathfind::way(now)),
                                ("other", &pathfind::way(other)),
                            ],
                        ),
                    )),
                },
                ..Interactable::new(category, "person", at)
            });
        }
        Ok(out)
    }

    /// The way the Meowth statue on a person's record looks now and the way its button turns it
    /// to, as the pad walks them, or None where its work is not read.
    fn looks(&self, zone: i64, person: i64) -> Result<Option<(&'static str, &'static str)>> {
        let (Some(zones), Some(works)) = (&self.zones, &self.works) else {
            return Ok(None);
        };
        let Some(&(work, _looks)) = zones.castle.statues.get(&(zone, person)) else {
            return Ok(None);
        };
        let ways = zones.castle.looks(zone, person, works(work)?);
        Ok(match ways {
            None => None,
            Some((now, other)) => Some((self.way(now)?, self.way(other)?)),
        })
    }

    /// A way of the world, as the pad walks it.
    fn way(&self, way: &str) -> Result<&'static str> {
        let turn = self.turn.get();
        Ok(pathfind::towards(
            turned((0, 0), turn),
            turned(pathfind::step_of(way)?, turn),
        ))
    }

    /// What a thing drawn as the model `code` is listed as (`models`).
    fn model(&self, code: i64) -> &str {
        self.models.get(&code).map_or("object", String::as_str)
    }

    /// The props' shapes round `player` now, without a broken rock's body or that of a boulder
    /// in a hole (`props.Props.read`), and the area's pushing puzzles as they stand with them,
    /// their boulders those of `drawn`.
    fn shapes(
        &self,
        player: i64,
        area: Option<&Area>,
        drawn: &[(i64, Vec<u8>, (f64, f64))],
    ) -> Result<(Vec<props::Shape>, Pushing)> {
        let Some(area) = area else {
            let shapes = self.props.borrow_mut().read(player, &[], &[])?;
            return Ok((shapes, Pushing::default()));
        };
        let mut boulders: Vec<pushing::Boulder> = Vec::new();
        for (_model, head, _place) in drawn {
            boulders.extend(self.boulder(Some(area), head)?);
        }
        let dropped: Vec<(f64, f64, f64)> = boulders
            .iter()
            .filter(|one| one.dropped())
            .map(|one| one.place)
            .collect();
        let shapes = (self.props.borrow_mut()).read(player, &each(&area.rocks), &dropped)?;
        Ok((shapes, Pushing::of(&area.puzzles, boulders)))
    }

    /// The pushing puzzle's boulder a model is, by its head, or None for any other model.
    fn boulder(&self, area: Option<&Area>, head: &[u8]) -> Result<Option<pushing::Boulder>> {
        let Some(area) = area else {
            return Ok(None);
        };
        let place = (
            f32(head, self.place)?,
            f32(head, self.place + 4)?,
            f32(head, self.place + 8)?,
        );
        pushing::boulder(&area.puzzles, u32(head, MODEL_CODE)?, place)
    }

    /// Each patch of the area's water (`walls.AreaWalls.waters`) but the one the player, in
    /// `cell` (turned), is on, listed under obstacles at its edge nearest them, as gen 6's
    /// water is; the whole edge is walked up to and faced, so P ends its way on the shore
    /// facing the water, where Lapras Paddle is called. In an area in parts, in the zone of
    /// that cell (ADR-0042). No read of its own: the walls are the area's as `prefetch` read
    /// them, waited for, as `_reach` waits, so a listing is the same however fast they are read.
    /// ponytail: the first listing on arriving outdoors or in a cave waits for the area's walls,
    /// up to 2.7 s for Route 1's; read whether an area has water apart from its walls if that is
    /// ever felt.
    fn water_list(&self, area: i64, cell: (i64, i64)) -> Result<Vec<Interactable>> {
        let walls = match &self.walls {
            None => None,
            Some(walls) => walls.area(area, None)?,
        };
        let mut out: Vec<Interactable> = Vec::new();
        let Some(walls) = walls else {
            return Ok(out);
        };
        let turn = self.turn.get();
        let player = unturned(cell, turn);
        for water in &walls.waters {
            if water.inside.contains(&player) {
                continue;
            }
            let at = *water
                .edge
                .iter()
                .min_by_key(|edge| {
                    (
                        (edge.0 - player.0).abs() + (edge.1 - player.1).abs(),
                        **edge,
                    )
                })
                .expect("a patch has an edge");
            let first = centre(*water.inside.iter().min().expect("a patch has a cell"));
            out.push(Interactable {
                shape: water.edge.iter().map(|&edge| turned(edge, turn)).collect(),
                faced: true,
                source: place_of(WATER_SOURCE, first.0, first.1)?,
                ..Interactable::new(OBSTACLES, WATER_KIND, turned(at, turn))
            });
        }
        Ok(out)
    }

    /// What the field shows at times of the area's models: the sprays of water (`SPRAY`),
    /// turned as the pad walks them, and what the player collects (`VersionLayout.collected`),
    /// Sun's Zygarde Cells and Cores from when the player has the Zygarde Cube and Ultra Sun's
    /// Totem Stickers, until each is picked up, named by their models as the rocks are. Each is a
    /// static model's actor in the scene that stands where the area's records put one, its own
    /// record that one's, for the trial's other models share a spray's place (a census of Brooklet
    /// Hill, spike 342). Read only where the area has one.
    ///
    /// What is collected is taken from where its thing, the record of its part under the same
    /// number, reaches: four of the five stickers fished up hang with no ground beside them, up
    /// to four cells from where the rod is cast.
    ///
    /// A sparkle (`VersionLayout.sparkles`) is listed where its thing runs no case, which is not
    /// listed: a thing that runs one is, and the sparkle would be it twice.
    fn shown_list(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let wanted = |code: i64| {
            self.sprays.contains(&code)
                || self.collected.contains(&code)
                || self.sparkles.contains(&code)
        };
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let mut places: IndexMap<(i64, i64), &Record> = IndexMap::new();
        if let Some(found) = found {
            for (index, models) in found.models.iter().enumerate() {
                let part = found.things.get(index).map_or(&[][..], Vec::as_slice);
                for record in models {
                    if wanted(record.code)
                        && !(self.sparkles.contains(&record.code)
                            && part.iter().any(|thing| {
                                thing.number == record.number && thing.code != sm_zones::NO_CASE
                            }))
                    {
                        places.insert(cell_of((record.x, record.z))?, record);
                    }
                }
            }
        }
        let mut out: Vec<Interactable> = Vec::new();
        let Some(found) = found.filter(|_| !places.is_empty()) else {
            return Ok(out);
        };
        let mut things: IndexMap<(i64, i64), &Record> = IndexMap::new();
        for (models, part) in found.models.iter().zip(&found.things) {
            for record in models {
                if !self.collected.contains(&record.code) {
                    continue;
                }
                for thing in part {
                    if thing.number == record.number && sm_zones::COLLECTED.contains(&thing.code) {
                        things.insert(cell_of((record.x, record.z))?, thing);
                    }
                }
            }
        }
        let statics = self.tracked.borrow().statics.clone();
        self.fetch(&statics, STATIC_HEAD)?;
        let mut heads: Vec<Vec<u8>> = Vec::new();
        for actor in statics {
            if self.class(actor)?.as_deref() != Some(STATIC) {
                continue;
            }
            let Some(head) = self.read(actor, STATIC_HEAD)? else {
                continue;
            };
            if head[STATIC_SHOWN as usize] == 1
                && cell_at(&head, ACTOR_X)?.is_some_and(|cell| places.contains_key(&cell))
            {
                heads.push(head);
            }
        }
        let records: Vec<i64> = heads
            .iter()
            .map(|head| u32(head, STATIC_RECORD))
            .collect::<Result<_>>()?;
        self.fetch(&records, sm_zones::MODEL_RECORD)?;
        let mut listed: HashSet<(i64, i64)> = HashSet::new();
        for head in &heads {
            let record = self.read(u32(head, STATIC_RECORD)?, sm_zones::MODEL_RECORD)?;
            let cell = cell_at(head, ACTOR_X)?;
            let (Some(record), Some(cell)) = (record, cell) else {
                continue;
            };
            if listed.contains(&cell) || cell_at(&record, 4)? != Some(cell) {
                continue;
            }
            let code = u32(&record, sm_zones::MODEL_MODEL)?;
            if !wanted(code) {
                continue;
            }
            listed.insert(cell);
            let (x, y, z) = (
                f32(head, ACTOR_X)?,
                f32(head, ACTOR_Y)?,
                f32(head, ACTOR_Z)?,
            );
            let (home, thing) = (places[&cell].zone, things.get(&cell).copied());
            let (first, size) = turned_box(cell, (1, 1), self.turn.get());
            let (category, kind) = if self.sprays.contains(&code) {
                ("signs", SPRAY)
            } else {
                (
                    if self.sparkles.contains(&code) {
                        "signs"
                    } else {
                        "items"
                    },
                    self.models.get(&code).map_or("object", String::as_str),
                )
            };
            out.push(Interactable {
                size,
                source: place_of(FURNITURE_SOURCE, x, z)?,
                home: Some(home.unwrap_or(zone)),
                height: match thing {
                    None => Some(y),
                    Some(thing) => thing.height,
                },
                talked_from: match thing {
                    None => Vec::new(),
                    Some(thing) => self.taken_from(thing, first)?,
                },
                ..Interactable::new(category, kind, first)
            });
        }
        Ok(out)
    }

    /// The spots a wild Pokémon leaps out at that the game shows now (`ambush`), under pokémon
    /// where each is: one that goes by the field's model it is drawn as, Wimpod by its species'
    /// name, and one that stands still by what shakes (`VersionLayout.ambushes`). P walks round
    /// them to anything else, as round a warp. A map's places are counted from its corner, and one
    /// short of it is off the map: the Wimpod of Dividing Peak Tunnel waits 20 cells north of it,
    /// where nobody sees it, until the player nears the tunnel's mouth, and then runs in and past
    /// them (us_dividing_peak_tunnel).
    fn spots(&self) -> Result<Vec<Interactable>> {
        let mut out = Vec::new();
        let Some(ambushes) = &self.ambushes else {
            return Ok(out);
        };
        for spot in ambushes.shown()? {
            let (x, y, z) = spot.place;
            if x.min(z) < 0.0 {
                continue;
            }
            let cell = turned(cell_of((x, z))?, self.turn.get());
            if !spot.stands {
                out.push(Interactable {
                    code: spot.model,
                    move_model: true,
                    height: Some(y),
                    source: spot.number,
                    ..Interactable::new(POKEMON, "object", cell)
                });
            } else if let Some((_, kind)) = self
                .layout
                .ambushes
                .iter()
                .find(|(model, _)| *model == spot.model)
            {
                out.push(Interactable {
                    height: Some(y),
                    source: place_of(FURNITURE_SOURCE, x, z)?,
                    ..Interactable::new(POKEMON, kind, cell)
                });
            }
        }
        Ok(out)
    }

    /// The cells a thing's record reaches, as the pad walks them, each with the way to face
    /// from it to what is drawn `at` a cell.
    fn taken_from(
        &self,
        thing: &Record,
        at: (i64, i64),
    ) -> Result<Vec<((i64, i64), Option<&'static str>)>> {
        let (first, size) = reach(cell_of((thing.x, thing.z))?, Some(thing))?;
        let ((x, z), (wide, deep)) = turned_box(first, size, self.turn.get());
        let mut out = Vec::new();
        for cell in (0..wide).flat_map(|i| (0..deep).map(move |j| (x + i, z + j))) {
            let towards = |(dx, dz): (i64, i64)| dx * (at.0 - cell.0) + dz * (at.1 - cell.1);
            // `max` keeps the first of equal bests.
            let mut best = pathfind::STEPS[0];
            for step in pathfind::STEPS {
                if towards(step.1) > towards(best.1) {
                    best = step;
                }
            }
            out.push((cell, (cell != at).then_some(best.0)));
        }
        Ok(out)
    }

    /// The area's teleporters the story has armed: a panel on the floor (`VersionLayout.panels`)
    /// with a story step on it, which moves the player to another zone walked onto. The panel at
    /// the north end of Lusamine's room was in no list, though it is the only way on after "Go
    /// after Lusamine" (sun_aether_paradise_story). Each is listed under exits over its step's
    /// box while the step's work holds the value it is armed at (`zones.Record.armed`), as gen
    /// 6 lists its teleporters, and over it where the works are not read; P walks round it to
    /// anything else, as round any warp. Out of the area's records, with no read of its own
    /// but the work's, made only where the area has a panel.
    fn teleporters(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let mut out: Vec<Interactable> = Vec::new();
        let Some(found) = found else {
            return Ok(out);
        };
        for (part, models) in found.models.iter().enumerate() {
            let steps: &[Record] = found.steps.get(part).map_or(&[], Vec::as_slice);
            for model in models {
                if !self.panels.contains(&model.code) {
                    continue;
                }
                let step = steps.iter().find(|step| {
                    (step.x - model.x).abs() < CELL && (step.z - model.z).abs() < CELL
                });
                let Some(step) = step else {
                    continue;
                };
                if !self.armed(step)? {
                    continue;
                }
                let (first, size) = reach(cell_of((step.x, step.z))?, Some(step))?;
                let (first, size) = turned_box(first, size, self.turn.get());
                out.push(Interactable {
                    size,
                    source: place_of(WARP_SOURCE, step.x, step.z)?,
                    home: Some(step.zone.unwrap_or(zone)),
                    ..Interactable::new("exits", TELEPORTER, first)
                });
            }
        }
        Ok(out)
    }

    /// Every panel and coloured tile of a room of Team Rocket's Castle by its number, with
    /// whether the game has it switched on now (`castle.LIST`). Read only in the castle.
    fn switched(&self, zone: i64) -> Result<IndexMap<i64, bool>> {
        let (Some(zones), Some(fieldmap)) = (&self.zones, &self.fieldmap) else {
            return Ok(IndexMap::new());
        };
        if !zones.castle.holds(zone) {
            return Ok(IndexMap::new());
        }
        let field = self.read(fieldmap()? + castle::LIST, 4)?;
        let head = match field {
            None => None,
            Some(field) => self.read(u32(&field, 0)?, castle::COUNT + 4)?,
        };
        let Some(head) = head else {
            return Ok(IndexMap::new());
        };
        if u32(&head, castle::COUNT)? > castle::MOST {
            return Ok(IndexMap::new());
        }
        let entries = self.read(u32(&head, castle::ENTRIES)?, castle::MOST * castle::ENTRY)?;
        match entries {
            None => Ok(IndexMap::new()),
            Some(entries) => castle::switched(&entries),
        }
    }

    /// The panels of a room of Team Rocket's Castle that are switched on, under exits as
    /// teleporters, one leading within the room with where it comes out; a memory room's
    /// coloured tiles, under signs and so walked onto; and the spin tiles, under arrows, each by
    /// the way it points with where its push ends. Each at its middle, and P keeps off all its
    /// reach (`_pads`).
    fn castle_floor(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let on = self.switched(zone)?;
        let held = self.castle_models(area, zone);
        let mut out: Vec<Interactable> = Vec::new();
        let Some(zones) = self.zones.as_ref().filter(|_zones| !held.is_empty()) else {
            return Ok(out);
        };
        let turn = self.turn.get();
        for step in each(&zones.areas[&area].steps) {
            let Some(spin) = zones.castle.spins.get(&step.number) else {
                continue;
            };
            if step.zone.is_some_and(|home| home != zone) {
                continue;
            }
            let (first, size) = turned_box(cell_of((step.x, step.z))?, (1, 1), turn);
            out.push(Interactable {
                size,
                source: place_of(ARROW_SOURCE, step.x, step.z)?,
                home: Some(zone),
                arrival: Some(turned(cell_of(spin.lands)?, turn)),
                ..Interactable::new(ARROWS, &format!("{ARROW} {}", self.way(spin.way)?), first)
            });
        }
        for (number, model) in &held {
            let (first, size) = turned_box(cell_of((model.x, model.z))?, (1, 1), turn);
            if castle::tile(model.code).is_some() {
                out.push(Interactable {
                    size,
                    source: place_of(FURNITURE_SOURCE, model.x, model.z)?,
                    home: Some(zone),
                    ..Interactable::new("signs", self.model(model.code), first)
                });
            } else if castle::WARP_PANELS.contains(&model.code) && on.get(number) == Some(&true) {
                let to = held.get(&zones.castle.lands(zone, *number).unwrap_or(0));
                out.push(Interactable {
                    size,
                    source: place_of(WARP_SOURCE, model.x, model.z)?,
                    home: Some(zone),
                    arrival: match to {
                        None => None,
                        Some(to) => Some(turned(cell_of((to.x, to.z))?, turn)),
                    },
                    ..Interactable::new("exits", TELEPORTER, first)
                });
            }
        }
        Ok(out)
    }

    /// The order the coloured tiles of a memory room have just lit in, by their colours, once
    /// each time the game has shown it: as the monitor's script ends with all four switched on to
    /// be stepped on, its order in its work (`castle.ORDER_WORK`). The tiles alone do not tell: a
    /// repeat leaves them on and may draw the same order again, and a field just up, as after a
    /// battle, has them all on until the room's own script switches them off.
    pub fn lights(&self, zone: i64) -> Result<Option<String>> {
        let orders = (self.zones.as_ref()).and_then(|zones| zones.castle.orders.get(&zone));
        let (Some(orders), Some((_player, area)), Some(works), Some(script)) =
            (orders, self.visit.get(), &self.works, &self.script)
        else {
            self.showing.set(false);
            return Ok(None);
        };
        let was = self.showing.replace(castle::MONITORS.contains(&script()?));
        if self.showing.get() || !was {
            return Ok(None);
        }
        let on = self.switched(zone)?;
        let tiles: IndexMap<i64, &'static str> = self
            .castle_models(area, zone)
            .into_iter()
            .filter_map(|(number, model)| Some((number, castle::tile(model.code)?)))
            .collect();
        let order = works(castle::ORDER_WORK)?;
        if tiles.is_empty() || !tiles.keys().all(|number| on.get(number) == Some(&true)) {
            return Ok(None);
        }
        let Some(order) = order.and_then(|order| orders.get(order as usize)) else {
            return Ok(None);
        };
        let mut lit: Vec<String> = Vec::new();
        for number in order {
            let colour = tiles
                .get(number)
                .ok_or_else(|| py::Error::key(number.to_string()))?;
            lit.push(own(&format!("castle-{colour}"), &[]));
        }
        Ok(Some(own("castle-order", &[("tiles", &lit.join(", "))])))
    }

    /// What stands still in a room of the castle, by number; nothing anywhere else.
    fn castle_models(&self, area: i64, zone: i64) -> IndexMap<i64, &Record> {
        let found = match &self.zones {
            Some(zones) if zones.castle.holds(zone) => zones.areas.get(&area),
            _ => None,
        };
        found
            .iter()
            .flat_map(|found| each(&found.models))
            .filter(|record| record.zone.is_none_or(|home| home == zone))
            .map(|record| (record.number, record))
            .collect()
    }

    /// The floor of a room of the castle that does something walked onto now: its spin tiles,
    /// the panels and coloured tiles switched on, and where each statue sees.
    pub(crate) fn pads(&self, area: i64, zone: i64) -> Result<Vec<Pad>> {
        let held = self.castle_models(area, zone);
        let mut pads: Vec<Pad> = Vec::new();
        let Some(zones) = self.zones.as_ref().filter(|_zones| !held.is_empty()) else {
            return Ok(pads);
        };
        let (rooms, on) = (&zones.castle, self.switched(zone)?);
        let works: HashSet<i64> = rooms.statues.values().map(|&(work, _looks)| work).collect();
        for step in each(&zones.areas[&area].steps) {
            let Some(shape) = &step.shape else {
                continue;
            };
            if step.zone.is_some_and(|home| home != zone) {
                continue;
            }
            let spin = rooms.spins.get(&step.number);
            if spin.is_some()
                || (step
                    .armed
                    .is_some_and(|(work, _value)| works.contains(&work))
                    && self.armed(step)?)
            {
                pads.push(Pad::of(shape, spin.map(|spin| spin.lands), spin.is_some()));
            }
        }
        for (number, model) in &held {
            if (castle::tile(model.code).is_some() || castle::WARP_PANELS.contains(&model.code))
                && on.get(number) == Some(&true)
            {
                let out = held.get(&rooms.lands(zone, *number).unwrap_or(0));
                pads.push(Pad {
                    round: true,
                    lands: out.map(|out| (out.x, out.z)),
                    back: rooms.back(zone, *number),
                    ..Pad::new(model.x, model.z, castle::PANEL, castle::PANEL)
                });
            }
        }
        Ok(pads)
    }

    fn warp_panels(&self, area: i64, zone: i64) -> IndexMap<i64, Point> {
        self.castle_models(area, zone)
            .into_iter()
            .filter(|(_number, model)| castle::WARP_PANELS.contains(&model.code))
            .map(|(number, model)| (number, (model.x, model.z)))
            .collect()
    }

    /// Notes a player on a castle room's panel on, as one come back by it is. The room is listed
    /// once before the game has put them there.
    fn note_way_in(&self, area: i64, zone: i64, at: Point) {
        let panels = self.warp_panels(area, zone);
        if let Some(on) = panels.keys().max()
            && lattice::dist(at, panels[on]) < castle::PANEL
        {
            let held_ball = self.entered.get() == Some((zone, true, true));
            self.entered.set(Some((zone, true, held_ball)));
        }
    }

    /// `items` with the one to go to next marked so, in a room of Team Rocket's Castle's
    /// statues with `[pa3ds.extras] puzzle_aid`: the statue to turn, the item ball or the panel on
    /// (`castle.StatueRoom`). For a player come back by the panel on, it is the one they first came
    /// by once nothing is left lying there. Where they have shut themselves in, the statue to be
    /// seen by, to start over. Nothing is marked until every statue's body and work are read.
    fn next_step(
        &self,
        items: Vec<Interactable>,
        area: i64,
        r#where: &Field,
        at: Point,
    ) -> Result<Vec<Interactable>> {
        let zone = r#where.zone;
        let (true, Some(zones), Some(works), Some(walls)) =
            (self.puzzle_aid, &self.zones, &self.works, &self.walls)
        else {
            *self.statues.borrow_mut() = None;
            self.entered.set(None);
            return Ok(items);
        };
        let rooms = &zones.castle;
        if !rooms.statues.keys().any(|&(room, _one)| room == zone) {
            *self.statues.borrow_mut() = None;
            self.entered.set(None);
            return Ok(items);
        }
        let record = (zones.areas.get(&area)).ok_or_else(|| py::Error::key(area.to_string()))?;
        let walls = walls.area(area, None)?;
        let panels = self.warp_panels(area, zone);
        let turn = self.turn.get();
        let (_closed, bodies, _broken) =
            self.props
                .borrow()
                .closed(unturned(r#where.cell, turn), &[], &self.shaped.borrow())?;
        let bodies: Vec<lattice::Body> = bodies.into_iter().map(|(body, _cell)| body).collect();
        let (Some(walls), Some(&back), Some(&on)) = (
            walls,
            panels.keys().min().map(|first| &panels[first]),
            panels.keys().max().map(|last| &panels[last]),
        ) else {
            return Ok(items);
        };
        let kept = match &*self.statues.borrow() {
            Some(((of, among), room)) if *of == zone && *among == bodies => Some(room.clone()),
            _ => None,
        };
        let room = match kept {
            Some(room) => room,
            None => {
                let panels: Vec<Point> = panels.values().copied().collect();
                let made = rooms.room(zone, record, &panels, at, &|point| {
                    Ok(walls.open(cell_of(point)?) == Some(true)
                        && bodies
                            .iter()
                            .all(|body| body.apart(point, point) >= RADIUS + castle::SLACK))
                })?;
                let Some(made) = made else {
                    return Ok(items);
                };
                let made = Rc::new(made);
                *self.statues.borrow_mut() = Some(((zone, bodies.clone()), made.clone()));
                made
            }
        };
        let mut turned_so: Vec<i64> = Vec::new();
        for &work in &room.works {
            turned_so.extend(works(work)?.filter(|look| [0, 1].contains(look)));
        }
        if turned_so.len() != room.works.len()
            || !room
                .statues
                .iter()
                .all(|&(place, _ways)| bodies.iter().any(|body| body.apart(place, place) == 0.0))
        {
            return Ok(items);
        }
        let lying: HashSet<i64> = items
            .iter()
            .filter(|item| item.category == "items")
            .map(|item| item.source)
            .collect();
        let mut balls: Vec<Point> = Vec::new();
        for ball in each(&record.items) {
            if lying.contains(&place_of(ITEM_SOURCE, ball.x, ball.z)?) {
                balls.push((ball.x, ball.z));
            }
        }
        let (back_in, held_ball) = match self.entered.get() {
            Some((of, back_in, held_ball)) if of == zone => (back_in, held_ball),
            _ => (false, false),
        };
        let held_ball = held_ball || !balls.is_empty();
        self.entered.set(Some((zone, back_in, held_ball)));
        let out = if back_in && !held_ball { back } else { on };
        let step = room.step(&turned_so, at, &balls, out)?;
        let over = step.is_none();
        let step = match step {
            None => room.seen_by(&turned_so, at)?,
            step => step,
        };
        let cell = match step {
            None => None,
            Some(step) => Some(turned(cell_of(step)?, turn)),
        };
        Ok(items
            .into_iter()
            .map(|item| {
                if Some(item.cell) != cell
                    || !["signs", "items", "exits"].contains(&item.category.as_str())
                {
                    return item;
                }
                let about = match &item.about {
                    None => ("step-next".to_string(), String::new()),
                    Some((_message, about)) => {
                        let message = if over { "statue-over" } else { "statue-next" };
                        (message.to_string(), about.clone())
                    }
                };
                Interactable {
                    about: Some(about),
                    ..item
                }
            })
            .collect())
    }

    /// The platform the story waits for the player on (`PLATFORM`), while its step is armed:
    /// under signs, and so walked onto, at its step's middle, where its box's edge is as far as
    /// a way to the box would lead, short of starting the scene. And the League's that move the
    /// player to another zone (`LIFTS`), under exits, over all their step reaches, which P walks
    /// round to anything else as it does a teleporter.
    fn platforms(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let mut out: Vec<Interactable> = Vec::new();
        for step in found.iter().flat_map(|found| found.steps.iter().flatten()) {
            let Some((work, _value)) = step.armed else {
                continue;
            };
            let lift = LIFTS.contains(&(work, step.number));
            if (!lift && work != PLATFORM_WORK) || !self.armed(step)? {
                continue;
            }
            let cell = cell_of((step.x, step.z))?;
            let (first, size) = if lift {
                reach(cell, Some(step))?
            } else {
                (cell, (1, 1))
            };
            let (first, size) = turned_box(first, size, self.turn.get());
            let (category, kind) = if lift {
                ("exits", WARP_SOURCE)
            } else {
                ("signs", FURNITURE_SOURCE)
            };
            out.push(Interactable {
                size,
                source: place_of(kind, step.x, step.z)?,
                home: Some(step.zone.unwrap_or(zone)),
                ..Interactable::new(category, PLATFORM, first)
            });
        }
        Ok(out)
    }

    /// The area's steps numbered as a shared script's case the shipped table names
    /// (`names.FURNITURE`): a boutique's fitting room, an alcove behind a curtain the player
    /// walks into, which asks what to try on. Under signs, and so walked onto, at its step's
    /// middle. No work arms one.
    fn fitting_rooms(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let mut out: Vec<Interactable> = Vec::new();
        for step in found.iter().flat_map(|found| found.steps.iter().flatten()) {
            if let Some(kind) = self.furniture.get(&step.number) {
                let cell = cell_of((step.x, step.z))?;
                let (first, size) = turned_box(cell, (1, 1), self.turn.get());
                out.push(Interactable {
                    size,
                    source: place_of(FURNITURE_SOURCE, step.x, step.z)?,
                    home: Some(step.zone.unwrap_or(zone)),
                    ..Interactable::new("signs", kind, first)
                });
            }
        }
        Ok(out)
    }

    /// The things of another zone laid out as this one that are drawn here too, with no record
    /// here (`VersionLayout.scenery`): where the Ultra games' errand for Mimikium Z leads round the
    /// Thrifty Megamart, the checkouts' belt, the cart and the dolls stand where the trial has them,
    /// and the player had nothing to find their way by but a photo spot and the way out
    /// (us_mimikium_z_sidequest). Pressed A at, they do nothing.
    fn scenery(&self, zone: i64) -> Result<Vec<Interactable>> {
        let mut out: Vec<Interactable> = Vec::new();
        let drawn = self.layout.scenery.iter().find(|(here, _)| *here == zone);
        let (Some(zones), Some(&(_, (other, kinds)))) = (&self.zones, drawn) else {
            return Ok(out);
        };
        for area in zones.areas.values() {
            for record in area.things.iter().flatten() {
                if record.zone != Some(other) || !kinds.contains(&record.kind) {
                    continue;
                }
                let here = Record {
                    zone: Some(zone),
                    ..record.clone()
                };
                let item = made(
                    THING,
                    record.x,
                    record.z,
                    Some(&here),
                    zone,
                    false,
                    None,
                    &self.furniture,
                    &self.models,
                )?;
                if let Some(item) = item {
                    let (first, size) = turned_box(item.cell, item.size, self.turn.get());
                    out.push(Interactable {
                        cell: first,
                        size,
                        ..item
                    });
                }
            }
        }
        Ok(out)
    }

    /// Whether a story step starts its scene walked onto: its work holds the value it is
    /// armed at, or the works are not read.
    fn armed(&self, step: &Record) -> Result<bool> {
        let Some((work, value)) = step.armed else {
            return Ok(false);
        };
        let held = match &self.works {
            None => None,
            Some(works) => works(work)?,
        };
        Ok(held.is_none_or(|held| held == value))
    }

    /// The area's rocks a ride breaks (`zones.Area.rocks`) that still stand, each over the
    /// cells its body closes: one is listed while a solid prop is round its record's place,
    /// which is what P's way goes round (`props.Props.closed`). A rock's record outlasts the
    /// rock, and no save has broken one to say what else does. Out of the shapes the listing's
    /// people read (`people`), with no read of its own.
    fn rocks(&self, area: i64, zone: i64) -> Result<Vec<Interactable>> {
        let found = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
        let mut out: Vec<Interactable> = Vec::new();
        let Some(found) = found else {
            return Ok(out);
        };
        let shaped = self.shaped.borrow().clone();
        for records in &found.rocks {
            for record in records {
                let cells = self
                    .props
                    .borrow()
                    .rock_cells(record.x, record.z, &shaped)?;
                let source = place_of(FURNITURE_SOURCE, record.x, record.z)?;
                let (kind, zone) = (self.model(record.code), record.zone.unwrap_or(zone));
                out.extend(self.obstacle(kind, &cells, source, zone, record.code));
            }
        }
        Ok(out)
    }

    /// What stands in the player's way over `cells`, a rock or a boulder drawn as the model
    /// `code`, or nothing where it closes no cell. Python's `code` defaults to 0.
    fn obstacle(
        &self,
        kind: &str,
        cells: &IndexSet<(i64, i64)>,
        source: i64,
        zone: i64,
        code: i64,
    ) -> Option<Interactable> {
        let west = cells.iter().map(|&(x, _z)| x).min()?;
        let north = cells.iter().map(|&(_x, z)| z).min()?;
        let size = (
            cells.iter().map(|&(x, _z)| x).max()? - west + 1,
            cells.iter().map(|&(_x, z)| z).max()? - north + 1,
        );
        let (first, size) = turned_box((west, north), size, self.turn.get());
        // Its own cells, not its box: a round rock leaves the box's corners open, and a way to
        // it ended in one, on its far side where the near ones were walled.
        let mut shape: Vec<(i64, i64)> = cells
            .iter()
            .map(|&cell| turned(cell, self.turn.get()))
            .collect();
        shape.sort();
        Some(Interactable {
            size,
            code,
            source,
            home: Some(zone),
            shape,
            ..Interactable::new(OBSTACLES, kind, first)
        })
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
            // A puzzle's boulder stands at its place from the area's loading on, its model loaded
            // only near the player: with the hole known and the boulder not, P said "can't
            // continue" from across Ten Carat Hill (sun_tauros_charge).
            let puzzled = self.zones.as_ref().and_then(|zones| zones.areas.get(&area));
            for one in &unloaded {
                if self.boulder(puzzled, &one.1)?.is_some() {
                    out.push(one.clone());
                }
            }
            let placed = if unloaded.is_empty() {
                Vec::new()
            } else {
                self.persons_placed(area, zone)?
            };
            if !placed.is_empty() {
                let shapes = self.props.borrow_mut().read(player, &[], &[])?;
                for (model, head, (x, z)) in unloaded {
                    let code = u32(&head, MODEL_CODE)?;
                    if placed.iter().any(|&(placed_code, px, pz)| {
                        placed_code == code && py::hypot(px - x, pz - z) <= PLACED_REACH
                    }) && !self
                        .props
                        .borrow()
                        .talked_from(x, z, &shapes, self.turn.get())?
                        .is_empty()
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
    /// or, where the area is one ground, in any of its zones that is (`SunZones.one_ground`):
    /// the model drawn as, and where. The three starters the living room's records stand
    /// beyond its walls for a scene run nothing when talked to (script 0); a Pokémon Center's
    /// nurse runs case 5030.
    fn persons_placed(&self, area: i64, zone: i64) -> Result<Vec<(i64, f64, f64)>> {
        let Some(zones) = &self.zones else {
            return Ok(Vec::new());
        };
        let Some(found) = zones.areas.get(&area) else {
            return Ok(Vec::new());
        };
        let whole = zones.one_ground(zone)?;
        let people = found
            .people
            .iter()
            .flatten()
            .filter(|record| record.script != 0);
        let trainers = found.trainers.iter().flatten();
        let mut out: Vec<(i64, f64, f64)> = Vec::new();
        for record in people.chain(trainers) {
            let placed = record.zone == Some(zone)
                || (whole
                    && match record.zone {
                        Some(at) => zones.one_ground(at)?,
                        None => false,
                    });
            if placed {
                out.push((record.code, record.x, record.z));
            }
        }
        Ok(out)
    }

    /// Whether a move model's drawable node is set visible, or None where it is not set yet:
    /// for somebody `DRESSED`, whether one of their clothes is.
    fn visible(&self, head: &[u8]) -> Result<Option<bool>> {
        let at = u32(head, MODEL_DRAWN)?;
        let drawn = match self.read(at, HOLDER_SIZE)? {
            None => None,
            Some(holder) => self.node_visible(u32(&holder, HOLDER_NODE)?)?,
        };
        if drawn != Some(false) || self.class(at)?.as_deref() != Some(DRESSED) {
            return Ok(drawn);
        }
        let Some(parts) = self.read(at + PART_NODE, PART_SIZE * (PARTS - 1) + 4)? else {
            return Ok(None);
        };
        for part in 0..PARTS {
            if self.node_visible(u32(&parts, part * PART_SIZE)?)? == Some(true) {
                return Ok(Some(true));
            }
        }
        Ok(Some(false))
    }

    /// Whether a drawable node is set visible, or None where there is none to read.
    fn node_visible(&self, node: i64) -> Result<Option<bool>> {
        Ok(match self.read(node, NODE_VISIBLE + 4)? {
            None => None,
            Some(raw) => Some(u32(&raw, NODE_VISIBLE)? != 0),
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
            // A zone left tears its balls and things down, +0x08 cleared with +0x10: neither listed
            // nor taken, so those kept from it stay (sun_route_1_zone_line).
            let taken = (name == ITEM || name == THING) && head[ARMED as usize] != 1;
            if taken && u32(&head, ITEM_LIVE)? == 0 {
                continue;
            }
            let (x, y, z) = (
                f32(&head, ACTOR_X)?,
                f32(&head, ACTOR_Y)?,
                f32(&head, ACTOR_Z)?,
            );
            if !(x.is_finite() && y.is_finite() && z.is_finite())
                || said.contains(&(name.clone(), cell_of((x, z))?, py::round(y)?))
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
                        FISHING => sm_zones::FISHING,
                        _ => sm_zones::THINGS,
                    };
                    zones.record_placed(area, section, x, z, &|record| {
                        Ok(taken || self.stands(record)?)
                    })?
                }
            };
            // An actor the loaded area has no record of is the last area's, still there until the
            // next sweep: walking back into the house, Route 1's doors were listed there as six
            // warps (sun_1.ctm, 2026-09-26). But for an item's, live and still on the ground: the
            // last area's items are torn down as it goes (`ITEM_LIVE`), and one the ROM places
            // nowhere is an item a broken rock dropped (`DROPPED_ITEM`).
            let unplaced = self.zones.is_some() && record.is_none();
            if unplaced && (name != ITEM || taken) {
                continue;
            }
            let item = if unplaced {
                Some(dropped(x, z, zone, y)?)
            } else {
                made(
                    &name,
                    x,
                    z,
                    record.as_ref(),
                    zone,
                    self.hidden,
                    Some(y),
                    &self.furniture,
                    &self.models,
                )?
            };
            let Some(item) = item else {
                continue;
            };
            if taken {
                self.kept.borrow_mut().taken.insert(item.key());
                continue;
            }
            // Only what is listed takes its cell: in Heahea City a thing that runs nothing stands
            // on the cell of one that does, and comes first (`zones.NO_CASE`).
            said.insert((name.clone(), cell_of((x, z))?, py::round(y)?));
            out.push(item);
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
                    let at = cell_of((record.x, record.z))?;
                    let Some(zone) = record.zone else {
                        continue;
                    };
                    if seen.contains(&(category.to_string(), Some(zone)))
                        || said.contains(&(actor, at))
                        || !self.stands(record)?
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
                        &self.models,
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
        class_in(&self.names, address)
    }

    /// Read `size` bytes from each of these starts in one burst, where the memory can, for
    /// the reads after it to be answered from: an area loading answers each read in about 5 ms,
    /// and the listing on arriving on Route 1, a read or two an actor and a model, held polling
    /// up 1.35 s (sun_10.ctm, spike 60).
    fn fetch(&self, starts: &[i64], size: i64) -> Result<()> {
        fetch_in(self.read_each.as_ref(), starts, size)
    }

    /// These bytes, or None where they are not all where Sun keeps its objects: a pointer not
    /// set yet, or one out of memory since freed.
    fn read(&self, address: i64, size: i64) -> Result<Option<Vec<u8>>> {
        read_in(&*self.memory, address, size)
    }
}

/// The open cells with one floor under them that Sun's own walk reaches over `laid` within
/// `limit` nodes, sorted: in Python the body of `_out` and of `_out_to` both.
fn walk_out(
    walls: &AreaWalls,
    laid: Option<lattice::Lattice>,
    limit: i64,
) -> Result<Vec<(i64, i64)>> {
    let Some(laid) = laid else {
        return Ok(Vec::new());
    };
    let cells: RefCell<HashSet<(i64, i64)>> = RefCell::new(HashSet::new());
    // `estimate` cannot raise here, where Python's `cell_of` may: the first error is kept
    // and raised once the walk is done.
    let failed: RefCell<Option<py::Error>> = RefCell::new(None);
    let reached = |point: Point| -> f64 {
        match cell_of(point) {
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
    laid.search(
        &[],
        &|_point| Ok(true),
        &|_point, _key| Ok(false),
        &reached,
        None,
        &|_point| Ok(Vec::new()),
        &[],
        &|_point| Ok(false),
        &|_point| Ok(Vec::new()),
        limit,
    )?;
    if let Some(error) = failed.into_inner() {
        return Err(error);
    }
    let mut sorted: Vec<(i64, i64)> = cells.into_inner().into_iter().collect();
    sorted.sort();
    Ok(sorted)
}

// The reader's `class`, `fetch` and `read` over what each reads, for the props' reads too, which
// Python hands its bound methods (`props.Props`).

fn class_in(names: &ClassNames, address: i64) -> Result<Option<String>> {
    if heaps::readable(address, 4) {
        names.of_object(address)
    } else {
        Ok(None)
    }
}

fn fetch_in(read_each: Option<&ReadEach>, starts: &[i64], size: i64) -> Result<()> {
    if let Some(read_each) = read_each {
        let reads: Vec<(i64, i64)> = starts
            .iter()
            .filter(|&&start| heaps::readable(start, size))
            .map(|&start| (start, size))
            .collect();
        read_each(&reads)?;
    }
    Ok(())
}

fn read_in(memory: &dyn Memory, address: i64, size: i64) -> Result<Option<Vec<u8>>> {
    if heaps::readable(address, size) {
        Ok(Some(memory.read(address, size)?))
    } else {
        Ok(None)
    }
}

/// An item a broken rock dropped (`DROPPED_ITEM`), over the one cell its actor lies in.
fn dropped(x: f64, z: f64, zone: i64, height: f64) -> Result<Interactable> {
    Ok(Interactable {
        source: place_of(ITEM_SOURCE, x, z)?,
        home: Some(zone),
        height: Some(height),
        ..Interactable::new("items", DROPPED_ITEM, cell_of((x, z))?)
    })
}

/// What an actor, or a record without one, of the class `name` is, in the world's cells: an
/// exit, a thing or an item ball, as wide as its record's shape, keyed by its
/// cell. A hidden item only where `hidden` asks for them, None otherwise, and None for a thing
/// that runs no case or is collected (`zones.NO_CASE`, `zones.COLLECTED`). `height` is the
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
    models: &IndexMap<i64, String>,
) -> Result<Option<Interactable>> {
    let at = cell_of((x, z))?;
    let crosses: Vec<((i64, i64), f64)> = match record {
        None => Vec::new(),
        Some(record) => record
            .crosses
            .iter()
            .map(|&(to_x, to_y, to_z)| Ok((cell_of((to_x, to_z))?, to_y)))
            .collect::<Result<_>>()?,
    };
    // A crossing is where it stands, not its range: each of a pair has a box six cells wide
    // leaning to its own side, and the way to one is to the cells before it (`cross`). A warp
    // with a place it puts the player is walked into, all of its box (`zones._through`).
    // A door is where it stands too: walking into it does nothing, and A opens it from before
    // it, faced; and so every other warp A takes the player through (spike 337), and the
    // League's doors (`zones.CHAMBER_DOOR`). An item is where it lies: its shape is how far off
    // A takes it, 60 round and 150 tall, and taken as a box a way to it ended beside the box, past
    // where A works, at a third of the balls of both games. The Shady House's lies past a table,
    // and P led to the near side of it.
    let front = record.and_then(|record| record.front);
    let (first, size) = if front.is_some() || name == ITEM || (!crosses.is_empty() && name != WARP)
    {
        (at, (1, 1))
    } else {
        reach(at, record)?
    };
    let before = match front {
        None => Vec::new(),
        Some(front) => vec![cell_of(front)?],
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
        return Ok(Some(Interactable {
            size,
            zone: record.and_then(|record| record.leads_to),
            code: record.map_or(0, |record| record.kind),
            source: place_of(WARP_SOURCE, x, z)?,
            home: Some(home),
            height,
            pressed_from: before,
            crosses,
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
        // Solid: stood beside, its body no longer closes its own cell, and P went on "1 west".
        return Ok(Some(Interactable {
            size,
            faced: true,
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
    // A fishing spot is faced, from the shore or from Lapras, and the rod cast at it.
    if name == FISHING {
        return Ok(Some(Interactable {
            size,
            source: place_of(FURNITURE_SOURCE, x, z)?,
            home: Some(home),
            height,
            ..Interactable::new("signs", FISHING_SPOT, first)
        }));
    }
    // A thing facing which runs nothing is not worth walking to, and a Zygarde Cell's or Core's
    // is listed by its model, only while the game shows it (`SunFieldReader._shown_list`).
    if let Some(record) = record
        && (record.code == sm_zones::NO_CASE || sm_zones::COLLECTED.contains(&record.code))
    {
        return Ok(None);
    }
    let made = match front {
        None => Interactable::new("signs", &thing(record, furniture, models), first),
        Some(_) => Interactable::new("exits", "door", first),
    };
    Ok(Some(Interactable {
        size,
        source: place_of(FURNITURE_SOURCE, x, z)?,
        home: Some(home),
        height,
        pressed_from: before,
        crosses,
        ..made
    }))
}

/// The world's cells each crossing of `items` puts the player in, one a side of what it
/// stands in: their floors are one to the player (`AreaWalls.joined`). One that puts them in
/// one place alone, an end of Verdant Cavern's tunnel, joins it to where it stands; a gap's
/// end joins it to the place before it, not to what it is in (`_ends`).
pub(crate) fn past(items: &[Interactable], turn: i64) -> Vec<Vec<(i64, i64)>> {
    items
        .iter()
        .filter(|item| !item.crosses.is_empty())
        .map(|item| {
            let own: Vec<(i64, i64)> = if !item.pressed_from.is_empty() {
                item.pressed_from.clone()
            } else if item.crosses.len() == 1 {
                vec![item.cell]
            } else {
                Vec::new()
            };
            own.into_iter()
                .chain(item.crosses.iter().map(|&(lands, _height)| lands))
                .map(|cell| unturned(cell, turn))
                .collect()
        })
        .collect()
}

/// `items` with each gap's two ends as one, over the cells of both and nothing between
/// them, pressed A at from the place before either and putting the player before the other
/// (`Ground.crossed_from`): a hole crawled through on A is two warps a cell or more apart, one a
/// side of what it is in, each putting the player before the other (`zones.WARP_HOLE`), and Po
/// Town's were listed twice, one a cell north of the player and one two north. Kept by the key
/// of the end whose source comes first. The box round both was the gap until 2026-12-16: one of
/// Vast Poni Canyon's runs 11 cells under the ramp up to its top, and P walked round the ramp,
/// "can't continue" for everything up there (sun_vast_poni_canyon_ledge).
pub(crate) fn ends<'a>(items: impl IntoIterator<Item = &'a Interactable>) -> Vec<Interactable> {
    let found: Vec<&Interactable> = items.into_iter().collect();
    let end = |item: &Interactable| item.pressed_from.len() == 1 && item.crosses.len() == 1;
    let ends: HashMap<(i64, i64), &Interactable> = found
        .iter()
        .filter(|item| end(item))
        .map(|&item| (item.pressed_from[0], item))
        .collect();
    let mut joined: HashSet<Key> = HashSet::new();
    let mut out: Vec<Interactable> = Vec::new();
    for item in found {
        if joined.contains(&item.key()) {
            continue;
        }
        let other = if end(item) {
            ends.get(&item.crosses[0].0).copied()
        } else {
            None
        };
        let Some(other) = other.filter(|&other| {
            !std::ptr::eq(other, item) && other.crosses[0].0 == item.pressed_from[0]
        }) else {
            out.push(item.clone());
            continue;
        };
        // Python's stable `sorted` by source.
        let (first, second) = if other.source < item.source {
            (other, item)
        } else {
            (item, other)
        };
        joined.extend([first.key(), second.key()]);
        out.push(Interactable {
            shape: first.cells().into_iter().chain(second.cells()).collect(),
            pressed_from: vec![first.pressed_from[0], second.pressed_from[0]],
            crosses: vec![first.crosses[0], second.crosses[0]],
            ..first.clone()
        });
    }
    out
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
        sm_zones::WARP_HOLE => GAP,
        _ => "warp",
    }
}

/// A signpost as a sign, a PC as the PC, a bed as a bed, a vending machine as one, a thing
/// running one of the game's shared scripts as the shipped table calls it
/// (`names.FURNITURE`), every house's TV one of them, one drawn as a model it names as that, the
/// sparkle an errand has the player pick up, and anything else read by facing it as an object, as
/// ORAS says them.
pub(crate) fn thing(
    record: Option<&Record>,
    furniture: &IndexMap<i64, String>,
    models: &IndexMap<i64, String>,
) -> String {
    if let Some(record) = record
        && record.when.is_none()
        && sm_zones::SIGNS.contains(&record.kind)
    {
        return "sign".to_string();
    }
    if let Some(record) = record
        && record.when.is_none()
        && record.code == sm_zones::PC
    {
        return PC.to_string();
    }
    if let Some(record) = record
        && sm_zones::BEDS.contains(&record.kind)
    {
        return BED.to_string();
    }
    if let Some(record) = record
        && record.kind == sm_zones::VENDING_MACHINES
    {
        return VENDING_MACHINE.to_string();
    }
    if let Some(record) = record
        && let Some(said) = furniture.get(&record.code)
    {
        return said.clone();
    }
    if let Some(record) = record
        && let Some(drawn) = record.drawn
        && let Some(said) = models.get(&drawn)
    {
        return said.clone();
    }
    "object".to_string()
}

/// Every record of an area's parts, one list each zone's (`zones.Area.rocks`).
fn each(parts: &[Vec<Record>]) -> Vec<&Record> {
    parts.iter().flatten().collect()
}

/// The world's cell of the place at `at`, f32 x and 8 bytes on z, or None where none is.
/// Python's `_cell_of`, whose `at` defaults to `ACTOR_X`.
fn cell_at(data: &[u8], at: i64) -> Result<Option<(i64, i64)>> {
    let (x, z) = (f32(data, at)?, f32(data, at + 8)?);
    if x.is_finite() && z.is_finite() {
        Ok(Some(cell_of((x, z))?))
    } else {
        Ok(None)
    }
}

/// The first cell and the size of what a record's shape covers, or the actor's own cell.
fn reach(at: (i64, i64), record: Option<&Record>) -> Result<((i64, i64), (i64, i64))> {
    let Some(shape) = record.and_then(|record| record.shape.as_ref()) else {
        return Ok((at, (1, 1)));
    };
    let (west, north) = cell_of((shape.west, shape.north))?;
    let (east, south) = cell_of((shape.east, shape.south))?;
    Ok(((west, north), (east - west + 1, south - north + 1)))
}

/// The source a place at (x, z) is keyed by, a name given it among them: its kind's tag over
/// its cell, `x << 16 | z`. A record's place and its actor's are the same floats, so the ROM's
/// records key what the field lists.
pub fn place_of(kind: i64, x: f64, z: f64) -> Result<i64> {
    let cell = cell_of((x, z))?;
    place_source(kind, (cell.0 & 0xFFFF) << 16 | cell.1 & 0xFFFF)
}
