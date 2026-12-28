//! Poké Pelago's isle: the beans, the Pokémon and the rest a touch reaches, by name and place.
//!
//! The Pelago is worked by touch alone, and all but its buttons (`sm.touch_targets`) are models of
//! the isle's scene. The game hit-tests a touch against where each model's place falls on the
//! screen through the scene's camera (`Resort` +0xdcac in Sun), in this order, the first hit
//! answering: the isle's fixed things, the beans on the ground, the berry plants, the beanstalk,
//! and the Pokémon, the nearest to the camera first (spike 360, from Sun's decompile; the beans,
//! the beanstalk, the crate and a Pokémon tapped live):
//!
//! ```text
//! process  +0x2e4 -> the isle's draw
//! draw     +0x328 -> its data    +0x720 -> its camera    +0xd30, +0xd59 u8 take a touch
//!          +0x340 20 beans, 0xc each: its model, a word, its state, 0 on the ground
//!          +0x430 -> the Bean Bottle washed up    +0x438 its state, 0 on the ground
//!          +0x43c 21 Pokémon, 0xc each: u16 species    +0x964 f32 how high they stand
//!          +0xa08 a word a Pokémon, not 0 where it is on the isle
//!          +0x740 -> where 18 berry plants stand, three f32 each
//!          +0x74c, +0x750, +0x754, +0x758, +0x75c -> an isle's fixed things (`THINGS`), 0x10
//!          each: where, three f32, then s16 when it is there, 6 ending the list, s16 what it is
//!          +0x9b0 -> the Pokémon's joints: +0x04 -> a list, +0xd0 how many, +0x100 -> the first,
//!          0x10c each: +0x54, +0x64, +0x74 f32 where, +0x108 -> its name, "joint01" the first's
//! data     +0x18 -> the save's Pelago    +0x2c which isle    +0x34 takes a touch
//! save     +0x55dc u16 the berry of each plant    +0x5644 how much of the introduction is done
//!          +0x5650 u8 the beans the player has of each of 15 kinds, numbered as a bean's on the
//!          ground is (`KINDS_OF`)    +0x565f u8 each isle's level
//!          +0x5664 u8 the beans put in each isle's crate, never counted down: their time is
//!          (`CRATE_TIMES`)    +0x5689 u8 each bean's kind    +0x569d u8 a plant with berries
//!          to pick    +0x34a6, +0x453e 18 Pokémon at play on Evelup and as many in Avue's
//!          springs, 0xec each, a record as the Boxes keep one and a word, six a group
//!          (`GetGimPokemon`, `GetHotSpaPokemon`, alike in Sun and Ultra Sun)
//! model    +0x04 -> its node, whose +0x20 is where, three f32
//! camera   +0x68 u8 how it is aimed, 0 turned    +0x70 where    +0x94 its turn, a quaternion
//!          +0xac f32 its height in radians    +0xb0 f32 its width over its height
//! ```
//!
//! The camera drifts, so everything is placed as it is asked for, as a key is pressed.
//!
//! Bound by:
//! - ADR-0009: a target is a thing the game hit-tests, tapped where the game would find it.
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.
//! - ADR-0036: what the game draws and never names is said in pa3ds's own words, out of a data
//!   file.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, s16, u16, u32};
use crate::core::clips::sum;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::pokemon;
use crate::games::common::touch::{HEIGHT, Target, WIDTH, in_order};
use crate::games::sm::SPECIES_MAX;
use crate::py::{self, Error, Kind, Result};

