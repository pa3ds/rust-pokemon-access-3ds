//! The touches pa3ds sends, as Azahar's RPC server takes them (`pa3ds.core.touch`).

use std::cell::Cell;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use indexmap::IndexMap;

use super::fake_emulator::{FakeEmulator, Input};
use crate::core::rpc::{Process, Rpc, TOUCHED, UdpRpc};
use crate::core::touch::{Finger, TouchScreen};
use crate::core::{tones, touch};
use crate::py::{Error, Kind, Result, time};

fn s16_at(data: &[u8], at: usize) -> i64 {
    i64::from(i16::from_le_bytes(data[at..at + 2].try_into().unwrap()))
}

/// Where the finger was put, None for lifted.
type At = Option<(i64, i64)>;

/// The touch screen a finger is on: what the emulator was told, taken as it is asked for.
struct Screen {
    emulator: FakeEmulator,
    taken: Cell<usize>,
}

impl Screen {
    /// Where the finger has been put since last asked, None for lifted, after a while.
    fn after(&self, seconds: f64) -> Vec<At> {
        time::sleep(seconds);
        let new: Vec<Input> = self.emulator.inputs().split_off(self.taken.get());
        self.taken.set(self.taken.get() + new.len());
        assert!(
            new.iter().all(|&(buttons, flags, _x, _y, across, up)| {
                buttons == 0 && [0, TOUCHED].contains(&flags) && (across, up) == (0, 0)
            }),
            "nothing but a touch is ever sent"
        );
        new.iter()
            .map(|&(_buttons, flags, x, y, _across, _up)| {
                (flags != 0).then_some((i64::from(x), i64::from(y)))
            })
            .collect()
    }
}

/// `with finger() as (made, screen)`: what it checks as the test starts, and `ended` as it ends.
fn finger() -> (Finger, Screen) {
    let emulator = FakeEmulator::new(Default::default());
    let rpc = Arc::new(UdpRpc::connect(emulator.port()).unwrap());
    finger_over(emulator, rpc)
}

fn finger_over(emulator: FakeEmulator, rpc: Arc<dyn Rpc>) -> (Finger, Screen) {
    let made = Finger::new(Arc::new(|_line: &str| {}), rpc).unwrap();
    let screen = Screen {
        emulator,
        taken: Cell::new(0),
    };
    // Lifted as it starts, for a pa3ds that ended with its finger down.
    assert_eq!(screen.after(0.1), [None]);
    (made, screen)
}

fn ended(made: &Finger, screen: &Screen) {
    made.close();
    let left = screen.after(0.05);
    assert!(left.is_empty() || left == [None], "{left:?}");
}

/// `ended`, for a test that asks no more of the touches sent than that the last lifts: no GIL
/// keeps the finger's thread from pressing within the moment a rub was on.
fn lifted(made: &Finger, screen: &Screen) {
    made.close();
    let left = screen.after(0.05);
    assert!(matches!(left.last(), None | Some(None)), "{left:?}");
}

#[test]
fn test_a_tap_presses_and_lets_go_and_says_no_more() {
    let (made, screen) = finger();
    made.tap(400, 10);
    assert_eq!(screen.after(touch::HOLD + 0.1), [Some((319, 10)), None]);
    assert_eq!(screen.after(0.1), []);
    ended(&made, &screen);
}

#[test]
fn test_closing_lifts_a_finger_held_down() {
    let emulator = FakeEmulator::new(Default::default());
    let rpc = Arc::new(UdpRpc::connect(emulator.port()).unwrap());
    let made = Finger::new(Arc::new(|_line: &str| {}), rpc).unwrap();
    made.hold(95, 23, 0.0);
    time::sleep(0.1);
    made.close();
    let flags: Vec<u32> = emulator.inputs().iter().map(|input| input.1).collect();
    assert_eq!(flags, [0, TOUCHED, 0]);
}

/// The emulator, the first two lifts sent it once `losing` lost on the way: Python's `drop`, put
/// in place of `Rpc.touch`.
struct Losing {
    rpc: UdpRpc,
    losing: AtomicBool,
    lost: AtomicI64,
}

