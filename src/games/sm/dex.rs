//! The Pokédex's list in Sun and the Ultra games: the row its cursor is on and how far the list has
//! scrolled, from the list's own `app::tool::PaneList`, which most of Sun's lists are (each
//! decompile):
//!
//! ```text
//! the Pokédex's process  +0x30 +0x64 -> its frame manager, +0x10 its top record, +0x10 the cell
//! app::zukan::ZukanFrameAlolaTopCell  +0x74 -> app::zukan::ZukanViewAlolaTop (Sun +0x70)
//! ZukanViewAlolaTop    +0x114 -> app::tool::PaneListView (Sun +0x110)
//! PaneListView         +0x88  -> app::tool::PaneList
//! PaneList             +0x18 u32 the cursor's row on screen, +0x6c f32 the rows scrolled
//!                            (`GetCursorData`); the entry is their sum (`GetItemPos`)
//! ```
//!
//! Bound by:
//! - ADR-0035: every read is to the byte.
//! - ADR-0043: a screen's cursor is read from its own objects.

use std::rc::Rc;

use indexmap::IndexSet;

use crate::core::binary::{f32, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::py::Result;

pub const PROCESS: &str = "N3app5zukan9ZukanProcE";
pub const LIST_VIEW: &str = "N3app4tool12PaneListViewE";
/// The Pokédex's process to the cell on top of its frame manager, as the name entry is reached.
pub const CELL_CHAIN: [i64; 4] = [0x30, 0x64, 0x10, 0x10];
pub const VIEW_LIST: i64 = 0x88;
pub const LIST_ROW: i64 = 0x18;
pub const LIST_SCROLL: i64 = 0x6C;
/// List views kept, each checked by its class before it is read: the newest still one is read.
pub const KEPT: usize = 4;

/// Where the Pokédex's list is: its cursor's row on screen and the rows scrolled.
pub struct DexList {
    memory: Rc<dyn Memory>,
    names: Rc<ClassNames>,
    views: Vec<i64>,
}

impl DexList {
    pub fn new(memory: Rc<dyn Memory>, names: Rc<ClassNames>) -> Self {
        DexList {
            memory,
            names,
            views: Vec::new(),
        }
    }

    /// Take in the list's views the chains have led to, the newest first. A whole sweep, which
    /// looks for none, leaves them known: a sweep mid-list emptied them, and the chains, handing
    /// over only what changed, never gave them back (us_pokedex, 22 s).
    pub fn track(&mut self, views: impl IntoIterator<Item = i64>) {
        let kept: IndexSet<i64> = views.into_iter().chain(self.views.clone()).collect();
        self.views = kept.into_iter().take(KEPT).collect();
    }

    /// The cursor's row and the rows scrolled, while the list's view is known.
    pub fn place(&self) -> Result<Option<(i64, f64)>> {
        let mut view = None;
        for &v in &self.views {
            if self.names.of_object(v)?.as_deref() == Some(LIST_VIEW) {
                view = Some(v);
                break;
            }
        }
        let listed = match view {
            None => 0,
            Some(view) => u32(&self.memory.read(view + VIEW_LIST, 4)?, 0)?,
        };
        if listed == 0 {
            return Ok(None);
        }
        Ok(Some((
            u32(&self.memory.read(listed + LIST_ROW, 4)?, 0)?,
            f32(&self.memory.read(listed + LIST_SCROLL, 4)?, 0)?,
        )))
    }
}

/// `f"{place}"`: Python's repr of the tuple, or None.
pub fn place_repr(place: Option<(i64, f64)>) -> String {
    match place {
        None => "None".to_string(),
        Some((row, scrolled)) => format!("({row}, {})", crate::py::float_repr(scrolled)),
    }
}
