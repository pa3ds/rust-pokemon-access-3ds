//! The marks the X menu draws on its icons and on its pages, each a picture with no word.
//!
//! An icon draws "+NEW" from when the story gives it until it is first opened, and "!" where
//! something is waiting there: at the Festival Plaza a guest's request, and at Poké Pelago, once six
//! Pokémon are in the Boxes, the first visit. The mark of a page over the icons draws "+" while an
//! icon of that page is new, or "!" while the Plaza's has its own, which is all that shows of the
//! page not in front (both decompiles, `App::FieldMenu::MenuDraw`; Ultra Sun live,
//! us_sophocles's_trial's save):
//!
//! ```text
//! App::FieldMenu::MenuDraw    +0x98 -> the save's Savedata::FieldMenu
//! Savedata::FieldMenu         where `VersionLayout.menu_save` says: u8 a place, its icon, six a
//!                             page; and u32, a bit up in Sun, bit 0 the page in front, bits 3 to
//!                             14 the icons never opened and 15 to 26 those given
//! its layout                  `CustomButton_05`, an icon by its number, over `InfoMark`, its "!"
//! ```
//!
//! What is new is read off the save, as the pictures of it blink; the "!" is only its picture's to
//! say.
//!
//! Bound by:
//! - ADR-0035: every read is to the byte, of the view the anchors follow.
//! - ADR-0036: what is drawn and never named is said in a word of pa3ds's own, out of a data file.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::words::own;
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::py::{self, Result};

pub const VIEW: &str = "App::FieldMenu::MenuDraw";
pub const SAVED: i64 = 0x98;
// The first icon's bit of each run in the save's word, whose lowest is the page in front.
pub const UNOPENED: i64 = 3;
pub const GIVEN: i64 = 15;
pub const ICONS: i64 = 12;
pub const A_PAGE: usize = 6;
/// The Festival Plaza's icon, the one whose "!" its page's mark draws too.
pub const PLAZA: i64 = 5;
pub const ICON: &str = "CustomButton_";
pub const ICON_DEPTH: i64 = 5;
// An icon's panes: its name, beside the count of players online, and its "!".
pub const NAME: &str = "TextBox_00";
pub const WAITING: &str = "InfoMark";

/// Each marked icon's word, each page's, and the page in front.
type Marks = (HashMap<i64, String>, [Option<String>; 2], usize);

/// What the X menu's marks say: an icon's with its name, and the other page's once.
pub struct MenuMarks {
    memory: Arc<dyn Memory>,
    layouts: Rc<Layouts>,
    view: Rc<dyn Fn() -> i64>,
    save: (i64, i64, i64),
    gap: String,
    /// Whether an icon's name was on screen at the last poll.
    open: Cell<bool>,
    /// The layout the icons were last on screen in.
    root: Cell<i64>,
    /// Each page's mark as it was last said, or as it was with the page in front.
    said: RefCell<[Option<String>; 2]>,
}

impl MenuMarks {
    /// `view` is the `MenuDraw` there is, or 0 (`SunAnchors.icons_view`); `save` where its save
    /// keeps the icons' places and its word, and how far up the word's bits are
    /// (`VersionLayout.menu_save`); `gap` what stands between an icon's name and its mark
    /// (`[pa3ds.ui] pauses`).
    pub fn new(
        memory: Arc<dyn Memory>,
        layouts: Rc<Layouts>,
        view: Rc<dyn Fn() -> i64>,
        save: (i64, i64, i64),
        gap: &str,
    ) -> Self {
        MenuMarks {
            memory,
            layouts,
            view,
            save,
            gap: gap.to_string(),
            open: Cell::new(false),
            root: Cell::new(0),
            said: RefCell::default(),
        }
    }

    /// The word for an icon's mark, or None for none.
    pub fn icon(&self, icon: i64) -> Result<Option<String>> {
        Ok(self.marks()?.0.remove(&icon))
    }

    /// The word for the mark of the page not in front, or None for none.
    pub fn other_page(&self) -> Result<Option<String>> {
        let (_icons, pages, front) = self.marks()?;
        Ok(pages[1 - front].clone())
    }

