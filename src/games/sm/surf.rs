//! Mantine Surf, the Ultra games' ride between islands: the wave, the jumps and what is in the way,
//! which the game draws and never says (spike 364, from Ultra Sun's decompile and us_mantine_surf).
//!
//! Mantine goes forward on its own along a wave. Right climbs the wave's face and left surfs back
//! down. Going down the face makes it faster, and once it has gone down fast for half a second a
//! turn right does too, for as long as it is held, until Mantine climbs straight up; flat water
//! loses the speed again. Over the lip it jumps, higher the faster it is. In the air each push of
//! the Circle Pad is a spin, and one not done by the water is a crash. Nothing ends the ride but its
//! length.
//!
//! ```text
//! process  +0x20 u32 1 while it runs    +0x48 -> the ride
//! ride     +0x34 -> its record    +0x38 -> its screens    +0x100 its obstacles
//!          +0xb0c the player    +0xe0c the wave    +0x12d4 the lessons    +0x13d4 u32 its length
//!          in frames    +0x142c s8 1 riding, 2 at its end, 3 its results
//!          +0x1430 u32 its course, 4 the lessons
//! record   +0x08 u32 the best score, +0x0c u32 the score
//! player   +0x08 -> its model's set, the model at +0x1ec    +0x0c s8 what it does (`RIDING`...)
//!          +0x2c f32 how fast it goes across, under 0 up the wave
//!          +0x30 f32 how fast it rises    +0x34 f32 how fast it goes forward, 1000 to 2500
//!          +0x6c f32 x, y of the water there
//!          +0x21d u8 a turn up makes it faster, now or as it turns    +0x238 f32 its heading,
//!          degrees, -90
//!          straight up the wave and 90 straight down    +0x264 f32 its gravity
//!          +0x274 u32 frames into its spin    +0x299 s8 the spin to come, -1 none
//! wave     +0x24 u32 frames ridden    +0x4c s8 0 low, 1 rising, 2 high, 3 falling
//!          +0x6c f32 x of its foot: the face is on the lower side of it
//! screens  +0x40 -> the results, whose +0x98 is over 1 once up    +0x58 -> a ring of what has
//!          scored, each +0x04 -> the next, +0x08 u8 which (`MOVES`), +0x0c u32 its points
//!          +0x68 u32 how many
//! obstacles +0x30 -> a list of them, +0x34 u32 how many; one is a model, +0x104 u8 its kind
//!          (`KINDS`), +0x105 u8 under 3 while it is there
//! model    +0x14 -> its own model, +0x04 -> its node, +0x20 f32 x, y, z
//! ```
//!
//! **The tone** is where Mantine is: higher the higher it is, up the wave and then in the air, in the
//! right ear while it climbs and the left while it goes down, as the Circle Pad is pushed. Slow beeps
//! off the wave, on flat water, and quick ones while a push does something: to the right while a turn
//! up makes it faster, and any way in the air while another spin ends before the water. It was a
//! brighter wave at first, which could not be told from the water and the music in play.
//!
//! **The cues** say the same in a word each, and interrupt: "trough" as a turn up begins to pay, which
//! may be well above the trough itself, "lip" before the lip, to turn back or to jump, "spin" for each
//! spin there is time for, and "land" once there is none.
//!
//! **Its whistles** sound over the tone, two octaves above it and in both ears: up at the lip and down
//! at the trough, with their words, and one short one as each spin is done, which a crash has none of.
//!
//! Bound by:
//! - ADR-0025: the tone sounds beside the words, and alone only where the player chose it (as amended
//!   2026-12-20).
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.
//! - ADR-0036: the spins' names, which the game draws as pictures, are pa3ds's own words, as drawn.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::{self, f32, u32};
use crate::core::config::{FINDER_BEEPS, FINDER_SPEAKS};
use crate::core::memory::Memory;
use crate::core::speech::Category;
use crate::core::tones::{Tones, Wave, sine, whistle};
use crate::core::words::own;
use crate::games::common::field::keys::{
    SURF_MOVES, SURF_NEXT, SURF_PLACE, SURF_PREVIOUS, SURF_PROGRESS, SURF_SCORE, SURF_WAVE,
};
use crate::games::sm::field::lattice::{less, more};
use crate::games::sm::finder::Beeper;
use crate::games::sm::heaps::readable;
use crate::py::{self, Error, Result};

