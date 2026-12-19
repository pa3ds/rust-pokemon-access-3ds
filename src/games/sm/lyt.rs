//! Sun's NintendoWare panes: where its `nw::lyt` keeps the fields ORAS's keeps elsewhere.
//!
//! Everything else about a layout is ORAS's (`games.common.lyt`): a pane's tree links at +0x04 to
//! +0x14, a Layout's root at +0x10 and width at +0x18, and Game Freak's work, found through the
//! `nw::lyt::DrawInfo` it embeds at +0x14, alive at +0x04, drawn at +0x07, its Layout at +0x10 and
//! the DrawInfo's projection at +0x28, -0.005 on the top screen and -0.00625 on the bottom. A work
//! is a heap block of its own, 0x134 bytes. What moved (spike 112, sun_3.ctm, over the title's
//! Continue, the X menu, the options and the save prompt, each piece checked against a picture):
//!
//! ```text
//! Pane      +0x3c f32 width    +0x40 f32 height
//!           +0x44 u8 flags, bit 0 visible    +0x45 u8 alpha    +0x46 u8 global alpha
//!           +0x47 u8 anchor, the low two bits: 0 centre, 1 left, 2 right; the two over
//!           them: 0 centre, 1 top, 2 bottom (spike 360)
//!           +0x48 the global matrix: +0x48 f32 scale x, +0x54 f32 x, +0x5c f32 scale y,
//!           +0x64 f32 y
//!           +0x80 char[16] name
//! TextBox   +0xa4 -> text    +0xb8 f32 glyph width    +0xc8 -> tag processor
//!           +0xcc u16 capacity    +0xce u16 length
//!           +0xd1 u8 text position, the low two bits: 0 centre, 1 left, 2 right
//! ```
//!
//! The objects are smaller than ORAS's, and every read of one stops at its end, since the block
//! after it may be the GPU's (ADR-0035): a Pane or a Bounding is 0xa4 bytes, the smallest pane, and
//! a TextBox 0x100, each 0x20 bytes into a heap block of its own.
//!
//! Bound by:
//! - ADR-0035: a pane is read only as far as the smallest pane goes, and only where Sun keeps its
//!   objects.

use indexmap::IndexMap;

use crate::games::common::lyt::PaneShape;
use crate::games::common::screen::ScreenText;
use crate::py::{self, Result};

pub const SHAPE: PaneShape = PaneShape {
    width: 0x3C,
    height: 0x40,
    scale_x: 0x48,
    x: 0x54,
    scale_y: 0x5C,
    y: 0x64,
    alpha: 0x46,
    anchor: 0x47,
    flags: 0x44,
    name: 0x80,
    head: 0xA4,
    text: 0xA4,
    glyph_width: 0xB8,
    tag_processor: 0xC8,
    capacity: 0xCC,
    length: 0xCE,
    text_position: 0xD1,
    textbox_head: 0xD4,
    text_colours: None,
    centre_first: true,
};
/// The system text file and line holding the game's own words for a level, "Lv." in English: the
/// file's one line with words (sun_9.ctm, 2026-09-27). The party screen draws them as a glyph, a
/// lone "l" in the digits' font (`screen.LEVEL_GLYPH`), and they are said from here.
pub const LEVEL_WORDS: (i64, i64) = (21, 1);

/// `c.islower()` for one character: its Lowercase property, as Python's is. Not in `py`.
fn is_lower(c: char) -> bool {
    c.is_lowercase()
}

/// `c.isupper()` for one character: its Uppercase property, as Python's is. Not in `py`.
fn is_upper(c: char) -> bool {
    c.is_uppercase()
}

/// Each word and number Sun draws touching on a row, two letters or more each, moved a glyph
/// apart so they are said apart: the Pokédex entry read "Height1'00"", "Weight3.3 lbs." and
/// "001Rowlet" (spike 318). A level mark and its number, one letter, stay one.
pub fn words_apart(found: IndexMap<i64, ScreenText>) -> Result<IndexMap<i64, ScreenText>> {
    let mut out = found.clone();
    for second in found.values() {
        let glyph = second.glyph;
        // Stacked at one place too: the summary's move panel draws Power and Accuracy so, and
        // "PowerAccuracy" was said.
        let before: Vec<&ScreenText> = found
            .values()
            .filter(|piece| {
                // `min(glyph, piece.glyph)`, the first unless the second is less.
                let least = if piece.glyph < glyph {
                    piece.glyph
                } else {
                    glyph
                };
                piece.root == second.root
                    && piece.glyph > 0.0
                    && !std::ptr::eq(*piece, second)
                    && piece.left <= second.left
                    && (piece.row - second.row).abs() < least
            })
            .collect();
        if glyph <= 0.0 || before.is_empty() {
            continue;
        }
        // Its own row's first: the entry's rows are closer than a glyph, and Height's value stood
        // left of Weight's, nearer than Weight; and of those the one ending nearest its start. A
        // row to the unit: Growl's "PP" stood a millionth off its number's row, its type icon on
        // it, and "PP40/40" was said (us_party).
        let mut keys: Vec<(i64, f64)> = Vec::new();
        for piece in &before {
            keys.push((
                py::round((piece.row - second.row).abs())?,
                (second.left - piece.right).abs(),
            ));
        }
        let (mut first, mut best) = (before[0], keys[0]);
        for (&piece, &key) in before.iter().zip(&keys).skip(1) {
            // Python's tuples: the first parts unless they differ by `!=`, then `<`.
            let less = if key.0 != best.0 {
                key.0 < best.0
            } else {
                key.1 < best.1
            };
            if less {
                first = piece;
                best = key;
            }
        }
        let (a, b) = (py::rstrip(&first.text), py::lstrip(&second.text));
        let (last, start) = (a.chars().last(), b.chars().next());
        let mixed = (last.is_some_and(py::is_alpha) && start.is_some_and(py::is_digit))
            || (last.is_some_and(py::is_digit) && start.is_some_and(py::is_alpha));
        let mixed = mixed || (last.is_some_and(is_lower) && start.is_some_and(is_upper));
        let gap = second.left - first.right;
        if a.chars().count() < 2
            || b.chars().count() < 2
            || !(-glyph < gap && gap < glyph)
            || !mixed
        {
            continue;
        }
        if first.picture && !second.picture {
            // The picture moved off the word, not the word off it: a move's type icon touches
            // "PP", and "PP" moved right ran into its number moved right of where "PP" was, "Tackle
            // Normal PP35/35" (us_battling_hau).
            let shift = first.right - second.left + glyph;
            out.insert(
                first.r#box,
                ScreenText {
                    left: first.left - shift,
                    right: first.right - shift,
                    ..first.clone()
                },
            );
        } else {
            out.insert(
                second.r#box,
                ScreenText {
                    left: first.right + glyph,
                    right: second.right + glyph,
                    ..second.clone()
                },
            );
        }
    }
    Ok(out)
}
