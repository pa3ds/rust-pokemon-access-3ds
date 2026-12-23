//! Touching the bottom screen, through the input request of Azahar's RPC server.
//!
//! pa3ds announces and never acts, with one exception: a tap on the touch target pa3ds has just
//! named, when the player presses the key that asks for it (ADR-0009). Azahar takes a touch by the
//! touch screen's own pixels (`core.rpc.Rpc.touch`), puts it down at its next look at the buttons,
//! and holds it until told otherwise, the player's own touch winning while theirs is down. It
//! answers the request on the thread that runs the game, in the order it came among the reads, so a
//! touch is never half in what a read says.
//!
//! A tap is a press held `HOLD` seconds and a release: the game reads the touch screen once a
//! frame, so a press is a run of frames, and it is the change from released to pressed that a
//! button takes (Amethyst's touch module for Black and White does the same through BizHawk).
//! Azahar holds the last touch it was sent, so a finger is never left down: every tap ends in a
//! release, closing sends one, and so does starting, for a pa3ds ended with its finger down. A
//! tap, slide or hold asked for while a press is still down lets go for `LIFT` first: carried on,
//! it was no new touch to the game.
//!
//! A slide is a press that moves, along a path walked evenly in time and let go at its end:
//! Pokémon-Amie is stroked so, and answers it with its hand on the Pokémon (spike 200). A tap is a
//! slide that stays on one point. ADR-0009 allowed pa3ds a tap alone; the slide is an exploration
//! asked for (2026-10-08), to keep or take back.
//!
//! A drag is a press the player holds between keys (`Drag`): held on one point, slid on to the
//! next in `MOVE` seconds each time the player moves it, and let go when they let go (on the
//! target it was sliding to, if it was), or after `HELD` seconds whatever happens, so a finger is
//! never left down for good.
//!
//! Bound by:
//! - ADR-0009: a touch, on the player's keys and on targets pa3ds has just named, is the one input
//!   pa3ds ever sends the game: a tap, or a drag the player holds.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::core::rpc::Rpc;
use crate::py::{self, Error, Kind, Result, time};

pub const WIDTH: i64 = 320;
pub const HEIGHT: i64 = 240;
/// How long a tap presses: six frames, a press a button takes as one.
pub const HOLD: f64 = 0.1;
/// How long the stylus is lifted before a tap, slide or hold that comes while a press is still
/// down. Carried on, the press was one touch to the game: Pokémon-Amie's Pokémon, its back to the
/// player, turns only to separate presses, and the stroke key pressed again within a stroke's three
/// seconds kept one press down for 16 s, Ralts turning away all along (as_amie_petting_issue,
/// spike 276).
pub const LIFT: f64 = HOLD;
/// How often where the finger is is worked out while a press lasts: twice a frame.
pub const TICK: f64 = 1.0 / 120.0;
/// How long a held press takes to slide from one target to the next: a fifth of a second
/// (ADR-0009), not yet measured against a screen that takes a drop.
pub const MOVE: f64 = 0.2;
/// How long a press let go while it slides stays on its target before it lets go: two frames, so
/// the game reads it there.
pub const LAND: f64 = 2.0 / 60.0;
/// How long a held press is kept down at most, should its letting go never come.
///
/// A finger keeps its own (`State.held_for`), which a test shortens where Python's sets the
/// module's `HELD`.
pub const HELD: f64 = 30.0;
/// How fast a rub goes back and forth, in the screen's pixels a second: Pokémon-Amie counts a
/// stroke only while the hand has moved at least 4 pixels since its script's last tick, and a swipe
/// of 30 a tick is something else (spike 287). 300 is 10 a tick at 30 ticks a second, 5 at 60.
pub const RUB_SPEED: f64 = 300.0;

/// Where the finger's thread logs: the thread is the finger's own, so the log is shared with it.
pub type SharedLog = Arc<dyn Fn(&str) + Send + Sync>;

