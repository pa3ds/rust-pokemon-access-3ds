//! The Poké Finder's view: which way it looks, and where each Pokémon in it is from the crosshair,
//! as a sighted player sees them on the top screen (spike 347, `docs/findings/sun-played.md`).
//!
//! A photo spot's camera is a field event, and the two Pokémon it shows are its manager's:
//!
//! ```text
//! EventPokeFinderForPlacement  +0x28 -> its manager, a block with no class
//! manager      +0x20 -> the camera, `ControllerTypePokeFinderForPlacement`
//!              +0x28, +0x2c -> the two Pokémon, each a `Field::TrialModel::FinderModel`, or 0
//! camera       +0x04 f32 x, y, z where it stands
//!              +0x10, +0x14 f32 the pitch and yaw it starts at, radians
//!              +0x1c, +0x20 f32 the pitch and yaw the player has turned it by
//!              +0x70 f32 its zoom
//! FinderModel  +0x20 -> its `PokeModel`   +0x48 u16 its species
//!              +0xb4 f32 x, y, z its box's least corner, +0xc4 its most, about its waist
//! PokeModel    +0x04 -> its resource   +0x10 f32 x, y, z its rotation, radians
//! resource     +0xd0 u32 its joints   +0x100 -> them, 0x10c bytes each   +0x13c 0 for that list
//! joint        +0x48 f32 x 12 where it is, 3 rows of 4, its place the last of each
//!              +0x108 -> its name, "Waist" the one the box is about
//! ```
//!
//! The camera looks along (sin yaw cos pitch, -sin pitch, cos yaw cos pitch), x east and z south: yaw
//! 0 south, a pitch above 0 down. It sees 35 degrees high over its zoom, onto 400 by 240.
//!
//! **The trial's rule.** Each shot, the game takes the eight corners of a Pokémon's box, turned by
//! its rotation (z by y by x) and set on its waist, onto the screen, and the Pokémon is in the photo
//! where the box they span, cut to the screen, covers 0.2% of it and holds the screen's middle, the
//! crosshair (`App::Finder::FinderFrame`, `Finder` +0x3d2c). Acerola's trial's Pokémon battles the
//! player on the first shot it is in, whatever the shot scored. Spike 347 drew each box so, and on
//! the two shots of sun_acerola's_trial_2 where the Haunter stood still, matched the game's own to the
//! pixel: (-103, 89) to (85, 267), not in the photo, and (-140, -54) to (6, 67), the battle's.
//!
//! **Degrees.** Which way the camera looks is a compass bearing and a tilt, and a Pokémon is said
//! from the crosshair as a tripod's head pans and tilts to it, the yaw and pitch that would put its
//! box's middle on the crosshair (`toward`): not where the screen draws it, which off to the side
//! of a tilted camera is lower than its tilt. Its aim's beeps are panned and pitched by the same two
//! angles (`aim`). `[pa3ds.finder]` says what is said and beeped unasked, and whether in degrees or
//! the compass's eighths.
//!
//! Bound by:
//! - ADR-0025: the aim's beeps sound beside the words, and alone only where the player chose them
//!   (as amended 2026-12-13).

use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u16, u32};
use crate::core::clips::sum;
use crate::core::config::{DEGREES, FINDER_BEEPS, FINDER_SPEAKS};
use crate::core::memory::Memory;
use crate::core::pathfind::EIGHTHS;
use crate::core::rtti::ClassNames;
use crate::core::speech::Category;
use crate::core::tones::Tones;
use crate::core::words::own;
use crate::games::common::field::keys::{
    FINDER_AIM, FINDER_AIM_OFF, FINDER_FACING, FINDER_NEXT, FINDER_PREVIOUS,
};
use crate::games::sm::field::lattice::{least, less, more};
use crate::py::{self, Error, Kind, Result};

