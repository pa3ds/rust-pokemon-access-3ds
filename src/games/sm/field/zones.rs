//! Sun's zones out of the player's ROM: what each is called, and every area's events (spikes 113
//! and 115).
//!
//! **Zone table** — `a/0/7/7` file 0, LZ11, 0x54 bytes a zone, 295 in Sun, which is also the file
//! the game loads into RAM. +0x1c u16 is the zone's line of system text file 67, the place names:
//! the player's house, zones 0x1a to 0x1d, is line 6, "Route 1". +0x3a u16 is what kind of place
//! the zone is: 3 outdoors (43 zones: every route, town and sea), 0 indoors (127), 2 a cave, trail,
//! ruin or garden (123: Mahalo Trail, Ten Carat Hill), 1 two of Iki Town's. +0x0c u16 is the zone's
//! own file of story text (the bedroom's is 524, "It's a Wii U!").
//!
//! **Event data** — `a/0/8/2` holds eleven files an **area**, and an area's first is its events,
//! magic 'ED'. Moon's and Ultra Moon's are at `a/0/8/3`: each ROM has a file for either version
//! and leaves the other's empty (`events`). The game keeps the number of the area it has loaded in
//! RAM (`field`), so the files are found by it: area 21, the player's house, is files 231 to 241;
//! area 0 is Route 1 (zones 0, 1 and 6), area 1 Iki Town (zone 0xa).
//!
//! ```text
//! ED       'ED', u16 16 sections, and a u32 offset a section and one for the end
//! section  a two-letter tag, u16 the area's zones, and a u32 offset a zone and one for the
//!          end, from the section's start; a zone's part is a u32 count and its records, and
//!          after them the shapes and data the records point at, from the part's start
//! ```
//!
//! Every record opens with a u32 saying what it is, then f32 x, y, z and a quaternion; +0x2c u32
//! numbers it within its area. Nothing in the zone table or the area's other files says which zone
//! a part is: a warp's +0x34 does, so a zone with no warp (33 of 295) is in no area here.
//!
//! ```text
//! 0  steps    0x3c, a story's step-on events: +0x24 u32 a work and +0x28 u32 a value (Route 1's
//!             twelve share work 0x4131 at values 0x11 to 0x19, one a step of the story), +0x38
//!             u32 its shape; read for the steps on a teleporter's panel alone (`field`)
//! 1  people   0x78 a record: +0x24 u32 the flag that hides it, which the new game's script
//!             sets (spike 291; spike 115 took it for a script), +0x34 u32 the model it is
//!             drawn as (0x77, 0x04, 0x21 in the bedroom, as RAM has them), +0x38 u32 what it
//!             runs when talked to, a case of the zone's script below 0x100 and a global
//!             script's (`a/0/9/2`) from there, +0x70 and +0x74 offsets to more of its own
//! 2  warps    0x58: +0x20 u32 the version it is placed in, +0x24 u32 the flag that hides it or
//!             the work that places it, +0x28 u32 that work's value (`WARP_VERSION`), +0x30 u32
//!             the number of the warp it comes out at, +0x34 u16 its zone, +0x36 u16 the zone
//!             it comes out in, +0x38 u32 its type (`WARP_*`), +0x3c f32 x, y, z where a player
//!             coming in through it is put, +0x54 u32 its shape
//! 3  things   0x3c, read by facing them: +0x24 u32 the flag that hides it or the work that
//!             places it, +0x28 u32 that work's value (`THING_HIDDEN`), +0x30 u32 the case it
//!             runs, of the zone's script or a global one's (`NO_CASE`), +0x34 u32 its kind
//!             (`SIGNS`), +0x38 u32 its shape; what is drawn there is a model under its number
//! 4  models   0x38, what stands still and is drawn, the section tagged 'ES': +0x24 u32 the
//!             flag that hides it, +0x30 u32 the model it is drawn as, +0x34 u32 a circle of
//!             its own kind, u32 1, u32 0, its centre, f32 radius and height; read for a
//!             rock's model (`ROCKS`) and the sprays of Lana's trial (`VersionLayout.sprays`),
//!             the field building a `Field::FieldStaticModelActor` for each
//! 5  actions  0x3c, the section tagged 'EA': +0x24 u32 the flag that hides it, +0x30 u32 its
//!             type, `BREAK` a rock a ride breaks, which a model stands at under the same
//!             number, the flag its own too (findings, spike 335); `LEDGE` a line along a
//!             ledge's top (`ledge_lines`, spike 339): +0x10 a quaternion turned about the
//!             upright towards the higher floor, +0x38 u32 the offset of its shape, a `LINE`
//!             with f32 how tall it stands after its two ends; 2 and 3, lines as well, are
//!             not read
//! 7  trainers 0x54: +0x30 u32 the model it is drawn as, +0x34 u32 `TRAINER_FLAGS` plus its
//!             number in the trainer table (Route 1's Lass Madison is 1001), +0x3c to +0x48
//!             four offsets, two of them to boxes of 80 and 40 by 150 around it
//! 10 items    0x40: +0x24 u32 one number apart for each item of an area, +0x30 u32 the item
//!             (system text file 36), +0x34 u16 how many, +0x38 u32 how it lies (`ITEM_BALL`,
//!             `HIDDEN_ITEM`), +0x3c u32 a box of 60 by 150
//! 12 fishing  0x58, tagged 'FS' as well: the fishing spots, a pile of rocks in the water that
//!             bubbles at times, the only places a rod is cast (`Field::FieldFishingSpotActor`,
//!             which takes its place from the record's and +0x4c, f32 90 on every one, as how
//!             near the player is to it); +0x34 u32 its number in the save's rare spots, +0x50
//!             and +0x54 two boxes, 350 and 300 by 100 round it. 66 in Sun in 22 areas, the
//!             first on Route 1, 9 at Brooklet Hill (a census, 2026-12-10)
//! 13 spots    0x78, the section tagged 'FS': the photo spots, where R opens the Poké Finder
//!             (`Field::FieldPokeFinderActor`), its camera's place and turn after; 25 in Sun and
//!             26 in Ultra Sun, Hau'oli City's twice over at one place, where the tutorial's
//!             opens it (a census of both, 2026-12-04)
//! PR pushes   0x34, the pushing puzzles, by their tag: the section is Sun's fourteenth and not
//!             Ultra Sun's (`Puzzle`). +0x00 u32 the model its boulders are drawn as, then
//!             f32 x, y, z, the middle of its first square; +0x14 and +0x18 u32 its squares
//!             across and down, +0x1c u32 a square's side, 300; +0x20 u32 its boulders and
//!             +0x28 the offset of their list, +0x24 u32 its holes and +0x2c the offset of
//!             theirs, an entry three u32s, the square's column and row first (spike 339);
//!             +0x30 the offset of its squares, a u32 each, row by row (spike 351)
//! shape      u32 1, u32 kind: 0 a cylinder, its centre and f32 radius and height; 1 a box,
//!             its centre, a quaternion and f32 half its width, height and depth; 2 a line, two
//!             ends and f32 a height
//! ```
//!
//! The bedroom's door, 0x12d in zone 0x1a, comes out at 0x12f in zone 0x1b, the living room, and
//! 0x12f comes out at 0x12d in 0x1a; the house's front door comes out in zone 0, whose place is
//! Route 1. A warp's number is its area's own: 13 numbers serve the whole game's warps.
//!
//! Only the words and numbers the game itself holds are read; what they mean on the field is
//! `field`'s. So is a crossing's place, out of its zone's script (`CROSSINGS`).
//!
//! Bound by:
//! - ADR-0024: a crossing pressed A at is a move of P's way, to the place its case passes. A door
//!   is pressed A at from the place its record gives before it (`WARP_FRONT`), and so is every
//!   other warp A takes the player through (`WARP_ENTERED`). A hole whose partner is in its own
//!   zone is a crossing, from the place before either end (`through`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{self, f32, u16, u32};
use crate::core::rom::{Rom, lz11, pack, unpacked};
use crate::core::words::current;
use crate::games::common::garc::{garc_files, garc_spans};
use crate::games::sm::field::castle::Castle;
use crate::games::sm::field::parts::{self, AreaParts};
use crate::games::sm::rom::script::{self, ZoneScript};
use crate::games::sm::rom::text::SunText;
use crate::games::sm::{MOON, ULTRA_MOON, ULTRA_SUN, VERSIONS, layout_of};
use crate::py::{self, Error, Kind, Result};

