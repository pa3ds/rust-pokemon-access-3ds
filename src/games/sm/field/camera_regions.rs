//! Where Sun's camera looks at a place, out of the player's ROM: the area's camera regions
//! (docs/findings/sun-field.md, "The camera's regions, the walk and the pad").
//!
//! Up on the pad walks the way the camera looks (`camera`). As the player walks, the game looks up
//! the regions under them and takes the camera record of the highest: circles and a mesh of
//! triangles over the ground, each region a record's index. A record fixes the camera's yaw
//! (Follow), or blends it between two by the region's weight where the player stands (ParamIpo);
//! under no region the zone's default holds. So where the camera will look is known before the
//! player gets there, which a way said leg by leg needs: the keys that walk each leg are the
//! camera's at its start.
//!
//! ```text
//!     a/0/8/2 file area * 11 + 10   LZ11, a 'BG' pack of four
//!       [0] records   u32 1, u32 total, u32 counts of Follow, ParamIpo, Hold, a fourth kind and
//!                     transitions; from +0x1c the records, Follow's 0x60 bytes, ParamIpo's 0x88,
//!                     Hold's 0x44, the fourth's 0x44, their index running across the four in turn
//!           record    +0x00 u32 kind, +0x04 frames eased over, +0x08 priority, +0x0c u32 an event
//!                     work, +0x10 the value it must hold for the record to count (no work: always);
//!                     +0x14 the camera: f32 offset x y z, rotation x y z in degrees, field of view,
//!                     distance; +0x34 u32 not 0: the zone's default instead. ParamIpo's second at
//!                     +0x38, its flag +0x58, +0x5c u32 the easing between them (0 even, 3 a sine)
//!       [1] circles   from +0x0c, 0x18 bytes: f32 x y z radius, u32 region, f32 an inner ratio
//!       [2] mesh      'gfbcol', u32 0x14120500, u32 count, triangles of 0x48 bytes: three corners of
//!                     four f32s (x y z w), a normal, +0x40 s32 region, +0x44 three u8 weights
//!       [3]           where the camera stops scrolling, its place only: not read
//!     a/1/1/4 file 0                an 'FR' pack: section 6 the zones' defaults, a table as [0]
//!                                   (Ultra Sun's a/1/1/5, its eight cameras Sun's)
//!     a zone's row                  +0x3d u8 its default's index there
//! ```
//!
//! Every area's file parses in both ROMs, the slowest in 15 ms, so an area is read as P first asks
//! for it (`Cameras`).
//!
//! A circle's weight is its distance from the centre over its radius, from its inner ratio out; a
//! triangle's, its corners' weights blended where the player stands. The highest priority wins, on a
//! tie the region nearest the player's height. The record's yaw plus 180 degrees is the angle the
//! pad's up is turned by (`camera.ANGLE`): a yaw of 0 looks north.
//!
//! Not predicted, and None: a Hold, whose camera stays put and looks at a point or the player (none
//! in Route 1 or Hau'oli City), an easing not seen, and a region a transition swaps for another as
//! it is entered from a third (no area dumped has one). Scenes, the Poké Finder and Festival Plaza
//! take the camera from the regions; what they do is not in the data.

use crate::core::SyncRefCell;
use std::path::PathBuf;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, s32, u32};
use crate::core::rom::{Rom, pack_with, unpacked};
use crate::games::common::garc::garc_files;
use crate::games::sm::field::walls::{TRIANGLE, mesh};
use crate::games::sm::field::zones::{AreaFiles, SunZones};
use crate::games::sm::layout_of;
use crate::py::{self, Error, Kind, Result};

