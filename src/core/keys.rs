//! Hotkeys: the keys pa3ds answers while the emulator's window is in front.
//!
//! A low-level keyboard hook (`WH_KEYBOARD_LL`) sees every key before the window it is going to,
//! and can keep it from getting there. pa3ds keeps the keys it is bound to when the foreground
//! window is the emulator's, so a key that cycles the map's interactables never reaches the game as
//! a button: one player's Azahar has I, J, K and L on the C-stick and O on the debug button, and
//! rebinding the emulator is designed but unbuilt (ADR-0022). Anywhere else in front, every key
//! passes through untouched, so nothing typed elsewhere is ever swallowed.
//!
//! The hook runs on a thread of its own with the message loop Windows requires of it; the runtime
//! takes the keys pressed at each poll (`pressed`), by name. Nothing here knows what a key means:
//! the same key means one thing in one navigation mode and another in the other, so the lookup is
//! the navigator's (`common.field.navigate`).
//!
//! A name may carry modifiers — `shift+k` — because one key is not enough for both reading a thing
//! and renaming it. Which keys pa3ds is given, and which buttons the emulator is left, is
//! `pa3ds.core.keyfile`'s; this module only turns a key press into the name that was bound.
//!
//! Bound by:
//! - ADR-0009: a drag held on Shift alone or a key bound to drag is let go as it comes up, in front
//!   of any window.
//! - ADR-0022: pa3ds's keys are taken only while the game's window is in front, and none while the
//!   screen reader's modifier is held.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

#[cfg(windows)]
use std::cell::RefCell;
#[cfg(windows)]
use std::collections::VecDeque;
#[cfg(windows)]
use std::ptr::null_mut;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
#[cfg(windows)]
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, WPARAM};
#[cfg(windows)]
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
#[cfg(windows)]
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, MSG, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
};

use crate::core::window;
#[cfg(windows)]
use crate::py::{Error, Kind, Result};

pub const WH_KEYBOARD_LL: i64 = 13;
pub const WM_KEYDOWN: i64 = 0x0100;
pub const WM_SYSKEYDOWN: i64 = 0x0104;
pub const WM_KEYUP: i64 = 0x0101;
pub const WM_SYSKEYUP: i64 = 0x0105;
pub const WM_QUIT: i64 = 0x0012;

pub const VK_SHIFT: i64 = 0x10;
/// Shift as a hook sees it: the left one and the right one, and either.
pub const SHIFTS: [i64; 3] = [VK_SHIFT, 0xA0, 0xA1];
pub const VK_CONTROL: i64 = 0x11;
/// Alt, which Windows still calls the menu key.
pub const VK_MENU: i64 = 0x12;
/// Insert and caps lock, which NVDA takes as its own modifier, and the two Windows keys: a key
/// pressed while one is held is the screen reader's or Windows's. Insert and R is NVDA's OCR, and
/// pa3ds took it for R and said the battle's side. Whether one is held is pa3ds's own hook's word
/// (`track`): NVDA swallows its modifier in its own hook, so Windows never marks it held, but pa3ds's
/// hook, installed after NVDA's, is called first and sees it go down and up. Asking Windows alone
/// kept the Windows keys only, and insert and R still reached pa3ds as R.
pub const ELSEWHERE: [i64; 4] = [0x2D, 0x14, 0x5B, 0x5C];
/// The keys of `ELSEWHERE` Windows is asked about as well, the Windows keys: not insert or caps
/// lock. Windows held insert down long after it came up, its release swallowed by a hook after its
/// press got through, and every key of pa3ds's passed through as NVDA's through restart after
/// restart of pa3ds.
pub const ASKED: [i64; 2] = [0x5B, 0x5C];
/// The bit `GetAsyncKeyState` sets while a key is held.
pub const DOWN: i64 = 0x8000;

/// The process whose window the keys are answered in front of.
pub const EMULATOR: &str = window::EMULATOR;

