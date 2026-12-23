//! Pokémon Refresh: the Pokémon petted, fed Poké Beans and groomed on the bottom screen.
//!
//! It is Pokémon-Amie's petting over again, and what it shares with that is `common.petting`'s: the
//! stylus the arrows move, the parts' names and the sentences for what the Pokémon does. This is
//! where Sun and Ultra Sun keep it, the same in both (both decompiles, and live in Sun, spike 363):
//!
//! ```text
//! view       `App::Kawaigari::KawaigariUIManager`    +0x84 -> the frame
//!            +0xd4 which buttons are up (`AWAY` to `TRAY`)
//! frame      +0x00 -> what it was opened with, whose +0x10 -> the Pokémon's `PokemonParam`
//!            +0x40 the Pokémon's brain, in place    +0x7f0 the tool in use, -1 for none
//!            +0xa10 -> its renderer    +0x11d4 the kind of the bean taken out
//!            +0x11dc the 15 kinds of bean the player has, u32 each, -1 ending them
//!            +0x1218 how many of each, u8    +0x1228 the first one shown
//!            +0x1250 -> what is wrong with the Pokémon, 8 objects at most, 0 for none
//! brain      +0x0c its state, +0x10 the state's part, +0x14 the step of that (`LOVES`)
//!            +0x34 1 once the hand it holds up has been touched    +0x74 the animation it plays,
//!            by its number in the model's list    +0xb0 its species    +0xb4 its form
//!            +0xb8 Affection    +0xbc Enjoyment    +0xc0 Fullness    +0xcc bites taken
//! renderer   +0x150 its projection, 4 by 4, and +0x190 its view, 3 by 4, f32, row by row
//!            +0x828 -> its pipeline, whose +0x250 says which of the two buffers from +0x254 was
//!            drawn last    +0x848 u8 which screen a big Pokémon is on (`ON_TOP`)
//! buffer     +0x24000 the picture of parts: column x from +x * 0x300, its 240 pixels from the
//!            screen's bottom up, 3 bytes each, the last the part's number, 0 or 0xff off the
//!            Pokémon
//! trouble    +0x04 -> its model, whose +0x04 and +0x10, three f32 each, add up to where it is
//!            +0x28 2 while it is there, 3 once it is gone    +0xa4 an ailment's kind (`AILMENTS`)
//! ```
//!
//! The GPU draws the picture: reading it flushes it from the GPU's copy, right only from its own
//! first byte on, so four bytes there are read first and then its columns. Read from its buffer's
//! start, it hung the emulator.
//!
//! **Petting** raises Enjoyment here, where in Amie it takes from it, and gives Affection until
//! Enjoyment is full.
//!
//! **Feeding** is a drag: a bean pressed in the bar at the top of the screen and pulled below y 64
//! is taken out, eaten where it is held at the Pokémon's mouth, and used up wherever it is let go
//! but in the top left corner, before a bite of it is gone (`PUT_BACK`). So with a bean picked up
//! touch mode offers the Pokémon's mouth and that corner, and nothing else.
//!
//! **Grooming** is a drag too: a tool pressed on its tray and pulled below y 64 is in use until let
//! go, and rubbed over what it is for wears that away, about 4 s a clump. What is on the Pokémon is
//! drawn and never named, so it is named here, and not which tool it wants, which the game leaves
//! the player to find out. Each clump is offered where the camera shows it, with the part of the
//! Pokémon it is on, and the press follows it as the Pokémon moves, never lifting between two. The
//! dryer blows on what is `BLOWN` pixels left of it.
//!
//! Left alone 30 s, the Pokémon dozes off, falls asleep, and Refresh closes by itself.
//!
//! **It may open with the Pokémon asleep**, as it does on one with Enjoyment and Fullness both 150
//! or more, or with its back turned, and its buttons, Back too, stay away until it is touched
//! (`WAITING`). So touch mode offers to beckon it, as in Amie.
//!
//! **Choosing another** is a screen of its own, `CHOICE`, where the game draws the chosen one's
//! three numbers as five pictures each, and a soiled Pokémon for one that is dirty or ill
//! (`choosing`).
//!
//! Bound by:
//! - ADR-0009: petting, feeding and grooming are the player's own drags, on what touch mode has
//!   named.
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.
//! - ADR-0036: what is drawn and never named is said in a word of pa3ds's own, out of a data file.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u32};
use crate::core::clips::sum;
use crate::core::heaps::ReadEach;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::speech::Category;
use crate::core::words::own;
use crate::games::common::layout::Layouts;
use crate::games::common::petting::{
    ASLEEP, DOZING, LAST_BITE, METER, METER_FULL, MOTIONS, MOUTH, NEXT_BITE, Pet, Petted, form_word,
};
use crate::games::common::pokemon;
use crate::games::common::screen::ScreenText;
use crate::games::common::stylus::{
    BLANK, COLUMN, HAND_RAISED, LOOK, OFF_PICTURE, Picture, RUB_REACH,
};
use crate::games::common::touch::{HEIGHT, Target, Touching, WIDTH};
use crate::games::sm::SPECIES_MAX;
use crate::games::sm::heaps::readable;
use crate::games::sm::pelago::{KINDS_OF, Line};
use crate::py::{self, PySet, Result};