impl Rpc for Losing {
    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        self.rpc.read(address, size)
    }

    fn read_each(&self, reads: &[(i64, i64)]) -> Result<IndexMap<i64, Vec<u8>>> {
        self.rpc.read_each(reads)
    }

    fn touch(&self, at: At) -> Result<()> {
        if self.losing.load(Ordering::SeqCst)
            && at.is_none()
            && self.lost.load(Ordering::SeqCst) < 2
        {
            self.lost.fetch_add(1, Ordering::SeqCst);
            return Err(Error::new(Kind::RpcError, "no reply"));
        }
        self.rpc.touch(at)
    }

    fn reply_seconds(&self) -> f64 {
        self.rpc.reply_seconds()
    }

    fn unsure(&self) -> bool {
        self.rpc.unsure()
    }

    fn confirm(&self) -> Result<bool> {
        self.rpc.confirm()
    }

    fn attach(&self) -> Result<Process> {
        self.rpc.attach()
    }
}

/// A datagram lost on the way would leave the finger down.
#[test]
fn test_a_touch_azahar_did_not_answer_is_sent_again() {
    let emulator = FakeEmulator::new(Default::default());
    let rpc = Arc::new(Losing {
        rpc: UdpRpc::connect(emulator.port()).unwrap(),
        losing: AtomicBool::new(false),
        lost: AtomicI64::new(0),
    });
    let (made, screen) = finger_over(emulator, rpc.clone());
    made.hold(10, 10, 0.0);
    assert_eq!(screen.after(0.1), [Some((10, 10))]);
    rpc.losing.store(true, Ordering::SeqCst);
    made.release();
    assert_eq!(screen.after(0.2), [None]);
    assert_eq!(rpc.lost.load(Ordering::SeqCst), 2);
    ended(&made, &screen);
}

/// A drag: Poké Puffs are dragged to the Pokémon (ADR-0009). Held, a press stays down until it
/// is let go; moved, it slides on to its new point still down; and one never let go is let go
/// after `HELD` seconds.
#[test]
fn test_a_held_press_stays_down_moves_and_lets_go_when_released_or_held_too_long() {
    let (made, screen) = finger();
    made.hold(95, 23, 0.0);
    assert_eq!(screen.after(0.3), [Some((95, 23))]);
    made.r#move(160, 120);
    let moving = screen.after(touch::MOVE + 0.2);
    assert!(!moving.contains(&None) && *moving.last().unwrap() == Some((160, 120)));
    let across: Vec<i64> = moving.iter().flatten().map(|at| at.0).collect();
    let distinct: HashSet<i64> = across.iter().copied().collect();
    assert!(across.is_sorted() && across[0] < 120 && distinct.len() > 3);
    made.release();
    assert_eq!(screen.after(0.1), [None]);
    made.r#move(50, 50);
    assert_eq!(screen.after(0.1), []);
    made.set_held(0.2);
    made.hold(10, 10, 0.0);
    assert_eq!(screen.after(0.5), [Some((10, 10)), None]);
    ended(&made, &screen);
}

/// A Poké Bean in Pokémon Refresh comes out of its bar only once pressed for four ticks, and a
/// drag pressed only as it set off carried nothing (spike 363). Rested already, it goes at once.
#[test]
fn test_a_held_press_asked_to_rest_is_still_that_long_before_it_slides() {
    let (made, screen) = finger();
    made.hold(95, 23, 0.2);
    made.r#move(160, 120);
    assert_eq!(screen.after(0.15), [Some((95, 23))]);
    let moving = screen.after(touch::MOVE + 0.3);
    assert!(!moving.contains(&None) && *moving.last().unwrap() == Some((160, 120)));
    made.release();
    screen.after(0.1);
    made.hold(95, 23, 0.1);
    assert_eq!(screen.after(0.3), [Some((95, 23))]);
    made.r#move(160, 120);
    assert!(!screen.after(0.1).is_empty());
    lifted(&made, &screen);
}

/// Let go part way to a goal, a Charged Shot flew to between two goals and missed
/// (as_super_training_more_l1_regimens).
#[test]
fn test_a_held_press_let_go_while_it_slides_lets_go_where_it_was_sliding_to() {
    let (made, screen) = finger();
    made.hold(95, 23, 0.0);
    assert_eq!(screen.after(0.1), [Some((95, 23))]);
    made.r#move(160, 120);
    made.release();
    let touched = screen.after(touch::MOVE + 0.2);
    assert!(touched.ends_with(&[Some((160, 120)), None]), "{touched:?}");
    assert!(!touched[..touched.len() - 1].contains(&None));
    ended(&made, &screen);
}

