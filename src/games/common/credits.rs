//! The credits: the staff's names and the song's words, each said or left to a file, as the player
//! chooses (`[pa3ds.ui] credits_names` and `credits_song`).
//!
//! Each game plays its credits as an app of their own, and what they write is one file of its text,
//! the staff's headings and names. X and Y write a song beside them, another file: each line in the
//! player's language with the French under it, and the last four in all seven languages at once
//! (y_credits). With the names and the photos' descriptions that was four things said at a time.
//!
//! A line is left unsaid only where it is one the ROM has as a name, or as the song in a language
//! not asked for. Whatever else the credits write is said: Omega Ruby's and Alpha Sapphire's go on
//! into a scene of the story.
//!
//! Bound by:
//! - ADR-0032: the file is the player's, under `user`, and made from their own ROM. The song is
//!   somebody's, so its words are never in pa3ds itself.

use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::azahar::os_error;
use crate::core::config::{SONG_ALL, SONG_OWN, Ui};
use crate::core::rom::{Rom, unpacked};
use crate::games::common::garc::{garc_files, message_lines, plain};
use crate::games::common::screen::{ScreenPoll, ScreenText};
use crate::games::common::session::Setup;
use crate::py::{self, Error, Log, Result};

/// Under the player's folder, a file a pair of games: `user/credits/X and Y.txt`.
pub const FOLDER: &str = "credits";

/// Where a game keeps its credits.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    /// The class of the process that plays them.
    pub app: &'static str,
    /// The text archive a language, Japanese in kanji as `ja-kanji` where the song is there too:
    /// pa3ds knows a player who reads either as `ja`.
    pub archives: IndexMap<&'static str, &'static str>,
    /// The text file of the staff's headings and names.
    pub names: i64,
    /// The text file of the song's lines, its title last; None in a game that writes none.
    pub song: Option<i64>,
}

/// What the credits write, a list of lines each.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    /// The language the game is read in.
    pub own: String,
    pub names: Vec<String>,
    /// The song in each language the game has it in, the player's own first, its title the last
    /// line of each; empty for none.
    pub songs: IndexMap<String, Vec<String>>,
}

impl Words {
    pub fn load(rom: &Rom, language: &str, source: &Source) -> Result<Words> {
        let lines = |archive: &str, files: &[i64]| -> Result<Vec<Vec<String>>> {
            let held = garc_files(&rom.read(archive)?)?;
            files
                .iter()
                .map(|&file| {
                    let file = held
                        .get(file as usize)
                        .ok_or_else(|| Error::index("list index out of range"))?;
                    Ok(message_lines(&unpacked(file)?)?
                        .iter()
                        .map(|line| words(&plain(line)))
                        .filter(|words| !words.is_empty())
                        .collect())
                })
                .collect()
        };
        let own = source
            .archives
            .get(language)
            .ok_or_else(|| Error::key(py::repr(language)))?;
        let Some(song) = source.song else {
            return Ok(Words {
                own: language.to_string(),
                names: lines(own, &[source.names])?.remove(0),
                songs: IndexMap::new(),
            });
        };
        let mut read = lines(own, &[source.names, song])?;
        let names = read.remove(0);
        let mut songs = IndexMap::from([(language.to_string(), read.remove(0))]);
        for (&other, archive) in &source.archives {
            if other != language {
                songs.insert(other.to_string(), lines(archive, &[song])?.remove(0));
            }
        }
        Ok(Words {
            own: language.to_string(),
            names,
            songs,
        })
    }
}

/// What reads the credits' words out of the ROM, in a language.
pub type Read<'a> = &'a dyn Fn(&Rom, &str) -> Result<Words>;
/// `Setup.words`, as [`Credits`] is handed it.
pub type Load = Rc<dyn Fn(Read, &str) -> Result<Option<Words>>>;

/// Leaves out of a screen what the player wants unsaid of the credits, and writes it down.
pub struct Credits {
    source: Source,
    load: Load,
    names: bool,
    song: String,
    file: Option<PathBuf>,
    log: Log,
    playing: bool,
    /// The lines left unsaid while the credits play; none of any other app's.
    unsaid: HashSet<String>,
}

