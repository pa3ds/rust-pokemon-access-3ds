//! The PC Box in Sun and the Ultra games: the slot under the cursor and who is in it.
//!
//! The Box draws its slots as icons with no words, and the generic reader said nothing as the
//! cursor crossed them. The Box's own objects know the slot (Sun's Route 1 Pokémon Center, a
//! Slowpoke put in Box 1's sixth slot, driven live), and its process who is in each (both
//! decompiles, then live over us_pc, a sample every 0.05 s, 2026-12-02):
//!
//! ```text
//! App::Box::BoxLowBgFrame  +0x04 u8 its state: 9 while a Pokémon is carried
//!                          +0x108 u32 the slot under the cursor: 0 to 29 the box's, six to a
//!                          row from the top left, 30 to 35 the party's in order, or the
//!                          Battle Team's; 36 the box's title, 37 the team's and 38 the
//!                          button below the box, which opens the view of every box
//!                          +0x54 -> App::Box::BoxLowFolderDraw, the view of every box
//! App::Box::BoxLowFolderDraw
//!                          +0x90 u32 the box under its cursor, from 1, and 0 its Back button
//!                          +0xb4 -> what hears its keys: a `DInnerFolderViewListener`, or a
//!                                   `DInnerFolderViewRangeListener` for several Pokémon
//!                                   carried, while it is up, else a listener of no keys
//! App::Box::Proc           +0x34 -> its work, no class of its own: +0x00 -> the settings,
//!                                   +0x1c six PokemonParams, the party as the Box shows it
//!                          +0x48 -> its settings: +0x00 -> Savedata::BOX; +0x04 ->
//!                                   Savedata::BoxPokemon, the save's boxes; u16 +0x60 the box
//!                                   shown, u8 +0x62 the Battle Team
//!                          +0x4C -> App::Box::BoxAppSetup, whose +0x63, +0x64 and +0x65 are
//!                                   1 in the tab X turns to, boxes, held items and Battle
//!                                   Teams, and +0x66, +0x67 and +0x68 in normal, swap and
//!                                   multi-select mode, one at a time
//! Savedata::BOX            +0x4 the boxes' names, 0x22 bytes each, and +0x444 the Battle
//!                          Teams', 0x16; +0x4C8 the teams, six u16s each, a slot's box and
//!                          its place there, a byte each, the box the higher; 0xFFFF for none
//! Savedata::BoxPokemon     +0x04 the boxes' records, 30 of 0xE8 bytes a box
//!                          (`common.pokemon`)
//! ```
//!
//! Poké Pelago's Isle Evelup and Isle Avue open the Box to choose who plays there, its settings'
//! u8 +0x30 saying so, 5 and 7 (0 for a PC), and the party's slots are then the isle's group, the
//! one u8 +0x62 numbers from 0, as it numbers a Battle Team (the team's title draws "Group 1"). The
//! Box moves a Pokémon straight into the save's Pelago, which its settings' +0x08 points at (both
//! decompiles, `BoxPokemonMoveFunction`; us_isle_evelup, where the party's names were said for the
//! group's slots, empty and filled):
//!
//! ```text
//! Savedata::ResortSave     +0x34a6 Isle Evelup's 18 Pokémon and +0x453e Isle Avue's, six a
//!                          group, a record of 0xEC bytes each beginning with a box's 0xE8
//! ```
//!
//! The Box writes a box's records into the save as a Pokémon is put down, and keeps the party in
//! its work until it closes, closed up as one leaves it: Dart put in the box left "Nyah Spark Grim
//! Joey Puka" and the box "Dart", in the poll the cursor put it down. A Pokémon carried stays in
//! its slot until then.
//!
//! The button below the box draws a picture and no words, and is said "Switch Box", the game's own
//! words for what it does: the box's title opens the same view by a menu's row of that name (both
//! decompiles: the button's action and that row's lead the frame to one state). The view is icons
//! of the boxes, each drawn empty, holding some Pokémon or full, and said so after the box's name.
//! On the held items' tab a slot's item is said after its Pokémon, as what the tab is there to
//! move.
//!
//! pa3ds once named a slot by the top screen's panel, which shows the Pokémon carried while one is,
//! and said what a slot held when last passed: the party closing up and the swaps left that stale,
//! a Pokémon said in the box that was in the party (us_pc, heard in play, 2026-12-02).
//!
//! The box or the team turned to is said from its number, by its name in the save, with the slot
//! where the turn brought another Pokémon under the cursor: one line, or a screen reader
//! interrupting cut the name off for the slot. The screen's title, written after it, is then no
//! news (`names`). The top screen's panel, the Pokémon under the cursor, is the slot's details,
//! said once written whole (`details`).
//!
//! Bound by:
//! - ADR-0035: as amended for the save, reads to the byte, along the game's own pointers, of an
//!   object its RTTI names.
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::announce::Focus;
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::games::common::{pokemon, slots};
use crate::games::sm::SPECIES_MAX;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::shop;
use crate::py::{self, Result};

