//! X's and Y's Berry field on Route 7, its patches of soil and what grows in each (spike 376).
//!
//! The field's zone has a furniture record a patch, 36 of them in two blocks of three rows, each
//! saying what its patch holds as it is faced: the list has the patch instead, in the same cells
//! (`gen6.field.reader._one_a_spot`). What grows there is the save's, `savedata::KinomiData`, which
//! keeps a record a patch from +4, in the order of the zone's records: twelve u16, by number
//!
//! ```text
//! 2   the stage, as the game says it facing the patch: 0 "This is where you planted the Pecha
//!     Berry!", 1 sprouting, 2 its seedling growing well, 3 its trunk getting bigger, 4 "has
//!     buds!", 5 in bloom, 6 "The Oran Berry tree has 5 Berries!", 7 withered
//! 4   1 where something is planted; 0 "It's soft soil."
//! 5   1 while the soil is moist, from watering until it dries
//! 6   the Berry, an item
//! 9   1 while a wild Pokémon is in the tree, which shakes: talked to, "A Pokémon appeared!"
//! 10  1 while weeds grow round it: "A weed is growing here."
//! ```
//!
//! The game draws all of these, the plant by its stage, its soil darker while moist, the weeds and the
//! tree shaking (`DllUSKinomi`), and a ripe tree's Berries each its own shape and colour. Which Berry
//! grows in one not ripe is said on facing it alone.

use std::cell::Cell as Slot;
use std::rc::Rc;
use std::sync::Arc;

use crate::core::binary::u16;
use crate::core::config::Extras;
use crate::core::discovery::Found;
use crate::core::memory::Memory;
use crate::core::pathfind::Cell;
use crate::core::words::own;
use crate::games::common::field::things::{
    BERRIES, BERRY_SOURCE, Interactable, POKEMON, kind_said, place_source,
};
use crate::games::gen6::field::berries::{
    BERRY_SPOT, GROWING, IN_BLOOM, PLANTED, RECORDS, SAVE_CLASS, SOFT_SOIL, SPROUT, dry,
    harvestable,
};
use crate::games::gen6::field::features::{Feature, Tracked, ZoneAt};
use crate::games::gen6::rom::archives::GameText;
use crate::py::Result;

pub const BERRY_FIELD: i64 = 0x160;

/// Each patch's first cell, in the order of the save's records; a patch is `SIZE` cells.
pub fn patches() -> Vec<Cell> {
    [19, 23, 27]
        .into_iter()
        .flat_map(|z| {
            (6..17)
                .step_by(2)
                .chain((22..33).step_by(2))
                .map(move |x| (x, z))
        })
        .collect()
}

pub const SIZE: (i64, i64) = (1, 2);
pub const WORDS: i64 = 12;
pub const RECORD: i64 = 2 * WORDS;
pub const STAGE: usize = 2;
pub const OCCUPIED: usize = 4;
pub const MOIST: usize = 5;
pub const ITEM: usize = 6;
pub const SHAKEN: usize = 9;
pub const WEEDS: usize = 10;
/// Stages 0 to 5.
pub const STAGES: [&str; 6] = [
    PLANTED,
    SPROUT,
    GROWING,
    GROWING,
    "berry tree with buds",
    IN_BLOOM,
];
pub const RIPE: i64 = 6;
pub const WITHERED: i64 = 7;
pub const WITHERED_TREE: &str = "withered berry tree";
pub const SHAKING_TREE: &str = "shaking tree";

/// The field's patches, for the gen 6 field to list (`gen6.field.features.Feature`), each said
/// by what grows in it once the save is found, and a tree a Pokémon shakes under Pokémon too.
pub struct BerryField {
    memory: Arc<dyn Memory>,
    items: Vec<String>,
    save: Slot<Option<i64>>,
}

impl BerryField {
    pub fn new(memory: Arc<dyn Memory>, items: Vec<String>) -> Self {
        BerryField {
            memory,
            items,
            save: Slot::new(None),
        }
    }

    /// The factory `Game.features` holds.
    pub fn of(
        memory: Arc<dyn Memory>,
        _image: &[u8],
        text: &GameText,
        _extras: &Extras,
    ) -> Rc<dyn Feature> {
        Rc::new(BerryField::new(memory, text.items.clone()))
    }

    /// What a patch is said as, by its record; none before the save is found.
    fn kind(&self, record: &[i64]) -> String {
        if record.is_empty() {
            return BERRY_SPOT.to_string();
        }
        if record[OCCUPIED] == 0 {
            return SOFT_SOIL.to_string();
        }
        let stage = record[STAGE];
        if stage == RIPE {
            return harvestable(&self.items, record[ITEM]);
        }
        if stage >= WITHERED {
            return WITHERED_TREE.to_string();
        }
        let kind = STAGES[stage as usize];
        let kind = if record[MOIST] != 0 {
            kind.to_string()
        } else {
            dry(kind)
        };
        if record[WEEDS] != 0 {
            own("berry-weeds", &[("what", &kind_said(&kind))])
        } else {
            kind
        }
    }
}

impl Tracked for BerryField {
    fn classes(&self) -> Vec<&'static str> {
        vec![SAVE_CLASS]
    }

    fn track(&self, found: &Found) -> Result<()> {
        if let Some(&save) = found.of(&[SAVE_CLASS]).first() {
            self.save.set(Some(save));
        }
        Ok(())
    }
}

impl Feature for BerryField {
    fn listed(&self, zone: i64, _zone_at: ZoneAt) -> Result<Vec<Interactable>> {
        if zone != BERRY_FIELD {
            return Ok(Vec::new());
        }
        let patches = patches();
        let records = match self.save.get() {
            None => Vec::new(),
            Some(save) => self
                .memory
                .read(save + RECORDS, patches.len() as i64 * RECORD)?,
        };
        let mut items: Vec<Interactable> = Vec::new();
        for (index, cell) in patches.into_iter().enumerate() {
            let source = place_source(BERRY_SOURCE, index as i64)?;
            let record: Vec<i64> = if records.is_empty() {
                Vec::new()
            } else {
                (0..WORDS)
                    .map(|word| u16(&records, index as i64 * RECORD + 2 * word))
                    .collect::<Result<_>>()?
            };
            items.push(Interactable {
                size: SIZE,
                source,
                home: Some(zone),
                ..Interactable::new(BERRIES, &self.kind(&record), cell)
            });
            if !record.is_empty() && record[OCCUPIED] != 0 && record[SHAKEN] != 0 {
                items.push(Interactable {
                    size: SIZE,
                    source,
                    home: Some(zone),
                    ..Interactable::new(POKEMON, SHAKING_TREE, cell)
                });
            }
        }
        Ok(items)
    }
}
