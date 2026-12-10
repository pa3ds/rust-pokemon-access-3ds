//! The types a summary's Pokémon has, which it draws as two icons, `Icon_SkillType` both, no word on
//! them, and gen 6 names by their textures, which Sun's layouts do not give pa3ds (spike 318).
//!
//! The summary's frame keeps the Pokémon shown (spike 325, both decompiles):
//!
//! ```text
//! App::Status::StatusFrame  +0x70 -> its pml::pokepara::PokemonParam (Ultra Sun +0x74),
//!                           whose record is the party's, +0x04 pointing at it
//! ```
//!
//! the same one its lower view's +0x90 is given (`FUN_110e7858`). Read until 2026-11-29 through
//! that view at Ultra Sun's +0x88, which in Sun is a file the frame loads, so Sun's summary read no
//! Pokémon. The species' types are the ROM's, its personal data (`a/0/1/7`), 0x54 bytes a species, the
//! two types at +0x06 and +0x07, a form past the first at the index +0x1c names, +0x20 the forms
//! counted: Rowlet's 11 and 2, Grass and Flying. Their names are system text file 107, Normal at 0.
//!
//! The moves page draws each move's type as an icon of the same name, under its row's `Parts_Type`,
//! `PartsSkillPlt_00` to `_03`, beside the move's name in the row's `TextBox_00`; the Pokémon's own
//! two hang from `PartsType_00` and `_01`. Named alike by the Pokémon's types, Rowlet's Tackle was
//! said Grass and its Leafage Flying (us_party). A row's icon is named by the move its row names, as
//! moved rows keep it: the move's number by its name (system text file 113), its type the first byte
//! of its entry in the ROM's move data (`a/0/1/1`, one "WD" pack of 0x28 bytes a move), Tackle
//! Normal, Leafage Grass, Peck Flying, in Sun and Ultra Sun.
//!
//! The frame keeps its page too, 0 the stats and 1 the memo, as its own turns set it (vf15 and vf16 in
//! each decompile):
//!
//! ```text
//! App::Status::StatusFrame  +0xb5 u8 the page (Ultra Sun +0xba)
//! ```
//!
//! The memo's layout is drawn over the stats' on the top screen, the stats' left there under it, so
//! turning back took only the memo off the screen and the stats came back unsaid (us_party). Turned
//! back to, the top screen is heard as a page turned to (`Pages`), as gen 6's summary is; the memo's
//! layout is drawn afresh at each turn to it, and said as it opens.
//!
//! Bound by:
//! - ADR-0035: every read is to the byte.
//! - ADR-0043: a page is said as it is turned to, from the frame's own page.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rom::Rom;
use crate::core::rtti::ClassNames;
use crate::core::words::own;
use crate::games::common::garc::garc_files;
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::lyt as common_lyt;
use crate::games::common::pokemon;
use crate::games::common::screen::ScreenText;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::bag;
use crate::games::sm::{SPECIES_MAX, SUN_LAYOUT};
use crate::py::{self, Error, Result};

