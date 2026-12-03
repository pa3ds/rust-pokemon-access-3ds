//! The Bag's cursor source in Sun and the Ultra games: the item under its cursor and its pocket,
//! from the Bag's own frame (spike 325, us_bag).
//!
//! pa3ds found the Bag's cursor by where its pane is drawn and said the row's words; the top screen's
//! pocket, count and description were the details, so a quick move said the item left's words with
//! the next one's name ("Paralyze Heal" moving onto Potion), and the pocket and the money came with
//! every item of a pocket just turned to ("Items MONEY $36,112, times 11 ..."). The Bag keeps what it
//! has chosen (spike 325's `objects` over us_bag, a quarter second a sample, both fields changing the
//! sample the cursor or the pocket did):
//!
//! ```text
//! app::bag::BagProc   +0x54 -> app::bag::BagFrame
//! app::bag::BagFrame  +0x64 u16 the item under the cursor, its number in the item names
//!                           (system text file 36, Sun's numbering): 17 Potion, 22 Paralyze
//!                           Heal, 4 Poké Ball, 933 the Z-Power Ring
//!                     +0x6c u32 the pocket: 1 Medicine, 2 Items, 3 TMs, 4 Berries, 5 Key Items,
//!                           6 Free Space
//! ```
//!
//! Sun's are the same fields, measured over sun_bag (2026-12-01), but for the pocket's number, one
//! less: 0 Medicine to 5 Free Space (`sm.VersionLayout.bag_medicine`). Read as Ultra Sun's, Sun's
//! Items was named Medicine and Medicine not at all, and "Items MONEY $35,366" came with every item.
//!
//! The pockets' names are system text file 2, Medicine, Items, Z-Crystals, TMs, Berries, Key Items,
//! Free Space (and the Ultra games' Rotom Powers), in another order than the frame numbers them; a
//! pocket not seen is not named (`POCKET_LINES`).
//!
//! Bound by:
//! - ADR-0043: a screen's cursor is read from its own objects, its details said once the screen
//!   names its item.

use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::sm::heaps::readable;
use crate::games::sm::moved::{Word, Words};
use crate::games::sm::text::SunText;
use crate::py::Result;

pub const PROCESS: &str = "N3app3bag7BagProcE";
pub const FRAME: &str = "N3app3bag8BagFrameE";
/// System text file 2, the pockets' names (Sun's numbering).
pub const POCKET_NAMES: i64 = 2;
/// The pane a TM's type icon (`summary.ICON`) hangs from on the Bag's top screen (us_party).
pub const TM_TYPE: &str = "Parts_WazaType";
/// The pane a TM's category icon (`summary.CATEGORY_ICON`) hangs from there.
pub const TM_CATEGORY: &str = "Parts_WazaBunrui";
/// The frame's pocket, counted from Medicine's, -> its name's line in `POCKET_NAMES`, each seen
/// in us_bag and sun_bag.
pub const POCKET_LINES: [(i64, i64); 6] = [(0, 0), (1, 1), (2, 3), (3, 4), (4, 5), (5, 6)];

/// `POCKET_LINES.get(pocket)`.
fn pocket_line(pocket: i64) -> Option<i64> {
    POCKET_LINES
        .iter()
        .find(|&&(frame, _)| frame == pocket)
        .map(|&(_, line)| line)
}

/// The name of the item the Bag's frame says its list's cursor is on, and of its pocket as it
/// changes, while the Bag runs.
pub struct BagSource {
    memory: Rc<dyn Memory>,
    names: Rc<ClassNames>,
    text: Option<Rc<SunText>>,
    items: i64,
    process: Rc<dyn Fn() -> Option<i64>>,
    frame: Option<(i64, i64, i64)>,
    medicine: i64,
    /// The list's cursor: the one whose words named the item the frame had chosen. Sun's
    /// cursors mark no menu rows (`CursorPoll.rows`), as gen 6's Bag finds its list's by.
    cursor: Option<i64>,
    /// The cursors' items last said: opened from the party, the Bag's list said its first
    /// item the poll before its process was named and then stood still, and its pocket was
    /// unsaid, its name said with the details, until the cursor moved (us_party).
    seen: Vec<CursorItem>,
    /// Python's `_pocket`, the frame's number, beside the public `pocket`, its name.
    pocket_number: Option<i64>,
    /// The name of the pocket open, while the frame names it: the Bag's title.
    pub pocket: Option<String>,
    /// The frame, as the last poll found it.
    at: Option<i64>,
}