    /// The words on screen, each icon's name with its mark.
    pub fn reworded(&self, found: IndexMap<i64, ScreenText>) -> Result<IndexMap<i64, ScreenText>> {
        self.open.set(false);
        if (self.view)() == 0 {
            return Ok(found);
        }
        let mut icons: IndexMap<i64, i64> = IndexMap::new();
        for &r#box in found.keys() {
            if self.layouts.pane_name(r#box)? == NAME
                && let Some(icon) = self.icon_of(r#box)?
            {
                icons.insert(r#box, icon);
            }
        }
        let Some((first, _)) = icons.first() else {
            return Ok(found);
        };
        self.open.set(true);
        self.root.set(found[first].root);
        let (marks, _pages, _front) = self.marks()?;
        let mut out = found;
        for (r#box, piece) in &mut out {
            if let Some(mark) = icons.get(r#box).and_then(|icon| marks.get(icon)) {
                piece.text = format!("{}{}{mark}", piece.text, self.gap);
            }
        }
        Ok(out)
    }

    /// The other page's mark, said when it first shows and not each time the menu opens: an
    /// icon the player never opens stays new for good.
    pub fn poll(&self) -> Result<Option<String>> {
        if !self.open.get() {
            return Ok(None);
        }
        let (_icons, pages, front) = self.marks()?;
        let mut said = self.said.borrow_mut();
        said[front] = pages[front].clone();
        let mark = pages[1 - front].clone();
        let before = std::mem::replace(&mut said[1 - front], mark.clone());
        Ok(mark
            .filter(|mark| !mark.is_empty() && Some(mark) != before.as_ref())
            .map(|mark| own("x-menu-other-page", &[("mark", &mark)])))
    }

    fn marks(&self) -> Result<Marks> {
        let view = (self.view)();
        let save = if view != 0 {
            u32(&self.memory.read(view + SAVED, 4)?, 0)?
        } else {
            0
        };
        if save == 0 {
            return Ok((HashMap::new(), [None, None], 0));
        }
        let (at, word, up) = self.save;
        let flags = u32(&self.memory.read(save + word, 4)?, 0)? >> up;
        let places = self.memory.read(save + at, ICONS)?;
        let new: HashSet<i64> = (0..ICONS)
            .filter(|icon| (flags >> (UNOPENED + icon)) & (flags >> (GIVEN + icon)) & 1 != 0)
            .collect();
        let waiting = self.waiting()?;
        let mut icons: HashMap<i64, String> = new
            .iter()
            .map(|&icon| (icon, own("x-menu-new", &[])))
            .collect();
        for &icon in &waiting {
            let word = if icon == PLAZA {
                "x-menu-requests"
            } else {
                "x-menu-waiting"
            };
            icons.insert(icon, own(word, &[]));
        }
        let of_page = |page: &[u8]| -> Option<String> {
            // As the game draws it: the Plaza's "!" before anything new, and no other icon's.
            if waiting.contains(&PLAZA) && page.contains(&(PLAZA as u8)) {
                return Some(icons[&PLAZA].clone());
            }
            let icon = page.iter().map(|&icon| i64::from(icon));
            let marked = icon.into_iter().find(|icon| new.contains(icon));
            marked.map(|icon| icons[&icon].clone())
        };
        let pages = [of_page(&places[..A_PAGE]), of_page(&places[A_PAGE..])];
        Ok((icons, pages, (flags & 1) as usize))
    }

    /// The icons whose "!" is drawn.
    fn waiting(&self) -> Result<HashSet<i64>> {
        let mut out = HashSet::new();
        for (pane, name) in self.layouts.named(self.root.get()) {
            if name == WAITING
                && let Some(icon) = self.icon_of(pane)?
                && let Some(placed) = self.layouts.placement(pane)?
                && placed.visible
            {
                out.insert(icon);
            }
        }
        Ok(out)
    }

    /// The icon a pane is part of, by its number, or None.
    fn icon_of(&self, pane: i64) -> Result<Option<i64>> {
        for above in self.layouts.parents(pane, ICON_DEPTH) {
            let name = self.layouts.pane_name(above?)?;
            if let Some(number) = name.strip_prefix(ICON).filter(|number| py::isdigit(number)) {
                return Ok(Some(py::int_base10(number)?));
            }
        }
        Ok(None)
    }
}
