//! `<pa3ds>/user/config.toml`: pa3ds's settings, and the emulator settings pa3ds wants (ADR-0026).
//!
//! The file is written with the defaults, each explained in a comment, and afterwards only
//! **filled in**: a setting pa3ds gains is added at its default, and nothing the player has is
//! changed. A line commented out counts as there (`toml.offered`), so a line of `[azahar]` the
//! player wants Azahar to keep its own value for is commented out, not deleted.
//! The keys file is filled in the same way (`pa3ds.core.keyfile`), and stays a file of
//! its own. And it is **tidied** (`tidy`): a setting pa3ds no longer has, one
//! moved among them, is taken out with its comment, as is one of `[azahar]` that neither pa3ds
//! ships nor Azahar has, and the tables are put in this order, `[azahar]` last. Its tables:
//!
//! - **`[pa3ds]`**: whether pa3ds answers its keys, how often it reads the game, and the folder of a
//!   portable Azahar, whose `user\config` holds the `qt-config.ini` patched rather than AppData's.
//! - **`[pa3ds.ui]`**: how menus, lists and screens are said.
//! - **`[pa3ds.audio]`**: how loud pa3ds's own sounds are, its tones, footsteps and clock ticks, 1
//!   as loud as the game and Azahar play it; until 2026-10-18 the tones were on or off under
//!   `[pa3ds.ui]`, and a player's value there is carried over (`MOVED`).
//! - **`[pa3ds.navigation]`**: how the map's list and the way to a thing are said.
//! - **`[pa3ds.extras]`**: what the game shows in a way pa3ds cannot read, said from its numbers.
//! - **`[azahar]`**: Azahar's own settings, written into its `qt-config.ini` whenever pa3ds
//!   starts while Azahar is closed: the RPC server pa3ds reads the game through, which Azahar
//!   ships switched off, and what made the game run smoothly on this machine (2026-09-11 and
//!   2026-09-18). None of them changes emulated timing, so none of them breaks a movie
//!   (ADR-0028): `cpu_clock_percentage`, `is_new_3ds` and `lle_applets` are the player's own
//!   business and not here.
//!
//! Settings are a file and not flags: only what a developer passes for one
//! run is a flag. Each table is a dataclass here, so its defaults, the file's lines and what a
//! reader is handed are one thing.
//!
//! Nothing here raises at a player. A file that is missing reads as the defaults, and a setting of
//! the wrong kind or an unknown name is logged and left at its default. A file that will not parse
//! is left alone and read as the defaults too, and said, interrupting: a player who edited it would
//! otherwise wonder why nothing they did took.
//!
//! Bound by:
//! - ADR-0017: an Extra, anything the game does not show, is a toggle of its own under
//!   `[pa3ds.extras]` and ships off.
//! - ADR-0026: a setting works the same in every game or is not one; `config.toml` is filled in and
//!   tidied, nothing else of the player's changed (as amended 2026-11-04).
//! - ADR-0028: `[azahar]` never sets what changes emulated timing, or every movie desyncs.

use std::path::{Path, PathBuf};

use indexmap::IndexMap;

use crate::core::keyfile;
use crate::core::toml;
use crate::core::words::own;
use crate::core::{azahar, folders};
use crate::py::{self, Result};

pub const FILE_NAME: &str = "config.toml";
pub const EMULATOR_SECTION: &str = "azahar";

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

/// What a settings table is made of, as far as reading it by name goes: Python's `dataclasses`
/// and `getattr` and `replace`, which Rust has no way to do without being told the fields.
pub trait Table: Default {
    /// `dataclasses.fields(self)` with each field's value, in the order they are declared.
    fn fields(&self) -> Vec<(&'static str, Value)>;
    /// `dataclasses.replace(self, **{setting: value})`, for a value that `_same_kind` accepted.
    fn set(&mut self, setting: &str, value: Value);
}

/// `[pa3ds]`.
#[derive(Debug, Clone, PartialEq)]
pub struct General {
    pub keys: bool,
    pub poll_rate: f64,
    pub azahar_folder: String,
    pub hide_window: bool,
}

impl Default for General {
    fn default() -> Self {
        General {
            keys: true,
            poll_rate: 60.0,
            azahar_folder: String::new(),
            hide_window: true,
        }
    }
}

impl Table for General {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("keys", Value::Bool(self.keys)),
            ("poll_rate", Value::Float(self.poll_rate)),
            ("azahar_folder", Value::Str(self.azahar_folder.clone())),
            ("hide_window", Value::Bool(self.hide_window)),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("keys", Value::Bool(value)) => self.keys = value,
            ("poll_rate", Value::Int(value)) => self.poll_rate = value as f64,
            ("poll_rate", Value::Float(value)) => self.poll_rate = value,
            ("azahar_folder", Value::Str(value)) => self.azahar_folder = value,
            ("hide_window", Value::Bool(value)) => self.hide_window = value,
            _ => {}
        }
    }
}

/// `[pa3ds.ui]`: how menus, lists and screens are said.
#[derive(Debug, Clone, PartialEq)]
pub struct Ui {
    /// Off unless asked for, since a screen reader reads "Torchic, ♂, L, 5" more clumsily than
    /// "Torchic ♂ L 5".
    pub pauses: bool,
    pub interrupt: bool,
    pub unfocused: bool,
    /// On unless turned off: a scene left undescribed is music and silence (ADR-0038 as amended).
    pub descriptions: bool,
    pub language: String,
    /// How many Pokémon a trainer has, as its battle opens: said, "2 Pokémon", after "You are
    /// challenged by ...", a beep a Pokémon, or nothing.
    pub trainer_party: String,
    /// The staff's names are said as they go by in a game's credits.
    pub credits_names: bool,
    /// The words of X's and Y's credits' song, drawn in two languages and then in seven at once:
    /// in the player's own, in all, or not at all.
    pub credits_song: String,
}

impl Default for Ui {
    fn default() -> Self {
        Ui {
            pauses: false,
            interrupt: false,
            unfocused: false,
            descriptions: true,
            language: String::new(),
            trainer_party: PARTY_TEXT.to_string(),
            credits_names: true,
            credits_song: SONG_OWN.to_string(),
        }
    }
}

impl Table for Ui {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("pauses", Value::Bool(self.pauses)),
            ("interrupt", Value::Bool(self.interrupt)),
            ("unfocused", Value::Bool(self.unfocused)),
            ("descriptions", Value::Bool(self.descriptions)),
            ("language", Value::Str(self.language.clone())),
            ("trainer_party", Value::Str(self.trainer_party.clone())),
            ("credits_names", Value::Bool(self.credits_names)),
            ("credits_song", Value::Str(self.credits_song.clone())),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("pauses", Value::Bool(value)) => self.pauses = value,
            ("interrupt", Value::Bool(value)) => self.interrupt = value,
            ("unfocused", Value::Bool(value)) => self.unfocused = value,
            ("descriptions", Value::Bool(value)) => self.descriptions = value,
            ("language", Value::Str(value)) => self.language = value,
            ("trainer_party", Value::Str(value)) => self.trainer_party = value,
            ("credits_names", Value::Bool(value)) => self.credits_names = value,
            ("credits_song", Value::Str(value)) => self.credits_song = value,
            _ => {}
        }
    }
}

