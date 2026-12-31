//! How loud Azahar's own slider is, off the button of its status bar that says it.
//!
//! Azahar writes its volume to `qt-config.ini` only as it closes or its settings are changed, so
//! the file has the game as loud as it was then: turned down with Azahar's slider or its hotkeys,
//! pa3ds's sounds stayed as loud as they were (a player's report). The button's name follows both
//! at once, "VOLUME: 100%", or "VOLUME: MUTE" while Azahar's mute is on, a word of the language
//! Azahar is in, so its number is read, and none is muted.
//!
//! Read through UI Automation, as a screen reader reads it: plain COM, as `mixer` reads Windows'
//! volume mixer, on the thread that asks. Only the main window's own children and the status
//! bar's are walked to it, never the list of games, and it is kept once found, a read of its name
//! alone after: finding it took 21 ms of Azahar 2127.0.1's, and reading it 0.2. **Kept, it is read
//! with the status bar hidden too**, as full screen hides it, where it is found no more.

use crate::py;

/// The status bar's class.
pub const BAR: &str = "QStatusBar";
/// The end of the volume button's name to a program, the only button of the bar's with it.
pub const BUTTON: &str = ".TogglableStatusBarButton";
/// More children than either has: a walk past it has gone wrong.
pub const MOST: usize = 64;

#[cfg(windows)]
pub use automation::VolumeButton;

/// The loudness the button's name says, 0 to 1: its number in percent, 0 with none in it, and None
/// before it says anything.
pub fn said(name: &str) -> Option<f64> {
    if py::strip(name).is_empty() {
        return None;
    }
    let digits: String = name
        .chars()
        .skip_while(|char| !char.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        return Some(0.0);
    }
    // A number past an i64's is past 100% as well.
    let level = py::int_base10(&digits).map_or(1.0, |number| number as f64 / 100.0);
    Some(if level > 1.0 { 1.0 } else { level })
}

