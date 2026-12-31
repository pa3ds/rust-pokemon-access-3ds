//! The core: everything pa3ds does that knows nothing about Pokémon (ADR-0006).
//!
//! - Reaching the emulator: `rpc`, `memory` (reads, and the page caches a poll reads through),
//!   `binary`, and `snapshot`, memory read in bulk, which every sweep is and a reader's failure is
//!   saved as (ADR-0019).
//! - Finding the game's objects: `rtti` (a class's name from its vtable), `discovery` (sweeping for
//!   them) and `heaps` (the blocks just allocated, ADR-0034).
//! - The ROM on disk: `rom`, its file system, for the game's own words (ADR-0008).
//! - The player's side: `speech`, `keys` and `keyfile`, `window`,
//!   `names` and `toml`, the files the player owns (ADR-0031), and `folders`, where they are.
//! - Azahar's own settings file, which pa3ds writes its settings and buttons into: `azahar`.
//! - `pathfind`: a way on foot over any game's cells.
//!
//! What the game is, and what its memory means, is a game package's (`pa3ds.games`).

pub mod binary;
pub mod config;
pub mod discovery;
pub mod heaps;
pub mod keyfile;
pub mod keys;
pub mod memory;
pub mod modules;
pub mod names;
pub mod pathfind;
pub mod rom;
pub mod rpc;
pub mod rtti;
pub mod snapshot;
pub mod speech;
pub mod statusbar;
pub mod toml;
pub mod window;
pub mod words;

pub mod tones;
pub mod touch;

pub mod instance;

pub mod bcsar;
pub mod clips;
pub mod loudness;
pub mod mixer;

pub mod azahar;
pub mod folders;

pub mod cro;

/// A lock held, whatever a thread that panicked holding it left: what P's thread reads is shared
/// with the main loop.
pub fn lock<T: ?Sized>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// `Cell`'s `get` and `set`, shareable with P's thread: what it reads, the main loop reads too
/// (`guide.Guide.seek`).
#[derive(Default)]
pub struct SyncCell<T>(std::sync::Mutex<T>);

impl<T> SyncCell<T> {
    pub const fn new(value: T) -> Self {
        SyncCell(std::sync::Mutex::new(value))
    }

    pub fn set(&self, value: T) {
        *lock(&self.0) = value;
    }

    pub fn replace(&self, value: T) -> T {
        std::mem::replace(&mut *lock(&self.0), value)
    }

    pub fn into_inner(self) -> T {
        self.0
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl<T: Copy> SyncCell<T> {
    pub fn get(&self) -> T {
        *lock(&self.0)
    }
}

impl<T: Default> SyncCell<T> {
    pub fn take(&self) -> T {
        std::mem::take(&mut *lock(&self.0))
    }
}

impl<T: Copy + std::fmt::Debug> std::fmt::Debug for SyncCell<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SyncCell").field(&self.get()).finish()
    }
}

/// `RefCell`'s `borrow` and `borrow_mut`, shareable with P's thread: one borrow at a time, so a
/// borrow is never held across another of the same.
#[derive(Default)]
pub struct SyncRefCell<T>(std::sync::Mutex<T>);

impl<T> SyncRefCell<T> {
    pub const fn new(value: T) -> Self {
        SyncRefCell(std::sync::Mutex::new(value))
    }

    pub fn borrow(&self) -> std::sync::MutexGuard<'_, T> {
        lock(&self.0)
    }

    pub fn borrow_mut(&self) -> std::sync::MutexGuard<'_, T> {
        lock(&self.0)
    }

    pub fn replace(&self, value: T) -> T {
        std::mem::replace(&mut *lock(&self.0), value)
    }

    pub fn into_inner(self) -> T {
        self.0
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl<T: Default> SyncRefCell<T> {
    pub fn take(&self) -> T {
        std::mem::take(&mut *lock(&self.0))
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for SyncRefCell<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SyncRefCell").field(&*lock(&self.0)).finish()
    }
}

impl<T: Clone> Clone for SyncRefCell<T> {
    fn clone(&self) -> Self {
        SyncRefCell::new(self.borrow().clone())
    }
}

impl<T: PartialEq> PartialEq for SyncRefCell<T> {
    /// One cell is equal to itself without being held twice, which would wait for ever.
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other) || *self.borrow() == *other.borrow()
    }
}

impl<T: Copy> Clone for SyncCell<T> {
    fn clone(&self) -> Self {
        SyncCell::new(self.get())
    }
}

impl<T: Copy + PartialEq> PartialEq for SyncCell<T> {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

/// `threading.RLock`: held by one thread at a time, as many times over as that thread takes it,
/// and let go once it has given it back as many times.
#[derive(Default)]
pub struct RLock {
    /// The thread holding it and how many times over, or None.
    held: std::sync::Mutex<Option<(std::thread::ThreadId, usize)>>,
    freed: std::sync::Condvar,
}

impl RLock {
    /// `acquire()`: wait until no other thread holds it.
    pub fn acquire(&self) {
        let me = std::thread::current().id();
        let mut held = lock(&self.held);
        loop {
            match &mut *held {
                None => {
                    *held = Some((me, 1));
                    return;
                }
                Some((owner, times)) if *owner == me => {
                    *times += 1;
                    return;
                }
                Some(_) => {
                    held = self
                        .freed
                        .wait(held)
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                }
            }
        }
    }

    /// `release()`, by the thread holding it.
    pub fn release(&self) {
        let mut held = lock(&self.held);
        if let Some((_, times)) = &mut *held {
            *times -= 1;
            if *times == 0 {
                *held = None;
                self.freed.notify_all();
            }
        }
    }

    /// `with lock:`, until what it gives is dropped.
    pub fn hold(&self) -> RLockHeld<'_> {
        self.acquire();
        RLockHeld(self)
    }
}

/// An `RLock` held until this is dropped (`RLock::hold`).
pub struct RLockHeld<'a>(&'a RLock);

impl Drop for RLockHeld<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}

pub mod chinese;
