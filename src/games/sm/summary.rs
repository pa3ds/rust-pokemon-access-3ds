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
use std::collections::HashSet;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rom::Rom;
use crate::core::rtti::ClassNames;
use crate::games::common::garc::garc_files;
use crate::games::common::pokemon;
use crate::games::sm::SUN_LAYOUT;
use crate::py::{Error, Result};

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
/// Words of pa3ds's own for the categories, which Sun's text names nowhere (`words.ftl`).
pub const CATEGORY_WORDS: [&str; 3] = [
    "move-category-status",
    "move-category-physical",
    "move-category-special",
];
pub const SPECIES_MAX: i64 = 809;
/// The summary's pages: the Pokémon's stats, its first, and its memo.
pub const STATS: i64 = 0;
pub const MEMO: i64 = 1;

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
    memory: Rc<dyn Memory>,
    names: Rc<ClassNames>,
    types: Option<Types>,
    words: IndexMap<i64, String>,
    pokemon_at: i64,
    frames: RefCell<Vec<i64>>,
}

impl SummaryTypes {
    /// `SummaryTypes(memory, names, types, words)`: Sun's frame.
    pub fn new(
        memory: Rc<dyn Memory>,
        names: Rc<ClassNames>,
        types: Option<Types>,
        words: IndexMap<i64, String>,
    ) -> Self {
        SummaryTypes::with(memory, names, types, words, SUN_LAYOUT.status_pokemon)
    }

    /// `words` are the types' names by number (`TYPE_NAMES`); `pokemon_at` is where the
    /// version's frame keeps the Pokémon (`VersionLayout.status_pokemon`).
    pub fn with(
        memory: Rc<dyn Memory>,
        names: Rc<ClassNames>,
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

/// Whether the summary has just turned back to its stats, and what of its top screen the memo
/// covers, by the page its frame keeps.
pub struct Pages {
    memory: Rc<dyn Memory>,
    frame: Rc<dyn Fn() -> Result<Option<i64>>>,
    page_at: i64,
    page: Option<i64>,
    /// Screen polls since the page last turned.
    since: i64,
    /// The page it last turned from.
    before: Option<i64>,
    /// The top screen's layouts on the stats, the memo's left out.
    stats: HashSet<i64>,
    /// The top screen's layouts that came with the memo.
    memo: HashSet<i64>,
}

impl Pages {
    /// `frame` is the summary's frame while one is known; `page_at` where it keeps its page
    /// (`VersionLayout.status_page`).
    pub fn new(
        memory: Rc<dyn Memory>,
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
            stats: HashSet::new(),
            memo: HashSet::new(),
        }
    }

    /// Read the page shown while the summary is `running`, `top` its top screen's layouts;
    /// forget it otherwise. Python's `top` defaults to none.
    pub fn poll(&mut self, running: bool, top: &HashSet<i64>) -> Result<()> {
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
        match page {
            None => {
                self.stats = HashSet::new();
                self.memo = HashSet::new();
            }
            // The memo lingers a poll on the stats turned back to.
            Some(STATS) => self.stats = top.difference(&self.memo).copied().collect(),
            Some(MEMO) => {
                let came: Vec<i64> = top.difference(&self.stats).copied().collect();
                self.memo.extend(came);
            }
            Some(_) => {}
        }
        Ok(())
    }

    /// The stats' layouts while the memo is drawn over them, still on screen under it: turned
    /// to another Pokémon on the memo, they were written again and said with it (us_pc).
    pub fn covered(&self) -> HashSet<i64> {
        if self.page == Some(MEMO) {
            self.stats.clone()
        } else {
            HashSet::new()
        }
    }

    /// Whether the summary turned back from its memo to its stats a poll ago, the memo off the
    /// screen since: what the top screen shows is then heard as a page turned to. Not as it
    /// opens, its page 3 while its frame is built and then the stats (us_party).
    pub fn back(&self) -> bool {
        self.since == 1 && self.page == Some(STATS) && self.before == Some(MEMO)
    }
}
