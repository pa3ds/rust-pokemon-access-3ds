//! Mantine Surf's ride (spike 364), with the numbers us_mantine_surf had.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::FakeMemory;
use crate::core::config::{FINDER_BOTH, FINDER_OFF, FINDER_TONES};
use crate::core::folders::data_path;
use crate::core::speech::Category;
use crate::core::tones::Wave;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::field::keys::{
    SURF_MOVES, SURF_NEXT, SURF_PLACE, SURF_PREVIOUS, SURF_PROGRESS, SURF_SCORE, SURF_WAVE,
};
use crate::games::sm::finder::Beeper;
use crate::games::sm::surf::{self, FLYING, LEAPING, RIDING, Ride, SPINNING, Sounder, SurfReader};
use crate::py::Result;

const PROCESS: i64 = 0x33000000;
const RIDE: i64 = 0x33002000;
const RECORD: i64 = 0x33004000;
const SCREENS: i64 = 0x33006000;
const VIEW: i64 = 0x33008000;
const SET: i64 = 0x3300A000;
const MODEL: i64 = 0x3300C000;
const NODE: i64 = 0x3300E000;
const ROWS: i64 = 0x33010000;
const REEF: i64 = 0x33012000;
const REEF_NODE: i64 = 0x33014000;
const SCORES: i64 = 0x33016000;
const PLAYER: i64 = RIDE + surf::PLAYER;
const WAVE: i64 = RIDE + surf::WAVE;
/// Mantine at the lip of a low wave, climbing.
const LIP: Ride = Ride {
    state: RIDING,
    x: 585.0,
    water: 1000.0,
    height: 0.0,
    rise: 0.0,
    speed: 1312.0,
    across: -600.0,
    heading: -90.0,
    boost: false,
    gravity: 2300.0,
    spun: 0,
    queued: false,
    wave: 0,
    foot: 2000.0,
    along: 0.5,
};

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

type Heard = Rc<RefCell<Vec<&'static str>>>;

/// The tone as told: "beeps", "quick" beeps, "steady" or "silent".
#[derive(Default)]
struct FakeTones {
    told: Heard,
    whistled: RefCell<Heard>,
}

impl Beeper for FakeTones {
    fn pulse(&self, _across: f64, _down: f64, every: f64, _lasting: f64) -> Result<()> {
        self.told.borrow_mut().push(if every == surf::BEEP_EVERY {
            "beeps"
        } else {
            "quick"
        });
        Ok(())
    }

    fn hush(&self) {
        self.told.borrow_mut().push("silent");
    }
}

impl Sounder for FakeTones {
    fn beside(&self) -> Rc<dyn Sounder> {
        let over = FakeTones::default();
        *self.whistled.borrow_mut() = over.told.clone();
        Rc::new(over)
    }

    fn glide(&self, start: (f64, f64), end: (f64, f64), _wave: Wave) -> Result<()> {
        self.told
            .borrow_mut()
            .push(if end.1 < start.1 { "up" } else { "down" });
        Ok(())
    }

    fn play(&self, _across: f64, _down: f64, _wave: Wave) -> Result<()> {
        self.told.borrow_mut().push("steady");
        Ok(())
    }
}

impl FakeTones {
    fn told(&self) -> Vec<&'static str> {
        self.told.borrow().clone()
    }

    fn whistled(&self) -> Vec<&'static str> {
        self.whistled.borrow().borrow().clone()
    }
}

#[test]
fn test_the_tone_rises_with_mantine_up_the_wave_and_into_the_air() {
    let ride = [
        Ride { x: 3500.0, ..LIP },
        Ride { x: 2000.0, ..LIP },
        Ride { x: 1200.0, ..LIP },
        LIP,
        Ride {
            state: FLYING,
            height: 100.0,
            ..LIP
        },
        Ride {
            state: FLYING,
            height: 700.0,
            ..LIP
        },
    ];
    let downs: Vec<f64> = ride.iter().map(|at| at.tone().1).collect();
    assert!(downs.windows(2).all(|pair| pair[0] > pair[1]), "{downs:?}");
    assert_eq!(downs[0], 1.0);
    // Climbing is in the right ear, as the Circle Pad is pushed, going down in the left, and a
    // jump in both.
    let falling = Ride {
        heading: 90.0,
        ..LIP
    };
    assert_eq!(
        [&LIP, &falling, &ride[4]].map(|at| at.tone().0),
        [1.0, 0.0, 0.5]
    );
}