pub const PROCESS: &str = "N3App9Kawaigari13KawaigariProcE";
pub const VIEW: &str = "N3App9Kawaigari18KawaigariUIManagerE";
/// The app another Pokémon is chosen in.
pub const CHOICE: &str = "N3App10PokeParure18ParurePokeListProcE";
// On its screen the name of the Pokémon chosen, and the picture of a soiled one.
pub const CHOSEN: &str = "PokeName";
pub const NEEDS_CARE: &str = "StainIcon";
/// Its three labels, each with the picture of its row empty, hidden for an Egg, and what the
/// pictures over that are called, one drawn for each fifth of the row that is filled.
pub const ROWS: [(&str, (&str, &str)); 3] = [
    ("Param_00", ("BGParam_00", "NakayoshiIcon_")),
    ("Param_01", ("BGParam_01", "ManpukuIcon_")),
    ("Param_02", ("BGParam_02", "NadenadeIcon_")),
];
pub const FRAME: i64 = 0x84;
pub const MODE: i64 = 0xD4;
// Which buttons the view has up: none, its own, the bar of beans, or the tray of tools.
pub const AWAY: i64 = 0;
pub const MAIN: i64 = 1;
pub const BAR: i64 = 2;
pub const TRAY: i64 = 3;
pub const PARAM: i64 = 0x10;
pub const BRAIN: i64 = 0x40;
pub const TOOL: i64 = 0x7F0;
pub const RENDERER: i64 = 0xA10;
pub const BEAN: i64 = 0x11D4;
pub const KINDS: i64 = 0x11DC;
pub const COUNTS: i64 = 0x1218;
pub const FIRST: i64 = 0x1228;
pub const TROUBLES: i64 = 0x1250;
pub const STATE: i64 = 0x0C;
pub const PART: i64 = 0x10;
pub const STEP: i64 = 0x14;
pub const FIVED: i64 = 0x34;
pub const MOTION: i64 = 0x74;
pub const SPECIES: i64 = 0xB0;
pub const FORM: i64 = 0xB4;
pub const AFFECTION: i64 = 0xB8;
pub const ENJOYMENT: i64 = 0xBC;
pub const FULLNESS: i64 = 0xC0;
pub const BITES: i64 = 0xCC;
pub const NONE: i64 = 0xFFFFFFFF;

pub const PROJECTION: i64 = 0x150;
pub const LOOKED: i64 = 0x190;
pub const PIPELINE: i64 = 0x828;
pub const SCREEN: i64 = 0x848;
pub const WHICH: i64 = 0x250;
pub const BUFFERS: i64 = 0x254;
pub const PICTURE: i64 = 0x24000;
pub const NARROW: i64 = 0x300;
// Where a Pokémon too big for the bottom screen is: between the two it is moving, and 0 is any
// other Pokémon's.
pub const ON_TOP: i64 = 1;
pub const ON_BOTTOM: i64 = 3;

// The brain's states.
pub const IDLE: i64 = 2;
pub const ARRIVING: i64 = 3;
pub const PETTED: i64 = 4;
pub const FEEDING: i64 = 5;
pub const GROOMING: i64 = 6;
pub const UNWELL: i64 = 7;
pub const BACK_TURNED: i64 = 8;
pub const NODDING_OFF: i64 = 9;
pub const SLEEPING: i64 = 10;
pub const LOOKING_ABOUT: i64 = 11;
/// The parts of arriving that end on a touch anywhere on the bottom screen: nodding off on one, its
/// back turned or fast asleep on a second within half a second of the first's end, and looking
/// about, which alone ends by itself too, in 9 s (both decompiles). A `frozenset` in Python, only
/// ever tested for membership.
pub const WAITING: [i64; 4] = [BACK_TURNED, NODDING_OFF, SLEEPING, LOOKING_ABOUT];
/// How long a beckon presses here: another while it lasts lets go and presses again, so two taps up
/// to 1.5 s apart turn a Pokémon round. Of Amie's 0.4 s, two a second apart came too late (live).
pub const BECKON_SECONDS: f64 = 1.0;
/// The states Refresh closes in: 10 on Back, and by itself once the Pokémon has dozed off. A
/// `frozenset` in Python, only ever tested for membership.
pub const CLOSING: [i64; 3] = [8, 10, 11];
/// The steps of a press held off the Pokémon in which it holds its hand up.
pub const HELD_UP: std::ops::Range<i64> = 100..103;
/// The step of eating from which the last bite of a bean is gone.
pub const EATEN: i64 = 99;
/// The part of feeding in which no bean is out yet.
pub const BAR_OPEN: i64 = 9;
/// What the Pokémon is doing, by its state and the state's part, as the number of the love command
/// Amie does the same by (`petting.MOODS`).
pub const LOVES: [((i64, i64), i64); 14] = [
    ((IDLE, 3), 22),
    ((IDLE, 4), 8),
    ((FEEDING, 1), 17),
    ((FEEDING, 3), 16),
    ((FEEDING, 4), 14),
    ((FEEDING, 5), 14),
    ((FEEDING, 6), 20),
    ((FEEDING, 7), NEXT_BITE),
    ((FEEDING, 8), NEXT_BITE),
    ((FEEDING, BAR_OPEN), 0),
    ((GROOMING, 2), 0),
    ((ARRIVING, BACK_TURNED), 7),
    ((ARRIVING, NODDING_OFF), DOZING),
    ((ARRIVING, SLEEPING), ASLEEP),
];
/// The same by the state alone, for any part not in `LOVES`.
pub const STATES: [(i64, i64); 3] = [(IDLE, 0), (UNWELL, 0), (ARRIVING, 1)];

