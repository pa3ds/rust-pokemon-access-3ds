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
//! Free Space (and the Ultra games' Rotom Powers), in another order than the frame numbers them
//! (`POCKET_LINES`).
//!
//! **A battle's Bag** is the same frame, which the battle builds in its own Bag mode, no `BagProc`
//! running: the battle loads the Bag's module and its draw is among the UI views (us_battle_bag,
//! spike 325's view list, a quarter second a sample, 2026-12-01):
//!
//! ```text
//!     app::bag::BagDraw   +0xb8 (from the view list's pointer, 4 bytes into the draw)
//!                               -> 0x18 into its app::bag::BagFrame
//!     app::bag::BagFrame  +0x28 -> its setup, whose first byte is 2 in a battle (the decompile's
//!                               pocket tables, Bag module +0xd058)
//!                         +0x6c u32 the battle's pocket: Ultra Sun's 1 HP/PP Restore, 2 Status
//!                               Restore, 3 Poké Balls, 4 Battle Items, each as the pocket turned;
//!                               Sun's one less, its battle pockets one fewer
//!                               (`item::GetBattlePocketID`; Kukui's tutorial), as its field ones
//!                         +0x64 0 all through: the item is the row's words alone
//!                         +0xd4 u32 a pocket, its count of items: 1, 2, 2 and 0, as shown
//! ```
//!
//! Its pockets are pictures, named in the battle's own text, system text file 12, lines 53 to 56
//! (`BATTLE_POCKET_LINES`), the same in both games.
//!
//! The frame's choice is read as the poll comes to it, after the list's words: a poll's reads are
//! fetched together as it begins, in no order, and one fetch read the pocket a frame before the
//! game wrote it and the row after, "Poké Ball" said before its pocket, "Poké Balls" (us_battle_bag
//! at 136.42 s, and again at 146.87 s; sun_kukui_catching_tutorial). The game writes the pocket and
//! the rows in one frame: sampled every 0.2 ms over us_battle_bag's turns, nothing in the frame or
//! its draw changes before the pocket does (2026-12-02).
//!
//! Bound by:
//! - ADR-0043: a screen's cursor is read from its own objects, its details said once the screen
//!   names its item.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::pokemon;
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::by_rows;
use crate::games::sm::SPECIES_MAX;
use crate::games::sm::heaps::readable;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::moved::{Word, Words};
use crate::py::{self, Error, Result};

