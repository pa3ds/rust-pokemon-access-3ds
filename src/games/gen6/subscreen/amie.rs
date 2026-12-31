//! The Pokémon-Amie page, the PlayNav's in ORAS and the bottom screen's own in X, whose Pokémon is a
//! picture named by its species (spike 198); and Amie itself. Its decorate screen is
//! `amie_decorate`'s, and what Pokémon Refresh does alike, the stylus's keys, the parts' names and
//! the moods, `common.petting`'s.
//!
//! After the tutorial the page shows one Pokémon of the player's walking in its ring, a 40 by 30
//! touch area on a picture of its own, and the game names neither: touch mode said "touch: 2 of
//! layout 0x15a024bc has no name" and left it out, so the player could not open Amie at all
//! (omega_ruby_bottom-screen1). The picture draws texture 0 of a `common::resource::PokeIcon`, the
//! class the AreaNav's Pokémon Distribution and the Bag draw their icons with
//! (`gen6.pokeicon`, `screens.partyicons`). The page's object is a class of its module, Game
//! Freak's "kawaigari" (Amie), `field::subscreen::kawaigari::FM_Kawaigari`:
//!
//! ```text
//! FM_Kawaigari  +0x14C  the national number of the Pokémon the page shows (254, Sceptile, in the
//!                       replay; a second 0x18-byte record at +0x164 held the same 254)
//!               +0x194  -> a record whose +0x00 -> common::resource::PokeIcon
//! PokeIcon      +0x0C   -> LytTexReplaceSystem: +0x04 its textures, +0x08 how many
//! texture 0     +0x0C   the image's physical address, as a picture's material keeps it
//! ```
//!
//! A picture drawing that image is the Pokémon's. Measured with one Pokémon on one replay: that
//! +0x14C holds the number for any other species is taken from the two records agreeing.
//!
//! X's page keeps the same 0x28 earlier, as its Super Training page does: its number at +0x124,
//! Frogadier's 657, and again at +0x13C (`Game.amie`, spike 228, x_super_train2). Read at +0x14C,
//! touch mode said "2 of layout 0x159e193c has no name" and left the page with its arrows alone.
//!
//! PLAY opens Amie itself, `kawaigari::MainProc`: the Pokémon's model on the bottom screen and no
//! button drawn, its Poké Puffs, minigames and way back hidden (omega_ruby_bottom-screen4). Amie
//! pets the Pokémon by a stylus moved over it, and shows its hand where the stylus is (spike 200,
//! live in the rig); it can open with the Pokémon's back turned, which turns round to separate
//! presses (spike 276). So while it runs touch mode offers the Pokémon, "beckon Sceptile", whose tap
//! presses for `petting.BECKON_SECONDS`, and where a Poké Puff is let go; and the stylus.
//!
//! Amie keeps a picture of the Pokémon as the bottom screen shows it, a grey a part and only what
//! faces the camera, and its script asks the grey under the stylus (`CheckTouchingColor`, spike 280):
//!
//! ```text
//! kawaigari::Player  +0x22C -> gfl::heap::NwAllocator, the picture's holder
//! holder             +0x164, +0x168 -> two buffers in the linear heap; +0x16C which is current
//! buffer             +0x30000 the picture: column x from +x * 0x400, its 240 pixels from the
//!                    screen's bottom up, 4 bytes each, 0xFF and the part's grey three times
//! ```
//!
//! A grey is a kind of part, the same on every Pokémon, in pairs, the odd one on the head and the
//! even on the body, and Amie's script switches on it for the stroke's sound and pitch, its kind, and
//! the hand it draws: a burn on 15 and 16, a shock on 17 and 18 (spike 287's census of every model in
//! the ROM, and its listing of the script). It counts a pet only while the hand moves 4 pixels a tick
//! and the press stays down, a lift starting its count afresh. So the **stylus**, a point the arrow
//! keys move over the Pokémon while Amie runs (`StylusKeys`), or jump with Ctrl to the next part,
//! says the part it comes onto by a name of pa3ds's own for that Pokémon's or form's part where it
//! has one (`amie.ftl`), else by its kind (`PARTS`); it keeps near the Pokémon (`Stylus.outline`);
//! and touch mode's tap or drag on it rubs back and forth across the part (`Stylus.rub`), carried
//! on as it moves.
//!
//! A Pokémon left alone moves about a good deal: Pikachu's box moved 85 pixels in 40 s, so a part
//! found with the arrows had gone by the next press. So the stylus moves over a **still picture** of
//! it, taken as it appears (`Stylus.settle`), its parts staying where the player found them, and a
//! tap or drag goes to the part chosen wherever the Pokémon has moved it to
//! (`stylus.placed`). A Pokémon too big for the bottom screen stays on the top screen, a strip
//! of it showing, until a press held at the touch screen's top edge brings it
//! down; touch mode offers that as a target of its own (`Petted.view`, `BOTH_SCREENS`), and the
//! still picture is taken anew.
//!
//! What the Pokémon is doing is the **love command** running, a routine and a class each, which
//! `Player` points at (spike 287). `Moods` says what a sighted player sees of it, where the player asks
//! (`[pa3ds.amie] descriptions`): its back turned, its watching the hand, its hand raised, its
//! eating. A press held off the Pokémon brings the raised hand, a high five's, waving about two
//! seconds, so Ctrl and any arrow then jump the stylus straight to it (`Stylus.to_hand`).
//!
//! Bound by:
//! - ADR-0009: the stylus the arrows move, tapped, rubbed or dragged only by touch mode's keys, and
//!   the beckon a tap on the Pokémon (as amended 2026-11-05); a jump goes to a hand raised
//!   (2026-11-06), a touch to the part named wherever it has moved, and the Pokémon is brought
//!   between the screens by a target of its own (2026-11-06).
//! - ADR-0038: the moods are descriptions of Amie's own, in sentences, with no narrator (as amended
//!   2026-11-06).