/// How far across the six beans the bar shows are.
pub const SLOTS: [i64; 6] = [76, 118, 160, 202, 244, 286];
/// How far down they are, above y 64, where a drag across scrolls the bar by 44 pixels a bean.
pub const ROW: i64 = 30;
/// How long a bean or a tool is pressed before it is carried off: the game takes a bean out of the
/// bar once it has been pressed four ticks, still or on the bean, where a drag across scrolls (Sun's
/// decompile).
pub const REST: f64 = 0.2;
pub const SCROLL: ((i64, i64), (i64, i64)) = ((80, ROW), (280, ROW));
/// The slide that scrolls the bar by five beans, half of it standing still at its end.
pub const SCROLL_SECONDS: f64 = 0.6;
/// Where a bean no bite is gone of is let go of to go back: both ways below 50.
pub const PUT_BACK: (i64, i64) = (25, 25);
/// What the seven beans of a kind are drawn in, by their number.
pub const COLOURS: [&str; 7] = ["red", "blue", "sky", "green", "yellow", "purple", "orange"];

// The tools, by their numbers.
pub const MEDICINE: i64 = 0;
pub const COMB: i64 = 1;
pub const TOWEL: i64 = 2;
pub const BRUSH: i64 = 3;
pub const DRYER: i64 = 4;
/// Where each tool lies on its tray.
pub const TOOLS: [(i64, i64); 5] = [(31, 23), (80, 23), (131, 23), (180, 23), (225, 22)];
/// Each tool's line of `WORDS`: its name, and under it what it does.
pub const TOOL_LINES: [i64; 5] = [11, 12, 14, 13, 15];
// The system text file of Refresh's words, and its lines for the Pokémon's three numbers.
pub const WORDS: i64 = 75;
pub const NUMBERS: [i64; 3] = [3, 4, 5];
/// What stands round a tool's name in some languages.
pub const QUOTES: &str = " :「」“”＜＞";
pub const BLOWN: i64 = 44;
/// What a clump on the Pokémon is, by its class, as the messages name it.
pub const DIRT: [(&str, &str); 4] = [
    ("N3App9Kawaigari19KawaigariHairObjectE", "hair"),
    ("N3App9Kawaigari19KawaigariDirtObjectE", "mud"),
    ("N3App9Kawaigari19KawaigariDustObjectE", "dust"),
    ("N3App9Kawaigari20KawaigariWaterObjectE", "water"),
];
pub const SICK: &str = "N3App9Kawaigari25KawaigariSickStatusObjectE";
/// An ailment by its kind, drawn over the whole Pokémon.
pub const AILMENTS: [(i64, &str); 5] = [
    (0x0D, "burn"),
    (0x0E, "freeze"),
    (0x0F, "paralysis"),
    (0x10, "poison"),
    (0x11, "sleep"),
];
pub const GONE: i64 = 3;
pub const MOST_TROUBLES: i64 = 8;

// The panes Refresh's targets stand in for in touch mode, which no pane is at: two ways to scroll,
// fifteen kinds of bean, five tools and eight troubles.
pub const MOUTH_TARGET: i64 = 1;
pub const BACK_TARGET: i64 = 4;
pub const SCROLL_TARGET: i64 = 5;
pub const BEAN_TARGET: i64 = 0x10;
pub const TOOL_TARGET: i64 = 0x20;
pub const TROUBLE_TARGET: i64 = 0x30;
/// What the log calls what is wrong with the Pokémon.
pub const LOG: &str = "refresh";
/// The most hearts seen at once, however much Affection rose (both decompiles).
pub const MOST_HEARTS: i64 = 5;

pub type Vector = (f64, f64, f64);
/// Many reads at once, as (where, how long).
pub type Reads = ReadEach;

/// What a table of pairs keeps for a key, as a dict's `get`.
fn of<K: PartialEq, V: Copy>(table: &[(K, V)], key: &K) -> Option<V> {
    table
        .iter()
        .find(|(known, _)| known == key)
        .map(|&(_, value)| value)
}

/// `ALIKE`, by species and number: a form said in the messages by another's word: a totem by the
/// Alolan form it is, Zygarde's other 10% Forme, Minior's cores by the first, and Pikachu in any of
/// its caps, whose numbers are Pikachu Rock Star's and the other costumes' in Amie.
fn alike(species: i64, form: i64) -> Option<&'static str> {
    match (species, form) {
        (20 | 105 | 718, 2) => Some("1"),
        (25, 1..8) => Some("cap"),
        (774, 8..14) => Some("7"),
        _ => None,
    }
}

/// Something wrong with the Pokémon: a clump of something on it, or an ailment.
#[derive(Debug, Clone, PartialEq)]
pub struct Trouble {
    pub pane: i64,
    /// Its word's end, of `DIRT` or `AILMENTS`.
    pub what: &'static str,
    pub ailment: bool,
    /// Where it is in the scene, for a clump.
    pub place: Vector,
}

/// Which of two buffers the picture of parts was drawn in last, and where each is.
type Buffers = (i64, [i64; 2]);

/// The first bean the bar shows, and every one the player has: its kind, and how many.
type Beans = (i64, Vec<(i64, i64)>);

/// `functools.cached_property`: the value kept once it is worked out; an error keeps nothing.
fn once<T>(cell: &OnceCell<T>, work: impl FnOnce() -> Result<T>) -> Result<&T> {
    if let Some(value) = cell.get() {
        return Ok(value);
    }
    let value = work()?;
    Ok(cell.get_or_init(|| value))
}

/// Refresh as read at one poll, each thing read the first time it is asked.
struct Seen {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    mode: i64,
    frame: i64,
    brain: Vec<u8>,
    tool: OnceCell<i64>,
    param: OnceCell<i64>,
    renderer: OnceCell<Vec<u8>>,
    bean: OnceCell<i64>,
    beans: OnceCell<Beans>,
    troubles: OnceCell<Vec<Trouble>>,
    buffers: OnceCell<Buffers>,
}