pub const ZONE_TABLE: &str = "a/0/7/7";
pub const ZONE_ROW: i64 = 0x54;
pub const ROW_PLACE: i64 = 0x1C;
pub const ROW_KIND: i64 = 0x3A;
/// System text file 67: "Route 1", "Iki Town", "Hau'oli City".
pub const PLACE_NAMES: i64 = 67;
/// System text file 24 line 9, "FESTIVAL PLAZA", the X menu's: the place names have no line for
/// Festival Plaza, whose two zones the zone table gives Route 1's place, line 6, the Center it is
/// entered from (spike 317; Sun's 0x119 and 0x11a, Ultra Sun's 0x13e and 0x13f,
/// `VersionLayout.plaza`).
pub const PLAZA: (i64, i64) = (24, 9);
/// A zone's kind (`ROW_KIND`): a room, a cave or trail or ruin, and a route or town or sea.
pub const INDOORS: i64 = 0;
/// A zone's kind (`ROW_KIND`): a room, a cave or trail or ruin, and a route or town or sea.
pub const ENCLOSED: i64 = 2;
/// A zone's kind (`ROW_KIND`): a room, a cave or trail or ruin, and a route or town or sea.
pub const OUTDOORS: i64 = 3;
/// The kind in its row's u16: the Ultra games set 0x08 on 155 of their 380 zones, the player's
/// bedroom's among them, and keep Sun's kinds below it (spike 317).
pub const KIND_BITS: i64 = 0x07;

pub const EVENTS: &str = "a/0/8/2";
/// Moon's and Ultra Moon's event archive. Sun's ROM leaves this file empty, Moon's leaves
/// `EVENTS` empty, and their other files are alike but the title movies and one archive pa3ds does
/// not read (Ultra Sun's and Ultra Moon's too).
pub const MOON_EVENTS: &str = "a/0/8/3";
/// Files an area has in `EVENTS`, its events first.
pub const AREA_FILES: i64 = 11;
/// An area's file of zone scripts, 'ZS', counted from its events (`AREA_FILES`).
pub const SCRIPTS: i64 = 7;
pub const ED: &[u8] = b"ED";
pub const PEOPLE: i64 = 1;
pub const WARPS: i64 = 2;
pub const THINGS: i64 = 3;
pub const TRAINERS: i64 = 7;
pub const ITEMS: i64 = 10;
pub const FISHING: i64 = 12;
pub const SPOTS: i64 = 13;
pub const MODELS: i64 = 4;
pub const ACTIONS: i64 = 5;
pub const STEPS: i64 = 0;
pub const STEP_RECORD: i64 = 0x3C;
pub const STEP_WORK: i64 = 0x24;
pub const STEP_VALUE: i64 = 0x28;
pub const STEP_SHAPE: i64 = 0x38;
pub const MODEL_RECORD: i64 = 0x38;
pub const ACTION_RECORD: i64 = 0x3C;
pub const MODEL_MODEL: i64 = 0x30;
pub const ACTION_TYPE: i64 = 0x30;
/// An action's type where a ride breaks what stands there: facing one without the ride, "It's a
/// sturdy-looking rock. Maybe a powerful Pokémon could break it..." (findings, spike 335).
pub const BREAK: i64 = 1;
/// An action's type where the player jumps down a ledge: all 78 of Sun's and all of Ultra Sun's
/// are lines with a floor 50 to 93 higher on the side they are turned towards (spike 339).
pub const LEDGE: i64 = 0;
pub const ACTION_TURNED: i64 = 0x10;
pub const ACTION_SHAPE: i64 = 0x38;
/// A ledge's line: its two ends, and the way down it seen from above (`ledge_lines`).
pub type LedgeLine = ((f64, f64, f64), (f64, f64, f64), (f64, f64));
pub const PUSHES: &[u8] = b"PR";
pub const PUSH_RECORD: i64 = 0x34;
pub const PUSH_ACROSS: i64 = 0x14;
pub const PUSH_SQUARE: i64 = 0x1C;
pub const PUSH_SQUARES: i64 = 0x30;
/// The most squares across or down a puzzle is read with: the largest is 8 by 10.
pub const PUSH_LARGEST: i64 = 64;
pub const WALL_SQUARE: i64 = 1;
pub const HOLE_SQUARE: i64 = 2;
/// What a puzzle's squares are (`Puzzle.squares`): 0 free, these two, and where a boulder
/// starts, the same squares its lists of boulders and holes give, in every puzzle of both games
/// (spike 351).
pub const START_SQUARE: i64 = 3;
/// The models a rock on land is drawn as, a big one and a smaller, which Tauros Charge breaks.
///
/// A `frozenset`, only tested.
pub const ROCKS: [i64; 2] = [0x0B, 0x0C];
/// The models a rock in the water is drawn as, a big one and a smaller, which the Sharpedo Jet
/// breaks: 40 in Sun, 13 of them on Route 15, the rest in the Melemele Sea, on Route 8 and in Vast
/// Poni Canyon (sun_sharpedo_jet, whose tutorial says "Jetting is a special action that can break
/// some of the rocks blocking your way over the water"). Every `BREAK` is drawn as one of these or
/// of `ROCKS`.
///
/// A `frozenset`, only tested.
pub const WATER_ROCKS: [i64; 2] = [0x0D, 0x0E];
pub const PERSON_RECORD: i64 = 0x78;
pub const SPOT_RECORD: i64 = 0x78;
pub const FISHING_RECORD: i64 = 0x58;
pub const WARP_RECORD: i64 = 0x58;
pub const THING_RECORD: i64 = 0x3C;
pub const TRAINER_RECORD: i64 = 0x54;
pub const ITEM_RECORD: i64 = 0x40;
pub const NUMBER: i64 = 0x2C;
pub const PERSON_FLAG: i64 = 0x24;
pub const PERSON_MODEL: i64 = 0x34;
pub const PERSON_TALK: i64 = 0x38;
pub const WARP_VERSION: i64 = 0x20;
pub const WARP_HIDDEN: i64 = 0x24;
/// When the game places the warp (Ultra Sun's `FUN_107f99ec`): in the version it names
/// (`VERSIONS`), 0 for both; and by the story, its flag not set, or its event work, 0x4000 on, at the
/// value after it. 25 of Sun's warps have one and 43 of Ultra Sun's. The altars' and the lakes' have
/// both: Vast Poni Canyon's way to the Altar of the Sunne stands a unit from its way to the Altar of
/// the Moone, one placed in the player's own world and the other in the one reached through the altar,
/// flag 0x2dd set there and 0x2de where they began, 0x3e1 and 0x3e2 in Ultra Sun.
pub const WARP_HELD: i64 = 0x28;
/// The number of the warp it comes out at, in the zone it comes out in.
pub const WARP_PAIR: i64 = 0x30;
pub const WARP_ZONE: i64 = 0x34;
pub const WARP_TO: i64 = 0x36;
pub const WARP_TYPE: i64 = 0x38;
pub const WARP_SHAPE: i64 = 0x54;
/// Three floats, where the game puts a player coming in through the warp. For one A takes the
/// player through (`WARP_ENTERED`), a place before it, the way it faces, where the game also walks
/// them to before it takes them in: 70 units out for a door, in all but a few, 45 to 120 for a hole
/// (spike 337). For one walked across, a place inside it: 150 units past each of Wela Volcano
/// Park's paths, at a height of its own.
pub const WARP_FRONT: i64 = 0x3C;
/// How the player goes in. 0 for every warp walked across, types 0, 8 and 9, all 414 of Sun's
/// and 482 of Ultra Sun's. Set for every warp A takes them through, faced, with the game's own A
/// drawn over it: 1 for a door (0x2c for two), 0x22 for a hole, and 0x21 for a ladder's foot and
/// its top, types 3 and 4 (spike 337).
pub const WARP_ENTERED: i64 = 0x50;
pub const THING_TURNED: i64 = 0x10;
/// When the game places the thing, as a warp's `WARP_HIDDEN` and `WARP_HELD`: 270 of Sun's 795 and
/// 439 of Ultra Sun's 1,285 wait on one, each the one of the model drawn under its number, where it
/// has a model (spike 370). Taken for a script it ran until 2026-12-25, so what an errand had not
/// begun yet, or was done with, was listed: six in Hau'oli City's Shopping District.
pub const THING_HIDDEN: i64 = 0x24;
pub const THING_HELD: i64 = 0x28;
pub const THING_CODE: i64 = 0x30;
pub const THING_KIND: i64 = 0x34;
pub const THING_SHAPE: i64 = 0x38;
pub const TRAINER_MODEL: i64 = 0x30;
pub const TRAINER_FLAG: i64 = 0x34;
/// A trainer's flag less its number in the trainer table (`a/1/0/5`): every one of the game's 180
/// trainer records is a trainer, and the 47 models they stand as are each one class (spike 291).
pub const TRAINER_FLAGS: i64 = 1000;
pub const ITEM_ITEM: i64 = 0x30;
pub const ITEM_LIES: i64 = 0x38;
pub const ITEM_SHAPE: i64 = 0x3C;
pub const CYLINDER: i64 = 0;
pub const BOX: i64 = 1;
pub const LINE: i64 = 2;
/// Half a cell: a cylinder of a smaller radius fits in one.
pub const SMALL: f64 = 25.0;

