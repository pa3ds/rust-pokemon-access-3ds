//! The game's own words for what stands on Sun's field: the kind of trainer a person looks like,
//! each trainer's name, what a sign and a thing say, and the building behind a door (spike 291).
//!
//! **People.** Every trainer record names its trainer (`zones.TRAINER_FLAGS`), whose file in
//! `a/1/0/5` gives their class at +0x00: text file 106 the classes, 105 the names. Each class says
//! the model it is drawn as (`CLASS_MODEL`), and a model is what every trainer of its classes is
//! (`_drawn`): "Youngster", "Pokémon Trainer Hau", "Hala". Where its classes are two words, a model
//! two trainers or more stand as, all of one class, is that class, as gen 6's sprites are (spike
//! 90). The trainer standing on their own record is their class and name, "Youngster Jimmy", with
//! `[pa3ds.extras] trainer_names` on: the game shows a trainer's name as the battle starts, "You
//! are challenged by", and X, Y and ORAS name trainers by their look alone. So is a person whose own
//! script battles as a trainer drawn as they are (`battling`): one who asks for the battle, or who
//! waits until a place's others are beaten, stands on a person's record. A Pokémon's model is
//! its species, "Meowth": the field's models (`sm.VersionLayout`) are model n file n, a Pokémon's
//! tagged with its national number as gen 6's are (`gen6.rom.people`), Meowth's `0x77` `pm0052`.
//!
//! **Signs and things** say what their zone's script shows first (`script`): a sign a line of story
//! file 21 (Ultra Sun's 23, `sm.VersionLayout`), its first line its name, "Trainer Tips", "Route
//! 1"; anything else read by facing it a line of its zone's own story file, its first sentence its
//! name, "It's a Wii U!".
//!
//! **Doors** in from outdoors, or from a cave's kind of ground, are named for what the **Town Map**
//! (file 0, `sm.VersionLayout`) lists, records of 0x2c bytes:
//!
//! ```text
//! +0x00 u32 the island    +0x04 u32 the zone (0xffff none)    +0x08 u32 how it is marked: 0 a
//! Pokémon Center on the map, 0x0b a facility of the town (0x11 in Ultra Sun), 3 a place to
//! fly to
//! +0x0c u32 x, +0x10 u32 z, where the map marks it, in the world's units, or both 0
//! +0x24 u16 its line of system text file 100: "Pokémon Center", "Apparel Shop", "Salon"
//! ```
//!
//! A facility's line is one line of words; the file's lines of sentences are the map's
//! descriptions, which some records of a route hold, and they name no door. In turn:
//!
//! 1. A **marked** facility is the door into a building of its town nearest its mark, where that
//!    door is within `AT` cells (a Pokémon Center's mark is its door's place to the unit, 12 of 16)
//!    or within `MARKED` cells with no other nearly as near (`APART`): the Hau'oli shops' marks are
//!    1.2 to 3.9 cells from their doors. A building walked into where no door is counts, an
//!    opening into a room (`into_building`), and a facility of no zone is one of its island's:
//!    Hau'oli City's Shopping Mall is both, its mark 1.3 cells from an entrance eight cells wide.
//! 2. A **kind** of building, its zone's music (`ROW_MUSIC`), behind doors in two towns or more, is
//!    the one facility every one of those towns lists that a kind in more towns has not taken, and
//!    the one its marked doors were, where any were: X's rule (spike 86). 14 is every Pokémon
//!    Center, 25 the Apparel Shops, 24 the Salons and 22 the Malasada Shops. A place that lists no
//!    facility is left out: Mount Hokulani's Center is listed under Route 10's zone, and Mount
//!    Lanakila's under no zone of its own.
//! 3. A **plate**, a building's sign (`PLATE`), names the door nearest it within `NEAR` cells with
//!    no other nearly as near, by its first line, unless that line is a place's name: "Ferry
//!    Terminal", "Malie Library". A plate of one line says no more than its door's name, a **door
//!    sign** (`Navigator`'s `door_sign`).
//!
//! The words are the ROM's, in the player's language, and the pairing never reads a word, so it
//! pairs the same doors in every language.
//!
//! Bound by:
//! - ADR-0008: the game's words come out of the player's own ROM, in their language.
//! - ADR-0023: the game's own word comes behind the player's names and ahead of the shipped.
//! - ADR-0017: a trainer's own name, which the game shows only as the battle starts, is an Extra.

use crate::core::SyncRefCell;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::rom::Rom;
use crate::core::words::own;
use crate::games::common::field::things::{
    FURNITURE_SOURCE, MODEL_SOURCE, WARP_SOURCE, source_kind, source_number,
};
use crate::games::common::garc::{garc_files, garc_spans, message_lines, plain};
use crate::games::common::species_tags::{model_tags, tagged_species_with};
use crate::games::common::text::{Token, tokens};
use crate::games::sm::field::reader::{CELL, place_of};
use crate::games::sm::field::zones::{self as sm_zones, Record, SunZones};
use crate::games::sm::layout_of;
use crate::games::sm::rom::script;
use crate::games::sm::rom::text::TEXT_ARCHIVES;
use crate::py::{self, Error, Kind, Result};

