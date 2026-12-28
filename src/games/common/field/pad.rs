//! Which way the pad walks the player where the camera is turned, from the camera's own angle.
//!
//! Up on the pad walks the player the way the camera looks, whichever that is, in Sun (spike 119)
//! and in X off Lumiose's rails (spike 230): in Parfum Palace's garden the camera looks west, a
//! little south, and up walked the player west, where pa3ds had said the stairs back "1 south"
//! (x_route-6-4.ctm, 2026-10-20). Each game keeps the angle in an object of its own
//! (`sm.field.camera`, `gen6.field.camera`), in the way a model's world facing is: up walks the
//! world's (sin a, cos a), x east and z south.

use crate::py::{self, Error, Kind, Result};

pub const QUARTERS: i64 = 4;
/// Where the tone of each quarter up walks sounds, across and down as `Tones.play` has them,
/// north first and clockwise: north high, south low, east in the right ear and west in the left, as
/// the Hoenn map's cursor sounds its place (`core.tones`).
pub const FACING_TONES: [(f64, f64); 4] = [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)];
/// Seconds after the player arrives in a zone, or the field runs again after another app, that a
/// new facing is taken without a tone: as a zone loads or the Bag opens over the field, the camera
/// looks south for a poll or two in ORAS and X alike, and over the tapes 44 of 133 tones came
/// within 1.5 s of a zone load or an app starting, the compass turned south and back within 0.8 s
/// (spike 251). Sun keeps the same quiet.
pub const ARRIVAL_QUIET: f64 = 1.5;
/// Degrees past a quarter's edge (45 from its centre) the camera looks before the compass turns.
pub const HYSTERESIS: f64 = 10.0;

/// The quarter turns clockwise from north of the way up walks, nearest: 0 north, 1 east, 2
/// south, 3 west. With `current`, the quarter last taken, that one until the camera looks
/// `HYSTERESIS` past its edge: a camera swinging about an edge would turn the whole compass back
/// and forth with it (2026-09-27). North for an angle that is not a number, or `current`.
pub fn quarter(angle: f64, current: Option<i64>) -> Result<i64> {
    if !angle.is_finite() {
        return Ok(current.unwrap_or(0));
    }
    let bearing = bearing(angle);
    if let Some(current) = current {
        let off = py::modulo_f(bearing - (current * 90) as f64 + 180.0, 360.0) - 180.0;
        if off.abs() <= 45.0 + HYSTERESIS {
            return Ok(current);
        }
    }
    Ok(py::modulo(py::round(bearing / 90.0)?, QUARTERS))
}

/// Degrees past an eighth's edge (22.5 from its centre) the way up walks turns before the eighth it
/// leans by does (`lean`).
pub const LEAN_HYSTERESIS: f64 = 5.0;

/// Degrees clockwise the way up walks is turned past quarter `turn`'s middle, -180 to 180: on
/// Route 1, where up walked 41 degrees west of north, -41 past north. 0 for an angle that is not a
/// number.
pub fn past(angle: f64, turn: i64) -> f64 {
    if !angle.is_finite() {
        return 0.0;
    }
    py::modulo_f(bearing(angle) - (turn * 90) as f64 + 180.0, 360.0) - 180.0
}

/// The eighths clockwise past its quarter the way up walks is nearest, -1, 0 or 1, for `off`
/// degrees past its middle (`past`); with `current`, the lean last taken, that one until the way
/// looks `LEAN_HYSTERESIS` past its edge. Of the pad's eight ways the one walking nearest a way
/// of the quarter's is the lean's eighth from it: on Route 1, -1, and north is walked by up and
/// right together, 4 degrees off it.
pub fn lean(off: f64, current: Option<i64>) -> Result<i64> {
    if let Some(current) = current
        && (off - (current * 45) as f64).abs() <= 22.5 + LEAN_HYSTERESIS
    {
        return Ok(current);
    }
    py::round(off / 45.0)
}

/// Where the tone of the eighth clockwise from north up walks sounds (`FACING_TONES`): an
/// eighth between two quarters halfway between their tones, northeast high and to the right.
pub fn facing_tone(eighth: i64) -> (f64, f64) {
    let one = FACING_TONES[py::modulo(py::floordiv(eighth, 2), QUARTERS) as usize];
    let other = FACING_TONES[py::modulo(py::floordiv(eighth + 1, 2), QUARTERS) as usize];
    ((one.0 + other.0) / 2.0, (one.1 + other.1) / 2.0)
}

/// The way up walks, degrees clockwise from north, -180 to 180.
fn bearing(angle: f64) -> f64 {
    angle.sin().atan2(-angle.cos()).to_degrees()
}

/// Python's `math.remainder`, as CPython's `m_remainder` makes it: `x` less the multiple of `y`
/// nearest it, halves to even, and the ValueError Python raises for an infinite `x`. Here `y` is
/// a full turn, never 0.
///
/// `py` has no `remainder`; here meanwhile for `guide` and Sun's cameras both, as
/// `gen6::subscreen::super_training` has one of its own.
pub(crate) fn remainder(x: f64, y: f64) -> Result<f64> {
    if x.is_nan() {
        return Ok(x);
    }
    if x.is_infinite() {
        return Err(Error::new(Kind::ValueError, "math domain error"));
    }
    let (absx, absy) = (x.abs(), y.abs());
    let m = absx % absy;
    let c = absy - m;
    let r = if m < c {
        m
    } else if m > c {
        -c
    } else {
        // Half way: the one that leaves an even multiple of y.
        m - 2.0 * ((0.5 * (absx - m)) % absy)
    };
    Ok(1.0f64.copysign(x) * r)
}