pub const PROCESS: &str = "N3App11MantainSurf15MantainSurfProcE";
pub const RUNS: i64 = 0x20;
pub const RIDE: i64 = 0x48;
pub const RECORD: i64 = 0x34;
pub const SCREENS: i64 = 0x38;
pub const OBSTACLES: i64 = 0x100;
pub const PLAYER: i64 = 0xB0C;
pub const WAVE: i64 = 0xE0C;
pub const LESSONS: i64 = 0x12D4;
pub const LENGTH: i64 = 0x13D4;
pub const STATE: i64 = 0x142C;
pub const COURSE: i64 = 0x1430;
pub const PLAYER_END: i64 = WAVE + 0x70;
pub const LESSONS_END: i64 = COURSE + 4;
pub const THE_LESSONS: i64 = 4;
/// The lessons' +0x0c while one is played: any other is a page open or the water standing still.
pub const LESSON_PLAYED: i64 = 3;
pub const RIDES_NOW: i64 = 1;
pub const RIDING: i64 = 4;
pub const LEAPING: i64 = 5;
pub const FLYING: i64 = 6;
pub const SPINNING: i64 = 7;
pub const CRASHED: i64 = 8;
/// What the player does. 9 is being carried down after a crash.
pub const BUMPED: i64 = 10;
/// A `frozenset` in Python, as `ON_WATER` is, only ever tested for membership.
pub const IN_AIR: [i64; 3] = [LEAPING, FLYING, SPINNING];
pub const ON_WATER: [i64; 2] = [RIDING, BUMPED];
pub const MODEL_SET: i64 = 0x08;
pub const MODEL_IN_SET: i64 = 0x1EC;
pub const RESULTS: i64 = 0x40;
pub const RESULTS_STATE: i64 = 0x98;
pub const RING: i64 = 0x58;
pub const RINGED: i64 = 0x68;
/// The results' +0x98 from which they are on screen: 1 from before the ride starts.
pub const RESULTS_UP: i64 = 2;
pub const KIND: i64 = 0x104;
pub const OBSTACLE_GONE: i64 = 3;
pub const MOST_OBSTACLES: i64 = 200;
pub const MOST_SCORED: i64 = 200;
pub const LOW_WAVE: i64 = 0;
pub const HIGH_WAVE: i64 = 2;
pub const WAVES: [&str; 4] = [
    "surf-wave-low",
    "surf-wave-rising",
    "surf-wave-high",
    "surf-wave-falling",
];

pub const FRAME: f64 = 1.0 / 30.0;
/// Seconds a spin lasts: 16 and 17 frames from one to the next in us_mantine_surf. A bold move may
/// last longer, which is not measured.
pub const SPIN: f64 = 17.0 * FRAME;
/// Seconds kept between a spin's end and the water.
pub const SOON: f64 = 0.15;
/// Seconds for a cue to be heard and the Circle Pad pushed. Only a fall with no spin in it waits for
/// them: one pushed for during a spin, or during the lift, follows on at its end.
pub const REACT: f64 = 0.25;
/// How high a leap ends over the speed it rises at: the game lifts Mantine to there before its
/// gravity starts, a push in that time spinning at its end.
pub const LEAP: f64 = 0.23;
/// How far from the foot of the wave the flat water goes: the edge Mantine stops at.
pub const FAR: f64 = 1500.0;
/// From the foot of the wave to the top of the highest there is.
pub const FACE_WIDE: f64 = 2000.0;
/// How high over the lip the tone is at its top: where a jump at speed 3 goes. One at speed 4 goes
/// twice as high, but kept for it the top left the jumps of a first ride, 200 to 700 high, two or
/// three semitones.
pub const HIGHEST: f64 = 4000.0;
pub const FLAT_SHARE: f64 = 4.0 / 24.0;
/// How much of the tone's two octaves the flat water has and the face; the rest is the air's.
pub const FACE_SHARE: f64 = 8.0 / 24.0;
pub const BEEP_EVERY: f64 = 0.5;
pub const PUSH_EVERY: f64 = 0.12;
pub const BEEP_LASTING: f64 = 0.2;
pub const WHISTLE_LOW: (f64, f64) = (0.5, 0.75);
pub const WHISTLE_MIDDLE: (f64, f64) = (0.5, 0.5);
/// Where the whistles are played: an octave from the low to the high.
pub const WHISTLE_HIGH: (f64, f64) = (0.5, 0.25);
pub const SLOWEST: f64 = 1000.0;
/// Mantine's speed, said as a share of the way between the two: a jump is far higher from a third of
/// it, 1500, and again from two thirds and at the top.
pub const FASTEST: f64 = 2500.0;
pub const SPEED_STEP: i64 = 5;
/// How many percent the speed has changed by when it is said, and how many seconds it has held: it
/// moves each frame of a dive and of a turn, and holds on the wave between them.
pub const SETTLED: f64 = 0.15;
/// From the foot of the wave to the lip of a low one, the nearest the lip comes.
pub const LOW_LIP: f64 = 1415.0;
/// Seconds before the lip of a low wave "lip" is said: to hear it and to turn Mantine, which goes on
/// climbing as it turns, take most of them. A high wave's lip is up to half a second further.
pub const TOP_SOON: f64 = 0.8;
/// Seconds between looks at what is ahead.
pub const LOOK_EVERY: f64 = 0.2;
pub const WARN: f64 = 2.0;
/// How many seconds ahead something is said to be in the way, and how near Mantine's line it is
/// then: in us_mantine_surf one bumped it from 220 to 290 away.
pub const IN_THE_WAY: f64 = 300.0;
/// Seconds before the same name is said to be ahead again.
pub const AGAIN: f64 = 3.0;
/// Degrees to either side within which Mantine goes straight ahead.
pub const STRAIGHT: f64 = 15.0;