/// The summary's app, its labels built before their values as the Box's are.
pub const PROCESS: &str = "N3App6Status4ProcE";
pub const FRAME: &str = "N3App6Status11StatusFrameE";
pub const PERSONAL: &str = "a/0/1/7";
pub const TYPE_1: i64 = 0x06;
pub const TYPE_2: i64 = 0x07;
pub const FORM_INDEX: i64 = 0x1C;
pub const FORMS: i64 = 0x20;
/// System text file 107, the types' names, Normal at 0 (Sun's numbering).
pub const TYPE_NAMES: i64 = 107;
pub const TYPE_COUNT: i64 = 18;
/// The type icons' name, the Pokémon's two and each move row's; the move panel's is IconType_00.
pub const ICON: &[u8] = b"Icon_SkillType";
/// The Pokémon's type icons' parents, `_00` the first type and `_01` the second.
pub const OWN_ICON: &str = "PartsType_";
/// The moves page's rows, the first move's `_00`, and a battle's move buttons, whose type icons
/// were unsaid, "Tackle PP 35/35" where gen 6 says "Growl Normal PP 40/40" (us_battling_hau): each
/// holds its icon's `Parts_Type` and its name in its `Main`.
pub const MOVE_ROW: [&str; 2] = ["PartsSkillPlt_", "PartsSkill_"];
/// A battle's Z-Move buttons, drawn over the move buttons of their number and built as theirs
/// are, the Z-Move's name in their `TextBox_00`. A Z-Move's type is that of the move it is made
/// from, the `MOVE_ROW` button of its number: "Z-Growl" is no move's name, and Breakneck Blitz's
/// type was unsaid (sun_battle_and_z_moves).
pub const Z_MOVE_ROW: &str = "PartsZenryoku_";
/// The move's name, beside its type icon's `Parts_Type` in the row's `Null_Passive`.
pub const ROW_NAME: &str = "TextBox_00";
/// Panes climbed from a type icon to its row: Parts_Type, Null_Passive, Main, the row.
pub const ICON_DEPTH: i64 = 5;
/// System text file 113, the moves' names by number (Sun's numbering).
pub const MOVE_NAMES: i64 = 113;
pub const MOVE_DATA: &str = "a/0/1/1";
/// A move's entry's category byte, after its type and its quality: Tackle and Peck 1, Growl 0,
/// Ember and Thunderbolt 2, in Sun and Ultra Sun.
pub const MOVE_CATEGORY: i64 = 2;
/// System text file 112, the moves' descriptions by number (Sun's numbering).
pub const MOVE_DESCRIPTIONS: i64 = 112;
/// The move panel's picture of its move's category, under `Parts_SkillType` beside "Category".
pub const CATEGORY_ICON: &[u8] = b"IconType_00";
pub const CATEGORY_PARTS: &str = "Parts_SkillType";
/// The move panel's description, the panel's only word that tells its move.
pub const DESCRIPTION: &str = "Desc_01";
/// The stats page's ID No., Exp. Points and To Next Lv. with their values, on the rows the move
/// panel is drawn over, left drawn under it while it shows (us_party).
pub const UNDER_MOVE_PANEL: &str = "TexVisible";
/// Words of pa3ds's own for the categories, which Sun's text names nowhere (`words.ftl`).
pub const CATEGORY_WORDS: [&str; 3] = [
    "move-category-status",
    "move-category-physical",
    "move-category-special",
];
/// The summary's pages: the Pokémon's stats, its first, and its memo.
pub const STATS: i64 = 0;
pub const MEMO: i64 = 1;
/// The stats, HP to Speed: a level-up's panel's rows (`battle.stat_rows`), the summary's chart's.
pub const STAT_ROWS: usize = 6;
/// System text file 12's lines 19 to 24, the stats' names, HP to Speed, in Sun and Ultra Sun.
pub const STAT_NAMES: (i64, i64) = (12, 19);
/// The summary's pictures of the stats' names, in that order.
pub const STAT_PANE: &[u8] = b"ParamName_";
/// Glyphs under its label a value may stand: Exp. Points' 223 is 20 units, 1.4, under it.
pub const VALUE_BELOW: f64 = 2.5;
/// Glyphs a number may stand right of what it follows: HP's 15 is 3.3 past HP in the Box, and
/// the summary's Attack, round its chart, 4.6 past the trainer's name.
pub const NEAR: f64 = 3.5;

/// Each species' and form's two types, by the ROM's personal data, and each move's.
///
/// `Types(entries)` is `Types { entries, ..Default::default() }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Types {
    pub entries: Vec<Vec<u8>>,
    /// Each move's type, by its number.
    pub moves: Vec<i64>,
    /// Each move's category, by its number: 0 status, 1 physical, 2 special.
    pub categories: Vec<i64>,
}

/// `entry[at]`, an IndexError past its end.
fn byte(entry: &[u8], at: i64) -> Result<i64> {
    match entry.get(at as usize) {
        Some(&value) => Ok(value as i64),
        None => Err(Error::index("index out of range")),
    }
}

impl Types {
    pub fn load(rom: &Rom) -> Result<Types> {
        let files = garc_files(&rom.read(MOVE_DATA)?)?;
        let Some(pack) = files.first() else {
            return Err(Error::index("list index out of range"));
        };
        let count = if pack.get(..2) == Some(b"WD".as_slice()) {
            u16(pack, 2)?
        } else {
            0
        };
        let offsets: Vec<i64> = (0..count)
            .map(|i| u32(pack, 4 + 4 * i))
            .collect::<Result<_>>()?;
        let entries = garc_files(&rom.read(PERSONAL)?)?;
        let moves = offsets
            .iter()
            .map(|&at| byte(pack, at))
            .collect::<Result<_>>()?;
        let categories = offsets
            .iter()
            .map(|&at| byte(pack, at + MOVE_CATEGORY))
            .collect::<Result<_>>()?;
        Ok(Types {
            entries,
            moves,
            categories,
        })
    }

    /// The species' types, one where both are the same; none for a species not there. Python's
    /// `form` defaults to 0.
    pub fn of(&self, species: i64, form: i64) -> Result<Vec<i64>> {
        if !(0 < species && species < self.entries.len() as i64) {
            return Ok(Vec::new());
        }
        let mut entry = &self.entries[species as usize];
        if form != 0 && entry.len() as i64 > FORMS && form < entry[FORMS as usize] as i64 {
            let index = u16(entry, FORM_INDEX)? + form - 1;
            if 0 < index && index < self.entries.len() as i64 {
                entry = &self.entries[index as usize];
            }
        }
        let (first, second) = (byte(entry, TYPE_1)?, byte(entry, TYPE_2)?);
        Ok(if first == second {
            vec![first]
        } else {
            vec![first, second]
        })
    }
}

