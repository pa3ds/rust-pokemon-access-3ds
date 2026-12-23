//! Sun's outdoor areas in parts: which zone of an area a place is in, and where two zones meet,
//! out of the zone shapes in the player's ROM.
//!
//! **Zone shapes** — `a/0/9/1`, LZ11 files, 223 in Sun and 303 in Ultra Sun, each holding the
//! zones of a few areas laid on their ground as triangles: the game finds the zone the player
//! stands in by them, at every step, and copies it to the field's zone word (spike 330,
//! 2026-12-07: field +0x7e set from the zone a lookup at 0x49e290 finds under the player's x and
//! z, and +0x7c from it). Every area is in one file, and Route 1, zones 0 and 1, is file 0, with
//! Hau'oli City and Route 3.
//!
//! ```text
//!     file    'WD', u16 2 sections, a u32 offset a section and one for the end
//!     0       four u32 offsets, from the section's start: unknown, the areas, the zones, the end;
//!             the zones a (u16 zone, u16 area) pair each, in their shapes' order
//!     1       u32 shapes, u32 vertices, u32 the vertices' offset, u32 the end, then a u32 offset a
//!             shape, from the section's start, to its triangles, three u32 vertices each; a vertex
//!             is f32 x, y, z in the world's units, y the ground's height, -1000 out at sea
//! ```
//!
//! Bound by:
//! - ADR-0042: an outdoor area of Sun's is listed a part at a time, a zone each, and the gaps
//!   between two are one exit (`AreaParts.lines`).

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::core::binary::{f32, u16, u32};
use crate::core::rom::{Rom, unpacked};
use crate::games::common::garc::garc_files;
use crate::py::{self, Error, Kind, Result};

pub const SHAPES: &str = "a/0/9/1";
pub const WD: &[u8] = b"WD";
/// Places a side's ends are told apart by, to the tenth of a unit: two zones' triangles meet on
/// ends written alike.
pub const ROUND: usize = 1;

pub type Point = (f64, f64);
pub type Triangle = (Point, Point, Point);
type Cell = (i64, i64);

/// One area's zones on its ground, each as its triangles, x and z in the world's units.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AreaParts {
    pub zones: IndexMap<i64, Vec<Triangle>>,
    /// Each zone's west, north, east and south edge, for `zone_at` to pass the rest by.
    pub boxes: IndexMap<i64, (f64, f64, f64, f64)>,
}

