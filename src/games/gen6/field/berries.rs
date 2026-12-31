//! What ORAS's berry spots and the patches of X's and Y's Berry field have alike: the save's object
//! their records are in, `savedata::KinomiData`, a record a spot from +4, laid out otherwise in each
//! pair; and what a spot is said as, by what grows in it (`oras.field.berries`, `xy.berries`).

use crate::core::words::own;

pub const SAVE_CLASS: &str = "N8savedata10KinomiDataE";
/// Where the save's object keeps its spots' records.
pub const RECORDS: i64 = 0x04;
/// What a spot berries are planted in is called: the game says "It's soft soil." of an empty one
/// and names the Berry growing in one, but never names the spot.
pub const BERRY_SPOT: &str = "berry spot";
/// A tree with Berries to pick whose Berry has no name in the game's text.
pub const HARVESTABLE: &str = "harvestable berry tree";
pub const SOFT_SOIL: &str = "soft soil";
pub const PLANTED: &str = "planted berry";
pub const SPROUT: &str = "berry sprout";
pub const GROWING: &str = "growing berry tree";
pub const IN_BLOOM: &str = "berry tree in bloom";

/// What grows in a spot, while its soil is dry.
pub fn dry(kind: &str) -> String {
    format!("dry {kind}")
}

/// A tree with Berries to pick, by its Berry, an item, as the game's text names it.
pub fn harvestable(items: &[String], item: i64) -> String {
    match items.get(item as usize) {
        Some(berry) if !berry.is_empty() => own("berry-tree-harvestable", &[("berry", berry)]),
        _ => HARVESTABLE.to_string(),
    }
}
