//! A battle as every game's battle reader says it: a side (`Battler`), the signs its name ends
//! in, and what a gauge leads to.
//!
//! Gen 6 and Sun draw their HP boxes otherwise and find their gauges otherwise
//! (`gen6.screens.battle`, `sm.screens.battle`); what a gauge holds of the Pokémon it shows is the
//! same in both, the battle record at +0x0c and its `PokemonParam` at the record's +0x00 (spikes 66
//! and 124).
//!
//! Bound by:
//! - ADR-0015: each side said whole as its HP changes, the enemy's as a percentage, and again on R
//!   and shift and R.

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::pokemon;
use crate::py::Result;

pub const MALE: &str = "♂";
pub const FEMALE: &str = "♀";
/// The official games' battles write the real signs, which a screen reader says. The Chinese fan
/// Omega Ruby's writes the font's private-use glyphs, U+E08E for ♂, which `speech::symbol` maps
/// (movie2_route103 on it, 2026-10-18).
pub const SIGNS: [&str; 2] = [MALE, FEMALE];

/// Asks, one a screen poll, between sweeps asked for while a gauge is still missing: a second.
pub const REASK: i64 = 5;
/// Sweeps asked for a box with no gauge before giving up on it. Asked for as long as the box was
/// up, a battle whose gauge class was never learned cost 75 whole walks, 31.8 s of 171, where the
/// scheduled ones were 10 (sun_9.ctm, before `Discovery.learn` read the battle's module).
pub const MAX_ASKS: i64 = 3;

/// -> the battle record of the Pokémon a gauge shows, whose +0x00 is its PokemonParam (spike 66).
pub const GAUGE_RECORD: i64 = 0x0C;
pub const RECORD_PARAM: i64 = 0x00;
/// The battle record's second PokemonParam, and the bit of its flags while it is drawn as that
/// one, an Illusion's: the HP box's name and a target's button are written from it, and both are
/// cleared as the illusion wears off (X's, Omega Ruby's, Sun's and Ultra Sun's decompiles).
pub const RECORD_DISGUISE: i64 = 0x04;
pub const DISGUISED: u8 = 0x40;

/// The Pokémon a battle record is drawn as, the one an Illusion shows while it holds, or None
/// where none decrypts: Sidney's Zoroark was said by its own name for 80 seconds while the game
/// called it Absol (or_elite4_sidney_rematch). `flags` is where the record keeps its flags.
/// Python's `species_max` defaults to `pokemon.SPECIES_MAX`.
pub fn drawn(
    memory: &dyn Memory,
    names: &ClassNames,
    record: i64,
    flags: i64,
    species_max: i64,
) -> Result<Option<pokemon::Pokemon>> {
    let head = memory.read(record, flags + 1)?;
    let disguise = if head[flags as usize] & DISGUISED != 0 {
        u32(&head, RECORD_DISGUISE)?
    } else {
        0
    };
    let param = if disguise != 0 {
        disguise
    } else {
        u32(&head, RECORD_PARAM)?
    };
    if param != 0 {
        pokemon::read(memory, names, param, species_max)
    } else {
        Ok(None)
    }
}

/// One side of the battle as it should be said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battler {
    pub panel: i64,
    pub text: String,
    /// True for the player's side, which is the panel that shows a number over a number.
    pub player: bool,
    /// What the keys that say a side again say of it where it is more than `text`: its form,
    /// which the battle draws and never names, "Alola Form Raichu♂ L30 120/120" (Sun's).
    pub asked: Option<String>,
    /// Only `asked` has changed, which the keys say and nothing else: a Mega Evolution changes no
    /// number its box shows, and R said the form it was in before until the side was hurt or
    /// healed (or_champion_steven: Blaze's Mega Blaziken, 5 s late, and only for a level gained).
    pub quiet: bool,
}