/// A line walked across into the next area, paired with one of the same type there: Route 1 to
/// Iki Town, Route 1 to Hau'oli City (84 of 586).
pub const WARP_EDGE: i64 = 0;
/// A box: a door in, paired with a `WARP_OUT` on the other side (100) or with another door
/// between two rooms (40).
pub const WARP_DOOR: i64 = 1;
/// A box leading to another place in the same zone, 248 units higher or lower: two pairs, in
/// zone 0x25 on Route 1 and in Vast Poni Canyon.
pub const WARP_UP: i64 = 3;
/// A box leading to another place in the same zone, 248 units higher or lower: two pairs, in
/// zone 0x25 on Route 1 and in Vast Poni Canyon.
pub const WARP_DOWN: i64 = 4;
/// A box: a hole crawled through on A, to another on its far side: Melemele Meadow's into
/// Seaward Cave, Po Town's and Vast Poni Canyon's (24 in Sun, 28 in Ultra Sun). 16 of Sun's and 18
/// of Ultra Sun's come out in their own zone, each a pair one a side of what they are in, their
/// places before them 4 to 21 cells apart: Po Town's four, one on Route 16 and
/// three in Vast Poni Canyon (a census of both, 2026-12-14). Each end's place before it is where
/// the other puts a player come through it (`WARP_FRONT`).
pub const WARP_HOLE: i64 = 7;
/// A line with no door, paired with another: a cave's mouth, the way onto Mahalo Trail, from one
/// floor of a cave to the next (194 pairs).
pub const WARP_OPENING: i64 = 8;
/// A line: the mat out of a building, back through the door that led in.
pub const WARP_OUT: i64 = 9;

/// The global script's case a PC runs (script 0): a Pokémon Center's, one in each of Sun's 17
/// places with a Center and two in Aether Paradise, all of kind 8, and Paniola Ranch's house's, of
/// kind 0x3f, 20 in Sun and 22 in Ultra Sun and no other thing; facing Route 1's and pressing A
/// opened the Box (spike 318). The ranch's was "object", known by its kind alone, until a player
/// found it a PC (2026-12-11).
pub const PC: i64 = 5011;
/// The kinds of the beds, 11 in Sun and the same 11 in Ultra Sun and nothing else, each running
/// its zone's own case: the player lies down, "... ... ...", and gets up again with a line of its
/// own ("It is a surprisingly firm mattress." in Konikoni City), or the story's in the player's
/// house, Lily's room and Ancient Poni Path. Every one reaches the same natives and no other
/// thing does (a census of their cases, 2026-12-07). Python's is a `frozenset`, only tested.
pub const BEDS: [i64; 3] = [0x16, 0x17, 0x18];
/// The kind of the four doors of the Pokémon League's hall, the same four in Sun and Ultra Sun and
/// nothing else, cases 1 to 4: round doors, each at the end of a bridge and under the emblem of the
/// type met behind it. One whose Trainer is beaten says "The door has been barred..." (story text 700
/// line 0). Its range is a cylinder 450 units round it, and it stands so far back that only the
/// bridge's end is in that: the game draws its A there, nine cells off, where P found no way to the
/// box a cell deep it took the range for (sun_elite4_hala).
pub const CHAMBER_DOOR: i64 = 0x3E;
/// The kind of the vending machines, 8 in Sun and the same 8 in Ultra Sun and nothing else, each
/// running a case of its own of the global script, 50260 to 50267: in Hau'oli City's Marina, on
/// Routes 2, 8 and 13, two in Heahea City and two in Malie City. Four were found vending machines
/// in play, "object" before (2026-12-11).
pub const VENDING_MACHINES: i64 = 0x1D;
/// The kinds of the things that are signs (script 0), each showing a line of story text file 21,
/// the game's signs: 0x0e a route's (18 in Sun, "Route 1"), 0x10 a direction sign (16, "↓ Iki
/// Town"), 0x11 a town's (7, "Iki Town"), 0x12 a building's or a place's (38, "Pokémon Research
/// Lab"), 0x14 an Island Challenge Marker (4) and 0x15 a board of tips (33, "Trainer Tips"). Every
/// one of them but the Battle Tree's board finds its line in file 21; things of two other kinds
/// find one too, by chance, and are not signs: Malie Library's shelves (kind 6) and Po Town's
/// password boards (0x27), whose words are their zones' own (a census of Sun's 795 things,
/// 2026-11-28). Before it, 0x10, 0x11 and 0x14 were objects, said "object" in play.
pub const SIGNS: [i64; 6] = [0x0E, 0x10, 0x11, 0x12, 0x14, 0x15];
/// A thing's case (`THING_CODE`) where facing it runs nothing: no zone's script and no global
/// script has a case 0, and `main`'s switch sends a case it lacks to one native that is not the
/// message window. 263 of Sun's 795 things, none with words: the ten round the top of Iki Town and
/// five more on their places, which P led to one after another with nothing said in play
/// (2026-11-28). Not listed.
pub const NO_CASE: i64 = 0;
/// The cases of global script file 33 (`a/0/9/2`) that what the player collects runs: in Sun 5700
/// to 5704 one a Zygarde Core, in five places, and 5705 all 95 Cells, as many as Sun has. The game
/// shows none until the player has the Zygarde Cube, far into the story, and Route 1's were listed
/// as objects in play: the things are not listed, but each one's model is while the game shows it
/// (`VersionLayout.collected`). Ultra Sun's 100 Totem Stickers are told apart by their flags: 92
/// run 5705, two of them placed twice, five 5706, fished up, and three 5707, one beneath another
/// on a wall of Po Town. None there runs 5700 to 5704, and none in Sun 5706 or 5707.
pub const COLLECTED: std::ops::Range<i64> = 5700..5708;
/// The kinds of the things that, pressed A at, move the player past what they stand in, whose
/// case's function hands on the place it puts the player (`script.ZoneScript.moves_to`). 0x2a is
/// the Trainers' School's fence, at (21, 14) in both games, and 0x29 Hau'oli City's, eight pairs in
/// Sun and six in Ultra Sun, each a pair at one place, one a side (a census of both, 2026-12-03).
/// Things of these kinds elsewhere run a global script and move nobody. 0x3c is the two ends of
/// Verdant Cavern's tunnel, the only two of the kind in either game, each putting the player at the
/// other: from the top of the east ramp, (60, 29), onto the ledge at (62, 22), the only way to the
/// den on the terrace under it (spike 334).
///
/// A `frozenset`, only tested.
pub const CROSSINGS: [i64; 3] = [0x29, 0x2A, 0x3C];
/// World units, ten cells, a crossing's place may be from the thing and still be one: a fence's
/// furthest of both games' is four cells off, and the tunnel's ends 389 apart.
pub const CROSSING_REACH: f64 = 500.0;
/// How an item lies (`ITEM_LIES`) when it is a ball on the ground: 232 of them, the Potions and
/// Poké Balls.
pub const ITEM_BALL: i64 = 2;
/// An item that shows nothing: 132, the Pearls, the Plates and a Rare Candy.
pub const HIDDEN_ITEM: i64 = 0;