use std::cell::OnceCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{s16, u16, u32};
use crate::core::discovery::{HEAP_SPAN, LINEAR_SPAN, within};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::speech::Category;
use crate::core::words::own;
use crate::games::common::petting::{
    AFFECTION, BECKON_SECONDS, ENJOYMENT, FULLNESS, MOTIONS, Pet, Petted, form_word,
};
use crate::games::common::stylus::{COLUMN, Picture};
use crate::games::common::touch::Target;
use crate::games::common::{lyt, pokemon, touch};
use crate::games::gen6::apps::FIELD;
use crate::games::gen6::pokeicon;
use crate::games::gen6::screens::townmap;
use crate::games::gen6::subscreen::berry_picker::Name;
use crate::py::{self, Kind, PySet, Result};

pub const CLASS: &str = "N5field9subscreen9kawaigari12FM_KawaigariE";
/// The apps a subscreen page's Pokémon are named in: the field, whose bottom screen the subscreens
/// are, before any app is known, and the AreaNav, as touch mode asks of every icon in the field's
/// other app (Super Training's page too, `subscreen.super_training`).
pub const PAGE_APPS: [Option<&str>; 3] = [Some(FIELD), None, Some(townmap::APP)];
/// Amie's decorate screen, the app DECORATE starts, where its Poké Puffs are named (`Puffs`).
pub const ARRANGE: &str = "N3app17kawaigari_arrange4ProcE";
/// Pokémon-Amie itself, the app PLAY starts.
pub const AMIE: &str = "N9kawaigari8MainProcE";
/// Amie's three games, Berry Picker, Head It and Tile Puzzle, each an app of its own, whose clock
/// is said only at its marks (`ScreenAnnouncer`; as_amie_berry_picker, as_amie_head_it and
/// as_amie_tile_puzzle).
pub const GAMES: [&str; 3] = [
    "N3app5nuts27ProcessE",
    "N3app7heading7ProcessE",
    "N3app6puzzle7ProcessE",
];
/// Pokémon-Amie's own screens, where touch mode drags with Shift alone (ADR-0009 as amended
/// 2026-10-28). A `frozenset` in Python, only ever tested for membership.
pub const SCREENS: [&str; 5] = [AMIE, ARRANGE, GAMES[0], GAMES[1], GAMES[2]];
/// A digit of a count the games' results draw a picture a digit: Berry Picker's berries and Head
/// It's total (or_amie_stars). Python's `DIGIT`, `(\d)\.bclim` matched whole.
pub fn digit(image: Option<&str>) -> Option<String> {
    let image = image.filter(|image| !image.is_empty())?;
    let stem = image.strip_suffix(".bclim")?;
    let mut chars = stem.chars();
    let first = chars.next()?;
    (chars.next().is_none() && py::is_decimal(first)).then(|| first.to_string())
}