/// us_mantine_surf's last jump: a spin begun at 557.95 s landed, and by its end another would
/// not have. Its third lesson's second spin, begun at 357.98 s, crashed.
#[test]
fn test_a_spin_is_worth_starting_only_while_it_ends_before_the_water() {
    let at = |state: i64, height: f64, rise: f64| Ride {
        state,
        height,
        rise,
        ..LIP
    };
    assert!((at(FLYING, 243.0, 480.0).falls() - 0.71).abs() <= 0.01);
    assert!(at(LEAPING, 62.0, 710.0).acts());
    assert!(!at(FLYING, 86.0, -977.0).acts());
    assert!(!at(FLYING, 385.0, -270.0).acts());
    // Amid a spin there must be time for the rest of it too, and for one already pushed for.
    let high = Ride {
        spun: 10,
        ..at(SPINNING, 700.0, 600.0)
    };
    assert!(high.acts());
    assert!(
        !Ride {
            queued: true,
            ..high
        }
        .acts()
    );
}

/// At 600 a second, 0.8 s before the lip of a low wave, and not while Mantine goes down.
#[test]
fn test_the_lip_is_told_in_time_to_turn_back() {
    assert!(!Ride { x: 1100.0, ..LIP }.tops());
    assert!(Ride { x: 1060.0, ..LIP }.tops());
    assert!(
        Ride {
            x: 1400.0,
            across: -1100.0,
            ..LIP
        }
        .tops()
    );
    assert!(
        !Ride {
            x: 1060.0,
            across: 600.0,
            ..LIP
        }
        .tops()
    );
    assert!(
        !Ride {
            state: FLYING,
            x: 1060.0,
            ..LIP
        }
        .tops()
    );
}

/// `_player`'s arguments, each as Python defaults it.
struct Player {
    state: i64,
    x: f64,
    water: f64,
    height: f64,
    rise: f64,
    speed: f64,
    heading: f64,
    across: f64,
    boost: bool,
    spun: i64,
    queued: i64,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            state: RIDING,
            x: 2250.0,
            water: 0.0,
            height: 0.0,
            rise: 0.0,
            speed: 1000.0,
            heading: 0.0,
            across: 0.0,
            boost: false,
            spun: 0,
            queued: -1,
        }
    }
}

fn floats(memory: &FakeMemory, address: i64, values: &[f64]) {
    let bytes: Vec<u8> = values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect();
    memory.write(address, &bytes);
}

fn put(memory: &FakeMemory, player: Player) {
    memory.write(PLAYER + 0x0C, &[player.state as u8]);
    floats(
        memory,
        PLAYER + 0x2C,
        &[player.across, player.rise, player.speed],
    );
    floats(memory, PLAYER + 0x6C, &[player.x, player.water]);
    memory.write(PLAYER + 0x21D, &[u8::from(player.boost)]);
    floats(memory, PLAYER + 0x238, &[player.heading]);
    floats(memory, PLAYER + 0x264, &[-2300.0]);
    memory.u32(PLAYER + 0x274, &[player.spun]);
    memory.write(PLAYER + 0x299, &[player.queued as u8]);
    floats(
        memory,
        NODE + 0x20,
        &[player.x, player.water + player.height, 9000.0],
    );
}

