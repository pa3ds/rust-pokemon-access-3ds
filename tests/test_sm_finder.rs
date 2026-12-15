//! The Poké Finder's view (spike 347): its Pokémon placed as the game's photo places them.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::config::{COMPASS, DEGREES, FINDER_BOTH, FINDER_OFF, FINDER_TONES};
use crate::core::folders::data_path;
use crate::core::rtti::ClassNames;
use crate::core::speech::Category;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::field::keys::{
    FINDER_AGAIN, FINDER_AIM, FINDER_AIM_OFF, FINDER_FACING, FINDER_NEXT,
};
use crate::games::sm::finder::{self, Beeper, FinderReader, Sighting, Vector, aim, corners, place};
use crate::py::{self, Result};

const EVENT: i64 = 0x30000000;
const MANAGER: i64 = 0x30001000;
const CAMERA: i64 = 0x30002000;
const MODEL: i64 = 0x30003000;
const POKE: i64 = 0x30004000;
const RESOURCE: i64 = 0x30006000;
const JOINTS: i64 = 0x30007000;
/// sun_acerola's_trial_2's Haunter and the camera it was shot from (`HAUNTER_CAMERA`).
const HAUNTER_LEAST: Vector = [-58.9, -50.6, -63.2];
const HAUNTER_MOST: Vector = [58.9, 59.9, 64.4];
const HAUNTER_CAMERA: Vector = [791.0, 120.0, 3325.0];

/// Python's autouse fixture: Sun's words, put in place by each test that says any.
fn sun_words() {
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&data_path().unwrap().join("sm")),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
}

/// The waist, the Haunter's rotation, the camera's yaw and pitch, and the game's own box.
type Shot = (Vector, Vector, f64, f64, [i64; 4]);
const SHOTS: [Shot; 2] = [
    (
        [698.6, 200.1, 2956.8],
        [0.0, -2.1037, 0.0],
        -2.91622,
        0.16720,
        [-103, 89, 85, 267],
    ),
    (
        [990.3, 226.5, 2904.8],
        [0.0, 0.3761, 0.0],
        -3.75398,
        -0.24470,
        [-140, -54, 6, 67],
    ),
];

fn box_of(&(waist, turn, yaw, pitch, _game): &Shot) -> Vec<Option<(f64, f64)>> {
    corners(
        HAUNTER_CAMERA,
        yaw,
        pitch,
        1.0,
        waist,
        turn,
        HAUNTER_LEAST,
        HAUNTER_MOST,
    )
    .unwrap()
}

/// The two shots of sun_acerola's_trial_2 where the Haunter stood still: the game's own box
/// kept for each (its manager's +0x750), to the pixel.
#[test]
fn test_a_box_is_drawn_onto_the_screen_as_the_game_drew_it() {
    for shot in &SHOTS {
        let corners: Vec<(f64, f64)> = box_of(shot).into_iter().flatten().collect();
        let xs = || corners.iter().map(|corner| corner.0);
        let ys = || corners.iter().map(|corner| corner.1);
        let drawn = [
            xs().fold(f64::INFINITY, f64::min),
            ys().fold(f64::INFINITY, f64::min),
            xs().fold(f64::NEG_INFINITY, f64::max),
            ys().fold(f64::NEG_INFINITY, f64::max),
        ];
        assert_eq!(drawn.map(|value| py::round(value).unwrap()), shot.4);
    }
}

/// The first shot's box is above the crosshair, the battle's over it.
#[test]
fn test_only_a_box_over_the_crosshair_is_on_it() {
    sun_words();
    assert_eq!(place(&box_of(&SHOTS[0])).as_deref(), Some("up"));
    assert_eq!(
        place(&box_of(&SHOTS[1])).as_deref(),
        Some("on the crosshair")
    );
    // A box behind the camera, or too little of one on the screen, is out of view.
    assert_eq!(place(&[None, Some((0.0, 0.0))]), None);
    assert_eq!(place(&[Some((195.0, 0.0)), Some((210.0, 5.0))]), None);
    assert_eq!(
        place(&[Some((-300.0, -200.0)), Some((-250.0, -150.0))]),
        None
    );
    assert_eq!(
        place(&[Some((-300.0, -200.0)), Some((-150.0, -100.0))]).as_deref(),
        Some("down left")
    );
}

fn floats(memory: &FakeMemory, address: i64, values: &[f64]) {
    let bytes: Vec<u8> = values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect();
    memory.write(address, &bytes);
}

/// The aim's beeps as told: where and how often, None once hushed.
#[derive(Default)]
struct FakeTones {
    told: RefCell<Vec<Option<(f64, f64, f64)>>>,
}

impl FakeTones {
    fn last(&self) -> Option<(f64, f64, f64)> {
        *self.told.borrow().last().expect("something told")
    }
}

impl Beeper for FakeTones {
    fn pulse(&self, across: f64, down: f64, every: f64, _lasting: f64) -> Result<()> {
        self.told.borrow_mut().push(Some((
            py::round_to(across, 3),
            py::round_to(down, 3),
            every,
        )));
        Ok(())
    }

