//! What a picture of Sun's draws now, by the name of its image's file.
//!
//! Some pictures are given another image as the game runs, the effectiveness tag on a battle's move
//! buttons among them, so neither the pane nor its layout file says which one shows. The image drawn
//! is at the picture's material, and is a file of the archive its layout was built from, in memory
//! whole and where it was loaded: where the image starts names it (spike 353, in Sun):
//!
//! ```text
//! Picture   +0xa4 -> its nw::lyt::Material
//! Material  +0x78 -> its texture maps, the first at the start
//! Picture   +0xb9 u8 how many sets of texture coordinates    +0xbc -> them, 0x20 bytes a set,
//!           the top left corner's u and v first, f32, in shares of the image
//! map       +0x04 u16 width, u16 height as seen    +0x0c the image's physical address
//!           +0x10 u16 width, u16 height as stored    +0x1c the GPU's format
//! work      +0xf4 -> what its layout was built from    (the work's other fields: `sm.lyt`)
//! that      +0x00 -> its nw::lyt::MultiArcResourceAccessor
//! accessor  +0x04 u32 how many archives    +0x08 -> the first one's link
//! link      +0x00 -> the next link, or the list at the accessor's +0x08    +0x08 -> its SARC
//! ```
//!
//! Others are cut from one sheet of many, and what they show is the place on it they are cut from.
//!
//! An archive is a SARC, whose names are in the file itself:
//!
//! ```text
//! SARC      +0x04 u16 header size, 0x14    +0x06 u16 0xFEFF    +0x08 u32 size
//!           +0x0c u32 where the files' bytes start
//! SFAT      +0x04 u16 header size, 0x0c    +0x06 u16 files
//!           then 0x10 a file: the name's hash, u32 whose low three bytes are the name's place in
//!           words, where the file starts and where it ends, from the files' bytes
//! SFNT      +0x04 u16 header size, 8, then the names, each ended by a zero and padded to a word
//! ```
//!
//! Bound by:
//! - ADR-0035: an archive is read only up to its files' bytes, which the GPU draws from.
//! - ADR-0036: a picture the game fills in as it runs is named by the image it draws.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::{f32, u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::layout::Layouts;
use crate::games::common::pictures::named;
use crate::games::sm::screens::beans::ImageNames;
use crate::games::sm::screens::summary::Drawn;
use crate::py::{self, Result};

pub const PICTURE_MATERIAL: i64 = 0xA4;
pub const PICTURE_SETS: i64 = 0xB9;
pub const PICTURE_COORDS: i64 = 0xBC;
pub const MATERIAL_MAPS: i64 = 0x78;
pub const MAP_SIZE: i64 = 0x04;
pub const MAP_IMAGE: i64 = 0x0C;
pub const WORK_BUILT_FROM: i64 = 0xF4;
pub const ACCESSOR_CLASS: &str = "N2nw3lyt24MultiArcResourceAccessorE";
pub const ACCESSOR_LINKS: i64 = 0x08;
pub const LINK_ARCHIVE: i64 = 0x08;
/// Links followed at most: the battle's layouts had one archive each.
pub const MAX_ARCHIVES: i64 = 8;

/// Where FCRAM starts, to the GPU and to the game: Sun's linear memory is all of it.
pub const PHYSICAL: i64 = 0x20000000;
pub const LINEAR: i64 = 0x30000000;

pub const SARC: &[u8] = b"SARC\x14\x00\xff\xfe";
pub const SARC_HEAD: i64 = 0x14;
pub const SARC_FILES: i64 = 0x0C;
pub const SFAT_HEAD: i64 = 0x0C;
pub const SFAT_FILE: i64 = 0x10;
pub const SFNT_HEAD: i64 = 0x08;
/// The longest archive head read: the battle's, 128 files, is 0x1a80.
pub const MAX_HEAD: i64 = 0x10000;

/// Each file's name -> where it starts in its archive, from the archive's bytes up to its
/// files'. Empty where they are no SARC.
pub fn sarc_files(head: &[u8]) -> Result<IndexMap<String, i64>> {
    let mut out: IndexMap<String, i64> = IndexMap::new();
    if py::slice(head, 0, 8) != SARC || py::slice(head, SARC_HEAD, SARC_HEAD + 4) != b"SFAT" {
        return Ok(out);
    }
    let count = u16(head, SARC_HEAD + 6)?;
    let mut names = SARC_HEAD + SFAT_HEAD + count * SFAT_FILE;
    if py::slice(head, names, names + 4) != b"SFNT" {
        return Ok(out);
    }
    names += SFNT_HEAD;
    let mut at = SARC_HEAD + SFAT_HEAD;
    while at < names - SFNT_HEAD {
        let start = names + (u32(head, at + 4)? & 0xFFFFFF) * 4;
        // `head.find(b"\0", start)`, -1 where there is none.
        let end = py::slice_from(head, start)
            .iter()
            .position(|&byte| byte == 0)
            .map_or(-1, |n| start + n as i64);
        let name = py::decode_ascii(py::slice(head, start, end));
        let file = name.rsplit('/').next().unwrap_or("").to_string();
        out.insert(file, u32(head, SARC_FILES)? + u32(head, at + 8)?);
        at += SFAT_FILE;
    }
    Ok(out)
}