/// Amie's own object, which keeps the stylus and leads to the picture of the Pokémon's parts. The
/// module's code holds copies of its first words, which a sweep finds as well (spike 279). Where it
/// keeps each field read is a game's own (`PlayerFields`).
pub const PLAYER: &str = "N9kawaigari6PlayerE";
/// The class `PlayerFields.holds_picture` points at, whose `BUFFERS` hold the picture.
pub const PICTURE_HOLDER: &str = "N3gfl4heap11NwAllocatorE";
/// The picture's two buffers, and after them which is current, 0 or 1.
pub const BUFFERS: i64 = 0x164;
/// Where the screen's picture starts in a buffer, its columns `stylus.COLUMN` apart.
pub const PICTURE: i64 = 0x30000;
pub const BOTH_SCREENS: [i64; 21] = [
    130, 143, 248, 249, 250, 306, 321, 383, 384, 483, 484, 486, 487, 493, 623, 643, 644, 646, 716,
    717, 718,
];
/// The Pokémon too big for the bottom screen, by species, and Hoopa Unbound: each census Pokémon
/// reaching the top of the screen with no eyes drawn was pressed at the top edge, and these came down
/// (spike 287, 2026-11-07). The other 9 were only standing close: Bayleef, Spinda, Flygon, Trubbish,
/// female Jellicent, Accelgor and the biggest Pumpkaboo and Gourgeist. Nothing read says which are
/// which: `Player`'s size, the word 0x18 after `PlayerFields.shown`, has Snorlax at 1 and Charizard
/// at 2.
pub const UNBOUND: (i64, i64) = (720, 1);
/// Where the love command running (`PlayerFields.love`) keeps its number, an s16 (spike 287).
pub const LOVE_NUMBER: i64 = 0xC;
pub const TASK_SCRIPT: i64 = 0x04;
pub const SCRIPT_MAGIC: i64 = 0xF1E0;
pub const SCRIPT_MAGIC_AT: i64 = 0x04;
/// `Player`'s `kawaigari::PawnTask` (`PlayerFields.task`) +0x04 -> Amie's script as it runs, its
/// magic at +0x04 and at +0x10 how far in its data starts (spike 287).
pub const SCRIPT_DATA: i64 = 0x10;
/// Where the script's data keeps the Pokémon's three numbers, 0 to 255 each, in the order the
/// Switch screen shows them, as they stand: the game writes them to its record as Amie closes.
pub const NUMBERS: [i64; 3] = [56, 64, 60];
/// Where ORAS's page keeps its Pokémon's number; X's keeps it at 0x124 (`Game.amie`).
pub const NUMBER: i64 = 0x14C;
/// How far after the number the holder is, in ORAS and X alike (spike 228).
pub const HOLDER: i64 = 0x48;
/// How far after the number the page keeps the Pokémon's three numbers, a word each in the order
/// the Switch screen shows them: 254, 0 and 90 for Pikachu, as its party record had them, and those
/// of another once it is switched to; in X 0, 0 and 240 for Frogadier (or_amie_affection_max,
/// x_amie_head_it_hard).
pub const SHOWN: i64 = 0x0C;
pub const WALKERS: i64 = 0x04;
pub const WALKER: i64 = 0x14;
pub const WALKER_NUMBER: i64 = 0x08;
/// Who walks in the page's ring, in its holder from +0x04: a record each of `WALKER` bytes, its
/// picture first and its national number `WALKER_NUMBER` in. The player's Pokémon is first, and a
/// Pokémon of a friend's or a passerby's visiting from the PSS has a picture of its own after it, as
/// a visitor's Sceptile did (or_amie_affection_increase). Who it belongs to the game says on a tap.
pub const WALKERS_MOST: i64 = 6;
/// A Pokémon visiting the page, as touch mode offers it.
pub const VISITOR: &str = "amie-visitor";

/// Where a game's `Player` keeps what is read of it, each by its offset (`Game.amie_player`),
/// in one place: every read of it goes through `PlayerRead`, where reads adding a game's offset
/// each for itself had read X's wrong (6eae83a3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerFields {
    /// -> the love command running, none for a moment between two (`LOVE_NUMBER`).
    pub love: i64,
    /// The animation its model plays, its number in the model's list plus 2, and 2 while it
    /// stands, which it goes back to as each ends (`MOTIONS`).
    pub playing: i64,
    /// -> its `kawaigari::PawnTask`, which leads to Amie's script and its numbers (`NUMBERS`).
    pub task: i64,
    /// -> the picture of parts' holder (`PICTURE_HOLDER`).
    pub holds_picture: i64,
    /// The Pokémon it draws, a word each: its species, its form, its sex and the encryption
    /// constant its record starts with, which says whose it is. Found with the lead rewritten as
    /// Burmy's three cloaks on the research rig, and checked against Metagross's, Rock Star
    /// Pikachu's and Froakie's records.
    pub shown: i64,
}