/// World units a position in RAM may differ from the ROM's and be the same record: the actors
/// hold the record's own floats, equal to the bit in every one of the bedroom's ten.
pub const SAME: f64 = 0.01;

/// The event archive of the version `rom` is.
pub fn events(rom: &Rom) -> &'static str {
    if [MOON, ULTRA_MOON].contains(&rom.title_id) {
        MOON_EVENTS
    } else {
        EVENTS
    }
}

/// The event archive's files (`events`), `AREA_FILES` an area, each read from `rom` as it is
/// asked for: the archive is 332 MB, and its readers want a few of its files.
pub struct AreaFiles<'a> {
    pub rom: &'a Rom,
    pub archive: &'static str,
    pub start: i64,
    pub spans: Vec<(i64, i64)>,
}

impl<'a> AreaFiles<'a> {
    /// The archive's files. A RomError where it is not a GARC.
    pub fn of(rom: &'a Rom) -> Result<AreaFiles<'a>> {
        let archive = events(rom);
        let (start, spans) = garc_spans(rom, archive)?;
        Ok(AreaFiles {
            rom,
            archive,
            start,
            spans,
        })
    }

    /// Areas the archive has files for.
    pub fn areas(&self) -> i64 {
        self.spans.len() as i64 / AREA_FILES
    }

    /// An area's file, counted from its events, unpacked; None where the archive has no such
    /// file.
    pub fn read(&self, area: i64, which: i64) -> Result<Option<Vec<u8>>> {
        let at = area * AREA_FILES + which;
        if !(0 <= at && at < self.spans.len() as i64) {
            return Ok(None);
        }
        let (begin, end) = self.spans[at as usize];
        Ok(Some(unpacked(&self.rom.read_part(
            self.archive,
            self.start + begin,
            end - begin,
        )?)?))
    }
}

/// Where a record reaches on the ground, as the world's x and z: west, north, east, south.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub west: f64,
    pub north: f64,
    pub east: f64,
    pub south: f64,
}

/// One record of an area's events, where the game places it.
///
/// `Record(x, z, shape, zone=...)` is `Record { x, z, shape, zone, ..Default::default() }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Record {
    pub x: f64,
    pub z: f64,
    pub shape: Option<Shape>,
    /// The zone whose part holds it: for a warp its own +0x34, for the rest the zone of the
    /// part's warps, or in a part without any the zone its area's shapes leave it (`homed`), else
    /// None.
    pub zone: Option<i64>,
    /// For a warp, the zone it comes out in.
    pub leads_to: Option<i64>,
    /// For a person the case of the zone's script it runs when talked to (`PERSON_TALK`).
    pub script: i64,
    /// For a warp its type (`WARP_*`), for a thing its kind (`SIGNS`), for an item how it lies
    /// (`ITEM_BALL`), for a trainer their number in the trainer table.
    pub kind: i64,
    /// For a person, a trainer or a rock the model it is drawn as, for an item the item, for a
    /// thing its +0x30.
    pub code: i64,
    /// Its number within its area.
    pub number: i64,
    /// For a thing, the model its area draws under its number (`MODELS`), or None: a sparkle on
    /// what an errand has the player pick up.
    pub drawn: Option<i64>,
    /// For a crossing (`CROSSINGS`), the world's (x, y, z) each thing of its pair puts the
    /// player, one a side, on both records: the field lists two things at one place as one. A
    /// tunnel's end stands alone at its place and holds the one place it puts them, and so does a
    /// warp walked across or a hole crawled through into another of its own zone, the place that
    /// one puts them (`through`).
    pub crosses: Vec<(f64, f64, f64)>,
    /// For a crossing that moves the player only once the story has moved on, the event work it
    /// reads and the least that work holds then, on both records (`script.ZoneScript.opens`): two
    /// of Hau'oli City's gates, their paint wet until work 0x4143 holds 5.
    pub opens: Option<(i64, i64)>,
    /// For a warp, the number of the warp of `leads_to` it comes out at (`WARP_PAIR`).
    pub pair: i64,
    /// For a warp, the one version the game places it in, or 0 (`WARP_VERSION`).
    pub version: i64,
    /// For a warp or a thing placed only while the story allows it, the flag or event work it waits
    /// on and the value that holds then, 0 for a flag: not set (`WARP_HIDDEN`, `THING_HIDDEN`).
    pub when: Option<(i64, i64)>,
    /// For a thing, how high the ground it is faced from is: a Totem Sticker's own model is up a
    /// wall, 80 over the street in Hau'oli City.
    pub height: Option<f64>,
    /// For a warp, where the game puts a player coming in through it, the world's x, y and z
    /// (`WARP_FRONT`).
    pub put: Option<(f64, f64, f64)>,
    /// For a warp A takes the player through (`WARP_ENTERED`), a door, a hole or the way up or
    /// down a floor, the place before it the game stands a player come out of it (`WARP_FRONT`):
    /// A takes them through from there, faced. None for a warp walked across. For one of the
    /// League's four doors (`CHAMBER_DOOR`), where its range ends straight before it.
    pub front: Option<(f64, f64)>,
    /// For a story step, the event work it waits on and the value that work holds while the step
    /// is armed (`STEP_WORK`, `STEP_VALUE`), as gen 6's triggers are armed (`gen6.field.works`):
    /// Route 1's step outside its Pokémon Center started Lillie's scene at work 0x4131's 0x16, and
    /// the next, at 0x17, was armed once it ended (findings, the story's steps).
    pub armed: Option<(i64, i64)>,
}

/// A square of a puzzle, its column and row.
pub type Square = (i64, i64);

/// A pushing puzzle: squares its boulders are pushed over with Machamp Shove, a square at a
/// time, and holes they drop into. Facing a boulder without the ride, "It's a big heavy-looking
/// boulder. Maybe a powerful Pokémon could move it..." (spike 339). Nine in Sun and twelve in
/// Ultra Sun: Ten Carat Hill's and five more of Sun's with boulders drawn as 0xcb, the Ruins of
/// Hope's and two more as 0xcc, and one area's of Ultra Sun as 0x16c and 0x16d.
#[derive(Debug, Clone, PartialEq)]
pub struct Puzzle {
    /// The model its boulders are drawn as.
    pub code: i64,
    pub x: f64,
    pub y: f64,
    /// The middle of its first square, the northwest one.
    pub z: f64,
    /// A square's, in world units.
    pub side: i64,
    /// What each square is as a new game has it, row by row from the north (`WALL_SQUARE`).
    pub squares: Vec<Vec<i64>>,
}

impl Puzzle {
    /// What a square is, or None for one that is not the puzzle's.
    pub fn kind(&self, square: Square) -> Option<i64> {
        let (column, row) = (square.0.try_into().ok(), square.1.try_into().ok());
        let (column, row): (usize, usize) = (column?, row?);
        self.squares.get(row)?.get(column).copied()
    }

    /// The world's x and z of a square's middle.
    pub fn middle(&self, square: Square) -> (f64, f64) {
        (
            self.x + (square.0 * self.side) as f64,
            self.z + (square.1 * self.side) as f64,
        )
    }

    /// The square a place is in, or None for one off the puzzle.
    pub fn square(&self, x: f64, z: f64) -> Result<Option<Square>> {
        if !(x.is_finite() && z.is_finite()) {
            return Ok(None);
        }
        let side = self.side as f64;
        let square = (
            py::floor((x - self.x) / side + 0.5)?,
            py::floor((z - self.z) / side + 0.5)?,
        );
        Ok(self.kind(square).map(|_kind| square))
    }

    /// The cells of the world, `cell` units a side, whose middles a square holds: as many
    /// across as fit it, whatever the puzzle's place.
    pub fn cells(&self, square: Square, cell: f64) -> Result<Vec<Square>> {
        let ((x, z), side) = (self.middle(square), self.side as f64);
        let across = py::round(side / cell)?;
        let west = py::floor((x - side / 2.0) / cell + 0.5)?;
        let north = py::floor((z - side / 2.0) / cell + 0.5)?;
        Ok((0..across)
            .flat_map(|j| (0..across).map(move |i| (west + i, north + j)))
            .collect())
    }