pub const PROCESS: &str = "N3app3bag7BagProcE";
pub const FRAME: &str = "N3app3bag8BagFrameE";
/// System text file 2, the pockets' names (Sun's numbering).
pub const POCKET_NAMES: i64 = 2;
/// The pane a TM's type icon (`summary.ICON`) hangs from on the Bag's top screen (us_party).
pub const TM_TYPE: &str = "Parts_WazaType";
/// The pane a TM's category icon (`summary.CATEGORY_ICON`) hangs from there.
pub const TM_CATEGORY: &str = "Parts_WazaBunrui";
/// The frame's pocket, counted from Medicine's, -> its name's line in `POCKET_NAMES`, each seen
/// in us_bag and sun_bag, and Z-Crystals' in sun_volcano_park_pathfinding: unnamed, its word was
/// read as an item's details, and the money beside it with every item after it. The Ultra games'
/// Rotom Powers is their pocket 0, unseen: the frame turns from it to Medicine's where the player
/// has had no Roto power (the decompile, Bag +0xd2c4).
pub const POCKET_LINES: [(i64, i64); 8] = [
    (-1, 7),
    (0, 0),
    (1, 1),
    (2, 3),
    (3, 4),
    (4, 5),
    (5, 6),
    (6, 2),
];
pub const VIEW: &str = "N3app3bag7BagDrawE";
/// Where the Bag's view keeps its frame, a pointer `FRAME_LISTENER` bytes into it.
pub const VIEW_FRAME: i64 = 0xB8;
pub const FRAME_LISTENER: i64 = 0x18;
/// The frame's `app::bag::BagDraw`, and the draw's byte set from Y's pick-up to the drop, which
/// its list's own cursor stays on as the list shifts round it (both decompiles, Bag +0x42c8 in Sun;
/// sun_bag, 1 through each of its three carries, the carried item's number beside it).
pub const DRAW: i64 = 0x70;
pub const CARRYING: i64 = 0xD4;
/// Each pocket's count of items, a word a pocket by the frame's number (the decompile's pocket
/// tables; 1, 2, 2 and 0 over us_battle_bag's pockets, as shown).
pub const COUNTS: i64 = 0xD4;
pub const SETUP: i64 = 0x28;
/// The first byte of the frame's setup in a battle's Bag.
pub const BATTLE_MODE: u8 = 2;
/// System text file 12, the battle's own words.
pub const BATTLE_POCKET_NAMES: i64 = 12;
/// A battle's pocket, counted from HP/PP Restore's, -> its name's line in `BATTLE_POCKET_NAMES`,
/// each seen in us_battle_bag.
pub const BATTLE_POCKET_LINES: [(i64, i64); 4] = [(0, 53), (1, 54), (2, 55), (3, 56)];
/// The frame's `app::bag::BagPokemon`, the party's plates beside the list (`plate`).
pub const PLATES: i64 = 0x7C;
pub const PLATES_CLASS: &str = "N3app3bag10BagPokemonE";
/// The plates' party, an `App::PokeList::IntermediateData`; the plate under their cursor, a
/// u16, 6 for none; and a byte, 1 while the keys choose a plate (both decompiles: Bag +0xc0e4 moves
/// the cursor, +0xde4 takes the keys only so).
pub const PLATE_PARTY: i64 = 0x8C;
pub const PLATE: i64 = 0x1C6;
pub const CHOOSING: i64 = 0x1CA;
pub const KEYS: u8 = 1;
pub const PARTY_SIZE: i64 = 6;
/// The IntermediateData: a `pml::PokeParty` at +0x00, or another at +0x04, or in a battle its
/// party at +0x08 and six PokemonParams from +0x0c (`GetPokeConst`); a PokeParty's first words are
/// its six PokemonParams.
pub const PARTY_DATA: i64 = 0x24;
pub const BATTLE_PARTY: i64 = 0x08;
pub const BATTLE_MEMBERS: i64 = 0x0C;
/// A plate's pane, `PartsPoke_00` to `PartsPoke_05` by its number: the one chosen shows its
/// Pokémon's name, level and HP, the others their level (us_bag).
pub const PLATE_PANE: &str = "PartsPoke_";
/// Polls a row naming another item than its frame has chosen waits for the frame (`BagRows`).
pub const BEHIND: i64 = 3;
/// The pane over what a shop pays for an item, shown while the Bag is open to sell, and the
/// price's own under it.
pub const PRICES: &str = "All_Price";
pub const PRICE: &str = "TextBox_03";

/// `lines.get(pocket)`.
fn pocket_line(lines: &[(i64, i64)], pocket: i64) -> Option<i64> {
    lines
        .iter()
        .find(|&&(frame, _)| frame == pocket)
        .map(|&(_, line)| line)
}

/// The name of the item the Bag's frame says its list's cursor is on, and of its pocket as it
/// changes, while the Bag runs.
pub struct BagSource {
    memory: Arc<dyn Memory>,
    now: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    text: Option<Rc<SunText>>,
    items: i64,
    process: Rc<dyn Fn() -> Option<i64>>,
    view: Rc<dyn Fn() -> i64>,
    frame: (i64, i64, i64),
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
    /// Whether the last poll found the frame by the Bag's view, no Bag process running.
    viewed: bool,
    /// The party's plates, while the last poll found the keys choosing one (`plate`).
    plates: Option<i64>,
    /// The layouts of the Bag's list, its cursor's, while the Bag is up: its rows are the
    /// cursor's to say. Its next row coming into view as a pocket turned was said as words come
    /// on screen, "Status Restore, Paralyze Heal, Antidote" (us_battle_bag), "Paralyze Heal
    /// Lumiose Galette" (sun_bag). A set only tested.
    pub lists: HashSet<i64>,
    /// The layouts of a battle's Bag's list while its pocket is empty, which then shows its
    /// empty word with no cursor over it. A set only tested and subtracted from.
    pub empty: HashSet<i64>,
    /// Whether the Bag the last poll found is a battle's, which names no item.
    pub battle: bool,
}