/// Omega Ruby's and Alpha Sapphire's (spike 287); X's are `xy.AMIE_PLAYER`.
pub const ORAS_PLAYER: PlayerFields = PlayerFields {
    love: 0x1B8,
    playing: 0x146,
    task: 0x1BC,
    holds_picture: 0x22C,
    shown: 0x5FC,
};

/// A read's value, or None where the emulator could not answer it: Python's `except RpcError`.
fn answered<T>(read: Result<T>) -> Result<Option<T>> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.is(Kind::RpcError) => Ok(None),
        Err(error) => Err(error),
    }
}

/// `functools.cached_property`: the value kept once it is worked out; an error keeps nothing.
fn cached<T: Clone>(cell: &OnceCell<T>, work: impl FnOnce() -> Result<T>) -> Result<T> {
    if let Some(value) = cell.get() {
        return Ok(value.clone());
    }
    let value = work()?;
    Ok(cell.get_or_init(|| value).clone())
}

/// Amie's `Player` as read at one poll (`AmiePage.poll`): the first one running, each field
/// read the first time it is asked and kept until the next poll, so the stylus's keys, the moods
/// and touch mode's targets, which ask a few times a poll, read it once, and only what they
/// ask; anything that cannot be read is None.
pub struct PlayerRead {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    players: IndexMap<i64, i64>,
    fields: PlayerFields,
    found: OnceCell<Option<(i64, i64)>>,
    mood: OnceCell<Option<i64>>,
    motion: OnceCell<Option<&'static str>>,
    shown: OnceCell<Option<(i64, i64, i64, i64)>>,
    numbers: OnceCell<Option<(i64, i64, i64)>>,
}