    pub fn squares_of(&self, kind: i64) -> Vec<Square> {
        self.squares_where(|one| one == kind)
    }

    /// Every square a boulder can be pushed into.
    pub fn floor(&self) -> Vec<Square> {
        self.squares_where(|one| one != WALL_SQUARE)
    }

    /// The comprehension `squares_of` and `floor` both are in Python.
    fn squares_where(&self, wanted: impl Fn(i64) -> bool) -> Vec<Square> {
        let mut out = Vec::new();
        for (row, kinds) in (0..).zip(&self.squares) {
            for (column, &one) in (0..).zip(kinds) {
                if wanted(one) {
                    out.push((column, row));
                }
            }
        }
        out
    }
}

/// One area's records, a list a zone of the area, in the area's order.
///
/// `Area(warps, things)` is `Area { warps, things, ..Default::default() }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Area {
    pub warps: Vec<Vec<Record>>,
    pub things: Vec<Vec<Record>>,
    pub people: Vec<Vec<Record>>,
    pub items: Vec<Vec<Record>>,
    pub trainers: Vec<Vec<Record>>,
    pub spots: Vec<Vec<Record>>,
    /// The rocks a ride breaks: each `BREAK` action whose model is one of `ROCKS`, on land, or
    /// `WATER_ROCKS`, in the water.
    pub rocks: Vec<Vec<Record>>,
    /// The area's pushing puzzles (`_puzzles`), each in an `Arc` as Python's `Pushing` tells one
    /// from another by which object it is.
    pub puzzles: Vec<Arc<Puzzle>>,
    /// The fishing spots (`FISHING`).
    pub fishing: Vec<Vec<Record>>,
    /// What stands still and is drawn (`MODELS`), each by the model it is drawn as.
    pub models: Vec<Vec<Record>>,
    /// The story's steps (`STEPS`), each with the work that arms it (`Record.armed`).
    pub steps: Vec<Vec<Record>>,
}

/// Sun's zones as its ROM has them: their place names, and every area's records.
#[derive(Debug, Clone, PartialEq)]
pub struct SunZones {
    pub rows: Vec<u8>,
    /// The system text, whose `PLACE_NAMES` name the zones.
    pub text: SunText,
    pub areas: IndexMap<i64, Area>,
    /// The zones named by `PLAZA` (`VersionLayout.plaza`).
    pub plaza: HashSet<i64>,
    /// The areas of more than one zone, by number, their zones laid on the ground
    /// (`sm.field.parts`).
    pub parts: IndexMap<i64, AreaParts>,
    /// Team Rocket's Castle's tables, empty but in the Ultra games (`sm.field.castle`).
    pub castle: Castle,
    /// Whether these are the Ultra games' zones, whose numbers are not Sun's.
    pub ultra: bool,
}

impl SunZones {
    /// The zone table, named in `text`, every area's events, where each crossing's script
    /// puts the player, and the outdoor areas' zone shapes (`parts`). A RomError where any is
    /// not what Sun has.
    pub fn load(rom: &Rom, text: &SunText) -> Result<SunZones> {
        let files = garc_files(&rom.read(ZONE_TABLE)?)?;
        let Some(table) = files.into_iter().next() else {
            return Err(Error::index("list index out of range"));
        };
        let rows = lz11(&table)?;
        if rows.is_empty() || rows.len() as i64 % ZONE_ROW != 0 {
            return Err(Error::new(
                Kind::RomError,
                format!("{ZONE_TABLE} is not a zone table"),
            ));
        }
        if text.lines(PLACE_NAMES).is_empty() {
            return Err(Error::new(
                Kind::RomError,
                "the system text has no place names",
            ));
        }
        // Each area's first file alone, a few KB: the whole archive is 332 MB, and reading it
        // all held 660 MB at every start.
        let files = AreaFiles::of(rom)?;
        let version = VERSIONS
            .iter()
            .find(|&&(title, _version)| title == rom.title_id)
            .map_or(0, |&(_title, version)| version);
        let mut areas: IndexMap<i64, Area> = IndexMap::new();
        for number in 0..files.areas() {
            let data = files.read(number, 0)?;
            let Some(data) = data.filter(|data| py::slice(data, 0, 2) == ED) else {
                break;
            };
            match area_of(&data, version) {
                Ok(found) => {
                    areas.insert(number, found);
                }
                Err(error)
                    if error.is(Kind::RomError)
                        || error.is(Kind::StructError)
                        || error.is(Kind::IndexError) =>
                {
                    return Err(Error::new(
                        Kind::RomError,
                        format!("{} area {number}: {error}", files.archive),
                    ));
                }
                Err(error) => return Err(error),
            }
            if areas[&number]
                .things
                .iter()
                .flatten()
                .any(|record| CROSSINGS.contains(&record.kind))
                && let Some(scripts) = files.read(number, SCRIPTS)?
            {
                let found = crossed(&areas[&number], &script::scripts(&scripts)?)?;
                areas.insert(number, found);
            }
        }
        if areas.is_empty() {
            return Err(Error::new(
                Kind::RomError,
                format!("{} holds no event data", files.archive),
            ));
        }
        let shaped = parts::shapes(rom)?;
        let areas = areas
            .into_iter()
            .map(|(number, area)| {
                let zones: Vec<i64> = shaped
                    .get(&number)
                    .map(|zones| zones.keys().copied().collect())
                    .unwrap_or_default();
                (number, homed(area, &zones))
            })
            .collect();
        let ultra = [ULTRA_SUN, ULTRA_MOON].contains(&rom.title_id);
        Ok(SunZones {
            rows,
            text: text.clone(),
            areas,
            plaza: layout_of(rom.title_id).plaza.iter().copied().collect(),
            parts: parts::of(&shaped),
            castle: if ultra {
                castle(rom)?
            } else {
                Castle::default()
            },
            ultra,
        })
    }

    pub fn zones(&self) -> i64 {
        self.rows.len() as i64 / ZONE_ROW
    }

    /// The zone's line of the place names, or None for a zone the table does not have.
    pub fn place_index(&self, zone: i64) -> Result<Option<i64>> {
        Ok(self.row(zone, ROW_PLACE, 2))
    }

    /// What the game calls where the zone is: "Route 1" for the player's house.
    pub fn place(&self, zone: i64) -> Result<Option<String>> {
        if self.plaza.contains(&zone) {
            return Ok(self.text.line(PLAZA.0, PLAZA.1));
        }
        Ok(match self.place_index(zone)? {
            None => None,
            Some(index) => self.text.line(PLACE_NAMES, index),
        })
    }

    /// What the game calls the part of its place the zone is, the line after its place's:
    /// "Marina" for one of Hau'oli City's. The place names are in pairs, the second empty for
    /// a place in no parts: 12 have parts in Sun and 13 in Ultra Sun (spike 330). Where the game
    /// names none, pa3ds's own (`own_part`). None for any other zone.
    pub fn part(&self, zone: i64) -> Result<Option<String>> {
        let index = if self.plaza.contains(&zone) {
            None
        } else {
            self.place_index(zone)?
        };
        let shown = index.and_then(|index| self.text.line(PLACE_NAMES, index + 1));
        Ok(shown
            .filter(|part| !part.is_empty())
            .or_else(|| self.own_part(zone)))
    }

    /// What pa3ds calls the part of its place the zone is, where the game's names do not tell
    /// it from the rest: "South" for one of Lush Jungle's, whose sign never shows it (ADR-0042,
    /// `zones.ftl`).
    pub fn own_part(&self, zone: i64) -> Option<String> {
        let ultra = if self.ultra { "ultra-" } else { "" };
        current().get(&format!("part-{ultra}{zone:#x}"), &[])
    }

    /// `INDOORS`, `ENCLOSED`, `OUTDOORS` or another the table holds, or None for a zone it
    /// does not have.
    pub fn zone_kind(&self, zone: i64) -> Result<Option<i64>> {
        let kind = self.row(zone, ROW_KIND, 2);
        Ok(kind.map(|kind| kind & KIND_BITS))
    }