pub const PROCESS: &str = "N3App6Resort10ResortProcE";
pub const DRAW_CLASS: &str = "N3App6Resort16ResortIslandDrawE";
pub const DRAW: i64 = 0x2E4;
pub const DATA: i64 = 0x328;
pub const BEANS: i64 = 0x340;
pub const BOTTLE: i64 = 0x430;
pub const BOTTLE_STATE: i64 = 0x438;
pub const SPECIES: i64 = 0x43C;
pub const CAMERA: i64 = 0x720;
pub const PLANTS: i64 = 0x740;
pub const LIFT: i64 = 0x964;
pub const JOINTS: i64 = 0x9B0;
pub const HERE: i64 = 0xA08;
pub const TAKES: [i64; 2] = [0xD30, 0xD59];
/// Where the draw keeps each isle's fixed things, by the isle's number.
pub const THINGS: [i64; 5] = [0x758, 0x74C, 0x754, 0x75C, 0x750];
pub const SAVE: i64 = 0x18;
pub const ISLE: i64 = 0x2C;
pub const OPEN: i64 = 0x34;
pub const BERRIES: i64 = 0x55DC;
pub const PROGRESS: i64 = 0x5644;
pub const LEVELS: i64 = 0x565F;
pub const KINDS: i64 = 0x5689;
pub const RIPE: i64 = 0x569D;
pub const HAVE: i64 = 0x5650;
pub const IN_CRATES: i64 = 0x5664;
/// Where the save keeps the Pokémon in the groups of an isle, by the isle's number.
pub const STAYING: [(i64, i64); 2] = [(3, 0x34A6), (4, 0x453E)];
/// A staying Pokémon's bytes, and how many of them, or of the berry plants, a group is.
pub const STAY: i64 = 0xEC;
/// A staying Pokémon's bytes, and how many of them, or of the berry plants, a group is.
pub const IN_GROUP: i64 = 6;
/// Where the save keeps how long each isle's crate has left, by the isle's number: seconds,
/// minutes and hours, a byte each, all 0xff or all 0 with none (`Resort` +0x15bec).
pub const CRATE_TIMES: [i64; 5] = [0x5680, 0x56E5, 0x56EC, 0x56EF, 0x5701];
pub const MOST_BEANS: i64 = 20;
pub const MOST_PLANTS: i64 = 18;
pub const MOST_POKEMON: i64 = 21;
pub const MOST_THINGS: i64 = 16;
pub const MOST_JOINTS: i64 = 96;
pub const BEAN: i64 = 0xC;
pub const SIMPLE: i64 = 0xC;
pub const THING: i64 = 0x10;
pub const JOINT: i64 = 0x10C;
pub const JOINT_NAME: i64 = 0x108;
pub const PLACE: i64 = 0x20;
pub const AIM: i64 = 0x68;
pub const AT: i64 = 0x70;
pub const TURN: i64 = 0x94;
pub const TALL: i64 = 0xAC;
pub const WIDE: i64 = 0xB0;
// The isles' numbers: the beanstalk's, the berries', the cave's, the exercise and the springs.
pub const ABEENS: i64 = 0;
pub const APLENNY: i64 = 1;
pub const APHUN: i64 = 2;
pub const EVELUP: i64 = 3;
pub const AVUE: i64 = 4;
// What of the introduction is done before the game hit-tests each.
pub const THINGS_OPEN: i64 = 0x7;
pub const STALK_OPEN: i64 = 0x3;
pub const POKEMON_OPEN: i64 = 0x10;
/// Mohn has told of the crate, which then answers nothing until `POKEMON_OPEN`, the raft hut
/// visited (`Resort` +0x1a63c; sun_poke_pilago_tutorial, tapped in vain at 127.48 s).
pub const CRATE_TOLD: i64 = 0x8;
/// The kinds of bean, seven numbers the first two and one the last (`GetGroundBeansRank`), and
/// the order the crate counts them in.
pub const KINDS_OF: [&str; 3] = ["plain", "patterned", "rainbow"];
pub const NO_BEAN: i64 = 0xF;
// What a fixed thing is: the bean crate, what the cave's and the exercise isle's choice is made
// at, the isle's three fields or groups, what the cave's explorers have found, the Bean Bottle.
pub const CRATE: i64 = 0;
pub const CHOICE: i64 = 1;
pub const GROUPS: [i64; 3] = [2, 3, 4];
pub const FINDS: i64 = 6;
pub const WASHED_UP: i64 = 8;
/// The system text file of the Pelago's words, the game's own names for these among them.
pub const NAMES: i64 = 76;
pub const CRATE_NAME: i64 = 9;
pub const FINDS_NAME: i64 = 66;
pub const CHOICE_NAMES: [(i64, i64); 2] = [(APHUN, 93), (EVELUP, 94)];
pub const GROUP_NAMES: [(i64, i64); 3] = [(APLENNY, 44), (EVELUP, 69), (AVUE, 76)];
pub const ITEMS: i64 = 36;
/// The system text file of the species' names, an Egg's first.
pub const SPECIES_NAMES: i64 = 55;
// How high up the beanstalk the game tests for a touch.
pub const STALK_FROM: f64 = 30.0;
pub const STALK_STEP: f64 = 50.0;
pub const STALK_POINTS: i64 = 9;
// Where a tap may go on a bean, hit within 10 pixels of its place, and on anything else, hit
// within 15 across, 30 above and 5 below: the first that hits nothing tested before it.
pub const SMALL: [(i64, i64); 5] = [(0, 0), (-6, 0), (6, 0), (0, -6), (0, 6)];
pub const LARGE: [(i64, i64); 9] = [
    (0, -12),
    (-9, -12),
    (9, -12),
    (0, -24),
    (0, 0),
    (-9, -24),
    (9, -24),
    (-9, 0),
    (9, 0),
];