/// What has scored, in the ring the game keeps it in.
fn score(memory: &FakeMemory, scored: &[(i64, i64)]) {
    let ring = SCORES;
    let nodes: Vec<i64> = (1..=scored.len() as i64)
        .map(|index| SCORES + 0x20 * index)
        .collect();
    let mut before = ring;
    for &node in nodes.iter().chain([&ring]) {
        memory.u32(before + 4, &[node]);
        before = node;
    }
    for (&at, &(kind, points)) in nodes.iter().zip(scored) {
        memory.u32(at + 8, &[kind, points]);
    }
    memory.u32(SCREENS + surf::RING, &[ring]);
    memory.u32(SCREENS + surf::RINGED, &[scored.len() as i64]);
    memory.u32(
        RECORD + 8,
        &[0, scored.iter().map(|&(_, points)| points).sum()],
    );
}

fn ride_with(
    feedback: &str,
    learned: &'static [i64],
) -> (Arc<FakeMemory>, SurfReader, Rc<FakeTones>) {
    sun_words();
    let (memory, tones) = (FakeMemory::new(), Rc::new(FakeTones::default()));
    memory.u32(PROCESS + surf::RUNS, &[1]);
    memory.u32(PROCESS + surf::RIDE, &[RIDE]);
    memory.u32(RIDE + surf::RECORD, &[RECORD, SCREENS]);
    memory.u32(RIDE + surf::LENGTH, &[2233]);
    memory.write(RIDE + surf::STATE, &[surf::RIDES_NOW as u8]);
    memory.u32(PLAYER + 8, &[SET]);
    memory.u32(SET + 0x1EC + 0x14, &[MODEL]);
    memory.u32(MODEL + 4, &[NODE]);
    floats(&memory, WAVE + 0x6C, &[2000.0]);
    put(&memory, Player::default());
    score(&memory, &[]);
    let reader = SurfReader::new(
        memory.clone(),
        Rc::new(|number| (number == 72).then(|| "Tentacool".to_string())),
        Rc::new(|line| {
            Ok(match line {
                50 => Some("Gorebyss Spiral"),
                51 => Some("Huntail Spiral"),
                52 => Some("Lanturn 360"),
                _ => None,
            }
            .map(String::from))
        }),
        Some(tones.clone()),
        feedback,
        Rc::new(move |flag| Ok(Some(i64::from(learned.contains(&flag))))),
    );
    (memory, reader, tones)
}

fn ride() -> (Arc<FakeMemory>, SurfReader, Rc<FakeTones>) {
    ride_with(FINDER_BOTH, &[])
}

fn obstacle(memory: &FakeMemory, kind: u8, x: f64, z: f64) {
    memory.u32(RIDE + surf::OBSTACLES + 0x30, &[ROWS, 1]);
    memory.u32(ROWS, &[REEF]);
    memory.write(REEF + surf::KIND, &[kind, 1]);
    memory.u32(REEF + 0x14, &[REEF + 0x200]);
    memory.u32(REEF + 0x204, &[REEF_NODE]);
    floats(memory, REEF_NODE + 0x20, &[x, 0.0, z]);
}

/// `reader.poll(PROCESS, now)`.
fn poll(reader: &mut SurfReader, now: f64) -> Vec<(String, Category)> {
    reader.poll(PROCESS, now).unwrap()
}

fn one(line: &str, category: Category) -> Vec<(String, Category)> {
    vec![(line.to_string(), category)]
}

fn press(reader: &mut SurfReader, action: &str) -> Option<String> {
    reader.press(action).unwrap()
}

#[test]
fn test_the_tone_beeps_on_flat_water_holds_on_the_wave_and_beeps_quickly_to_push() {
    let (memory, mut reader, tones) = ride();
    poll(&mut reader, 0.0);
    put(
        &memory,
        Player {
            x: 1500.0,
            water: 125.0,
            heading: -60.0,
            ..Player::default()
        },
    );
    poll(&mut reader, 0.1);
    put(
        &memory,
        Player {
            x: 1387.0,
            water: 188.0,
            heading: 73.0,
            boost: true,
            ..Player::default()
        },
    );
    poll(&mut reader, 0.2);
    assert_eq!(tones.told(), ["beeps", "steady", "quick"]);
    // A page of a lesson stands the water still, and the end of the app ends the tone.
    memory.u32(RIDE + surf::COURSE, &[surf::THE_LESSONS]);
    memory.u32(RIDE + surf::LESSONS + 0x0C, &[2]);
    poll(&mut reader, 0.3);
    assert!(reader.open());
    reader.close().unwrap();
    assert_eq!(tones.told()[3..], ["silent", "silent"]);
    assert!(!reader.open());
}