/// The story text, a language an archive beside its system text's: `a/0/4/2` English.
///
/// `STORY_ARCHIVES`: a function, since a constant cannot hold the archives' new names.
pub fn story_archives() -> IndexMap<&'static str, String> {
    TEXT_ARCHIVES
        .iter()
        .map(|&(language, archive)| (language, archive.replace("a/0/3/", "a/0/4/")))
        .collect()
}
/// `FACILITIES`, `TRAINER_NAMES` and `TRAINER_CLASSES`: system text files, numbered as Sun numbers
/// them (`sm.VersionLayout`). The signs' story file, the trainers' and the classes' archives are
/// the layout's: story file 21 in Sun, "Route 1", "Trainer Tips"; a trainer's file gives its class
/// at +0x00, and a class's file, its +0x08 u16 the field model it is drawn as: Youngster `0x43`,
/// the Pokémon Trainer who is Hau `0x04`, the Island Kahuna who is Hala `0x1b` (spike 291).
pub const FACILITIES: i64 = 100;
pub const TRAINER_NAMES: i64 = 105;
pub const TRAINER_CLASSES: i64 = 106;
pub const TRAINER_CLASS: i64 = 0x00;
pub const CLASS_MODEL: i64 = 0x08;
/// System text file 55, the species' names by national number.
pub const SPECIES: i64 = 55;
/// System text file 114, the forms' names (`common.forms`).
pub const FORM_NAMES: i64 = 114;
/// System text file 82, the rides' names, a line a ride: "Tauros Charge", "Stoutland Search",
/// "Machamp Shove", "Mudsdale Gallop", "Lapras Paddle" and "Sharpedo Jet" at lines 0, 2, 3, 5, 6
/// and 7.
pub const RIDES: i64 = 82;
/// The line of `RIDES` that names the ride breaking a rock on land (`zones.ROCKS`).
pub const TAUROS_CHARGE: i64 = 0;
/// The line of `RIDES` that names the ride pushing a boulder (`zones.Puzzle`).
pub const MACHAMP_SHOVE: i64 = 3;
/// The line of `RIDES` that names the ride over rough ground (`walls.ROUGH`).
pub const MUDSDALE_GALLOP: i64 = 5;
/// The line of `RIDES` that names the ride over water (`walls.WATER`).
pub const LAPRAS_PADDLE: i64 = 6;
/// The line of `RIDES` that names the ride breaking a rock in the water (`zones.WATER_ROCKS`).
pub const SHARPEDO_JET: i64 = 7;
/// The Pokémon's battle models, nine files a model (`tagged_species`).
pub const BATTLE_MODELS: &str = "a/0/9/4";
pub const BATTLE_MODEL_FILES: i64 = 9;
/// The file of a battle model's nine that carries its tag alone: the first carries others too,
/// Cosmog's `pm0871` beside Cosmoem's `pm0872`, and the last two none.
pub const BATTLE_MODEL_TAGGED: i64 = 2;
/// The first species a model may tag apart from its number, Chespin: Kalos's and Alola's are
/// tagged in another order, Stufful `pm0852`, and every tag below is the species itself (spike
/// 291).
pub const RETAGGED: i64 = 650;
pub const TOWN_MAP_RECORD: i64 = 0x2C;
pub const TOWN_MAP_LINE: i64 = 0x24;
pub const MARKED_CENTER: i64 = 0x00;
pub const MARKED_FACILITY: i64 = 0x0B;
/// How a facility of a town is marked: 0x0b in Sun, 79 records, and 0x11 in Ultra Sun, 88, the
/// same seven of them placed on the map in each. Neither game holds the other's mark (spike 331).
/// Python's is a `frozenset`, only tested.
pub const FACILITY_MARKS: [i64; 2] = [MARKED_FACILITY, 0x11];
pub const NO_ZONE: i64 = 0xFFFF;
/// A zone-table row's +0x00 u16, the music the zone plays: shops of one kind share theirs, and a
/// town's plain houses play the town's.
pub const ROW_MUSIC: i64 = 0x00;
/// A zone-table row's +0x0c u16, the zone's own file of story text.
pub const ROW_STORY: i64 = 0x0C;
/// A sign's kind (`zones.THING_KIND`) for a building's or a place's sign, beside a route's, a
/// town's, a direction sign and the others (`zones.SIGNS`).
pub const PLATE: i64 = 0x12;
/// Cells a Pokémon Center's mark, a facility's mark and a plate may be from the door they name.
/// The plates measured stand 5.4 to 15.8 cells from their doors, the next door 2.4 to 13 times as
/// far.
pub const AT: f64 = 1.0;
/// Cells a Pokémon Center's mark, a facility's mark and a plate may be from the door they name.
/// The plates measured stand 5.4 to 15.8 cells from their doors, the next door 2.4 to 13 times as
/// far.
pub const MARKED: f64 = 4.0;
/// Cells a Pokémon Center's mark, a facility's mark and a plate may be from the door they name.
/// The plates measured stand 5.4 to 15.8 cells from their doors, the next door 2.4 to 13 times as
/// far.
pub const NEAR: f64 = 16.0;
/// How much further the next door must be than the nearest for a mark or a plate to be the
/// nearest's, as X's plates (`gen6.rom.plates`).
pub const APART: f64 = 1.5;
/// A sentence's stops: ".", "!", "?", "…", or the full-width stops Japanese and Chinese end one
/// with (`SENTENCE`).
const STOPS: [char; 7] = [
    '.', '!', '?', '\u{2026}', '\u{3002}', '\u{ff01}', '\u{ff1f}',
];
/// The controls that put a value the game fills in into a line: 0x100 a name, 0x101 a Pokémon's,
/// 0x102 a number, opening 1,200 of the story's lines in English and Japanese (spike 291).
pub const VALUES: (i64, i64) = (0x100, 0x200);
/// What a name may open on besides a letter or a digit: a quotation, or a pause, "...Heh".
pub const OPENING: &str = "“「『«\"(¡¿….";
pub const FULL_STOPS: &str = ".。";
/// Characters a thing's first sentence may run to and be its name: a longer one is a passage,
/// not a name, and the thing stays an object.
pub const LONGEST: usize = 100;

/// (zone, source): a place, as the names key one.
pub type Slot = (i64, i64);

/// `SENTENCE.match(text)`: a sentence to its stop, `.+?[stops](?=\s|$)` with `re.DOTALL`, as the
/// characters it runs to. The `regex` crate has no look-ahead, so the pattern is walked by hand:
/// at least one character, then the first stop followed by whitespace or the end.
fn sentence_match(chars: &[char]) -> Option<usize> {
    (1..chars.len()).find_map(|i| {
        (STOPS.contains(&chars[i]) && chars.get(i + 1).is_none_or(|&next| py::is_space(next)))
            .then_some(i + 1)
    })
}