/// `[pa3ds.audio]`: how loud pa3ds's own sounds are beside the game's, 1 as loud as the game.
#[derive(Debug, Clone, PartialEq)]
pub struct Audio {
    pub tones: f64,
    pub footsteps: f64,
    /// A tone at each tick of a game's clock, which is said only at its marks
    /// (`common.clocks`, `tones.ticking`); off until a player asks.
    pub ticks: f64,
    /// The game's own sounds for what a key has done: its touch sounds as a drag is picked up and
    /// let go of, in place of "holding" and "let go on", which slowed a timed game,
    /// and its error sound for a key with nothing to do, in place of saying why; 0
    /// says them all. `drag_sounds` until 2026-10-29, when the error sound joined them.
    pub feedback_sounds: f64,
}

impl Default for Audio {
    fn default() -> Self {
        Audio {
            tones: 1.0,
            footsteps: 1.0,
            ticks: 0.0,
            feedback_sounds: 1.0,
        }
    }
}

impl Table for Audio {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("tones", Value::Float(self.tones)),
            ("footsteps", Value::Float(self.footsteps)),
            ("ticks", Value::Float(self.ticks)),
            ("feedback_sounds", Value::Float(self.feedback_sounds)),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        let value = match value {
            Value::Int(value) => value as f64,
            Value::Float(value) => value,
            _ => return,
        };
        match setting {
            "tones" => self.tones = value,
            "footsteps" => self.footsteps = value,
            "ticks" => self.ticks = value,
            "feedback_sounds" => self.feedback_sounds = value,
            _ => {}
        }
    }
}

/// `[pa3ds.navigation]`: how the map's list and the way to a thing are said.
#[derive(Debug, Clone, PartialEq)]
pub struct Navigation {
    pub positions: bool,
    pub position_first: bool,
    pub turn_by_turn: bool,
    pub guide_to_hidden: bool,
    pub track_boulders: bool,
    pub hide_door_signs: bool,
    pub show_y: bool,
    pub sort_by_distance: bool,
    /// P looks for a way on a thread of its own, everything else read meanwhile (`Guide.seek`);
    /// off, pa3ds stands still until it has found it, which a Python pa3ds, its threads taking
    /// turns, finds sooner. Given up after `guide.SEARCH_LIMIT` either way.
    pub search_in_background: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Navigation {
            positions: true,
            position_first: true,
            turn_by_turn: true,
            guide_to_hidden: true,
            track_boulders: false,
            hide_door_signs: true,
            show_y: false,
            sort_by_distance: true,
            search_in_background: true,
        }
    }
}

impl Table for Navigation {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("positions", Value::Bool(self.positions)),
            ("position_first", Value::Bool(self.position_first)),
            ("turn_by_turn", Value::Bool(self.turn_by_turn)),
            ("guide_to_hidden", Value::Bool(self.guide_to_hidden)),
            ("track_boulders", Value::Bool(self.track_boulders)),
            ("hide_door_signs", Value::Bool(self.hide_door_signs)),
            ("show_y", Value::Bool(self.show_y)),
            ("sort_by_distance", Value::Bool(self.sort_by_distance)),
            (
                "search_in_background",
                Value::Bool(self.search_in_background),
            ),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("positions", Value::Bool(value)) => self.positions = value,
            ("position_first", Value::Bool(value)) => self.position_first = value,
            ("turn_by_turn", Value::Bool(value)) => self.turn_by_turn = value,
            ("guide_to_hidden", Value::Bool(value)) => self.guide_to_hidden = value,
            ("track_boulders", Value::Bool(value)) => self.track_boulders = value,
            ("hide_door_signs", Value::Bool(value)) => self.hide_door_signs = value,
            ("show_y", Value::Bool(value)) => self.show_y = value,
            ("sort_by_distance", Value::Bool(value)) => self.sort_by_distance = value,
            ("search_in_background", Value::Bool(value)) => self.search_in_background = value,
            _ => {}
        }
    }
}

/// `[pa3ds.touch]`: how touch mode walks the bottom screen's buttons and drags, out of
/// `[pa3ds.navigation]` since touch mode gained settings of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Touch {
    pub wrap: bool,
    pub next_row: bool,
    pub drag: String,
}

impl Default for Touch {
    fn default() -> Self {
        Touch {
            wrap: true,
            next_row: true,
            drag: DRAG_HOLD.to_string(),
        }
    }
}

impl Table for Touch {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("wrap", Value::Bool(self.wrap)),
            ("next_row", Value::Bool(self.next_row)),
            ("drag", Value::Str(self.drag.clone())),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("wrap", Value::Bool(value)) => self.wrap = value,
            ("next_row", Value::Bool(value)) => self.next_row = value,
            ("drag", Value::Str(value)) => self.drag = value,
            _ => {}
        }
    }
}

/// `[pa3ds.amie]`: how Pokémon-Amie and its games are said.
#[derive(Debug, Clone, PartialEq)]
pub struct Amie {
    /// Amie says what the Pokémon is seen doing, as a sentence of its own: off as it ships, as
    /// `[pa3ds.ui] descriptions` is.
    pub descriptions: bool,
    /// With `descriptions`, the small movements a Pokémon makes by itself every few seconds are
    /// said too, beside what it does in reaction to the player.
    pub fidgets: bool,
    /// Berry Picker says the berry before the Pokémon, "Pinap Berry for Pikachu", in the order a
    /// berry is given, its key and then the Pokémon's; or the Pokémon first, "Pikachu wants Pinap
    /// Berry".
    pub berry_first: bool,
    /// Berry Picker says one Pokémon wanting a berry at a time, the next once a berry has been
    /// given or the one said has gone: three said together took 1.5 s.
    pub one_at_a_time: bool,
    /// How Berry Picker says a Pokémon: by its name, by its own cry toward its side, or both (a
    /// player's request, `feedback_style` for both games until players asked for cries in one and
    /// not the other, 2026-11-04).
    pub berry_picker_style: String,
    /// Head It plays the game's "!" as the moment to tap a ball comes: an aid, off as it ships
    /// (the game's sound in place of a tone).
    pub head_it_cue: bool,
    /// How many seconds before a ball reaches its Pokémon the cue sounds: how long the player
    /// takes from hearing it to the tap landing, which is theirs and their machine's
    /// (`head_it.LEAD`).
    pub head_it_lead: f64,
    /// How Head It says the Pokémon a ball falls at: as Berry Picker's, or not at all, for a
    /// player who wants the cue alone (players, 2026-11-04).
    pub head_it_style: String,
    /// Head It says its score, its combo and each "MISS!" as they come, the score and combo once
    /// while they keep going up: off as it ships, as they came at every ball, faster than they can
    /// be said, and its key says them.
    pub head_it_score: bool,
}