    fn hush(&self) {
        self.told.borrow_mut().push(None);
    }
}

/// The battle's shot of sun_acerola's_trial_2, laid out as the game lays it out, the camera
/// looking up as the player had it.
fn haunter(
    tones: Option<Rc<FakeTones>>,
    feedback: &str,
    directions: &str,
) -> (Arc<FakeMemory>, FinderReader) {
    sun_words();
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    memory.u32(EVENT, &[classes.add(finder::EVENT)]);
    memory.u32(EVENT + 0x28, &[MANAGER]);
    memory.u32(MANAGER + 0x20, &[CAMERA]);
    memory.u32(MANAGER + 0x28, &[MODEL]);
    memory.u32(CAMERA, &[classes.add(finder::CAMERA)]);
    let (waist, turn, yaw, pitch, _game) = SHOTS[1];
    floats(&memory, CAMERA + 0x04, &HAUNTER_CAMERA);
    floats(&memory, CAMERA + 0x10, &[0.0, yaw, 0.0, 0.0, 0.0]);
    floats(&memory, CAMERA + 0x70, &[1.0]);
    memory.u32(MODEL, &[classes.add(finder::MODEL)]);
    memory.u32(MODEL + 0x20, &[POKE]);
    memory.u16(MODEL + 0x48, 93);
    floats(&memory, MODEL + 0xB4, &HAUNTER_LEAST);
    floats(&memory, MODEL + 0xC4, &HAUNTER_MOST);
    memory.u32(POKE + 0x04, &[RESOURCE]);
    floats(&memory, POKE + 0x10, &turn);
    memory.u32(RESOURCE + 0xD0, &[3]);
    memory.u32(RESOURCE + 0x100, &[JOINTS]);
    for (index, name) in [&b"Origin\0"[..], b"Hips\0", b"Waist\0"]
        .into_iter()
        .enumerate()
    {
        let joint = JOINTS + index as i64 * 0x10C;
        memory.u32(joint + 0x108, &[joint + 0x100]);
        memory.write(joint + 0x100, name);
    }
    floats(
        &memory,
        JOINTS + 2 * 0x10C + 0x48,
        &[
            1.0, 0.0, 0.0, waist[0], 0.0, 1.0, 0.0, waist[1], 0.0, 0.0, 1.0, waist[2],
        ],
    );
    let mut reader = FinderReader::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Rc::new(|number| (number == 93).then(|| "Haunter".to_string())),
        Rc::new(|| 0),
        tones.map(|tones| tones as Rc<dyn Beeper>),
        feedback,
        directions,
    );
    reader.track(&[EVENT], true);
    // Looking up: the camera's pitch is the player's alone here.
    floats(&memory, CAMERA + 0x1C, &[pitch]);
    (memory, reader)
}

/// One poll's lines, as the Python compares them.
fn lines(line: &str, category: Category) -> Vec<(String, Category)> {
    vec![(line.to_string(), category)]
}

#[test]
fn test_the_view_is_said_as_it_changes() {
    let (memory, mut reader) = haunter(None, FINDER_BOTH, DEGREES);
    assert_eq!(
        reader.poll(0.0).unwrap(),
        lines("Haunter on the crosshair", Category::Menu)
    );
    // Which way it looks waits for the camera to hold still: yaw -3.754 looks 35 degrees east of
    // north, and up by 14 degrees.
    assert_eq!(reader.poll(0.1).unwrap(), vec![]);
    assert_eq!(
        reader.poll(0.4).unwrap(),
        lines("facing 35 looking up 14", Category::Screen)
    );
    // Turned off the Haunter, the view loses it.
    floats(&memory, CAMERA + 0x20, &[(-90.0f64).to_radians()]);
    assert_eq!(
        reader.poll(0.5).unwrap(),
        lines("Haunter out of view", Category::Screen)
    );
    assert_eq!(reader.poll(0.6).unwrap(), vec![]);
    assert_eq!(
        reader.poll(0.9).unwrap(),
        lines("facing 125 looking up 14", Category::Screen)
    );
    // Between two sessions of one event its manager is gone, and the next is said afresh.
    memory.u32(EVENT + 0x28, &[0]);
    assert_eq!(reader.poll(1.0).unwrap(), vec![]);
    assert!(!reader.open());
    memory.u32(EVENT + 0x28, &[MANAGER]);
    assert_eq!(reader.poll(1.1).unwrap(), vec![]);
    assert_eq!(
        reader.poll(1.5).unwrap(),
        lines("facing 125 looking up 14", Category::Screen)
    );
    // The Finder put away, nothing is read of it.
    memory.u32(EVENT, &[0]);
    assert_eq!(reader.poll(2.0).unwrap(), vec![]);
}

/// What a key says, as the Python compares it.
fn pressed(reader: &mut FinderReader, action: &str) -> String {
    reader.press(action).unwrap().expect("something said")
}

