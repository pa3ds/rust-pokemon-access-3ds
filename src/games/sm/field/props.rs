//! Sun's props: what stands still on the field, each a shape round a place, a box or a cylinder, in
//! one of the field's collision groups, and the cells each closes (`reader`; spike 118, spike 325).
//!
//! ```text
//! StaticActor
//!     +0x0c the collision group it is in (`PROP_SCENE`), +0x20 whether the game's collision
//!           takes it (`PROP_ACTIVE`), +0x28 -> its shape, +0x30 f32 x, +0x38 z
//! BoxShape, CylinderShape
//!     +0x04 f32 x, +0x0c z: the shape's offset from its actor's place; a box's two axes from
//!           +0x10 and its halves from +0x28, a cylinder's radius at +0x10
//! ```
//!
//! Bound by:
//! - ADR-0035: every read is to the byte; a prop is solid only in a scene the player's model is
//!   walked against (`PUSHED_BACK`).

use std::collections::HashSet;
use std::rc::Rc;

use indexmap::{IndexMap, IndexSet};

use crate::core::binary::{self, f32, u32};
use crate::core::pathfind::{self, Cell};
use crate::games::sm::field::camera::turned;
use crate::games::sm::field::lattice::{Body, CELL, cell_of};
use crate::games::sm::field::walls::Point;
use crate::games::sm::field::zones::Record;
use crate::py::{self, Result};

pub const PROP: &str = "11StaticActor";
pub const BOX: &str = "8BoxShape";
/// The collision's objects for what stands still on the field: a prop's body, a box or a
/// cylinder, round a place. The floor and the walls are the ROM's (`walls`); a flower pot, a
/// pillar or a tree is one of these, and wider than the record its thing is read by (sun_5.ctm).
pub const CYLINDER: &str = "13CylinderShape";
/// The collision's group the prop is in, the root it hangs from in its scene (`PUSHED_BACK`),
/// zero while it is in none: the people's bodies and the flower pots are one, the ranges they are
/// talked to from another, warps' lines another (`Props.closed`). The shapes round two people
/// nobody sees were in none, and the player walked through one of them (sun_5.ctm): someone whose
/// shapes are in none is not listed (`Props.left`).
pub const PROP_SCENE: i64 = 0x0C;
/// Whether the game's collision takes the prop: 1 as it is made, 0 once the game puts it out
/// without taking it from its group. A rock a ride breaks keeps its body in the bodies' group, put
/// out, until the field is next loaded, and Tauros had run through four of them still listed
/// (sun_tauros_charge, spike 339). Read of a rock's body alone (`Props.read`): props of a group the
/// player is not pushed back by, in the cells Route 1's two trainers stand in, are put out and back
/// as the player walks, and what the game means by it there is not measured.
pub const PROP_ACTIVE: i64 = 0x20;
/// Where a move model keeps the collision scenes it is pushed back by, each walked against with
/// an actor of the model's own, as `FieldMoveModel::GetHitCntFromOshikaeshiScene` asks them (both
/// decompiles): its +0x74 to +0xb4 are a table of the field's `CollisionSceneDefault`s, and these
/// six the ones it walks against. A scene's +0x0c is the root its standing actors hang from, the
/// props' group, and +0x10 the root of the moving ones'. Live over sun_house_to_iki_town (spike 325,
/// 2026-12-03), the player's +0x78 held the group of the people's bodies and the flower pots, and
/// none of the six the props' other groups.
pub const PUSHED_BACK: [i64; 6] = [0x74, 0x78, 0x7C, 0x9C, 0xB0, 0xB4];
pub const SCENE_ROOT: i64 = 0x0C;
pub const PROP_SHAPE: i64 = 0x28;
pub const PROP_X: i64 = 0x30;
pub const PROP_Y: i64 = 0x34;
pub const PROP_Z: i64 = 0x38;
pub const PROP_HEAD: i64 = 0x3C;
/// A shape's offset from its actor's place: x at +0x04, z at +0x0c.
pub const SHAPE_X: i64 = 0x04;
pub const SHAPE_Z: i64 = 0x0C;
/// A box's two axes on the ground, each x, y, z: along its width, then its depth.
pub const BOX_AXES: i64 = 0x10;
/// Half the box's width and half its depth, along its axes, then half its height.
pub const BOX_HALVES: i64 = 0x28;
pub const BOX_HEAD: i64 = 0x34;
pub const CYLINDER_RADIUS: i64 = 0x10;
pub const CYLINDER_HEAD: i64 = 0x18;
/// The most cells one prop may close: a shape bigger than a room is not a prop.
pub const PROP_CELLS: i64 = 400;
/// World units a body's cylinder may be from the person it is round and be theirs.
pub const SAME_PLACE: f64 = 5.0;