/// Where a press walking `path` evenly from `start` to `until` is at `now`, or None once it
/// has let go (or before any press).
pub fn along(path: &[(i64, i64)], start: f64, until: f64, now: f64) -> Option<(i64, i64)> {
    if path.is_empty() || now >= until {
        return None;
    }
    if path.len() == 1 {
        return Some(path[0]);
    }
    let last = (path.len() - 1) as f64;
    // Python's `max(0.0, x)` keeps 0.0 unless x is strictly greater.
    let share = (now - start) / (until - start);
    let at = if share > 0.0 { share } else { 0.0 } * last;
    let i = (py::int(at).expect("a finite share") as usize).min(path.len() - 2);
    let ((x0, y0), (x1, y1)) = (path[i], path[i + 1]);
    let share = at - i as f64;
    let x = py::round(x0 as f64 + (x1 - x0) as f64 * share).expect("finite");
    let y = py::round(y0 as f64 + (y1 - y0) as f64 * share).expect("finite");
    Some((x, y))
}

/// Where a rub between two ends is once it has gone `travelled` pixels: from the first to the
/// second and back, over and over.
pub fn rubbed(ends: ((i64, i64), (i64, i64)), travelled: f64) -> (i64, i64) {
    let ((x0, y0), (x1, y1)) = ends;
    // `math.dist`, which is `hypot` of the differences.
    let length = py::hypot((x1 - x0) as f64, (y1 - y0) as f64);
    if length == 0.0 {
        return (x0, y0);
    }
    let along = py::modulo_f(travelled, 2.0 * length);
    let share = if along <= length {
        along
    } else {
        2.0 * length - along
    } / length;
    (
        py::round(x0 as f64 + (x1 - x0) as f64 * share).expect("finite"),
        py::round(y0 as f64 + (y1 - y0) as f64 * share).expect("finite"),
    )
}

/// The emulated touch screen, which touch mode presses on the player's keys (`Finger`): a
/// tap, a slide along a path, and a press the player holds between keys.
///
/// A test's stand-in that never rubs has no `rub`, `rub_on` or `rubbing`, as Python duck-types
/// it: here it rubs nothing, and no rub lasts.
pub trait TouchScreen {
    /// Press at (x, y) and let go.
    fn tap(&self, x: i64, y: i64);

    /// Press at the path's first point, move along it over `seconds`, and let go.
    fn slide(&self, path: &[(i64, i64)], seconds: f64);

    /// Press at (x, y) and keep it down, still for `rest` seconds before it is moved. Python's
    /// `rest` defaults to 0.
    fn hold(&self, x: i64, y: i64, rest: f64);

    /// Slide a held press on to (x, y), still down.
    fn r#move(&self, x: i64, y: i64);

    /// Let a held press go where it is.
    fn release(&self);

    /// Press and rub back and forth between two points, for `seconds`, or until `release`
    /// where None, going down `delay` seconds from now and staying still for `rest` first. A rub
    /// asked for while one lasts carries it on between the new ends, for as long as the new one
    /// asks, never lifted. Python's `delay` and `rest` default to 0.
    fn rub(&self, _ends: ((i64, i64), (i64, i64)), _seconds: Option<f64>, _delay: f64, _rest: f64) {
    }

    /// Carry a rub that lasts on between new ends, for the time it has left, or where the
    /// player's key took a drag there (`keyed`) for as long as a new one, never lifted; nothing
    /// where none lasts. Whether it went on between new ends. Python's `keyed` defaults to False.
    fn rub_on(&self, _ends: ((i64, i64), (i64, i64)), _keyed: bool) -> bool {
        false
    }

    /// Whether a rub lasts, which only the screen knows: its time, a tap, a slide or a
    /// release ends it.
    fn rubbing(&self) -> bool {
        false
    }
}

/// A point kept to the touch screen's pixels.
fn on_screen(x: i64, y: i64) -> (i64, i64) {
    (x.clamp(0, WIDTH - 1), y.clamp(0, HEIGHT - 1))
}

