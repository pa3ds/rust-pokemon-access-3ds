//! Sun's own words out of the player's ROM: its system text, a file a screen.
//!
//! The text files are ORAS's format in version 0x0600 archives, one archive a language: `a/0/3/0` is
//! the Japanese in kana and `a/0/3/1` in kanji, then English, French, Italian, German, Spanish,
//! Korean, and Chinese in simplified and traditional characters, each told by the word the Bag's
//! empty pocket says (spike 111). The session reads the archive once, for the menus, the zones'
//! place names and the game text's tables, and a file is decoded the first time it is asked for,
//! by Sun's number: the Ultra games keep most of them a few files on (`sm.VersionLayout`).

use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::SyncRefCell;
use crate::core::rom::Rom;
use crate::games::common::garc::{garc_files, message_lines, plain};
use crate::games::sm::{VersionLayout, layout_of};
use crate::py::{self, Error, Kind, Result};

/// A dict in the order Python wrote it, looked up by its first of each pair.
pub const TEXT_ARCHIVES: [(&str, &str); 9] = [
    ("ja", "a/0/3/0"),
    ("en", "a/0/3/2"),
    ("fr", "a/0/3/3"),
    ("it", "a/0/3/4"),
    ("de", "a/0/3/5"),
    ("es", "a/0/3/6"),
    ("ko", "a/0/3/7"),
    ("zh-CN", "a/0/3/8"),
    ("zh-TW", "a/0/3/9"),
];

/// Sun's system text, each file a list of lines without their control sequences, by Sun's
/// number whichever version (`files`).
///
/// A clone shares its files with the one it was cloned from, as every holder of Python's one
/// object does: the zones, the game text and the menus.
#[derive(Debug, Clone)]
pub struct SunText {
    /// Each file's lines by Sun's number: those given, or with an archive those decoded so far,
    /// each the first time it is asked for (Python's `_Decoded`).
    files: Arc<SyncRefCell<IndexMap<i64, Arc<Vec<String>>>>>,
    /// The archive's files as the ROM has them, by the version's own numbers: what a scene
    /// names (`gametext.SunGameText.line`).
    pub archive: Arc<Vec<Vec<u8>>>,
    /// The version whose numbers `archive` keeps its files by; None where the files are given
    /// and nothing is decoded.
    layout: Option<VersionLayout>,
}

impl PartialEq for SunText {
    fn eq(&self, other: &SunText) -> bool {
        // One lock at a time: a clone's files are the same cell.
        (Arc::ptr_eq(&self.files, &other.files) || {
            let mine = self.files.borrow().clone();
            mine == *other.files.borrow()
        }) && self.archive == other.archive
    }
}

impl SunText {
    /// `SunText(files)`: these files' lines by Sun's number, and no archive.
    pub fn new(files: IndexMap<i64, Vec<String>>) -> SunText {
        SunText {
            files: Arc::new(SyncRefCell::new(
                files
                    .into_iter()
                    .map(|(number, lines)| (number, Arc::new(lines)))
                    .collect(),
            )),
            archive: Arc::new(Vec::new()),
            layout: None,
        }
    }

    /// The system text in `language`. A RomError for a language Sun has no text in.
    pub fn load(rom: &Rom, language: &str) -> Result<SunText> {
        let archive = TEXT_ARCHIVES
            .iter()
            .find(|(known, _)| *known == language)
            .map(|&(_, archive)| archive);
        let Some(archive) = archive else {
            return Err(Error::new(
                Kind::RomError,
                format!("Sun has no text in {}", py::repr(language)),
            ));
        };
        let files = garc_files(&rom.read(archive)?)?;
        Ok(SunText {
            files: Arc::new(SyncRefCell::new(IndexMap::new())),
            archive: Arc::new(files),
            layout: Some(layout_of(rom.title_id)),
        })
    }

    /// A file's lines, or none for a file that is not there or not text.
    pub fn lines(&self, file: i64) -> Arc<Vec<String>> {
        if let Some(lines) = self.files.borrow().get(&file) {
            return lines.clone();
        }
        let Some(layout) = self.layout else {
            return Arc::new(Vec::new());
        };
        // `_Decoded.__missing__`: a file that is not there or not text is none, asked again
        // each time it is asked for.
        // `self._files[self._layout.system(number)]`, which counts a negative number from the
        // end.
        let at = layout.system(file);
        let at = if at < 0 {
            at + self.archive.len() as i64
        } else {
            at
        };
        let Some(data) = usize::try_from(at).ok().and_then(|at| self.archive.get(at)) else {
            return Arc::new(Vec::new());
        };
        let lines = match message_lines(data) {
            Ok(lines) => lines,
            Err(error) if error.is(Kind::IndexError) || error.is(Kind::RomError) => {
                return Arc::new(Vec::new());
            }
            // `message_lines` raises nothing else once it has found its lines within the file.
            Err(error) => panic!("{error}"),
        };
        let lines = Arc::new(
            lines
                .iter()
                .map(|line| plain(line))
                .collect::<Vec<String>>(),
        );
        self.files.borrow_mut().insert(file, lines.clone());
        lines
    }

    /// One line of a file, or None for one that is not there or says nothing.
    pub fn line(&self, file: i64, index: i64) -> Option<String> {
        let lines = self.lines(file);
        if 0 <= index && index < lines.len() as i64 {
            let line = &lines[index as usize];
            if line.is_empty() {
                None
            } else {
                Some(line.clone())
            }
        } else {
            None
        }
    }
}