pub const FRAME: &str = "N3App3Box13BoxLowBgFrameE";
pub const PROCESS: &str = "N3App3Box4ProcE";
pub const STORAGE: &str = "N8Savedata10BoxPokemonE";
pub const SLOT: i64 = 0x108;
pub const WORK: i64 = 0x34;
pub const SETTINGS: i64 = 0x48;
pub const SETUP: i64 = 0x4C;
/// The work's six PokemonParams, the party's slots in order.
pub const PARTY: i64 = 0x1C;
/// The settings' `Savedata::BoxPokemon`, and the box shown, a u16.
pub const STORED: i64 = 0x04;
pub const SHOWN: i64 = 0x60;
/// The setup's three flags for its tab, a byte each in `TAB_WORDS`' order, and the three for its
/// mode, in `slots.MODE_WORDS`'.
pub const TABS: i64 = 0x63;
pub const MODES: i64 = 0x66;
/// The tabs by pa3ds's own words, after the help's, which names none: "The second mode is to
/// organize Pokémon's held items." (system text 10, lines 217 to 219).
pub const TAB_WORDS: [&str; 3] = ["box-tab-boxes", "box-tab-items", "box-tab-teams"];
pub const ITEMS_TAB: i64 = 1;
pub const TEAMS_TAB: i64 = 2;
pub const SAVED: &str = "N8Savedata3BOXE";
pub const TEAM_SHOWN: i64 = 0x62;
pub const TEAMS: i64 = 0x4C8;
pub const BATTLE_TEAMS: i64 = 6;
pub const NO_PLACE: i64 = 0xFFFF;
pub const TEAM_SLOT: &str = "box-team-slot";
pub const CALLED: i64 = 0x30;
pub const RESORT: i64 = 0x08;
pub const RESORT_CLASS: &str = "N8Savedata10ResortSaveE";
/// Where the save's Pelago keeps the Pokémon of the isle that opened the Box, by its settings'
/// `CALLED`. A dict, only looked up.
pub const GROUPS: [(i64, i64); 2] = [(5, 0x34A6), (7, 0x453E)];
pub const GROUP_RECORD: i64 = 0xEC;
pub const GROUP_COUNT: i64 = 3;
pub const GROUP_SLOT: &str = "box-group-slot";
pub const BOX_TITLE: i64 = 36;
pub const TEAM_TITLE: i64 = 37;
pub const SWITCH: i64 = 38;
/// System text's "Switch Box" and "Back".
pub const SWITCH_WORDS: (i64, i64) = (10, 43);
pub const BACK_WORDS: (i64, i64) = (10, 70);
pub const EVERY_BOX: i64 = 0x54;
pub const EVERY_BOX_CLASS: &str = "N3App3Box16BoxLowFolderDrawE";
pub const BOX_AT: i64 = 0x90;
pub const KEYS_HEARD: i64 = 0xB4;
/// What hears the keys of the view of every box while it is up. Python's is a `frozenset`, only
/// tested.
pub const HEARING: [&str; 2] = [
    "N3App3Box14BoxAllBoxState24DInnerFolderViewListenerE",
    "N3App3Box14BoxAllBoxState29DInnerFolderViewRangeListenerE",
];
/// Past every slot: the view's Back button, and its boxes after it, as `Key.slot` has them.
pub const EVERY_BOX_SLOT: i64 = 100;
pub const BOX_NAMES: i64 = 0x4;
pub const BOX_NAME: i64 = 0x22;
pub const TEAM_NAMES: i64 = 0x444;
pub const TEAM_NAME: i64 = 0x16;
pub const RECORDS: i64 = 0x04;
pub const BOXES: i64 = 32;
pub const BOX_SLOTS: i64 = 30;
pub const COLUMNS: i64 = 6;
/// Polls running that must read the same slot and Pokémon before it is said.
pub const STEADY: i64 = 3;