/// What `KINDS` and `MOVES` name a thing by: Python's `str`, a message of pa3ds's own, or its
/// `int`, a number the game has a name for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Named {
    Own(&'static str),
    Game(i64),
}

/// What each obstacle is: a reef of three sizes, Tentacool, Wailmer, Sharpedo and Wailord. The
/// game names none here, and the Pokémon are said in its own words for them.
pub const KINDS: [(i64, Named); 7] = [
    (1, Named::Own("surf-reef")),
    (2, Named::Own("surf-reef")),
    (3, Named::Own("surf-reef")),
    (4, Named::Game(72)),
    (5, Named::Game(320)),
    (6, Named::Game(319)),
    (7, Named::Game(321)),
];
/// The story text file of the surfers on the beach, whose questions name the bold moves.
pub const MOVES_FILE: i64 = 494;
/// What each thing that scores is called: a bold move by its line of `MOVES_FILE`; a single spin
/// and the landing, drawn as pictures alone, in pa3ds's words.
pub const MOVES: [(i64, Named); 12] = [
    (0, Named::Game(51)),
    (1, Named::Game(50)),
    (2, Named::Game(52)),
    (3, Named::Game(53)),
    (4, Named::Game(55)),
    (5, Named::Game(54)),
    (6, Named::Game(56)),
    (7, Named::Own("surf-spin-up")),
    (8, Named::Own("surf-spin-down")),
    (9, Named::Own("surf-spin-left")),
    (10, Named::Own("surf-spin-right")),
    (11, Named::Own("surf-landing")),
];
/// The bold moves the bottom screen can list: which, the event flag set once it is learned, 0 for
/// the two known from the start, and the ways to push for it, all of which the game asks for. The
/// fifth goes left first as well, and the last from any way and round either way.
pub const BOLD: [(i64, i64, &str); 6] = [
    (0, 0, "right right right"),
    (1, 0, "left left left"),
    (2, 0x11C1, "up down up"),
    (3, 0x11C2, "down down down"),
    (5, 0x11C3, "right left right up"),
    (4, 0x11C4, "up right down left"),
];

/// `names.get(kind)`, of `KINDS` or `MOVES`.
fn named(names: &[(i64, Named)], kind: i64) -> Option<Named> {
    names
        .iter()
        .find(|(each, _)| *each == kind)
        .map(|(_, name)| *name)
}

/// The ride at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Ride {
    pub state: i64,
    pub x: f64,
    /// How high the water under Mantine is.
    pub water: f64,
    /// How high Mantine is over it.
    pub height: f64,
    pub rise: f64,
    pub speed: f64,
    /// How fast it goes across the wave, under 0 up it.
    pub across: f64,
    pub heading: f64,
    /// Whether a turn up makes it faster, now or as it turns.
    pub boost: bool,
    pub gravity: f64,
    /// Frames into the spin being done.
    pub spun: i64,
    pub queued: bool,
    pub wave: i64,
    pub foot: f64,
    /// The share of the ride done.
    pub along: f64,
}

impl Ride {
    pub fn flying(&self) -> bool {
        IN_AIR.contains(&self.state)
    }

    /// How fast Mantine is, 0 at its slowest to 100.
    pub fn percent(&self) -> Result<i64> {
        let share = more((self.speed - SLOWEST) / (FASTEST - SLOWEST), 0.0);
        py::round(100.0 * less(share, 1.0))
    }

    /// Seconds until Mantine is back at the water.
    pub fn falls(&self) -> f64 {
        let lift = if self.state == LEAPING {
            LEAP * self.rise
        } else {
            0.0
        };
        let height = more(self.height, lift);
        (self.rise + more(self.rise * self.rise + 2.0 * self.gravity * height, 0.0).sqrt())
            / self.gravity
    }

    /// Whether one more spin than is being done and pushed for ends before the water.
    pub fn fits(&self) -> bool {
        let before = match self.state {
            SPINNING => more(SPIN - self.spun as f64 * FRAME, 0.0),
            FLYING => REACT,
            _ => 0.0,
        };
        self.falls() > before + SPIN * (1 + i64::from(self.queued)) as f64 + SOON
    }

