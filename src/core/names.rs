//! What to call the things the game itself never names.
//!
//! ORAS holds no name for the people on its maps. A speaker is an overworld sprite — Norman `0x13f`
//! wherever he stands, Wally `0xb4` — and nothing in the game turns one into a word (findings, spikes
//! 52, 73, 75, 76 and 77). Signs and doors are the same: the game knows a slot on a map, not "the
//! Mart's sign".
//!
//! So pa3ds carries names of its own, under two rules that keep the "no hardcoded game text"
//! constraint meaning what it was written to mean (AGENTS.md, reopened 2026-09-21):
//!
//! - **A name pa3ds invents never replaces one the game says.** Anything the game shows is read from
//!   the game, as it always was. These names fill silence, nothing else.
//! - **The player's own names win, and the player can always add one.** A name given while playing is
//!   written to the player's own file and takes precedence over the one that shipped.
//!
//! Between the two sits **the game's own word**, when the game has one after all but RAM does not
//! hold it: the rival is a work object in RAM, and the ROM names them in the player's language
//! (`games.gen6.archives`, spike 87); a door's slot is a warp in RAM, and the ROM says which
//! building some of them lead to (spike 86). So a thing is called, in order, what the player has
//! called it, what the game calls it, and what pa3ds shipped — "Rival" is only heard without a ROM.
//!
//! Two things get named, and they are keyed differently because they are different. A **sprite** is
//! one character everywhere in the game, so naming Norman once names him in every scene; the shipped
//! table is a game's `sprites.ftl`, a language a folder under `<pa3ds>/data` (ADR-0040). A **place**
//! is a slot on one map — the zone list's
//! (map, slot) — so a sign named in Petalburg says nothing about a sign in Rustboro. The shipped
//! table names some slots too: furniture each zone shows a message of its own for, but the same
//! thing in many, as the Pokémon Journals and the beds are.
//!
//! The player's names live in `names/<language>/<pair>.toml` under their own folder, keyed as the
//! shipped table is: **TOML, per language, one file a pair of versions** (ADR-0031, ADR-0023 as
//! amended 2026-12-12), since pa3ds writes it, where the shipped table is Fluent, which a translator
//! opens (ADR-0040). The pair is the game's code less its version (`pair`): X and Y run as
//! `kujira-1` and `kujira-2` and share `kujira.toml`, as Sun and Moon share `niji_loc.toml`, both
//! running as `niji_loc`. A pair's versions draw the same people from the same models on the same
//! maps, and a person is named by the map record their model was built from, so a name given in
//! one is right in the other. Each version's file of before is joined into its pair's as pa3ds
//! starts, every pair's in every language (`merge_all`), so every player's are, whichever game they
//! play. The language is the one pa3ds speaks its own words in. A name is a word in a
//! language, so English names for a ROM played in French belong to neither.
//!
//! The file opens with a comment saying which games and which language it is for, because `sango`
//! says nothing to somebody who did not choose it and sharing names is a matter of sending the file
//! to somebody who then has to know what they have been sent.
//!
//! Nothing here ever raises at a player: a names file that is missing, unreadable or malformed reads
//! as no names at all. Being told the wrong name is a nuisance; a reader that stops mid-game is not.
//!
//! Bound by:
//! - ADR-0023: a name of pa3ds's own never replaces the game's, lives in a data file, and the
//!   player's always wins.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use indexmap::IndexMap;
use regex::Regex;

use crate::core::lock;
use crate::core::toml;
use crate::core::words::{Words, current};
use crate::py::{self, Result};

pub const SPRITES: &str = "sprites";
pub const PLACES: &str = "places";
pub const SECTIONS: [&str; 2] = [SPRITES, PLACES];
/// The shipped table's words for each kind of use tile, by the kind (`words`).
pub const TILES: &str = "tiles";
/// The shipped table's words for furniture by the game's shared script it runs (`words`).
pub const FURNITURE: &str = "furniture";
/// The shipped table's words for a thing that stands still, by the model the game draws it as
/// (`words`): Sun's rocks.
pub const MODELS: &str = "models";
/// The shipped table's names for somebody drawn as a crowd is, by the game's shared script they run
/// when talked to (`words`): a Pokémon Center's café owner, whose look is any old man's.
pub const PERSONS: &str = "persons";
pub const WORDS: [&str; 4] = [TILES, FURNITURE, MODELS, PERSONS];
/// How each table's messages begin in a game's `sprites.ftl`: `sprite-0x118`, and a slot's
/// `place-0xaa-furniture-0`, its key with dashes where the player's file has colons.
pub const SHIPPED: [(&str, &str); 6] = [
    (SPRITES, "sprite-"),
    (PLACES, "place-"),
    (TILES, "tile-"),
    (FURNITURE, "furniture-"),
    (MODELS, "model-"),
    (PERSONS, "person-"),
];