pub const EVENT: &str = "N5Field5Event27EventPokeFinderForPlacementE";
pub const CAMERA: &str = "N5Field6Camera10Controller36ControllerTypePokeFinderForPlacementE";
pub const MODEL: &str = "N5Field10TrialModel11FinderModelE";
pub const EVENT_MANAGER: i64 = 0x28;
pub const MANAGER_CAMERA: i64 = 0x20;
pub const MANAGER_MODELS: [i64; 2] = [0x28, 0x2C];
/// The camera's first bytes, to its zoom's end: where it stands, its angles and its zoom.
pub const CAMERA_HEAD: i64 = 0x74;
pub const CAMERA_AT: i64 = 0x04;
pub const CAMERA_START: i64 = 0x10;
pub const CAMERA_TURNED: i64 = 0x1C;
pub const CAMERA_ZOOM: i64 = 0x70;
pub const MODEL_POKE: i64 = 0x20;
pub const MODEL_SPECIES: i64 = 0x48;
pub const MODEL_LEAST: i64 = 0xB4;
pub const MODEL_MOST: i64 = 0xC4;
pub const MODEL_HEAD: i64 = MODEL_MOST + 12;
pub const POKE_RESOURCE: i64 = 0x04;
pub const POKE_ROTATION: i64 = 0x10;
pub const RESOURCE_JOINTS: i64 = 0xD0;
pub const RESOURCE_TABLE: i64 = 0x100;
pub const RESOURCE_OTHER: i64 = 0x13C;
pub const JOINT_SIZE: i64 = 0x10C;
pub const JOINT_MATRIX: i64 = 0x48;
pub const JOINT_NAME: i64 = 0x108;
pub const WAIST: &[u8] = b"Waist\0";
/// More joints than a Pokémon's model has: Haunter's has 41.
pub const MOST_JOINTS: i64 = 256;
/// How high the camera sees at zoom 1: 35 degrees, in radians as `math.radians` multiplies them.
pub const SEEING: f64 = 35.0 * (std::f64::consts::PI / 180.0);
/// Half the top screen, from its middle to its edge, across and `DOWN`.
pub const ACROSS: f64 = 200.0;
pub const DOWN: f64 = 120.0;
/// The share of the screen a Pokémon's box must cover to be in a photo.
pub const LEAST_SHOWN: f64 = 0.002;
/// Degrees up or down the camera looks, or a Pokémon is, and is still said level in the compass's
/// words.
pub const LEVEL: f64 = 10.0;
/// Seconds the camera holds still before which way it looks is said: turning, at the game's 2
/// degrees a frame, its words would trail behind it.
pub const SETTLE: f64 = 0.3;
/// Seconds from one of the aim's beeps to the next, off the crosshair and on it (`ON_EVERY`).
pub const AIM_EVERY: f64 = 0.5;
pub const ON_EVERY: f64 = 0.1;
/// Seconds the beeps go on with no poll to move them: polls come a fifth of a second apart, later
/// behind a sweep, and none once the Finder is gone.
pub const AIM_LASTING: f64 = 1.0;
/// Degrees from the crosshair at which the beeps are in one ear alone, and at the top or the bottom
/// of their pitch (`FULL_UP`).
pub const FULL_ACROSS: f64 = 180.0;
pub const FULL_UP: f64 = 90.0;

pub type Vector = [f64; 3];

/// What the aim's beeps are told through: `Tones`, or a test's own. Python's test duck-types it.
pub trait Beeper {
    fn pulse(&self, across: f64, down: f64, every: f64, lasting: f64) -> Result<()>;
    fn hush(&self);
}

impl Beeper for Tones {
    fn pulse(&self, across: f64, down: f64, every: f64, lasting: f64) -> Result<()> {
        Tones::pulse(self, across, down, every, lasting)
    }

    fn hush(&self) {
        Tones::hush(self);
    }
}

/// A Pokémon as the camera sees it: degrees right of the crosshair and up from it, below 0
/// left and down, and whether a photo would have it.
#[derive(Debug, Clone, PartialEq)]
pub struct Sighting {
    pub name: String,
    pub right: f64,
    pub up: f64,
    pub on: bool,
}

/// What was last said of the view.
#[derive(Debug, Default)]
struct Shown {
    /// Which way the camera looks, as last said.
    facing: Option<String>,
    moved: Option<(f64, f64)>,
    still_since: f64,
    /// Each Pokémon's place in the view as last said, by its slot, None out of it.
    r#where: IndexMap<i64, Option<String>>,
    /// Each Pokémon the camera has, by its slot, in view or not.
    seen: IndexMap<i64, Sighting>,
}