    /// Whether a push of the Circle Pad does something now: starts a spin there is time for, or
    /// turns Mantine up faster.
    pub fn acts(&self) -> bool {
        if self.flying() {
            self.fits() && !self.queued
        } else {
            self.boost
        }
    }

    /// Whether Mantine climbs and is nearly at the lip.
    pub fn tops(&self) -> bool {
        self.state == RIDING
            && self.across < 0.0
            && (self.x - (self.foot - LOW_LIP)) / -self.across <= TOP_SOON
    }

    /// Where the tone sounds, across and down as a tone's place is.
    pub fn tone(&self) -> (f64, f64) {
        let up = if self.x > self.foot {
            FLAT_SHARE * (1.0 - less((self.x - self.foot) / FAR, 1.0))
        } else {
            FLAT_SHARE + FACE_SHARE * less((self.foot - self.x) / FACE_WIDE, 1.0)
        };
        if !self.flying() {
            return ((90.0 - self.heading) / 180.0, 1.0 - up);
        }
        let high = less(more(self.height, 0.0) / HIGHEST, 1.0).sqrt();
        (0.5, 1.0 - up - (1.0 - up) * high)
    }
}

/// Something in the water ahead.
#[derive(Debug, Clone, PartialEq)]
pub struct Obstacle {
    pub at: i64,
    pub name: String,
    pub x: f64,
    /// Seconds until Mantine is level with it.
    pub ahead: f64,
}

/// What has been said of the ride.
#[derive(Debug)]
struct Told {
    scored: i64,
    /// What the jump being made has scored, not said until it ends.
    jump: Vec<(i64, i64)>,
    crashed: bool,
    percent: i64,
    held: f64,
    /// The speed as it last changed, and when.
    since: f64,
    /// Whether a turn up was already paying.
    pushed: bool,
    topped: bool,
    /// How far into its spin Mantine was, -1 for none.
    spun: i64,
    /// Whether a push was already a spin there was time for.
    could: bool,
    landing: bool,
    wave: i64,
    /// What is still ahead and has been said to be in the way.
    warned: HashSet<i64>,
    /// When each name was last said to be ahead: Tentacool come many to a row.
    named: HashMap<String, f64>,
    results: bool,
}

impl Default for Told {
    fn default() -> Self {
        Told {
            scored: 0,
            jump: Vec::new(),
            crashed: false,
            percent: 0,
            held: SLOWEST,
            since: 0.0,
            pushed: false,
            topped: false,
            spun: -1,
            could: false,
            landing: false,
            wave: LOW_WAVE,
            warned: HashSet::new(),
            named: HashMap::new(),
            results: false,
        }
    }
}

/// Where on the wave something is, in words: "low on the wave".
pub fn place(ride: &Ride, x: f64) -> String {
    if x > ride.foot {
        return own("surf-flat", &[]);
    }
    let share = (ride.foot - x) / FACE_WIDE;
    let height = if share < 0.25 {
        "surf-low"
    } else if share < 0.55 {
        "surf-middle"
    } else {
        "surf-high"
    };
    own(height, &[])
}

/// What the tone and its whistles are told through: `Tones`, or a test's own. Python's test
/// duck-types it.
pub trait Sounder: Beeper {
    fn beside(&self) -> Rc<dyn Sounder>;
    fn glide(&self, start: (f64, f64), end: (f64, f64), wave: Wave) -> Result<()>;
    fn play(&self, across: f64, down: f64, wave: Wave) -> Result<()>;
}

impl Sounder for Tones {
    fn beside(&self) -> Rc<dyn Sounder> {
        Rc::new(Tones::beside(self))
    }

    fn glide(&self, start: (f64, f64), end: (f64, f64), wave: Wave) -> Result<()> {
        Tones::glide(self, start, end, wave)
    }

    fn play(&self, across: f64, down: f64, wave: Wave) -> Result<()> {
        Tones::play(self, across, down, wave)
    }
}

/// `struct.unpack_from("<b", blob, offset)`.
#[track_caller]
fn s8(blob: &[u8], offset: i64) -> Result<i64> {
    Ok(i8::from_le_bytes(binary::take(blob, offset)?) as i64)
}

/// Names a move by its line of `MOVES_FILE`.
pub type Move = Rc<dyn Fn(i64) -> Result<Option<String>>>;
/// An event flag's value.
pub type Learned = Rc<dyn Fn(i64) -> Result<Option<i64>>>;

/// Follows the ride while it runs: its tone each tick, and what it says unasked and on its
/// keys (`keys.MANTINE_SURF`).
pub struct SurfReader {
    memory: Arc<dyn Memory>,
    species: Rc<dyn Fn(i64) -> Option<String>>,
    r#move: Move,
    learned: Learned,
    tones: Option<Rc<dyn Sounder>>,
    /// The whistles', over the tone.
    over: Option<Rc<dyn Sounder>>,
    speaks: bool,
    /// The ride being followed, 0 for none.
    at: i64,
    node: i64,
    screens: i64,
    record: i64,
    ride: Option<Ride>,
    ahead: Vec<Obstacle>,
    looked: f64,
    chosen: i64,
    told: Told,
}