/// `SHIPPED[section]`.
fn shipped(section: &str) -> &'static str {
    SHIPPED
        .iter()
        .find(|(held, _)| *held == section)
        .map(|(_, prefix)| *prefix)
        .unwrap_or_default()
}

/// What the game itself calls a character, where RAM does not say but the ROM does.
pub type GameSprite = Arc<dyn Fn(i64) -> Option<String> + Send + Sync>;
/// What the game itself calls a slot on a map: the building behind a door.
pub type GamePlace = Arc<dyn Fn(i64, i64) -> Option<String> + Send + Sync>;

/// `f"{number:#x}"`: Python writes a negative number's sign before the `0x`.
fn hex(number: i64) -> String {
    if number < 0 {
        format!("-{:#x}", number.unsigned_abs())
    } else {
        format!("{number:#x}")
    }
}

/// How a character is written in a names file: `0x13f`.
pub fn sprite_key(character: i64) -> String {
    hex(character)
}

/// What each kind of slot is written as in a names file, by its tag (`things.SOURCE_KIND`): a
/// warp's slot 3 is `warp:3`. A word, so a person editing the file can tell a door from a sign;
/// a kind renamed in code keeps its word here, or its names stop matching.
pub const KINDS: [&str; 24] = [
    "furniture",
    "warp",
    "tile",
    "edge",
    "berry",
    "trigger",
    "base",
    "ash",
    "bike",
    "dive",
    "stairs",
    "app",
    "decoration",
    "model",
    "current",
    "ride",
    "climb",
    "hidden",
    "vine",
    "opening",
    "teleport",
    "arrow",
    "water",
    "falls",
];

/// A slot as names files wrote it until 2026-10-11, its kind's tag and its number one sum:
/// `0x10:4294967299`, Rustboro's warp 3.
static OLD_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(0x[0-9a-f]+):(\d+)$").expect("a fixed pattern"));

/// How a slot on a map is written in a names file: `0x10:warp:3`, map, kind and number. A slot
/// is never negative, so Python's `KINDS[kind]` never counts from the end here.
pub fn place_key(map_id: i64, slot: i64) -> String {
    let (kind, number) = (slot >> 32, slot & 0xFFFFFFFF);
    let word = match usize::try_from(kind).ok().and_then(|at| KINDS.get(at)) {
        Some(word) => word.to_string(),
        None => kind.to_string(),
    };
    format!("{}:{word}:{number}", hex(map_id))
}

/// A key in the form names files use now, from either form.
fn readable(key: &str) -> Result<String> {
    let Some(old) = OLD_KEY.captures(key) else {
        return Ok(key.to_string());
    };
    Ok(place_key(
        py::int_base16(&old[1])?,
        py::int_base10(&old[2])?,
    ))
}

/// A version's code within its pair: `kujira-2`, Y, of `kujira`; `sango-1`, Omega Ruby.
static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A(.+)-\d+\z").expect("a fixed pattern"));
/// The folder beside a pair's file that keeps each version's file of before, once joined.
pub const MERGED: &str = "merged";

/// The pair of versions a game's code runs as, the stem of its names file: `kujira` for
/// `kujira-1` and `kujira-2`, and `niji_loc` for Sun and Moon, which both run as it.
pub fn pair(process: &str) -> &str {
    VERSION
        .captures(process)
        .and_then(|found| found.get(1))
        .map_or(process, |found| found.as_str())
}

/// The `.toml` files of a folder by their stems, in the order the folder lists them; none where it
/// cannot be read.
fn toml_files(folder: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("toml"))
        })
        .filter_map(|path| Some((path.file_stem()?.to_str()?.to_string(), path)))
        .collect()
}