impl PlayerRead {
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        players: IndexMap<i64, i64>,
        fields: PlayerFields,
    ) -> Self {
        PlayerRead {
            memory,
            names,
            players,
            fields,
            found: OnceCell::new(),
            mood: OnceCell::new(),
            motion: OnceCell::new(),
            shown: OnceCell::new(),
            numbers: OnceCell::new(),
        }
    }

    /// The Player running and its picture's holder, or None.
    pub fn found(&self) -> Result<Option<(i64, i64)>> {
        cached(&self.found, || {
            let fields = self.fields;
            let read = || -> Result<Option<(i64, i64)>> {
                for (&player, &vtable) in &self.players {
                    let head = self.memory.read(player, fields.holds_picture + 4)?;
                    let holder = u32(&head, fields.holds_picture)?;
                    // A Player freed, or a copy of its words in the module's code, leads nowhere.
                    if u32(&head, 0)? == vtable
                        && within(HEAP_SPAN, holder)
                        && self.names.of_object(holder)?.as_deref() == Some(PICTURE_HOLDER)
                    {
                        return Ok(Some((player, holder)));
                    }
                }
                Ok(None)
            };
            Ok(answered(read())?.flatten())
        })
    }

    /// `size` bytes of the Player running from `at`, or None.
    fn field(&self, at: i64, size: i64) -> Result<Option<Vec<u8>>> {
        let Some((player, _holder)) = self.found()? else {
            return Ok(None);
        };
        answered(self.memory.read(player + at, size))
    }

    /// The love command running, by its number; None between two.
    pub fn mood(&self) -> Result<Option<i64>> {
        cached(&self.mood, || {
            let head = self.field(self.fields.love, 4)?;
            let command = match head {
                Some(head) if !head.is_empty() => u32(&head, 0)?,
                _ => 0,
            };
            if !within(HEAP_SPAN, command) {
                return Ok(None);
            }
            answered(self.memory.read(command + LOVE_NUMBER, 2))?
                .map(|raw| s16(&raw, 0))
                .transpose()
        })
    }

    /// The animation its model plays, by `MOTIONS`' word; None while it stands.
    pub fn motion(&self) -> Result<Option<&'static str>> {
        cached(&self.motion, || {
            let Some(head) = self.field(self.fields.playing, 2)? else {
                return Ok(None);
            };
            let playing = u16(&head, 0)?;
            Ok(MOTIONS
                .iter()
                .find(|(number, _)| *number == playing)
                .map(|(_, word)| *word))
        })
    }

    /// The species, form, sex and record of the Pokémon it draws.
    pub fn shown(&self) -> Result<Option<(i64, i64, i64, i64)>> {
        cached(&self.shown, || {
            let Some(head) = self.field(self.fields.shown, 16)? else {
                return Ok(None);
            };
            Ok(Some((
                u32(&head, 0)?,
                u32(&head, 4)?,
                u32(&head, 8)?,
                u32(&head, 12)?,
            )))
        })
    }

    /// The Pokémon's affection, fullness and enjoyment as they stand.
    pub fn numbers(&self) -> Result<Option<(i64, i64, i64)>> {
        cached(&self.numbers, || {
            let memory = &self.memory;
            let head = self.field(self.fields.task, 4)?;
            let task = match head {
                Some(head) if !head.is_empty() => u32(&head, 0)?,
                _ => 0,
            };
            let read = || -> Result<Option<(i64, i64, i64)>> {
                let script = if within(HEAP_SPAN, task) {
                    u32(&memory.read(task + TASK_SCRIPT, 4)?, 0)?
                } else {
                    0
                };
                let head = if within(HEAP_SPAN, script) {
                    memory.read(script, SCRIPT_DATA + 4)?
                } else {
                    Vec::new()
                };
                if head.is_empty() || u16(&head, SCRIPT_MAGIC_AT)? != SCRIPT_MAGIC {
                    return Ok(None);
                }
                let data = script + u32(&head, SCRIPT_DATA)?;
                Ok(Some((
                    u32(&memory.read(data + NUMBERS[AFFECTION], 4)?, 0)?,
                    u32(&memory.read(data + NUMBERS[FULLNESS], 4)?, 0)?,
                    u32(&memory.read(data + NUMBERS[ENJOYMENT], 4)?, 0)?,
                )))
            };
            Ok(answered(read())?.flatten())
        })
    }

    /// The buffer of the picture of parts drawn last, read afresh as it is asked, as the two
    /// take turns.
    pub fn buffer(&self) -> Result<Option<i64>> {
        let Some((_player, holder)) = self.found()? else {
            return Ok(None);
        };
        let Some(buffers) = answered(self.memory.read(holder + BUFFERS, 12))? else {
            return Ok(None);
        };
        let which = u32(&buffers, 8)?;
        let buffer = if which == 0 || which == 1 {
            u32(&buffers, 4 * which)?
        } else {
            0
        };
        Ok(within(LINEAR_SPAN, buffer).then_some(buffer))
    }
}

/// Names the picture of the Pokémon the Pokémon-Amie page shows by its species, and offers
/// Amie's Pokémon to beckon and its stylus to rub with.
pub struct AmiePage {
    pet: Pet,
    memory: Arc<dyn Memory>,
    /// A party member as the player knows it, by nickname or species (`Subscreens.short`).
    call: Name,
    /// Where this game's `Player` keeps what is read of it (`Game.amie_player`).
    fields: PlayerFields,
    /// `Player` as read at this poll, none until it is first asked of.
    now: OnceCell<PlayerRead>,
    /// What the picture of parts is read through, none where it is not read. The GPU draws it:
    /// reading it flushes it from the GPU's copy, right only from its own first byte on: from the
    /// pages round it, `PageCache`'s, it came back wrapped as far round as the buffer lies off a
    /// page, 4 to 8 rows on Omega Ruby and half a column on X, and up to half of it gone.
    drawn: Option<Arc<dyn Memory>>,
    names: Arc<ClassNames>,
    species: Vec<String>,
    /// Where the page keeps its Pokémon's number, its holder `HOLDER` after it.
    at: i64,
    /// Page object -> the vtable it was found with.
    pages: IndexMap<i64, i64>,
    /// The species the page last showed, which Amie opens on.
    last: Option<String>,
    /// `Player` object -> the vtable it was found with.
    players: IndexMap<i64, i64>,
    /// The party's records, which say the Pokémon's nickname (`called`).
    params: PySet,
    /// The number and record `called` last looked up, and what it found.
    called: Option<(i64, Option<i64>, String)>,
    /// `BOTH_SCREENS` and `UNBOUND`, as a test replaces them, where Python's monkeypatches the
    /// module's.
    pub(crate) both_screens: &'static [i64],
    pub(crate) unbound: (i64, i64),
}