impl Default for Amie {
    fn default() -> Self {
        Amie {
            descriptions: false,
            fidgets: false,
            berry_first: true,
            one_at_a_time: true,
            berry_picker_style: "name".to_string(),
            head_it_cue: false,
            head_it_lead: 0.4,
            head_it_style: "name".to_string(),
            head_it_score: false,
        }
    }
}

impl Table for Amie {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("descriptions", Value::Bool(self.descriptions)),
            ("fidgets", Value::Bool(self.fidgets)),
            ("berry_first", Value::Bool(self.berry_first)),
            ("one_at_a_time", Value::Bool(self.one_at_a_time)),
            (
                "berry_picker_style",
                Value::Str(self.berry_picker_style.clone()),
            ),
            ("head_it_cue", Value::Bool(self.head_it_cue)),
            ("head_it_lead", Value::Float(self.head_it_lead)),
            ("head_it_style", Value::Str(self.head_it_style.clone())),
            ("head_it_score", Value::Bool(self.head_it_score)),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("descriptions", Value::Bool(value)) => self.descriptions = value,
            ("fidgets", Value::Bool(value)) => self.fidgets = value,
            ("berry_first", Value::Bool(value)) => self.berry_first = value,
            ("one_at_a_time", Value::Bool(value)) => self.one_at_a_time = value,
            ("berry_picker_style", Value::Str(value)) => self.berry_picker_style = value,
            ("head_it_cue", Value::Bool(value)) => self.head_it_cue = value,
            ("head_it_lead", Value::Float(value)) => self.head_it_lead = value,
            ("head_it_style", Value::Str(value)) => self.head_it_style = value,
            ("head_it_score", Value::Bool(value)) => self.head_it_score = value,
            _ => {}
        }
    }
}

/// `[pa3ds.training]`: how a round of Super Training is heard.
#[derive(Debug, Clone, PartialEq)]
pub struct Training {
    /// A Balloon Bot's shot as it is fired: the game's alert sound, "shot coming" in words, or
    /// nothing. As words too where the game's sounds cannot be played.
    pub shot_cue: String,
    /// The moment to raise a barrier or dodge, `block_lead` before the shot arrives: the game's
    /// "!", "now" in words, or nothing.
    pub block_cue: String,
    /// How many seconds before a shot arrives `block_cue` comes: the barrier lasts 0.7 to 0.9 s
    /// from its press, and this less the player's time to react is how early they raise it.
    pub block_lead: f64,
}

impl Default for Training {
    fn default() -> Self {
        Training {
            shot_cue: "sound".to_string(),
            block_cue: "sound".to_string(),
            block_lead: 0.6,
        }
    }
}

impl Table for Training {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("shot_cue", Value::Str(self.shot_cue.clone())),
            ("block_cue", Value::Str(self.block_cue.clone())),
            ("block_lead", Value::Float(self.block_lead)),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("shot_cue", Value::Str(value)) => self.shot_cue = value,
            ("block_cue", Value::Str(value)) => self.block_cue = value,
            ("block_lead", Value::Float(value)) => self.block_lead = value,
            _ => {}
        }
    }
}

/// `[pa3ds.finder]`: how Sun and Moon's Poké Finder is heard.
#[derive(Debug, Clone, PartialEq)]
pub struct PokeFinder {
    /// What the Finder says and beeps unasked: which way it looks and where each Pokémon is,
    /// beeps leading to the first Pokémon, both, or nothing; its keys answer in every one. Beeps
    /// alone are the player's choice (ADR-0025): a player found the words too much beside them.
    pub feedback: String,
    /// Which way the camera looks, and to a Pokémon, in degrees, a bearing and pan and tilt, or
    /// in the compass's eighths, a player's choice either way.
    pub directions: String,
}

impl Default for PokeFinder {
    fn default() -> Self {
        PokeFinder {
            feedback: "both".to_string(),
            directions: "degrees".to_string(),
        }
    }
}

impl Table for PokeFinder {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("feedback", Value::Str(self.feedback.clone())),
            ("directions", Value::Str(self.directions.clone())),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("feedback", Value::Str(value)) => self.feedback = value,
            ("directions", Value::Str(value)) => self.directions = value,
            _ => {}
        }
    }
}

/// `[pa3ds.mantine_surf]`: how the Ultra games' Mantine Surf is heard.
#[derive(Debug, Clone, PartialEq)]
pub struct MantineSurf {
    /// What a ride says and sounds unasked: a tone where Mantine is, its points, speed, the wave
    /// and what is in the way said, both, or nothing; its keys answer, and its results are said, in
    /// every one.
    pub feedback: String,
}

impl Default for MantineSurf {
    fn default() -> Self {
        MantineSurf {
            feedback: "both".to_string(),
        }
    }
}

impl Table for MantineSurf {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![("feedback", Value::Str(self.feedback.clone()))]
    }

    fn set(&mut self, setting: &str, value: Value) {
        if let ("feedback", Value::Str(value)) = (setting, value) {
            self.feedback = value;
        }
    }
}

/// `[pa3ds.extras]`: what the game shows in a way pa3ds cannot read, said from the game's own
/// numbers, each off unless asked for (ADR-0017).
#[derive(Debug, Clone, PartialEq)]
pub struct Extras {
    pub conditions: bool,
    pub base_stats: bool,
    pub hidden_items: String,
    pub trainer_names: bool,
    pub puzzle_aid: bool,
}

impl Default for Extras {
    fn default() -> Self {
        Extras {
            conditions: false,
            base_stats: false,
            hidden_items: HIDDEN_OFF.to_string(),
            trainer_names: false,
            puzzle_aid: false,
        }
    }
}

impl Table for Extras {
    fn fields(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("conditions", Value::Bool(self.conditions)),
            ("base_stats", Value::Bool(self.base_stats)),
            ("hidden_items", Value::Str(self.hidden_items.clone())),
            ("trainer_names", Value::Bool(self.trainer_names)),
            ("puzzle_aid", Value::Bool(self.puzzle_aid)),
        ]
    }

    fn set(&mut self, setting: &str, value: Value) {
        match (setting, value) {
            ("conditions", Value::Bool(value)) => self.conditions = value,
            ("base_stats", Value::Bool(value)) => self.base_stats = value,
            ("hidden_items", Value::Str(value)) => self.hidden_items = value,
            ("trainer_names", Value::Bool(value)) => self.trainer_names = value,
            ("puzzle_aid", Value::Bool(value)) => self.puzzle_aid = value,
            _ => {}
        }
    }
}

/// The settings file's tables as read, carried whole from the file to the readers, each
/// taking its own: a new table is a class here, its field and its line in `TABLES`, and its
/// reader, with nothing between to copy it through (the deepening round, 2026-10-30).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tables {
    pub general: General,
    pub ui: Ui,
    pub audio: Audio,
    pub navigation: Navigation,
    pub touch: Touch,
    pub amie: Amie,
    pub extras: Extras,
    pub training: Training,
    pub finder: PokeFinder,
    pub mantine_surf: MantineSurf,
}