impl Seen {
    fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>, view: i64) -> Result<Self> {
        let head = memory.read(view, MODE + 4)?;
        let mode = u32(&head, MODE)?;
        let frame = u32(&head, FRAME)?;
        let brain = if frame != 0 {
            memory.read(frame + BRAIN, BITES + 4)?
        } else {
            Vec::new()
        };
        Ok(Seen {
            memory,
            names,
            mode,
            frame,
            brain,
            tool: OnceCell::new(),
            param: OnceCell::new(),
            renderer: OnceCell::new(),
            bean: OnceCell::new(),
            beans: OnceCell::new(),
            troubles: OnceCell::new(),
            buffers: OnceCell::new(),
        })
    }

    fn brain(&self, at: i64) -> Result<i64> {
        u32(&self.brain, at)
    }

    fn state(&self) -> Result<(i64, i64)> {
        Ok((self.brain(STATE)?, self.brain(PART)?))
    }

    /// The tool in use, or `NONE`.
    fn tool(&self) -> Result<i64> {
        once(&self.tool, || self.word(self.frame + TOOL)).copied()
    }

    /// The Pokémon's `PokemonParam`.
    fn param(&self) -> Result<i64> {
        once(&self.param, || {
            let opened = self.word(self.frame)?;
            if opened != 0 {
                self.word(opened + PARAM)
            } else {
                Ok(0)
            }
        })
        .copied()
    }

    fn renderer(&self) -> Result<&Vec<u8>> {
        once(&self.renderer, || {
            let at = self.word(self.frame + RENDERER)?;
            if at != 0 {
                self.memory.read(at, SCREEN + 4)
            } else {
                Ok(vec![0; (SCREEN + 4) as usize])
            }
        })
    }

    /// Which screen a Pokémon too big for the bottom one is on (`ON_TOP`).
    fn screen(&self) -> Result<i64> {
        Ok(i64::from(self.renderer()?[SCREEN as usize]))
    }

    /// The kind of the bean taken out, or `NONE`.
    fn bean(&self) -> Result<i64> {
        once(&self.bean, || self.word(self.frame + BEAN)).copied()
    }

    /// The first bean the bar shows, and every one the player has: its kind, and how many.
    fn beans(&self) -> Result<&Beans> {
        once(&self.beans, || {
            let body = self.memory.read(self.frame + KINDS, FIRST + 4 - KINDS)?;
            let mut held = Vec::new();
            for i in 0..(COUNTS - KINDS) >> 2 {
                let kind = u32(&body, 4 * i)?;
                let count = i64::from(body[(COUNTS - KINDS + i) as usize]);
                if kind != NONE && count != 0 {
                    held.push((kind, count));
                }
            }
            Ok((u32(&body, FIRST - KINDS)?, held))
        })
    }

    /// What is wrong with the Pokémon now.
    fn troubles(&self) -> Result<&Vec<Trouble>> {
        once(&self.troubles, || self._troubles())
    }

    fn _troubles(&self) -> Result<Vec<Trouble>> {
        let mut found = Vec::new();
        let listed = self.memory.read(self.frame + TROUBLES, 4 * MOST_TROUBLES)?;
        for i in 0..MOST_TROUBLES {
            let at = u32(&listed, 4 * i)?;
            let class = if at != 0 {
                self.names.of_object(at)?
            } else {
                None
            };
            let Some(class) = class else { continue };
            let dirt = of(&DIRT, &class.as_str());
            if dirt.is_none() && class != SICK {
                continue;
            }
            let body = self.memory.read(at, 0xA8)?;
            let model = u32(&body, 4)?;
            if u32(&body, 0x28)? == GONE || model == 0 {
                continue;
            }
            let Some(what) = dirt else {
                if let Some(what) = of(&AILMENTS, &u32(&body, 0xA4)?) {
                    found.push(Trouble {
                        pane: TROUBLE_TARGET + i,
                        what,
                        ailment: true,
                        place: (0.0, 0.0, 0.0),
                    });
                }
                continue;
            };
            let place = self.memory.read(model, 0x1C)?;
            found.push(Trouble {
                pane: TROUBLE_TARGET + i,
                what,
                ailment: false,
                place: (
                    f32(&place, 4)? + f32(&place, 0x10)?,
                    f32(&place, 8)? + f32(&place, 0x14)?,
                    f32(&place, 0xC)? + f32(&place, 0x18)?,
                ),
            });
        }
        Ok(found)
    }

    /// Where on the bottom screen the camera shows a place.
    fn pixel(&self, place: Vector) -> Result<(i64, i64)> {
        let renderer = self.renderer()?;
        // Python's `sum`, compensated.
        let through = |at: i64, row: i64, point: [f64; 4]| -> Result<f64> {
            let mut terms = [0.0; 4];
            for (i, term) in terms.iter_mut().enumerate() {
                *term = f32(renderer, at + 16 * row + 4 * i as i64)? * point[i];
            }
            Ok(sum(terms.into_iter()))
        };
        let point = [place.0, place.1, place.2, 1.0];
        let looked = [
            through(LOOKED, 0, point)?,
            through(LOOKED, 1, point)?,
            through(LOOKED, 2, point)?,
            1.0,
        ];
        let (x, y, w) = (
            through(PROJECTION, 0, looked)?,
            through(PROJECTION, 1, looked)?,
            through(PROJECTION, 3, looked)?,
        );
        let w = if w == 0.0 { 1.0 } else { w };
        Ok((
            py::round((x / w * 0.5 + 0.5) * (WIDTH - 1) as f64)?,
            py::round((-y / w * 0.5 + 0.5) * (HEIGHT - 1) as f64)?,
        ))
    }

    /// Which of two buffers the picture of parts was drawn in last, and where each is.
    fn buffers(&self) -> Result<Buffers> {
        once(&self.buffers, || {
            let pipeline = u32(self.renderer()?, PIPELINE)?;
            let head = if pipeline != 0 {
                self.memory.read(pipeline + WHICH, 12)?
            } else {
                vec![0; 12]
            };
            Ok((
                u32(&head, 0)?,
                [
                    u32(&head, BUFFERS - WHICH)?,
                    u32(&head, BUFFERS - WHICH + 4)?,
                ],
            ))
        })
        .copied()
    }

    /// The picture of parts drawn last, as `stylus.Picture` has Amie's.
    fn picture(&self, drawn: &Reads) -> Result<Option<Picture>> {
        let (which, buffers) = self.buffers()?;
        let first = if which < 2 {
            buffers[which as usize]
        } else {
            0
        } + PICTURE;
        if !readable(first, NARROW * WIDTH) {
            return Ok(None);
        }
        drawn(&[(first, 4)])?;
        let reads: Vec<(i64, i64)> = (0..WIDTH).map(|x| (first + NARROW * x, NARROW)).collect();
        let columns = drawn(&reads)?;
        if (columns.len() as i64) < WIDTH {
            return Ok(None);
        }
        let mut data = vec![0xFF; (COLUMN * WIDTH) as usize];
        for (x, (at, _)) in reads.iter().enumerate() {
            let column = &columns[at];
            for up in 0..HEIGHT as usize {
                // Part 0 told as off the Pokémon too, as 0xff is: Python's `CLEAR`.
                let part = match column[3 * up + 2] {
                    0 => BLANK as u8,
                    part => part,
                };
                let to = COLUMN as usize * x + 4 * up;
                data[to + 1..to + 4].fill(part);
            }
        }
        Ok(Some(Picture::new(data)))
    }

    fn word(&self, address: i64) -> Result<i64> {
        u32(&self.memory.read(address, 4)?, 0)
    }
}