impl SurfReader {
    /// `species` names a species and `move` a line of `MOVES_FILE`, the game's own words;
    /// `feedback` is `[pa3ds.mantine_surf]`'s: what is said and sounded unasked. `learned` is an
    /// event flag's value (`savedata.Save.work`).
    ///
    /// Python's `tones` defaults to None, `feedback` to `FINDER_BOTH` and `learned` to a function
    /// finding None.
    pub fn new(
        memory: Arc<dyn Memory>,
        species: Rc<dyn Fn(i64) -> Option<String>>,
        r#move: Move,
        tones: Option<Rc<dyn Sounder>>,
        feedback: &str,
        learned: Learned,
    ) -> Self {
        let tones = tones.filter(|_| FINDER_BEEPS.contains(&feedback));
        SurfReader {
            memory,
            species,
            r#move,
            learned,
            over: tones.as_ref().map(|tones| tones.beside()),
            tones,
            speaks: FINDER_SPEAKS.contains(&feedback),
            at: 0,
            node: 0,
            screens: 0,
            record: 0,
            ride: None,
            ahead: Vec::new(),
            looked: 0.0,
            chosen: 0,
            told: Told::default(),
        }
    }

    /// Whether a ride is on: its keys are taken while it is.
    pub fn open(&self) -> bool {
        self.ride.is_some()
    }

    /// Forget the ride: its app is not running.
    pub fn close(&mut self) -> Result<()> {
        if self.at != 0 {
            self.forget(0)?;
        }
        Ok(())
    }

    /// Sound where Mantine is, and what to say, each line with its category. `process` is the
    /// ride's, the app running.
    pub fn poll(&mut self, process: i64, now: f64) -> Result<Vec<(String, Category)>> {
        let head = self.memory.read(process, RIDE + 4)?;
        let at = if u32(&head, RUNS)? == 1 {
            u32(&head, RIDE)?
        } else {
            0
        };
        if at != self.at {
            self.forget(at)?;
        }
        if at == 0 {
            return Ok(Vec::new());
        }
        let rest = self.memory.read(at + LESSONS, LESSONS_END - LESSONS)?;
        let state = s8(&rest, STATE - LESSONS)?;
        if state != RIDES_NOW {
            self.hush();
            return Ok(self
                .results()?
                .into_iter()
                .map(|line| (line, Category::Screen))
                .collect());
        }
        let player = self.memory.read(at + PLAYER, PLAYER_END - PLAYER)?;
        let ride = self.read(&player, u32(&rest, LENGTH - LESSONS)?)?;
        self.ride = Some(ride.clone());
        if u32(&rest, COURSE - LESSONS)? == THE_LESSONS && u32(&rest, 0x0C)? != LESSON_PLAYED {
            self.hush();
        } else {
            self.sound(&ride)?;
        }
        if now - self.looked >= LOOK_EVERY {
            self.looked = now;
            self.ahead = self.obstacles(&ride)?;
        }
        let mut said: Vec<(String, Category)> = self
            .cues(&ride)?
            .into_iter()
            .map(|cue| (cue, Category::Warning))
            .collect();
        said.extend(self.said(&ride, now)?);
        Ok(if self.speaks { said } else { Vec::new() })
    }