/// What `_lock` guards.
struct State {
    /// Where the finger is, or None lifted.
    touch: Option<(i64, i64)>,
    path: Vec<(i64, i64)>,
    start: f64,
    until: f64,
    /// When a press held between keys is let go whatever happens, or 0 with none held.
    held: f64,
    /// When a press has been still as long as was asked (`hold`, `rub`).
    rested: f64,
    /// Whether the held press was let go while it slid, and lets go at `held` for that.
    letting_go: bool,
    /// When the last press let go: Python's starts at 0, long past on the machine's own clock,
    /// where `time::monotonic` counts from pa3ds's start and the first press would wait `LIFT`.
    up: f64,
    /// The ends a press rubs between, while one does (`rub`).
    rub: Option<((i64, i64), (i64, i64))>,
    closing: bool,
    /// `HELD`, as this finger keeps it.
    held_for: f64,
}

impl State {
    /// When a press asked for now goes down: `LIFT` after the last one let go, lifting one
    /// still down now, so the game takes it for a new touch. Called holding the lock.
    fn new_press(&mut self) -> f64 {
        let now = time::monotonic();
        if self.touch.is_some() {
            (self.touch, self.up) = (None, now);
        }
        // Python's `max(now, up + LIFT)`: the first unless the second is strictly greater.
        if self.up + LIFT > now {
            self.up + LIFT
        } else {
            now
        }
    }

    /// Whether a rub lasts, under the lock.
    fn lasts(&self) -> bool {
        self.rub.is_some() && !self.path.is_empty() && time::monotonic() < self.until
    }
}

/// What the finger's thread and its caller's share.
struct Inner {
    log: SharedLog,
    rpc: Arc<dyn Rpc>,
    /// Held over the state, and told of each press asked for, as the thread waits with none:
    /// `asked` is the other half of Python's one `Condition`.
    state: Mutex<State>,
    asked: Condvar,
}

/// pa3ds's finger on the touch screen, put down, moved and lifted on a thread of its own and
/// over a connection of its own (`rpc`, closed with it): a touch never waits for the replies to a
/// poll's reads, nor a poll for a touch's.
pub struct Finger {
    inner: Arc<Inner>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Finger {
    pub fn new(log: SharedLog, rpc: Arc<dyn Rpc>) -> Result<Self> {
        let inner = Arc::new(Inner {
            log,
            rpc,
            state: Mutex::new(State {
                touch: None,
                path: Vec::new(),
                start: 0.0,
                until: 0.0,
                held: 0.0,
                rested: 0.0,
                letting_go: false,
                up: -LIFT,
                rub: None,
                closing: false,
                held_for: HELD,
            }),
            asked: Condvar::new(),
        });
        let running = inner.clone();
        let thread = std::thread::Builder::new()
            .name("pa3ds touch".to_string())
            .spawn(move || running.run())
            .map_err(|_| Error::new(Kind::RuntimeError, "can't start new thread"))?;
        Ok(Finger {
            inner,
            thread: Mutex::new(Some(thread)),
        })
    }

    /// `touch.HELD = seconds` for this finger, as a test shortens it.
    #[cfg(test)]
    pub(crate) fn set_held(&self, seconds: f64) {
        self.inner.locked().held_for = seconds;
    }

    /// `finger._rub` and `finger._until`, as a test reads them.
    #[cfg(test)]
    pub(crate) fn rub_until(&self) -> (Option<((i64, i64), (i64, i64))>, f64) {
        let state = self.inner.locked();
        (state.rub, state.until)
    }

    /// Lift the finger and end.
    pub fn close(&self) {
        {
            let mut state = self.inner.locked();
            state.closing = true;
            self.inner.asked.notify_one();
        }
        let taken = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(thread) = taken {
            // `thread.join(timeout=1)`: a thread that has not stopped in a second is left behind.
            let waited = Instant::now();
            while !thread.is_finished() && waited.elapsed() < Duration::from_secs(1) {
                std::thread::sleep(Duration::from_millis(1));
            }
            if thread.is_finished() {
                let _ = thread.join();
            }
        }
        // `rpc.close()` is the connection dropping with the finger.
    }
}

impl TouchScreen for Finger {
    /// Press the touch screen at (x, y), its pixels from the top left, and let go.
    fn tap(&self, x: i64, y: i64) {
        self.slide(&[(x, y)], HOLD);
    }