pub const HIDDEN_OFF: &str = "off";
pub const HIDDEN_UNDERWATER: &str = "underwater";
pub const HIDDEN_ALL: &str = "all";
pub const DRAG_HOLD: &str = "hold";
pub const DRAG_TOGGLE: &str = "toggle";
pub const STYLE_NAME: &str = "name";
pub const STYLE_CRY: &str = "cry";
pub const STYLE_BOTH: &str = "both";
pub const STYLE_NONE: &str = "none";
/// The styles that play a Pokémon's cry. A `frozenset` in Python, only ever tested for
/// membership.
pub const CRYING: [&str; 2] = [STYLE_CRY, STYLE_BOTH];
pub const PARTY_TEXT: &str = "text";
pub const PARTY_BEEPS: &str = "beeps";
pub const PARTY_OFF: &str = "off";
pub const SONG_OWN: &str = "own";
pub const SONG_ALL: &str = "all";
pub const SONG_OFF: &str = "off";
pub const CUE_AS_SOUND: &str = "sound";
pub const CUE_AS_SPEECH: &str = "speech";
pub const CUE_OFF: &str = "off";
pub const FINDER_BOTH: &str = "both";
pub const FINDER_SPEECH: &str = "speech";
pub const FINDER_TONES: &str = "tones";
pub const FINDER_OFF: &str = "off";
/// The feedbacks of the Poké Finder and of Mantine Surf that speak, and that sound
/// (`FINDER_BEEPS`). Each a `frozenset` in Python, only ever tested for membership.
pub const FINDER_SPEAKS: [&str; 2] = [FINDER_BOTH, FINDER_SPEECH];
pub const FINDER_BEEPS: [&str; 2] = [FINDER_BOTH, FINDER_TONES];
pub const DEGREES: &str = "degrees";
pub const COMPASS: &str = "compass";
/// Each setting that is one of a few words, by its name in the file: its words, the default
/// first. `[pa3ds.extras] hidden_items` lists none, those under the sea, where the Dowsing Machine
/// cannot be used and a sighted player is taken to see them, or all; a word it
/// does not have lists none. `[pa3ds.touch] drag` holds a touch mode drag while its key is held,
/// or picks up with one press and lets go with the next, for a player who cannot hold a key.
pub const CHOICES: [(&str, &[&str]); 11] = [
    (
        "pa3ds.ui.trainer_party",
        &[PARTY_TEXT, PARTY_BEEPS, PARTY_OFF],
    ),
    ("pa3ds.ui.credits_song", &[SONG_OWN, SONG_ALL, SONG_OFF]),
    (
        "pa3ds.training.shot_cue",
        &[CUE_AS_SOUND, CUE_AS_SPEECH, CUE_OFF],
    ),
    (
        "pa3ds.training.block_cue",
        &[CUE_AS_SOUND, CUE_AS_SPEECH, CUE_OFF],
    ),
    (
        "pa3ds.finder.feedback",
        &[FINDER_BOTH, FINDER_SPEECH, FINDER_TONES, FINDER_OFF],
    ),
    ("pa3ds.finder.directions", &[DEGREES, COMPASS]),
    (
        "pa3ds.mantine_surf.feedback",
        &[FINDER_BOTH, FINDER_SPEECH, FINDER_TONES, FINDER_OFF],
    ),
    (
        "pa3ds.extras.hidden_items",
        &[HIDDEN_OFF, HIDDEN_UNDERWATER, HIDDEN_ALL],
    ),
    ("pa3ds.touch.drag", &[DRAG_HOLD, DRAG_TOGGLE]),
    (
        "pa3ds.amie.berry_picker_style",
        &[STYLE_NAME, STYLE_CRY, STYLE_BOTH],
    ),
    (
        "pa3ds.amie.head_it_style",
        &[STYLE_NAME, STYLE_CRY, STYLE_BOTH, STYLE_NONE],
    ),
];

/// Each table of the file by its name, in the file's order, the settings dialog's pages': where
/// `Tables` keeps it, and its class. A new table is a line here, its class and its field.
///
/// The class is no value a Rust array holds: `defaults` gives what `kind()` holds by the
/// table's name, and `prepare` reads each into its own type.
pub const TABLES: [(&str, &str); 10] = [
    ("pa3ds", "general"),
    ("pa3ds.ui", "ui"),
    ("pa3ds.audio", "audio"),
    ("pa3ds.navigation", "navigation"),
    ("pa3ds.touch", "touch"),
    ("pa3ds.amie", "amie"),
    ("pa3ds.training", "training"),
    ("pa3ds.finder", "finder"),
    ("pa3ds.mantine_surf", "mantine_surf"),
    ("pa3ds.extras", "extras"),
];

/// Whether `TABLES` has a table of this name: Python's `name in TABLES`.
fn is_table(name: &str) -> bool {
    TABLES.iter().any(|(table, _)| *table == name)
}
/// Settings that moved, (new table, setting) -> (old table, setting): to `[pa3ds.audio]`
/// (2026-10-18), `drag_sounds` named `feedback_sounds` and touch mode's own to `[pa3ds.touch]`
/// (2026-10-29), and `feedback_style` made one a game (2026-11-04). The player's value is carried
/// into the new line as it is filled in, tones turned off as 0 (`fill`), and the old line is taken
/// out (`tidy`).
pub const MOVED: [((&str, &str), (&str, &str)); 8] = [
    (("pa3ds.audio", "tones"), ("pa3ds.ui", "tones")),
    (("pa3ds.audio", "footsteps"), ("pa3ds.ui", "footsteps")),
    (
        ("pa3ds.audio", "feedback_sounds"),
        ("pa3ds.audio", "drag_sounds"),
    ),
    (("pa3ds.touch", "wrap"), ("pa3ds.navigation", "touch_wrap")),
    (
        ("pa3ds.touch", "next_row"),
        ("pa3ds.navigation", "touch_next_row"),
    ),
    (("pa3ds.touch", "drag"), ("pa3ds.navigation", "drag")),
    (
        ("pa3ds.amie", "berry_picker_style"),
        ("pa3ds.amie", "feedback_style"),
    ),
    (
        ("pa3ds.amie", "head_it_style"),
        ("pa3ds.amie", "feedback_style"),
    ),
];

/// `kind().fields()` for the dataclass `TABLES` names.
pub(crate) fn defaults(name: &str) -> Vec<(&'static str, Value)> {
    match name {
        "pa3ds" => General::default().fields(),
        "pa3ds.ui" => Ui::default().fields(),
        "pa3ds.audio" => Audio::default().fields(),
        "pa3ds.navigation" => Navigation::default().fields(),
        "pa3ds.touch" => Touch::default().fields(),
        "pa3ds.amie" => Amie::default().fields(),
        "pa3ds.training" => Training::default().fields(),
        "pa3ds.finder" => PokeFinder::default().fields(),
        "pa3ds.mantine_surf" => MantineSurf::default().fields(),
        "pa3ds.extras" => Extras::default().fields(),
        _ => Vec::new(),
    }
}