/// A pane of the top screen over the Box's search alone: a title, "Choose Type 1.", and what the
/// condition under the cursor is set to, a row or two.
pub const SEARCH_PANE: &str = "TextBox_21x1_00";

/// The words on screen, the search's top screen's marked as titles (`ScreenText.plain`): what
/// its cursor is choosing, said once and then only as it changes. "Choose Type 1. —" followed every
/// type (us_pc), and "—" alone (sun_pc).
pub fn searched(
    layouts: &Layouts,
    mut found: IndexMap<i64, ScreenText>,
) -> IndexMap<i64, ScreenText> {
    let mut roots: HashSet<i64> = found.values().map(|piece| piece.root).collect();
    roots.retain(|&root| {
        layouts
            .pane_names(root)
            .iter()
            .any(|pane| pane == SEARCH_PANE)
    });
    for piece in found.values_mut() {
        piece.plain |= roots.contains(&piece.root);
    }
    found
}

/// What `held` says of a slot: the Pokémon in it or None for none, or `UNREAD`, a slot whose Pokémon
/// the Box's objects did not give.
enum Held {
    Pokemon(Option<pokemon::Pokemon>),
    Unread,
}

/// What the cursor is on.
#[derive(Debug, Clone, PartialEq)]
struct Key {
    frame: i64,
    /// Below 0 a Battle Team's.
    slot: i64,
    /// The Pokémon in it.
    name: Option<String>,
    /// What the Pokémon holds, on the held items' tab.
    item: Option<String>,
    /// The box and the Battle Team shown.
    shown: (i64, i64),
}

/// `BoxReader._flag`, apart from its reader since its `tabs` asks it too: which of the setup's
/// three flags from an offset is the one set.
struct Flags {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    process: Rc<dyn Fn() -> Option<i64>>,
}

impl Flags {
    fn set(&self, at: i64) -> Result<Option<i64>> {
        let Some(process) = (self.process)() else {
            return Ok(None);
        };
        if self.names.of_object(process)?.as_deref() != Some(PROCESS) {
            return Ok(None);
        }
        let setup = u32(&self.memory.read(process + SETUP, 4)?, 0)?;
        let flags = if setup != 0 {
            self.memory.read(setup + at, 3)?
        } else {
            Vec::new()
        };
        let mut sorted = flags.clone();
        sorted.sort();
        Ok(if sorted == [0, 0, 1] {
            flags.iter().position(|&flag| flag == 1).map(|n| n as i64)
        } else {
            None
        })
    }
}

/// The slot under the PC Box's cursor, said with the Pokémon in it as either changes.
pub struct BoxReader {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    process: Rc<dyn Fn() -> Option<i64>>,
    text: Option<Rc<SunText>>,
    flags: Rc<Flags>,
    found: Vec<i64>,
    said: Option<Key>,
    /// What the last poll read, and how many polls running have read it (`steady`).
    seen: Option<Key>,
    steady: i64,
    /// The Pokémon in the slot under the cursor as the last poll read it, which the panel's
    /// two type icons are named by (`summary.Pictures`). Shared with them.
    pub holds: Rc<RefCell<Option<pokemon::Pokemon>>>,
    /// The tab in words as X turns it, which a slot waits for: "Team slot 1, empty" came before
    /// "Battle Teams", the slot read every tick and the tab with the screen (us_pc).
    pub tabs: slots::Mode,
    /// Whether the Box is on a tab not said before the last screen poll (`turned`).
    pub turning: bool,
    /// Slots said: coming back to one is saying it again.
    times_said: i64,
    panel_seen: Vec<String>,
    /// The panel's words as the last poll read them, and as last said with the saying of
    /// the slot they followed (`details`).
    panel_said: Option<(i64, Vec<String>)>,
}