    /// Press the touch screen at the path's first point, move along it evenly over `seconds`,
    /// and let go at its last.
    fn slide(&self, path: &[(i64, i64)], seconds: f64) {
        let points: Vec<(i64, i64)> = path.iter().map(|&(x, y)| on_screen(x, y)).collect();
        if points.is_empty() {
            return;
        }
        let mut state = self.inner.locked();
        (state.path, state.start) = (points, state.new_press());
        state.until = state.start + seconds;
        (state.held, state.rub) = (0.0, None);
        self.inner.asked.notify_one();
    }

    /// Press the touch screen at (x, y) and keep it down, until `release` or `HELD` seconds,
    /// still for `rest` seconds at least before a `move` takes it on.
    fn hold(&self, x: i64, y: i64, rest: f64) {
        let point = on_screen(x, y);
        let mut state = self.inner.locked();
        (state.path, state.start) = (vec![point], state.new_press());
        (state.until, state.rested) = (state.start, state.start + rest);
        (state.held, state.rub, state.letting_go) = (state.start + state.held_for, None, false);
        self.inner.asked.notify_one();
    }

    /// Press and rub back and forth between two points at `RUB_SPEED`, for `seconds`, or
    /// until `release` where None (and `HELD` at most), going down `delay` seconds from now and
    /// staying still at the first point for `rest`, wherever it is carried on to meanwhile.
    /// Asked for while a rub lasts, it carries that one on between the new ends for as long as
    /// this one asks, never lifting: Pokémon-Amie starts counting a pet afresh at every press
    /// (spike 287).
    fn rub(&self, ends: ((i64, i64), (i64, i64)), seconds: Option<f64>, delay: f64, rest: f64) {
        let (a, b) = (on_screen(ends.0.0, ends.0.1), on_screen(ends.1.0, ends.1.1));
        let now = time::monotonic();
        let mut state = self.inner.locked();
        if state.rub.is_none() || state.path.is_empty() {
            // Python's `max(new_press, now + delay)`: the first unless the second is greater.
            let pressed = state.new_press();
            state.start = if now + delay > pressed {
                now + delay
            } else {
                pressed
            };
            (state.path, state.rested) = (vec![a], state.start + rest);
        }
        state.rub = Some((a, b));
        state.until = match seconds {
            None => state.start + state.held_for,
            // Python's `max(now, start)`: the first unless the second is greater.
            Some(seconds) => (if state.start > now { state.start } else { now }) + seconds,
        };
        state.held = 0.0;
        self.inner.asked.notify_one();
    }

    /// Carry a rub that lasts on between new ends, for the time it has left, never lifting:
    /// Amie's stylus moved by an arrow in a tap's second, or as its part moves. A drag the
    /// player's key takes on (`keyed`) has `HELD` anew: a tool of Pokémon Refresh's held from
    /// clump to clump was let go unsaid after 30 s, and went on naming clumps. Where none
    /// lasts, ended by its time, a tap, a slide or a release, nothing: only the player's tap or
    /// drag starts a press (ADR-0009), and an arrow after a beckon, or after Shift let go, had
    /// pressed again. Whether it went on between new ends.
    fn rub_on(&self, ends: ((i64, i64), (i64, i64)), keyed: bool) -> bool {
        let new = (on_screen(ends.0.0, ends.0.1), on_screen(ends.1.0, ends.1.1));
        let mut state = self.inner.locked();
        if !state.lasts() {
            return false;
        }
        if keyed {
            state.until = time::monotonic() + state.held_for;
        }
        state.rub.replace(new) != Some(new)
    }

    /// Whether a rub lasts: touch mode carries one on as its target moves only while it
    /// does, and keeps no clock of its own, as its own had outlived a rub this ended.
    fn rubbing(&self) -> bool {
        self.inner.locked().lasts()
    }