#[cfg(windows)]
mod automation {
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::SysFreeString;
    use windows_sys::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoInitializeEx};
    use windows_sys::core::{GUID, HRESULT};

    use super::{BAR, BUTTON, MOST, said};
    use crate::core::mixer::com::{Failed, Held, Object, checked, method};
    use crate::core::window::{self, EMULATOR};

    const UI_AUTOMATION: GUID = GUID::from_u128(0xFF48DBA4_60EF_4201_AA87_54103EEF594E);
    const IUI_AUTOMATION: GUID = GUID::from_u128(0x30CBE57D_D9D0_452A_AB13_7AC5AC4825EE);
    // The methods used, by their place in each interface's table (IUnknown's three come first).
    const FROM_WINDOW: usize = 6;
    const WALKER: usize = 14;
    const FIRST_CHILD: usize = 4;
    const NEXT: usize = 6;
    const NAME: usize = 23;
    const AUTOMATION_ID: usize = 29;
    const CLASS_NAME: usize = 30;

    /// The volume button of the Azahar pa3ds reads, kept once found.
    pub struct VolumeButton {
        button: Held,
        /// Whose button it is.
        pid: i64,
    }

    impl Default for VolumeButton {
        fn default() -> Self {
            VolumeButton {
                button: Held(null_mut()),
                pid: 0,
            }
        }
    }

    impl VolumeButton {
        /// How loud Azahar's slider is, 0 to 1, 0 while it is muted; or None where there is no
        /// button to read, its status bar hidden since before it was looked for, or it says
        /// nothing yet.
        pub fn level(&mut self) -> Option<f64> {
            let level = self.read().ok().flatten();
            if level.is_none() {
                // Azahar closed, or is closing: found again when there is one to find.
                self.drop_button();
            }
            level
        }

        fn read(&mut self) -> Result<Option<f64>, Failed> {
            // Before a game is loaded no Azahar is known for pa3ds's, and any one's is held.
            if !self.button.0.is_null() && ![0, self.pid].contains(&window::own()) {
                self.drop_button();
            }
            if self.button.0.is_null() {
                self.find()?;
            }
            if self.button.0.is_null() {
                return Ok(None);
            }
            // SAFETY: a button kept is a live UI Automation element.
            Ok(said(&unsafe { text(&self.button, NAME) }?))
        }

        /// Python's `_drop`.
        fn drop_button(&mut self) {
            self.button = Held(null_mut());
        }

        fn find(&mut self) -> Result<(), Failed> {
            // SAFETY: every call below is handed live objects and places to write that outlive it.
            unsafe {
                // Started already on this thread, in another mode, is no failure.
                let _ = CoInitializeEx(std::ptr::null(), 0);
                let mut automation = Held(null_mut());
                checked(CoCreateInstance(
                    &UI_AUTOMATION,
                    null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IUI_AUTOMATION,
                    &mut automation.0,
                ))?;
                let mut walker = Held(null_mut());
                checked(method::<
                    unsafe extern "system" fn(Object, *mut Object) -> HRESULT,
                >(automation.0, WALKER)(
                    automation.0, &mut walker.0
                ))?;
                for handle in window::visible(EMULATOR) {
                    let mut top = Held(null_mut());
                    checked(method::<
                        unsafe extern "system" fn(Object, Object, *mut Object) -> HRESULT,
                    >(automation.0, FROM_WINDOW)(
                        automation.0,
                        handle as usize as Object,
                        &mut top.0,
                    ))?;
                    let bar = child(&walker, top, CLASS_NAME, BAR)?;
                    self.button = child(&walker, bar, AUTOMATION_ID, BUTTON)?;
                    if !self.button.0.is_null() {
                        self.pid = window::pid_of(handle);
                        return Ok(());
                    }
                }
                Ok(())
            }
        }
    }

    /// The first child of `parent` whose class or name to a program, by `what`, ends so, or an
    /// empty pointer with none. `parent` is let go of.
    unsafe fn child(
        walker: &Held,
        parent: Held,
        what: usize,
        ending: &str,
    ) -> Result<Held, Failed> {
        // SAFETY: as `VolumeButton::find`'s.
        unsafe {
            let step = |index: usize, from: &Held| -> Result<Held, Failed> {
                let mut to = Held(null_mut());
                checked(method::<
                    unsafe extern "system" fn(Object, Object, *mut Object) -> HRESULT,
                >(walker.0, index)(
                    walker.0, from.0, &mut to.0
                ))?;
                Ok(to)
            };
            if parent.0.is_null() {
                return Ok(Held(null_mut()));
            }
            let mut child = step(FIRST_CHILD, &parent)?;
            for _ in 0..MOST {
                if child.0.is_null() || text(&child, what)?.ends_with(ending) {
                    break;
                }
                child = step(NEXT, &child)?;
            }
            Ok(child)
        }
    }

    /// One of an element's texts: a BSTR, let go of once copied.
    unsafe fn text(element: &Held, what: usize) -> Result<String, Failed> {
        // SAFETY: as `VolumeButton::find`'s; a BSTR ends in a NUL.
        unsafe {
            let mut words: *mut u16 = null_mut();
            checked(method::<
                unsafe extern "system" fn(Object, *mut *mut u16) -> HRESULT,
            >(element.0, what)(element.0, &mut words))?;
            if words.is_null() {
                return Ok(String::new());
            }
            let mut length = 0;
            while *words.add(length) != 0 {
                length += 1;
            }
            let copied = String::from_utf16_lossy(std::slice::from_raw_parts(words, length));
            SysFreeString(words);
            Ok(copied)
        }
    }
}

#[cfg(not(windows))]
#[derive(Default)]
pub struct VolumeButton;

#[cfg(not(windows))]
impl VolumeButton {
    pub fn level(&mut self) -> Option<f64> {
        None
    }
}