impl Deref for AmiePage {
    type Target = Pet;

    fn deref(&self) -> &Pet {
        &self.pet
    }
}

impl DerefMut for AmiePage {
    fn deref_mut(&mut self) -> &mut Pet {
        &mut self.pet
    }
}

impl AmiePage {
    /// What the heap is swept for: the page, which says whose icon its Pokémon is, Amie's
    /// `Player`, which leads to the picture of its parts, and the party's records.
    pub const CLASSES: [&'static str; 3] = [CLASS, PLAYER, pokemon::PARAM_CLASS];

    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        species: Vec<String>,
        call: Name,
    ) -> Self {
        AmiePage::with_number(memory, names, species, call, NUMBER)
    }

    /// `AmiePage(memory, names, species, call, number)`; Python's `drawn` defaults to None.
    pub fn with_number(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        species: Vec<String>,
        call: Name,
        number: i64,
    ) -> Self {
        AmiePage::with_aim(memory, names, species, call, number, None, ORAS_PLAYER)
    }

    /// `AmiePage(...)` with every argument.
    pub fn with_aim(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        species: Vec<String>,
        call: Name,
        number: i64,
        drawn: Option<Arc<dyn Memory>>,
        fields: PlayerFields,
    ) -> Self {
        AmiePage {
            pet: Pet::default(),
            memory,
            call,
            fields,
            now: OnceCell::new(),
            drawn,
            names,
            species,
            at: number,
            pages: IndexMap::new(),
            last: None,
            players: IndexMap::new(),
            params: PySet::new(),
            called: None,
            both_screens: &BOTH_SCREENS,
            unbound: UNBOUND,
        }
    }

    /// The pages and Players a sweep found, by class: all of them, or with `adding` the new
    /// ones; and the party's records.
    pub fn track(&mut self, found: &IndexMap<i64, String>, adding: bool) -> Result<()> {
        let mut kept: IndexMap<&str, IndexMap<i64, i64>> =
            [(CLASS, &self.pages), (PLAYER, &self.players)]
                .into_iter()
                .map(|(kind, have)| {
                    (
                        kind,
                        if adding {
                            have.clone()
                        } else {
                            IndexMap::new()
                        },
                    )
                })
                .collect();
        let mut params = if adding {
            self.params.copy()
        } else {
            PySet::new()
        };
        for (&at, name) in found {
            if let Some(objects) = kept.get_mut(name.as_str()) {
                objects.insert(at, u32(&self.memory.read(at, 4)?, 0)?);
            } else if name == pokemon::PARAM_CLASS {
                params.add(at);
            }
        }
        self.pages = kept.shift_remove(CLASS).unwrap_or_default();
        self.players = kept.shift_remove(PLAYER).unwrap_or_default();
        self.params = params;
        self.called = None;
        self.now = OnceCell::new();
        self.species()?;
        Ok(())
    }

    /// Start a poll, saying nothing: `Player` is read afresh, once, by what asks of it. The
    /// first of the subscreens' polled readers (`Subscreens`), before the stylus's keys and the
    /// moods ask.
    pub fn poll(&mut self, running: Option<&str>) -> Vec<(String, String, Option<Category>)> {
        let _ = running; // read only as asked, and only Amie's readers ask
        self.now = OnceCell::new();
        Vec::new()
    }

    /// `Player` as read at this poll.
    fn player(&self) -> &PlayerRead {
        self.now.get_or_init(|| {
            PlayerRead::new(
                self.memory.clone(),
                self.names.clone(),
                self.players.clone(),
                self.fields,
            )
        })
    }

    /// The species a picture draws the Amie page's Pokémon as, in the game's words, or None.
    pub fn touched(&self, picture: i64, running: Option<&str>) -> Result<Option<String>> {
        if !PAGE_APPS.contains(&running) || self.pages.is_empty() || self.species.is_empty() {
            return Ok(None);
        }
        let memory = &self.memory;
        let material = u32(&memory.read(picture + lyt::PICTURE_MATERIAL, 4)?, 0)?;
        let image = if material != 0 {
            u32(&memory.read(material + lyt::MATERIAL_TEXTURE, 4)?, 0)?
        } else {
            0
        };
        if image == 0 {
            return Ok(None);
        }
        for (&page, &vtable) in &self.pages {
            let head = memory.read(page, self.at + HOLDER + 4)?;
            // A page freed and its memory taken by something else says nothing.
            if u32(&head, 0)? != vtable {
                continue;
            }
            let (number, holder) = (u32(&head, self.at)?, u32(&head, self.at + HOLDER)?);
            if holder == 0 || !(0 < number && number < self.species.len() as i64) {
                continue;
            }
            if let Some(visitor) = self.visitor(picture, holder)? {
                return Ok(Some(visitor));
            }
            if self.first_image(u32(&memory.read(holder, 4)?, 0)?)? == Some(image) {
                let name = &self.species[number as usize];
                return Ok(if name.is_empty() {
                    None
                } else {
                    Some(name.clone())
                });
            }
        }
        Ok(None)
    }