/// The ride's last jump, 120 and 9 for landing, and the one before, which crashed.
#[test]
fn test_a_jumps_points_are_said_as_it_ends() {
    let (memory, mut reader, _tones) = ride();
    assert_eq!(poll(&mut reader, 0.0), []);
    put(
        &memory,
        Player {
            state: SPINNING,
            x: 540.0,
            water: 1078.0,
            height: 320.0,
            rise: -1018.0,
            speed: 1208.0,
            heading: -90.0,
            ..Player::default()
        },
    );
    score(&memory, &[(8, 103)]);
    assert_eq!(poll(&mut reader, 0.1), one("land", Category::Warning));
    put(
        &memory,
        Player {
            state: surf::CRASHED,
            x: 540.0,
            water: 1078.0,
            ..Player::default()
        },
    );
    assert_eq!(
        poll(&mut reader, 0.2),
        one("crashed in Front Flip 103", Category::Screen)
    );
    assert_eq!(poll(&mut reader, 0.3), []);
    put(&memory, Player::default());
    score(&memory, &[(8, 103), (10, 120), (11, 9)]);
    assert_eq!(
        poll(&mut reader, 0.4),
        one("Right Roll 120 Landing Bonus 9", Category::Screen)
    );
    // The results come up once, the score first, and what scored added up by move.
    score(&memory, &[(8, 103), (10, 120), (11, 9), (10, 95)]);
    memory.write(RIDE + surf::STATE, b"\x03");
    memory.u32(SCREENS + surf::RESULTS, &[VIEW]);
    memory.u32(VIEW + surf::RESULTS_STATE, &[1]);
    assert_eq!(poll(&mut reader, 0.5), []);
    memory.u32(VIEW + surf::RESULTS_STATE, &[2]);
    let lines: Vec<String> = poll(&mut reader, 0.6)
        .into_iter()
        .map(|(line, _category)| line)
        .collect();
    assert_eq!(
        lines,
        [
            "score 327 best 0",
            "2 Right Roll 215",
            "Front Flip 103",
            "Landing Bonus 9"
        ]
    );
    assert_eq!(poll(&mut reader, 0.7), []);
    // Another ride, kept where the last one was, is told afresh.
    reader.close().unwrap();
    assert_eq!(poll(&mut reader, 0.8).len(), 4);
}

/// Two rolls scored and one was finished: a spin scores as it starts.
#[test]
fn test_a_crash_names_the_spin_the_water_cut_short_last() {
    let (memory, mut reader, _tones) = ride();
    put(
        &memory,
        Player {
            state: surf::CRASHED,
            ..Player::default()
        },
    );
    score(&memory, &[(10, 131), (10, 87)]);
    assert_eq!(
        poll(&mut reader, 0.0),
        one("Right Roll 131 crashed in Right Roll 87", Category::Screen)
    );
}

fn cues(reader: &mut SurfReader, now: f64) -> Vec<String> {
    poll(reader, now)
        .into_iter()
        .filter(|(_, category)| *category == Category::Warning)
        .map(|(line, _)| line)
        .collect()
}