impl BagSource {
    /// `process` is the running process and `view` the Bag's view the chains last found, or
    /// 0; `frame` the version's (process -> frame, item, pocket) offsets, and `medicine` its
    /// number for the first pocket; `items` the item names'
    /// file. `now` reads the frame's choice as asked, where `memory` may answer from reads
    /// fetched as the poll began. Python's `view` defaults to `lambda: 0`, and `now` to None.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        text: Option<Rc<SunText>>,
        items: i64,
        process: Rc<dyn Fn() -> Option<i64>>,
        frame: (i64, i64, i64),
        medicine: i64,
        view: Rc<dyn Fn() -> i64>,
        now: Option<Arc<dyn Memory>>,
    ) -> Self {
        BagSource {
            now: now.unwrap_or_else(|| memory.clone()),
            memory,
            names,
            text,
            items,
            process,
            view,
            frame,
            medicine,
            cursor: None,
            seen: Vec::new(),
            pocket_number: None,
            pocket: None,
            at: None,
            viewed: false,
            plates: None,
            lists: HashSet::new(),
            empty: HashSet::new(),
            battle: false,
        }
    }

    /// Every tick: the item and pocket the frame the last poll found has chosen, and the
    /// party plate where one is being chosen (`moved.Moved`).
    pub fn words(&self) -> Result<Words> {
        let Some(at) = self.at else {
            return Ok(Words::new());
        };
        let (_at, item_at, pocket_at) = self.frame;
        let mut words = Words::from([(
            at,
            Word::Bytes(self.memory.read(at + item_at, pocket_at + 4 - item_at)?),
        )]);
        if let Some(plates) = self.plates {
            let read = self.memory.read(plates + PLATE, CHOOSING + 1 - PLATE)?;
            words.insert(plates, Word::Bytes(read));
        }
        Ok(words)
    }

    /// Whether the Bag has an item picked up with Y, by its draw's own byte, of the frame the
    /// last poll found (`common.bag_sort`).
    pub fn carrying(&self) -> Result<bool> {
        let draw = match self.at {
            Some(at) => u32(&self.memory.read(at + DRAW, 4)?, 0)?,
            None => 0,
        };
        Ok(readable(draw + CARRYING, 1) && self.memory.read(draw + CARRYING, 1)? == [1])
    }

    /// The list's cursor -> the name of the item the Bag has chosen, and the pocket's name
    /// where it has changed, from the poll the list's cursor is first known, or in a battle's
    /// Bag, which names no item, from the poll it is found; nothing while the Bag is not up or
    /// a pocket is empty.
    pub fn poll(
        &mut self,
        cursors: &CursorPoll,
    ) -> Result<(IndexMap<i64, String>, Option<String>)> {
        if !cursors.items.is_empty() {
            self.seen = cursors.items.clone();
        }
        self.lists = HashSet::new();
        self.empty = HashSet::new();
        self.battle = false;
        let frame = self.frame_at()?;
        self.at = frame;
        let (Some(frame), Some(text)) = (frame, self.text.clone()) else {
            self.cursor = None;
            self.pocket_number = None;
            self.pocket = None;
            return Ok((IndexMap::new(), None));
        };
        let (_at, item_at, pocket_at) = self.frame;
        let data = self.now.read(frame + item_at, pocket_at + 4 - item_at)?;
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
        let battle = self.battle(frame)?;
        self.battle = battle;
        if self.cursor.is_none() && !battle {
            return Ok((IndexMap::new(), None));
        }
        // ponytail: the list's layout is its cursor's last; a battle's Bag, naming no item to
        // tell its cursor by, takes every cursor's, and one opened on an empty pocket has had
        // none, and says only the pocket's name.
        self.lists = self
            .seen
            .iter()
            .filter(|item| self.cursor.is_none_or(|cursor| cursor == item.cursor))
            .flat_map(|item| item.pieces.iter().map(|piece| piece.root))
            .collect();
        let counted = frame + COUNTS + 4 * pocket;
        if battle && readable(counted, 4) && u32(&self.memory.read(counted, 4)?, 0)? == 0 {
            self.empty = self.lists.clone();
        }
        let mut title = None;
        if Some(pocket) != self.pocket_number {
            self.pocket_number = Some(pocket);
            let (file, lines): (i64, &[(i64, i64)]) = if battle {
                (BATTLE_POCKET_NAMES, &BATTLE_POCKET_LINES)
            } else {
                (POCKET_NAMES, &POCKET_LINES)
            };
            let line = pocket_line(lines, pocket - self.medicine);
            self.pocket = line.and_then(|line| text.line(file, line));
            title = self.pocket.clone();
        }
        let chosen = match (name, self.cursor) {
            (Some(name), Some(cursor)) => IndexMap::from([(cursor, name)]),
            _ => IndexMap::new(),
        };
        Ok((chosen, title))
    }

    /// The party plate the cursor is on while the Bag asks which Pokémon an item is for, by
    /// the frame the last poll found: the plates' object, the plate's number and its Pokémon's
    /// PokemonParam; None otherwise. Its words were never said, the list's layout's rows the
    /// list cursor's: "Which Pokémon do you want to give this item to?", and then nothing
    /// (us_bag, filed again with six Pokémon).
    pub fn plate(&mut self) -> Result<Option<(i64, i64, i64)>> {
        self.plates = None;
        let plates = match self.at {
            Some(at) => u32(&self.memory.read(at + PLATES, 4)?, 0)?,
            None => 0,
        };
        if !readable(plates, CHOOSING + 1)
            || self.names.of_object(plates)?.as_deref() != Some(PLATES_CLASS)
        {
            return Ok(None);
        }
        let head = self.memory.read(plates, CHOOSING + 1)?;
        let (number, data) = (u16(&head, PLATE)?, u32(&head, PLATE_PARTY)?);
        if head[CHOOSING as usize] != KEYS || number >= PARTY_SIZE || !readable(data, PARTY_DATA) {
            return Ok(None);
        }
        self.plates = Some(plates);
        let held = self.memory.read(data, PARTY_DATA)?;
        let party = match u32(&held, 0)? {
            0 => u32(&held, 4)?,
            first => first,
        };
        let param = if party != 0 {
            if readable(party, 4 * PARTY_SIZE) {
                u32(&self.memory.read(party + 4 * number, 4)?, 0)?
            } else {
                0
            }
        } else if u32(&held, BATTLE_PARTY)? != 0 {
            u32(&held, BATTLE_MEMBERS + 4 * number)?
        } else {
            0
        };
        Ok(if param != 0 {
            Some((plates, number, param))
        } else {
            None
        })
    }

    /// The Bag's frame: its process's, or where no Bag process runs, as in a battle, its
    /// view's (`viewed`).
    fn frame_at(&mut self) -> Result<Option<i64>> {
        self.viewed = false;
        let layout = self.frame;
        let process = (self.process)();
        let frame = match process {
            Some(process) if self.names.of_object(process)?.as_deref() == Some(PROCESS) => {
                let at = process + layout.0;
                if readable(at, 4) {
                    u32(&self.memory.read(at, 4)?, 0)?
                } else {
                    0
                }
            }
            _ => {
                let view = (self.view)();
                if view != 0 && self.names.of_object(view)?.as_deref() == Some(VIEW) {
                    let frame = u32(&self.memory.read(view + VIEW_FRAME, 4)?, 0)? - FRAME_LISTENER;
                    self.viewed = true;
                    frame
                } else {
                    return Ok(None);
                }
            }
        };
        Ok(
            if frame > 0 && self.names.of_object(frame)?.as_deref() == Some(FRAME) {
                Some(frame)
            } else {
                None
            },
        )
    }

    /// Whether the frame, found by its view, is a battle's Bag, by its setup's mode. A frame
    /// its process holds is the field's, and is not asked.
    fn battle(&self, frame: i64) -> Result<bool> {
        if !self.viewed {
            return Ok(false);
        }
        let setup = u32(&self.memory.read(frame + SETUP, 4)?, 0)?;
        Ok(readable(setup, 1) && self.memory.read(setup, 1)? == [BATTLE_MODE])
    }
}