/// The Pokémon in Refresh, its beans and its grooming, while it runs.
pub struct Refresh {
    pet: Pet,
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    view: Rc<dyn Fn() -> Result<Option<i64>>>,
    /// Whether touch mode has a target picked up (`touch.ModeOptions.held`).
    holding: Rc<Cell<bool>>,
    line: Line,
    drawn: Option<Reads>,
    /// Refresh as read at this poll.
    now: RefCell<Option<Rc<Seen>>>,
    /// The Pokémon's record, and what it says, read once.
    who: RefCell<Option<(i64, pokemon::Pokemon)>>,
    /// What the Pokémon was last seen doing (`mood`).
    love: Cell<Option<i64>>,
    /// Whether its hand had been touched at the last look (`showed`).
    fived: bool,
    /// What was wrong with the Pokémon at the last poll, None before its buttons are up: a
    /// `Counter` in Python.
    wrong: Option<IndexMap<&'static str, i64>>,
    /// Which of that were ailments. A `frozenset` in Python, only ever tested for membership.
    ailing: HashSet<&'static str>,
}

impl Deref for Refresh {
    type Target = Pet;

    fn deref(&self) -> &Pet {
        &self.pet
    }
}

impl DerefMut for Refresh {
    fn deref_mut(&mut self) -> &mut Pet {
        &mut self.pet
    }
}