/// The crate's arrows' panes, four a kind of bean: ten more, ten fewer, one more, one fewer.
pub const ARROW: &str = "CounterCursor_";

pub type Place = (f64, f64, f64);

/// `Callable[[int, int], str | None]`: a line of Sun's system text, by its file and number.
pub type Line = Rc<dyn Fn(i64, i64) -> Option<String>>;
/// `Callable[[int], str | None]`: a Pokémon's name by its number.
pub type SpeciesName = Rc<dyn Fn(i64) -> Option<String>>;
/// `Callable[[], int | None]`: the process running.
pub type Process = Rc<dyn Fn() -> Option<i64>>;

/// Something the game hit-tests before it is placed on the screen: what tells it from the rest,
/// its name, where it stands, and whether it is a bean.
type Thing = (i64, String, Place, bool);

/// What an arrow over or under a number does, by its pane: "Plain Beans up 10" for the bean
/// crate's on that `kind` of bean, "up 10" for any other; None for another pane.
pub fn arrow(pane: &str, kind: Option<i64>) -> Result<Option<String>> {
    let Some(which) = (0..4).find(|at| pane == format!("{ARROW}0{at}")) else {
        return Ok(None);
    };
    let count: i64 = if which < 2 { 10 } else { 1 };
    let change = if which % 2 != 0 { "fewer" } else { "more" };
    let Some(kind) = kind else {
        return Ok(Some(own(&format!("pelago-{change}"), &[("count", &count)])));
    };
    // A kind below none counts back from the last, as Python's indexing does.
    let at = if kind < 0 {
        kind + KINDS_OF.len() as i64
    } else {
        kind
    };
    let of = KINDS_OF
        .get(at as usize)
        .ok_or_else(|| Error::index("tuple index out of range"))?;
    Ok(Some(own(
        &format!("pelago-{change}-beans"),
        &[
            ("count", &count),
            ("beans", &own(&format!("pelago-beans-{of}"), &[])),
        ],
    )))
}

/// Whether a fixed thing is on an isle of this level, by its list's word for when.
pub fn there(when: i64, level: i64) -> bool {
    match when {
        0 => true,
        1 => level > 1,
        2 => level >= 3,
        3 => level == 1,
        4 => level == 2,
        5 => level == 3,
        _ => false,
    }
}

/// Something the game hit-tests: what tells it from the rest, its name and its pixel.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    key: i64,
    name: String,
    x: i64,
    y: i64,
    small: bool,
}