/// The Bag list's cursor's items, as its frame names them (`items`).
#[derive(Default)]
pub struct BagRows {
    /// The words of the Bag list's cursor's item last, by cursor, and whether they were cut
    /// from more (`items`).
    words: IndexMap<i64, (Vec<String>, bool, String)>,
    /// The words a battle's Bag's row last said, by cursor: it names no item
    /// (`items`).
    rows: IndexMap<i64, Vec<String>>,
    /// A battle's Bag's row that read as its last words cut short, waiting a poll for
    /// others (`items`).
    torn: IndexMap<i64, CursorItem>,
    /// A row naming another item than the frame has chosen yet, by cursor, and the polls it
    /// has waited for the frame (`items`).
    ahead: IndexMap<i64, (CursorItem, i64)>,
}

impl BagRows {
    pub fn new() -> Self {
        BagRows::default()
    }

    /// The cursors whose item waits for the frame to choose it.
    pub fn held(&self) -> Vec<i64> {
        self.ahead.keys().copied().collect()
    }

    /// Whether the cursor's item last was the one of this name.
    pub fn said(&self, cursor: i64, name: &str) -> bool {
        self.words
            .get(&cursor)
            .map_or("", |(_, _, said)| said.as_str())
            == name
    }

    /// The Bag list's cursor's items as its frame names them. A pocket turning slides the
    /// list under the cursor, over the last pocket's item and the new one's at once for a poll,
    /// "Poké Ball, Work Up", "Oran Berry, Work Up" (us_party): an item is the words naming the
    /// item the frame has chosen, or, none naming it, the words not naming the one it had chosen
    /// before: a TM is chosen by its number, "TM01", and its row says its move, "Work Up". The
    /// words the cursor last had, either item cut so, are no move: the frame a poll behind the
    /// slide, or the slide ending on them. An item carried with Y is said again as it moves, its
    /// words the same (us_bag). A row caught as the game writes it, the chosen item's name cut
    /// short, "Poké B" (us_pokemart's Sell), or the last one's, "Paraly" for Paralyze Heal as
    /// the Free Space came to Potion (us_bag), waits a poll for its words. And words that change
    /// to name another item than the one the frame still has chosen wait `BEHIND` polls for it:
    /// the frame can choose a game frame after the list moves, and X Sp. Atk, the item left, was
    /// said again on Max Repel, which was not named (sun_volcano_park_pathfinding, 39.10 s).
    /// After that they are the frame's item: as an item carried with Y was dropped, the row
    /// under the cursor said "Potion" for most of a second, the frame on Awakening, the item
    /// dropped and the next key's step up from it (sun_bag, 103.33 s). So a drop says the item
    /// dropped, which gen 6's says nothing of (`common.bag_sort`): its row is said as no
    /// other's would be. An item waited for brings up its details as a move does, though its
    /// list came back on it (`CursorItem.details`).
    ///
    /// A battle's Bag names no item, and `rows` are its list's layouts. A row caught as the
    /// game writes it there is the words its cursor last had, cut to the new row's length:
    /// "Super Pot" as the pocket turned with the cursor on its fourth row, Super Potion, to a
    /// pocket whose fourth is Awakening, nine letters, and "Antidote" the poll after
    /// (sun_battle_and_z_moves). Such a row waits a poll, and is said then where no other
    /// words have come for its cursor: nothing tells it from a name that is all there.
    ///
    /// Python's `rows` defaults to none.
    pub fn items(
        &mut self,
        items: Vec<CursorItem>,
        chosen: &IndexMap<i64, String>,
        rows: &HashSet<i64>,
    ) -> Result<Vec<CursorItem>> {
        let waiting = std::mem::take(&mut self.torn);
        let ahead = std::mem::take(&mut self.ahead);
        let moved: HashSet<i64> = items.iter().map(|item| item.cursor).collect();
        let mut items = items;
        items.extend(
            ahead
                .iter()
                .filter(|(cursor, _)| !moved.contains(*cursor) && chosen.contains_key(*cursor))
                .map(|(_, (item, _polls))| item.clone()),
        );
        let mut out: Vec<CursorItem> = Vec::new();
        for (cursor, item) in &waiting {
            if !moved.contains(cursor) {
                self.rows.insert(
                    *cursor,
                    item.pieces.iter().map(|piece| piece.text.clone()).collect(),
                );
                out.push(item.clone());
            }
        }
        for item in items {
            let Some(name) = chosen.get(&item.cursor) else {
                self.words.shift_remove(&item.cursor);
                if item.pieces.iter().any(|piece| rows.contains(&piece.root)) {
                    let words: Vec<String> =
                        item.pieces.iter().map(|piece| piece.text.clone()).collect();
                    let torn = !waiting.contains_key(&item.cursor)
                        && words.iter().any(|text| {
                            self.rows.get(&item.cursor).is_some_and(|last| {
                                last.iter().any(|was| {
                                    !text.is_empty()
                                        && text != was
                                        && was.starts_with(text.as_str())
                                })
                            })
                        });
                    if torn {
                        self.torn.insert(item.cursor, item);
                        continue;
                    }
                    self.rows.insert(item.cursor, words);
                }
                out.push(item);
                continue;
            };
            let (last, last_cut, left) =
                self.words
                    .get(&item.cursor)
                    .cloned()
                    .unwrap_or((Vec::new(), false, name.clone()));
            if item.pieces.iter().any(|piece| {
                !piece.text.is_empty()
                    && piece.text != *name
                    && (name.starts_with(&piece.text) || left.starts_with(&piece.text))
            }) {
                continue;
            }
            let item = if self.words.contains_key(&item.cursor)
                && *name == left
                && !item
                    .pieces
                    .iter()
                    .any(|piece| piece.text.contains(name.as_str()))
                && !item.pieces.iter().map(|piece| &piece.text).eq(last.iter())
            {
                let polls = ahead.get(&item.cursor).map_or(0, |&(_, polls)| polls);
                if polls < BEHIND {
                    self.ahead.insert(item.cursor, (item, polls + 1));
                    continue;
                }
                let first = item
                    .pieces
                    .first()
                    .ok_or_else(|| Error::index("tuple index out of range"))?;
                CursorItem {
                    pieces: vec![ScreenText {
                        text: name.clone(),
                        ..first.clone()
                    }],
                    ..item
                }
            } else {
                item
            };
            let mut named = _naming(&item, name, &left);
            if ahead.contains_key(&item.cursor) {
                named.details = true;
            }
            let words: Vec<String> = named
                .pieces
                .iter()
                .map(|piece| piece.text.clone())
                .collect();
            let cut = named.pieces != item.pieces;
            let cursor = item.cursor;
            if named.opened || words != last || !(cut || last_cut) {
                out.push(named);
            }
            self.words.insert(cursor, (words, cut, name.clone()));
        }
        Ok(out)
    }
}