/// A point of a model's box turned by its rotation, z by y by x, as the game turns it.
pub fn rotated(turn: Vector, point: Vector) -> Vector {
    let [sx, sy, sz] = turn.map(f64::sin);
    let [cx, cy, cz] = turn.map(f64::cos);
    let [x, y, z] = point;
    [
        cy * cz * x + (sx * sy * cz - cx * sz) * y + (cx * sy * cz + sx * sz) * z,
        cy * sz * x + (sx * sy * sz + cx * cz) * y + (cx * sy * sz - sx * cz) * z,
        -sy * x + sx * cy * y + cx * cy * z,
    ]
}

/// The eight corners of a Pokémon's box on the screen, turned by its rotation and set on its
/// waist, as the game takes them for a photo (`onscreen`).
#[allow(clippy::too_many_arguments)]
pub fn corners(
    camera: Vector,
    yaw: f64,
    pitch: f64,
    zoom: f64,
    waist: Vector,
    turn: Vector,
    least: Vector,
    most: Vector,
) -> Result<Vec<Option<(f64, f64)>>> {
    let mut out = Vec::with_capacity(8);
    for x in [least[0], most[0]] {
        for y in [least[1], most[1]] {
            for z in [least[2], most[2]] {
                let point = added(waist, rotated(turn, [x, y, z]));
                out.push(onscreen(camera, yaw, pitch, zoom, point)?);
            }
        }
    }
    Ok(out)
}

