//! Which button each Sun cursor is on, as its own screen says it.
//!
//! Nearly every menu of Sun's and the Ultra games' draws one cursor, an `app::tool::MenuCursor`, a
//! layout of its own whose one pane the screen puts on the chosen button (`MenuCursor::Put`). The
//! cursor keeps only the place it was put at, so the button was found by its place, every pane on
//! the screen read at each move. The screen keeps the button's number, and its buttons' panes beside
//! it (both decompiles, each offset from the view as the GameManager's view list has it):
//!
//! ```text
//! a list            `PaneList` (`lists.ListPlaces`): the row under the cursor
//! a list window     `app::tool::MenuWindow` +0xcc its cursor, +0x159 s8 the row,
//!                   +0xd4 + 0x10 a row its button
//! the options       `app::config::ConfigLowerUIDraw` +0x63c, +0x644, +0x278 + 0xc0 a row
//! a battle's        `btl::app::BattleUIYesNoLowerDraw` +0xb4, +0xa8, +0xb8 + 4 an answer, the
//! Yes and No        answer's +0x04 the pane
//! its Pokémon       `btl::app::BattleUIPokeListLowerDraw` +0x290, +0x278, +0x294 + 8 a Pokémon
//!                   (12 in the Ultra games), and a Pokémon's own pages' buttons, at the view's
//!                   +0x88: +0x60, +0x24, +0x38 + 0x10 a button
//! its moves         `btl::app::BattleUISkillSelectLowerDraw` +0x1c0 (Ultra +0x1c4), +0x114,
//!                   +0x118 + 0x24 a move: u8 +0x20 1 where the button at +0x00 is shown, its
//!                   pane at +0xa8, else the one at +0x04, at +0xf8; or, where u8 +0x110 is 3,
//!                   the Mega, Z-Power or Ultra Burst button beside them, kept 0x10 before the
//!                   cursor, its pane at +0x3c
//! its targets       `btl::app::BattleUITargetSelectLowerDraw` +0x170 + 4 a target, each with a
//!                   cursor of its own at +0xd8, on its own pane, +0xd4, and its Pokémon's
//!                   battle record at +0x28, 0 where there is none
//! the party         `App::PokeList::PokeListDraw`, and `PokeListSimpleDraw` in a battle and over
//!                   the Bag: +0xc8 its list: +0x08 its cursor, +0x00 +0x0c the `StaticWork`,
//!                   +0x14 six bytes a slot, the plate each stands on, +0x1c the plates' panes
//! the Pokédex's     `app::zukan::ZukanViewLaunch` +0xa0 +0x18 its cursor, +0x130 (Ultra
//! first menu        +0x134), +0xe4 (Ultra +0xe8) + 12 a button
//! the name entry    `App::StrInput::MainSystem` +0x6c +0x00: +0x40 the key's pane, told as it
//!                   changes alone (`keys`): its cursor, +0x48, is a picture moved into the key,
//!                   which the cursor reader finds it in (`common.cursors.key`)
//! ```
//!
//! A screen named here is asked; for any other, the button is still found by where its cursor is
//! drawn (`common.cursors.pane`).
//!
//! Bound by:
//! - ADR-0035: every read is to the byte.
//! - ADR-0043: a screen's cursor is read from its own objects, the words still the screen's
//!   (ADR-0013).

use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::cursors::shared::{Buttons, CursorPoll};
use crate::games::common::layout::Layouts;
use crate::games::common::lyt;
use crate::games::sm::VersionLayout;
use crate::games::sm::screens::battle::drawn;
use crate::games::sm::screens::lists::{self, ListPlaces};
use crate::games::sm::screens::moved::{Word, Words};
use crate::py::{self, Result};