    pub fn outdoors(&self, zone: i64) -> Result<bool> {
        Ok(self.zone_kind(zone)? == Some(OUTDOORS))
    }

    /// Whether the zone's area is one ground walked across its zones, each a part (ADR-0042):
    /// every zone outdoors, and a cave's or trail's whose area is in parts. Brooklet Hill's two
    /// zones meet along a line the player walks over, and Lana, gone up the trail into the
    /// second, was listed nowhere, with no way into it (sun_brooklet_hill_1). Indoors a zone is
    /// the map alone: the player's house is one area, its rooms laid out far apart.
    pub fn one_ground(&self, zone: i64) -> Result<bool> {
        let kind = self.zone_kind(zone)?;
        Ok(kind == Some(OUTDOORS)
            || (kind == Some(ENCLOSED)
                && self
                    .parts
                    .values()
                    .any(|parted| parted.zones.contains_key(&zone))))
    }

    /// Whether an exit into the zone says its part where it has one: outdoors and in a cave
    /// or trail, "path to Brooklet Hill Totem's Den"; never indoors, whose rooms take their
    /// place's name alone.
    pub fn named_apart(&self, zone: i64) -> Result<bool> {
        let kind = self.zone_kind(zone)?;
        Ok(kind == Some(OUTDOORS) || kind == Some(ENCLOSED))
    }

    /// The record of `section` (`WARPS`, `THINGS`, `PEOPLE`, `ITEMS`, `TRAINERS`, `MODELS`,
    /// `FISHING` or `SPOTS`) this area places at (x, z), or None: a person who has walked is
    /// not. Python's `placed` left out (`record_placed`).
    pub fn record(&self, area: i64, section: i64, x: f64, z: f64) -> Result<Option<Record>> {
        self.record_placed(area, section, x, z, &|_record| Ok(true))
    }

    /// `record`, `placed` whether the story has a record placed now (`Record.when`), two of them
    /// standing at one place.
    pub fn record_placed(
        &self,
        area: i64,
        section: i64,
        x: f64,
        z: f64,
        placed: &dyn Fn(&Record) -> Result<bool>,
    ) -> Result<Option<Record>> {
        let lists: &[Vec<Record>] = match self.areas.get(&area) {
            None => &[],
            Some(found) => match section {
                WARPS => &found.warps,
                THINGS => &found.things,
                PEOPLE => &found.people,
                ITEMS => &found.items,
                TRAINERS => &found.trainers,
                MODELS => &found.models,
                FISHING => &found.fishing,
                SPOTS => &found.spots,
                _ => return Err(Error::key(section.to_string())),
            },
        };
        for records in lists {
            for record in records {
                if (record.x - x).abs() < SAME && (record.z - z).abs() < SAME && placed(record)? {
                    return Ok(Some(record.clone()));
                }
            }
        }
        Ok(None)
    }

    /// The value `size` bytes long at `offset` in the zone's row, or None for a zone the
    /// table does not have. Python's `size` defaults to 2.
    pub fn row(&self, zone: i64, offset: i64, size: i64) -> Option<i64> {
        if !(0 <= zone && zone < self.zones()) {
            return None;
        }
        let at = zone * ZONE_ROW + offset;
        // `int.from_bytes(..., "little")`.
        Some(
            py::slice(&self.rows, at, at + size)
                .iter()
                .rev()
                .fold(0, |value, &byte| value << 8 | byte as i64),
        )
    }
}

/// What a record reader is handed: the part, the record's offset and the part's zone.
type Reader = fn(&[u8], i64, Option<i64>) -> Result<Record>;

/// Python's `version` defaults to 0.
#[cfg(test)]
pub(crate) fn area(data: &[u8]) -> Result<Area> {
    area_of(data, 0)
}

/// An area's records out of its events, less the warps of the other version than `version`.
pub(crate) fn area_of(data: &[u8], version: i64) -> Result<Area> {
    let mut warps: Vec<Vec<Record>> = Vec::new();
    for part in parts(data, WARPS)? {
        let mut found = records(&part, WARP_RECORD, warp, None)?;
        found.retain(|record| version == 0 || [0, version].contains(&record.version));
        warps.push(found);
    }
    let warps = through(warps);
    let homes: Vec<Option<i64>> = warps
        .iter()
        .map(|part| part.first().and_then(|record| record.zone))
        .collect();

    let section = |number: i64, size: i64, read: Reader| -> Result<Vec<Vec<Record>>> {
        let parts = parts(data, number)?;
        let mut out: Vec<Vec<Record>> = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            out.push(records(
                part,
                size,
                read,
                homes.get(index).copied().flatten(),
            )?);
        }
        Ok(out)
    };

    // A rock is two records under one number, the area's own: what is drawn, and what breaks it.
    let drawn = section(MODELS, MODEL_RECORD, model)?;
    let mut models: HashMap<i64, i64> = HashMap::new();
    for part in &drawn {
        for record in part {
            models.insert(record.number, record.code);
        }
    }
    let mut rocks: Vec<Vec<Record>> = Vec::new();
    for part in section(ACTIONS, ACTION_RECORD, action)? {
        rocks.push(
            part.into_iter()
                .filter(|record| {
                    record.kind == BREAK
                        && models
                            .get(&record.number)
                            .is_some_and(|code| ROCKS.contains(code) || WATER_ROCKS.contains(code))
                })
                .map(|record| Record {
                    code: models[&record.number],
                    ..record
                })
                .collect(),
        );
    }
    let mut things = section(THINGS, THING_RECORD, thing)?;
    for record in things.iter_mut().flatten() {
        record.drawn = models.get(&record.number).copied();
    }
    Ok(Area {
        warps,
        things,
        people: section(PEOPLE, PERSON_RECORD, person)?,
        items: section(ITEMS, ITEM_RECORD, item)?,
        trainers: section(TRAINERS, TRAINER_RECORD, trainer)?,
        spots: section(SPOTS, SPOT_RECORD, spot)?,
        rocks,
        puzzles: puzzles(data)?,
        fishing: section(FISHING, FISHING_RECORD, spot)?,
        models: drawn,
        steps: section(STEPS, STEP_RECORD, step)?,
    })
}

/// The area's pushing puzzles. Ten Carat Hill's is two squares, its boulder in the east one and
/// its hole in the west, across the corridor to the cave's west (sun/big_boulder, spike 339); the
/// Ruins of Hope's is three across and nine down (sun/machamp_shove, spike 351).
fn puzzles(data: &[u8]) -> Result<Vec<Arc<Puzzle>>> {
    let sections = pack(data, ED)?;
    let body: &[u8] = sections
        .iter()
        .find(|section| py::slice(section, 0, 2) == PUSHES)
        .map_or(b"", Vec::as_slice);
    let mut found: Vec<Arc<Puzzle>> = Vec::new();
    let parts = if body.is_empty() {
        Vec::new()
    } else {
        pack(body, PUSHES)?
    };
    for part in parts {
        let count = if part.len() >= 4 { u32(&part, 0)? } else { 0 };
        let mut at = 4;
        while at < 4 + count * PUSH_RECORD {
            let head = binary::take::<16>(&part, at)?;
            let (across, down) = (
                u32(&part, at + PUSH_ACROSS)?,
                u32(&part, at + PUSH_ACROSS + 4)?,
            );
            let (side, squares) = (
                u32(&part, at + PUSH_SQUARE)?,
                u32(&part, at + PUSH_SQUARES)?,
            );
            if side != 0 && across <= PUSH_LARGEST && down <= PUSH_LARGEST {
                let mut rows: Vec<Vec<i64>> = Vec::new();
                for row in 0..down {
                    let first = squares + 4 * across * row;
                    let row = (0..across).map(|column| u32(&part, first + 4 * column));
                    rows.push(row.collect::<Result<_>>()?);
                }
                found.push(Arc::new(Puzzle {
                    code: u32(&head, 0)?,
                    x: float(&head, 1),
                    y: float(&head, 2),
                    z: float(&head, 3),
                    side,
                    squares: rows,
                }));
            }
            at += PUSH_RECORD;
        }
    }
    Ok(found)
}