impl Refresh {
    /// `view` is where Refresh's view is, or None while there is none, `holding` whether touch
    /// mode has a target picked up, where Python's asks touch mode, `line` a line of Sun's system
    /// text, and `drawn` what the picture of parts is read by, None where it is not read.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        view: Rc<dyn Fn() -> Result<Option<i64>>>,
        holding: Rc<Cell<bool>>,
        line: Line,
        drawn: Option<Reads>,
    ) -> Self {
        Refresh {
            pet: Pet::default(),
            memory,
            names,
            view,
            holding,
            line,
            drawn,
            now: RefCell::new(None),
            who: RefCell::new(None),
            love: Cell::new(None),
            fived: false,
            wrong: None,
            ailing: HashSet::new(),
        }
    }

    /// What the game calls the Pokémon's three numbers, or none where its text lacks one.
    pub fn labels(&self) -> Vec<String> {
        let found: Vec<String> = NUMBERS
            .iter()
            .filter_map(|&number| (self.line)(WORDS, number))
            .filter(|label| !label.is_empty())
            .collect();
        if found.len() == NUMBERS.len() {
            found
        } else {
            Vec::new()
        }
    }

    /// Refresh as read at this poll, or None while it has nothing to read.
    fn seen(&self) -> Result<Option<Rc<Seen>>> {
        if self.now.borrow().is_none()
            && let Some(view) = (self.view)()?
        {
            let seen = Seen::new(self.memory.clone(), self.names.clone(), view)?;
            if seen.frame != 0 {
                self.pet.number.set(seen.brain(SPECIES)?);
                *self.now.borrow_mut() = Some(Rc::new(seen));
            }
        }
        Ok(self.now.borrow().clone())
    }

    /// Read Refresh afresh, carry a tool rubbed over a clump on to where the Pokémon has moved
    /// it, and say what is wrong with the Pokémon as its buttons first come up, and each of that
    /// as it is gone.
    ///
    /// `page` is this page as it is shared, let go of while touch mode carries, which asks it for
    /// its targets.
    pub fn poll(
        page: &RefCell<Self>,
        running: Option<&str>,
        touch: &mut dyn Touching,
    ) -> Result<Vec<(String, String, Option<Category>)>> {
        *page.borrow().now.borrow_mut() = None;
        if running != Some(PROCESS) {
            let mut page = page.borrow_mut();
            page.wrong = None;
            *page.who.borrow_mut() = None;
            page.love.set(None);
            return Ok(Vec::new());
        }
        let seen = page.borrow().seen()?;
        let Some(seen) = seen else {
            return Ok(Vec::new());
        };
        if CLOSING.contains(&seen.state()?.0) {
            return Ok(Vec::new());
        }
        let holding = page.borrow().holding.get();
        if holding {
            for trouble in seen.troubles()? {
                touch.carry(trouble.pane)?;
            }
        }
        let mut page = page.borrow_mut();
        if page.wrong.is_none() && seen.mode == AWAY {
            return Ok(Vec::new());
        }
        Ok(page
            .changed(&seen)?
            .into_iter()
            .map(|line| (LOG.to_string(), line, Some(Category::Screen)))
            .collect())
    }

    /// What is wrong with the Pokémon, or has been put right since the last poll.
    fn changed(&mut self, seen: &Seen) -> Result<Vec<String>> {
        let mut wrong: IndexMap<&'static str, i64> = IndexMap::new();
        for one in seen.troubles()? {
            *wrong.entry(one.what).or_insert(0) += 1;
        }
        let before = self.wrong.replace(wrong.clone());
        let now = seen
            .troubles()?
            .iter()
            .filter(|one| one.ailment)
            .map(|one| one.what)
            .collect();
        let ailing = std::mem::replace(&mut self.ailing, now);
        let mut lines = Vec::new();
        let Some(before) = before else {
            for (what, count) in &wrong {
                lines.push(own(
                    &format!("refresh-has-{what}"),
                    &[("pokemon", &self.called()?), ("count", count)],
                ));
            }
            return Ok(lines);
        };
        // `before - self._wrong`: what there were more of.
        let gone: Vec<&str> = before
            .iter()
            .filter(|&(what, &count)| count > wrong.get(what).copied().unwrap_or(0))
            .map(|(&what, _)| what)
            .collect();
        if gone.iter().any(|what| ailing.contains(what)) {
            lines.push(own("refresh-cured", &[("pokemon", &self.called()?)]));
        }
        if gone.iter().any(|what| !ailing.contains(what)) {
            let left: i64 = wrong
                .iter()
                .filter(|(what, _)| !self.ailing.contains(*what))
                .map(|(_, &count)| count)
                .sum();
            lines.push(own("refresh-cleaned", &[("count", &left)]));
        }
        Ok(lines)
    }

    /// What a touch reaches on the Pokémon's screen now, but its buttons: the Pokémon to
    /// beckon, while it waits for that to come; the stylus, and a Pokémon too big for the screen
    /// to bring down or send up; the beans while the bar is open, or with one picked up the mouth
    /// it goes to; and the tools on their tray and what is wrong with the Pokémon, the tools left
    /// out once one is picked up.
    pub fn targets(&mut self) -> Result<Vec<Target>> {
        let Some(seen) = self.seen()? else {
            return Ok(Vec::new());
        };
        let (state, part) = seen.state()?;
        if CLOSING.contains(&state) {
            return Ok(Vec::new());
        }
        let holding = self.holding.get();
        if state == FEEDING {
            return if holding || part != BAR_OPEN {
                self.fed(&seen)
            } else {
                bar(&seen)
            };
        }
        if state == GROOMING {
            let mut found = if holding || seen.tool()? != NONE {
                Vec::new()
            } else {
                self.tray()
            };
            for one in seen.troubles()? {
                found.push(self.troubled(&seen, one)?);
            }
            return Ok(found);
        }
        // The game takes no pet while something is wrong with the Pokémon, a tool's picture of
        // parts left as it was, nor as it arrives, with no picture drawn.
        let picture = if state == UNWELL {
            None
        } else {
            self.picture(LOOK)?
        };
        let mut found = Vec::new();
        if state == ARRIVING && WAITING.contains(&part) {
            found.push(self.beckon(BECKON_SECONDS)?);
        }
        if picture.is_some_and(|picture| picture.outline().is_some()) {
            found.push(self.stylus_target()?);
        }
        let screen = seen.screen()?;
        if [ON_TOP, ON_BOTTOM].contains(&screen) {
            self.down = screen == ON_BOTTOM;
            found.push(self.view()?);
        }
        Ok(found)
    }

    /// Where a bean picked up goes: to the Pokémon's mouth, or back while it is whole.
    fn fed(&mut self, seen: &Seen) -> Result<Vec<Target>> {
        let mut found = vec![Target::new(
            MOUTH_TARGET,
            &self.called()?,
            MOUTH.0,
            MOUTH.1,
            -MOUTH.1 as f64,
            100.0,
        )];
        if seen.brain(BITES)? == 0 {
            found.push(Target::new(
                BACK_TARGET,
                &own("refresh-put-back", &[]),
                PUT_BACK.0,
                PUT_BACK.1,
                -PUT_BACK.1 as f64,
                40.0,
            ));
        }
        Ok(found)
    }

    /// The tools on their tray, each held where it lies until the keys take it to what is
    /// wrong with the Pokémon, to be rubbed there.
    fn tray(&self) -> Vec<Target> {
        let mut found = Vec::new();
        for (tool, at) in TOOLS.into_iter().enumerate() {
            let line = (self.line)(WORDS, TOOL_LINES[tool]).unwrap_or_default();
            let name = line
                .split('\n')
                .next()
                .unwrap_or_default()
                .trim_matches(|c| QUOTES.contains(c));
            if !name.is_empty() {
                found.push(Target {
                    rub: Some((at, at)),
                    rest: REST,
                    ..Target::new(
                        TOOL_TARGET + tool as i64,
                        name,
                        at.0,
                        at.1,
                        -ROW as f64,
                        40.0,
                    )
                });
            }
        }
        found
    }

    /// A clump on the Pokémon, by what it is and the part it is on, or its ailment, rubbed
    /// wherever it is touched. One may hang half off it, its middle beside a cheek, and is said
    /// with the nearest part.
    fn troubled(&mut self, seen: &Seen, trouble: &Trouble) -> Result<Target> {
        let mut word = own(&format!("refresh-{}", trouble.what), &[]);
        let picture = self.picture(LOOK)?;
        let (x, y) = if trouble.ailment {
            middle(picture.as_deref())
        } else {
            let (x, y) = seen.pixel(trouble.place)?;
            let grey = picture.as_deref().and_then(|picture| {
                let (x, y) = nearest(picture, x, y);
                picture.grey(x, y)
            });
            if let Some(grey) = grey.filter(|&grey| grey != 0 && grey != OFF_PICTURE)
                && let Some(part) = self.part(Some(grey))?.filter(|part| !part.is_empty())
            {
                word = own("refresh-on", &[("what", &word), ("part", &part)]);
            }
            (x, y)
        };
        // As near as the dryer comes to what is by the screen's right edge, still rubbing.
        let aim = if seen.tool()? == DRYER {
            (x + BLOWN).min(WIDTH - 1 - RUB_REACH)
        } else {
            x
        };
        Ok(Target {
            rub: Some(((aim - RUB_REACH, y), (aim + RUB_REACH, y))),
            ..Target::new(trouble.pane, &word, x, y, -y as f64, 40.0)
        })
    }

    /// What the Pokémon's own record says, by `take`.
    fn record<T>(&self, take: impl FnOnce(&pokemon::Pokemon) -> T) -> Result<Option<T>> {
        let Some(seen) = self.seen()? else {
            return Ok(None);
        };
        let param = seen.param()?;
        if param == 0 {
            return Ok(None);
        }
        let known = self.who.borrow().as_ref().map(|(param, _)| *param);
        if known != Some(param) {
            let held = pokemon::read(&*self.memory, &self.names, param, SPECIES_MAX)?;
            *self.who.borrow_mut() = held.map(|held| (param, held));
        }
        Ok(self.who.borrow().as_ref().map(|(_, held)| take(held)))
    }

    /// The memory its pictures of parts are drawn in, (start, end), which nothing but `draw`
    /// may read: part of a picture read before it, and the emulator hands over the rest wrapped
    /// round, the legs at the top of the screen.
    pub fn buffers(&self) -> Result<Vec<(i64, i64)>> {
        let Some(seen) = self.seen()? else {
            return Ok(Vec::new());
        };
        Ok(seen
            .buffers()?
            .1
            .into_iter()
            .filter(|&at| at != 0)
            .map(|at| (at, at + PICTURE + NARROW * WIDTH))
            .collect())
    }
}