/// `path.name`.
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Join each version's names file of a pair into the pair's, `kujira-1.toml` and
/// `kujira-2.toml` into `kujira.toml`, written with `header`'s comment, and move each joined
/// into `merged/`; what was done, a line a file. A name the pair's file already has stays; then
/// the version with more names wins a key both give. A file that cannot be read is left where it
/// is, and nothing raises.
pub fn merge(folder: &Path, stem: &str, header: &IndexMap<String, String>) -> Result<Vec<String>> {
    let versions: Vec<PathBuf> = toml_files(folder)
        .into_iter()
        .filter(|(name, _path)| VERSION.is_match(name) && pair(name) == stem)
        .map(|(_name, path)| path)
        .collect();
    if versions.is_empty() {
        return Ok(Vec::new());
    }
    let target = folder.join(format!("{stem}.toml"));
    let there = target.exists();
    let mut read: IndexMap<PathBuf, IndexMap<String, IndexMap<String, String>>> = IndexMap::new();
    for path in [&target].into_iter().filter(|_| there).chain(&versions) {
        let (_text, tables, problem) = toml::load(path);
        if problem.is_empty() {
            let sections = SECTIONS
                .iter()
                .map(|section| (section.to_string(), toml::strings(tables.get(*section))))
                .collect();
            read.insert(path.clone(), sections);
        }
    }
    let joined: Vec<PathBuf> = versions
        .into_iter()
        .filter(|path| read.contains_key(path))
        .collect();
    if joined.is_empty() || (there && !read.contains_key(&target)) {
        return Ok(Vec::new());
    }
    let mut names: IndexMap<String, IndexMap<String, String>> = SECTIONS
        .iter()
        .map(|section| (section.to_string(), IndexMap::new()))
        .collect();
    let mut order = joined.clone();
    order.sort_by_key(|path| {
        let given: usize = read[path].values().map(IndexMap::len).sum();
        (std::cmp::Reverse(given), file_name(path))
    });
    for path in [&target].into_iter().filter(|_| there).chain(&order) {
        for section in SECTIONS {
            for (key, said) in &read[path][section] {
                names[section]
                    .entry(readable(key)?)
                    .or_insert_with(|| said.clone());
            }
        }
    }
    if !toml::write(&target, &rendered(header, &names))? {
        return Ok(Vec::new());
    }
    let mut done = Vec::new();
    for path in &joined {
        let kept = folder.join(MERGED);
        let name = file_name(path);
        if fs::create_dir_all(&kept)
            .and_then(|()| fs::rename(path, kept.join(&name)))
            .is_err()
        {
            continue;
        }
        done.push(format!(
            "names in {name} joined into {}",
            file_name(&target)
        ));
    }
    Ok(done)
}

/// The comment's header for a names file: what its pair is called, its code and its language.
fn header_of(game: &str, stem: &str, language: &str) -> IndexMap<String, String> {
    [("game", game), ("rom", stem), ("language", language)]
        .into_iter()
        .map(|(key, said)| (key.to_string(), said.to_string()))
        .collect()
}

/// `merge` for every pair with a version's file of before, in each language's folder of
/// `home`'s names, as pa3ds starts: joined whichever game is played, where joined as a game
/// started, a player of Sun, whose `niji_loc` has none, kept X's two files. No game is read
/// yet to name the pair, so the comment says "this game" until a name is next written.
pub fn merge_all(home: &Path) -> Result<Vec<String>> {
    let root = home.join("names");
    let mut folders: Vec<PathBuf> = fs::read_dir(&root)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    // Python sorts Windows paths with no regard to case.
    folders.sort_by_key(|folder| file_name(folder).to_lowercase());
    let mut done = Vec::new();
    for folder in folders.iter().filter(|folder| folder.is_dir()) {
        let stems: std::collections::BTreeSet<String> = toml_files(folder)
            .iter()
            .filter(|(name, _path)| VERSION.is_match(name))
            .map(|(name, _path)| pair(name).to_string())
            .collect();
        for stem in &stems {
            let header = header_of("", stem, &file_name(folder));
            done.extend(merge(folder, stem, &header)?);
        }
    }
    Ok(done)
}

/// `first or second()`: a name that is there but empty is no name at all.
fn either(first: Option<String>, second: impl FnOnce() -> Option<String>) -> Option<String> {
    match first {
        Some(first) if !first.is_empty() => Some(first),
        _ => second(),
    }
}

/// The names pa3ds has for what the game leaves unnamed, the player's ahead of the shipped.
pub struct Names {
    shipped: IndexMap<String, String>,
    words: IndexMap<String, IndexMap<String, String>>,
    /// The shipped table's slots: furniture the game shows alike in many zones, each its own
    /// zone's message, as the 16 Pokémon Journals are (spike 211).
    shipped_places: IndexMap<String, String>,
    path: Option<PathBuf>,
    /// What to write at the top of the player's file: the game and the language, which the
    /// file cannot work out for itself and a person reading it cannot either.
    header: IndexMap<String, String>,
    game_sprite: Mutex<GameSprite>,
    game_place: Mutex<GamePlace>,
    mine: Mutex<IndexMap<String, IndexMap<String, String>>>,
}

impl Default for Names {
    fn default() -> Self {
        Names::empty()
    }
}

