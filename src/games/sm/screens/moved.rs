//! Whether a cursor on Sun's screens has moved since the last tick, read every tick so that a move
//! polls the screen at once (ADR-0043), as gen 6's rows are (`gen6.screens.rows`).
//!
//! The screen is polled every 0.2 s, and a move was heard up to that much after the game drew it.
//! What each screen keeps of its cursor is read every tick instead, a few bytes, and a change polls
//! the screen now and each tick after until the cursor reader has an item to say, at most `CHASE`
//! ticks (`SunProfile.poll_menus`):
//!
//! ```text
//!     a cursor pane      +0x54 f32 across, +0x64 f32 down: where the game has put it, the move
//!                        itself (`app::tool::MenuCursor::Put`), held still between moves through
//!                        us_party, its scale aside (`place`); nearly every Sun menu's cursor is
//!                        one, the X menu's, the party's, the Bag's, the options', the Pokédex's, the
//!                        summary's, Box Search's and Yes and No (`cursors.pane`); and an app
//!                        menu's cursor window, as Ultra Sun's look choice draws (`cursors.menu`)
//!     the Bag's frame    its item and pocket (`bag.BagSource`): the list slides under a cursor
//!                        standing still as a pocket turns
//!     a `PaneList`       its row and, standing on a whole row, the rows scrolled (`lists`): the
//!                        Pokédex's and Box Search's lists scroll under their cursors
//!     a Mart's list      its frame's row and the rows scrolled (`shop`): the list scrolls under its
//!                        cursor
//!     the action menu    its own choice, Ultra Sun's cursor hidden (`anchors.SunAnchors.action`)
//!     a battle's item    the item confirmation's item, its place in the pocket
//!     confirmation       (`anchors.SunAnchors.confirmed`)
//! ```
//!
//! Each is found at the screen poll, by the chains or the cursor reader, and only read here.
//!
//! Bound by:
//! - ADR-0043: a screen's cursor word is read every tick, and a change polls the screen at once and
//!   each tick after until the cursor's word is said.

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::core::binary::f32;
use crate::core::memory::Memory;
use crate::games::sm::lyt;
use crate::py::Result;

/// Ticks a move is chased, the screen polled at each until the cursor's item is said: a screen
/// poll's worth, as gen 6's (`gen6.screens.rows.CHASE`).
pub const CHASE: i64 = 12;

/// One cursor's word, of whichever kind: Python's `object`, compared with `!=`.
#[derive(Debug, Clone, PartialEq)]
pub enum Word {
    /// Bytes read as they are: the Bag frame's item and pocket, the action menu's choice.
    Bytes(Vec<u8>),
    /// A cursor pane's place, across and down (`place`).
    Place(f64, f64),
    /// A `PaneList`'s row and, standing on a whole row, the rows scrolled (`lists`).
    Row(i64, Option<f64>),
    /// A Mart's frame's row on screen and the rows scrolled past (`shop`).
    Mart(i64, i64),
    /// The key a name entry's cursor is in (`chosen`).
    Key(i64),
}

/// What one kind of cursor keeps, read this tick: each cursor's word, by the cursor.
pub type Words = IndexMap<i64, Word>;

/// Reads one kind of cursor's words.
pub type ReadWords = Box<dyn Fn() -> Result<Words>>;

/// Where a cursor pane is, across and down, one read. Not its scale, which lies between them:
/// a cursor pane popping up after the save grew through a dozen ticks in one place, each taken
/// for a move (us_party's end).
pub fn place(memory: &dyn Memory, pane: i64) -> Result<(f64, f64)> {
    let data = memory.read(pane + lyt::SHAPE.x, lyt::SHAPE.y + 4 - lyt::SHAPE.x)?;
    Ok((f32(&data, 0)?, f32(&data, lyt::SHAPE.y - lyt::SHAPE.x)?))
}

/// Every tick: whether a cursor that was there the tick before has moved.
pub struct Moved {
    words: Vec<ReadWords>,
    last: Vec<Words>,
    /// The cursors the last move was read on, while each is still on screen. A set only tested.
    chased: HashSet<(usize, i64)>,
}

impl Moved {
    /// `words` reads each kind of cursor's words, those found at the last screen poll.
    pub fn new(words: Vec<ReadWords>) -> Self {
        let last = words.iter().map(|_| Words::new()).collect();
        Moved {
            words,
            last,
            chased: HashSet::new(),
        }
    }

    /// Whether any cursor read the tick before reads otherwise now. One that comes or goes is
    /// no move: a screen opening or closing is the screen poll's to find.
    pub fn moved(&mut self) -> Result<bool> {
        let mut now: Vec<Words> = Vec::new();
        for read in &self.words {
            now.push(read()?);
        }
        let last = std::mem::replace(&mut self.last, now);
        let now = &self.last;
        let moved: HashSet<(usize, i64)> = last
            .iter()
            .zip(now)
            .enumerate()
            .flat_map(|(kind, (before, words))| {
                words
                    .iter()
                    .filter(|(cursor, word)| before.get(*cursor).is_some_and(|was| was != *word))
                    .map(move |(&cursor, _)| (kind, cursor))
            })
            .collect();
        let any = !moved.is_empty();
        self.chased = if any {
            moved
        } else {
            self.chased
                .iter()
                .copied()
                .filter(|&(kind, cursor)| now[kind].contains_key(&cursor))
                .collect()
        };
        Ok(any)
    }

    /// Whether a cursor the last move was read on is still on screen: one whose screen has
    /// closed, the X menu's as the save's question came, moved as its pane was freed, and was
    /// chased for 12 polls of nothing (us_options).
    pub fn chasing(&self) -> bool {
        !self.chased.is_empty()
    }
}