/// us_mantine_surf's dive at 522 s: ready after half a second of going down, the turn paying
/// until Mantine climbs straight up.
#[test]
fn test_a_dive_is_cued_trough_once_and_the_climb_after_it_lip_once() {
    let (memory, mut reader, tones) = ride();
    let at = |x: f64, water: f64, across: f64, heading: f64, boost: bool| {
        put(
            &memory,
            Player {
                x,
                water,
                across,
                heading,
                boost,
                ..Player::default()
            },
        )
    };
    let none: [&str; 0] = [];
    at(1028.0, 470.0, 780.0, 90.0, false);
    assert_eq!(cues(&mut reader, 0.0), none);
    at(1200.0, 320.0, 900.0, 90.0, true);
    assert_eq!(cues(&mut reader, 0.1), ["trough"]);
    at(1576.0, 90.0, -328.0, -21.0, true);
    assert_eq!(cues(&mut reader, 0.2), none);
    at(1278.0, 260.0, -915.0, -84.0, true);
    assert_eq!(cues(&mut reader, 0.3), ["lip"]);
    at(979.0, 520.0, -780.0, -90.0, false);
    assert_eq!(cues(&mut reader, 0.4), none);
    assert_eq!(tones.whistled(), ["down", "up"]);
}

#[test]
fn test_a_jump_is_cued_spin_by_spin_and_then_to_land() {
    let (memory, mut reader, tones) = ride();
    let up = |state: i64, height: f64, rise: f64, spun: i64, queued: i64| {
        put(
            &memory,
            Player {
                state,
                x: 153.0,
                water: 1738.0,
                height,
                rise,
                heading: -90.0,
                spun,
                queued,
                ..Player::default()
            },
        )
    };
    let none: [&str; 0] = [];
    up(LEAPING, 0.0, 0.0, 0, -1);
    assert_eq!(cues(&mut reader, 0.0), none);
    up(LEAPING, 20.0, 2720.0, 0, -1);
    assert_eq!(cues(&mut reader, 0.0), ["spin"]);
    // Pushed for in the lift, it starts as the lift ends.
    up(LEAPING, 300.0, 2720.0, 0, 10);
    assert_eq!(cues(&mut reader, 0.2), none);
    up(SPINNING, 640.0, 2640.0, 0, -1);
    assert_eq!(cues(&mut reader, 0.5), ["spin"]);
    // Two looks in one of the game's frames are one spin.
    assert_eq!(cues(&mut reader, 0.51), none);
    up(SPINNING, 1400.0, 1700.0, 12, -1);
    assert_eq!(cues(&mut reader, 0.9), none);
    assert_eq!(tones.whistled(), none);
    // The next spin begins its frames again.
    up(SPINNING, 1700.0, 1300.0, 0, -1);
    assert_eq!(cues(&mut reader, 1.1), ["spin"]);
    assert_eq!(tones.whistled(), ["steady"]);
    up(SPINNING, 1100.0, -1300.0, 14, -1);
    assert_eq!(cues(&mut reader, 1.9), ["land"]);
    up(FLYING, 600.0, -2000.0, 0, -1);
    assert_eq!(cues(&mut reader, 2.4), none);
    assert_eq!(tones.whistled(), ["steady", "steady"]);
    // One the water cuts short is not whistled.
    up(SPINNING, 90.0, -2100.0, 3, -1);
    poll(&mut reader, 2.5);
    up(surf::CRASHED, 0.0, 0.0, 0, -1);
    poll(&mut reader, 2.6);
    assert_eq!(tones.whistled(), ["steady", "steady"]);
}

#[test]
fn test_the_speed_is_said_as_it_settles() {
    let (memory, mut reader, _tones) = ride();
    poll(&mut reader, 0.0);
    for (tick, speed) in [1128.0, 1200.0, 1312.0].into_iter().enumerate() {
        put(
            &memory,
            Player {
                speed,
                ..Player::default()
            },
        );
        assert_eq!(poll(&mut reader, 0.1 * tick as f64), []);
    }
    assert_eq!(poll(&mut reader, 0.4), one("speed 21", Category::Screen));
    assert_eq!(poll(&mut reader, 0.6), []);
}