/// The images the pictures on screen draw, by their files' names.
pub struct Images {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    /// A layout's root -> where each file of its archives starts, with its name. Dicts only looked
    /// up.
    files: RefCell<HashMap<i64, HashMap<i64, String>>>,
}

impl Images {
    pub fn new(memory: Arc<dyn Memory>, names: Arc<ClassNames>, layouts: Rc<Layouts>) -> Self {
        Images {
            memory,
            names,
            layouts,
            files: RefCell::default(),
        }
    }

    /// Forget the archives of every layout but these: another may be loaded where one was.
    pub fn keep(&self, roots: &IndexSet<i64>) {
        self.files
            .borrow_mut()
            .retain(|root, _files| roots.contains(root));
    }

    /// The file name of the image a picture draws now, `Battle_Kouka_03.bflim`, or None where
    /// its layout's archives have none there.
    pub fn name(&self, picture: i64) -> Result<Option<String>> {
        let r#where = self.layouts.placement(picture)?;
        let material = self.word(picture + PICTURE_MATERIAL)?;
        let maps = if material != 0 {
            self.word(material + MATERIAL_MAPS)?
        } else {
            0
        };
        let image = if maps != 0 {
            self.word(maps + MAP_IMAGE)?
        } else {
            0
        };
        let Some(r#where) = r#where.filter(|_| image != 0) else {
            return Ok(None);
        };
        let known = self.files.borrow().contains_key(&r#where.root);
        if !known {
            let files = self.archived(r#where.root)?;
            self.files.borrow_mut().insert(r#where.root, files);
        }
        Ok(self.files.borrow()[&r#where.root]
            .get(&(image - PHYSICAL + LINEAR))
            .cloned())
    }

    /// What pa3ds calls the image a picture draws now, or None where it has no words.
    pub fn words(&self, picture: i64) -> Result<Option<String>> {
        Ok(self.name(picture)?.and_then(|name| named(&name)))
    }

    /// The pixel of its image a picture is cut from, the cut's top left across and down, or
    /// None where it draws no image.
    pub fn cut_from(&self, picture: i64) -> Result<Option<(i64, i64)>> {
        let material = self.word(picture + PICTURE_MATERIAL)?;
        let maps = if material != 0 {
            self.word(material + MATERIAL_MAPS)?
        } else {
            0
        };
        let coords = if self.memory.read(picture + PICTURE_SETS, 1)?[0] != 0 {
            self.word(picture + PICTURE_COORDS)?
        } else {
            0
        };
        if maps == 0 || coords == 0 {
            return Ok(None);
        }
        let size = self.memory.read(maps + MAP_SIZE, 4)?;
        let corner = self.memory.read(coords, 8)?;
        let across = f32(&corner, 0)? * u16(&size, 0)? as f64;
        let down = f32(&corner, 4)? * u16(&size, 2)? as f64;
        Ok(if (across + down).is_finite() {
            Some((py::round(across)?, py::round(down)?))
        } else {
            None
        })
    }

    fn archived(&self, root: i64) -> Result<HashMap<i64, String>> {
        let work = self
            .layouts
            .works()
            .into_iter()
            .find(|&(_work, at)| at == root)
            .map_or(0, |(work, _at)| work);
        let built_from = if work != 0 {
            self.word(work + WORK_BUILT_FROM)?
        } else {
            0
        };
        let accessor = if built_from != 0 {
            self.word(built_from)?
        } else {
            0
        };
        let mut out: HashMap<i64, String> = HashMap::new();
        if accessor == 0 || self.names.of_object(accessor)?.as_deref() != Some(ACCESSOR_CLASS) {
            return Ok(out);
        }
        let mut link = self.word(accessor + ACCESSOR_LINKS)?;
        for _ in 0..MAX_ARCHIVES {
            if link == 0 || link == accessor + ACCESSOR_LINKS {
                break;
            }
            let archive = self.word(link + LINK_ARCHIVE)?;
            if archive != 0 {
                let size = u32(&self.memory.read(archive, SARC_HEAD)?, SARC_FILES)?;
                if SARC_HEAD < size && size <= MAX_HEAD {
                    let files = sarc_files(&self.memory.read(archive, size)?)?;
                    out.extend(
                        files
                            .into_iter()
                            .map(|(name, start)| (archive + start, name)),
                    );
                }
            }
            link = self.word(link)?;
        }
        Ok(out)
    }

    fn word(&self, address: i64) -> Result<i64> {
        u32(&self.memory.read(address, 4)?, 0)
    }
}

/// What Poké Pelago's reader asks of them.
impl ImageNames for Images {
    fn keep(&self, roots: &IndexSet<i64>) {
        Images::keep(self, roots);
    }

    fn name(&self, picture: i64) -> Result<Option<String>> {
        Images::name(self, picture)
    }
}

/// What the summary's pictures ask of them.
impl Drawn for Images {
    fn name(&self, picture: i64) -> Result<Option<String>> {
        Images::name(self, picture)
    }

    fn keep(&self, roots: &IndexSet<i64>) {
        Images::keep(self, roots);
    }

    fn words(&self, picture: i64) -> Result<Option<String>> {
        Images::words(self, picture)
    }

    fn cut_from(&self, picture: i64) -> Result<Option<(i64, i64)>> {
        Images::cut_from(self, picture)
    }
}