/// A prop's shape in a collision group: the group, its actor's place, its class (`BOX` or
/// `CYLINDER`) and its own bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub group: i64,
    pub x: f64,
    pub z: f64,
    pub kind: String,
    pub data: Vec<u8>,
}

impl Shape {
    /// Whether the shape's actor stands at (x, z), as a person's body stands at them.
    pub fn near(&self, x: f64, z: f64) -> bool {
        (self.x - x).abs() < SAME_PLACE && (self.z - z).abs() < SAME_PLACE
    }

    /// The cells within `margin`, half a cell, of the shape, as the walls' cells are closed
    /// (`walls`), or None for one that is not a number or is bigger than a room. Python's
    /// `margin` defaults to `CELL / 2`.
    pub fn cells(&self, margin: f64) -> Result<Option<IndexSet<Cell>>> {
        if self.kind == BOX {
            return box_cells(self.x, self.z, &self.data, margin);
        }
        cylinder_cells(self.x, self.z, &self.data, margin)
    }

    /// The shape as the lattice walks round it, whose numbers `cells` has found finite.
    pub fn body(&self) -> Result<Body> {
        let (ox, oz) = (f32(&self.data, SHAPE_X)?, f32(&self.data, SHAPE_Z)?);
        if self.kind == BOX {
            let (axes, halves) = r#box(&self.data)?;
            return Ok(Body {
                axes: Some(axes),
                halves,
                ..Body::new(self.x + ox, self.z + oz, 0.0)
            });
        }
        Ok(Body::new(
            self.x + ox,
            self.z + oz,
            f32(&self.data, CYLINDER_RADIUS)?,
        ))
    }
}

/// The field reader's `_read`: these bytes, or None where they are not all where Sun keeps its
/// objects.
pub type Read = Rc<dyn Fn(i64, i64) -> Result<Option<Vec<u8>>>>;
/// The field reader's `_fetch`: `size` bytes from each of these starts in one burst, where the
/// memory can.
pub type Fetch = Rc<dyn Fn(&[i64], i64) -> Result<()>>;
/// The field reader's `_class`: the class an address was built as.
pub type ClassOf = Rc<dyn Fn(i64) -> Result<Option<String>>>;

/// What `Props.closed` gives: the cells closed, each solid prop's shape with its cell, and the
/// cells of those a rock closes, each with its rock's model.
pub type Closed = (IndexSet<Cell>, Vec<(Body, Cell)>, IndexMap<Cell, i64>);

/// The props a sweep found, and their shapes in the collision groups as last read.
pub struct Props {
    read: Read,
    fetch: Fetch,
    class: ClassOf,
    head: i64,
    /// The props a sweep found, checked for their class before each is read.
    pub found: Vec<i64>,
    /// Where the props in no collision group stand, as `read` last read them.
    loose: Vec<Point>,
    /// The groups of the scenes the player is pushed back by, as `read` last read them
    /// (`PUSHED_BACK`). A set only tested.
    solid: HashSet<i64>,
}

impl Props {
    /// `read`, `fetch` and `class_of` are the field reader's, which read only where Sun keeps
    /// its objects; `head` is a move model's size from its start to where it stands.
    pub fn new(read: Read, fetch: Fetch, class_of: ClassOf, head: i64) -> Props {
        Props {
            read,
            fetch,
            class: class_of,
            head,
            found: Vec::new(),
            loose: Vec::new(),
            solid: HashSet::new(),
        }
    }