pub const CURSOR_CLASS: &str = "N3app4tool10MenuCursorE";
/// `app::tool::MenuCursor`'s own layout, the pane alone in it Sun's cursor pane (`GetLayoutWork`,
/// 0x002e9868), in no util's table.
pub const CURSOR_LYTWK: i64 = 0x10;
pub const LYTWK_WORK: i64 = 0x04;
/// More buttons than one screen here has: a number past it is none.
pub const MOST_BUTTONS: i64 = 32;
/// The button of a cursor on its way between two.
pub const BETWEEN: i64 = 0;

/// `btl::app::BattleUIYesNoLowerDraw` as RTTI names it, `N3btl3app22BattleUIYesNoLowerDrawE`.
pub fn mangled(name: &str) -> String {
    let parts: String = name
        .split("::")
        .map(|part| format!("{}{part}", part.chars().count()))
        .collect();
    format!("N{parts}E")
}

/// Where a screen keeps its cursor, the number of the button it is on and its buttons' panes,
/// a table of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// From the view to its `MenuCursor`, a word at each offset.
    pub cursor: &'static [i64],
    pub number: i64,
    /// Where the first button's pane is, or the object that keeps it (`held`).
    pub buttons: i64,
    /// Bytes a button takes in the table.
    pub each: i64,
    /// Where each button's own object keeps its pane.
    pub held: Option<i64>,
    /// Where the view keeps the object the number and the buttons are in; None the view.
    pub of: Option<i64>,
    /// The number's bytes.
    pub wide: i64,
    /// The pane is the button itself, where the others' is an empty pane in it, the cursor's
    /// size.
    pub whole: bool,
}

impl Choice {
    /// `Choice(cursor, number, buttons, each)`: every other field at its default.
    const fn new(cursor: &'static [i64], number: i64, buttons: i64, each: i64) -> Self {
        Choice {
            cursor,
            number,
            buttons,
            each,
            held: None,
            of: None,
            wide: 4,
            whole: false,
        }
    }
}

// Each a function in Rust, since its name is made (`mangled`).
pub fn list_window() -> String {
    mangled("app::tool::MenuWindow")
}

pub fn options() -> String {
    mangled("app::config::ConfigLowerUIDraw")
}

pub fn battle_yes_no() -> String {
    mangled("btl::app::BattleUIYesNoLowerDraw")
}

pub fn battle_pokemon() -> String {
    mangled("btl::app::BattleUIPokeListLowerDraw")
}

pub fn battle_moves() -> String {
    mangled("btl::app::BattleUISkillSelectLowerDraw")
}

pub fn battle_targets() -> String {
    mangled("btl::app::BattleUITargetSelectLowerDraw")
}

/// `PARTY`, a `frozenset` only looked in.
pub fn party() -> [String; 2] {
    [
        mangled("App::PokeList::PokeListDraw"),
        mangled("App::PokeList::PokeListSimpleDraw"),
    ]
}

pub fn dex_menu() -> String {
    mangled("app::zukan::ZukanViewLaunch")
}

const PAGE: Choice = Choice {
    of: Some(0x88),
    ..Choice::new(&[0x8C], 0x24, 0x38, 0x10)
};

/// The screens with a table of buttons, alike in both pairs; the rest are the version's
/// (`ChosenButtons`). `CHOICES`: a function, since its names are made.
pub fn choices() -> IndexMap<String, Choice> {
    IndexMap::from([
        (
            list_window(),
            Choice {
                wide: 1,
                whole: true,
                ..Choice::new(&[0xCC], 0x159, 0xD4, 0x10)
            },
        ),
        (options(), Choice::new(&[0x63C], 0x644, 0x278, 0xC0)),
        (
            battle_yes_no(),
            Choice {
                held: Some(0x04),
                ..Choice::new(&[0xB4], 0xA8, 0xB8, 4)
            },
        ),
        (
            mangled("btl::app::BattleUIPokeListLowerSimpleStatusSubView"),
            PAGE,
        ),
        (
            mangled("btl::app::BattleUIPokeListLowerDetailStatusSubView"),
            PAGE,
        ),
    ])
}