/// The message naming a setting, `pa3ds.ui.pauses` as `setting-pa3ds-ui-pauses`, in pa3ds's
/// own words (ADR-0040): its short name in the settings dialog. `-about` after it is what the
/// setting does, the comment above it in the file and its description in the dialog.
pub fn message(name: &str) -> String {
    format!("setting-{}", name.replace('.', "-"))
}

/// What a setting does, `pa3ds.ui.pauses`'s, in the words in place.
pub fn explained(name: &str) -> String {
    own(&format!("{}-about", message(name)), &[])
}

/// Azahar's settings as pa3ds ships them, each by its name in `qt-config.ini`.
pub fn azahar() -> IndexMap<&'static str, (Value, &'static str)> {
    IndexMap::from([
        (
            "enable_rpc_server",
            (
                Value::Bool(true),
                "the RPC server is how pa3ds reads the game: without it pa3ds hears nothing",
            ),
        ),
        (
            "log_filter",
            (
                Value::Str("*:Info RPC_Server:Error".to_string()),
                "keep the RPC server out of Azahar's log, which it would fill at a megabyte a \
                 second",
            ),
        ),
        (
            "graphics_api",
            (
                Value::Int(2),
                "Vulkan (2) rather than OpenGL (1): on OpenGL Azahar's window is slow to answer \
                 the screen reader",
            ),
        ),
        (
            "async_shader_compilation",
            (
                Value::Bool(true),
                "build shaders beside the game instead of pausing it for each new one",
            ),
        ),
        (
            "shaders_accurate_mul",
            (
                Value::Bool(false),
                "faster shaders, at the cost of a rare wrong pixel",
            ),
        ),
        (
            "use_vsync",
            (
                Value::Bool(false),
                "do not wait for the monitor between frames",
            ),
        ),
    ])
}

/// What pa3ds shipped in `[azahar]` while Azahar read its touches from a second touch device
/// (ADR-0009, amended 2026-12-18): taken out of the player's file where both are as shipped.
/// Azahar's own file keeps them, a device nothing answers for.
pub fn old_touch() -> IndexMap<&'static str, Value> {
    IndexMap::from([
        ("use_touchpad", Value::Bool(true)),
        (
            "controller_touch_device",
            Value::Str("engine:cemuhookudp,max_x:320,max_y:240,min_x:0,min_y:0".to_string()),
        ),
    ])
}

/// What the settings file settled, and what to log and say about it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Config {
    pub tables: Tables,
    pub notes: Vec<String>,
    pub said: String,
    /// Whether `said` is something the player must do: before Azahar has pa3ds's settings, or
    /// before their settings file is read at all.
    pub warning: bool,
    /// The `qt-config.ini` this run patched, or would have: the portable Azahar's when
    /// `azahar_folder` names one.
    pub emulator: PathBuf,
}

/// `<pa3ds>/user/config.toml`, or under `home` instead.
pub fn config_path(home: Option<&Path>) -> Result<PathBuf> {
    let home = match home {
        None => folders::home_path()?,
        Some(home) => home.to_path_buf(),
    };
    Ok(home.join(FILE_NAME))
}

/// The file as it is first written: every setting at its default, each explained.
pub fn render() -> Result<String> {
    let mut lines: Vec<String> = vec![
        "# pa3ds's settings, read as pa3ds starts. This file is yours: pa3ds adds the settings it"
            .to_string(),
        "# gains later, takes out the ones it no longer has, and changes no other line you have."
            .to_string(),
        "# To turn a line off, put a # in front of it rather than deleting it, or pa3ds adds it"
            .to_string(),
        "# back.".to_string(),
    ];
    for (name, _) in TABLES {
        lines.extend(["".to_string(), format!("[{name}]")]);
        for (setting, value, said) in settings(name)? {
            lines.extend(setting_lines(setting, &value, &said));
        }
    }
    lines.extend([
        "".to_string(),
        format!("[{EMULATOR_SECTION}]"),
        "".to_string(),
        "# Azahar's own settings, written into its qt-config.ini whenever pa3ds starts while"
            .to_string(),
        "# Azahar is closed. Azahar saves its own over them when it closes, so close it before"
            .to_string(),
        "# starting pa3ds after a change here. A line commented out leaves Azahar's own value"
            .to_string(),
        "# alone.".to_string(),
    ]);
    for (setting, value, said) in settings(EMULATOR_SECTION)? {
        lines.extend(setting_lines(setting, &value, &said));
    }
    lines.push("".to_string());
    Ok(lines.join("\n"))
}

/// A table's settings as the file has them: name, default and what it does.
fn settings(table: &str) -> Result<Vec<(&'static str, Value, String)>> {
    if table == EMULATOR_SECTION {
        return Ok(azahar()
            .into_iter()
            .map(|(name, (default, said))| (name, default, said.to_string()))
            .collect());
    }
    Ok(defaults(table)
        .into_iter()
        .map(|(setting, default)| (setting, default, explained(&format!("{table}.{setting}"))))
        .collect())
}

/// One setting's lines: a blank, what it does, and the setting at its default.
fn setting_lines(name: &str, value_: &Value, said: &str) -> Vec<String> {
    let mut lines = vec!["".to_string()];
    lines.extend(_explained(said));
    lines.push(format!("{name} = {}", value(value_)));
    lines
}

/// The file with every setting it lacks added at its default, at the end of its table, and
/// the name of each added. One commented out is not lacking: the player turned it off.
pub fn fill(text: &str) -> Result<(String, Vec<String>)> {
    let have = toml::offered(text);
    let parsed = toml::parse(text).0;
    let mut text = text.to_string();
    let mut added: Vec<String> = Vec::new();
    for table in TABLES
        .into_iter()
        .map(|(name, _)| name)
        .chain([EMULATOR_SECTION])
    {
        let named: Vec<&str> = have
            .get(table)
            .map(|pairs| pairs.iter().map(|(name, _)| name.as_str()).collect())
            .unwrap_or_default();
        let lacking: Vec<(&str, Value, String)> = settings(table)?
            .into_iter()
            .filter(|(name, _, _)| !named.contains(name))
            .map(|(name, value, said)| (name, carried(&parsed, table, name, value), said))
            .collect();
        if !lacking.is_empty() {
            let lines: Vec<String> = lacking
                .iter()
                .flat_map(|(name, value, said)| setting_lines(name, value, said))
                .collect();
            text = toml::append(&text, table, &lines);
            added.extend(
                lacking
                    .iter()
                    .map(|(name, _, _)| format!("[{table}] {name}")),
            );
        }
    }
    Ok((text, added))
}