impl Credits {
    /// `load` is `Setup.words`, and `file` where the credits' words are written, or None to
    /// write nothing, as a run with no folder of the player's does.
    pub fn new(source: Source, ui: &Ui, load: Load, file: Option<PathBuf>, log: Log) -> Self {
        Credits {
            source,
            load,
            names: ui.credits_names,
            song: ui.credits_song.clone(),
            file,
            log,
            playing: false,
            unsaid: HashSet::new(),
        }
    }

    /// The credits of the game `name`, as `setup` has the player's settings and folder.
    pub fn of(source: Source, name: &str, setup: &Setup) -> Self {
        let file = setup
            .names_home
            .as_ref()
            .map(|home| home.join(FOLDER).join(format!("{name}.txt")));
        let of = setup.clone();
        Credits::new(
            source,
            &setup.tables.ui,
            Rc::new(move |read, missing| of.words(read, missing)),
            file,
            setup.log.clone(),
        )
    }

    /// Another app has started. The ROM is read as the credits do, and not at all where
    /// nothing of them is left out.
    pub fn started(&mut self, app: Option<&str>) -> Result<()> {
        self.unsaid.clear();
        let source = &self.source;
        self.playing = app == Some(source.app);
        let whole = self.names && (source.song.is_none() || self.song == SONG_ALL);
        if !self.playing || whole {
            return Ok(());
        }
        let words = (self.load)(
            &|rom: &Rom, language: &str| Words::load(rom, language, source),
            "the credits are said whole",
        )?;
        let Some(words) = words else {
            return Ok(());
        };
        self.unsaid = unsaid(&words, self.names, &self.song);
        self.write(&words);
        Ok(())
    }

    /// `screen` without what is left unsaid, and with nothing in it coming back: the names
    /// go round the same few panes, so a pane given the words it last had, "LEAD" over another
    /// team, is a new name's, and not a screen come back that is read whole again
    /// (`ScreenAnnouncer._with_what_stayed`).
    pub fn heard(&self, screen: ScreenPoll) -> ScreenPoll {
        if !self.playing {
            return screen;
        }
        let kept = |pieces: Vec<ScreenText>| -> Vec<ScreenText> {
            pieces
                .into_iter()
                .filter(|piece| !self.unsaid.contains(&words(&piece.text)))
                .map(|piece| ScreenText {
                    returned: false,
                    ..piece
                })
                .collect()
        };
        ScreenPoll {
            texts: kept(screen.texts),
            on_screen: kept(screen.on_screen),
            left: kept(screen.left),
            ..screen
        }
    }

    fn write(&self, words: &Words) {
        let Some(file) = &self.file else {
            return;
        };
        let mut parts = vec![words.names.join("\n")];
        for (language, song) in &words.songs {
            if let Some((title, lines)) = song.split_last() {
                let mut part = vec![format!("{title} ({language})")];
                part.extend_from_slice(lines);
                parts.push(part.join("\n"));
            }
        }
        let text = parts.join("\n\n") + "\n";
        // `Path.write_text` opens the file in text mode, which writes each "\n" as the platform's
        // line ending: a file pa3ds writes on Windows has CRLF lines, as the Python's did.
        let body = if cfg!(windows) {
            text.replace('\n', "\r\n")
        } else {
            text
        };
        let folder = file.parent().unwrap_or(file);
        let written = match std::fs::create_dir_all(folder) {
            Err(error) => Err(os_error(&error, folder, false)),
            Ok(()) => std::fs::write(file, body).map_err(|error| os_error(&error, file, true)),
        };
        let shown = py::path_str(file);
        if let Err(error) = written {
            (self.log)(&format!(
                "the credits could not be written to {shown}: {error}"
            ));
            return;
        }
        (self.log)(&format!("the credits are written to {shown}"));
    }
}

/// The lines a player with these settings does not hear.
pub fn unsaid(words: &Words, names: bool, song: &str) -> HashSet<String> {
    let mut out: HashSet<String> = if names {
        HashSet::new()
    } else {
        words.names.iter().cloned().collect()
    };
    if song != SONG_ALL {
        out.extend(words.songs.values().flatten().cloned());
    }
    if song == SONG_OWN {
        for (language, lines) in &words.songs {
            if language.starts_with(&words.own) {
                for line in lines {
                    out.remove(line);
                }
            }
        }
    }
    out
}

/// A line as it is compared: a song's is in two rows, and a screen's words come in one.
fn words(text: &str) -> String {
    py::split(text).join(" ")
}