pub const MOVE_NUMBER: i64 = 0x114;
pub const MOVES: i64 = 0x118;
pub const MOVE_ENTRY: i64 = 0x24;
pub const MOVE_KIND: i64 = 0x20;
/// By a move's kind, where its entry keeps its button, and the button its pane.
pub const MOVE_PANES: [(i64, [i64; 2]); 2] = [(0, [0x04, 0xF8]), (1, [0x00, 0xA8])];
pub const MOVE_STATE: i64 = 0x110;
pub const ON_SPECIAL: u8 = 3;
/// The button beside the moves, Mega Evolution's, Z-Power's or Ultra Burst's: from the cursor's own
/// place in the view, which moved with it in the Ultra games.
pub const SPECIAL_BUTTON: i64 = -0x10;
pub const SPECIAL_PANE: i64 = 0x3C;
pub const TARGETS: i64 = 0x170;
pub const TARGET_COUNT: i64 = 4;
pub const TARGET_PANE: i64 = 0xD4;
pub const TARGET_CURSOR: i64 = 0xD8;
pub const TARGET_RECORD: i64 = 0x28;
pub const PARTY_LIST: i64 = 0xC8;
pub const PARTY_CURSOR: i64 = 0x08;
pub const PARTY_WORK: i64 = 0x0C;
pub const PARTY_PLATES: i64 = 0x14;
pub const PARTY_COUNT: i64 = 0x18;
pub const PARTY_PANES: i64 = 0x1C;
pub const PLATE_ENTRY: i64 = 6;
pub const PLATES: i64 = 6;
/// The party's `StaticWork`: the slot under each of its cursors, and the cursor in use (findings
/// sun-objects).
pub const WORK_SLOTS: i64 = 0x50;
pub const WORK_CURSOR: i64 = 0x88;
/// The slot of the button under the plates, past the party's last.
pub const BUTTON_SLOT: i64 = 7;
pub const KEY_PARTS: i64 = 0x6C;
pub const KEY_BUTTON: i64 = 0x40;

/// `_choices(version)`.
fn version_choices(version: &VersionLayout) -> IndexMap<String, Choice> {
    let mut out = choices();
    out.insert(
        battle_pokemon(),
        Choice::new(&[0x290], 0x278, 0x294, version.battle_plate),
    );
    out.insert(
        dex_menu(),
        Choice::new(
            &[0xA0, 0x18],
            version.dex_menu,
            version.dex_menu - 0x4C,
            0x0C,
        ),
    );
    out
}

/// Where each screen with one cursor keeps it, by the view's class (`Choice.cursor`).
pub fn cursors(version: &VersionLayout) -> IndexMap<String, Vec<i64>> {
    let mut out: IndexMap<String, Vec<i64>> = version_choices(version)
        .into_iter()
        .map(|(name, choice)| (name, choice.cursor.to_vec()))
        .collect();
    for name in party() {
        out.insert(name, vec![PARTY_LIST, PARTY_CURSOR]);
    }
    out.insert(battle_moves(), vec![version.skill_cursor]);
    out
}

/// `Callable[[], Sequence[tuple[int, str]]]`: the views on screen as last followed, with their
/// classes.
pub type Views = Rc<dyn Fn() -> Vec<(i64, String)>>;

/// The button each cursor on screen is on, by the screens the view list names.
pub struct ChosenButtons {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    views: Views,
    lists: Rc<ListPlaces>,
    choices: IndexMap<String, Choice>,
    moves: i64,
}