/// Keys named by a word, as the keys file writes them, so Enter and the arrows can be bound: the
/// arrows by Pokémon-Amie's stylus (`field.keys.STYLUS`).
pub const NAMED: [(i64, &str); 5] = [
    (0x0D, "enter"),
    (0x25, "left"),
    (0x26, "up"),
    (0x27, "right"),
    (0x28, "down"),
];

/// The OEM virtual keys by the character each carries on a US layout. Windows numbers these
/// keys by their place, not their character, so on another layout the key in the semicolon's place
/// is still `;` here.
pub const PUNCTUATION: [(i64, &str); 11] = [
    (0xBA, ";"),
    (0xBB, "="),
    (0xBC, ","),
    (0xBD, "-"),
    (0xBE, "."),
    (0xBF, "/"),
    (0xC0, "`"),
    (0xDB, "["),
    (0xDC, "\\"),
    (0xDD, "]"),
    (0xDE, "'"),
];

/// A virtual-key code as the key's name: letters, digits and US-layout punctuation as
/// themselves, letters in lower case.
pub fn key_name(virtual_key: i64) -> String {
    if (0x30..=0x39).contains(&virtual_key) || (0x41..=0x5A).contains(&virtual_key) {
        return (virtual_key as u8 as char).to_lowercase().to_string();
    }
    if let Some((_, character)) = PUNCTUATION.iter().find(|(key, _)| *key == virtual_key) {
        return character.to_string();
    }
    if let Some((_, name)) = NAMED.iter().find(|(key, _)| *key == virtual_key) {
        return name.to_string();
    }
    format!("vk{virtual_key:#x}")
}

pub const SHIFT: &str = "shift";
/// What follows a key's name as it comes up, for a key whose release is said (`Released`).
pub const UP: &str = " up";
/// What is pressed when Shift comes up after a key of pa3ds's taken with it, or after it went down
/// alone: touch mode lets go of a drag held with it (`common.touch`'s drag). Never a key bound.
///
/// `SHIFT + UP` in Python; a const cannot join two here.
pub const SHIFT_UP: &str = "shift up";
/// What is pressed when Shift goes down alone in front of the emulator, once however long it is
/// held, and passed on to the emulator all the same: touch mode drags with it on the screens that
/// drag (ADR-0009 as amended 2026-10-28). Never a key bound.
pub const SHIFT_DOWN: &str = "shift down";
pub const CTRL: &str = "ctrl";
pub const ALT: &str = "alt";
/// The order modifiers are written in, so one combination has one name. Windows' own order.
pub const ORDER: [&str; 3] = [CTRL, ALT, SHIFT];

/// A key's name with the modifiers held in front of it: `shift+k`, `ctrl+alt+shift+k`.
pub fn modified(name: &str, ctrl: bool, alt: bool, shift: bool) -> String {
    let held = |one: &str| match one {
        CTRL => ctrl,
        ALT => alt,
        _ => shift,
    };
    let front: String = ORDER
        .iter()
        .filter(|one| held(one))
        .map(|one| format!("{one}+"))
        .collect();
    format!("{front}{name}")
}

/// Keep in `held` which keys of `ELSEWHERE` the hook has seen go down and not yet come up.
///
/// A release the hook never sees, as while an NVDA dialog opened with Insert+N or the secure
/// desktop that Ctrl+Alt+Del opens has the keyboard, would leave the key held and every key of
/// pa3ds's dead. So `back`, the emulator's window in front again after another window was, forgets
/// every key held (issue 23).
pub fn track(held: &mut HashSet<i64>, virtual_key: i64, message: i64, back: bool) {
    if back {
        held.clear();
    }
    if !ELSEWHERE.contains(&virtual_key) {
        return;
    }
    if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
        held.insert(virtual_key);
    } else if message == WM_KEYUP || message == WM_SYSKEYUP {
        held.remove(&virtual_key);
    }
}