impl BagSource {
    /// `process` is the running process; `frame` the version's (process -> frame, item,
    /// pocket) offsets, None where they are not measured, and `medicine` its number for the
    /// first pocket; `items` the item names' file.
    pub fn new(
        memory: Rc<dyn Memory>,
        names: Rc<ClassNames>,
        text: Option<Rc<SunText>>,
        items: i64,
        process: Rc<dyn Fn() -> Option<i64>>,
        frame: Option<(i64, i64, i64)>,
        medicine: i64,
    ) -> Self {
        BagSource {
            memory,
            names,
            text,
            items,
            process,
            frame,
            medicine,
            cursor: None,
            seen: Vec::new(),
            pocket_number: None,
            pocket: None,
            at: None,
        }
    }

    /// Every tick: the item and pocket the frame the last poll found has chosen
    /// (`moved.Moved`).
    pub fn words(&self) -> Result<Words> {
        let (Some(at), Some((_at, item_at, pocket_at))) = (self.at, self.frame) else {
            return Ok(Words::new());
        };
        Ok(Words::from([(
            at,
            Word::Bytes(self.memory.read(at + item_at, pocket_at + 4 - item_at)?),
        )]))
    }

    /// The list's cursor -> the name of the item the Bag has chosen, and the pocket's name
    /// where it has changed, from the poll the list's cursor is first known; nothing while the
    /// Bag is not up or a pocket is empty.
    pub fn poll(
        &mut self,
        cursors: &CursorPoll,
    ) -> Result<(IndexMap<i64, String>, Option<String>)> {
        if !cursors.items.is_empty() {
            self.seen = cursors.items.clone();
        }
        let frame = self.frame_at()?;
        self.at = frame;
        let (Some(frame), Some(text), Some((_at, item_at, pocket_at))) =
            (frame, self.text.clone(), self.frame)
        else {
            self.cursor = None;
            self.pocket_number = None;
            self.pocket = None;
            return Ok((IndexMap::new(), None));
        };
        let data = self.memory.read(frame + item_at, pocket_at + 4 - item_at)?;
        let (number, pocket) = (u16(&data, 0)?, u32(&data, pocket_at - item_at)?);
        let name = if number != 0 {
            text.line(self.items, number)
        } else {
            None
        };
        for item in &self.seen {
            if let Some(name) = &name
                && item
                    .pieces
                    .iter()
                    .any(|piece| piece.text.contains(name.as_str()))
            {
                self.cursor = Some(item.cursor);
            }
        }
        let Some(cursor) = self.cursor else {
            return Ok((IndexMap::new(), None));
        };
        let mut title = None;
        if Some(pocket) != self.pocket_number {
            self.pocket_number = Some(pocket);
            let line = pocket_line(pocket - self.medicine);
            self.pocket = line.and_then(|line| text.line(POCKET_NAMES, line));
            title = self.pocket.clone();
        }
        let chosen = match name {
            None => IndexMap::new(),
            Some(name) => IndexMap::from([(cursor, name)]),
        };
        Ok((chosen, title))
    }

    fn frame_at(&self) -> Result<Option<i64>> {
        let process = (self.process)();
        let (Some(frame), Some(process)) = (self.frame, process) else {
            return Ok(None);
        };
        if self.names.of_object(process)?.as_deref() != Some(PROCESS) {
            return Ok(None);
        }
        let at = process + frame.0;
        let frame = if readable(at, 4) {
            u32(&self.memory.read(at, 4)?, 0)?
        } else {
            0
        };
        Ok(
            if frame != 0 && self.names.of_object(frame)?.as_deref() == Some(FRAME) {
                Some(frame)
            } else {
                None
            },
        )
    }
}