/// The file with every setting its table does not have taken out, in use or commented out,
/// with the comment above it, and `[azahar]`'s that Azahar lacks; a table pa3ds does not have
/// taken out whole; and the tables in `TABLES`' order, `[azahar]` last, where a table added to
/// the file had gone at its end. The text as it was where nothing needs it, and what was taken
/// out. Run after `fill`, which carries a moved setting's value before its old line goes
/// (`[pa3ds.ui] tones` was left behind after it moved to `[pa3ds.audio]`, and `[pa3ds.touch]` and
/// `[pa3ds.amie]` came after `[azahar]`).
pub fn tidy(text: &str, azahar_lacks: &[String]) -> (String, Vec<String>) {
    let order: Vec<&str> = TABLES
        .into_iter()
        .map(|(name, _)| name)
        .chain([EMULATOR_SECTION])
        .collect();
    let mut kept: Vec<(String, Vec<String>)> = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    for (name, rows) in toml::blocks(text, &[]) {
        if !name.is_empty() && !order.contains(&name.as_str()) {
            removed.push(format!("[{name}]"));
            continue;
        }
        let has: Vec<&str> = if is_table(&name) {
            defaults(&name).into_iter().map(|(each, _)| each).collect()
        } else {
            Vec::new()
        };

        let unknown = |key: &str, _value: &::toml::Value| {
            if name == EMULATOR_SECTION {
                azahar_lacks.iter().any(|each| each == key)
            } else {
                !has.contains(&key)
            }
        };

        let (rows, gone) = toml::drop(&rows, unknown, true);
        removed.extend(gone.into_iter().map(|key| {
            if name.is_empty() {
                key
            } else {
                format!("[{name}] {key}")
            }
        }));
        kept.push((name, rows));
    }
    let at = |name: &str| {
        if name.is_empty() {
            0
        } else {
            order
                .iter()
                .position(|each| *each == name)
                .expect("a table kept is in order")
                + 1
        }
    };
    let ordered = py::sorted_by_lt(kept.clone(), |a, b| at(&a.0) < at(&b.0));
    if removed.is_empty() && ordered == kept {
        return (text.to_string(), Vec::new());
    }
    (toml::joined(&ordered), removed)
}

/// A setting's value as the file had it before it moved here (`MOVED`), or its default: a
/// number as it was, a number's on or off as 1 or 0, and anything else as it was where it is
/// the setting's kind.
fn carried(
    parsed: &IndexMap<String, ::toml::Value>,
    table: &str,
    setting: &str,
    default: Value,
) -> Value {
    let old = MOVED
        .iter()
        .find(|&&(new, _)| new == (table, setting))
        .map(|&(_, old)| old);
    let Some((old_table, old_setting)) = old else {
        return default;
    };
    let found = under(parsed, old_table);
    let value = found.get(old_setting);
    if let Value::Float(_) = default {
        match value {
            Some(::toml::Value::Boolean(value)) => {
                return Value::Float(if *value { 1.0 } else { 0.0 });
            }
            Some(::toml::Value::Integer(value)) => return Value::Float(*value as f64),
            Some(::toml::Value::Float(value)) => return Value::Float(*value),
            _ => {}
        }
    }
    match value {
        Some(value) if same_kind(value, &default) => value_of(value).unwrap_or(default),
        _ => default,
    }
}

/// A table of the parsed file by its dotted name, `pa3ds.ui`: None where it has none, here an
/// empty table, as `toml.table` makes of None.
fn under(parsed: &IndexMap<String, ::toml::Value>, table: &str) -> IndexMap<String, ::toml::Value> {
    let mut found = parsed.clone();
    for key in table.split('.') {
        found = toml::table(found.get(key));
    }
    found
}

/// What a setting does, as a sentence in comment lines short enough for a terminal.
// Python's `_explained` sits beside a public `explained`, so it keeps its underscore.
fn _explained(said: &str) -> Vec<String> {
    let mut rest = said.chars();
    let first: String = rest
        .next()
        .map(|first| first.to_uppercase().collect())
        .unwrap_or_default();
    let sentence = format!("{first}{}", rest.as_str());
    let sentence = if sentence.ends_with('.') {
        sentence
    } else {
        format!("{sentence}.")
    };
    toml::comment(py::wrap(&sentence, 94).expect("94 is a positive width"))
}

fn value(value: &Value) -> String {
    match value {
        Value::Bool(value) => value.to_string(),
        Value::Str(value) => toml::quote(value),
        Value::Int(value) => py::format_g(*value as f64),
        Value::Float(value) => py::format_g(*value),
    }
}

/// Whether a value from the file can stand for a default: 30 for 60.0, but never true for a
/// number, which Python would otherwise count as one.
fn same_kind(value: &::toml::Value, default: &Value) -> bool {
    let is_bool = matches!(value, ::toml::Value::Boolean(_));
    if matches!(default, Value::Bool(_)) || is_bool {
        return is_bool && matches!(default, Value::Bool(_));
    }
    match default {
        Value::Int(_) | Value::Float(_) => {
            matches!(value, ::toml::Value::Integer(_) | ::toml::Value::Float(_))
        }
        Value::Str(_) => matches!(value, ::toml::Value::String(_)),
        Value::Bool(_) => false,
    }
}

/// A value from the file as the kind of setting it is, which only `bool`, `int`, `float` and
/// `str` are.
fn value_of(value: &::toml::Value) -> Option<Value> {
    match value {
        ::toml::Value::Boolean(value) => Some(Value::Bool(*value)),
        ::toml::Value::Integer(value) => Some(Value::Int(*value)),
        ::toml::Value::Float(value) => Some(Value::Float(*value)),
        ::toml::Value::String(value) => Some(Value::Str(value.clone())),
        _ => None,
    }
}

/// `repr(value)` of what a TOML parser handed back to Python: a `dict`, a `list`, a `datetime`.
pub(crate) fn repr_of(value: &::toml::Value) -> String {
    match value {
        ::toml::Value::String(value) => py::repr(value),
        ::toml::Value::Integer(value) => value.to_string(),
        ::toml::Value::Float(value) => py::float_repr(*value),
        ::toml::Value::Boolean(true) => "True".to_string(),
        ::toml::Value::Boolean(false) => "False".to_string(),
        ::toml::Value::Datetime(value) => datetime_repr(value),
        ::toml::Value::Array(items) => {
            let items: Vec<String> = items.iter().map(repr_of).collect();
            format!("[{}]", items.join(", "))
        }
        ::toml::Value::Table(items) => {
            let items: Vec<String> = items
                .iter()
                .map(|(key, held)| format!("{}: {}", py::repr(key), repr_of(held)))
                .collect();
            format!("{{{}}}", items.join(", "))
        }
    }
}