/// The keys whose release is said, `d up`, and whose repeats are not: a key the player binds to
/// touch mode's drag, which lets go as it comes up, and which Windows repeats while it is held,
/// presses that would pick up and let go over and over with `drag` "toggle".
///
/// A release the hook never sees leaves the key held, and its next press is taken for a repeat.
pub struct Released {
    names: HashSet<String>,
    /// The name each key held down was taken as, by its virtual key.
    down: HashMap<i64, String>,
}

impl Released {
    pub fn new<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> Self {
        Released {
            names: names
                .into_iter()
                .map(|name| name.as_ref().to_lowercase())
                .collect(),
            down: HashMap::new(),
        }
    }

    /// Whether a press taken as `name` is new, rather than Windows repeating one held.
    pub fn down(&mut self, virtual_key: i64, name: &str) -> bool {
        if !self.names.contains(name) {
            return true;
        }
        if self.down.contains_key(&virtual_key) {
            return false;
        }
        self.down.insert(virtual_key, name.to_string());
        true
    }

    /// What is pressed as a key comes up: its name and `UP`, or "" for a key not said.
    pub fn up(&mut self, virtual_key: i64) -> String {
        match self.down.remove(&virtual_key) {
            None => String::new(),
            Some(name) => name + UP,
        }
    }
}

/// The name to answer for a press, or "" for one that is nobody's.
///
/// Shift falls back: with only `k` bound, shift and k together still read the item, because a
/// player holding shift from the last thing they typed should not find the key dead; and with
/// `ctrl+up` bound, ctrl, shift and up jump Amie's stylus while Shift holds its press (the
/// jump was dead until Shift was let go). **Ctrl and alt never fall back**, since
/// ctrl and a letter belongs to whatever is in front — ctrl+c must reach the emulator even when
/// `c` is pa3ds's. **Nothing is pa3ds's with a key of `ELSEWHERE` held**, the screen reader's
/// modifier or Windows's.
pub fn bound<S: AsRef<str>>(
    name: &str,
    keys: impl IntoIterator<Item = S> + Clone,
    elsewhere: bool,
) -> String {
    if elsewhere {
        return String::new();
    }
    let has = |wanted: &str| keys.clone().into_iter().any(|key| key.as_ref() == wanted);
    if has(name) {
        return name.to_string();
    }
    let bare = name.replace(&format!("{SHIFT}+"), "");
    if has(&bare) { bare } else { String::new() }
}

/// A screen's own action for a press, Shift falling back as `bound` has it, or None.
pub fn shifted(table: &IndexMap<String, String>, name: &str) -> Option<String> {
    let name = name.to_lowercase();
    table
        .get(&name)
        .or_else(|| table.get(&name.replace(&format!("{SHIFT}+"), "")))
        .cloned()
}

/// Whether a modifier is down *now*. `GetAsyncKeyState` reads the physical keyboard, so
/// it is right inside a hook; `GetKeyState` reads the calling thread's own idea of the
/// keyboard, and the hook's thread has no window and so no input of its own to shape it.
#[cfg(windows)]
fn held(virtual_key: i64) -> bool {
    // SAFETY: GetAsyncKeyState only reads its argument.
    (unsafe { GetAsyncKeyState(virtual_key as i32) } as i64 & DOWN) != 0
}

#[cfg(windows)]
pub const EVENT_SYSTEM_FOREGROUND: i64 = 0x0003;
#[cfg(windows)]
pub const WINEVENT_OUTOFCONTEXT: i64 = 0x0000;

#[cfg(windows)]
#[repr(C)]
#[allow(non_snake_case)]
struct KeyboardHookStruct {
    vkCode: u32,
    scanCode: u32,
    flags: u32,
    time: u32,
    dwExtraInfo: *mut u32,
}

/// `threading.Event`: a flag one thread sets and another waits on, for as long as it likes.
#[cfg(windows)]
#[derive(Default)]
struct Event {
    set: Mutex<bool>,
    changed: Condvar,
}

#[cfg(windows)]
impl Event {
    fn set(&self) {
        *lock(&self.set) = true;
        self.changed.notify_all();
    }