/// Each move's description, its lines joined as the screen reads them -> the move's category,
/// by number alike: the move panel names its move by nothing else. A description two moves of
/// other categories share names none, nor does a category past special's.
pub fn by_description(
    descriptions: &[Option<String>],
    categories: &[i64],
) -> IndexMap<String, i64> {
    let mut kinds: IndexMap<String, Vec<i64>> = IndexMap::new();
    for (line, &kind) in descriptions.iter().zip(categories) {
        let words = crate::py::split(line.as_deref().unwrap_or("")).join(" ");
        if !words.is_empty() {
            let kept = kinds.entry(words).or_default();
            if !kept.contains(&kind) {
                kept.push(kind);
            }
        }
    }
    kinds
        .into_iter()
        .filter(|(_words, kind)| kind.len() == 1 && kind[0] < CATEGORY_WORDS.len() as i64)
        .map(|(words, kind)| (words, kind[0]))
        .collect()
}

/// The words for a summary's type icons, by the Pokémon it shows.
///
/// Its frames sit in a cell: the profile tracks them, and the screen reader's naming of pictures
/// asks it for words, through one `Rc`.
pub struct SummaryTypes {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    types: Option<Types>,
    words: IndexMap<i64, String>,
    pokemon_at: i64,
    frames: RefCell<Vec<i64>>,
}

impl SummaryTypes {
    /// `SummaryTypes(memory, names, types, words)`: Sun's frame.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        types: Option<Types>,
        words: IndexMap<i64, String>,
    ) -> Self {
        SummaryTypes::with(memory, names, types, words, SUN_LAYOUT.status_pokemon)
    }

    /// `words` are the types' names by number (`TYPE_NAMES`); `pokemon_at` is where the
    /// version's frame keeps the Pokémon (`VersionLayout.status_pokemon`).
    pub fn with(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        types: Option<Types>,
        words: IndexMap<i64, String>,
        pokemon_at: i64,
    ) -> Self {
        SummaryTypes {
            memory,
            names,
            types,
            words,
            pokemon_at,
            frames: RefCell::new(Vec::new()),
        }
    }

    /// Python's `adding` defaults to False.
    pub fn track(&self, frames: impl IntoIterator<Item = i64>, adding: bool) {
        let mut kept = self.frames.borrow_mut();
        *kept = if adding {
            let fresh: Vec<i64> = frames.into_iter().filter(|f| !kept.contains(f)).collect();
            [kept.clone(), fresh].concat()
        } else {
            frames.into_iter().collect()
        };
    }

    /// What the type icon `index` from the left says: that type of the Pokémon shown.
    pub fn word(&self, index: usize) -> Result<Option<String>> {
        let shown = match &self.types {
            None => None,
            Some(_) => self.shown()?,
        };
        let (Some(shown), Some(types)) = (shown, &self.types) else {
            return Ok(None);
        };
        let types = types.of(shown.species, shown.form)?;
        Ok(match types.get(index) {
            None => None,
            Some(number) => self.words.get(number).cloned(),
        })
    }

    /// The summary's frame, while one is known.
    pub fn frame(&self) -> Result<Option<i64>> {
        let frames = self.frames.borrow().clone();
        for f in frames {
            if self.names.of_object(f)?.as_deref() == Some(FRAME) {
                return Ok(Some(f));
            }
        }
        Ok(None)
    }

    fn shown(&self) -> Result<Option<pokemon::Pokemon>> {
        let Some(frame) = self.frame()? else {
            return Ok(None);
        };
        let param = u32(&self.memory.read(frame + self.pokemon_at, 4)?, 0)?;
        if param == 0 || self.names.of_object(param)?.as_deref() != Some(pokemon::PARAM_CLASS) {
            return Ok(None);
        }
        // Its record is not its own but the party's, which its +0x04 points at.
        let record = u32(&self.memory.read(param + pokemon::PARAM_RECORD, 4)?, 0)?;
        let plain = if record != 0 {
            pokemon::decrypt(&self.memory.read(record, pokemon::RECORD_SIZE)?)
        } else {
            None
        };
        match plain {
            None => Ok(None),
            Some(plain) => pokemon::parse(&plain, SPECIES_MAX),
        }
    }
}