    /// Every prop's shape in a group, and the groups `player`'s model is pushed back by. But
    /// for the body of one of `rocks` the game has put out (`PROP_ACTIVE`), a rock broken, and of
    /// a boulder in a hole, at its model's place, one of `dropped`: it stays in the bodies' group
    /// 296 under the floor, and P stopped at a hole the player had filled (sun_machamp_shove).
    /// Read all the same, so that what is read of the field is the same whether one is. Python's
    /// `rocks` and `dropped` default to none.
    pub fn read(
        &mut self,
        player: i64,
        rocks: &[&Record],
        dropped: &[(f64, f64, f64)],
    ) -> Result<Vec<Shape>> {
        let head = (self.read)(player, self.head)?;
        let mut scenes: Vec<i64> = Vec::new();
        if let Some(head) = &head {
            for at in PUSHED_BACK {
                let scene = u32(head, at)?;
                if scene != 0 {
                    scenes.push(scene);
                }
            }
        }
        (self.fetch)(&scenes, SCENE_ROOT + 4)?;
        let mut solid: HashSet<i64> = HashSet::new();
        for &scene in &scenes {
            if let Some(root) = (self.read)(scene, SCENE_ROOT + 4)? {
                solid.insert(u32(&root, SCENE_ROOT)?);
            }
        }
        self.solid = solid;
        let mut shapes: Vec<Shape> = Vec::new();
        self.loose.clear();
        for prop in self.found.clone() {
            if (self.class)(prop)?.as_deref() != Some(PROP) {
                continue;
            }
            let Some(head) = (self.read)(prop, PROP_HEAD)? else {
                continue;
            };
            let (x, z) = (f32(&head, PROP_X)?, f32(&head, PROP_Z)?);
            let group = u32(&head, PROP_SCENE)?;
            if group == 0 {
                self.loose.push((x, z));
                continue;
            }
            let shape = u32(&head, PROP_SHAPE)?;
            if shape == 0 {
                continue;
            }
            let kind = (self.class)(shape)?;
            let size = match kind.as_deref() {
                Some(BOX) => Some(BOX_HEAD),
                Some(CYLINDER) => Some(CYLINDER_HEAD),
                _ => None,
            };
            let data = match size {
                None => None,
                Some(size) => (self.read)(shape, size)?,
            };
            if head[PROP_ACTIVE as usize] == 0
                && rocks
                    .iter()
                    .any(|rock| (rock.x - x).abs() < SAME_PLACE && (rock.z - z).abs() < SAME_PLACE)
            {
                continue;
            }
            if !dropped.is_empty() {
                let y = f32(&head, PROP_Y)?;
                let near = |place: &(f64, f64, f64)| {
                    py::dist([x, y, z], [place.0, place.1, place.2]) < SAME_PLACE
                };
                if dropped.iter().any(near) {
                    continue;
                }
            }
            if let (Some(kind), Some(data)) = (kind, data) {
                shapes.push(Shape {
                    group,
                    x,
                    z,
                    kind,
                    data,
                });
            }
        }
        Ok(shapes)
    }

    /// The cells a solid prop's body stands in: those whose centre is less than half a cell
    /// from its box or its cylinder, as the walls' cells are closed (`walls`), but for a prop
    /// round the player's own cell, `standing`, which cannot be solid to them; each solid
    /// prop's shape, with the cell its centre is in, as the lattice walks round it; and those of
    /// the cells closed that a prop round one of `rocks` closes (`rock_cells`), each with the
    /// model its rock is drawn as, which says the ride that breaks it. Of `shapes`, as `read`
    /// read them.
    ///
    /// A prop is solid when it is in a scene the player's model is pushed back by, as the game
    /// walks it (`PUSHED_BACK`): the people's bodies and the flower pots. The other groups hold
    /// the range a person is talked to from, the lines of warps, the camera's boxes, and a box
    /// 950 units long across Route 1 that the player had walked into to start Kukui's scene:
    /// taken as solid, they walled the player in at their own door and sent them round Route 1
    /// to get home (sun_6.ctm, 2026-09-26). Until 2026-12-03 the bodies' group was learnt from
    /// a cylinder where a drawn person stood, and until someone was drawn no prop was solid.
    ///
    /// A shape of no size is solid to nobody, in the bodies' group though it is: the panels and
    /// the spin tiles of Team Rocket's Castle have one at their middle, where a panel puts the
    /// player down and leaves them standing (us_episode_rr_part1).
    pub fn closed(&self, standing: Cell, rocks: &[&Record], shapes: &[Shape]) -> Result<Closed> {
        let mut closed: IndexSet<Cell> = IndexSet::new();
        let mut bodies: Vec<(Body, Cell)> = Vec::new();
        for shape in shapes {
            if !self.solid.contains(&shape.group) {
                continue;
            }
            let Some(cells) = shape.cells(CELL / 2.0)? else {
                continue;
            };
            if cells.len() as i64 > PROP_CELLS {
                continue;
            }
            let body = shape.body()?;
            if body.reach() == 0.0 {
                continue;
            }
            if !cells.contains(&standing) {
                closed.extend(cells);
            }
            let at = cell_of((body.x, body.z))?;
            bodies.push((body, at));
        }
        let mut broken: IndexMap<Cell, i64> = IndexMap::new();
        for record in rocks {
            for cell in self.rock_cells(record.x, record.z, shapes)? {
                if closed.contains(&cell) {
                    broken.insert(cell, record.code);
                }
            }
        }
        Ok((closed, bodies, broken))
    }