impl BoxReader {
    /// `process` is the process running, once named (`apps.RunningApp.process`).
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        process: Rc<dyn Fn() -> Option<i64>>,
        text: Option<Rc<SunText>>,
    ) -> Self {
        let flags = Rc::new(Flags {
            memory: memory.clone(),
            names: names.clone(),
            process: process.clone(),
        });
        let tabs = slots::Mode::with_words(
            {
                let flags = flags.clone();
                Rc::new(move || flags.set(TABS))
            },
            TAB_WORDS.map(String::from).to_vec(),
        );
        BoxReader {
            memory,
            names,
            process,
            text,
            flags,
            found: Vec::new(),
            said: None,
            seen: None,
            steady: 0,
            holds: Rc::default(),
            tabs,
            turning: false,
            times_said: 0,
            panel_seen: Vec::new(),
            panel_said: None,
        }
    }

    /// Python's `adding` defaults to False.
    pub fn track(&mut self, found: impl IntoIterator<Item = i64>, adding: bool) {
        self.found = if adding {
            let mut kept = self.found.clone();
            kept.extend(found.into_iter().filter(|f| !self.found.contains(f)));
            kept
        } else {
            found.into_iter().collect()
        };
    }

    /// Whether the top screen's panel, its written words as this poll reads them, is to be said
    /// now as the details of the slot last said: once it names the Pokémon the slot holds and has
    /// read the same two polls running, once each time a slot is said, and again as it changes.
    /// As gen 6 says an item's details once they name the item its screen's own objects say it
    /// is on and are no longer being written (ADR-0013's cursor source).
    ///
    /// The game writes the panel over a few frames, and read as the screen's changes it was said
    /// half written: "Name Type OT Brendan HP /36 Attack 7Sp. Def 15", one Pokémon's number with
    /// the last one's name, "001 Name Magnemite", or its values after its labels, "Sp. Atk Sp.
    /// Def Speed 13 12 16" (us_pc, sun_pc). Nothing of it for an empty slot, nor for a Pokémon
    /// carried over another's slot, which it shows in place of the slot's. Nor while the cursor
    /// is off the slot said, or back on it for a poll only: the panel's types, pictures and not
    /// among these words, are those of the Pokémon the poll before found under the cursor
    /// (`holds`), and one carried off its slot was said again with those of the one it was
    /// over, "Rowlet Type Electric Steel" (us_pc).
    pub fn details(&mut self, panel: &[String]) -> bool {
        let steady = panel == self.panel_seen.as_slice();
        self.panel_seen = panel.to_vec();
        let said = (self.times_said, panel.to_vec());
        let Some(Key {
            name: Some(name), ..
        }) = &self.said
        else {
            return false;
        };
        if !steady
            || self.seen != self.said
            || self.steady < 2
            || !panel.contains(name)
            || self.panel_said.as_ref() == Some(&said)
        {
            return false;
        }
        self.panel_said = Some(said);
        true
    }

    /// What the cursor has come to, if it has moved or the Pokémon under it changed.
    pub fn poll(&mut self) -> Result<Option<Focus>> {
        *self.holds.borrow_mut() = None;
        let mut frame: Option<i64> = None;
        for &f in &self.found {
            if self.names.of_object(f)?.as_deref() == Some(FRAME) {
                frame = Some(f);
                break;
            }
        }
        let process = (self.process)();
        let (Some(frame), Some(process)) = (frame, process) else {
            self.said = None;
            self.seen = None;
            return Ok(None);
        };
        if self.names.of_object(process)?.as_deref() != Some(PROCESS) {
            self.said = None;
            self.seen = None;
            return Ok(None);
        }
        let slot = match self.every_box(frame)? {
            None => u32(&self.memory.read(frame + SLOT, 4)?, 0)?,
            Some(at) => EVERY_BOX_SLOT + at,
        };
        let tab = self.tab()?;
        if (SWITCH < slot && slot < EVERY_BOX_SLOT) || self.tabs.turned(tab) {
            return Ok(None);
        }
        let team = (BOX_SLOTS..BOX_TITLE).contains(&slot) && tab == Some(TEAMS_TAB);
        let shown = self.turned_to(process)?;
        let title = if slot >= BOX_TITLE {
            Some(self.title(process, slot, shown)?)
        } else {
            None
        };
        let held = if slot >= BOX_TITLE {
            Held::Pokemon(None)
        } else {
            self.held(process, slot, team)?
        };
        let Held::Pokemon(held) = held else {
            return Ok(None);
        };
        if title.as_deref() == Some("") {
            return Ok(None);
        }
        let Some(shown) = shown else {
            return Ok(None);
        };
        *self.holds.borrow_mut() = held.clone();
        let item = match &held {
            Some(held) if held.item != 0 && tab == Some(ITEMS_TAB) => {
                self.line(shop::ITEM_NAMES, held.item)
            }
            _ => None,
        };
        let key = Key {
            frame,
            slot: if team { -slot } else { slot },
            name: held.as_ref().map(|held| held.nickname.clone()),
            item: item.clone(),
            shown,
        };
        // The cursor and what a slot holds can each move a poll before the other, the party
        // closing up as a Pokémon is put down: a slot is said once `STEADY` polls agree on it.
        self.steady = if self.seen.as_ref() == Some(&key) {
            self.steady + 1
        } else {
            1
        };
        self.seen = Some(key.clone());
        if self.said.as_ref() == Some(&key) || self.steady < STEADY {
            return Ok(None);
        }
        let last = self.said.replace(key.clone());
        let opened = last.as_ref().is_none_or(|last| last.frame != frame);
        let turned = match &last {
            Some(last) if !opened && last.shown != shown => Some(self.title(
                process,
                if last.shown.0 != shown.0 {
                    BOX_TITLE
                } else {
                    TEAM_TITLE
                },
                Some(shown),
            )?),
            _ => None,
        }
        .filter(|turned| !turned.is_empty());
        let focus = |label: String| {
            Ok(Some(Focus {
                source: frame,
                label,
                index: slot,
                count: BOX_SLOTS + slots::PARTY_SLOTS,
                opened,
            }))
        };
        if let (Some(turned), Some(last)) = (&turned, &last)
            && (last.slot, &last.name, &last.item) == (key.slot, &key.name, &key.item)
        {
            return focus(turned.clone());
        }
        self.times_said += 1;
        let slot_words = if team {
            TEAM_SLOT
        } else if self.group(process)?.is_some() {
            GROUP_SLOT
        } else {
            slots::PARTY
        };
        let r#where = if slot < BOX_SLOTS {
            own(
                slots::GRID,
                &[
                    ("row", &(slot / COLUMNS + 1)),
                    ("column", &(slot % COLUMNS + 1)),
                ],
            )
        } else {
            own(slot_words, &[("number", &(slot - BOX_SLOTS + 1))])
        };
        let mut label = match (&title, &held) {
            (Some(title), _) if slot <= EVERY_BOX_SLOT => title.clone(),
            (Some(title), _) => self.filled(process, slot - EVERY_BOX_SLOT - 1, title)?,
            (None, None) => own(slots::EMPTY_SLOT, &[("slot", &r#where)]),
            (None, Some(held)) => [Some(r#where), Some(held.nickname.clone()), item]
                .into_iter()
                .flatten()
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
                .join(", "),
        };
        if let Some(turned) = turned
            && title.as_deref() != Some(turned.as_str())
        {
            label = format!("{turned}, {label}");
        }
        focus(label)
    }

    /// The mode the Box is in, by its place in `slots.MODE_WORDS`; None out of the Box and
    /// while no flag is the only one set.
    pub fn mode(&self) -> Result<Option<i64>> {
        self.flags.set(MODES)
    }

    /// `mode`, as `slots.Mode` asks it.
    pub fn shown(&self) -> slots::ModeShown {
        let flags = self.flags.clone();
        Rc::new(move || flags.set(MODES))
    }

    /// The tab the Box is on, by its place in `TAB_WORDS`, as `mode`.
    pub fn tab(&self) -> Result<Option<i64>> {
        self.flags.set(TABS)
    }

    /// The tab X has turned the Box to, in words, once (`slots.Mode`).
    pub fn turned(&mut self) -> Result<Option<String>> {
        let tab = self.tab()?;
        self.turning = self.tabs.turned(tab);
        self.tabs.poll()
    }

    /// The names of every box and Battle Team while the Box is up, which the screen's title
    /// changes to as one is turned to, said already. A set only tested.
    pub fn names(&self) -> Result<HashSet<String>> {
        let process = (self.process)();
        let mut out = HashSet::new();
        let (Some(_), Some(process)) = (&self.said, process) else {
            return Ok(out);
        };
        if self.names.of_object(process)?.as_deref() != Some(PROCESS) {
            return Ok(out);
        }
        let saved = self.saved(process)?;
        if saved == 0 {
            return Ok(out);
        }
        for (at, size, count) in [
            (BOX_NAMES, BOX_NAME, BOXES),
            (TEAM_NAMES, TEAM_NAME, BATTLE_TEAMS),
        ] {
            for number in 0..count {
                out.insert(self.name(saved + at + size * number, size)?);
            }
        }
        out.remove("");
        Ok(out)
    }

    /// The box and the Battle Team shown, by number, or None where the Box's objects did not
    /// give them.
    fn turned_to(&self, process: i64) -> Result<Option<(i64, i64)>> {
        let settings = u32(&self.memory.read(process + SETTINGS, 4)?, 0)?;
        if settings == 0 {
            return Ok(None);
        }
        let head = self.memory.read(settings, TEAM_SHOWN + 1)?;
        Ok(Some((u16(&head, SHOWN)?, byte(&head, TEAM_SHOWN)?)))
    }

    /// The `Savedata::BOX` the Box's settings name, or 0.
    fn saved(&self, process: i64) -> Result<i64> {
        let settings = u32(&self.memory.read(process + SETTINGS, 4)?, 0)?;
        let saved = if settings != 0 {
            u32(&self.memory.read(settings, 4)?, 0)?
        } else {
            0
        };
        Ok(if self.names.of_object(saved)?.as_deref() == Some(SAVED) {
            saved
        } else {
            0
        })
    }

    fn name(&self, at: i64, size: i64) -> Result<String> {
        let text = py::decode_utf16le(&self.memory.read(at, size)?);
        Ok(text.split('\0').next().unwrap_or("").to_string())
    }

    /// The name of the box shown, or of the Battle Team beside it, as the save has them: the
    /// cursor comes to each above its slots, and left and right turn it. A box's in the view of
    /// every box, and the words of its Back button and of the button that opens it. Empty where
    /// the Box's objects, or the game's text, did not give it.
    fn title(&self, process: i64, slot: i64, shown: Option<(i64, i64)>) -> Result<String> {
        if slot == SWITCH || slot == EVERY_BOX_SLOT {
            let (file, line) = if slot == SWITCH {
                SWITCH_WORDS
            } else {
                BACK_WORDS
            };
            return Ok(self.line(file, line).unwrap_or_default());
        }
        let saved = self.saved(process)?;
        let Some(shown) = shown.filter(|_| saved != 0) else {
            return Ok(String::new());
        };
        let r#box = if slot == BOX_TITLE {
            shown.0
        } else {
            slot - EVERY_BOX_SLOT - 1
        };
        let (at, size) = if slot == TEAM_TITLE {
            (TEAM_NAMES + TEAM_NAME * shown.1, TEAM_NAME)
        } else {
            (BOX_NAMES + BOX_NAME * r#box, BOX_NAME)
        };
        if r#box < BOXES {
            self.name(saved + at, size)
        } else {
            Ok(String::new())
        }
    }

    fn line(&self, file: i64, line: i64) -> Option<String> {
        self.text.as_ref()?.line(file, line)
    }

    /// The box under the cursor of the view of every box, from 1, and 0 its Back button, or
    /// None while the view is not up.
    fn every_box(&self, frame: i64) -> Result<Option<i64>> {
        let view = u32(&self.memory.read(frame + EVERY_BOX, 4)?, 0)?;
        if view == 0 || self.names.of_object(view)?.as_deref() != Some(EVERY_BOX_CLASS) {
            return Ok(None);
        }
        let hears = u32(&self.memory.read(view + KEYS_HEARD, 4)?, 0)?;
        if hears == 0
            || !self
                .names
                .of_object(hears)?
                .is_some_and(|name| HEARING.contains(&name.as_str()))
        {
            return Ok(None);
        }
        Ok(Some(
            u32(&self.memory.read(view + BOX_AT, 4)?, 0)?.min(BOXES + 1),
        ))
    }

    /// Where an isle of Poké Pelago opened the Box, the first record of the group its party's
    /// slots show, or 0 where the save did not give it; None where no isle opened it.
    fn group(&self, process: i64) -> Result<Option<i64>> {
        let settings = u32(&self.memory.read(process + SETTINGS, 4)?, 0)?;
        if settings == 0 {
            return Ok(None);
        }
        let head = self.memory.read(settings, TEAM_SHOWN + 1)?;
        let called = byte(&head, CALLED)?;
        let Some(&(_, isle)) = GROUPS.iter().find(|&&(number, _)| number == called) else {
            return Ok(None);
        };
        let (resort, group) = (u32(&head, RESORT)?, byte(&head, TEAM_SHOWN)?);
        if self.names.of_object(resort)?.as_deref() != Some(RESORT_CLASS) || group >= GROUP_COUNT {
            return Ok(Some(0));
        }
        Ok(Some(
            resort + isle + group * slots::PARTY_SLOTS * GROUP_RECORD,
        ))
    }

    /// A box of the view of every box by its name, and whether its icon is drawn empty or
    /// full.
    fn filled(&self, process: i64, r#box: i64, title: &str) -> Result<String> {
        let settings = u32(&self.memory.read(process + SETTINGS, 4)?, 0)?;
        let storage = u32(&self.memory.read(settings + STORED, 4)?, 0)?;
        if self.names.of_object(storage)?.as_deref() != Some(STORAGE) {
            return Ok(title.to_string());
        }
        let first = storage + RECORDS + r#box * BOX_SLOTS * pokemon::RECORD_SIZE;
        let mut count = 0;
        for slot in 0..BOX_SLOTS {
            let record = first + slot * pokemon::RECORD_SIZE;
            count += i64::from(pokemon::stored(&*self.memory, record, SPECIES_MAX)?.is_some());
        }
        Ok(if count == BOX_SLOTS {
            own("box-full", &[("box", &title)])
        } else if count != 0 {
            title.to_string()
        } else {
            own(slots::EMPTY_SLOT, &[("slot", &title)])
        })
    }

    /// The Pokémon in the slot, one of the Battle Team's with `team`, None for none, or
    /// `UNREAD`.
    fn held(&self, process: i64, slot: i64, team: bool) -> Result<Held> {
        let settings = u32(&self.memory.read(process + SETTINGS, 4)?, 0)?;
        if settings == 0 {
            return Ok(Held::Unread);
        }
        let head = self.memory.read(settings, TEAM_SHOWN + 1)?;
        let (storage, mut shown) = (u32(&head, STORED)?, u16(&head, SHOWN)?);
        let mut slot = slot;
        if team {
            let (saved, number) = (u32(&head, 0)?, byte(&head, TEAM_SHOWN)?);
            if self.names.of_object(saved)?.as_deref() != Some(SAVED) || number >= BATTLE_TEAMS {
                return Ok(Held::Unread);
            }
            let at = TEAMS + 2 * (number * slots::PARTY_SLOTS + slot - BOX_SLOTS);
            let place = u16(&self.memory.read(saved + at, 2)?, 0)?;
            if place == NO_PLACE {
                return Ok(Held::Pokemon(None));
            }
            (shown, slot) = (place >> 8, place & 0xFF);
        } else if slot >= BOX_SLOTS {
            if let Some(group) = self.group(process)? {
                if group == 0 {
                    return Ok(Held::Unread);
                }
                return Ok(Held::Pokemon(pokemon::stored(
                    &*self.memory,
                    group + (slot - BOX_SLOTS) * GROUP_RECORD,
                    SPECIES_MAX,
                )?));
            }
            let work = u32(&self.memory.read(process + WORK, 4)?, 0)?;
            if work == 0 || u32(&self.memory.read(work, 4)?, 0)? != settings {
                return Ok(Held::Unread);
            }
            let param = u32(
                &self.memory.read(work + PARTY + 4 * (slot - BOX_SLOTS), 4)?,
                0,
            )?;
            return Ok(Held::Pokemon(if param != 0 {
                pokemon::read(&*self.memory, &self.names, param, SPECIES_MAX)?
            } else {
                None
            }));
        }
        if self.names.of_object(storage)?.as_deref() != Some(STORAGE) || shown >= BOXES {
            return Ok(Held::Unread);
        }
        let record = storage + RECORDS + (shown * BOX_SLOTS + slot) * pokemon::RECORD_SIZE;
        Ok(Held::Pokemon(pokemon::stored(
            &*self.memory,
            record,
            SPECIES_MAX,
        )?))
    }
}

/// `data[at]`.
fn byte(data: &[u8], at: i64) -> Result<i64> {
    data.get(at as usize)
        .map(|&byte| i64::from(byte))
        .ok_or_else(|| py::Error::index("index out of range"))
}