/// `repr` of the `date`, `time` or `datetime` that `tomllib` makes of a TOML date and time.
fn datetime_repr(value: &::toml::value::Datetime) -> String {
    let time = value.time.map(|time| {
        let microsecond = time.nanosecond / 1000;
        let mut parts = vec![time.hour.to_string(), time.minute.to_string()];
        if microsecond != 0 {
            parts.push(time.second.to_string());
            parts.push(microsecond.to_string());
        } else if time.second != 0 {
            parts.push(time.second.to_string());
        }
        parts
    });
    let date = value.date.map(|date| {
        vec![
            date.year.to_string(),
            date.month.to_string(),
            date.day.to_string(),
        ]
    });
    match (date, time) {
        (Some(date), None) => format!("datetime.date({})", date.join(", ")),
        (None, Some(time)) => format!("datetime.time({})", time.join(", ")),
        (date, time) => {
            let parts = [date.unwrap_or_default(), time.unwrap_or_default()].concat();
            let zone = match value.offset {
                None => String::new(),
                Some(::toml::value::Offset::Z)
                | Some(::toml::value::Offset::Custom { minutes: 0 }) => {
                    ", tzinfo=datetime.timezone.utc".to_string()
                }
                Some(::toml::value::Offset::Custom { minutes }) => {
                    let seconds = i64::from(minutes) * 60;
                    let (days, seconds) =
                        (py::floordiv(seconds, 86400), py::modulo(seconds, 86400));
                    let mut delta = Vec::new();
                    if days != 0 {
                        delta.push(format!("days={days}"));
                    }
                    if seconds != 0 {
                        delta.push(format!("seconds={seconds}"));
                    }
                    format!(
                        ", tzinfo=datetime.timezone(datetime.timedelta({}))",
                        delta.join(", ")
                    )
                }
            };
            format!("datetime.datetime({}{zone})", parts.join(", "))
        }
    }
}

/// One table's settings: what the file says where it is the right kind, and the defaults for
/// the rest. A table under this one (`[pa3ds.ui]` under `[pa3ds]`) is its own business.
fn table<T: Table>(
    found: &IndexMap<String, ::toml::Value>,
    name: &str,
    path: &Path,
    notes: &mut Vec<String>,
) -> T {
    let mut defaults = T::default();
    // The fields, not `hasattr`: `__doc__ = "x"` is an attribute of every table and no setting.
    let fields = defaults.fields();
    let mut kept: Vec<(&str, Value)> = Vec::new();
    for (setting, value) in found {
        if is_table(&format!("{name}.{setting}")) {
            continue;
        }
        match fields.iter().find(|(field, _)| *field == setting.as_str()) {
            None => notes.push(format!(
                "{}: [{name}] has no setting called {}",
                py::path_str(path),
                py::repr(setting)
            )),
            Some((field, default)) => match value_of(value) {
                Some(kept_value) if same_kind(value, default) => kept.push((*field, kept_value)),
                _ => notes.push(format!(
                    "{}: [{name}] {setting} = {} is not a setting it can take",
                    py::path_str(path),
                    repr_of(value)
                )),
            },
        }
    }
    for (setting, value) in kept {
        defaults.set(setting, value);
    }
    defaults
}

/// The table `Tables` keeps as `attribute`, read from the parsed file under its name in
/// `TABLES` (`table`): one turn of Python's loop over `Tables`' fields.
fn placed<T: Table>(
    loaded: &IndexMap<String, ::toml::Value>,
    attribute: &str,
    path: &Path,
    notes: &mut Vec<String>,
) -> T {
    let name = TABLES
        .iter()
        .find(|(_, on)| *on == attribute)
        .map(|(name, _)| *name)
        .expect("every field of `Tables` has its line in `TABLES`");
    table(&under(loaded, name), name, path, notes)
}

/// `[pa3ds.ui] language` as the settings file says it, or "": read before anything is said,
/// `prepare`'s own sentence among it, so that it is said in that language.
pub fn ui_language(home: Option<&Path>) -> Result<String> {
    let ours = toml::table(toml::read(&config_path(home)?).get("pa3ds"));
    Ok(match toml::table(ours.get("ui")).get("language") {
        Some(::toml::Value::String(language)) => language.clone(),
        _ => String::new(),
    })
}