    /// Slide a held press from where it is on to (x, y) over `MOVE` seconds, still down.
    fn r#move(&self, x: i64, y: i64) {
        let mut state = self.inner.locked();
        if state.held == 0.0 || state.path.is_empty() {
            return;
        }
        let here = state.touch.unwrap_or(state.path[state.path.len() - 1]);
        // Python's `max(start, now)`: the first unless the second is strictly greater.
        let now = time::monotonic();
        state.start = if now > state.start { now } else { state.start };
        // `math.ceil`.
        let still = (((state.rested - state.start) / MOVE).ceil() as i64).max(0);
        state.path = vec![here; still as usize + 1];
        state.path.push(on_screen(x, y));
        state.until = state.start + MOVE * (still + 1) as f64;
    }

    /// Let a held press go where it is, or, while it slides on to a target, once it gets
    /// there: let go part way, a Charged Shot flew to between two goals and missed
    /// (as_super_training_more_l1_regimens).
    fn release(&self) {
        let mut state = self.inner.locked();
        if state.held != 0.0 && state.path.len() > 1 && time::monotonic() < state.until {
            (state.held, state.letting_go) = (state.until + LAND, true);
            return;
        }
        if state.touch.is_some() {
            state.up = time::monotonic();
        }
        (state.touch, state.path, state.held, state.rub) = (None, Vec::new(), 0.0, None);
    }
}

impl Inner {
    fn locked(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self) {
        // What Azahar was last told, or None (Python's False) where it did not answer, and is told
        // again. The finger is lifted before anything is asked of it: Python's thread has done
        // its first pass by the time `start` returns, and Rust's may not have begun.
        let Ok(mut sent) = self.tell(None) else {
            return;
        };
        time::sleep(TICK);
        let mut closing = false;
        while !closing {
            let touch = {
                let mut state = self.locked();
                while !state.closing
                    && state.path.is_empty()
                    && sent == Some(None)
                    && state.touch.is_none()
                {
                    state = self
                        .asked
                        .wait(state)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                closing = state.closing;
                if closing {
                    None
                } else {
                    self.step(&mut state, time::monotonic())
                }
            };
            if sent != Some(touch) {
                // Anything else raised ends the thread, as the exception ended Python's.
                let Ok(told) = self.tell(touch) else {
                    return;
                };
                sent = told;
            }
            if !closing {
                time::sleep(TICK);
            }
        }
    }

    /// Tell Azahar where the finger is: what it was told, or None where it did not answer.
    fn tell(&self, touch: Option<(i64, i64)>) -> Result<Option<Option<(i64, i64)>>> {
        match self.rpc.touch(touch) {
            Ok(()) => Ok(Some(touch)),
            Err(error) if error.is(Kind::RpcError) || error.is(Kind::OsError) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Where the finger is now. Called holding the lock.
    fn step(&self, state: &mut State, now: f64) -> Option<(i64, i64)> {
        let touch = if now < state.start {
            None // lifted before the next press (`LIFT`)
        } else if let Some(ends) = state.rub {
            let touch = if now >= state.until {
                None
            } else if now < state.rested {
                Some(state.path[0])
            } else {
                Some(rubbed(ends, (now - state.start) * RUB_SPEED))
            };
            if touch.is_none() {
                (state.rub, state.path) = (None, Vec::new());
            }
            touch
        } else {
            let mut touch = along(&state.path, state.start, state.until, now);
            if touch.is_none() && !state.path.is_empty() && now < state.held {
                touch = state.path.last().copied();
            } else if touch.is_none() && state.held != 0.0 && !state.letting_go {
                (self.log)(&format!(
                    "touch: a press held {} s let go",
                    py::fixed(state.held_for, 0)
                ));
            }
            if touch.is_none() {
                (state.path, state.held, state.letting_go) = (Vec::new(), 0.0, false);
            }
            touch
        };
        if touch.is_none() && state.touch.is_some() {
            state.up = now;
        }
        state.touch = touch;
        touch
    }
}