impl Names {
    pub fn new(
        shipped: Option<&IndexMap<String, String>>,
        mine_path: Option<&Path>,
        header: Option<&IndexMap<String, String>>,
        words: Option<&IndexMap<String, IndexMap<String, String>>>,
        places: Option<&IndexMap<String, String>>,
    ) -> Result<Self> {
        let mut mine: IndexMap<String, IndexMap<String, String>> = SECTIONS
            .iter()
            .map(|section| (section.to_string(), IndexMap::new()))
            .collect();
        let mut migrated = false;
        if let Some(mine_path) = mine_path {
            let found = toml::read(mine_path);
            mine = SECTIONS
                .iter()
                .map(|section| (section.to_string(), toml::strings(found.get(*section))))
                .collect();
            let mut places: IndexMap<String, String> = IndexMap::new();
            for (key, said) in &mine[PLACES] {
                places.insert(readable(key)?, said.clone());
            }
            // An IndexMap's `==` ignores order, as a dict's does.
            if places != mine[PLACES] {
                // Written the old way: kept the new way from now on, read once a game is played.
                mine[PLACES] = places;
                migrated = true;
            }
        }
        let names = Names {
            shipped: shipped.cloned().unwrap_or_default(),
            words: words.cloned().unwrap_or_default(),
            shipped_places: places.cloned().unwrap_or_default(),
            path: mine_path.map(Path::to_path_buf),
            header: header.cloned().unwrap_or_default(),
            game_sprite: Mutex::new(Arc::new(|_character| None)),
            game_place: Mutex::new(Arc::new(|_map, _slot| None)),
            mine: Mutex::new(mine),
        };
        if migrated {
            names.write()?;
        }
        Ok(names)
    }

    /// `Names()`: no shipped names, no file, no header.
    pub fn empty() -> Self {
        Names::new(None, None, None, None, None).expect("nothing is read without a file")
    }

    /// The names for one game, one language and one player.
    ///
    /// The game's `sprites.ftl`, in the language of `words` (the words in place) and English
    /// where it has none: its characters' names, `sprite-0x118`, its words for use tiles,
    /// `tile-0xdd`, and furniture, `furniture-0x28f0`, and its names for slots,
    /// `place-0xaa-furniture-0` (ADR-0040). And the player's
    /// `names/<language>/<pair>.toml` under `home`, of the pair of versions `fingerprint`, the
    /// game's code, is one of (`pair`), each version's file of before joined into it first
    /// (`merge`), each file joined told to `log`. `title` is what the pair is called, for the
    /// comment at the top of that file; without it the code names it.
    pub fn load(
        fingerprint: &str,
        home: Option<&Path>,
        title: &str,
        words: Option<&Words>,
        log: Option<&dyn Fn(&str)>,
    ) -> Result<Names> {
        let placed = current();
        let words = words.unwrap_or(&placed);
        let language = words.language.as_str();
        let stem = pair(fingerprint);
        let header = header_of(if title.is_empty() { stem } else { title }, stem, language);
        let mut mine = None;
        if let Some(home) = home {
            let folder = home.join("names").join(language);
            for done in merge(&folder, stem, &header)? {
                if let Some(log) = log {
                    log(&done);
                }
            }
            mine = Some(folder.join(format!("{stem}.toml")));
        }
        let places: IndexMap<String, String> = words
            .prefixed(shipped(PLACES))
            .into_iter()
            .map(|(key, said)| (key.replace('-', ":"), said))
            .collect();
        let tables: IndexMap<String, IndexMap<String, String>> = WORDS
            .iter()
            .map(|section| (section.to_string(), words.prefixed(shipped(section))))
            .collect();
        Names::new(
            Some(&words.prefixed(shipped(SPRITES))),
            mine.as_deref(),
            Some(&header),
            Some(&tables),
            Some(&places),
        )
    }

    /// What the shipped table says each of a kind of thing is, by its number: in `TILES` a
    /// kind of use tile, `0xdd` a trash can wherever it stands; in `FURNITURE` the shared script
    /// a record runs, every vending machine one of five (spike 210). So each is
    /// said as what it is before anyone has named it. A word for what a thing is rather than a
    /// name, so a name the player gives one slot still comes first, and the game's own word for
    /// a kind, the PC's, ahead of it (`FieldReader`). A key that is not a number is a typo, and
    /// left out.
    pub fn words(&self, section: &str) -> IndexMap<i64, String> {
        static HEX: LazyLock<Regex> =
            LazyLock::new(|| Regex::new("^0x[0-9a-fA-F]+$").expect("a valid pattern"));
        let mut out = IndexMap::new();
        if let Some(table) = self.words.get(section) {
            for (key, said) in table {
                if HEX.is_match(key) {
                    let number = py::int_base16(key).expect("a key of hexadecimal digits");
                    out.insert(number, said.clone());
                }
            }
        }
        out
    }