/// Read the settings file, writing it the first time, and patch Azahar's settings.
///
/// `write` off reads and reports without touching either file. `running` says Azahar is open,
/// when its config is left alone (`azahar.save`).
pub fn prepare(
    home: Option<&Path>,
    emulator: Option<&Path>,
    write: bool,
    running: bool,
) -> Result<Config> {
    let path = config_path(home)?;
    let mut notes: Vec<String> = Vec::new();
    let mut loaded: IndexMap<String, ::toml::Value> = IndexMap::new();
    let mut problem = String::new();
    // The file as read, and as filled in and tidied, written once Azahar's settings are read,
    // which say what of `[azahar]` Azahar has no setting for.
    let mut text = String::new();
    let mut filled = String::new();
    if !path.exists() {
        if write && toml::write(&path, &render()?)? {
            notes.push(format!(
                "wrote {} with the default settings",
                py::path_str(&path)
            ));
        }
        let mut shipped = ::toml::Table::new();
        for (name, (default, _)) in azahar() {
            shipped.insert(
                name.to_string(),
                match default {
                    Value::Bool(default) => ::toml::Value::Boolean(default),
                    Value::Int(default) => ::toml::Value::Integer(default),
                    Value::Float(default) => ::toml::Value::Float(default),
                    Value::Str(default) => ::toml::Value::String(default),
                },
            );
        }
        loaded.insert(EMULATOR_SECTION.to_string(), ::toml::Value::Table(shipped));
    } else {
        (text, loaded, problem) = toml::load(&path);
        let added;
        (filled, added) = if problem.is_empty() {
            fill(&text)?
        } else {
            (text.clone(), Vec::new())
        };
        let held = toml::table(loaded.get(EMULATOR_SECTION));
        let old = old_touch();
        // Python's `==` says True is 1, so `use_touchpad = 1` is as shipped too.
        let shipped = old.iter().all(|(name, value)| {
            held.get(*name).is_some_and(|held| match (value, held) {
                (Value::Bool(value), ::toml::Value::Boolean(held)) => held == value,
                (Value::Bool(value), ::toml::Value::Integer(held)) => *held == i64::from(*value),
                (Value::Bool(value), ::toml::Value::Float(held)) => {
                    *held == f64::from(u8::from(*value))
                }
                (Value::Str(value), ::toml::Value::String(held)) => held == value,
                _ => false,
            })
        });
        let lacking: Vec<String> = if shipped {
            old.keys().map(|name| name.to_string()).collect()
        } else {
            Vec::new()
        };
        let removed;
        (filled, removed) = if problem.is_empty() {
            tidy(&filled, &lacking)
        } else {
            (filled, Vec::new())
        };
        if !problem.is_empty() {
            notes.push(format!(
                "{} could not be read, using the default settings: {problem}",
                py::path_str(&path)
            ));
        }
        if !added.is_empty() {
            notes.push(format!(
                "added to {}: {}",
                py::path_str(&path),
                added.join(", ")
            ));
        }
        if !removed.is_empty() {
            notes.push(format!(
                "took out of {}, which pa3ds has no setting for: {}",
                py::path_str(&path),
                removed.join(", ")
            ));
        }
        if filled != text {
            let (refilled, broken) = toml::parse(&filled);
            if !broken.is_empty() {
                // `fill` and `tidy` go a line at a time, and know no dotted key: under
                // `azahar.made_up = 1` the `[azahar]` added declares that table twice.
                notes.push(format!(
                    "{} is left as it was, as what pa3ds would add to it does not read back: \
                     {broken}",
                    py::path_str(&path)
                ));
                filled = text.clone();
            } else {
                loaded = refilled;
            }
        }
    }

    // In `Tables`' order, which the notes have always come in, `[pa3ds.extras]`'s before
    // `[pa3ds.training]`'s though the file has them the other way round. Python loops over
    // `Tables`' fields; here each is a type of its own, read in that order (`placed`).
    let mut general: General = placed(&loaded, "general", &path, &mut notes);
    // `not general.poll_rate > 0` is also true of a NaN, which no comparison orders.
    if general.poll_rate.is_nan() || general.poll_rate <= 0.0 {
        let rate = General::default().poll_rate;
        notes.push(format!(
            "{}: poll_rate must be above zero, reading at {}",
            py::path_str(&path),
            py::format_g(rate)
        ));
        general.poll_rate = rate;
    }
    let ui: Ui = placed(&loaded, "ui", &path, &mut notes);
    let mut audio: Audio = placed(&loaded, "audio", &path, &mut notes);
    let volumes = [
        audio.tones,
        audio.footsteps,
        audio.ticks,
        audio.feedback_sounds,
    ];
    if volumes.iter().any(|&each| each < 0.0) {
        notes.push(format!(
            "{}: [pa3ds.audio] cannot be below 0, playing at its default",
            py::path_str(&path)
        ));
        let default = Audio::default();
        let or_default = |each: f64, default: f64| if each >= 0.0 { each } else { default };
        audio = Audio {
            tones: or_default(audio.tones, default.tones),
            footsteps: or_default(audio.footsteps, default.footsteps),
            ticks: or_default(audio.ticks, default.ticks),
            feedback_sounds: or_default(audio.feedback_sounds, default.feedback_sounds),
        };
    }
    let navigation: Navigation = placed(&loaded, "navigation", &path, &mut notes);
    let touch: Touch = placed(&loaded, "touch", &path, &mut notes);
    let amie: Amie = placed(&loaded, "amie", &path, &mut notes);
    let extras: Extras = placed(&loaded, "extras", &path, &mut notes);
    let training: Training = placed(&loaded, "training", &path, &mut notes);
    let finder: PokeFinder = placed(&loaded, "finder", &path, &mut notes);
    let mantine_surf: MantineSurf = placed(&loaded, "mantine_surf", &path, &mut notes);

    let mut wanted: IndexMap<String, Value> = IndexMap::new();
    for (name, value) in toml::table(loaded.get(EMULATOR_SECTION)) {
        match value_of(&value) {
            Some(value) => {
                wanted.insert(name, value);
            }
            None => notes.push(format!(
                "{}: Azahar's {name} is not a setting it can take",
                py::path_str(&path)
            )),
        }
    }

    let mut saved = String::new();
    let mut folder = general.azahar_folder.clone();
    if emulator.is_none()
        && folder.is_empty()
        && let Some(found) = azahar::found_portable()?
    {
        folder = py::path_str(&found);
        notes.push(format!("a portable Azahar found at {folder}"));
    }
    let config = match emulator {
        None => azahar::emulator_config(&folder)?,
        Some(emulator) => emulator.to_path_buf(),
    };
    notes.push(format!(
        "Azahar's settings are read from {}",
        py::path_str(&config)
    ));
    if !wanted.is_empty() {
        let emulated = azahar::read_config(&config, &mut notes);
        if !emulated.is_empty() {
            // Of `[azahar]`, what neither pa3ds ships nor Azahar has goes, as `tidy` takes out a
            // setting of pa3ds's own it no longer has.
            let shipped = azahar();
            let lacking: Vec<String> = azahar::lacks(&emulated, wanted.keys().map(String::as_str))
                .into_iter()
                .filter(|name| !shipped.contains_key(name.as_str()))
                .collect();
            if !lacking.is_empty() && !filled.is_empty() && problem.is_empty() {
                let removed;
                (filled, removed) = tidy(&filled, &lacking);
                // A dotted key (`azahar.made_up = 1`) is no line `tidy` takes out: noted only
                // once gone, or it would be noted at every start.
                if !removed.is_empty() {
                    notes.push(format!(
                        "took out of {}, which Azahar has no setting for: {}",
                        py::path_str(&path),
                        removed.join(", ")
                    ));
                }
                wanted.retain(|name, _| !lacking.contains(name));
            }
            let (patched, changed) = azahar::patch_settings(&emulated, &wanted);
            notes.extend(changed);
            saved = azahar::save(&config, &emulated, &patched, write, running, &mut notes);
        } else {
            // An Azahar never started has no settings yet: said, or its RPC server stays off
            // unheard.
            saved = "missing".to_string();
        }
    }
    if filled != text && write && !toml::write(&path, &filled)? {
        notes.push(format!("{} could not be written", py::path_str(&path)));
    }
    let said = if saved.is_empty() {
        String::new()
    } else {
        own(&format!("azahar-settings-{saved}"), &[])
    };
    let said = if problem.is_empty() {
        said
    } else {
        keyfile::unreadable(&path, &problem)
    };
    Ok(Config {
        tables: Tables {
            general,
            ui,
            audio,
            navigation,
            touch,
            amie,
            extras,
            training,
            finder,
            mantine_surf,
        },
        notes,
        said,
        warning: !problem.is_empty() || matches!(saved.as_str(), "waiting" | "missing"),
        emulator: config,
    })
}

/// Set `azahar_folder` in the settings file to `folder`, as the player asked by choosing it
/// (`change`).
pub fn remember_azahar(folder: &Path, home: Option<&Path>) -> Result<bool> {
    change(
        &[(
            "pa3ds.azahar_folder".to_string(),
            Value::Str(py::path_str(folder)),
        )],
        home,
    )
}

/// Set each setting in the settings file, named by its table and itself
/// (`pa3ds.ui.pauses`), as the player asked: on its line, commented out or not, or else added to
/// its table. Nothing else in the file changes, its comments and order kept (the settings
/// dialog, ADR-0039). False when the file cannot be read or written.
pub fn change(settings: &[(String, Value)], home: Option<&Path>) -> Result<bool> {
    let path = config_path(home)?;
    let (mut text, _, problem) = toml::load(&path);
    if !problem.is_empty() {
        return Ok(false);
    }
    for (name, setting_value) in settings {
        let (table, setting) = name.rsplit_once('.').unwrap_or(("", name));
        let line = format!("{setting} = {}", value(setting_value));
        text = toml::replace(&text, table, setting, &line)
            .unwrap_or_else(|| toml::append(&text, table, &[&line]));
    }
    toml::write(&path, &text)
}