    /// Wait up to `timeout` seconds; whether the flag is set.
    fn wait(&self, timeout: f64) -> bool {
        let set = lock(&self.set);
        let (set, _) = self
            .changed
            .wait_timeout_while(set, Duration::from_secs_f64(timeout), |set| !*set)
            .unwrap_or_else(PoisonError::into_inner);
        *set
    }
}

/// `threading.Thread`, as far as `Hotkeys` uses one: started, and joined with a timeout. A
/// `JoinHandle` cannot be joined with one, so the thread says when it is over.
#[cfg(windows)]
struct Thread {
    over: Arc<Event>,
}

#[cfg(windows)]
impl Thread {
    fn start(name: &str, target: impl FnOnce() + Send + 'static) -> Result<Thread> {
        struct Finish(Arc<Event>);
        impl Drop for Finish {
            fn drop(&mut self) {
                self.0.set();
            }
        }

        let over = Arc::new(Event::default());
        let finish = Finish(over.clone());
        std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || {
                let _finish = finish;
                target();
            })
            .map_err(|_| Error::new(Kind::RuntimeError, "can't start new thread"))?;
        Ok(Thread { over })
    }

    fn join(&self, timeout: f64) {
        self.over.wait(timeout);
    }
}

#[cfg(windows)]
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the hook thread and the thread that started it share.
#[cfg(windows)]
struct State {
    keys: HashSet<String>,
    emulator: String,
    released: Mutex<Released>,
    /// The keys of the screen running now that has its own (`keyfile`'s contexts), taken besides
    /// `keys` until the runtime says another screen runs: a key that is one of Azahar's buttons
    /// stays that button everywhere else.
    contextual: Mutex<HashSet<String>>,
    pressed: Mutex<VecDeque<String>>,
    elsewhere: Mutex<HashSet<i64>>,
    /// Whether the emulator's window was in front at the last key or change of window in front
    /// the hook saw. Keys typed into NVDA's own windows never reach the hook: NVDA runs at a
    /// higher integrity than pa3ds, and Windows calls a hook for no window above its own. So the
    /// change of window is heard too, or a modifier whose release went to an NVDA dialog stays
    /// held after it closes, until Alt+Tab.
    front: AtomicBool,
    /// Whether a key of pa3ds's has been taken with Shift since Shift last came up, or Shift went
    /// down alone in front of the emulator.
    shifted: AtomicBool,
    /// Whether Shift is down: Windows repeats its press while it is held.
    shift_down: AtomicBool,
    thread_id: AtomicU32,
    ready: Event,
    error: Mutex<String>,
}

#[cfg(windows)]
thread_local! {
    /// The `State` whose hook this thread runs. A hook procedure is a bare function that Windows
    /// calls on the thread that installed the hook, with nothing to say which `Hotkeys` it is
    /// for, where Python gave Windows a bound method.
    static HOOKED: RefCell<Option<Arc<State>>> = const { RefCell::new(None) };
}