/// What the memo is drawn over, while it shows: the stats page's layouts, by their roots,
/// `stats_works` their works (`anchors.SunAnchors.stats_works`), and the pane the bottom
/// screen's moves and Ability hang from, which it covers with a card, its panes as shown as
/// ever (`_move_card`). The page stays drawn under the memo, its layouts its own view's, and none
/// of it is shown or heard as another Pokémon is turned to: its stats and moves were said with
/// its memo (us_pc).
pub fn under_memo(
    layouts: &Layouts,
    on_screen: &[ScreenText],
    stats_works: impl IntoIterator<Item = i64>,
) -> Result<(HashSet<i64>, Option<i64>)> {
    let works = layouts.works();
    let covered = stats_works
        .into_iter()
        .filter_map(|work| works.get(&work).copied())
        .collect();
    let bottom: Vec<ScreenText> = on_screen.iter().filter(|p| !p.top).cloned().collect();
    Ok((covered, _move_card(layouts, &bottom)?))
}

/// The pane the summary's move rows (`MOVE_ROW`) and its Ability hang from, or None.
fn _move_card(layouts: &Layouts, pieces: &[ScreenText]) -> Result<Option<i64>> {
    for piece in pieces {
        // `itertools.pairwise` over the box and its parents: each pane with the one it hangs
        // from, the next parent read before the pane's name is asked.
        let mut at = piece.r#box;
        for parent in layouts.parents(piece.r#box, MAX_DEPTH) {
            let parent = parent?;
            let name = layouts.pane_name(at)?;
            if MOVE_ROW.iter().any(|row| name.starts_with(row)) {
                return Ok(Some(parent));
            }
            at = parent;
        }
    }
    Ok(None)
}