    /// The cells closed by the solid prop round a rock's place (x, z), none where none
    /// stands there: as `closed` closes them.
    pub fn rock_cells(&self, x: f64, z: f64, shapes: &[Shape]) -> Result<IndexSet<Cell>> {
        for shape in shapes {
            if self.solid.contains(&shape.group) && shape.near(x, z) {
                let cells = shape.cells(CELL / 2.0)?;
                if let Some(cells) = cells
                    && !cells.is_empty()
                    && cells.len() as i64 <= PROP_CELLS
                {
                    return Ok(cells);
                }
            }
        }
        Ok(IndexSet::new())
    }

    /// Whether someone drawn at (x, z) has left the field: their shapes, their body and the
    /// range they are talked to from, are still round them but in no collision group. Kukui
    /// walks off after his catching lesson as the screen fades; his model stayed drawn where he
    /// stopped, and the player walked through his cell (sun_10.ctm, 2026-11-26). Someone whose
    /// shapes no sweep has found yet is still there.
    pub fn left(&self, x: f64, z: f64, shapes: &[Shape]) -> bool {
        let near = |sx: f64, sz: f64| (sx - x).abs() < SAME_PLACE && (sz - z).abs() < SAME_PLACE;
        self.loose.iter().any(|&(sx, sz)| near(sx, sz))
            && !shapes.iter().any(|shape| shape.near(x, z))
    }