/// What the game's own words call Sun's people, signs, things and doors.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SunGameText {
    /// Model -> the kind of trainer drawn as it.
    pub sprites: IndexMap<i64, String>,
    /// (zone, record) -> the trainer standing on it, class and name: none unless
    /// `[pa3ds.extras] trainer_names` asks for them.
    pub trainers: IndexMap<(i64, i64), String>,
    pub places: IndexMap<Slot, String>,
    /// A `frozenset` only tested.
    pub door_signs: HashSet<Slot>,
    pub text: Option<StoryText>,
    /// The system text, read a file as it is asked for: Kukui's call is file 34.
    pub system: Option<StoryText>,
    /// The species' names by national number (`SPECIES`).
    pub species: Vec<String>,
    /// The rides' names by their line (`RIDES`).
    pub rides: Vec<String>,
    /// The trainers' own names by their trainer's number (`TRAINER_NAMES`): Hau is 6.
    pub trainer_names: Vec<String>,
}

impl SunGameText {
    /// What the game calls a species, by its national number, or None for none.
    pub fn species_name(&self, number: i64) -> Option<String> {
        if 0 < number && number < self.species.len() as i64 {
            Some(self.species[number as usize].clone()).filter(|name| !name.is_empty())
        } else {
            None
        }
    }

    /// What the game calls a trainer, by their number, or None for none: a scene's
    /// `TRAINER`.
    pub fn trainer_name(&self, number: i64) -> Option<String> {
        if 0 <= number && number < self.trainer_names.len() as i64 {
            Some(self.trainer_names[number as usize].clone()).filter(|name| !name.is_empty())
        } else {
            None
        }
    }

    /// What the game calls a ride, by its line of `RIDES`, or None for none.
    pub fn ride(&self, line: i64) -> Option<String> {
        if 0 <= line && line < self.rides.len() as i64 {
            Some(self.rides[line as usize].clone()).filter(|name| !name.is_empty())
        } else {
            None
        }
    }

    /// A line by its file and number, as the ROM has it, of the story text (`story`) or of
    /// the system text (`text`, its files by Sun's numbers whichever version): what a scene
    /// follows (`games.common.scenes`), on the field or in Kukui's call, and the names it says.
    pub fn line(&self, archive: &str, file: i64, number: i64) -> Result<Option<Vec<u8>>> {
        let lines = match archive {
            "story" => self.text.as_ref(),
            "text" => self.system.as_ref(),
            _ => None,
        };
        match lines {
            None => Ok(None),
            Some(lines) => lines.raw(file, Some(number)),
        }
    }

    pub fn sprite(&self, model: i64) -> Option<String> {
        self.sprites.get(&model).cloned()
    }

    /// What the game calls a slot on a map: a trainer's own record, a sign, a thing, or the
    /// building behind a door.
    pub fn place(&self, zone: i64, slot: i64) -> Option<String> {
        if source_kind(slot) == MODEL_SOURCE {
            return self.trainers.get(&(zone, source_number(slot))).cloned();
        }
        self.places.get(&(zone, slot)).cloned()
    }

    /// Whether a slot is a plate that says only the name of its door.
    pub fn door_sign(&self, zone: i64, slot: i64) -> bool {
        self.door_signs.contains(&(zone, slot))
    }