/// The TextBoxes the move panel is drawn over, while it shows, as the moves page's cursor is
/// on a move: the stats page's ID No., Exp. Points and To Next Lv. (`UNDER_MOVE_PANEL`), left
/// drawn under it. Read with them, its rows came in among theirs, "ID No. Category Physical
/// 905706" (us_party).
pub fn under_move_panel(layouts: &Layouts, on_screen: &[ScreenText]) -> Result<HashSet<i64>> {
    let mut described = false;
    for piece in on_screen {
        if layouts.pane_name(piece.r#box)? == DESCRIPTION {
            described = true;
            break;
        }
    }
    if !described {
        return Ok(HashSet::new());
    }
    let mut under = HashSet::new();
    for piece in on_screen {
        if layouts.pane_name(piece.parent)? == UNDER_MOVE_PANEL {
            under.insert(piece.r#box);
        }
    }
    Ok(under)
}

/// Whether the summary has just turned back to its stats, or shows its memo, by the page its
/// frame keeps.
pub struct Pages {
    memory: Arc<dyn Memory>,
    frame: Rc<dyn Fn() -> Result<Option<i64>>>,
    page_at: i64,
    page: Option<i64>,
    /// Screen polls since the page last turned.
    since: i64,
    /// The page it last turned from.
    before: Option<i64>,
}

impl Pages {
    /// `frame` is the summary's frame while one is known; `page_at` where it keeps its page
    /// (`VersionLayout.status_page`).
    pub fn new(
        memory: Arc<dyn Memory>,
        frame: Rc<dyn Fn() -> Result<Option<i64>>>,
        page_at: i64,
    ) -> Self {
        Pages {
            memory,
            frame,
            page_at,
            page: None,
            since: 2,
            before: None,
        }
    }

    /// Read the page shown while the summary is `running`; forget it otherwise.
    pub fn poll(&mut self, running: bool) -> Result<()> {
        let frame = if running { (self.frame)()? } else { None };
        let page = match frame {
            None => None,
            Some(frame) => Some(i64::from(self.memory.read(frame + self.page_at, 1)?[0])),
        };
        self.since += 1;
        if let (Some(page), Some(was)) = (page, self.page)
            && page != was
        {
            self.since = 0;
            self.before = Some(was);
        }
        self.page = page;
        Ok(())
    }

    /// Whether the memo is shown. The game draws it over the stats page, which stays drawn
    /// under it, and turns the bottom screen's card over the moves (both decompiles: the frame's
    /// page turned to 1 shows its `UpperMemoDraw` and plays the `LowerMainDraw`'s two animations,
    /// and nothing hides the stats' draw): turned to another Pokémon on the memo, its stats and
    /// moves were written again and said with it (us_pc).
    pub fn memo(&self) -> bool {
        self.page == Some(MEMO)
    }

    /// Whether the summary turned back from its memo to its stats a poll ago, the memo off the
    /// screen since: what the top screen shows is then heard as a page turned to. Not as it
    /// opens, its page 3 while its frame is built and then the stats (us_party).
    pub fn back(&self) -> bool {
        self.since == 1 && self.page == Some(STATS) && self.before == Some(MEMO)
    }
}

/// `name.rstrip(b"\0")`.
fn rstrip_nul(name: &[u8]) -> &[u8] {
    let end = name
        .iter()
        .rposition(|&byte| byte != 0)
        .map_or(0, |at| at + 1);
    &name[..end]
}

/// The words for what the summary, a move panel and a TM draw as pictures, which Sun names in
/// no words: a type icon by the Pokémon's types or by its move's, a move's category by the
/// description beside it, in words of pa3ds's own, and the stats' names by the game's own.
pub struct Pictures {
    layouts: Rc<Layouts>,
    text_of: Rc<dyn Fn(i64) -> Result<String>>,
    text: Option<Rc<SunText>>,
    shown: Rc<SummaryTypes>,
    /// The game's names for the stats, HP to Speed, where its text is read.
    pub stat_names: Vec<String>,
    /// Each move's name -> its type's, for the moves page's icons.
    move_types: HashMap<String, String>,
    /// Each move's description, as the screen reads it -> its category.
    described: IndexMap<String, i64>,
}

impl Pictures {
    /// `text_of` reads a TextBox's words as the screen reads them; `shown` names the types of
    /// the Pokémon the summary shows.
    pub fn new(
        layouts: Rc<Layouts>,
        text_of: Rc<dyn Fn(i64) -> Result<String>>,
        text: Option<Rc<SunText>>,
        types: Option<&Types>,
        shown: Rc<SummaryTypes>,
    ) -> Self {
        let stat_names: Vec<String> = match &text {
            None => Vec::new(),
            Some(text) => (0..STAT_ROWS as i64)
                .filter_map(|i| text.line(STAT_NAMES.0, STAT_NAMES.1 + i))
                .filter(|name| !name.is_empty())
                .collect(),
        };
        let move_types: HashMap<String, String> = match (&text, types) {
            (Some(text), Some(types)) => types
                .moves
                .iter()
                .enumerate()
                .filter_map(|(number, &kind)| {
                    let r#move = text
                        .line(MOVE_NAMES, number as i64)
                        .filter(|r#move| !r#move.is_empty())?;
                    let word = text
                        .line(TYPE_NAMES, kind)
                        .filter(|word| !word.is_empty())?;
                    Some((r#move, word))
                })
                .collect(),
            _ => HashMap::new(),
        };
        let described: IndexMap<String, i64> = match (&text, types) {
            (Some(text), Some(types)) => by_description(
                &(0..types.categories.len() as i64)
                    .map(|number| text.line(MOVE_DESCRIPTIONS, number))
                    .collect::<Vec<_>>(),
                &types.categories,
            ),
            _ => IndexMap::new(),
        };
        Pictures {
            layouts,
            text_of,
            text,
            shown,
            stat_names,
            move_types,
            described,
        }
    }

    /// What the picture `pane` shows, in words, or None where it is none of these.
    pub fn name(&self, pane: i64) -> Result<Option<String>> {
        let name = self.layouts.name(pane)?;
        let name = rstrip_nul(&name);
        let parent = self.layouts.parent(pane)?;
        let held = if parent != 0 {
            self.layouts.pane_name(parent)?
        } else {
            String::new()
        };
        if name == ICON {
            // The Pokémon's two icons and each move row's share a name, each told by the pane it
            // hangs from: `PartsType_01` its second type, a `PartsSkillPlt_` row its move's.
            if let Some(r#move) = self.move_name(pane)? {
                return Ok(self.move_types.get(&(self.text_of)(r#move)?).cloned());
            }
            if held == bag::TM_TYPE {
                // The Bag's TM, its move named after its number, "TM01 Work Up" (us_party).
                for words in self.layout_words(pane)? {
                    let after = words.split_once(' ').map_or("", |(_, after)| after);
                    if let Some(word) = self.move_types.get(after)
                        && !word.is_empty()
                    {
                        return Ok(Some(word.clone()));
                    }
                }
                return Ok(None);
            }
            for at in self.layouts.parents(pane, ICON_DEPTH) {
                let held = self.layouts.pane_name(at?)?;
                let tail: String = held
                    .chars()
                    .skip(held.chars().count().saturating_sub(2))
                    .collect();
                if held.starts_with(OWN_ICON)
                    && !tail.is_empty()
                    && tail.chars().all(|c| c.is_ascii_digit())
                {
                    let index: usize = tail.parse().unwrap_or_default();
                    return self.shown.word(index);
                }
            }
            return Ok(None);
        }
        if name == CATEGORY_ICON {
            // The move panel's category: its move is told by the description beside it.
            if held == bag::TM_CATEGORY {
                // The Bag's TM, told by its move's description on its screen (us_party).
                let kind = self
                    .layout_words(pane)?
                    .into_iter()
                    .find_map(|words| self.described.get(&words).copied());
                return Ok(kind.map(|kind| own(CATEGORY_WORDS[kind as usize], &[])));
            }
            if parent == 0 || held != CATEGORY_PARTS {
                return Ok(None);
            }
            let panel = self.layouts.parent(parent)?;
            let beside = match self.layouts.placement(pane)? {
                Some(r#where) if panel != 0 => self.layouts.children(r#where.root, panel),
                _ => Vec::new(),
            };
            let mut words = String::new();
            for r#box in beside {
                if self.layouts.pane_name(r#box)? == DESCRIPTION {
                    words = (self.text_of)(r#box)?;
                    break;
                }
            }
            return Ok(self
                .described
                .get(&words)
                .map(|&kind| own(CATEGORY_WORDS[kind as usize], &[])));
        }
        // The summary draws its stats' names as pictures, ParamName_00 to _05, in the order of
        // the game's own names for them (spike 318).
        let tail = py::slice_from(name, -2);
        let Some(text) = &self.text else {
            return Ok(None);
        };
        if !name.starts_with(STAT_PANE) || tail.is_empty() || !tail.iter().all(u8::is_ascii_digit) {
            return Ok(None);
        }
        let index = tail
            .iter()
            .fold(0, |number, digit| number * 10 + i64::from(digit - b'0'));
        Ok(if index < STAT_ROWS as i64 {
            text.line(STAT_NAMES.0, STAT_NAMES.1 + index)
        } else {
            None
        })
    }

    /// The move panel's category one of the panel's words: hung from a pane of its own, it
    /// was left out of a move's details where it had not changed, the first move from Tackle to
    /// Leafage said with no category. So is a Bag's TM's type, read apart before its panel,
    /// "Normal, TYPE POWER —" (us_party).
    pub fn reworded(&self, found: IndexMap<i64, ScreenText>) -> Result<IndexMap<i64, ScreenText>> {
        let own_pane = |r#box: i64, piece: &ScreenText| -> Result<bool> {
            let name = self.layouts.name(r#box)?;
            let name = rstrip_nul(&name);
            Ok(piece.picture
                && (name == CATEGORY_ICON
                    || (name == ICON && self.layouts.pane_name(piece.parent)? == bag::TM_TYPE)))
        };
        let mut out: IndexMap<i64, ScreenText> = IndexMap::new();
        for (r#box, piece) in found {
            let piece = if own_pane(r#box, &piece)? {
                let parent = self.layouts.parent(piece.parent)?;
                ScreenText {
                    parent: if parent != 0 { parent } else { piece.parent },
                    ..piece
                }
            } else {
                piece
            };
            out.insert(r#box, piece);
        }
        Ok(out)
    }

    /// The TextBox naming the move of the move row (`MOVE_ROW`) a pane hangs under, a Z-Move
    /// button's the move it is made from (`Z_MOVE_ROW`), or None.
    pub fn move_name(&self, pane: i64) -> Result<Option<i64>> {
        let mut climbed = vec![pane];
        for at in self.layouts.parents(pane, ICON_DEPTH) {
            let at = at?;
            climbed.push(at);
            let held = self.layouts.pane_name(at)?;
            if let Some(number) = held.strip_prefix(Z_MOVE_ROW) {
                let icon = self.icon_of(pane, &format!("{}{number}", MOVE_ROW[1]))?;
                return match icon {
                    None => Ok(None),
                    Some(icon) => self.move_name(icon),
                };
            }
            if MOVE_ROW.iter().any(|row| held.starts_with(row)) && climbed.len() > 3 {
                let row = match self.layouts.placement(pane)? {
                    None => Vec::new(),
                    Some(r#where) => self.layouts.children(r#where.root, climbed[2]),
                };
                for r#box in row {
                    if self.layouts.pane_name(r#box)? == ROW_NAME {
                        return Ok(Some(r#box));
                    }
                }
                return Ok(None);
            }
        }
        Ok(None)
    }

    /// The type icon of the one row named `row` in `pane`'s layout, or None.
    fn icon_of(&self, pane: i64, row: &str) -> Result<Option<i64>> {
        let r#where = self.layouts.placement(pane)?;
        let named = match &r#where {
            None => IndexMap::new(),
            Some(r#where) => self.layouts.named(r#where.root),
        };
        let rows: Vec<i64> = named
            .iter()
            .filter(|(_at, name)| name.as_str() == row)
            .map(|(&at, _name)| at)
            .collect();
        let Some(r#where) = r#where else {
            return Ok(None);
        };
        if rows.len() != 1 {
            return Ok(None);
        }
        let mut below = rows;
        for _ in 0..ICON_DEPTH {
            below = below
                .iter()
                .flat_map(|&at| self.layouts.children(r#where.root, at))
                .collect();
            if let Some(&icon) = below
                .iter()
                .find(|at| named.get(*at).is_some_and(|name| name.as_bytes() == ICON))
                && icon != 0
            {
                return Ok(Some(icon));
            }
        }
        Ok(None)
    }

    /// The words of every TextBox in the pane's layout, each as the screen reads it.
    fn layout_words(&self, pane: i64) -> Result<Vec<String>> {
        let Some(r#where) = self.layouts.placement(pane)? else {
            return Ok(Vec::new());
        };
        let mut out: Vec<String> = Vec::new();
        for (r#box, kind) in self.layouts.tree(r#where.root) {
            if kind == common_lyt::TEXTBOX_CLASS {
                out.push(py::split(&(self.text_of)(r#box)?).join(" "));
            }
        }
        Ok(out)
    }
}

/// The summary's stats round its chart read as one line in the game's order, each name with
/// its number: "HP 9/24, Attack 13, Defense 10, Sp. Atk 13, Sp. Def 12, Speed 11". The names are
/// pictures (`STAT_PANE`), two side by side read as one, "Sp. Atk/Attack", each a row above or
/// below its number, and the numbers were said bare, "9/24 13 13 12 10 11" (Ultra Sun, spike 318).
/// `names` are the game's names for the stats, HP to Speed; `texts` as they are where the chart
/// is not all there. The chart is read from `on_screen` where given, and any of its pieces in
/// `texts` brings the whole line: the summary turned to another Pokémon writes its numbers
/// alone, said bare again, "24/24 16 12 22 12 20" (heard in play).
pub fn chart_stats(
    texts: &[ScreenText],
    names: &[String],
    on_screen: Option<&[ScreenText]>,
) -> Vec<ScreenText> {
    let chart = on_screen.unwrap_or(texts);
    // (its name, x, row, the picture)
    let mut placed: Vec<(String, f64, f64, &ScreenText)> = Vec::new();
    for piece in chart {
        if !piece.picture {
            continue;
        }
        let parts: Vec<&str> = piece.text.split('/').collect();
        if !parts
            .iter()
            .all(|part| names.iter().any(|name| name == part))
        {
            continue;
        }
        let width = (piece.right - piece.left) / parts.len() as f64;
        for (i, part) in parts.iter().enumerate() {
            placed.push((
                part.to_string(),
                piece.left + width * (i as f64 + 0.5),
                piece.row,
                piece,
            ));
        }
    }
    let mut placed_names: Vec<&String> = placed.iter().map(|p| &p.0).collect();
    placed_names.sort();
    let mut wanted: Vec<&String> = names.iter().collect();
    wanted.sort();
    if placed_names != wanted {
        return texts.to_vec();
    }
    let root = placed[0].3.root;
    let texts_here: Vec<&ScreenText> = chart.iter().filter(|piece| piece.root == root).collect();
    let numbers: Vec<&ScreenText> = texts_here
        .iter()
        .copied()
        .filter(|piece| !piece.picture && py::isdigit(&piece.text))
        .collect();
    let mut used: HashSet<i64> = HashSet::new();
    let mut said: Vec<String> = Vec::new();
    let mut heads: Vec<&ScreenText> = Vec::new();
    for name in names {
        let (_name, x, row, _piece) = placed
            .iter()
            .find(|p| &p.0 == name)
            .expect("every name placed");
        let free: Vec<&ScreenText> = numbers
            .iter()
            .copied()
            .filter(|n| !used.contains(&n.r#box))
            .collect();
        if free.is_empty() {
            return texts.to_vec();
        }
        // `min(free, key=hypot(...))`: the first of equals.
        let key = |n: &ScreenText| py::hypot((n.left + n.right) / 2.0 - x, n.row - row);
        let mut head = free[0];
        for &n in &free[1..] {
            if key(n) < key(head) {
                head = n;
            }
        }
        // A number and what is drawn just right of it on its row: HP's "/" and its maximum.
        let mut value: Vec<&ScreenText> = vec![head];
        for piece in py::sorted_by_lt(texts_here.clone(), |a, b| a.left < b.left) {
            let last = value[value.len() - 1];
            if !std::ptr::eq(piece, last)
                && !piece.picture
                && !used.contains(&piece.r#box)
                && (piece.row - head.row).abs() < head.glyph / 2.0
                && 0.0 <= piece.left - last.right
                && piece.left - last.right < head.glyph
                && !piece.text.chars().any(py::is_alpha)
            {
                value.push(piece);
            }
        }
        used.extend(value.iter().map(|p| p.r#box));
        heads.push(head);
        let joined: String = value.iter().map(|p| p.text.as_str()).collect();
        said.push(format!("{name} {joined}"));
    }
    let pictures: HashSet<i64> = placed.iter().map(|p| p.3.r#box).collect();
    let Some(first) = texts
        .iter()
        .find(|piece| pictures.contains(&piece.r#box))
        .or_else(|| texts.iter().find(|piece| used.contains(&piece.r#box)))
    else {
        return texts.to_vec();
    };
    // Said where HP's number stands, among the numbers, which a page rewritten says: where its
    // label stands, it hung from the page's own pane with the move panel drawn over the stats,
    // and was read in among that panel's rows (us_party).
    let line = ScreenText {
        text: said.join(", "),
        changed: first.changed,
        returned: first.returned,
        with_layout: first.with_layout,
        ..heads[0].clone()
    };
    texts
        .iter()
        .filter(|piece| {
            std::ptr::eq(*piece, first)
                || (!used.contains(&piece.r#box) && !pictures.contains(&piece.r#box))
        })
        .map(|piece| {
            if std::ptr::eq(piece, first) {
                line.clone()
            } else {
                piece.clone()
            }
        })
        .collect()
}

/// Each move row's type icon read straight after its move's name, which `move_of` gives for a
/// picture under a move row. Drawn under the name, it stands on the row of the Pokémon's name
/// across the page, and was read after that: "Dart Normal L9 Tackle PP35/35" (us_party).
pub fn types_after_moves(
    texts: &[ScreenText],
    move_of: impl Fn(i64) -> Result<Option<i64>>,
) -> Result<Vec<ScreenText>> {
    let boxes: HashSet<i64> = texts.iter().map(|text| text.r#box).collect();
    let mut out: Vec<ScreenText> = Vec::new();
    for text in texts {
        let name = if text.picture && text.follows == 0 {
            move_of(text.r#box)?
        } else {
            None
        };
        out.push(match name {
            Some(name) if boxes.contains(&name) => ScreenText {
                follows: name,
                ..text.clone()
            },
            _ => text.clone(),
        });
    }
    Ok(out)
}

/// Each piece read straight after the one left of it on its row (`ScreenText.follows`): the
/// PC Box's summary builds its labels first and its values after, and read them so, "Name Type OT
/// Rowlet rewq HP Attack ... 15/33 13 14" (spike 318).
pub fn labelled_rows(texts: &[ScreenText]) -> Vec<ScreenText> {
    let left_of = |piece: &ScreenText| -> Option<&ScreenText> {
        // `max(row, key=left, default=None)`: the first of equals.
        let mut best: Option<&ScreenText> = None;
        for other in texts {
            if other.root == piece.root
                && other.glyph > 0.0
                && piece.glyph > 0.0
                && other.left < piece.left
                && (other.row - piece.row).abs() < piece.glyph / 2.0
                && best.is_none_or(|best| other.left > best.left)
            {
                best = Some(other);
            }
        }
        best
    };
    let worded = |piece: &ScreenText| piece.text.chars().any(py::is_alpha);

    // A value follows its label, a word of its own group, and a number or a "/" what stands just
    // left of it: HP's 15 and 33 are a group of their own. The moves, a group each, beside Timid
    // and Overgrow, Sp. Atk right of Defense's 14, and the summary's stats round their chart, far
    // right of its labels, are read where they were built.
    //
    // The label just over a number with nothing left of it, where that label has nothing
    // right of it: the summary draws Exp. Points' and To Next Lv.'s on the rows under them.
    let above = |piece: &ScreenText| -> Option<&ScreenText> {
        // `min(over, key=..., default=None)`: the first of equals.
        let mut best: Option<&ScreenText> = None;
        for other in texts {
            if other.root == piece.root
                && worded(other)
                && other.left < piece.left
                && left_of(other).is_none()
                && 0.0 < other.row - piece.row
                && other.row - piece.row < VALUE_BELOW * piece.glyph
                && !texts
                    .iter()
                    .any(|value| left_of(value).is_some_and(|left| std::ptr::eq(left, other)))
                && best.is_none_or(|best| other.row - piece.row < best.row - piece.row)
            {
                best = Some(other);
            }
        }
        best
    };

    let mut out: Vec<ScreenText> = Vec::new();
    for piece in texts {
        let before = if piece.follows != 0 {
            None
        } else {
            left_of(piece)
        };
        match before {
            Some(before)
                if (worded(piece) && worded(before) && before.parent == piece.parent)
                    // A picture of words, the summary's types, beside a label of another group.
                    || (piece.picture
                        && worded(before)
                        && (before.picture || left_of(before).is_none()))
                    || (!worded(piece)
                        && (before.parent == piece.parent
                            || piece.left - before.right < NEAR * piece.glyph)) =>
            {
                out.push(ScreenText {
                    follows: before.r#box,
                    ..piece.clone()
                });
                continue;
            }
            _ => {}
        }
        if before.is_none()
            && piece.follows == 0
            && py::isdigit(&piece.text)
            && let Some(over) = above(piece)
        {
            out.push(ScreenText {
                follows: over.r#box,
                ..piece.clone()
            });
        } else {
            out.push(piece.clone());
        }
    }
    out
}