/// Each ledge an area's events draw a line along, a `LEDGE` action: the line's two ends in
/// world units, and the way down it seen from above, east and south. None where `data`, the
/// area's events unpacked, is not events, an empty tuple.
///
/// The way down is away from where the record is turned: about the upright by twice the angle
/// its quaternion's y and w make, 0 looking south and a quarter turn east, which is towards
/// the higher floor on every one (spike 339).
pub fn ledge_lines(data: &[u8]) -> Result<Vec<LedgeLine>> {
    let mut found: Vec<LedgeLine> = Vec::new();
    let parts = if py::slice(data, 0, 2) == ED {
        parts(data, ACTIONS)?
    } else {
        Vec::new()
    };
    for part in parts {
        let count = if part.len() >= 4 { u32(&part, 0)? } else { 0 };
        let mut at = 4;
        while at < 4 + count * ACTION_RECORD {
            let shape = u32(&part, at + ACTION_SHAPE)?;
            let skip = u32(&part, at + ACTION_TYPE)? != LEDGE
                || shape == 0
                || shape + 0x20 > part.len() as i64
                || u32(&part, shape + 4)? != LINE;
            if !skip {
                let turned = binary::take::<16>(&part, at + ACTION_TURNED)?;
                let (y, w) = (float(&turned, 1), float(&turned, 3));
                let ends = binary::take::<24>(&part, shape + 8)?;
                let turn = 2.0 * y.atan2(w);
                found.push((
                    (float(&ends, 0), float(&ends, 1), float(&ends, 2)),
                    (float(&ends, 3), float(&ends, 4), float(&ends, 5)),
                    (-turn.sin(), -turn.cos()),
                ));
            }
            at += ACTION_RECORD;
        }
    }
    Ok(found)
}

/// `warps` with each walked across, or each hole crawled through, into another of its own
/// zone holding where that one puts the player (`Record.crosses`): Wela Volcano Park's parts lie
/// apart in one zone, up to 2,846 units over each other, joined by two pairs of paths; Po Town has
/// four pairs of holes, each end before the other, the ways round the barriers across its
/// street (`WARP_HOLE`).
/// ponytail: a warp into another zone of its area is left out, between rooms of one house or a
/// cave's floors, and so is a ladder within its zone (`WARP_UP`): add them when a way needs
/// one.
fn through(mut warps: Vec<Vec<Record>>) -> Vec<Vec<Record>> {
    let mut puts: HashMap<(Option<i64>, i64), Option<(f64, f64, f64)>> = HashMap::new();
    for record in warps.iter().flatten() {
        puts.insert((record.zone, record.number), record.put);
    }
    for record in warps.iter_mut().flatten() {
        if (record.front.is_none() || record.kind == WARP_HOLE)
            && record.leads_to == record.zone
            && let Some(&Some(put)) = puts.get(&(record.zone, record.pair))
        {
            record.crosses = vec![put];
        }
    }
    warps
}

/// A section's parts, one a zone of the area, or none for a section the file does not have.
fn parts(data: &[u8], section: i64) -> Result<Vec<Vec<u8>>> {
    let sections = pack(data, ED)?;
    let body: &[u8] = if section < sections.len() as i64 {
        &sections[section as usize]
    } else {
        b""
    };
    if body.is_empty() {
        Ok(Vec::new())
    } else {
        pack(body, py::slice(body, 0, 2))
    }
}

impl Area {
    /// `PARTED`: Area's lists a part each, the part's records all of one zone.
    fn parted(&mut self) -> [&mut Vec<Vec<Record>>; 10] {
        [
            &mut self.warps,
            &mut self.things,
            &mut self.people,
            &mut self.items,
            &mut self.trainers,
            &mut self.spots,
            &mut self.rocks,
            &mut self.fishing,
            &mut self.models,
            &mut self.steps,
        ]
    }
}

/// `area` with the zone of the one part no warp of its own names, where its zone shapes have
/// one zone no other part is (`parts.shapes`). A part's zone is its first warp's, and a part with
/// no warp was of no zone: Hano Beach's swimmers, the second part of the Hano Grand Resort's
/// area, had neither their names nor "Only this one" to rename one alone; and an area with no
/// warp at all, Ultra Space's, none for anyone in it. Every such part of both games is the one of
/// its area, with one zone of the shapes to spare, and every zone a warp gives is in the shapes
/// (2026-12-22: 71 in Ultra Sun, 22 in Sun).
pub(crate) fn homed(mut area: Area, zones: &[i64]) -> Area {
    let count = area.parted().iter().map(|parts| parts.len()).max();
    let mut homes: Vec<Option<i64>> = area
        .warps
        .iter()
        .map(|part| part.first().and_then(|warp| warp.zone))
        .collect();
    homes.resize(count.unwrap_or(0), None);
    let mut spare = zones.iter().filter(|zone| !homes.contains(&Some(**zone)));
    let (Some(&zone), None) = (spare.next(), spare.next()) else {
        return area;
    };
    let mut without = (0..homes.len()).filter(|&at| homes[at].is_none());
    let (Some(index), None) = (without.next(), without.next()) else {
        return area;
    };
    for parts in area.parted() {
        for record in parts.get_mut(index).into_iter().flatten() {
            record.zone = Some(zone);
        }
    }
    area
}

/// `area` with each crossing's places on both records of its pair (`Record.crosses`), out of
/// its zones' scripts, one a zone in the area's order.
pub(crate) fn crossed(area: &Area, scripts: &[Option<ZoneScript>]) -> Result<Area> {
    let mut things: Vec<Vec<Record>> = Vec::new();
    for (part, records) in area.things.iter().enumerate() {
        let found = scripts.get(part).and_then(Option::as_ref);
        // Python's dict by (x, z), floats only compared: few records a part.
        let mut places: Vec<((f64, f64), Vec<(f64, f64, f64)>)> = Vec::new();
        let mut opens: Vec<((f64, f64), (i64, i64))> = Vec::new();
        for record in records {
            let Some(found) = found else {
                continue;
            };
            if !CROSSINGS.contains(&record.kind) || record.when.is_some() {
                continue;
            }
            let to = found.moves_to(record.code, (record.x, record.z), CROSSING_REACH)?;
            if let Some(to) = to {
                let key = (record.x, record.z);
                match places.iter_mut().find(|(at, _)| *at == key) {
                    Some((_, all)) => all.push(to),
                    None => places.push((key, vec![to])),
                }
                if let Some(story) = found.opens(record.code)? {
                    match opens.iter_mut().find(|(at, _)| *at == key) {
                        Some((_, held)) => *held = story,
                        None => opens.push((key, story)),
                    }
                }
            }
        }
        things.push(
            records
                .iter()
                .map(|record| {
                    let key = (record.x, record.z);
                    match places.iter().find(|(at, _)| *at == key) {
                        Some((_, all)) if CROSSINGS.contains(&record.kind) => Record {
                            crosses: all.clone(),
                            opens: opens
                                .iter()
                                .find(|(at, _)| *at == key)
                                .map(|(_, story)| *story),
                            ..record.clone()
                        },
                        _ => record.clone(),
                    }
                })
                .collect(),
        );
    }
    Ok(Area {
        things,
        ..area.clone()
    })
}

/// A part's records, each read by `read` from the part, the record's offset and the part's
/// zone.
fn records(part: &[u8], size: i64, read: Reader, zone: Option<i64>) -> Result<Vec<Record>> {
    let mut out: Vec<Record> = Vec::new();
    if part.len() < 4 {
        return Ok(out);
    }
    let end = 4 + u32(part, 0)? * size;
    let mut at = 4;
    while at < end {
        out.push(read(part, at, zone)?);
        at += size;
    }
    Ok(out)
}

/// A little-endian f32 of bytes `struct.unpack_from` already took, as the float it is.
fn float(raw: &[u8], index: usize) -> f64 {
    f32::from_le_bytes(raw[index * 4..index * 4 + 4].try_into().expect("4 bytes")) as f64
}

fn place(part: &[u8], at: i64) -> Result<(f64, f64)> {
    let raw = binary::take::<12>(part, at + 4)?;
    Ok((float(&raw, 0), float(&raw, 2)))
}