#[cfg(windows)]
impl State {
    fn run(self: &Arc<Self>) {
        self.thread_id.store(
            // SAFETY: GetCurrentThreadId takes no arguments.
            unsafe { GetCurrentThreadId() },
            Ordering::SeqCst,
        );
        HOOKED.with(|hooked| *hooked.borrow_mut() = Some(self.clone()));
        // SAFETY: `hook_proc` has the signature of a hook procedure and is never unloaded.
        let hook =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL as i32, Some(hook_proc), null_mut(), 0) };
        if hook.is_null() {
            // SAFETY: GetLastError takes no arguments.
            let last_error = unsafe { GetLastError() };
            *lock(&self.error) = format!("keyboard hook refused: error {last_error}");
            self.ready.set();
            return;
        }
        // On this thread, so the change of window and the keys are never heard at once.
        // SAFETY: `foreground_proc` has the signature of a WinEventProc and is never unloaded.
        let on_front = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND as u32,
                EVENT_SYSTEM_FOREGROUND as u32,
                null_mut(),
                Some(foreground_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT as u32,
            )
        };
        self.ready.set();
        // SAFETY: MSG is plain data that GetMessageW fills in.
        let mut message: MSG = unsafe { std::mem::zeroed() };
        // SAFETY: `message` is live for each call, and a null window takes this thread's messages.
        while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {}
        // SAFETY: `hook` was returned by SetWindowsHookExW above and is removed once.
        unsafe { UnhookWindowsHookEx(hook) };
        if !on_front.is_null() {
            // SAFETY: `on_front` was returned by SetWinEventHook above and is removed once.
            unsafe { UnhookWinEvent(on_front) };
        }
    }

    /// Whether the emulator's window is in front again after another was, and so whether it is
    /// now in front, which this keeps.
    fn back(&self) -> bool {
        let front = window::in_front(&self.emulator);
        let back = front && !self.front.load(Ordering::SeqCst);
        self.front.store(front, Ordering::SeqCst);
        back
    }

    fn foreground(&self) {
        if self.back() {
            lock(&self.elsewhere).clear();
        }
    }

    fn hook(&self, code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            // SAFETY: for a code of 0 or more, a WH_KEYBOARD_LL hook's lParam points at a
            // KBDLLHOOKSTRUCT that lives until the hook returns.
            let event = unsafe { &*(lparam as *const KeyboardHookStruct) };
            let message = wparam as i64;
            let back = self.back();
            track(
                &mut lock(&self.elsewhere),
                event.vkCode as i64,
                message,
                back,
            );
            let front = self.front.load(Ordering::SeqCst);
            if message == WM_KEYUP || message == WM_SYSKEYUP {
                let up = lock(&self.released).up(event.vkCode as i64);
                if !up.is_empty() {
                    // In front of any window, as Shift's: a press held is let go wherever the
                    // player has gone.
                    lock(&self.pressed).push_back(up);
                }
            }
            if (message == WM_KEYUP || message == WM_SYSKEYUP)
                && SHIFTS.contains(&(event.vkCode as i64))
            {
                self.shift_down.store(false, Ordering::SeqCst);
            }
            if (message == WM_KEYDOWN || message == WM_SYSKEYDOWN)
                && SHIFTS.contains(&(event.vkCode as i64))
            {
                // Shift alone, passed on all the same and said once however long it is held:
                // touch mode drags with it on the screens that drag (ADR-0009).
                if !self.shift_down.load(Ordering::SeqCst)
                    && !held(VK_CONTROL)
                    && !held(VK_MENU)
                    && lock(&self.elsewhere).is_empty()
                    && !ASKED.iter().any(|&key| held(key))
                    && front
                {
                    self.shift_down.store(true, Ordering::SeqCst);
                    self.shifted.store(true, Ordering::SeqCst);
                    lock(&self.pressed).push_back(SHIFT_DOWN.to_string());
                }
                // SAFETY: the arguments are the ones this hook was called with.
                return unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) };
            }
            if (message == WM_KEYUP || message == WM_SYSKEYUP)
                && SHIFTS.contains(&(event.vkCode as i64))
                && self.shifted.load(Ordering::SeqCst)
            {
                // Passed on all the same, and in front of any window: a press held is let go
                // wherever the player has gone.
                self.shifted.store(false, Ordering::SeqCst);
                lock(&self.pressed).push_back(SHIFT_UP.to_string());
            }
            if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
                let (ctrl, alt, shift) = (held(VK_CONTROL), held(VK_MENU), held(VK_SHIFT));
                let name = modified(&key_name(event.vkCode as i64), ctrl, alt, shift);
                let elsewhere =
                    !lock(&self.elsewhere).is_empty() || ASKED.iter().any(|&key| held(key));
                let keys: Vec<String> = self
                    .keys
                    .iter()
                    .chain(lock(&self.contextual).iter())
                    .cloned()
                    .collect();
                let key = bound(&name, &keys, elsewhere);
                if !key.is_empty() && front {
                    if lock(&self.released).down(event.vkCode as i64, &key) {
                        if shift {
                            self.shifted.store(true, Ordering::SeqCst);
                        }
                        lock(&self.pressed).push_back(key);
                    }
                    return 1;
                }
            }
        }
        // SAFETY: the arguments are the ones this hook was called with.
        unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
    }
}