impl Found {
    /// Whether a touch here is on it.
    fn hit(&self, x: i64, y: i64) -> bool {
        if self.small {
            return (x - self.x).abs() < 10 && (y - self.y).abs() < 10;
        }
        (x - self.x).abs() < 15 && -30 < y - self.y && y - self.y < 5
    }
}

/// Each thing a tap can reach, tapped on the screen, off every button (`free`) and off everything
/// the game tests before it: `found` is in that order. The beans come first, then the rest, each
/// in reading order: a bean tapped is gone, and the next key of touch mode, finding it so, goes to
/// the first target, which is the next bean.
fn reached(found: &[Found], free: &dyn Fn(i64, i64) -> bool) -> Vec<Target> {
    let mut beans: Vec<Target> = Vec::new();
    let mut others: Vec<Target> = Vec::new();
    for (i, thing) in found.iter().enumerate() {
        let points: &[(i64, i64)] = if thing.small { &SMALL } else { &LARGE };
        for &(across, down) in points {
            let (x, y) = (thing.x + across, thing.y + down);
            if (0..WIDTH).contains(&x)
                && (0..HEIGHT).contains(&y)
                && free(x, y)
                && !found[..i].iter().any(|other| other.hit(x, y))
            {
                let height = if thing.small { 20.0 } else { 35.0 };
                let target = Target::new(thing.key, &thing.name, x, y, -y as f64, height);
                if thing.small {
                    beans.push(target);
                } else {
                    others.push(target);
                }
                break;
            }
        }
    }
    let mut out = in_order(&beans);
    out.extend(in_order(&others));
    out
}

type Vector = [f64; 3];

/// The scene's camera, which says where on the touch screen a place is.
struct Camera {
    at: Vector,
    right: Vector,
    up: Vector,
    back: Vector,
    half: f64,
    wide: f64,
}

impl Camera {
    fn new(head: &[u8]) -> Result<Self> {
        let at = [f32(head, AT)?, f32(head, AT + 4)?, f32(head, AT + 8)?];
        let (x, y, z, w) = (
            f32(head, TURN)?,
            f32(head, TURN + 4)?,
            f32(head, TURN + 8)?,
            f32(head, TURN + 12)?,
        );
        let squares = x * x + y * y + z * z + w * w;
        let n = 2.0 / if squares == 0.0 { 1.0 } else { squares };
        Ok(Camera {
            at,
            right: [
                1.0 - n * (y * y + z * z),
                n * (x * y + w * z),
                n * (x * z - w * y),
            ],
            up: [
                n * (x * y - w * z),
                1.0 - n * (x * x + z * z),
                n * (y * z + w * x),
            ],
            back: [
                n * (x * z + w * y),
                n * (y * z - w * x),
                1.0 - n * (x * x + y * y),
            ],
            half: 1.0 / (f32(head, TALL)? / 2.0).tan(),
            wide: f32(head, WIDE)?,
        })
    }

    /// How far a place is from the camera.
    ///
    /// `math.dist` of three, where `py` has the `hypot` of two alone: one within the other differs
    /// from it in the last bit at most, and this only says which of two Pokémon is the nearer.
    fn far(&self, place: Place) -> f64 {
        let [x, y, z] = self.at;
        py::hypot(py::hypot(place.0 - x, place.1 - y), place.2 - z)
    }

    /// The pixel a place falls on, off the screen too, or None behind the camera.
    fn pixel(&self, place: Place) -> Result<Option<(i64, i64)>> {
        let to = [
            place.0 - self.at[0],
            place.1 - self.at[1],
            place.2 - self.at[2],
        ];
        // Python's `sum`, compensated.
        let [across, up, back] = [self.right, self.up, self.back]
            .map(|axis| sum(axis.into_iter().zip(to).map(|(a, b)| a * b)));
        if back >= 0.0 {
            return Ok(None);
        }
        if self.wide == 0.0 {
            return Err(Error::new(Kind::ZeroDivisionError, "division by zero"));
        }
        Ok(Some((
            py::int((self.half / self.wide * across / -back * 0.5 + 0.5) * (WIDTH - 1) as f64)?,
            py::int((-self.half * up / -back * 0.5 + 0.5) * (HEIGHT - 1) as f64)?,
        )))
    }
}