/// Pokémon-Amie's Pokémon turns round only to separate presses, and the stroke key pressed
/// again mid-stroke had carried one press on for 16 s (spike 276): a new slide lets go for
/// `LIFT` before it presses.
#[test]
fn test_a_press_asked_for_while_one_is_down_lifts_first() {
    let (made, screen) = finger();
    made.slide(&[(100, 100), (200, 100)], 1.0);
    time::sleep(0.2);
    made.slide(&[(50, 50)], 0.5);
    let touched = screen.after(touch::LIFT / 2.0);
    assert!(touched.last().unwrap().is_none());
    assert_eq!(touched.iter().filter(|at| at.is_none()).count(), 1);
    assert_eq!(screen.after(touch::LIFT), [Some((50, 50))]);
    ended(&made, &screen);
}

fn tone(across: f64, down: f64) -> Vec<u8> {
    let mut voice = tones::Voice::new();
    voice.play(across, down, tones::sine);
    voice
        .render(
            crate::py::round(tones::RATE as f64 * tones::LENGTH).unwrap(),
            1.0,
        )
        .unwrap()
}

/// `[pa3ds.audio] tones` above 1 is louder; far above, the wave stops at
/// full scale instead of wrapping into noise.
#[test]
fn test_a_tone_is_as_loud_as_asked_and_never_wraps_round() {
    fn peak(gain: f64) -> i64 {
        let mut voice = tones::Voice::new();
        voice.play(0.5, 0.5, tones::sine);
        let data = voice
            .render(
                crate::py::round(tones::RATE as f64 * tones::LENGTH).unwrap(),
                gain,
            )
            .unwrap();
        (0..data.len())
            .step_by(2)
            .map(|at| s16_at(&data, at).abs())
            .max()
            .unwrap()
    }

    let ratio = peak(1.5) as f64 / peak(1.0) as f64;
    assert!(1.4 < ratio && ratio < 1.6, "{ratio}");
    assert_eq!(peak(0.0), 0);
    // full scale, panned to the middle
    assert_eq!(
        peak(20.0),
        crate::py::round(32767.0 * (std::f64::consts::PI / 4.0).cos()).unwrap()
    );
}

/// The left channel of rendered 16-bit stereo frames.
fn lefts(data: &[u8]) -> Vec<i64> {
    (0..data.len())
        .step_by(4)
        .map(|at| s16_at(data, at))
        .collect()
}

fn crossings(part: &[i64]) -> i64 {
    part.windows(2)
        .filter(|pair| pair[0] < 0 && 0 <= pair[1])
        .count() as i64
}

/// A stroke over Pokémon-Amie's Pokémon is a press moving along a path (spike 200).
#[test]
fn test_a_slide_walks_its_path_evenly_and_lets_go_at_its_end() {
    let path = [(110, 110), (210, 110), (210, 130)];
    assert_eq!(touch::along(&path, 10.0, 12.0, 10.0), Some((110, 110)));
    assert_eq!(touch::along(&path, 10.0, 12.0, 10.5), Some((160, 110)));
    assert_eq!(touch::along(&path, 10.0, 12.0, 11.5), Some((210, 120)));
    assert_eq!(touch::along(&path, 10.0, 12.0, 12.0), None);
    assert_eq!(touch::along(&[(5, 6)], 0.0, 1.0, 0.5), Some((5, 6)));
}

#[test]
fn test_a_rub_goes_back_and_forth_between_its_ends() {
    let ends = ((100, 50), (120, 50));
    assert_eq!(
        [0.0, 10.0, 20.0, 30.0, 40.0, 45.0]
            .iter()
            .map(|&travelled| touch::rubbed(ends, travelled))
            .collect::<Vec<_>>(),
        [
            (100, 50),
            (110, 50),
            (120, 50),
            (110, 50),
            (100, 50),
            (105, 50)
        ]
    );
    assert_eq!(touch::rubbed(((7, 7), (7, 7)), 99.0), (7, 7));
}