    /// Ask the game for its own word for a character and for a slot on a map, ahead of the
    /// shipped table and behind the player's own names. Set once the game's text has been
    /// read.
    pub fn use_game(&self, sprite: Option<GameSprite>, place: Option<GamePlace>) {
        if let Some(sprite) = sprite {
            *lock(&self.game_sprite) = sprite;
        }
        if let Some(place) = place {
            *lock(&self.game_place) = place;
        }
    }

    /// What to call this character, or None when nobody has named it: the player's name, the
    /// game's own word, or the shipped table's, in that order.
    pub fn sprite(&self, character: i64) -> Option<String> {
        let key = sprite_key(character);
        let mine = lock(&self.mine)[SPRITES].get(&key).cloned();
        either(mine, || {
            let game_sprite = lock(&self.game_sprite).clone();
            either(game_sprite(character), || self.shipped.get(&key).cloned())
        })
    }

    /// What to call this slot on this map, or None: the player's name, the game's, then the
    /// shipped table's.
    pub fn place(&self, map_id: i64, slot: i64) -> Option<String> {
        let key = place_key(map_id, slot);
        let mine = lock(&self.mine)[PLACES].get(&key).cloned();
        either(
            either(mine, || {
                let game_place = lock(&self.game_place).clone();
                game_place(map_id, slot)
            }),
            || self.shipped_places.get(&key).cloned(),
        )
    }

    /// Give this character a name, and keep it. An empty name gives it back to the game's own
    /// word, the shipped table, or silence.
    pub fn name_sprite(&self, character: i64, said: &str) -> Result<()> {
        self.keep(SPRITES, &sprite_key(character), said)
    }

    /// Give this slot on this map a name, and keep it. An empty name gives it back to the
    /// game's own word, the shipped table, or silence.
    pub fn name_place(&self, map_id: i64, slot: i64, said: &str) -> Result<()> {
        self.keep(PLACES, &place_key(map_id, slot), said)
    }

    /// The player's own names, as they would be written.
    pub fn mine(&self) -> IndexMap<String, IndexMap<String, String>> {
        lock(&self.mine).clone()
    }

    fn keep(&self, section: &str, key: &str, said: &str) -> Result<()> {
        let said = crate::py::strip(said);
        {
            let mut mine = lock(&self.mine);
            if !said.is_empty() {
                mine[section].insert(key.to_string(), said.to_string());
            } else {
                mine[section].shift_remove(key);
            }
        }
        self.write()
    }

    /// The player's names as the file they are written to, comment and all.
    pub fn render(&self) -> String {
        rendered(&self.header, &lock(&self.mine))
    }

    fn write(&self) -> Result<()> {
        if let Some(path) = &self.path {
            toml::write(path, &self.render())?;
        }
        Ok(())
    }
}

/// Names as their file, under a comment saying which games and language it is for. `mine` holds
/// every section.
fn rendered(
    header: &IndexMap<String, String>,
    mine: &IndexMap<String, IndexMap<String, String>>,
) -> String {
    let said = |key: &str| header.get(key).map(String::as_str).unwrap_or("");
    let code = said("rom");
    let language = said("language");
    let game = said("game");
    let mut lines = toml::comment([
        format!(
            "Names you have given in {}.",
            if game.is_empty() { "this game" } else { game }
        ),
        [
            if code.is_empty() {
                String::new()
            } else {
                format!("Game code {code}.")
            },
            if language.is_empty() {
                String::new()
            } else {
                format!("Language {language}.")
            },
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" "),
        String::new(),
        "pa3ds writes this file when you rename something while playing. You can edit it by"
            .to_string(),
        "hand too, and sending it to somebody else gives them your names.".to_string(),
        String::new(),
        "[sprites] is a character: everyone drawn alike everywhere in the game, by the number"
            .to_string(),
        "the game counts them with. [places] is a slot on one map, written map:kind:number,"
            .to_string(),
        "so a sign named here says nothing about a sign on another map; one person or".to_string(),
        "boulder named alone is a slot of its map too, of the kind model.".to_string(),
    ]);
    for section in SECTIONS {
        lines.push(String::new());
        lines.push(format!("[{section}]"));
        lines.extend(toml::pairs(&mine[section]));
    }
    lines.join("\n") + "\n"
}