    /// What a picture is called if it draws a Pokémon visiting the page, or None.
    fn visitor(&self, picture: i64, holder: i64) -> Result<Option<String>> {
        let walkers = self.memory.read(holder, WALKERS + WALKER * WALKERS_MOST)?;
        let own_picture = u32(&walkers, WALKERS)?;
        for at in (WALKERS..walkers.len() as i64).step_by(WALKER as usize) {
            let walker = u32(&walkers, at)?;
            let number = u16(&walkers, at + WALKER_NUMBER)?;
            if walker == picture
                && walker != own_picture
                && 0 < number
                && number < self.species.len() as i64
            {
                return Ok(Some(own(
                    VISITOR,
                    &[("pokemon", &self.species[number as usize])],
                )));
            }
        }
        Ok(None)
    }

    /// The species the page shows, or the one it last showed once it has gone, as it may
    /// while Amie runs.
    pub fn species(&mut self) -> Result<Option<String>> {
        for (&page, &vtable) in &self.pages {
            let head = self.memory.read(page, self.at + 4)?;
            let number = u32(&head, self.at)?;
            if u32(&head, 0)? == vtable
                && 0 < number
                && number < self.species.len() as i64
                && !self.species[number as usize].is_empty()
            {
                self.last = Some(self.species[number as usize].clone());
                self.pet.number.set(number);
                break;
            }
        }
        Ok(self.last.clone())
    }

    /// The Pokémon touch mode offers to beckon while Amie runs (`beckon`), the stylus
    /// (`stylus_target`), and a Pokémon too big for the bottom screen brought down or sent back
    /// up (`BOTH_SCREENS`). Nothing read says which screen that one is on, and Regigigas and
    /// Zygarde have no eyes to tell by, so `_down` remembers the edge last pressed, Amie opening
    /// with it on the top screen.
    pub fn targets(&mut self, running: Option<&str>) -> Result<Vec<Target>> {
        if running != Some(AMIE) || self.species()?.is_none() {
            return Ok(Vec::new());
        }
        let mut found = vec![self.beckon(BECKON_SECONDS)?, self.stylus_target()?];
        let shown = self.player().shown()?;
        if self.both_screens.contains(&self.number.get())
            || shown.is_some_and(|shown| (shown.0, shown.1) == self.unbound)
        {
            found.push(self.view()?);
        }
        Ok(found)
    }

    /// The image of texture 0 of a PokeIcon, or None where a link of the chain is not the
    /// class it should be.
    fn first_image(&self, icons: i64) -> Result<Option<i64>> {
        let (memory, names) = (&self.memory, &self.names);
        if icons == 0 || names.of_object(icons)?.as_deref() != Some(pokeicon::ICON_CLASS) {
            return Ok(None);
        }
        let replace = u32(&memory.read(icons + pokeicon::REPLACE, 4)?, 0)?;
        if replace == 0 || names.of_object(replace)?.as_deref() != Some(pokeicon::REPLACE_CLASS) {
            return Ok(None);
        }
        let head = memory.read(replace + pokeicon::TEXTURES, 8)?;
        let (listed, count) = (u32(&head, 0)?, u32(&head, 4)?);
        if listed == 0 || !(0 < count && count <= pokeicon::MAX_TEXTURES) {
            return Ok(None);
        }
        let texture = u32(&memory.read(listed, 4)?, 0)?;
        Ok(if texture != 0 {
            Some(u32(&memory.read(texture + pokeicon::IMAGE, 4)?, 0)?)
        } else {
            None
        })
    }
}