/// An area's file of camera regions in the event archive, counted from its events.
pub const CAMERA_FILE: i64 = 10;
/// The section of the resident pack (`VersionLayout.resident`) holding the zones' default
/// cameras.
pub const DEFAULTS: i64 = 6;
/// A zone row's u8 index of its default camera.
pub const ROW_DEFAULT: i64 = 0x3D;
/// Record kinds: a yaw, a yaw blended between two by the region's weight, a camera held still.
pub const FOLLOW: i64 = 0;
pub const BLEND: i64 = 1;
pub const HOLD: i64 = 2;
/// A record's bytes, by the table it is in.
pub const SIZES: [i64; 4] = [0x60, 0x88, 0x44, 0x44];
pub const RECORDS_FROM: i64 = 0x1C;
pub const CAMERA_AT: i64 = 0x14;
pub const SECOND_AT: i64 = 0x38;
pub const EASE_AT: i64 = 0x5C;
/// The yaw's place in a camera's parameters: offset x y z, then rotation x and y.
pub const YAW: i64 = 0x10;
/// A camera's flag, past its parameters, that the zone's default is used instead.
pub const DEFAULT_FLAG: i64 = 0x20;
pub const CIRCLE: i64 = 0x18;
pub const CIRCLES_FROM: i64 = 0x0C;
pub const TRIANGLES_FROM: i64 = 0x08;
pub const REGION: i64 = 0x40;
/// A triangle's region (s32) and its three weights (u8), past what `walls.mesh` reads.
pub const WEIGHTS: i64 = 0x44;
pub const EVEN: i64 = 0;
pub const SINE: i64 = 3;
/// A triangle's region where it is in none.
pub const NONE: i64 = -1;

/// The middle of Megalo Tower, x and z alike, which its camera circles (`circling`).
pub const MIDDLE: f64 = 2100.0;

/// An event work's value, or None where it is not read.
pub type Works<'a> = &'a dyn Fn(i64) -> Result<Option<i64>>;

/// A camera record: the yaw it looks at, in degrees, or None for the zone's default.
///
/// `View(kind, priority, work, value, yaw)` is `View::new(kind, priority, work, value, yaw)`.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub kind: i64,
    pub priority: i64,
    pub work: i64,
    pub value: i64,
    pub yaw: Option<f64>,
    /// A blend's yaw at a weight of 1.
    pub to: Option<f64>,
    pub ease: i64,
}