/// `[at + off for at, off in zip(a, b, strict=True)]`.
fn added(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `sum(a * b for a, b in zip(a, b, strict=True))`, compensated as Python's `sum` is.
fn dot(a: Vector, b: Vector) -> f64 {
    sum(a.into_iter().zip(b).map(|(a, b)| a * b))
}

/// Where a point of the world is on the top screen, x right and y up from its middle; None
/// where it is not ahead of the camera.
pub fn onscreen(
    camera: Vector,
    yaw: f64,
    pitch: f64,
    zoom: f64,
    point: Vector,
) -> Result<Option<(f64, f64)>> {
    let forward = [
        yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    let right = [-yaw.cos(), 0.0, yaw.sin()];
    let up = [
        yaw.sin() * pitch.sin(),
        pitch.cos(),
        yaw.cos() * pitch.sin(),
    ];
    let d = [
        point[0] - camera[0],
        point[1] - camera[1],
        point[2] - camera[2],
    ];
    let ahead = dot(d, forward);
    if ahead <= 1e-3 {
        return Ok(None);
    }
    let half = (SEEING / zoom / 2.0).tan() * ahead;
    if half == 0.0 {
        return Err(Error::new(Kind::ZeroDivisionError, "division by zero"));
    }
    Ok(Some((
        dot(d, right) / (half * ACROSS / DOWN) * ACROSS,
        dot(d, up) / half * DOWN,
    )))
}

/// Where a box whose corners are on screen there is in the view, as a sighted player sees it:
/// "on the crosshair" where a photo would have it, else the way from the crosshair, "up left";
/// None out of view, as the game has it.
pub fn place(corners: &[Option<(f64, f64)>]) -> Option<String> {
    let points: Vec<(f64, f64)> = corners.iter().copied().collect::<Option<_>>()?;
    if points.is_empty() {
        return None;
    }
    let xs = || points.iter().map(|point| point.0);
    let ys = || points.iter().map(|point| point.1);
    let (min_x, max_x) = (least(xs()), greatest(xs()));
    let (min_y, max_y) = (least(ys()), greatest(ys()));
    let (left, right) = (more(min_x, -ACROSS), less(max_x, ACROSS));
    let (low, high) = (more(min_y, -DOWN), less(max_y, DOWN));
    if right <= left
        || high <= low
        || (right - left) * (high - low) < LEAST_SHOWN * 4.0 * ACROSS * DOWN
    {
        return None;
    }
    let ways: Vec<String> = [
        ("way-up", min_y > 0.0),
        ("way-down", max_y < 0.0),
        ("way-left", max_x < 0.0),
        ("way-right", min_x > 0.0),
    ]
    .into_iter()
    .filter(|&(_, off)| off)
    .map(|(way, _)| own(way, &[]))
    .collect();
    Some(if ways.is_empty() {
        own("finder-crosshair", &[])
    } else {
        ways.join(" ")
    })
}

/// Python's `max` of floats, never empty here: the first of the greatest.
fn greatest(values: impl Iterator<Item = f64>) -> f64 {
    values.reduce(more).unwrap_or(f64::NAN)
}

/// The camera's compass bearing in whole degrees, the compass turned as the field's is by its
/// quarter `turn`, and how many it looks down, below 0 up.
pub fn facing(yaw: f64, pitch: f64, turn: i64) -> Result<(i64, i64)> {
    Ok((
        py::modulo(
            py::round(180.0 - yaw.to_degrees() - (90 * turn) as f64)?,
            360,
        ),
        py::round(pitch.to_degrees())?,
    ))
}

/// Which way the camera looks, in words: "facing 135 looking down 20", or with `compass` in
/// the compass's eighths, "facing southeast looking down".
///
/// Python's `compass` defaults to False.
pub fn facing_words(looks: (i64, i64), compass: bool) -> Result<String> {
    let (bearing, down) = looks;
    if compass {
        return Ok(own(
            &format!("finder-compass-{}", tilt(down as f64)),
            &[("way", &eighth(bearing as f64)?)],
        ));
    }
    let tilt = match down {
        0 => "level",
        1.. => "down",
        _ => "up",
    };
    Ok(own(
        &format!("finder-facing-{tilt}"),
        &[("bearing", &bearing), ("degrees", &down.abs())],
    ))
}

fn eighth(bearing: f64) -> Result<String> {
    let at = py::modulo(py::round(bearing / 45.0)?, EIGHTHS.len() as i64);
    Ok(own(&format!("way-{}", EIGHTHS[at as usize]), &[]))
}

fn tilt(down: f64) -> &'static str {
    if down.abs() < LEVEL {
        "level"
    } else if down > 0.0 {
        "down"
    } else {
        "up"
    }
}

/// How many degrees right of the crosshair a point of the world is, and up from it: how far
/// the camera turns and tilts to have it there.
pub fn toward(camera: Vector, yaw: f64, pitch: f64, point: Vector) -> (f64, f64) {
    let [dx, dy, dz] = [
        point[0] - camera[0],
        point[1] - camera[1],
        point[2] - camera[2],
    ];
    let right = py::modulo_f((yaw - dx.atan2(dz)).to_degrees() + 180.0, 360.0) - 180.0;
    (right, (pitch + dy.atan2(py::hypot(dx, dz))).to_degrees())
}

/// Where a Pokémon is from the crosshair, as a tripod's head pans and tilts: "40 left 30
/// down", or "on the crosshair" where a photo would have it. Given which way the camera
/// `looks`, the way to face instead, in the compass's eighths: "south looking down".
///
/// Python's `looks` defaults to None.
pub fn degrees_words(sighting: &Sighting, looks: Option<(i64, i64)>) -> Result<String> {
    if sighting.on {
        return Ok(own("finder-crosshair", &[]));
    }
    if let Some((bearing, down)) = looks {
        return Ok(own(
            &format!("finder-toward-{}", tilt(down as f64 - sighting.up)),
            &[("way", &eighth(bearing as f64 + sighting.right)?)],
        ));
    }
    let (across, high) = (py::round(sighting.right)?, py::round(sighting.up)?);
    let parts: Vec<String> = [
        (
            if across > 0 {
                "finder-right"
            } else {
                "finder-left"
            },
            across,
        ),
        (if high > 0 { "finder-up" } else { "finder-down" }, high),
    ]
    .into_iter()
    .filter(|&(_, degrees)| degrees != 0)
    .map(|(word, degrees)| own(word, &[("degrees", &degrees.abs())]))
    .collect();
    Ok(Some(parts.join(" "))
        .filter(|said| !said.is_empty())
        .unwrap_or_else(|| own("finder-ahead", &[])))
}

/// Where the aim's beeps sound, across and down as a tone's place is, and seconds apart: in
/// the ear the camera turns toward, higher the further up it tilts, finer near the crosshair (a
/// square root), and in the middle and faster on it.
pub fn aim(sighting: &Sighting) -> (f64, f64, f64) {
    if sighting.on {
        return (0.5, 0.5, ON_EVERY);
    }
    let share =
        |degrees: f64, full: f64| less(degrees.abs() / full, 1.0).sqrt().copysign(degrees) / 2.0;
    (
        0.5 + share(sighting.right, FULL_ACROSS),
        0.5 - share(sighting.up, FULL_UP),
        AIM_EVERY,
    )
}

/// `struct.unpack_from("<3f", blob, offset)`.
fn vector(blob: &[u8], offset: i64) -> Result<Vector> {
    Ok([
        f32(blob, offset)?,
        f32(blob, offset + 4)?,
        f32(blob, offset + 8)?,
    ])
}

/// Says the Poké Finder's view as it changes: which way it looks once it stops turning, and
/// each Pokémon as it comes into view, moves about the crosshair and leaves. Its keys say more,
/// and beep the way to a Pokémon (`press`).
pub struct FinderReader {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    species: Rc<dyn Fn(i64) -> Option<String>>,
    turn: Rc<dyn Fn() -> i64>,
    tones: Option<Rc<dyn Beeper>>,
    speaks: bool,
    beeps: bool,
    compass: bool,
    event: i64,
    /// Each PokeModel's waist joint, found once.
    waists: IndexMap<i64, i64>,
    shown: Shown,
    /// Which way the camera looked at the last poll, None with no camera.
    looks: Option<(i64, i64)>,
    /// The slot of the Pokémon the keys say and beep.
    chosen: Option<i64>,
    aiming: bool,
}

impl FinderReader {
    /// `species` names a species, the game's own word; `turn` is the quarter the field's
    /// compass is turned by (`SunFieldReader.turn`); `tones` beeps the aim, None for none.
    /// `feedback` and `directions` are `[pa3ds.finder]`'s: what is said and beeped unasked, the
    /// aim beeping its first Pokémon from the moment the camera is up, and in degrees or the
    /// compass's eighths.
    ///
    /// Python's `tones` defaults to None, `feedback` to `FINDER_BOTH` and `directions` to `DEGREES`.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        species: Rc<dyn Fn(i64) -> Option<String>>,
        turn: Rc<dyn Fn() -> i64>,
        tones: Option<Rc<dyn Beeper>>,
        feedback: &str,
        directions: &str,
    ) -> Self {
        let beeps = FINDER_BEEPS.contains(&feedback);
        FinderReader {
            memory,
            names,
            species,
            turn,
            tones,
            speaks: FINDER_SPEAKS.contains(&feedback),
            beeps,
            compass: directions != DEGREES,
            event: 0,
            waists: IndexMap::new(),
            shown: Shown::default(),
            looks: None,
            chosen: None,
            aiming: beeps,
        }
    }

    /// Whether the Finder's camera was up at the last poll: its keys are taken while it is.
    pub fn open(&self) -> bool {
        self.looks.is_some()
    }

    /// Answer one of the Finder's keys (`keys.FINDER`): J and L choose a Pokémon, K says it
    /// again, in degrees from the crosshair, P says it and beeps it from there until Alt and P,
    /// and C says which way the camera looks. Each says, and beeps, a Pokémon the camera has
    /// out of view as well as in it, as the map's list says what is out of sight.
    pub fn press(&mut self, action: &str) -> Result<Option<String>> {
        if action == FINDER_FACING {
            return self
                .looks
                .map(|looks| facing_words(looks, self.compass))
                .transpose();
        }
        if action == FINDER_AIM_OFF {
            self.aiming = false;
            if let Some(tones) = &self.tones {
                tones.hush();
            }
            return Ok(Some(own("finder-aim-off", &[])));
        }
        if self.shown.seen.is_empty() {
            return Ok(Some(own("finder-none", &[])));
        }
        let mut slots: Vec<i64> = self.shown.seen.keys().copied().collect();
        slots.sort();
        let chosen = match self
            .chosen
            .and_then(|chosen| slots.iter().position(|&slot| slot == chosen))
        {
            None => slots[0],
            Some(at) if [FINDER_PREVIOUS, FINDER_NEXT].contains(&action) => {
                let step = if action == FINDER_NEXT { 1 } else { -1 };
                slots[py::modulo(at as i64 + step, slots.len() as i64) as usize]
            }
            Some(at) => slots[at],
        };
        self.chosen = Some(chosen);
        if action == FINDER_AIM {
            self.aiming = true;
            self.beep()?;
        }
        let sighting = &self.shown.seen[&chosen];
        let looks = if self.compass { self.looks } else { None };
        Ok(Some(own(
            "finder-pokemon",
            &[
                ("pokemon", &sighting.name),
                ("where", &degrees_words(sighting, looks)?),
            ],
        )))
    }

    /// Take in the Finder's event where a find has it.
    pub fn track(&mut self, events: &[i64], adding: bool) {
        match events.first() {
            Some(&event) if event != self.event => {
                self.forget(false);
                self.event = event;
            }
            None if !adding => self.forget(false),
            _ => {}
        }
    }

    /// What to say of the view now, each line with its category: nothing while no Finder is
    /// open, or where its feedback says nothing unasked. A Pokémon come onto the crosshair is a
    /// menu's line, which cuts off what is said where `interrupt` is on: it is there only a
    /// moment, and the lines queued before it are stale by then.
    pub fn poll(&mut self, now: f64) -> Result<Vec<(String, Category)>> {
        if self.event == 0 {
            return Ok(Vec::new());
        }
        if self.class(self.event)?.as_deref() != Some(EVENT) {
            self.forget(false);
            return Ok(Vec::new());
        }
        let manager = self.word(self.event + EVENT_MANAGER)?;
        let camera = if manager != 0 {
            self.word(manager + MANAGER_CAMERA)?
        } else {
            0
        };
        if camera == 0 || self.class(camera)?.as_deref() != Some(CAMERA) {
            // Between one session and the next of the same event: the next starts afresh, its
            // models built again, perhaps where the last one's were.
            self.forget(true);
            return Ok(Vec::new());
        }
        let head = self.memory.read(camera, CAMERA_HEAD)?;
        let at = vector(&head, CAMERA_AT)?;
        let pitch = f32(&head, CAMERA_START)? + f32(&head, CAMERA_TURNED)?;
        let yaw = f32(&head, CAMERA_START + 4)? + f32(&head, CAMERA_TURNED + 4)?;
        let zoom = match f32(&head, CAMERA_ZOOM)? {
            0.0 => 1.0,
            zoom => zoom,
        };
        self.looks = Some(facing(yaw, pitch, (self.turn)())?);
        let mut said: Vec<(String, Category)> = self
            .facing(now, yaw, pitch)?
            .map(|line| (line, Category::Screen))
            .into_iter()
            .collect();
        for (slot, offset) in MANAGER_MODELS.into_iter().enumerate() {
            let model = self.word(manager + offset)?;
            let line = self.pokemon(slot as i64, model, at, yaw, pitch, zoom)?;
            said.extend(line.map(|(line, crosshair)| {
                let category = if crosshair {
                    Category::Menu
                } else {
                    Category::Screen
                };
                (line, category)
            }));
        }
        self.beep()?;
        Ok(if self.speaks { said } else { Vec::new() })
    }

    /// Which way the camera looks, once it has held still and where its words have changed:
    /// in the compass's eighths, not at every degree it turned.
    fn facing(&mut self, now: f64, yaw: f64, pitch: f64) -> Result<Option<String>> {
        let shown = &mut self.shown;
        if shown.moved != Some((yaw, pitch)) {
            shown.moved = Some((yaw, pitch));
            shown.still_since = now;
        }
        let Some(looks) = self.looks.filter(|_| now - shown.still_since >= SETTLE) else {
            return Ok(None);
        };
        let words = facing_words(looks, self.compass)?;
        if shown.facing.as_ref() == Some(&words) {
            return Ok(None);
        }
        shown.facing = Some(words.clone());
        Ok(Some(words))
    }

    /// Move the aim's beeps to where the chosen Pokémon is now, the first the camera has
    /// where none is chosen, or end them where the camera has none.
    fn beep(&mut self) -> Result<()> {
        let Some(tones) = self.tones.as_ref().filter(|_| self.aiming) else {
            return Ok(());
        };
        let seen = &self.shown.seen;
        if !self.chosen.is_some_and(|chosen| seen.contains_key(&chosen)) && !seen.is_empty() {
            self.chosen = seen.keys().min().copied();
        }
        match self.chosen.and_then(|chosen| seen.get(&chosen)) {
            None => {
                tones.hush();
                Ok(())
            }
            Some(sighting) => {
                let (across, down, every) = aim(sighting);
                tones.pulse(across, down, every, AIM_LASTING)
            }
        }
    }

    /// What to say of one Pokémon, and whether it is on the crosshair.
    fn pokemon(
        &mut self,
        slot: i64,
        model: i64,
        camera: Vector,
        yaw: f64,
        pitch: f64,
        zoom: f64,
    ) -> Result<Option<(String, bool)>> {
        let mut r#where = None;
        let mut name = None;
        self.shown.seen.shift_remove(&slot);
        if model != 0 && self.class(model)?.as_deref() == Some(MODEL) {
            let head = self.memory.read(model, MODEL_HEAD)?;
            name = (self.species)(u16(&head, MODEL_SPECIES)?);
            let poke = u32(&head, MODEL_POKE)?;
            let waist = if poke != 0 { self.waist(poke)? } else { None };
            if let Some(waist) = waist {
                let matrix = self.memory.read(waist + JOINT_MATRIX, 0x30)?;
                // `matrix[3::4]` of its twelve floats, the last of each row.
                let stands = [
                    f32(&matrix, 3 * 4)?,
                    f32(&matrix, 7 * 4)?,
                    f32(&matrix, 11 * 4)?,
                ];
                let turn = vector(&self.memory.read(poke + POKE_ROTATION, 12)?, 0)?;
                let least = vector(&head, MODEL_LEAST)?;
                let most = vector(&head, MODEL_MOST)?;
                r#where = place(&corners(
                    camera, yaw, pitch, zoom, stands, turn, least, most,
                )?);
                let half = [0, 1, 2].map(|i| (least[i] + most[i]) / 2.0);
                let middle = added(stands, rotated(turn, half));
                if let Some(name) = &name {
                    let (right, up) = toward(camera, yaw, pitch, middle);
                    self.shown.seen.insert(
                        slot,
                        Sighting {
                            name: name.clone(),
                            right,
                            up,
                            on: r#where.as_ref() == Some(&own("finder-crosshair", &[])),
                        },
                    );
                }
            }
        }
        let was = self.shown.r#where.insert(slot, r#where.clone()).flatten();
        let Some(name) = name.filter(|_| r#where != was) else {
            return Ok(None);
        };
        Ok(Some(match r#where {
            None => (own("finder-gone", &[("pokemon", &name)]), false),
            Some(r#where) => (
                own("finder-pokemon", &[("pokemon", &name), ("where", &r#where)]),
                r#where == own("finder-crosshair", &[]),
            ),
        }))
    }

    /// The joint a PokeModel's box is about, found once its model is built; None before, or
    /// where its resource keeps its joints otherwise (+0x13c set), which no Pokémon of Acerola's
    /// trial's does.
    fn waist(&mut self, poke: i64) -> Result<Option<i64>> {
        if let Some(&joint) = self.waists.get(&poke) {
            return Ok(Some(joint));
        }
        let resource = self.word(poke + POKE_RESOURCE)?;
        if resource == 0 || self.word(resource + RESOURCE_OTHER)? != 0 {
            return Ok(None);
        }
        let count = self.word(resource + RESOURCE_JOINTS)?;
        let table = self.word(resource + RESOURCE_TABLE)?;
        for index in 0..count.min(MOST_JOINTS) {
            let joint = table + index * JOINT_SIZE;
            let name = self.word(joint + JOINT_NAME)?;
            if name != 0 && self.memory.read(name, WAIST.len() as i64)? == WAIST {
                self.waists.insert(poke, joint);
                return Ok(Some(joint));
            }
        }
        Ok(None)
    }

    fn word(&self, address: i64) -> Result<i64> {
        u32(&self.memory.read(address, 4)?, 0)
    }

    fn class(&self, address: i64) -> Result<Option<String>> {
        self.names.of_vtable(self.word(address)?)
    }

    fn forget(&mut self, keep_event: bool) {
        if !keep_event {
            self.event = 0;
        }
        self.waists.clear();
        self.shown = Shown::default();
        self.looks = None;
        self.chosen = None;
        self.aiming = self.beeps;
        if let Some(tones) = &self.tones {
            tones.hush();
        }
    }
}