/// The price a shop pays for the Bag's item under the cursor, said with it, "Potion $100", as
/// a Poké Mart's own list says its (`shop`). It is drawn under the list, in its layout, and was
/// never said (us_pokemart). An item worth nothing shows "---", and is said alone.
pub struct SellPrices {
    layouts: Rc<Layouts>,
    /// The list's item a poll read, by cursor, said at the next with the price read then.
    pub held: IndexMap<i64, CursorItem>,
}

impl SellPrices {
    pub fn new(layouts: Rc<Layouts>) -> Self {
        SellPrices {
            layouts,
            held: IndexMap::new(),
        }
    }

    /// The cursors with each item of the Bag's list, whose layouts are `lists`, held a poll
    /// while the price is shown, its cursor `moving` meanwhile: one poll's reads come in no
    /// order, and Potion was read with Paralyze Heal's price (us_pokemart at 56.21 s).
    pub fn poll(
        &mut self,
        cursors: CursorPoll,
        on_screen: &[ScreenText],
        lists: &HashSet<i64>,
    ) -> Result<CursorPoll> {
        let mut cursors = cursors;
        let mut waiting = std::mem::take(&mut self.held);
        let mut price = None;
        for piece in on_screen {
            if lists.contains(&piece.root)
                && self.layouts.pane_name(piece.r#box)? == PRICE
                && self.layouts.pane_name(piece.parent)? == PRICES
            {
                price = Some(piece);
                break;
            }
        }
        let Some(price) = price else {
            cursors.items = waiting.into_values().chain(cursors.items).collect();
            return Ok(cursors);
        };
        let mut items: Vec<CursorItem> = Vec::new();
        for mut item in cursors.items {
            if item
                .pieces
                .first()
                .is_some_and(|piece| lists.contains(&piece.root))
            {
                let last = waiting.shift_remove(&item.cursor);
                item.opened = item.opened || last.is_some_and(|last| last.opened);
                self.held.insert(item.cursor, item);
            } else {
                items.push(item);
            }
        }
        let worth = price.text.chars().any(py::is_digit).then_some(price);
        cursors.moving.extend(self.held.keys());
        items.extend(waiting.into_values().map(|mut item| {
            item.pieces.extend(worth.cloned());
            item
        }));
        cursors.items = items;
        Ok(cursors)
    }
}

/// The Bag's party plate under its cursor, while the Bag asks which Pokémon an item
/// is for (`BagSource.plate`).
pub struct PartyPlate {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    source: Rc<RefCell<BagSource>>,
    seen: Vec<String>,
    /// The Bag's party plate's words as last said, or none while no plate is chosen
    /// (`poll`).
    said: Vec<String>,
}

impl PartyPlate {
    /// `memory` reads the plate's Pokémon; `source` finds the plate.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        source: Rc<RefCell<BagSource>>,
    ) -> Self {
        PartyPlate {
            memory,
            names,
            layouts,
            source,
            seen: Vec::new(),
            said: Vec::new(),
        }
    }