    /// Where someone standing at (x, z) is talked to from, each cell turned by the camera's
    /// `turn`: the cells of the range the game gives them, a shape round them in a group of its
    /// own beside the bodies', facing any way, and each cell beside it with the way to face into
    /// it. The lottery clerk's in Festival Plaza reaches over her stall's counter, and the game
    /// spoke to her from (65, 99) facing east, its first cell (66, 99) (spike 318); a Pokémon
    /// Center nurse's reaches over hers to the cell before it, and the game spoke to her there
    /// (us_cafe). A range is a cylinder, or where they have none a box: the café's Old man's runs
    /// along his counter, deeper than any cylinder reaches over (us_cafe). None where no range
    /// is known.
    pub fn talked_from(
        &self,
        x: f64,
        z: f64,
        shapes: &[Shape],
        turn: i64,
    ) -> Result<Vec<(Cell, Option<&'static str>)>> {
        if self.solid.is_empty() {
            return Ok(Vec::new());
        }
        // Python's `{CYLINDER: [], BOX: []}`.
        let mut cylinders: Vec<IndexSet<Cell>> = Vec::new();
        let mut boxes: Vec<IndexSet<Cell>> = Vec::new();
        for shape in shapes {
            if self.solid.contains(&shape.group)
                || (shape.kind != CYLINDER && shape.kind != BOX)
                || !shape.near(x, z)
            {
                continue;
            }
            let cells = shape.cells(0.0)?;
            if let Some(cells) = cells
                && !cells.is_empty()
                && cells.len() as i64 <= PROP_CELLS
            {
                if shape.kind == CYLINDER {
                    cylinders.push(cells);
                } else {
                    boxes.push(cells);
                }
            }
        }
        let found = if cylinders.is_empty() {
            boxes
        } else {
            cylinders
        };
        // `max(found, key=len)`: the first of the largest.
        let Some(largest) = found
            .iter()
            .fold(None, |best: Option<&IndexSet<Cell>>, cells| match best {
                Some(best) if cells.len() <= best.len() => Some(best),
                _ => Some(cells),
            })
        else {
            return Ok(Vec::new());
        };
        let talk: HashSet<Cell> = largest.iter().map(|&cell| turned(cell, turn)).collect();
        let mut beside: Vec<(Cell, &'static str)> = Vec::new();
        for cell in &talk {
            for (direction, (dx, dz)) in pathfind::STEPS {
                let next = (cell.0 - dx, cell.1 - dz);
                if !talk.contains(&next) {
                    beside.push((next, direction));
                }
            }
        }
        beside.sort();
        beside.dedup();
        let mut cells: Vec<Cell> = talk.into_iter().collect();
        cells.sort();
        let mut out: Vec<(Cell, Option<&'static str>)> = beside
            .into_iter()
            .map(|(cell, direction)| (cell, Some(direction)))
            .collect();
        out.extend(cells.into_iter().map(|cell| (cell, None)));
        Ok(out)
    }
}

/// A box's two axes on the ground and half its width and depth along them.
fn r#box(data: &[u8]) -> Result<((Point, Point), Point)> {
    let (width, depth) = (BOX_AXES, BOX_AXES + 12);
    Ok((
        (
            (f32(data, width)?, f32(data, width + 8)?),
            (f32(data, depth)?, f32(data, depth + 8)?),
        ),
        (f32(data, BOX_HALVES)?, f32(data, BOX_HALVES + 4)?),
    ))
}

/// A little-endian f32 each four bytes of what `struct.unpack_from` took, as the floats they are.
fn floats(raw: &[u8]) -> Vec<f64> {
    raw.as_chunks::<4>()
        .0
        .iter()
        .map(|word| f32::from_le_bytes(*word) as f64)
        .collect()
}

/// The cells within `margin` of a box shape round (x, z), or None for one that is not a
/// number.
fn box_cells(x: f64, z: f64, data: &[u8], margin: f64) -> Result<Option<IndexSet<Cell>>> {
    if !floats(&binary::take::<48>(data, SHAPE_X)?)
        .iter()
        .all(|value| value.is_finite())
    {
        return Ok(None);
    }
    let (cx, cz) = (x + f32(data, SHAPE_X)?, z + f32(data, SHAPE_Z)?);
    let (axes, (half_width, half_depth)) = r#box(data)?;
    let axes = [axes.0, axes.1];
    let halves = [half_width + margin, half_depth + margin];
    let reach = py::hypot(halves[0], halves[1]);
    if reach > CELL * PROP_CELLS as f64 {
        return Ok(None);
    }
    let mut out: IndexSet<Cell> = IndexSet::new();
    let (low, high) = (
        py::floor((cx - reach) / CELL)?,
        py::floor((cx + reach) / CELL)?,
    );
    for gx in low..=high {
        let (low, high) = (
            py::floor((cz - reach) / CELL)?,
            py::floor((cz + reach) / CELL)?,
        );
        for gz in low..=high {
            let (dx, dz) = ((gx as f64 + 0.5) * CELL - cx, (gz as f64 + 0.5) * CELL - cz);
            if axes
                .iter()
                .zip(halves.iter())
                .all(|(&(ax, az), &half)| (dx * ax + dz * az).abs() < half)
            {
                out.insert((gx, gz));
            }
        }
    }
    Ok(Some(out))
}

/// The cells within `margin` of a cylinder shape round (x, z), or None for one that is not a
/// number or wider than a room.
fn cylinder_cells(x: f64, z: f64, data: &[u8], margin: f64) -> Result<Option<IndexSet<Cell>>> {
    let (ox, oz, radius) = (
        f32(data, SHAPE_X)?,
        f32(data, SHAPE_Z)?,
        f32(data, CYLINDER_RADIUS)?,
    );
    if !(ox.is_finite() && oz.is_finite() && radius.is_finite()) || radius > CELL * 20.0 {
        return Ok(None);
    }
    let (cx, cz, reach) = (x + ox, z + oz, radius + margin);
    let mut out: IndexSet<Cell> = IndexSet::new();
    let (low, high) = (
        py::floor((cx - reach) / CELL)?,
        py::floor((cx + reach) / CELL)?,
    );
    for gx in low..=high {
        let (low, high) = (
            py::floor((cz - reach) / CELL)?,
            py::floor((cz + reach) / CELL)?,
        );
        for gz in low..=high {
            if py::hypot((gx as f64 + 0.5) * CELL - cx, (gz as f64 + 0.5) * CELL - cz) < reach {
                out.insert((gx, gz));
            }
        }
    }
    Ok(Some(out))
}