    /// Answer one of the ride's keys (`keys.MANTINE_SURF`).
    pub fn press(&mut self, action: &str) -> Result<Option<String>> {
        let Some(ride) = &self.ride else {
            return Ok(None);
        };
        if action == SURF_PLACE {
            if ride.flying() {
                return Ok(Some(own("surf-air", &[])));
            }
            let way = if ride.heading.abs() < STRAIGHT {
                "straight"
            } else if ride.heading < 0.0 {
                "climbing"
            } else {
                "descending"
            };
            return Ok(Some(own(
                "surf-place",
                &[
                    ("where", &place(ride, ride.x)),
                    ("way", &own(&format!("surf-{way}"), &[])),
                    ("percent", &ride.percent()?),
                ],
            )));
        }
        if action == SURF_SCORE {
            return self.score().map(Some);
        }
        if action == SURF_PROGRESS {
            let percent = py::round(100.0 * ride.along)?;
            return Ok(Some(own("surf-progress", &[("percent", &percent)])));
        }
        if action == SURF_WAVE {
            return Ok(Some(own(WAVES[ride.wave as usize], &[])));
        }
        if action == SURF_MOVES {
            let mut moves: Vec<String> = Vec::new();
            for (r#move, flag, ways) in BOLD {
                if flag == 0 || (self.learned)(flag)?.is_some_and(|value| value != 0) {
                    let mut words = vec![self.called(r#move)?];
                    words.extend(ways.split(' ').map(|way| own(&format!("way-{way}"), &[])));
                    moves.push(words.join(" "));
                }
            }
            return Ok(Some(moves.join(" ")));
        }
        let ahead = &self.ahead;
        if ahead.is_empty() {
            return Ok(Some(own("surf-clear", &[])));
        }
        let step = match action {
            SURF_NEXT => 1,
            SURF_PREVIOUS => -1,
            _ => return Err(Error::key(py::repr(action))),
        };
        // One gone by starts again from the nearest.
        let index = ahead
            .iter()
            .position(|obstacle| obstacle.at == self.chosen)
            .map_or(0, |index| index as i64 + step);
        let chosen = &ahead[index.max(0).min(ahead.len() as i64 - 1) as usize];
        self.chosen = chosen.at;
        Ok(Some(own(
            "surf-ahead",
            &[
                ("what", &chosen.name),
                ("seconds", &py::round(chosen.ahead)?),
                ("where", &place(ride, chosen.x)),
            ],
        )))
    }

    fn read(&mut self, player: &[u8], length: i64) -> Result<Ride> {
        let wave = WAVE - PLAYER;
        if self.node == 0 {
            self.node = self.node_of(u32(player, MODEL_SET)? + MODEL_IN_SET)?;
        }
        let water = f32(player, 0x70)?;
        let high = if self.node != 0 {
            f32(&self.memory.read(self.node + 0x24, 4)?, 0)?
        } else {
            water
        };
        let state = s8(player, 0x0C)?;
        let queued = s8(player, 0x299)?;
        let phase = s8(player, wave + 0x4C)?;
        Ok(Ride {
            state,
            x: f32(player, 0x6C)?,
            water,
            height: high - water,
            rise: f32(player, 0x30)?,
            speed: f32(player, 0x34)?,
            across: f32(player, 0x2C)?,
            heading: f32(player, 0x238)?,
            boost: *player
                .get(0x21D)
                .ok_or_else(|| Error::index("index out of range"))?
                != 0,
            gravity: if f32(player, 0x264)? < 0.0 {
                -f32(player, 0x264)?
            } else {
                2300.0
            },
            spun: u32(player, 0x274)?,
            queued: queued != -1,
            wave: if 0 <= phase && phase < WAVES.len() as i64 {
                phase
            } else {
                LOW_WAVE
            },
            foot: f32(player, wave + 0x6C)?,
            along: if length != 0 {
                less(u32(player, wave + 0x24)? as f64 / length as f64, 1.0)
            } else {
                0.0
            },
        })
    }

    /// The tone where Mantine is now. Told every tick, it is one sound: each lasts longer than
    /// a tick, and the next carries on from it.
    fn sound(&self, ride: &Ride) -> Result<()> {
        let Some(tones) = &self.tones else {
            return Ok(());
        };
        if !IN_AIR.contains(&ride.state) && !ON_WATER.contains(&ride.state) {
            tones.hush();
            return Ok(());
        }
        let (across, down) = ride.tone();
        if ride.acts() {
            tones.pulse(across, down, PUSH_EVERY, BEEP_LASTING)
        } else if ride.x > ride.foot && !ride.flying() {
            tones.pulse(across, down, BEEP_EVERY, BEEP_LASTING)
        } else {
            tones.play(across, down, sine)
        }
    }

    fn hush(&self) {
        if let Some(tones) = &self.tones {
            tones.hush();
        }
    }

    /// When to push, as it comes: each said once for each turn, climb and spin, and whistled.
    fn cues(&mut self, ride: &Ride) -> Result<Vec<String>> {
        let mut cues: Vec<String> = Vec::new();
        let (pushed, tops) = (ride.state == RIDING && ride.boost, ride.tops());
        if pushed && !self.told.pushed {
            cues.push(own("surf-trough", &[]));
            self.whistle(WHISTLE_HIGH, WHISTLE_LOW)?;
        }
        if tops && !self.told.topped {
            cues.push(own("surf-lip", &[]));
            self.whistle(WHISTLE_LOW, WHISTLE_HIGH)?;
        }
        self.told.pushed = pushed;
        self.told.topped = tops || (self.told.topped && ride.across < 0.0);
        // A jump's first frame has no speed up yet, and would be told to land at once.
        let flying = ride.flying() && (ride.state != LEAPING || ride.rise > 0.0);
        let fits = flying && ride.fits();
        let could = fits && !ride.queued;
        // One spin follows another with no frame between them, its frames counted again.
        let spins = ride.state == SPINNING;
        let over = self.told.spun >= 0 && (!spins || ride.spun < self.told.spun);
        let begun = spins && (self.told.spun < 0 || over);
        if over && (IN_AIR.contains(&ride.state) || ON_WATER.contains(&ride.state)) {
            self.whistle(WHISTLE_MIDDLE, WHISTLE_MIDDLE)?;
        }
        if could && (begun || !self.told.could) {
            cues.push(own("surf-spin", &[]));
        }
        if flying && !fits && !self.told.landing {
            cues.push(own("surf-land", &[]));
        }
        self.told.could = could;
        self.told.landing = flying && (self.told.landing || !fits);
        self.told.spun = if spins { ride.spun } else { -1 };
        Ok(cues)
    }

    fn whistle(&self, start: (f64, f64), end: (f64, f64)) -> Result<()> {
        let Some(over) = &self.over else {
            return Ok(());
        };
        if start == end {
            over.play(start.0, start.1, whistle)
        } else {
            over.glide(start, end, whistle)
        }
    }

    /// What has changed since the last poll: a jump's points once it ends, the speed as it
    /// settles, the wave as it is high and low, and what is in the way.
    fn said(&mut self, ride: &Ride, now: f64) -> Result<Vec<(String, Category)>> {
        let mut said: Vec<(String, Category)> = Vec::new();
        let scored = self.scored(self.told.scored)?;
        self.told.scored += scored.len() as i64;
        self.told.jump.extend(scored);
        if ride.state == CRASHED && !self.told.crashed {
            // A spin scores as it starts, so the last is the one the water cut short.
            let mut points = self.points(&self.told.jump)?;
            let last = match points.pop() {
                Some(cut) => own("surf-crash", &[("move", &cut)]),
                None => own("surf-fell", &[]),
            };
            points.push(last);
            said.push((points.join(" "), Category::Screen));
            self.told.jump.clear();
        } else if ride.state == RIDING && !self.told.jump.is_empty() {
            let points = self.points(&self.told.jump)?;
            said.push((points.join(" "), Category::Screen));
            self.told.jump.clear();
        }
        self.told.crashed = ride.state == CRASHED;
        if ride.speed != self.told.held {
            self.told.held = ride.speed;
            self.told.since = now;
        } else if ride.state == RIDING
            && now - self.told.since >= SETTLED
            && (ride.percent()? - self.told.percent).abs() >= SPEED_STEP
        {
            self.told.percent = ride.percent()?;
            let speed = own("surf-speed", &[("percent", &self.told.percent)]);
            said.push((speed, Category::Screen));
        }
        if ride.wave != self.told.wave && [LOW_WAVE, HIGH_WAVE].contains(&ride.wave) {
            said.push((own(WAVES[ride.wave as usize], &[]), Category::Screen));
        }
        self.told.wave = ride.wave;
        // One gone by is forgotten: the game brings the same object back further on, and the second
        // Wailmer of us_mantine_surf bumped Mantine unsaid.
        let (told, ahead) = (&mut self.told, &self.ahead);
        told.warned
            .retain(|at| ahead.iter().any(|obstacle| obstacle.at == *at));
        if ride.state == RIDING {
            let near: Vec<&Obstacle> = ahead
                .iter()
                .filter(|obstacle| {
                    obstacle.ahead <= WARN
                        && !told.warned.contains(&obstacle.at)
                        && (obstacle.x - ride.x).abs() < IN_THE_WAY
                })
                .collect();
            told.warned.extend(near.iter().map(|obstacle| obstacle.at));
            let names: IndexSet<&String> = near.iter().map(|obstacle| &obstacle.name).collect();
            for name in names {
                if now - told.named.get(name).copied().unwrap_or(-AGAIN) >= AGAIN {
                    told.named.insert(name.clone(), now);
                    said.push((own("surf-in-the-way", &[("what", name)]), Category::Menu));
                }
            }
        }
        Ok(said)
    }

    /// The results as their screen comes up: the score and the best, then what made it, added
    /// up by move, the most points first and a line each. The game lists every spin, 40 of them in
    /// one ride, and each was said as its jump ended.
    fn results(&mut self) -> Result<Vec<String>> {
        if self.told.results || self.screens == 0 {
            return Ok(Vec::new());
        }
        let view = self.word(self.screens + RESULTS)?;
        if view == 0 || self.word(view + RESULTS_STATE)? < RESULTS_UP {
            return Ok(Vec::new());
        }
        self.told.results = true;
        self.ride = None;
        let mut made: IndexMap<i64, Vec<i64>> = IndexMap::new();
        for (kind, points) in self.scored(0)? {
            made.entry(kind).or_default().push(points);
        }
        let mut said = vec![self.score()?];
        let mut made: Vec<(i64, i64, usize)> = made
            .into_iter()
            .map(|(kind, each)| (kind, each.iter().sum(), each.len()))
            .collect();
        made.sort_by_key(|&(_, points, _)| -points);
        for (kind, points, times) in made {
            let line = format!("{} {points}", self.called(kind)?);
            said.push(if times > 1 {
                format!("{times} {line}")
            } else {
                line
            });
        }
        Ok(said)
    }

    fn score(&self) -> Result<String> {
        let (best, score) = if self.record != 0 {
            let read = self.memory.read(self.record + 8, 8)?;
            (u32(&read, 0)?, u32(&read, 4)?)
        } else {
            (0, 0)
        };
        Ok(own("surf-score", &[("score", &score), ("best", &best)]))
    }

    fn points(&self, scored: &[(i64, i64)]) -> Result<Vec<String>> {
        scored
            .iter()
            .map(|&(kind, points)| Ok(format!("{} {points}", self.called(kind)?)))
            .collect()
    }

    fn called(&self, kind: i64) -> Result<String> {
        let said = match named(&MOVES, kind) {
            Some(Named::Game(line)) => (self.r#move)(line)?,
            Some(Named::Own(name)) => Some(own(name, &[])),
            None => None,
        };
        Ok(said
            .filter(|said| !said.is_empty())
            .unwrap_or_else(|| own("surf-move", &[])))
    }

    /// What has scored, which and how many points, past the first `after`.
    fn scored(&self, after: i64) -> Result<Vec<(i64, i64)>> {
        if self.screens == 0 {
            return Ok(Vec::new());
        }
        let head = self.memory.read(self.screens + RING, RINGED + 4 - RING)?;
        let count = u32(&head, RINGED - RING)?.min(MOST_SCORED);
        let mut at = u32(&head, 0)?;
        if count <= after {
            return Ok(Vec::new());
        }
        let mut found: Vec<(i64, i64)> = Vec::new();
        for _ in 0..count {
            at = self.word(at + 4)?;
            if !readable(at, 0x10) {
                break;
            }
            let one = self.memory.read(at + 8, 8)?;
            let [kind] = binary::take(&one, 0)?;
            found.push((i64::from(kind), u32(&one, 4)?));
        }
        Ok(py::slice_from(&found, after).to_vec())
    }

    /// What is ahead, the nearest first.
    fn obstacles(&self, ride: &Ride) -> Result<Vec<Obstacle>> {
        let list = self.memory.read(self.at + OBSTACLES + 0x30, 8)?;
        let (rows, count) = (u32(&list, 0)?, u32(&list, 4)?);
        if self.node == 0 || !(0 < count && count <= MOST_OBSTACLES) || !readable(rows, 4 * count) {
            return Ok(Vec::new());
        }
        let here = f32(&self.memory.read(self.node + 0x28, 4)?, 0)?;
        let mut found: Vec<Obstacle> = Vec::new();
        let rows = self.memory.read(rows, 4 * count)?;
        for row in 0..count {
            let at = u32(&rows, 4 * row)?;
            if !readable(at, KIND + 2) {
                continue;
            }
            let [kind, state] = binary::take(&self.memory.read(at + KIND, 2)?, 0)?;
            let Some(name) =
                named(&KINDS, i64::from(kind)).filter(|_| i64::from(state) < OBSTACLE_GONE)
            else {
                continue;
            };
            let node = self.node_of(at)?;
            if node == 0 {
                continue;
            }
            let stands = self.memory.read(node + 0x20, 12)?;
            let (x, z) = (f32(&stands, 0)?, f32(&stands, 8)?);
            let said = match name {
                Named::Own(name) => Some(own(name, &[])),
                Named::Game(number) => (self.species)(number),
            };
            if let Some(said) = said.filter(|said| z > here && !said.is_empty()) {
                found.push(Obstacle {
                    at,
                    name: said,
                    x,
                    ahead: (z - here) / more(ride.speed, 1.0),
                });
            }
        }
        Ok(py::sorted_by_lt(found, |a, b| a.ahead < b.ahead))
    }

    /// Where a model's place is kept: its node, or 0 before it is built.
    fn node_of(&self, model: i64) -> Result<i64> {
        let own_model = self.word(model + 0x14)?;
        let node = if own_model != 0 {
            self.word(own_model + 4)?
        } else {
            0
        };
        Ok(if readable(node, 0x2C) { node } else { 0 })
    }

    fn word(&self, at: i64) -> Result<i64> {
        if readable(at, 4) {
            u32(&self.memory.read(at, 4)?, 0)
        } else {
            Ok(0)
        }
    }

    fn forget(&mut self, at: i64) -> Result<()> {
        if self.at != 0 {
            self.hush();
        }
        self.at = at;
        self.node = 0;
        self.ride = None;
        self.ahead = Vec::new();
        self.chosen = 0;
        self.told = Told::default();
        self.screens = if at != 0 { self.word(at + SCREENS)? } else { 0 };
        self.record = if at != 0 { self.word(at + RECORD)? } else { 0 };
        Ok(())
    }
}