/// Pokémon-Amie counts a pet afresh at every press (spike 287): a tap's rub lasts its second,
/// another before it ends carries it on between the new ends, still down, and a rub held until
/// let go is let go by `release`.
#[test]
fn test_a_rub_asked_for_while_one_lasts_carries_it_on_never_lifting() {
    let (made, screen) = finger();
    made.rub(((100, 50), (130, 50)), Some(0.3), 0.0, 0.0);
    let first = screen.after(0.2);
    made.rub(((200, 80), (230, 80)), Some(0.3), 0.0, 0.0);
    let second = screen.after(0.5);
    let both: Vec<At> = first.iter().chain(&second).copied().collect();
    assert!(!both[..both.len() - 1].contains(&None) && second.last().unwrap().is_none());
    // `itertools.groupby`: each run of one row.
    let mut rows: Vec<i64> = both.iter().flatten().map(|at| at.1).collect();
    rows.dedup();
    assert_eq!(rows, [50, 80]);
    let across: HashSet<i64> = first.iter().flatten().map(|at| at.0).collect();
    assert!(across.len() > 3);
    made.rub(((10, 10), (40, 10)), None, 0.15, 0.0);
    assert_eq!(screen.after(0.05), []); // not yet down
    assert!(!screen.after(0.3).contains(&None));
    made.release();
    assert!(screen.after(0.1).last().unwrap().is_none());
    ended(&made, &screen);
}

/// `pa3ds.core.tones`: a tone at the top left is in the left ear alone and higher than one at
/// the bottom right, in the right ear alone.
#[test]
fn test_a_tone_is_higher_up_the_screen_and_louder_on_its_side() {
    fn ears(data: &[u8]) -> (i64, i64) {
        let pairs: Vec<(i64, i64)> = (0..data.len())
            .step_by(4)
            .map(|at| (s16_at(data, at), s16_at(data, at + 2)))
            .collect();
        (
            pairs.iter().map(|(left, _)| left.abs()).max().unwrap(),
            pairs.iter().map(|(_, right)| right.abs()).max().unwrap(),
        )
    }

    let (top_left, bottom_right) = (tone(0.0, 0.0), tone(1.0, 1.0));
    assert!(ears(&top_left).1 == 0 && 0 < ears(&top_left).0);
    assert!(ears(&bottom_right).0 == 0 && 0 < ears(&bottom_right).1);
    let (centre_top, centre_bottom) = (tone(0.5, 0.0), tone(0.5, 1.0));
    // two octaves
    assert!((crossings(&lefts(&centre_top)) - 4 * crossings(&lefts(&centre_bottom))).abs() <= 2);
}

/// A slide from the top down drops two octaves across it: four times the cycles in its first
/// tenth as in its last.
#[test]
fn test_a_glide_slides_from_its_start_to_its_end() {
    let mut voice = tones::Voice::new();
    voice.glide((0.5, 0.0), (0.5, 1.0), tones::sine);
    let data = voice
        .render(
            crate::py::round(tones::RATE as f64 * tones::GLIDE).unwrap(),
            1.0,
        )
        .unwrap();
    let lefts = lefts(&data);
    let tenth = lefts.len() / 10;
    let (first, last) = (
        crossings(&lefts[..tenth]),
        crossings(&lefts[lefts.len() - tenth..]),
    );
    assert!(3 * last <= first && first <= 5 * last);
}

/// The map's cursor glides on while the circle pad is held, and a slide comes every screen poll,
/// a little over a fifth of a second (spike 175): the tone never drops out between them, and
/// fades once the slides stop.
#[test]
fn test_slides_a_poll_apart_sound_without_a_break() {
    let mut voice = tones::Voice::new();
    let poll = crate::py::round(tones::RATE as f64 * 0.25).unwrap();
    let mut data: Vec<u8> = Vec::new();
    for i in 0..4 {
        voice.glide(
            (0.1 * i as f64, 0.5),
            (0.1 * (i + 1) as f64, 0.5),
            tones::sine,
        );
        data.extend(voice.render(poll, 1.0).unwrap());
    }
    let lefts = lefts(&data);
    let cycle = crate::py::round(tones::RATE as f64 / tones::LOW).unwrap() as usize;
    let start = crate::py::round(tones::RATE as f64 * tones::FADE).unwrap() as usize;
    let loudest: Vec<i64> = (start..lefts.len() - cycle)
        .map(|i| lefts[i..i + cycle].iter().map(|v| v.abs()).max().unwrap())
        .collect();
    assert!(*loudest.iter().min().unwrap() as f64 > 0.8 * 32767.0 * tones::VOLUME);
    voice
        .render(
            crate::py::round(tones::RATE as f64 * (tones::HOLD + tones::FADE)).unwrap(),
            1.0,
        )
        .unwrap();
    assert!(!voice.sounding());
}