#[test]
fn test_the_keys_say_and_beep_the_way_to_a_pokemon() {
    let tones = Rc::new(FakeTones::default());
    let (memory, mut reader) = haunter(Some(tones.clone()), FINDER_BOTH, DEGREES);
    assert_eq!(pressed(&mut reader, FINDER_AGAIN), "no Pokémon");
    reader.poll(0.0).unwrap();
    assert!(reader.open());
    assert_eq!(
        pressed(&mut reader, FINDER_FACING),
        "facing 35 looking up 14"
    );
    tones.told.borrow_mut().clear();
    // On the crosshair, the beeps are in the middle and fast.
    assert_eq!(pressed(&mut reader, FINDER_AIM), "Haunter on the crosshair");
    assert_eq!(*tones.told.borrow(), vec![Some((0.5, 0.5, 0.1))]);
    // Turned right off it, it is said and beeped left, and a little lower.
    floats(&memory, CAMERA + 0x20, &[(-90.0f64).to_radians()]);
    reader.poll(0.5).unwrap();
    assert_eq!(pressed(&mut reader, FINDER_NEXT), "Haunter 100 left 1 down");
    assert_eq!(tones.last(), Some((0.128, 0.54, 0.5)));
    assert_eq!(pressed(&mut reader, FINDER_AIM_OFF), "beeps off");
    assert_eq!(tones.last(), None);
    reader.poll(0.6).unwrap();
    assert_eq!(tones.last(), None);
    // The Finder put away, its beeps end with it.
    pressed(&mut reader, FINDER_AIM);
    memory.u32(EVENT, &[0]);
    reader.poll(1.0).unwrap();
    assert_eq!(tones.last(), None);
    assert!(!reader.open());
}

#[test]
fn test_the_beeps_are_finer_near_the_crosshair() {
    let gengar = |right, up, on| Sighting {
        name: "Gengar".to_string(),
        right,
        up,
        on,
    };
    assert_eq!(aim(&gengar(0.0, 0.0, true)), (0.5, 0.5, 0.1));
    assert_eq!(aim(&gengar(45.0, -90.0, false)), (0.75, 1.0, 0.5));
    assert_eq!(aim(&gengar(-400.0, 22.5, false)), (0.0, 0.25, 0.5));
}

#[test]
fn test_tones_alone_beep_from_the_start_and_say_nothing_unasked() {
    let tones = Rc::new(FakeTones::default());
    let (memory, mut reader) = haunter(Some(tones.clone()), FINDER_TONES, DEGREES);
    assert_eq!(reader.poll(0.0).unwrap(), vec![]);
    assert_eq!(reader.poll(0.4).unwrap(), vec![]);
    assert_eq!(tones.last(), Some((0.5, 0.5, 0.1)));
    // Its keys still answer, and stop the beeps until asked again.
    assert_eq!(pressed(&mut reader, FINDER_AIM_OFF), "beeps off");
    floats(&memory, CAMERA + 0x20, &[(-90.0f64).to_radians()]);
    reader.poll(0.5).unwrap();
    assert_eq!(tones.last(), None);
    assert_eq!(
        pressed(&mut reader, FINDER_AGAIN),
        "Haunter 100 left 1 down"
    );
}

#[test]
fn test_off_says_and_beeps_nothing_unasked() {
    let tones = Rc::new(FakeTones::default());
    let (_memory, mut reader) = haunter(Some(tones.clone()), FINDER_OFF, DEGREES);
    assert_eq!(reader.poll(0.0).unwrap(), vec![]);
    assert_eq!(reader.poll(0.4).unwrap(), vec![]);
    assert!(tones.told.borrow().iter().all(Option::is_none));
    assert_eq!(
        pressed(&mut reader, FINDER_FACING),
        "facing 35 looking up 14"
    );
}

#[test]
fn test_the_compass_says_eighths() {
    let (memory, mut reader) = haunter(None, FINDER_BOTH, COMPASS);
    reader.poll(0.0).unwrap();
    assert_eq!(
        reader.poll(0.4).unwrap(),
        lines("facing northeast looking up", Category::Screen)
    );
    // Turned a few degrees, the Haunter is off the crosshair, and the compass's words are the same
    // and not said again.
    floats(&memory, CAMERA + 0x20, &[(-4.0f64).to_radians()]);
    assert_eq!(
        reader.poll(0.5).unwrap(),
        lines("Haunter left", Category::Screen)
    );
    assert_eq!(reader.poll(0.9).unwrap(), vec![]);
    // The way to face to have it on the crosshair: 100 degrees left of 125 is 25, northeast, and
    // 13 up.
    floats(&memory, CAMERA + 0x20, &[(-90.0f64).to_radians()]);
    reader.poll(1.0).unwrap();
    assert_eq!(
        pressed(&mut reader, FINDER_AGAIN),
        "Haunter northeast looking up"
    );
    assert_eq!(
        pressed(&mut reader, FINDER_FACING),
        "facing southeast looking up"
    );
}