/// What a touch reaches on the isle shown, while Poké Pelago runs.
pub struct Pelago {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    process: Process,
    line: Line,
    species: SpeciesName,
    /// The list of joints last read, and where each is by its name.
    joints: RefCell<(i64, IndexMap<String, i64>)>,
}

impl Pelago {
    /// `process` is the process running, `line` a line of Sun's system text, and `species` a
    /// Pokémon's name by its number.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        process: Process,
        line: Line,
        species: SpeciesName,
    ) -> Self {
        Pelago {
            memory,
            names,
            process,
            line,
            species,
            joints: RefCell::new((0, IndexMap::new())),
        }
    }

    /// The beans the player has, a line a kind: "Plain Beans 162".
    pub fn beans(&self) -> Result<Vec<String>> {
        let data = self.data()?;
        if data == 0 {
            return Ok(Vec::new());
        }
        let counts = self.memory.read(self.word(data + SAVE)? + HAVE, NO_BEAN)?;
        Ok(KINDS_OF
            .iter()
            .enumerate()
            .map(|(i, kind)| {
                let at = 7 * i as i64;
                let held = py::slice(&counts, at, at + 7);
                let count: i64 = held.iter().map(|&count| i64::from(count)).sum();
                own(
                    "pelago-beans",
                    &[
                        ("beans", &own(&format!("pelago-beans-{kind}"), &[])),
                        ("count", &count),
                    ],
                )
            })
            .collect())
    }

    /// The beans put in the isle's crate, none once their time is up: "Poké Bean Crate: 20". None
    /// for an isle with no crate yet.
    ///
    /// Python's `crate`, a word Rust keeps for itself.
    pub fn crate_(&self) -> Result<Option<String>> {
        let data = self.data()?;
        if data == 0 {
            return Ok(None);
        }
        let isle = self.word(data + ISLE)?;
        let Some(times) = CRATE_TIMES.get(isle as usize) else {
            return Ok(None);
        };
        let save = self.word(data + SAVE)?;
        let Some(name) = (self.line)(NAMES, CRATE_NAME) else {
            return Ok(None);
        };
        if self.byte(save + LEVELS + isle)? == 0 {
            return Ok(None);
        }
        let left = self.memory.read(save + times, 3)?;
        let going = left.iter().any(|&part| part != 0) && left != b"\xff\xff\xff";
        let count = if going {
            self.byte(save + IN_CRATES + isle)?
        } else {
            0
        };
        Ok(Some(own(
            "pelago-crate",
            &[("crate", &name), ("count", &count)],
        )))
    }

    /// What the top screen draws under each of the isle's three fields or groups, in pictures
    /// alone: a field's Berries, each with how many plants are of it, "Oran Berry 4, Pecha Berry
    /// 2", and a group's Pokémon, each with its level, the screen's own words of it by its place
    /// among the 18, "Diglett Lv.21". An Egg has none. Empty for an isle with neither.
    pub fn groups(&self, levels: &IndexMap<i64, String>) -> Result<Vec<String>> {
        let data = self.data()?;
        if data == 0 {
            return Ok(Vec::new());
        }
        let (isle, save) = (self.word(data + ISLE)?, self.word(data + SAVE)?);
        let named: Vec<Vec<String>> = if isle == APLENNY {
            let read = self.memory.read(save + BERRIES, 2 * MOST_PLANTS)?;
            let planted = (0..MOST_PLANTS)
                .map(|i| u16(&read, 2 * i))
                .collect::<Result<Vec<_>>>()?;
            planted
                .chunks(IN_GROUP as usize)
                .map(|field| {
                    // `Counter(...).items()`: in the order first met.
                    let mut counted: IndexMap<i64, i64> = IndexMap::new();
                    for &berry in field {
                        *counted.entry(berry).or_default() += 1;
                    }
                    counted
                        .into_iter()
                        .filter(|&(berry, _count)| berry != 0)
                        .filter_map(|(berry, count)| {
                            let name = (self.line)(ITEMS, berry).filter(|name| !name.is_empty())?;
                            Some(own("pelago-beans", &[("beans", &name), ("count", &count)]))
                        })
                        .collect()
                })
                .collect()
        } else if let Some(&(_, first)) = STAYING.iter().find(|(of, _)| *of == isle) {
            let staying = (0..MOST_PLANTS)
                .map(|i| {
                    let level = levels.get(&i).map_or("", String::as_str);
                    self.staying(save + first + STAY * i, level)
                })
                .collect::<Result<Vec<_>>>()?;
            staying
                .chunks(IN_GROUP as usize)
                .map(|group| {
                    group
                        .iter()
                        .filter(|one| !one.is_empty())
                        .cloned()
                        .collect()
                })
                .collect()
        } else {
            return Ok(Vec::new());
        };
        Ok(named.iter().map(|group| group.join(", ")).collect())
    }

    /// One of a group's Pokémon, or "" for an empty place.
    fn staying(&self, record: i64, level: &str) -> Result<String> {
        let Some(one) = pokemon::stored(&*self.memory, record, SPECIES_MAX)? else {
            return Ok(String::new());
        };
        if one.egg {
            return Ok((self.line)(SPECIES_NAMES, 0).unwrap_or_default());
        }
        let name = (self.species)(one.species).unwrap_or_default();
        Ok(py::strip(&format!("{name} {level}")).to_string())
    }

    /// The isle's data, or 0 while no isle is drawn.
    fn data(&self) -> Result<i64> {
        match self.draw()? {
            0 => Ok(0),
            draw => self.word(draw + DATA),
        }
    }

    fn draw(&self) -> Result<i64> {
        let draw = match (self.process)() {
            None | Some(0) => 0,
            Some(process) => self.word(process + DRAW)?,
        };
        if draw != 0 && self.names.of_object(draw)?.as_deref() == Some(DRAW_CLASS) {
            Ok(draw)
        } else {
            Ok(0)
        }
    }

    /// Everything on the isle a tap reaches now, `free` saying no button lies over a pixel.
    pub fn targets(&self, free: &dyn Fn(i64, i64) -> bool) -> Result<Vec<Target>> {
        let draw = self.draw()?;
        if draw == 0 {
            return Ok(Vec::new());
        }
        for at in TAKES {
            if self.byte(draw + at)? == 0 {
                return Ok(Vec::new());
            }
        }
        let data = self.word(draw + DATA)?;
        let camera = self.memory.read(self.word(draw + CAMERA)?, WIDE + 4)?;
        if self.word(data + OPEN)? == 0 || camera[AIM as usize] != 0 || f32(&camera, TALL)? == 0.0 {
            return Ok(Vec::new());
        }
        let lens = Camera::new(&camera)?;
        let (save, isle) = (self.word(data + SAVE)?, self.word(data + ISLE)?);
        let mut found: Vec<Found> = Vec::new();
        self.found(draw, save, isle, &lens, &mut |(key, name, place, small)| {
            if let Some((x, y)) = lens.pixel(place)? {
                found.push(Found {
                    key,
                    name,
                    x,
                    y,
                    small,
                });
            }
            Ok(())
        })?;
        Ok(reached(&found, free))
    }

    /// Everything the game hit-tests, in its order: what tells it from the rest, its name, where
    /// it stands, and whether it is a bean.
    ///
    /// Python's is a generator, each thing placed before the next is read: `out` is told each.
    fn found(
        &self,
        draw: i64,
        save: i64,
        isle: i64,
        lens: &Camera,
        out: &mut dyn FnMut(Thing) -> Result<()>,
    ) -> Result<()> {
        let done = self.word(save + PROGRESS)?;
        if done & THINGS_OPEN == THINGS_OPEN && isle < THINGS.len() as i64 {
            self.things(draw, save, isle, out)?;
        }
        self.on_the_ground(draw, save, out)?;
        if isle == APLENNY {
            self.plants(draw, save, out)?;
        }
        if isle == ABEENS && done & STALK_OPEN == STALK_OPEN {
            let name = own("pelago-beanstalk", &[]);
            // One target, at the first of its points on the screen from the ground up.
            for i in 0..STALK_POINTS {
                let place = (0.0, STALK_FROM + STALK_STEP * i as f64, 0.0);
                if let Some((x, y)) = lens.pixel(place)?
                    && (0..WIDTH).contains(&x)
                    && (30..HEIGHT).contains(&y)
                {
                    out((draw, name, place, false))?;
                    break;
                }
            }
        }
        if done & POKEMON_OPEN != 0 {
            let pokemon = self.pokemon(draw)?;
            for one in py::sorted_by_lt(pokemon, |a, b| lens.far(a.2) < lens.far(b.2)) {
                out(one)?;
            }
        }
        Ok(())
    }

    /// The isle's fixed things of its level.
    fn things(
        &self,
        draw: i64,
        save: i64,
        isle: i64,
        out: &mut dyn FnMut(Thing) -> Result<()>,
    ) -> Result<()> {
        let table = self.word(draw + THINGS[isle as usize])?;
        let level = self.byte(save + LEVELS + isle)?;
        let done = self.word(save + PROGRESS)?;
        let idle = done & (CRATE_TOLD | POKEMON_OPEN) == CRATE_TOLD;
        for i in 0..MOST_THINGS {
            let at = table + THING * i;
            let head = self.memory.read(at, THING)?;
            let (when, what) = (s16(&head, 12)?, s16(&head, 14)?);
            if when == 6 || table == 0 {
                return Ok(());
            }
            if what == CRATE && idle {
                continue;
            }
            if there(when, level)
                && let Some(name) = self
                    .thing(draw, isle, what)?
                    .filter(|name| !name.is_empty())
            {
                let place = (f32(&head, 0)?, f32(&head, 4)?, f32(&head, 8)?);
                out((at, name, place, false))?;
            }
        }
        Ok(())
    }

    /// What a fixed thing is called, in the game's words for it where it has them.
    fn thing(&self, draw: i64, isle: i64, what: i64) -> Result<Option<String>> {
        let named = |names: &[(i64, i64)]| {
            let found = names.iter().find(|(of, _)| *of == isle);
            found.map(|&(_, line)| line)
        };
        if what == CRATE {
            return Ok((self.line)(NAMES, CRATE_NAME));
        }
        if what == CHOICE
            && let Some(line) = named(&CHOICE_NAMES)
        {
            return Ok((self.line)(NAMES, line));
        }
        if GROUPS.contains(&what)
            && let Some(line) = named(&GROUP_NAMES)
        {
            return Ok((self.line)(NAMES, line + what - GROUPS[0]));
        }
        if what == FINDS {
            let name = (self.line)(NAMES, FINDS_NAME).unwrap_or_default();
            let name = name.trim_end_matches([' ', ':']);
            return Ok((!name.is_empty()).then(|| name.to_string()));
        }
        if what == WASHED_UP
            && self.word(draw + BOTTLE)? != 0
            && self.word(draw + BOTTLE_STATE)? == 0
        {
            return Ok(Some(own("pelago-bottle", &[])));
        }
        Ok(None)
    }

    /// The beans on the ground, by their kind.
    ///
    /// Python's `_beans`, beside the `beans` the player has.
    fn on_the_ground(
        &self,
        draw: i64,
        save: i64,
        out: &mut dyn FnMut(Thing) -> Result<()>,
    ) -> Result<()> {
        let beans = self.memory.read(draw + BEANS, BEAN * MOST_BEANS)?;
        let kinds = self.memory.read(save + KINDS, MOST_BEANS)?;
        for (i, &kind) in kinds.iter().enumerate() {
            let (i, kind) = (i as i64, i64::from(kind));
            let model = u32(&beans, BEAN * i)?;
            if model == 0 || u32(&beans, BEAN * i + 8)? != 0 || kind >= NO_BEAN {
                continue;
            }
            let name = KINDS_OF[(kind / 7).min(2) as usize];
            out((
                draw + BEANS + BEAN * i,
                own(&format!("pelago-bean-{name}"), &[]),
                self.place(self.word(model + 4)? + PLACE)?,
                true,
            ))?;
        }
        Ok(())
    }

    /// The berry plants, by the berry, and said ripe with berries to pick.
    fn plants(&self, draw: i64, save: i64, out: &mut dyn FnMut(Thing) -> Result<()>) -> Result<()> {
        let berries = self.memory.read(save + BERRIES, 2 * MOST_PLANTS)?;
        let ripe = self.memory.read(save + RIPE, MOST_PLANTS)?;
        let table = self.word(draw + PLANTS)?;
        for i in 0..MOST_PLANTS {
            let berry = u16(&berries, 2 * i)?;
            if berry != 0
                && let Some(name) = (self.line)(ITEMS, berry).filter(|name| !name.is_empty())
            {
                let said = if ripe[i as usize] != 0 {
                    own("pelago-ripe", &[("berry", &name)])
                } else {
                    name
                };
                out((table + 12 * i, said, self.place(table + 12 * i)?, false))?;
            }
        }
        Ok(())
    }

    /// The Pokémon on the isle, each where its joint stands.
    fn pokemon(&self, draw: i64) -> Result<Vec<Thing>> {
        let here = self.memory.read(draw + HERE, 4 * MOST_POKEMON)?;
        let simple = self.memory.read(draw + SPECIES, SIMPLE * MOST_POKEMON)?;
        let lift = f32(&self.memory.read(draw + LIFT, 4)?, 0)?;
        self.joints_of(self.word(draw + JOINTS)?)?;
        let joints = self.joints.borrow();
        let mut out = Vec::new();
        for i in 0..MOST_POKEMON {
            if u32(&here, 4 * i)? != 0
                && let Some(&joint) = joints.1.get(&format!("joint{:02}", i + 1))
                && let Some(name) =
                    (self.species)(u16(&simple, SIMPLE * i)?).filter(|name| !name.is_empty())
            {
                let head = self.memory.read(joint + 0x54, 0x24)?;
                let place = (f32(&head, 0)?, f32(&head, 0x10)? + lift, f32(&head, 0x20)?);
                out.push((draw + HERE + 4 * i, name, place, false));
            }
        }
        Ok(out)
    }

    /// Where each of the Pokémon's joints is, by its name, read once for a list: left in `joints`,
    /// which Python's returns.
    fn joints_of(&self, holder: i64) -> Result<()> {
        let listed = if holder != 0 {
            self.word(holder + 4)?
        } else {
            0
        };
        let first = if listed != 0 {
            self.word(listed + 0x100)?
        } else {
            0
        };
        if first != self.joints.borrow().0 {
            let count = if listed != 0 {
                self.word(listed + 0xD0)?.min(MOST_JOINTS)
            } else {
                0
            };
            let mut joints = IndexMap::new();
            for i in 0..count {
                let node = first + JOINT * i;
                let name = self.memory.read(self.word(node + JOINT_NAME)?, 8)?;
                let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                joints.insert(py::decode_ascii(&name[..end]), node);
            }
            *self.joints.borrow_mut() = (first, joints);
        }
        Ok(())
    }

    fn place(&self, address: i64) -> Result<Place> {
        let head = self.memory.read(address, 12)?;
        Ok((f32(&head, 0)?, f32(&head, 4)?, f32(&head, 8)?))
    }

    fn word(&self, address: i64) -> Result<i64> {
        u32(&self.memory.read(address, 4)?, 0)
    }

    /// `self._memory.read(address, 1)[0]`.
    fn byte(&self, address: i64) -> Result<i64> {
        Ok(i64::from(self.memory.read(address, 1)?[0]))
    }
}