/// A tap on Pokémon-Amie's stylus rubs a second, and an arrow moving the stylus in that second
/// carries the rub on; but a rub something else ended stays ended. Tapping "beckon" in the
/// second, or pressing Shift and letting it go as to quiet a screen reader, ended it, and the
/// next arrow pressed the screen again with no tap (ADR-0009: a touch only on the player's tap
/// or drag; a review of feat/amie-greys, 2026-11-08).
#[test]
fn test_an_arrow_never_starts_again_a_rub_something_else_ended() {
    use std::cell::RefCell;
    use std::rc::Rc;

    use crate::games::common::touch::{DRAG, ITEM_PREVIOUS, ModeOptions, TAP, Target, TouchMode};

    fn stylus(x: i64) -> Target {
        Target {
            rub: Some(((x - 10, 100), (x + 10, 100))),
            ..Target::new(2, "stylus, head", x, 100, 0.0, 240.0)
        }
    }

    let beckon = Target {
        path: vec![(160, 130)],
        seconds: 0.4,
        ..Target::new(1, "beckon", 160, 120, 0.0, 240.0)
    };
    for ended_by in ["beckon", "shift"] {
        let (made, screen) = finger();
        let made = Rc::new(made);
        let found = Rc::new(RefCell::new(vec![beckon.clone(), stylus(160)]));
        let given = found.clone();
        let mut mode = TouchMode::new(
            Rc::new(move || Ok(given.borrow().clone())),
            Rc::new(|_line: &str| {}),
            ModeOptions {
                screen: Some(made.clone()),
                ..ModeOptions::default()
            },
        );
        mode.choose(2).unwrap();
        assert_eq!(mode.press(TAP).unwrap(), "");
        if ended_by == "beckon" {
            mode.press(ITEM_PREVIOUS).unwrap();
            mode.press(TAP).unwrap();
        } else {
            mode.press(DRAG).unwrap();
            mode.drop();
        }
        assert_eq!(made.rub_until().0, None);
        found.borrow_mut()[1] = stylus(166);
        mode.choose(2).unwrap(); // an arrow, as `petting.StylusKeys` moves the stylus
        assert_eq!(made.rub_until().0, None, "{ended_by}");
        lifted(&made, &screen);
    }
}

/// Carried on, a rub keeps its press down and the time it has left (Amie counts a pet afresh
/// at every press); with none lasting, carrying one on presses nothing.
#[test]
fn test_a_rub_that_lasts_is_carried_on_between_new_ends() {
    let (made, screen) = finger();
    assert!(!made.rub_on(((10, 10), (30, 10)), false));
    assert!(!made.rubbing());
    made.rub(((10, 10), (30, 10)), Some(1.0), 0.0, 0.0);
    assert!(made.rubbing());
    let until = made.rub_until().1;
    assert!(made.rub_on(((20, 10), (40, 10)), false));
    assert!(!made.rub_on(((20, 10), (40, 10)), false)); // the same ends: nothing new
    assert_eq!(made.rub_until().0, Some(((20, 10), (40, 10))));
    assert_eq!(made.rub_until().1, until);
    made.release();
    assert!(!made.rubbing());
    lifted(&made, &screen);
}

/// A tool of Pokémon Refresh's held from clump to clump was let go unsaid after `HELD`. The
/// player's key gives the drag that long again; the Pokémon moving its clump does not.
#[test]
fn test_a_rub_carried_on_by_the_players_key_has_its_whole_time_again() {
    let (made, screen) = finger();
    made.set_held(0.4);
    made.rub(((10, 10), (30, 10)), None, 0.0, 0.0);
    screen.after(0.25);
    assert!(made.rub_on(((10, 50), (30, 50)), true));
    assert!(!screen.after(0.25).contains(&None));
    assert!(made.rub_on(((10, 90), (30, 90)), false));
    assert!(screen.after(0.3).last().unwrap().is_none());
    ended(&made, &screen);
}

/// A clump chosen within a quarter of a second of Shift took the press from the tool before it
/// had gone down, and the Pokémon was rubbed with nothing in hand.
#[test]
fn test_a_rub_asked_to_rest_stays_where_it_went_down_though_carried_on_at_once() {
    let (made, screen) = finger();
    made.rub(((80, 23), (80, 23)), None, 0.1, 0.2);
    assert!(made.rub_on(((150, 120), (170, 120)), true));
    let touched = screen.after(0.5);
    assert_eq!(touched[0], Some((80, 23)));
    let rows: HashSet<Option<i64>> = touched[1..].iter().map(|at| at.map(|at| at.1)).collect();
    assert_eq!(rows, HashSet::from([Some(120)]));
    lifted(&made, &screen);
}