impl Petted for Refresh {
    fn app(&self) -> &'static str {
        PROCESS
    }

    fn called(&mut self) -> Result<String> {
        Ok(self
            .record(|record| record.nickname.clone())?
            .unwrap_or_default())
    }

    fn form(&self) -> Result<Option<String>> {
        let gender = self.record(|record| record.gender)?;
        let (Some(gender), Some(seen)) = (gender, self.seen()?) else {
            return Ok(None);
        };
        let form = seen.brain(FORM)?;
        Ok(match alike(seen.brain(SPECIES)?, form) {
            Some(word) => Some(word.to_string()),
            None => form_word(form, gender),
        })
    }

    fn mood(&self) -> Result<Option<i64>> {
        let Some(seen) = self.seen()? else {
            return Ok(self.love.get());
        };
        let (state, part) = seen.state()?;
        if CLOSING.contains(&state) {
            if self.love.get() == Some(DOZING) {
                self.love.set(Some(ASLEEP)); // it closes by itself, and nothing wakes the Pokémon
            }
            return Ok(self.love.get());
        }
        let mut love = of(&LOVES, &(state, part)).or_else(|| of(&STATES, &state));
        if (state, part) == (PETTED, 1)
            && HELD_UP.contains(&seen.brain(STEP)?)
            && seen.brain(FIVED)? == 0
        {
            love = Some(HAND_RAISED);
        }
        if (state, part) == (FEEDING, 1) && seen.brain(STEP)? >= EATEN {
            love = Some(LAST_BITE);
        }
        self.love.set(love);
        Ok(love)
    }

    fn motion(&self) -> Result<Option<&'static str>> {
        Ok(match self.seen()? {
            None => None,
            Some(seen) => of(&MOTIONS, &(seen.brain(MOTION)? + 2)),
        })
    }

    fn numbers(&self) -> Result<Option<(i64, i64, i64)>> {
        Ok(match self.seen()? {
            None => None,
            Some(seen) => Some((
                seen.brain(AFFECTION)?,
                seen.brain(FULLNESS)?,
                seen.brain(ENJOYMENT)?,
            )),
        })
    }

    fn draw(&self) -> Result<Option<Rc<Picture>>> {
        let (Some(seen), Some(drawn)) = (self.seen()?, &self.drawn) else {
            return Ok(None);
        };
        Ok(seen.picture(drawn)?.map(Rc::new))
    }

    /// The bean taken out, by its kind, not the target's name, which counts them.
    fn treat(&self, _picked: &str) -> Result<String> {
        let Some(seen) = self.seen()? else {
            return Ok(String::new());
        };
        let bean = seen.bean()?;
        Ok(if bean < COLOURS.len() as i64 * 2 + 1 {
            own(&format!("pelago-bean-{}", kind_of(bean)), &[])
        } else {
            String::new()
        })
    }

    /// Hearts for whatever raises Affection, five at most; a pet that raises Enjoyment alone is
    /// one it dislikes; and a high five is told by its hand's having been touched, as Enjoyment is
    /// often 0 already and then takes nothing from it.
    fn showed(&mut self, gained: i64, enjoyed: i64, _raised: bool) -> Result<Option<String>> {
        let seen = self.seen()?;
        let fived = match &seen {
            None => false,
            Some(seen) => seen.brain(FIVED)? == 1,
        };
        let before = std::mem::replace(&mut self.fived, fived);
        if fived && !before {
            return Ok(Some(own("amie-high-five", &[])));
        }
        if gained > 0 {
            return Ok(Some(own(
                "amie-hearts",
                &[("count", &gained.min(MOST_HEARTS))],
            )));
        }
        if enjoyed > 0
            && let Some(seen) = seen
            && seen.brain(AFFECTION)? < METER_FULL
        {
            return Ok(Some(own(
                "amie-mood-disliked",
                &[("pokemon", &self.called()?)],
            )));
        }
        Ok(None)
    }
}