    /// The cursors with the Bag's party plate under its cursor as an item of its own while
    /// the Bag asks which Pokémon (`BagSource.plate`): its words, "Nyah Lv. 8 1/25", once the
    /// plate shows its Pokémon's name, as the plate chosen opens to; a plate still closing
    /// showed the last one's. Said as it changes, once its words read the same two polls
    /// running: the plate opening was caught half written, "Puka5 l" (us_bag).
    pub fn poll(&mut self, cursors: CursorPoll, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let found = self.source.borrow_mut().plate()?;
        let held = match found {
            None => None,
            Some((_plates, _number, param)) => self.pokemon(param)?,
        };
        let (Some((plates, number, _param)), Some(held)) = (found, held) else {
            self.said.clear();
            self.seen.clear();
            return Ok(cursors);
        };
        let pane = format!("{PLATE_PANE}{number:02}");
        let mut under: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            for at in self.layouts.parents(piece.r#box, MAX_DEPTH) {
                if self.layouts.pane_name(at?)? == pane {
                    under.push(piece.clone());
                    break;
                }
            }
        }
        let pieces = by_rows(under);
        let words: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
        let steady = words == self.seen;
        self.seen = words.clone();
        if !steady || !words.contains(&held.nickname) || words == self.said {
            return Ok(cursors);
        }
        let opened = self.said.is_empty();
        self.said = words;
        let mut cursors = cursors;
        cursors.items.push(CursorItem::new(plates, pieces, opened));
        Ok(cursors)
    }

    /// The plate's Pokémon. A battle's Bag makes a PokemonParam of its own for each, its
    /// record apart from it where every other holds its own, and no plate was said there: "Which
    /// Pokémon do you want to use this item on? Puka 22/22", and nothing down the list.
    fn pokemon(&self, param: i64) -> Result<Option<pokemon::Pokemon>> {
        if self.names.of_object(param)?.as_deref() != Some(pokemon::PARAM_CLASS) {
            return Ok(None);
        }
        let record = u32(&self.memory.read(param + pokemon::PARAM_RECORD, 4)?, 0)?;
        if readable(record, pokemon::RECORD_SIZE) {
            pokemon::stored(&*self.memory, record, SPECIES_MAX)
        } else {
            Ok(None)
        }
    }
}

/// The item's pieces naming `name`, where any do; else those not naming `left`, where any
/// do not; else the item as it is.
fn _naming(item: &CursorItem, name: &str, left: &str) -> CursorItem {
    let mut pieces: Vec<ScreenText> = item
        .pieces
        .iter()
        .filter(|piece| piece.text.contains(name))
        .cloned()
        .collect();
    if pieces.is_empty() {
        pieces = item
            .pieces
            .iter()
            .filter(|piece| !piece.text.contains(left))
            .cloned()
            .collect();
    }
    if pieces.is_empty() {
        item.clone()
    } else {
        CursorItem {
            pieces,
            ..item.clone()
        }
    }
}