#[test]
fn test_the_wave_and_what_is_in_the_way_are_said() {
    let (memory, mut reader, _tones) = ride();
    put(
        &memory,
        Player {
            speed: 1500.0,
            ..Player::default()
        },
    );
    memory.write(WAVE + 0x4C, &[surf::HIGH_WAVE as u8]);
    assert_eq!(poll(&mut reader, 0.1), one("waves high", Category::Screen));
    assert_eq!(poll(&mut reader, 0.3), one("speed 33", Category::Screen));
    // A Tentacool two seconds ahead is said only once Mantine heads for it, and once.
    obstacle(&memory, 4, 1750.0, 9000.0 + 1500.0 * 1.9);
    assert_eq!(poll(&mut reader, 0.5), []);
    put(
        &memory,
        Player {
            x: 1800.0,
            water: 20.0,
            speed: 1500.0,
            ..Player::default()
        },
    );
    assert_eq!(
        poll(&mut reader, 0.75),
        one("Tentacool ahead", Category::Menu)
    );
    assert_eq!(poll(&mut reader, 0.8), []);
    // The same object, gone by and brought back further on, is another Tentacool.
    obstacle(&memory, 4, 1750.0, 8000.0);
    assert_eq!(poll(&mut reader, 1.0), []);
    obstacle(&memory, 4, 1750.0, 9000.0 + 1500.0);
    assert_eq!(poll(&mut reader, 1.25), []);
    poll(&mut reader, 1.5);
    obstacle(&memory, 4, 1750.0, 8000.0);
    poll(&mut reader, 3.7);
    obstacle(&memory, 4, 1750.0, 9000.0 + 1500.0);
    assert_eq!(
        poll(&mut reader, 4.0),
        one("Tentacool ahead", Category::Menu)
    );
}

#[test]
fn test_the_keys_say_where_mantine_is_and_what_is_ahead() {
    let (memory, mut reader, _tones) = ride_with(FINDER_OFF, &[0x11C1]);
    assert_eq!(press(&mut reader, SURF_PLACE), None);
    memory.u32(WAVE + 0x24, &[1117]);
    put(
        &memory,
        Player {
            x: 1700.0,
            water: 45.0,
            heading: -60.0,
            speed: 1600.0,
            ..Player::default()
        },
    );
    obstacle(&memory, 2, 2450.0, 9000.0 + 1600.0 * 3.0);
    assert_eq!(poll(&mut reader, 1.0), []);
    for (key, said) in [
        (SURF_PLACE, "low on the wave climbing speed 40"),
        (SURF_WAVE, "waves low"),
        (SURF_PROGRESS, "50 percent of the ride"),
        (SURF_SCORE, "score 0 best 0"),
        (
            SURF_MOVES,
            "Huntail Spiral right right right Gorebyss Spiral left left left \
             Lanturn 360 up down up",
        ),
        (SURF_NEXT, "reef 3 seconds ahead on flat water"),
        (SURF_NEXT, "reef 3 seconds ahead on flat water"),
        (SURF_PREVIOUS, "reef 3 seconds ahead on flat water"),
    ] {
        assert_eq!(press(&mut reader, key).as_deref(), Some(said), "{key}");
    }
    memory.u32(RIDE + surf::OBSTACLES + 0x34, &[0]);
    poll(&mut reader, 1.5);
    assert_eq!(
        press(&mut reader, SURF_NEXT).as_deref(),
        Some("nothing ahead")
    );
}

#[test]
fn test_with_tones_alone_only_the_results_are_said() {
    let (memory, mut reader, tones) = ride_with(FINDER_TONES, &[]);
    put(
        &memory,
        Player {
            speed: 2500.0,
            ..Player::default()
        },
    );
    assert_eq!(poll(&mut reader, 0.0), []);
    assert_eq!(tones.told(), ["beeps"]);
    memory.write(RIDE + surf::STATE, b"\x03");
    memory.u32(SCREENS + surf::RESULTS, &[VIEW]);
    memory.u32(VIEW + surf::RESULTS_STATE, &[3]);
    assert_eq!(
        poll(&mut reader, 0.1),
        one("score 0 best 0", Category::Screen)
    );
}