impl View {
    /// A view with no second yaw, eased evenly: Python's defaults.
    pub fn new(kind: i64, priority: i64, work: i64, value: i64, yaw: Option<f64>) -> View {
        View {
            kind,
            priority,
            work,
            value,
            yaw,
            to: None,
            ease: EVEN,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Circle {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub radius: f64,
    pub region: i64,
    pub inner: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Triangle {
    pub corners: Vec<(f64, f64, f64)>,
    pub region: i64,
    pub weights: (i64, i64, i64),
}

/// An area's camera regions; the zones' default cameras are `Cameras`'.
#[derive(Debug, Clone, PartialEq)]
pub struct Regions {
    pub views: Vec<View>,
    pub circles: Vec<Circle>,
    pub triangles: Vec<Triangle>,
}

impl Regions {
    /// An area's camera file, unpacked. A RomError where it is not one.
    pub fn parse(data: &[u8]) -> Result<Regions> {
        let read = || -> Result<Regions> {
            let sections = pack_with(data, b"BG", 3)?;
            Ok(Regions {
                views: views(&sections[0])?,
                circles: circles(&sections[1])?,
                triangles: triangles(&sections[2])?,
            })
        };
        match read() {
            Err(error) if error.is(Kind::StructError) || error.is(Kind::IndexError) => Err(
                Error::new(Kind::RomError, format!("a camera file: {}", error.message)),
            ),
            other => other,
        }
    }

    /// The angle up is turned by at the world's (x, z), in radians as `camera.ANGLE` reads,
    /// `height` choosing between regions of one priority; the zone's `default` under none.
    /// None where it cannot be told: a Hold, an unknown easing, a work not read.
    pub fn angle(
        &self,
        x: f64,
        z: f64,
        height: Option<f64>,
        works: Works,
        default: Option<&View>,
    ) -> Result<Option<f64>> {
        let mut best: Option<(i64, f64, usize, f64)> = None;
        for (region, weight, y) in self.under(x, z)? {
            if !(0 <= region && region < self.views.len() as i64) {
                continue;
            }
            let view = &self.views[region as usize];
            if view.work != 0 {
                let Some(held) = works(view.work)? else {
                    return Ok(None);
                };
                if held != view.value {
                    continue;
                }
            }
            let apart = match height {
                Some(height) => (y - height).abs(),
                None => 0.0,
            };
            // Python's `(view.priority, -apart) > (best[0], -best[1])`.
            if best.is_none_or(|best| {
                view.priority > best.0 || (view.priority == best.0 && -apart > -best.1)
            }) {
                best = Some((view.priority, apart, region as usize, weight));
            }
        }
        let (view, weight) = match best {
            None => (default, 0.0),
            Some(best) => (Some(&self.views[best.2]), best.3),
        };
        let Some(view) = view else {
            return Ok(None);
        };
        Ok(match yaw(view, weight, default) {
            None => None,
            Some(yaw) => Some(radians(yaw)?),
        })
    }

    /// (region, weight, height) for every shape over the world's (x, z).
    fn under(&self, x: f64, z: f64) -> Result<Vec<(i64, f64, f64)>> {
        let mut found: Vec<(i64, f64, f64)> = Vec::new();
        for triangle in &self.triangles {
            let [(x0, y0, z0), (x1, y1, z1), (x2, y2, z2)] = triangle.corners[..] else {
                unreachable!("a triangle has three corners")
            };
            let area = (z1 - z2) * (x0 - x2) + (x2 - x1) * (z0 - z2);
            if area == 0.0 || triangle.region == NONE {
                continue;
            }
            let a = ((z1 - z2) * (x - x2) + (x2 - x1) * (z - z2)) / area;
            let b = ((z2 - z0) * (x - x2) + (x0 - x2) * (z - z2)) / area;
            let c = 1.0 - a - b;
            if least(least(a, b), c) < -1e-6 {
                continue;
            }
            let (w0, w1, w2) = triangle.weights;
            let weight = least(
                most((a * w0 as f64 + b * w1 as f64 + c * w2 as f64) / 255.0, 0.0),
                1.0,
            );
            found.push((triangle.region, weight, a * y0 + b * y1 + c * y2));
        }
        for circle in &self.circles {
            let apart = py::hypot(x - circle.x, z - circle.z);
            if circle.radius <= 0.0 || apart > circle.radius {
                continue;
            }
            let mut weight = apart / circle.radius;
            if circle.inner != 0.0 {
                weight = if weight <= circle.inner {
                    0.0
                } else {
                    // The weight is at most 1 unless the radius is a NaN, and only then can an
                    // inner ratio of 1 divide by zero, which Python raises.
                    let rest = 1.0 - circle.inner;
                    if rest == 0.0 {
                        return Err(Error::new(
                            Kind::ZeroDivisionError,
                            "float division by zero",
                        ));
                    }
                    (weight - circle.inner) / rest
                };
            }
            found.push((circle.region, weight, circle.y));
        }
        Ok(found)
    }
}

/// `min(a, b)` of floats: `a` unless `b` is strictly less, so a NaN goes where Python puts it.
fn least(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// `max(a, b)` of floats: `a` unless `b` is strictly greater.
fn most(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// The angle up is turned by at the world's (x, z) on Megalo Tower's way up, in radians as
/// `camera.ANGLE` reads: along the circle round the tower's middle, the way that climbs.
pub fn circling(x: f64, z: f64) -> Result<f64> {
    remainder(
        (x - MIDDLE).atan2(z - MIDDLE) + std::f64::consts::PI / 2.0,
        std::f64::consts::TAU,
    )
}

/// `area`'s camera regions. A RomError where the ROM has none for it.
pub fn load(rom: &Rom, area: i64) -> Result<Regions> {
    let files = AreaFiles::of(rom)?;
    let Some(data) = files.read(area, CAMERA_FILE)? else {
        return Err(Error::new(
            Kind::RomError,
            format!("{} has no camera file for area {area}", files.archive),
        ));
    };
    Regions::parse(&data)
}

/// The zones' default cameras, by the index a zone's row gives (`Cameras.default`).
pub fn defaults(rom: &Rom) -> Result<Vec<View>> {
    let files = garc_files(&rom.read(layout_of(rom.title_id).resident)?)?;
    let Some(first) = files.first() else {
        return Err(Error::index("list index out of range"));
    };
    let resident = unpacked(first)?;
    let sections = pack_with(&resident, py::slice(&resident, 0, 2), DEFAULTS + 1)?;
    views(&sections[DEFAULTS as usize])
}

/// What a field reader asks of `Cameras`: a test hands its own, as Python's casts a stand-in.
pub trait CameraSource: Send + Sync {
    /// The zone whose camera circles (`circling`), or None.
    fn circled(&self) -> Option<i64>;
    /// The save's event works some regions count on (`Cameras.works`).
    fn works(&self, number: i64) -> Result<Option<i64>>;
    /// `area`'s regions, or None where the ROM has none for it.
    fn regions(&self, area: i64) -> Result<Option<Arc<Regions>>>;
    /// `zone`'s default camera, by its row in the zone table (`ROW_DEFAULT`).
    fn default(&self, zones: &SunZones, zone: i64) -> Option<View>;
}

/// Every area's camera regions, read from the ROM by its path the first time the area is
/// asked for and kept, the zones' defaults, and the save's event works some regions count on.
pub struct Cameras {
    /// The zone whose camera circles (`circling`), or None.
    circled: Option<i64>,
    path: PathBuf,
    table: Vec<View>,
    pub works: Arc<dyn Fn(i64) -> Result<Option<i64>> + Send + Sync>,
    areas: SyncRefCell<IndexMap<i64, Option<Arc<Regions>>>>,
}

impl Cameras {
    pub fn new(
        path: PathBuf,
        table: Vec<View>,
        works: Arc<dyn Fn(i64) -> Result<Option<i64>> + Send + Sync>,
        circled: Option<i64>,
    ) -> Cameras {
        Cameras {
            circled,
            path,
            table,
            works,
            areas: SyncRefCell::new(IndexMap::new()),
        }
    }

    /// The defaults are read now: a RomError where the ROM has none.
    pub fn from_rom(
        image: &Rom,
        works: Arc<dyn Fn(i64) -> Result<Option<i64>> + Send + Sync>,
    ) -> Result<Cameras> {
        Ok(Cameras::new(
            image.path.clone(),
            defaults(image)?,
            works,
            layout_of(image.title_id).circled,
        ))
    }
}

impl CameraSource for Cameras {
    fn circled(&self) -> Option<i64> {
        self.circled
    }

    fn works(&self, number: i64) -> Result<Option<i64>> {
        (self.works)(number)
    }

    fn regions(&self, area: i64) -> Result<Option<Arc<Regions>>> {
        if !self.areas.borrow().contains_key(&area) {
            let found = match Rom::new(&self.path).and_then(|image| load(&image, area)) {
                Ok(regions) => Some(Arc::new(regions)),
                Err(error) if error.is(Kind::RomError) || error.is(Kind::OsError) => None,
                Err(error) => return Err(error),
            };
            self.areas.borrow_mut().insert(area, found);
        }
        Ok(self.areas.borrow()[&area].clone())
    }

    fn default(&self, zones: &SunZones, zone: i64) -> Option<View> {
        default_of(zones.row(zone, ROW_DEFAULT, 1), &self.table)
    }
}

/// The default camera a zone's row gives by its index into `table`, or None.
pub fn default_of(index: Option<i64>, table: &[View]) -> Option<View> {
    match index {
        Some(index) if index < table.len() as i64 => Some(table[index as usize].clone()),
        _ => None,
    }
}

/// A table of camera records, in the order their regions number them.
pub fn views(data: &[u8]) -> Result<Vec<View>> {
    if u32(data, 0)? != 1 {
        return Err(Error::new(Kind::RomError, "not a table of camera records"));
    }
    need(data, 8, 16)?;
    let counts = [
        u32(data, 8)?,
        u32(data, 12)?,
        u32(data, 16)?,
        u32(data, 20)?,
    ];
    let mut found: Vec<View> = Vec::new();
    let mut at = RECORDS_FROM;
    for (table, count) in counts.into_iter().enumerate() {
        for _ in 0..count {
            found.push(view(py::slice(data, at, at + SIZES[table]))?);
            at += SIZES[table];
        }
    }
    Ok(found)
}

fn view(record: &[u8]) -> Result<View> {
    need(record, 0, 20)?;
    let (kind, priority, work, value) = (
        u32(record, 0)?,
        u32(record, 8)?,
        u32(record, 12)?,
        u32(record, 16)?,
    );
    if kind != FOLLOW && kind != BLEND {
        return Ok(View::new(kind, priority, work, value, None));
    }

    let yaw = |at: i64| -> Result<Option<f64>> {
        if u32(record, at + DEFAULT_FLAG)? != 0 {
            return Ok(None);
        }
        Ok(Some(f32(record, at + YAW)?))
    };

    if kind == FOLLOW {
        return Ok(View::new(kind, priority, work, value, yaw(CAMERA_AT)?));
    }
    Ok(View {
        yaw: yaw(CAMERA_AT)?,
        to: yaw(SECOND_AT)?,
        ease: u32(record, EASE_AT)?,
        ..View::new(kind, priority, work, value, None)
    })
}

/// The view's yaw in degrees at a region's `weight`, its zone's `default` where it says.
fn yaw(view: &View, weight: f64, default: Option<&View>) -> Option<f64> {
    let fallback = default.and_then(|default| default.yaw);
    let first = view.yaw.or(fallback);
    if view.kind == FOLLOW {
        return first;
    }
    if view.kind != BLEND || !(view.ease == EVEN || view.ease == SINE) {
        return None;
    }
    let second = view.to.or(fallback);
    let (Some(first), Some(second)) = (first, second) else {
        return None;
    };
    let eased = if view.ease == EVEN {
        weight
    } else {
        (1.0 - (std::f64::consts::PI * weight).cos()) / 2.0
    };
    Some(first + (second - first) * eased)
}

/// A record's yaw as the angle up is turned by: 180 degrees on, between -pi and pi.
fn radians(yaw: f64) -> Result<f64> {
    remainder((yaw + 180.0).to_radians(), std::f64::consts::TAU)
}

/// Python's `math.remainder`, as CPython's `m_remainder` makes it: `x` less the multiple of `y`
/// nearest it, halves to even, and the ValueError Python raises for an infinite `x`. Here `y` is
/// a full turn, never 0.
///
/// `py` has no `remainder`; a private helper meanwhile, as `docs/porting.md` says, as
/// `gen6::subscreen::super_training`'s is.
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

fn circles(data: &[u8]) -> Result<Vec<Circle>> {
    let count = u32(data, 8)?;
    let mut found: Vec<Circle> = Vec::new();
    for i in 0..count {
        let at = CIRCLES_FROM + CIRCLE * i;
        need(data, at, CIRCLE)?;
        found.push(Circle {
            x: f32(data, at)?,
            y: f32(data, at + 4)?,
            z: f32(data, at + 8)?,
            radius: f32(data, at + 12)?,
            region: u32(data, at + 16)?,
            inner: f32(data, at + 20)?,
        });
    }
    Ok(found)
}

fn triangles(data: &[u8]) -> Result<Vec<Triangle>> {
    let mut found: Vec<Triangle> = Vec::new();
    for (i, triangle) in mesh(data)?.into_iter().enumerate() {
        let at = TRIANGLES_FROM + TRIANGLE * i as i64;
        let region = s32(data, at + REGION)?;
        let weights = py::slice(data, at + WEIGHTS, at + WEIGHTS + 3);
        let &[w0, w1, w2] = weights else {
            return Err(Error::new(
                Kind::ValueError,
                format!(
                    "not enough values to unpack (expected 3, got {})",
                    weights.len()
                ),
            ));
        };
        found.push(Triangle {
            corners: triangle.corners.to_vec(),
            region,
            weights: (w0 as i64, w1 as i64, w2 as i64),
        });
    }
    Ok(found)
}

/// Python's `struct.unpack_from` of `size` bytes at once, raising as it does where they are not
/// all there: its message names the whole run, not the first number short.
#[track_caller]
fn need(blob: &[u8], offset: i64, size: i64) -> Result<()> {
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