impl AreaParts {
    pub fn of(zones: IndexMap<i64, Vec<Triangle>>) -> AreaParts {
        let boxes = zones
            .iter()
            .filter(|(_zone, triangles)| !triangles.is_empty())
            .map(|(&zone, triangles)| {
                let points: Vec<Point> =
                    triangles.iter().flat_map(|&(a, b, c)| [a, b, c]).collect();
                (zone, r#box(&points))
            })
            .collect();
        AreaParts { zones, boxes }
    }

    /// The zone whose triangles hold (x, z), or None off them all.
    pub fn zone_at(&self, x: f64, z: f64) -> Option<i64> {
        for (&zone, triangles) in &self.zones {
            let (west, north, east, south) = self
                .boxes
                .get(&zone)
                .copied()
                .unwrap_or((0.0, 0.0, -1.0, -1.0));
            if west <= x
                && x <= east
                && north <= z
                && z <= south
                && triangles.iter().any(|triangle| inside(x, z, triangle))
            {
                return Some(zone);
            }
        }
        None
    }

    /// Where `zone` meets each other zone of the area: the cells either side of the line, the
    /// zone's own first and the other's second, `cell` world units to a cell. A side of the
    /// zone's outline that lies along a side of the other's is the line, cells taken a quarter
    /// cell apart along it, three quarters of a cell either side: half a cell either side of a
    /// slanting line found one cell for both sides.
    pub fn lines(&self, zone: i64, cell: f64) -> Result<IndexMap<i64, Vec<(Cell, Cell)>>> {
        let mine = outline(self.zones.get(&zone).map_or(&[], Vec::as_slice));
        let mut out: IndexMap<i64, HashSet<(Cell, Cell)>> = IndexMap::new();
        for (&other, triangles) in &self.zones {
            if other == zone {
                continue;
            }
            let theirs = outline(triangles);
            for &((a, b), inward) in &mine {
                for &((c, d), _across) in &theirs {
                    if let Some((low, high)) = overlap(a, b, c, d) {
                        let pairs = beside(low, high, inward, cell)?;
                        out.entry(other).or_default().extend(pairs);
                    }
                }
            }
        }
        Ok(out
            .into_iter()
            .map(|(other, pairs)| {
                let mut pairs: Vec<(Cell, Cell)> = pairs.into_iter().collect();
                pairs.sort();
                (other, pairs)
            })
            .collect())
    }
}

/// Every area of more than one zone, by its number. A RomError where the shapes are not as
/// Sun has them.
pub fn load(rom: &Rom) -> Result<IndexMap<i64, AreaParts>> {
    Ok(of(&shapes(rom)?))
}

/// The areas of more than one zone among `shaped` (`shapes`).
pub fn of(shaped: &Areas) -> IndexMap<i64, AreaParts> {
    shaped
        .iter()
        .filter(|(_area, zones)| zones.len() > 1)
        .map(|(&area, zones)| (area, AreaParts::of(zones.clone())))
        .collect()
}

/// Every area's zones, one or more, each as its triangles, by the area's number: the one place
/// the ROM says which zone an area with no warp is (`zones.homed`). A RomError where the shapes
/// are not as Sun has them.
pub fn shapes(rom: &Rom) -> Result<Areas> {
    let mut out = Areas::new();
    for (number, raw) in garc_files(&rom.read(SHAPES)?)?.into_iter().enumerate() {
        match unpacked(&raw).and_then(|data| file(&data)) {
            Ok(areas) => out.extend(areas),
            Err(error) if error.is(Kind::StructError) || error.is(Kind::IndexError) => {
                return Err(Error::new(
                    Kind::RomError,
                    format!("{SHAPES} file {number}: {error}"),
                ));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(out)
}

/// Python's `struct.unpack_from` of `size` bytes at once, raising as it does where they are not
/// all there: its message names the whole run, not the first number short.
#[track_caller]
fn need(blob: &[u8], offset: i64, size: i64) -> Result<()> {
    if size < 0 {
        // A count read negative, written into the format: "<-1I".
        return Err(Error::unpack("bad char in struct format"));
    }
    if offset + size > blob.len() as i64 {
        return Err(Error::unpack(format!(
            "unpack_from requires a buffer of at least {} bytes for unpacking {size} bytes at \
             offset {offset} (actual buffer size is {})",
            offset + size,
            blob.len()
        )));
    }
    Ok(())
}

/// `count` u32s from `offset`, unpacked at once.
#[track_caller]
fn words(blob: &[u8], offset: i64, count: i64) -> Result<Vec<i64>> {
    need(blob, offset, 4 * count)?;
    (0..count).map(|at| u32(blob, offset + 4 * at)).collect()
}

/// Areas by number, each with its zones' triangles.
pub type Areas = IndexMap<i64, IndexMap<i64, Vec<Triangle>>>;

fn file(data: &[u8]) -> Result<Areas> {
    if py::slice(data, 0, 2) != WD {
        return Err(Error::new(Kind::RomError, "not zone shapes"));
    }
    let count = u16(data, 2)?;
    let offsets = words(data, 4, count + 1)?;
    let offset = |at: usize| -> Result<i64> {
        offsets
            .get(at)
            .copied()
            .ok_or_else(|| Error::index("tuple index out of range"))
    };
    let table = py::slice(data, offset(0)?, offset(1)?);
    let meshes = py::slice(data, offset(1)?, offset(2)?);
    let (begin, end) = {
        let both = words(table, 8, 2)?;
        (both[0], both[1])
    };
    let mut pairs: Vec<(i64, i64)> = Vec::new();
    for at in (begin..end).step_by(4) {
        need(table, at, 4)?;
        pairs.push((u16(table, at)?, u16(table, at + 2)?));
    }
    let head = words(meshes, 0, 4)?;
    let (shapes, vertices, start, finish) = (head[0], head[1], head[2], head[3]);
    if shapes != pairs.len() as i64 {
        return Err(Error::new(
            Kind::RomError,
            format!("{shapes} shapes for {} zones", pairs.len()),
        ));
    }
    let mut points: Vec<Point> = Vec::new();
    for at in 0..vertices {
        let offset = start + at * 12;
        need(meshes, offset, 12)?;
        points.push((f32(meshes, offset)?, f32(meshes, offset + 8)?));
    }
    let mut starts = words(meshes, 16, shapes)?;
    starts.push(finish);
    let mut out: Areas = IndexMap::new();
    for (&(zone, area), bounds) in pairs.iter().zip(starts.windows(2)) {
        let (first, last) = (bounds[0], bounds[1]);
        let corners = words(meshes, first, py::floordiv(last - first, 4))?;
        let point = |at: i64| -> Result<Point> {
            usize::try_from(corners[at as usize])
                .ok()
                .and_then(|corner| points.get(corner))
                .copied()
                .ok_or_else(|| Error::index("list index out of range"))
        };
        let mut triangles: Vec<Triangle> = Vec::new();
        for at in (0..corners.len() as i64 - 2).step_by(3) {
            triangles.push((point(at)?, point(at + 1)?, point(at + 2)?));
        }
        out.entry(area).or_default().insert(zone, triangles);
    }
    Ok(out)
}

/// `min(xs), min(zs), max(xs), max(zs)`: each kept unless a later one is strictly past it, as
/// Python's are. `points` is never empty.
fn r#box(points: &[Point]) -> (f64, f64, f64, f64) {
    let (mut west, mut north) = points[0];
    let (mut east, mut south) = points[0];
    for &(x, z) in &points[1..] {
        if x < west {
            west = x;
        }
        if z < north {
            north = z;
        }
        if x > east {
            east = x;
        }
        if z > south {
            south = z;
        }
    }
    (west, north, east, south)
}

fn inside(x: f64, z: f64, triangle: &Triangle) -> bool {
    let &((ax, az), (bx, bz), (cx, cz)) = triangle;
    let one = (x - bx) * (az - bz) - (ax - bx) * (z - bz);
    let two = (x - cx) * (bz - cz) - (bx - cx) * (z - cz);
    let three = (x - ax) * (cz - az) - (cx - ax) * (z - az);
    !((one < 0.0 || two < 0.0 || three < 0.0) && (one > 0.0 || two > 0.0 || three > 0.0))
}

/// A point as a set's member: equal points alike, 0.0 and -0.0 one, as Python's hash has them.
fn member(point: Point) -> (u64, u64) {
    ((point.0 + 0.0).to_bits(), (point.1 + 0.0).to_bits())
}

/// The sides of only one triangle each, with the corner across from each, which says the
/// side's inward side.
fn outline(triangles: &[Triangle]) -> Vec<((Point, Point), Point)> {
    // Python's keys are frozensets of the side's two ends.
    let mut sides: IndexMap<((u64, u64), (u64, u64)), Option<((Point, Point), Point)>> =
        IndexMap::new();
    for &(p, q, r) in triangles {
        let points: Vec<Point> = [p, q, r]
            .into_iter()
            .map(|(x, z)| (py::round_to(x, ROUND), py::round_to(z, ROUND)))
            .collect();
        for at in 0..3 {
            let (a, b, across) = (points[at], points[(at + 1) % 3], points[(at + 2) % 3]);
            let (one, two) = (member(a), member(b));
            if one != two {
                let key = if one < two { (one, two) } else { (two, one) };
                let found = if sides.contains_key(&key) {
                    None
                } else {
                    Some(((a, b), across))
                };
                sides.insert(key, found);
            }
        }
    }
    sides.into_values().flatten().collect()
}

/// The stretch two sides share, where they lie along one line, or None.
fn overlap(a: Point, b: Point, c: Point, d: Point) -> Option<(Point, Point)> {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dz * dz;
    if length == 0.0 {
        return None;
    }
    for point in [c, d] {
        // Off the line by more than a unit.
        if ((point.0 - a.0) * dz - (point.1 - a.1) * dx).abs() > length.powf(0.5) {
            return None;
        }
    }
    let mut along: Vec<f64> = [c, d]
        .iter()
        .map(|point| ((point.0 - a.0) * dx + (point.1 - a.1) * dz) / length)
        .collect();
    if along[1] < along[0] {
        along.swap(0, 1);
    }
    let low = if along[0] > 0.0 { along[0] } else { 0.0 };
    let high = if along[1] < 1.0 { along[1] } else { 1.0 };
    if high - low <= 0.0 {
        return None;
    }
    Some((
        (a.0 + dx * low, a.1 + dz * low),
        (a.0 + dx * high, a.1 + dz * high),
    ))
}

/// The cells three quarters of a cell either side of the line from `a` to `b`, a quarter
/// cell apart along it: the one towards `inward` first.
fn beside(a: Point, b: Point, inward: Point, cell: f64) -> Result<HashSet<(Cell, Cell)>> {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let length = (dx * dx + dz * dz).powf(0.5);
    if length == 0.0 {
        return Err(Error::new(
            Kind::ZeroDivisionError,
            "float division by zero",
        ));
    }
    let (mut nx, mut nz) = (-dz / length * cell * 0.75, dx / length * cell * 0.75);
    if (inward.0 - a.0) * nx + (inward.1 - a.1) * nz < 0.0 {
        (nx, nz) = (-nx, -nz);
    }
    let steps = py::int(length / (cell / 4.0))?.max(1);
    let mut out: HashSet<(Cell, Cell)> = HashSet::new();
    for step in 0..=steps {
        let x = a.0 + dx * step as f64 / steps as f64;
        let z = a.1 + dz * step as f64 / steps as f64;
        out.insert((
            (
                py::int(py::floordiv_f(x + nx, cell))?,
                py::int(py::floordiv_f(z + nz, cell))?,
            ),
            (
                py::int(py::floordiv_f(x - nx, cell))?,
                py::int(py::floordiv_f(z - nz, cell))?,
            ),
        ));
    }
    Ok(out)
}