/// Windows' call into the hook: on to the `State` this thread installed it for.
#[cfg(windows)]
unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let state = HOOKED.with(|hooked| hooked.borrow().clone());
    match state {
        Some(state) => state.hook(code, wparam, lparam),
        // SAFETY: the arguments are the ones this hook was called with.
        None => unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) },
    }
}

/// Windows' call on a change of window in front: on to the `State` this thread heard it for, as
/// `hook_proc` is. An out-of-context event comes on the thread that asked for it.
#[cfg(windows)]
unsafe extern "system" fn foreground_proc(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    let state = HOOKED.with(|hooked| hooked.borrow().clone());
    if let Some(state) = state {
        state.foreground();
    }
}

/// Keys taken, by name, only while the emulator's window is in front.
#[cfg(windows)]
pub struct Hotkeys {
    state: Arc<State>,
    thread: Option<Thread>,
}

#[cfg(windows)]
impl Hotkeys {
    pub fn new<S: AsRef<str>, R: AsRef<str>>(
        keys: impl IntoIterator<Item = S>,
        emulator: &str,
        released: impl IntoIterator<Item = R>,
    ) -> Self {
        // Python keeps the hook's ctypes callback on the object, because ctypes frees it with the
        // last reference and the hook would call freed code; a Rust function is never freed.
        Hotkeys {
            state: Arc::new(State {
                keys: keys
                    .into_iter()
                    .map(|key| key.as_ref().to_lowercase())
                    .collect(),
                emulator: emulator.to_string(),
                released: Mutex::new(Released::new(released)),
                contextual: Mutex::new(HashSet::new()),
                pressed: Mutex::new(VecDeque::new()),
                elsewhere: Mutex::new(HashSet::new()),
                front: AtomicBool::new(true),
                shifted: AtomicBool::new(false),
                shift_down: AtomicBool::new(false),
                thread_id: AtomicU32::new(0),
                ready: Event::default(),
                error: Mutex::new(String::new()),
            }),
            thread: None,
        }
    }

    /// Hotkeys for the emulator pa3ds is made for, `released` the keys whose release is said.
    pub fn of<S: AsRef<str>, R: AsRef<str>>(
        keys: impl IntoIterator<Item = S>,
        released: impl IntoIterator<Item = R>,
    ) -> Self {
        Hotkeys::new(keys, EMULATOR, released)
    }

    /// Install the hook on a thread of its own. Returns why it could not, or "".
    pub fn start(&mut self) -> Result<String> {
        let state = self.state.clone();
        self.thread = Some(Thread::start("hotkeys", move || state.run())?);
        self.state.ready.wait(5.0);
        Ok(lock(&self.state.error).clone())
    }

    pub fn stop(&self) {
        let thread_id = self.state.thread_id.load(Ordering::SeqCst);
        if thread_id != 0 {
            // SAFETY: PostThreadMessageW only reads its arguments; a thread that has ended is a
            // failed call.
            unsafe { PostThreadMessageW(thread_id, WM_QUIT as u32, 0, 0) };
        }
        if let Some(thread) = &self.thread {
            thread.join(2.0);
        }
    }

    /// `hotkeys.contextual = keys`: the keys of the screen running now that has its own, taken
    /// besides the rest until the next call.
    pub fn set_contextual(&self, keys: HashSet<String>) {
        *lock(&self.state.contextual) = keys;
    }

    /// The keys pressed since the last call, in order.
    pub fn pressed(&self) -> Vec<String> {
        lock(&self.state.pressed).drain(..).collect()
    }
}