impl ChosenButtons {
    /// `views` are the views on screen as last followed, with their classes; `listed` reads
    /// the lists among them.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        version: &VersionLayout,
        views: Views,
        listed: Rc<ListPlaces>,
    ) -> Self {
        ChosenButtons {
            memory,
            names,
            layouts,
            views,
            lists: listed,
            choices: version_choices(version),
            moves: version.skill_cursor,
        }
    }

    /// The button each cursor is on, by the root of the cursor's layout; `BETWEEN` for a
    /// list's as it slides. Read as the cursors are.
    pub fn poll(&self) -> Result<Buttons> {
        let mut out = Buttons::new();
        for (cursor, button) in self.lists.poll()? {
            self.add(&mut out, cursor, button)?;
        }
        for (view, name) in (self.views)() {
            if name != lists::LIST_VIEW
                && self.names.of_object(view)?.as_deref() == Some(name.as_str())
            {
                self.chosen(view, &name, &mut |cursor, button| {
                    if button != 0 {
                        self.add(&mut out, cursor, button)?;
                    }
                    Ok(())
                })?;
            }
        }
        Ok(out)
    }

    /// The cursors, a battle's target said "Shiny Rattata" where its own Pokémon is, which the
    /// game draws and never names: an SOS battle's two foes are often of one species, and their
    /// buttons say the same.
    pub fn shiny(&self, mut cursors: CursorPoll) -> Result<CursorPoll> {
        if cursors.items.is_empty() {
            return Ok(cursors);
        }
        let shiny = self.shiny_targets()?;
        for item in &mut cursors.items {
            for piece in &mut item.pieces {
                let said = py::strip(&piece.text).to_string();
                for (&button, name) in &shiny {
                    if said == *name && self.layouts.hangs_from(piece.r#box, button)? {
                        piece.text = own("shiny-pokemon", &[("name", &said)]);
                        break;
                    }
                }
            }
        }
        Ok(cursors)
    }

    /// The button of each target on screen whose Pokémon is shiny, and the name on it.
    fn shiny_targets(&self) -> Result<IndexMap<i64, String>> {
        let mut out: IndexMap<i64, String> = IndexMap::new();
        for (view, name) in (self.views)() {
            if name != battle_targets()
                || self.names.of_object(view)?.as_deref() != Some(name.as_str())
            {
                continue;
            }
            for number in 0..TARGET_COUNT {
                let target = self.word(view + TARGETS + 4 * number)?;
                let record = if target != 0 {
                    self.word(target + TARGET_RECORD)?
                } else {
                    0
                };
                let mon = if record != 0 {
                    drawn(&*self.memory, &self.names, record)?
                } else {
                    None
                };
                if let Some(mon) = mon
                    && mon.shiny
                {
                    let button = self.layouts.parent(self.word(target + TARGET_PANE)?)?;
                    out.insert(button, mon.nickname);
                }
            }
        }
        Ok(out)
    }

    /// Every tick: the key each name entry's cursor is in, of these `MainSystem`s
    /// (`moved.Moved`).
    pub fn keys(&self, entries: &[i64]) -> Result<Words> {
        let mut out = Words::new();
        for &entry in entries {
            out.insert(
                entry,
                Word::Key(self.follow(entry, &[KEY_PARTS, 0, KEY_BUTTON])?),
            );
        }
        Ok(out)
    }

    /// Keep a cursor's button by its layout's root; the first said of one cursor is it.
    fn add(&self, out: &mut Buttons, cursor: i64, button: i64) -> Result<()> {
        if self.names.of_object(cursor)?.as_deref() != Some(CURSOR_CLASS) {
            return Ok(());
        }
        let root = self.follow(
            cursor,
            &[CURSOR_LYTWK, LYTWK_WORK, lyt::WORK_LAYOUT, lyt::LAYOUT_ROOT],
        )?;
        if root != 0 {
            out.entry(root).or_insert(button);
        }
        Ok(())
    }

    /// Each of a view's cursors and the button it is on. Python's is a generator, what its caller
    /// makes of each read before the next: `each` is called with it there.
    fn chosen(
        &self,
        view: i64,
        name: &str,
        each: &mut dyn FnMut(i64, i64) -> Result<()>,
    ) -> Result<()> {
        if let Some(choice) = self.choices.get(name) {
            let cursor = self.follow(view, choice.cursor)?;
            each(cursor, self.button(view, choice)?)?;
        } else if name == battle_moves() {
            let entry = view + MOVES + MOVE_ENTRY * self.number(view + MOVE_NUMBER, 4)?;
            let kind = i64::from(self.memory.read(entry + MOVE_KIND, 1)?[0]);
            let (mut at, mut hops) = (
                entry,
                MOVE_PANES
                    .iter()
                    .find(|&&(number, _hops)| number == kind)
                    .map(|&(_number, hops)| hops),
            );
            if self.memory.read(view + MOVE_STATE, 1)?[0] == ON_SPECIAL {
                (at, hops) = (view, Some([self.moves + SPECIAL_BUTTON, SPECIAL_PANE]));
            }
            if let Some(hops) = hops {
                let cursor = self.word(view + self.moves)?;
                each(cursor, self.layouts.parent(self.follow(at, &hops)?)?)?;
            }
        } else if name == battle_targets() {
            for number in 0..TARGET_COUNT {
                let target = self.word(view + TARGETS + 4 * number)?;
                if target != 0 {
                    let cursor = self.word(target + TARGET_CURSOR)?;
                    each(
                        cursor,
                        self.layouts.parent(self.word(target + TARGET_PANE)?)?,
                    )?;
                }
            }
        } else if party().iter().any(|party| party == name) {
            let listed = self.word(view + PARTY_LIST)?;
            let cursor = self.word(listed + PARTY_CURSOR)?;
            each(cursor, self.plate(listed)?)?;
        }
        Ok(())
    }

    /// The button a screen's number names in its table, or 0.
    fn button(&self, view: i64, choice: &Choice) -> Result<i64> {
        let at = match choice.of {
            None => view,
            Some(of) => self.word(view + of)?,
        };
        let number = self.number(at + choice.number, choice.wide)?;
        let mut hops = vec![choice.buttons + choice.each * number];
        hops.extend(choice.held);
        let pane = if at != 0 && number < MOST_BUTTONS {
            self.follow(at, &hops)?
        } else {
            0
        };
        if choice.whole || pane == 0 {
            Ok(pane)
        } else {
            self.layouts.parent(pane)
        }
    }

    /// The plate the party's cursor is on: the slot under the cursor in use, by the plate the
    /// list says it stands on.
    fn plate(&self, listed: i64) -> Result<i64> {
        let work = self.follow(listed, &[0, PARTY_WORK])?;
        let plates = self.word(listed + PARTY_PLATES)?;
        if work == 0 || plates == 0 {
            return Ok(0);
        }
        let byte = |at: i64| -> Result<i64> { Ok(i64::from(self.memory.read(at, 1)?[0])) };
        let using = byte(work + WORK_CURSOR)?;
        let slot = if using < 3 {
            byte(work + WORK_SLOTS + using)?
        } else {
            MOST_BUTTONS
        };
        if slot >= MOST_BUTTONS {
            return Ok(0);
        }
        let stands = if slot > self.word(listed + PARTY_COUNT)? {
            BUTTON_SLOT
        } else {
            byte(plates + PLATE_ENTRY * slot)?
        };
        let plate = byte(plates + PLATE_ENTRY * stands)?;
        if plate >= PLATES {
            return Ok(0);
        }
        let pane = self.word(listed + PARTY_PANES + 4 * plate)?;
        if pane != 0 {
            self.layouts.parent(pane)
        } else {
            Ok(0)
        }
    }

    /// A button's number; one below 0, none chosen, past every button.
    fn number(&self, at: i64, wide: i64) -> Result<i64> {
        let data = self.memory.read(at, wide)?;
        let number = data
            .iter()
            .rev()
            .fold(0, |number, &byte| number << 8 | i64::from(byte));
        Ok(number.min(MOST_BUTTONS))
    }

    fn word(&self, at: i64) -> Result<i64> {
        u32(&self.memory.read(at, 4)?, 0)
    }

    /// Where these pointers lead from `at`, or 0 where one does not.
    fn follow(&self, at: i64, hops: &[i64]) -> Result<i64> {
        let mut at = at;
        for &hop in hops {
            at = self.word(at + hop)?;
            if at == 0 {
                return Ok(0);
            }
        }
        Ok(at)
    }
}