/// The words where another Pokémon is chosen: each of its numbers with how many of its five
/// pictures are filled, and its name with the sign that it is dirty or ill.
pub fn choosing(
    layouts: &Layouts,
    found: IndexMap<i64, ScreenText>,
) -> Result<IndexMap<i64, ScreenText>> {
    let mut panes: IndexMap<i64, String> = IndexMap::new();
    for &r#box in found.keys() {
        panes.insert(r#box, layouts.pane_name(r#box)?);
    }
    let mut worded = found.clone();
    let roots = panes
        .iter()
        .filter(|(_, pane)| *pane == CHOSEN)
        .map(|(r#box, _)| found[r#box].root);
    for root in PySet::of(roots).iter() {
        let mut shown: Vec<String> = Vec::new();
        for (picture, name) in layouts.named(root) {
            if layouts.placement(picture)?.is_some_and(|place| place.shown) {
                shown.push(name);
            }
        }
        let is_shown = |name: &str| shown.iter().any(|one| one == name);
        for (r#box, piece) in &found {
            let pane = panes[r#box].as_str();
            let (empty, filled) = of(&ROWS, &pane).unwrap_or(("", ""));
            if is_shown(empty) {
                let count = shown.iter().filter(|name| name.starts_with(filled)).count();
                worded[r#box] = ScreenText {
                    text: own(METER, &[("label", &piece.text), ("count", &(count as i64))]),
                    ..piece.clone()
                };
            } else if pane == CHOSEN && is_shown(NEEDS_CARE) {
                worded[r#box] = ScreenText {
                    text: own("refresh-needs-care", &[("pokemon", &piece.text)]),
                    ..piece.clone()
                };
            }
        }
    }
    Ok(worded)
}

/// The beans the bar shows, and what scrolls it where there are more.
fn bar(seen: &Seen) -> Result<Vec<Target>> {
    let (first, beans) = seen.beans()?;
    let shown = beans.iter().skip(*first as usize);
    let mut found: Vec<Target> = SLOTS
        .iter()
        .zip(shown)
        .map(|(&x, &(kind, count))| Target {
            rest: REST,
            ..Target::new(
                BEAN_TARGET + kind,
                &bean(kind, count),
                x,
                ROW,
                -ROW as f64,
                40.0,
            )
        })
        .collect();
    let (left, right) = SCROLL;
    for (at, more, word, (start, end)) in [
        (0, *first > 0, "refresh-beans-left", (left, right)),
        (
            1,
            first + (SLOTS.len() as i64) < beans.len() as i64,
            "refresh-beans-right",
            (right, left),
        ),
    ] {
        if more {
            let scroll = Target {
                path: vec![start, end, end],
                seconds: SCROLL_SECONDS,
                ..Target::new(
                    SCROLL_TARGET + at,
                    &own(word, &[]),
                    if at != 0 { start.0 } else { 0 },
                    ROW,
                    -ROW as f64,
                    40.0,
                )
            };
            found.insert(if at != 0 { found.len() } else { 0 }, scroll);
        }
    }
    Ok(found)
}

/// Which of the three kinds a bean is, as the messages name it.
fn kind_of(bean: i64) -> &'static str {
    KINDS_OF[(bean / COLOURS.len() as i64).min(2) as usize]
}

/// A bean in the bar: "Plain Beans red 3", and the one Rainbow Bean has no colour.
fn bean(kind: i64, count: i64) -> String {
    let beans = own(&format!("pelago-beans-{}", kind_of(kind)), &[]);
    if kind >= 2 * COLOURS.len() as i64 {
        return own("pelago-beans", &[("beans", &beans), ("count", &count)]);
    }
    let colour = own(&format!("refresh-{}", COLOURS[(kind % 7) as usize]), &[]);
    own(
        "refresh-beans",
        &[("beans", &beans), ("colour", &colour), ("count", &count)],
    )
}

/// The middle of the Pokémon, or the pixel of it nearest that.
fn middle(picture: Option<&Picture>) -> (i64, i64) {
    let Some(picture) = picture else {
        return MOUTH;
    };
    let Some((left, top, right, bottom)) = picture.outline() else {
        return MOUTH;
    };
    nearest(
        picture,
        py::floordiv(left + right, 2),
        py::floordiv(top + bottom, 2),
    )
}

/// The pixel of the Pokémon nearest a point: the point itself where it is on it, or where
/// there is no Pokémon.
fn nearest(picture: &Picture, x: i64, y: i64) -> (i64, i64) {
    if picture.grey(x, y).is_some_and(|grey| grey != OFF_PICTURE) {
        return (x, y);
    }
    picture
        .runs()
        .keys()
        .filter_map(|&grey| picture.closest(x, y, grey))
        .min_by_key(|spot| (spot.0 - x).pow(2) + (spot.1 - y).pow(2))
        .unwrap_or((x, y))
}