    /// Every name, out of the ROM in `language`, each trainer's own with `trainer_names`. A
    /// RomError where Sun has no text in it or a table is not what Sun has.
    pub fn load(
        rom: &Rom,
        language: &str,
        zones: &SunZones,
        trainer_names: bool,
    ) -> Result<SunGameText> {
        let Some(story) = story_archives().get(language).cloned() else {
            return Err(Error::new(
                Kind::RomError,
                format!("Sun has no text in {}", py::repr(language)),
            ));
        };
        let stories = garc_files(&rom.read(&story)?)?;
        let layout = layout_of(rom.title_id);
        let mut tables: Vec<Vec<String>> =
            [FACILITIES, TRAINER_NAMES, TRAINER_CLASSES, SPECIES, RIDES]
                .iter()
                .map(|&number| zones.text.lines(number).to_vec())
                .collect();
        if !tables.iter().all(|table| !table.is_empty()) {
            return Err(Error::new(
                Kind::RomError,
                "the system text has too few files",
            ));
        }
        let rides = tables.pop().expect("five files read");
        let species = tables.pop().expect("five files read");
        let classes = tables.pop().expect("five files read");
        let names = tables.pop().expect("five files read");
        let facilities = tables.pop().expect("five files read");
        let trainers: Vec<i64> = garc_files(&rom.read(layout.trainers)?)?
            .iter()
            .map(|data| {
                data.get(TRAINER_CLASS as usize)
                    .map_or(-1, |&class| class as i64)
            })
            .collect();
        let mut models: Vec<i64> = Vec::new();
        for data in garc_files(&rom.read(layout.classes)?)? {
            models.push(if data.len() as i64 > CLASS_MODEL + 1 {
                u16(&data, CLASS_MODEL)?
            } else {
                -1
            });
        }
        let town_map = garc_files(&rom.read(layout.town_map)?)?;
        let Some(first) = town_map.first() else {
            return Err(Error::new(
                Kind::RomError,
                format!("{} is empty", layout.town_map),
            ));
        };
        let mut text = Story::new(Arc::new(stories), zones);
        let system = &zones.text.archive;
        let (mut sprites, mut own_names) = people(zones, &trainers, &classes, &names, &models);
        if trainer_names {
            own_names.extend(battling(rom, zones, &trainers, &classes, &names, &models)?);
        }
        sprites.extend(pokemon(rom, &species)?);
        let (signs, things) = signs_and_things(rom, zones, &mut text)?;
        let mut places: IndexMap<Slot, String> = things;
        let (doors, door_signs) = self::doors(zones, first, &facilities, &signs)?;
        for (slot, said) in signs_named(&signs)? {
            places.insert(slot, said);
        }
        places.extend(doors);
        let system = (0..system.len() as i64)
            .map(|n| {
                let file = system.get(layout.system(n) as usize).cloned();
                file.ok_or_else(|| Error::index("list index out of range"))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(SunGameText {
            sprites,
            trainers: if trainer_names {
                own_names
            } else {
                IndexMap::new()
            },
            places,
            door_signs,
            text: Some(text.text),
            system: Some(Story::new(Arc::new(system), zones).text),
            species,
            rides,
            trainer_names: names,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sign {
    pub area: i64,
    pub record: Record,
    /// Its first page's words, its lines kept.
    pub said: String,
}

/// The story text's files and those read so far: `_Story`'s own, which `SunGameText` keeps after
/// loading as the Python keeps its `_Story`, whose zones it never asks of again.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoryText {
    /// Python's `Sequence[bytes]`: the system text's are its archive's own (`SunText.archive`), by
    /// Sun's numbers.
    files: Arc<Vec<Vec<u8>>>,
    read: SyncRefCell<HashMap<i64, Vec<Vec<u8>>>>,
}

impl StoryText {
    fn raw(&self, number: i64, index: Option<i64>) -> Result<Option<Vec<u8>>> {
        if !self.read.borrow().contains_key(&number) {
            let found = match self.files.get(number as usize) {
                None => Ok(Vec::new()),
                Some(file) => match message_lines(file) {
                    Err(error) if error.is(Kind::IndexError) || error.is(Kind::RomError) => {
                        Ok(Vec::new())
                    }
                    other => other,
                },
            }?;
            self.read.borrow_mut().insert(number, found);
        }
        let read = self.read.borrow();
        let lines = &read[&number];
        Ok(match index {
            Some(index) if 0 <= index && index < lines.len() as i64 => {
                Some(lines[index as usize].clone())
            }
            _ => None,
        })
    }

    pub fn line(&self, number: i64, index: Option<i64>) -> Result<Option<String>> {
        let raw = self.raw(number, index)?;
        Ok(raw.map(|raw| plain(&raw)).filter(|said| !said.is_empty()))
    }
}

/// The story text, or the system text, its files read as they are asked for.
struct Story<'a> {
    text: StoryText,
    zones: &'a SunZones,
}

impl<'a> Story<'a> {
    fn new(files: Arc<Vec<Vec<u8>>>, zones: &'a SunZones) -> Self {
        Story {
            text: StoryText {
                files,
                read: SyncRefCell::new(HashMap::new()),
            },
            zones,
        }
    }

    fn raw(&mut self, number: i64, index: Option<i64>) -> Result<Option<Vec<u8>>> {
        self.text.raw(number, index)
    }

    fn line(&mut self, number: i64, index: Option<i64>) -> Result<Option<String>> {
        self.text.line(number, index)
    }

    /// A line of a zone's own story file, or None where it holds a value the game fills in,
    /// a name or a number, which the words alone leave a gap for: "'s House", "の いえ".
    fn of_zone(&mut self, zone: Option<i64>, index: Option<i64>) -> Result<Option<String>> {
        let number = zone.and_then(|zone| self.zones.row(zone, ROW_STORY, 2));
        let Some(number) = number else {
            return Ok(None);
        };
        let Some(raw) = self.raw(number, index)? else {
            return Ok(None);
        };
        match tokens(&raw) {
            Err(error) if error.is(Kind::ValueError) => return Ok(None),
            Err(error) => return Err(error),
            Ok(found) => {
                if found.iter().any(|token| {
                    matches!(token, Token::Control(control)
                        if VALUES.0 <= control.code && control.code < VALUES.1)
                }) {
                    return Ok(None);
                }
            }
        }
        let said = plain(&raw);
        Ok(if said.is_empty() { None } else { Some(said) })
    }
}

/// Model -> the kind of trainer it is, and (zone, record) -> each trainer record's own.
///
/// A model the classes are drawn as (`CLASS_MODEL`), all of one word, is that word, and its name
/// too where every trainer of them has the one: "Pokémon Trainer Hau", "Island Kahuna Hala". A
/// model of classes of two words, Collector's and a Pokémon Trainer's, is named by the trainers
/// standing as it instead, as gen 6's are.
pub(crate) fn people(
    zones: &SunZones,
    trainers: &[i64],
    classes: &[String],
    names: &[String],
    models: &[i64],
) -> (IndexMap<i64, String>, IndexMap<(i64, i64), String>) {
    let mut sprites = drawn(trainers, classes, names, models);
    let mut standing: IndexMap<i64, Vec<i64>> = IndexMap::new();
    let mut own_names: IndexMap<(i64, i64), String> = IndexMap::new();
    for area in zones.areas.values() {
        for record in area.trainers.iter().flatten() {
            if !(0 < record.kind && record.kind < trainers.len() as i64)
                || !(0 <= trainers[record.kind as usize]
                    && trainers[record.kind as usize] < classes.len() as i64)
            {
                continue;
            }
            standing.entry(record.code).or_default().push(record.kind);
            let (kind, name) = (
                &classes[trainers[record.kind as usize] as usize],
                at(names, record.kind),
            );
            if !kind.is_empty()
                && !name.is_empty()
                && let Some(zone) = record.zone
            {
                own_names.insert((zone, record.number), format!("{kind} {name}"));
            }
        }
    }
    for (&model, numbers) in &standing {
        let kinds: HashSet<i64> = numbers
            .iter()
            .map(|&number| trainers[number as usize])
            .collect();
        if sprites.contains_key(&model) || numbers.len() < 2 || kinds.len() != 1 {
            continue;
        }
        let kind = &classes[*kinds.iter().next().expect("one kind") as usize];
        let who: HashSet<&str> = numbers.iter().map(|&number| at(names, number)).collect();
        if !kind.is_empty() {
            let said = if who.len() == 1 && who.iter().all(|name| !name.is_empty()) {
                format!("{kind} {}", who.iter().next().expect("one name"))
            } else {
                kind.clone()
            };
            sprites.insert(model, said);
        }
    }
    (sprites, own_names)
}

/// (zone, record) -> the person whose script battles as one trainer drawn as they are, class
/// and name: 31 people of Ultra Sun and 16 of Sun. Not a look only one name is drawn as, which is
/// that person already (Captain Kiawe), nor two alike who battle together (the preschoolers Harper
/// and Sarah), which nothing tells apart.
fn battling(
    rom: &Rom,
    zones: &SunZones,
    trainers: &[i64],
    classes: &[String],
    names: &[String],
    models: &[i64],
) -> Result<IndexMap<(i64, i64), String>> {
    let shared = garc_files(&rom.read(script::SHARED)?)?;
    let files = sm_zones::AreaFiles::of(rom)?;
    battling_by(
        &shared,
        &|number| files.read(number, sm_zones::SCRIPTS),
        zones,
        trainers,
        classes,
        names,
        models,
    )
}

/// `battling`, given the global scripts and what reads an area's own, where the Python's test
/// monkeypatches what it reads them with.
pub(crate) fn battling_by(
    shared: &[Vec<u8>],
    scripts_of: &dyn Fn(i64) -> Result<Option<Vec<u8>>>,
    zones: &SunZones,
    trainers: &[i64],
    classes: &[String],
    names: &[String],
    models: &[i64],
) -> Result<IndexMap<(i64, i64), String>> {
    let mut drawn: HashMap<i64, HashSet<&str>> = HashMap::new();
    let mut who: HashMap<i64, (i64, String)> = HashMap::new();
    for (number, &kind) in trainers.iter().enumerate() {
        let number = number as i64;
        let name = at(names, number);
        if !name.is_empty() && 0 <= kind && kind < models.len().min(classes.len()) as i64 {
            let model = models[kind as usize];
            drawn.entry(model).or_default().insert(name);
            who.insert(
                number,
                (model, format!("{} {name}", classes[kind as usize])),
            );
        }
    }
    let shared = script::battling(shared)?;
    let mut out: IndexMap<(i64, i64), String> = IndexMap::new();
    for (&number, area) in &zones.areas {
        let own_scripts = match scripts_of(number)? {
            Some(packed) if script::fights(&packed) => script::scripts(&packed)?,
            _ => Vec::new(),
        };
        for (index, part) in area.people.iter().enumerate() {
            let one = own_scripts.get(index).and_then(Option::as_ref);
            for record in part {
                let Some(zone) = record.zone else {
                    continue;
                };
                if drawn.get(&record.code).map_or(0, HashSet::len) < 2 {
                    continue;
                }
                let battled = if record.script >= script::SHARED_FROM {
                    shared.get(&record.script).cloned().unwrap_or_default()
                } else {
                    match one {
                        None => HashSet::new(),
                        Some(one) => one.battles(record.script)?,
                    }
                };
                let said: HashSet<&str> = battled
                    .iter()
                    .map(|trainer| {
                        who.get(trainer)
                            .map_or((-1, ""), |(model, name)| (*model, name.as_str()))
                    })
                    .filter(|&(model, _name)| model == record.code)
                    .map(|(_model, name)| name)
                    .collect();
                if said.len() == 1 {
                    let said = said.into_iter().next().expect("one name");
                    out.insert((zone, record.number), said.to_string());
                }
            }
        }
    }
    Ok(out)
}

/// Model -> what every trainer of the classes drawn as it is. Two trainers or more of one name
/// are that person: "Pokémon Trainer Hau" where their classes are one word, "Hala" where he is
/// the Island Kahuna and the Elite Four. Otherwise the word of most of them, "Youngster", where
/// it is twice any other's, and nothing where it is not. A model of one named trainer says
/// nothing: the Trial Guide Ben is one of a look every male guide shares, but Captain Kiawe and
/// Lusamine are themselves, which the ROM cannot tell apart, so the shipped table
/// (`data/sm/*/sprites.ftl`) says which. Classes no
/// trainer is (the player's) say nothing, and nor do the table's blanks, named "●●●" or nothing
/// beside trainers named.
pub(crate) fn drawn(
    trainers: &[i64],
    classes: &[String],
    names: &[String],
    models: &[i64],
) -> IndexMap<i64, String> {
    let mut numbers: IndexMap<i64, Vec<i64>> = IndexMap::new();
    for (number, &kind) in trainers.iter().enumerate() {
        let number = number as i64;
        let name = at(names, number);
        if number != 0
            && 0 <= kind
            && kind < models.len() as i64
            && kind < classes.len() as i64
            && models[kind as usize] >= 0
            && (name.is_empty() || name.chars().any(py::is_alpha))
        {
            numbers
                .entry(models[kind as usize])
                .or_default()
                .push(number);
        }
    }
    let mut sprites: IndexMap<i64, String> = IndexMap::new();
    for (&model, every) in &numbers {
        // Nameless trainers are blanks beside named ones (Ilima's, two grunts among 13), and only
        // where none is named, as the Aether Foundation's staff, are they the trainers.
        let named: Vec<i64> = every
            .iter()
            .copied()
            .filter(|&number| !at(names, number).is_empty())
            .collect();
        let of_model = if named.is_empty() {
            every.clone()
        } else {
            named
        };
        if of_model.len() == 1 && !at(names, of_model[0]).is_empty() {
            continue;
        }
        // `Counter(...).most_common(2)`: by count, ties in the order first met.
        let mut counts: IndexMap<&str, i64> = IndexMap::new();
        for &number in &of_model {
            *counts
                .entry(classes[trainers[number as usize] as usize].as_str())
                .or_default() += 1;
        }
        let mut words: Vec<(&str, i64)> = counts.into_iter().collect();
        words.sort_by_key(|word| Reverse(word.1));
        words.truncate(2);
        let who: HashSet<&str> = of_model.iter().map(|&number| at(names, number)).collect();
        // Mina in the Ultra games: one person under two titles, whose trainers have no name.
        if who == HashSet::from([""])
            && classes
                .iter()
                .zip(models)
                .filter(|&(_word, &drawn)| drawn == model)
                .map(|(word, _drawn)| word)
                .collect::<HashSet<_>>()
                .len()
                > 1
        {
            continue;
        }
        let name = if who.len() == 1 && of_model.len() >= 2 {
            *who.iter().next().expect("one name")
        } else {
            ""
        };
        // The word of most of them, twice any other's: a look the Janitors share with the
        // Flareon User, the Veterans with the GAME FREAK of the Battle Tree.
        let mut word = if words.len() == 1 || words[0].1 >= 2 * words[1].1 {
            words[0].0
        } else {
            ""
        };
        if !name.is_empty() && words.len() > 1 {
            word = ""; // one person of two titles is their name alone: Hala
        }
        let said = if !word.is_empty() && !name.is_empty() {
            format!("{word} {name}")
        } else if !name.is_empty() {
            name.to_string()
        } else {
            word.to_string()
        };
        if !said.is_empty() {
            sprites.insert(model, said);
        }
    }
    sprites
}

/// Model -> the Pokémon it draws, for a model tagged with one.
fn pokemon(rom: &Rom, species: &[String]) -> Result<IndexMap<i64, String>> {
    let retagged = tagged_species_with(
        rom,
        BATTLE_MODELS,
        BATTLE_MODEL_FILES,
        BATTLE_MODEL_TAGGED,
        Some(RETAGGED..species.len() as i64),
    )?;
    let models = layout_of(rom.title_id).field_models;
    let (start, spans) = garc_spans(rom, models)?;
    let mut out: IndexMap<i64, String> = IndexMap::new();
    for (model, &span) in spans.iter().enumerate() {
        let tags = model_tags(rom, models, start, span)?;
        if tags.len() != 1 {
            continue;
        }
        let tag = *tags.iter().next().expect("one tag");
        let number = if tag < RETAGGED {
            Some(tag)
        } else {
            retagged.get(&tag).copied()
        };
        if let Some(number) = number {
            let name = at(species, number);
            if !name.is_empty() {
                out.insert(model as i64, name.to_string());
            }
        }
    }
    Ok(out)
}

/// Every sign with its words, and every other thing named by its first sentence.
fn signs_and_things(
    rom: &Rom,
    zones: &SunZones,
    text: &mut Story,
) -> Result<(Vec<Sign>, IndexMap<Slot, String>)> {
    let files = sm_zones::AreaFiles::of(rom)?;
    let signs_file = layout_of(rom.title_id).sign_text;
    let mut signs: Vec<Sign> = Vec::new();
    let mut things: IndexMap<Slot, String> = IndexMap::new();
    for (&number, area) in &zones.areas {
        let Some(packed) = files.read(number, sm_zones::SCRIPTS)? else {
            continue;
        };
        let zone_scripts = script::scripts(&packed)?;
        for (part, records) in area.things.iter().enumerate() {
            let found = zone_scripts.get(part).and_then(Option::as_ref);
            for record in records {
                let (Some(found), Some(zone)) = (found, record.zone) else {
                    continue;
                };
                let slot = (zone, place_of(FURNITURE_SOURCE, record.x, record.z)?);
                // A sign of no line of the signs' file says its zone's own, as the Battle Tree's
                // board, "Welcome to the Battle Tree!".
                if record.when.is_none() && sm_zones::SIGNS.contains(&record.kind) {
                    let line = found.line(record.code, Some(1))?;
                    let said = text.line(signs_file, line)?;
                    if let Some(said) = said {
                        signs.push(Sign {
                            area: number,
                            record: record.clone(),
                            said,
                        });
                        continue;
                    }
                }
                let line = found.line(record.code, None)?;
                let said = text.of_zone(record.zone, line)?;
                // Anything else is named only where its words are a board's, a name alone or
                // over a slogan: a sentence named nothing, "It's Cosmog's bed..." in Kukui's lab
                // (sun_kukui_research_lab_2), and the list says "object".
                let name = if sm_zones::SIGNS.contains(&record.kind) {
                    sentence(said.as_deref())
                } else {
                    board(said.as_deref())
                };
                if let Some(name) = name {
                    things.entry(slot).or_insert(name);
                }
            }
        }
    }
    Ok((signs, things))
}

/// Each sign by its first line, as a sign: "Route 1 sign", "Trainer Tips sign".
pub(crate) fn signs_named(signs: &[Sign]) -> Result<Vec<(Slot, String)>> {
    let mut out: Vec<(Slot, String)> = Vec::new();
    for sign in signs {
        let head = py::strip(sign.said.split('\n').next().unwrap_or(""));
        if !head.is_empty()
            && let Some(zone) = sign.record.zone
        {
            out.push((
                (
                    zone,
                    place_of(FURNITURE_SOURCE, sign.record.x, sign.record.z)?,
                ),
                own("sign-saying", &[("text", &head)]),
            ));
        }
    }
    Ok(out)
}

/// A board's name: its first line where the next is a slogan in quotation marks, as a
/// building's board has, "Hau'oli Police Station" over "“Keep our roads safe!”" (`_sentence`),
/// or all it says where that is one line no mark closes, "Burnet Building"; None for anything
/// else.
pub(crate) fn board(said: Option<&str>) -> Option<String> {
    let lines: Vec<&str> = said
        .unwrap_or("")
        .split('\n')
        .map(py::strip)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.len() == 1 && lines[0].chars().next_back().is_some_and(py::is_alnum) {
        return sentence(said);
    }
    if lines.len() > 1
        && lines[1]
            .chars()
            .next()
            .is_some_and(|opening| OPENING.contains(opening))
        && sentence_match(&lines[0].chars().collect::<Vec<char>>()).is_none()
    {
        return sentence(said);
    }
    None
}

/// What a thing is called by what it says: its first sentence, its lines run together, or
/// its first line where the next is a slogan in quotation marks, as a building's board has,
/// "Hau'oli Police Station" over "“Keep our roads safe!”". None where that is too long to be a
/// name, says no word, or opens on a value the game fills in, a name: "'s House".
pub(crate) fn sentence(said: Option<&str>) -> Option<String> {
    let lines: Vec<&str> = said
        .unwrap_or("")
        .split('\n')
        .map(py::strip)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let first: Vec<char> = lines[0].chars().collect();
    let mut sentence: Vec<char> = if lines.len() > 1
        && lines[1]
            .chars()
            .next()
            .is_some_and(|opening| OPENING.contains(opening))
        && sentence_match(&first).is_none()
    {
        first
    } else {
        let words: Vec<char> = py::split(&lines.join(" ")).join(" ").chars().collect();
        let found: Vec<char> = match sentence_match(&words) {
            Some(end) => words[..end].to_vec(),
            None => words,
        };
        py::strip(&found.iter().collect::<String>())
            .chars()
            .collect()
    };
    if sentence.len() > LONGEST
        || !sentence.iter().any(|&letter| py::is_alnum(letter))
        || !(py::is_alnum(sentence[0]) || OPENING.contains(sentence[0]))
    {
        return None;
    }
    // A name is said in a list, "It's Meowth's bed, 2 of 9": its one full stop goes, "!" stays.
    let last = sentence[sentence.len() - 1];
    let before = sentence.len().checked_sub(2).map(|at| sentence[at]);
    if FULL_STOPS.contains(last) && before.is_some_and(|before| !FULL_STOPS.contains(before)) {
        sentence.pop();
    }
    Some(sentence.into_iter().collect())
}

#[derive(Debug, Clone, PartialEq)]
struct Door {
    area: i64,
    record: Record,
}

impl Door {
    fn slot(&self) -> Result<Slot> {
        let zone = self.record.zone.expect("a door's zone");
        Ok((zone, place_of(WARP_SOURCE, self.record.x, self.record.z)?))
    }
}

/// The building behind each door in from outdoors, and the plates that say only that.
pub(crate) fn doors(
    zones: &SunZones,
    town_map: &[u8],
    facilities: &[String],
    signs: &[Sign],
) -> Result<(IndexMap<Slot, String>, HashSet<Slot>)> {
    let mut doors: Vec<Door> = Vec::new();
    for (&number, area) in &zones.areas {
        for record in area.warps.iter().flatten() {
            if into_building(zones, record)? {
                doors.push(Door {
                    area: number,
                    record: record.clone(),
                });
            }
        }
    }
    let mut music: IndexMap<Slot, i64> = IndexMap::new();
    for door in &doors {
        music.insert(door.slot()?, self::music(zones, door.record.leads_to)?);
    }
    let mut town: IndexMap<Slot, Option<i64>> = IndexMap::new();
    for door in &doors {
        town.insert(
            door.slot()?,
            zones.place_index(door.record.zone.unwrap_or(0))?,
        );
    }
    let mut listed: HashMap<Option<i64>, HashSet<i64>> = HashMap::new();
    let mut marks: Vec<(i64, i64, i64, i64, i64)> = Vec::new();
    let mut islands: HashMap<Option<i64>, i64> = HashMap::new();
    let mut loose: Vec<(i64, i64, i64, i64)> = Vec::new();
    let records = (town_map.len() as i64 - TOWN_MAP_RECORD + 1).max(0);
    for at in (0..records).step_by(TOWN_MAP_RECORD as usize) {
        let (island, zone, marked, x, z) = (
            u32(town_map, at)?,
            u32(town_map, at + 4)?,
            u32(town_map, at + 8)?,
            u32(town_map, at + 12)?,
            u32(town_map, at + 16)?,
        );
        let line = u16(town_map, at + TOWN_MAP_LINE)?;
        let zone = zone & 0xFFFF;
        if zone < zones.zones() {
            islands.insert(zones.place_index(zone)?, island);
        }
        if (marked != MARKED_CENTER && !FACILITY_MARKS.contains(&marked))
            || !facility(facilities, line)
        {
            continue;
        }
        if zone == NO_ZONE && (x != 0 || z != 0) {
            loose.push((line, island, x, z));
        }
        if zone >= zones.zones() {
            continue;
        }
        listed
            .entry(zones.place_index(zone)?)
            .or_default()
            .insert(line);
        if x != 0 || z != 0 {
            marks.push((line, zones.place_index(zone)?.unwrap_or(0), marked, x, z));
        }
    }
    let mut named: IndexMap<Slot, i64> = IndexMap::new();
    for &(line, place, marked, x, z) in &marks {
        let mut here: Vec<&Door> = Vec::new();
        for door in &doors {
            if town[&door.slot()?] == Some(place) {
                here.push(door);
            }
        }
        let within = if marked == MARKED_CENTER { AT } else { MARKED };
        for door in nearest(&here, x as f64, z as f64, within) {
            named.entry(door.slot()?).or_insert(line);
        }
    }
    // A facility of no zone is in a town of its island, whichever its mark is at.
    for &(line, island, x, z) in &loose {
        let mut here: Vec<&Door> = Vec::new();
        for door in &doors {
            if islands.get(&town[&door.slot()?]) == Some(&island) {
                here.push(door);
            }
        }
        for door in nearest(&here, x as f64, z as f64, MARKED) {
            named.entry(door.slot()?).or_insert(line);
        }
    }
    // X's rule: a kind behind doors in two towns or more is the facility every one of them lists.
    // A place that lists none says nothing of it: Mount Hokulani's and Mount Lanakila's Pokémon
    // Centers are listed under Route 10's zone and under no zone of their own
    // (sun/mislabeled_pokemon_center).
    let mut towns: IndexMap<i64, HashSet<Option<i64>>> = IndexMap::new();
    for door in &doors {
        let slot = door.slot()?;
        towns.entry(music[&slot]).or_default().insert(town[&slot]);
    }
    let mut taken: HashSet<i64> = HashSet::new();
    let kinds: Vec<i64> = py::sorted_by_lt(towns.keys().copied().collect(), |a, b| {
        let (a, b) = (
            (-(towns[a].len() as i64), *a),
            (-(towns[b].len() as i64), *b),
        );
        a < b
    });
    for kind in kinds {
        let lists: Vec<&HashSet<i64>> = towns[&kind]
            .iter()
            .filter_map(|place| listed.get(place).filter(|lines| !lines.is_empty()))
            .collect();
        if lists.len() < 2 {
            continue;
        }
        let mut common: HashSet<i64> = lists[0]
            .iter()
            .copied()
            .filter(|line| lists[1..].iter().all(|other| other.contains(line)))
            .filter(|line| !taken.contains(line))
            .collect();
        let mut marked_as: HashSet<i64> = HashSet::new();
        for door in &doors {
            let slot = door.slot()?;
            if music[&slot] == kind
                && let Some(&line) = named.get(&slot)
            {
                marked_as.insert(line);
            }
        }
        if !marked_as.is_empty() {
            common.retain(|line| marked_as.contains(line));
        }
        if common.len() != 1 {
            continue;
        }
        let line = *common.iter().next().expect("one line");
        taken.insert(line);
        for door in &doors {
            let slot = door.slot()?;
            if music[&slot] == kind {
                named.entry(slot).or_insert(line);
            }
        }
    }
    let mut out: IndexMap<Slot, String> = IndexMap::new();
    for (&slot, &line) in &named {
        let said = facilities
            .get(line as usize)
            .ok_or_else(|| Error::index("list index out of range"))?;
        out.insert(slot, said.clone());
    }
    // Plates name what the Town Map leaves.
    let place_lines = zones.text.lines(sm_zones::PLACE_NAMES);
    let place_names: HashSet<&str> = place_lines
        .iter()
        .map(String::as_str)
        .filter(|said| !said.is_empty())
        .collect();
    let mut door_signs: HashSet<Slot> = HashSet::new();
    for sign in signs {
        let lines: Vec<&str> = sign
            .said
            .split('\n')
            .map(py::strip)
            .filter(|line| !line.is_empty())
            .collect();
        if sign.record.kind != PLATE || lines.is_empty() || place_names.contains(lines[0]) {
            continue;
        }
        let here: Vec<&Door> = doors.iter().filter(|door| door.area == sign.area).collect();
        let building = nearest(&here, sign.record.x, sign.record.z, NEAR);
        if building.is_empty() {
            continue;
        }
        for door in building {
            out.entry(door.slot()?)
                .or_insert_with(|| lines[0].to_string());
        }
        if lines.len() == 1
            && let Some(zone) = sign.record.zone
        {
            door_signs.insert((
                zone,
                place_of(FURNITURE_SOURCE, sign.record.x, sign.record.z)?,
            ));
        }
    }
    Ok((out, door_signs))
}

/// Whether the warp leads from outdoors into a building: a door, or an opening into a room,
/// walked into where no door is, as Hau'oli City's Shopping Mall's is, 6 in Sun and 7 in Ultra
/// Sun. An opening into a cave is its mouth, where a door into one is counted. A door into a
/// room from ground the zone table counts as a cave's (`zones.ENCLOSED`) counts as from
/// outdoors: Mount Hokulani's and Mount Lanakila's Pokémon Centers stand on such ground, and so
/// do Paniola Ranch's Nursery and Blush Mountain's power plant.
fn into_building(zones: &SunZones, record: &Record) -> Result<bool> {
    let (Some(zone), Some(leads_to)) = (record.zone, record.leads_to) else {
        return Ok(false);
    };
    if record.kind == sm_zones::WARP_OPENING {
        return Ok(zones.outdoors(zone)? && zones.zone_kind(leads_to)? == Some(sm_zones::INDOORS));
    }
    if record.kind != sm_zones::WARP_DOOR {
        return Ok(false);
    }
    if zones.outdoors(zone)? {
        return Ok(!zones.outdoors(leads_to)?);
    }
    Ok(zones.zone_kind(zone)? == Some(sm_zones::ENCLOSED)
        && zones.zone_kind(leads_to)? == Some(sm_zones::INDOORS))
}

fn music(zones: &SunZones, zone: Option<i64>) -> Result<i64> {
    let music = zone.and_then(|zone| zones.row(zone, ROW_MUSIC, 2));
    Ok(music.unwrap_or(-1))
}

/// Whether a line of file 100 is a facility's name: one line of words, not a description.
fn facility(facilities: &[String], line: i64) -> bool {
    let said = at(facilities, line);
    !said.is_empty() && !said.contains('\n')
}

/// The doors into the building whose door is nearest (x, z), where it is within `within`
/// cells and the nearest door into any other building is `APART` times as far or more; none
/// otherwise. A building's doors side by side are one: Royal Avenue's store has two.
fn nearest<'a>(doors: &[&'a Door], x: f64, z: f64, within: f64) -> Vec<&'a Door> {
    let cells = |door: &Door| py::hypot(door.record.x - x, door.record.z - z) / CELL;
    let ranked: Vec<&Door> = py::sorted_by_lt(doors.to_vec(), |a, b| cells(a) < cells(b));
    if ranked.is_empty() || cells(ranked[0]) > within {
        return Vec::new();
    }
    let inside = (ranked[0].area, ranked[0].record.leads_to);
    let other = ranked
        .iter()
        .find(|door| (door.area, door.record.leads_to) != inside);
    if let Some(other) = other
        && cells(ranked[0]) > AT
        && cells(other) < cells(ranked[0]) * APART
    {
        return Vec::new();
    }
    ranked
        .into_iter()
        .filter(|door| (door.area, door.record.leads_to) == inside)
        .collect()
}

fn at(lines: &[String], index: i64) -> &str {
    if 0 <= index && index < lines.len() as i64 {
        &lines[index as usize]
    } else {
        ""
    }
}