fn warp(part: &[u8], at: i64, _zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    let kind = u32(part, at + WARP_TYPE)?;
    let front = binary::take::<12>(part, at + WARP_FRONT)?;
    let hidden = u32(part, at + WARP_HIDDEN)?;
    Ok(Record {
        x,
        z,
        shape: shape(part, u32(part, at + WARP_SHAPE)?)?,
        zone: Some(u16(part, at + WARP_ZONE)?),
        leads_to: Some(u16(part, at + WARP_TO)?),
        kind,
        number: u32(part, at + NUMBER)?,
        pair: u32(part, at + WARP_PAIR)?,
        version: u32(part, at + WARP_VERSION)?,
        when: match hidden {
            0 => None,
            _ => Some((hidden, u32(part, at + WARP_HELD)?)),
        },
        put: Some((float(&front, 0), float(&front, 1), float(&front, 2))),
        front: (u32(part, at + WARP_ENTERED)? != 0).then(|| (float(&front, 0), float(&front, 2))),
        ..Default::default()
    })
}

fn thing(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    let (kind, at_shape) = (u32(part, at + THING_KIND)?, u32(part, at + THING_SHAPE)?);
    let hidden = u32(part, at + THING_HIDDEN)?;
    let mut front = None;
    if kind == CHAMBER_DOOR {
        let raw = binary::take::<16>(part, at + THING_TURNED)?;
        let (y, w) = (float(&raw, 1), float(&raw, 3));
        let (turn, reach) = (2.0 * y.atan2(w), radius(part, at_shape)?);
        front = Some((x + reach * turn.sin(), z + reach * turn.cos()));
    }
    Ok(Record {
        x,
        z,
        shape: shape(part, at_shape)?,
        zone,
        when: match hidden {
            0 => None,
            _ => Some((hidden, u32(part, at + THING_HELD)?)),
        },
        kind,
        code: u32(part, at + THING_CODE)?,
        number: u32(part, at + NUMBER)?,
        front,
        height: Some(f32(part, at + 8)?),
        ..Default::default()
    })
}

fn person(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    Ok(Record {
        x,
        z,
        shape: None,
        zone,
        script: u32(part, at + PERSON_TALK)?,
        code: u32(part, at + PERSON_MODEL)?,
        number: u32(part, at + NUMBER)?,
        ..Default::default()
    })
}

fn trainer(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    Ok(Record {
        x,
        z,
        shape: None,
        zone,
        kind: u32(part, at + TRAINER_FLAG)? - TRAINER_FLAGS,
        code: u32(part, at + TRAINER_MODEL)?,
        number: u32(part, at + NUMBER)?,
        ..Default::default()
    })
}

fn model(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    Ok(Record {
        x,
        z,
        shape: None,
        zone,
        code: u32(part, at + MODEL_MODEL)?,
        number: u32(part, at + NUMBER)?,
        ..Default::default()
    })
}

fn action(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    Ok(Record {
        x,
        z,
        shape: None,
        zone,
        kind: u32(part, at + ACTION_TYPE)?,
        number: u32(part, at + NUMBER)?,
        ..Default::default()
    })
}

/// Team Rocket's Castle's tables, or none where they are not where they were measured: an
/// edited game's other scripts cost it the castle alone, not the map.
fn castle(rom: &Rom) -> Result<Castle> {
    match Castle::load(rom) {
        Err(error)
            if [
                Kind::RomError,
                Kind::StructError,
                Kind::IndexError,
                Kind::KeyError,
                Kind::ValueError,
            ]
            .iter()
            .any(|&kind| error.is(kind)) =>
        {
            Ok(Castle::default())
        }
        found => found,
    }
}

fn step(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    let at_shape = u32(part, at + STEP_SHAPE)?;
    let mut shape = round(part, at_shape, x, z)?;
    if let Some(wide) = &shape
        && u32(part, at_shape + 4)? == BOX
    {
        // As deep as it is, not as it is wide: a statue's sight is 15 by 160 (`castle`).
        let (middle, deep) = (f32(part, at_shape + 0x10)?, f32(part, at_shape + 0x2C)?);
        shape = Some(Shape {
            north: middle - deep,
            south: middle + deep,
            ..wide.clone()
        });
    }
    Ok(Record {
        x,
        z,
        shape,
        zone,
        number: u32(part, at + NUMBER)?,
        armed: Some((u32(part, at + STEP_WORK)?, u32(part, at + STEP_VALUE)?)),
        ..Default::default()
    })
}

fn spot(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    Ok(Record {
        x,
        z,
        shape: None,
        zone,
        ..Default::default()
    })
}

fn item(part: &[u8], at: i64, zone: Option<i64>) -> Result<Record> {
    let (x, z) = place(part, at)?;
    Ok(Record {
        x,
        z,
        shape: round(part, u32(part, at + ITEM_SHAPE)?, x, z)?,
        zone,
        kind: u32(part, at + ITEM_LIES)?,
        code: u32(part, at + ITEM_ITEM)?,
        number: u32(part, at + NUMBER)?,
        ..Default::default()
    })
}

/// Where a shape reaches, a cylinder as far round the record's own place as it does, which
/// `shape` halves: for a step, walked onto, and an item, taken from anywhere in it.
fn round(part: &[u8], at: i64, x: f64, z: f64) -> Result<Option<Shape>> {
    let shape = shape(part, at)?;
    if shape.is_none() || u32(part, at + 4)? != CYLINDER {
        return Ok(shape);
    }
    let reach = radius(part, at)?;
    Ok(Some(Shape {
        west: x - reach,
        north: z - reach,
        east: x + reach,
        south: z + reach,
    }))
}

/// `min(a, b)`: `a`, unless `b` is less, so a NaN keeps whichever came first as Python's does.
fn least(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// `max(a, b)`, as `least` is `min`.
fn greatest(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// How far round its middle a `CYLINDER` reaches: its first number, its height the next.
fn radius(part: &[u8], at: i64) -> Result<f64> {
    Ok(float(&binary::take::<4>(part, at + 0x14)?, 0))
}

/// Where a shape reaches, or None for a kind not seen.
/// ponytail: a cylinder is taken as its radius wide and its height deep, and a box as half its
/// width each way, unturned. A thing is listed by that and a way to it ended beside it, near
/// enough for every thing but the League's doors; read whole, a way would end beside a range,
/// past where A works. Right for a step, walked onto (`_step`). A cylinder that fits in a cell is
/// no deeper than it is wide: a sparkle's is 20 round, and taken 150 deep, the one under Route 2's
/// tree in Ultra Sun was led to from behind the wall north of it, where A did nothing
/// (spike 370).
pub(crate) fn shape(part: &[u8], at: i64) -> Result<Option<Shape>> {
    if at + 8 > part.len() as i64 {
        return Ok(None);
    }
    let kind = u32(part, at + 4)?;
    if kind == CYLINDER {
        let raw = binary::take::<20>(part, at + 8)?;
        let (x, z, width, depth) = (
            float(&raw, 0),
            float(&raw, 2),
            float(&raw, 3),
            float(&raw, 4),
        );
        let depth = if width < SMALL { width } else { depth };
        return Ok(Some(Shape {
            west: x - width / 2.0,
            north: z - depth / 2.0,
            east: x + width / 2.0,
            south: z + depth / 2.0,
        }));
    }
    if kind == BOX {
        let raw = binary::take::<12>(part, at + 8)?;
        let (x, z) = (float(&raw, 0), float(&raw, 2));
        let radius = float(&binary::take::<4>(part, at + 0x24)?, 0);
        return Ok(Some(Shape {
            west: x - radius,
            north: z - radius,
            east: x + radius,
            south: z + radius,
        }));
    }
    if kind == LINE {
        let raw = binary::take::<24>(part, at + 8)?;
        let (ax, az, bx, bz) = (
            float(&raw, 0),
            float(&raw, 2),
            float(&raw, 3),
            float(&raw, 5),
        );
        return Ok(Some(Shape {
            west: least(ax, bx),
            north: least(az, bz),
            east: greatest(ax, bx),
            south: greatest(az, bz),
        }));
    }
    Ok(None)
}