impl Petted for AmiePage {
    fn app(&self) -> &'static str {
        AMIE
    }

    /// The Pokémon by the nickname its player gave it, or else its species:
    /// the party's record `Player` says it draws (`PlayerFields.shown`), of its
    /// species as well, as a save edited by hand can have two Pokémon sharing a constant. With no
    /// `Player` yet it is looked for by its species, and a species two of the party share is said
    /// as that.
    fn called(&mut self) -> Result<String> {
        let species = self.species()?.unwrap_or_default();
        let shown = self.player().shown()?;
        let key = shown.map(|shown| shown.3);
        if self
            .called
            .as_ref()
            .is_none_or(|called| (called.0, called.1) != (self.number.get(), key))
        {
            let mut found = Vec::new();
            for param in self.params.iter() {
                let read = || -> Result<(i64, Option<pokemon::Pokemon>)> {
                    Ok((
                        u32(&self.memory.read(param + pokemon::RECORD_IN_PARAM, 4)?, 0)?,
                        pokemon::read(&*self.memory, &self.names, param, pokemon::SPECIES_MAX)?,
                    ))
                };
                match read() {
                    Ok(pair) => found.push(pair),
                    Err(error) if error.is(Kind::RpcError) => return Ok(species),
                    Err(error) => return Err(error),
                }
            }
            let ours: Vec<(i64, pokemon::Pokemon)> = found
                .into_iter()
                .filter_map(|(opens, one)| one.map(|one| (opens, one)))
                .filter(|(_, one)| one.species == self.number.get())
                .collect();
            let mine: Vec<&(i64, pokemon::Pokemon)> =
                ours.iter().filter(|pair| Some(pair.0) == key).collect();
            let chosen: Vec<&(i64, pokemon::Pokemon)> = if mine.is_empty() {
                ours.iter().collect()
            } else {
                mine
            };
            let mut names: Vec<Option<String>> = Vec::new();
            for (_opens, one) in chosen {
                let name = (self.call)(one);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            let name = if names.len() == 1 {
                names.remove(0)
            } else {
                None
            };
            let name = name.filter(|name| !name.is_empty()).unwrap_or(species);
            self.called = Some((self.number.get(), key, name));
        }
        Ok(self.called.as_ref().expect("looked up above").2.clone())
    }

    /// How the messages name the form Amie draws the Pokémon in (`PlayerFields.shown`), and
    /// None where no Player runs, which takes the species' own.
    fn form(&self) -> Result<Option<String>> {
        Ok(self
            .player()
            .shown()?
            .and_then(|(_species, form, sex, _record)| form_word(form, sex)))
    }

    /// The love command running, by its number; None between two, or where no Player runs.
    fn mood(&self) -> Result<Option<i64>> {
        self.player().mood()
    }

    /// The animation its model plays, by `MOTIONS`' word; None while it stands, or where no
    /// Player runs.
    fn motion(&self) -> Result<Option<&'static str>> {
        self.player().motion()
    }

    /// The Pokémon's affection, fullness and enjoyment as they stand, or None where no Player
    /// runs.
    fn numbers(&self) -> Result<Option<(i64, i64, i64)>> {
        self.player().numbers()
    }

    /// Those of the Pokémon the page shows (`SHOWN`), or None with no page: what R says on the
    /// page, where the game shows them only on its Switch screen, and as Amie opens, before its
    /// script runs.
    fn numbers_before(&self) -> Result<Option<(i64, i64, i64)>> {
        for (&page, &vtable) in &self.pages {
            let head = match self.memory.read(page, self.at + SHOWN + 12) {
                Ok(head) => head,
                Err(error) if error.is(Kind::RpcError) => continue,
                Err(error) => return Err(error),
            };
            let number = u32(&head, self.at)?;
            if u32(&head, 0)? == vtable && 0 < number && number < self.species.len() as i64 {
                return Ok(Some((
                    u32(&head, self.at + SHOWN)?,
                    u32(&head, self.at + SHOWN + 4)?,
                    u32(&head, self.at + SHOWN + 8)?,
                )));
            }
        }
        Ok(None)
    }

    /// The picture of parts drawn last, or None where no Player leads to one, or the emulator
    /// cannot read it safely (`_drawn`).
    fn draw(&self) -> Result<Option<Rc<Picture>>> {
        let Some(drawn) = &self.drawn else {
            return Ok(None);
        };
        let Some(buffer) = self.player().buffer()? else {
            return Ok(None);
        };
        let data = answered(drawn.read(buffer + PICTURE, touch::WIDTH * COLUMN))?;
        Ok(data.map(|data| Rc::new(Picture::new(data))))
    }
}
