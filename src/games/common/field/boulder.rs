//! Big boulders pushed out of the way: which to push, and where each stands after every push.
//!
//! A boulder is several cells across, and a push moves the whole of it: a cell in gen 6, where the
//! player steps up after it, and a square of its puzzle in Sun, the player walking behind it. Taken
//! for a point, or for gone once walked into, it was left where it shut the way it was pushed to
//! open. So a way through boulders is found in two searches. `Boulders.plan` looks for the pushes,
//! over where every boulder stands and what the player can walk to between them; the ground's own
//! search then finds the way that makes them, in that order, every other boulder a wall where it
//! stands by then (`Pushing`, a traversal: GLOSSARY).
//!
//! Bound by:
//! - ADR-0006: a kind of traversal is a module of its own and a line of `ground.TRAVERSALS`.
//! - ADR-0024: Shift and P pushes a boulder only where no way goes round them all, with the fewest
//!   pushes that open one.

use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::pathfind::{self, Box, Cell, Kept, State, Step};
use crate::games::common::field::ground::Ground;
use crate::games::common::field::traversal::Traversal;
use crate::py::{Error, PySet, Result};

/// The cells a big boulder stands in.
///
/// Python's is a `frozenset`, whose order reaches nothing but which of a boulder's cells `fit`
/// asks of first, where a `PySet` keeps it.
pub type Boulder = BTreeSet<Cell>;
/// Where every boulder no hole holds stands at one time.
pub type Layout = BTreeSet<Boulder>;

/// Layouts a plan looks at before it gives up.
pub const PLANS: i64 = 4_000;

/// The cells `steps` cells on `way` from each of `cells`.
pub fn moved<'a>(
    cells: impl IntoIterator<Item = &'a Cell>,
    way: &str,
    steps: i64,
) -> Result<Boulder> {
    let (dx, dz) = pathfind::step_of(way)?;
    Ok(cells
        .into_iter()
        .map(|&(x, z)| (x + dx * steps, z + dz * steps))
        .collect())
}

/// The cells a boulder is pushed `way` from, `out` cells off its side: the middle two of the
/// side, both of them for a boulder two cells across. Sun's boulders are six across, and one was
/// not pushed from a cell off its middle (the findings, spike 351). Python's `out` defaults to 1.
pub fn pushed_from(boulder: &Boulder, way: &str, out: i64) -> Result<Vec<Cell>> {
    let behind = moved(boulder, way, -1)?;
    let side: Vec<Cell> = behind.difference(boulder).copied().collect();
    let middle = match side.len() {
        0 => &side[..],
        n => &side[(n - 1) / 2..n / 2 + 1],
    };
    Ok(moved(middle, way, 1 - out)?.into_iter().collect())
}

/// Where the boulders stand at one point of a way, and the push the way makes next: a search's
/// state, the same object all along the way between two pushes.
///
/// A search's state here is of ints (`pathfind::State`), and has where this comes among the
/// pushes planned in its place (`Pushing`); a step of a way has both (`Step.standing`). Python
/// compares two by which object they are, and orders them by `done`, as those places do.
#[derive(Debug)]
pub struct Standing {
    /// How many pushes the way has made.
    pub done: i64,
    pub boulders: Layout,
    /// The cells no step goes into: the boulders', and those of the holes none fills.
    pub shut: HashSet<Cell>,
    /// The boulder the next push moves, as it stands now; none after the last push.
    pub boulder: Boulder,
    pub way: &'static str,
    /// Where they stand after it.
    pub after: Option<Arc<Standing>>,
}

impl PartialEq for Standing {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Standing {
    /// The one `step` holds (`Step.standing`).
    pub fn of(step: &Step) -> Option<Arc<Standing>> {
        step.standing.clone()?.0.downcast().ok()
    }

    /// This as a step holds it.
    pub fn kept(self: Arc<Self>) -> Kept {
        Kept(self)
    }

    /// `Standing(0, boulders, shut)`.
    fn still(boulders: Layout, shut: HashSet<Cell>) -> Arc<Standing> {
        Arc::new(Standing {
            done: 0,
            boulders,
            shut,
            boulder: Boulder::new(),
            way: "",
            after: None,
        })
    }
}

/// `holes.union(*standing)`.
fn union<'a>(
    holes: &HashSet<Cell>,
    standing: impl IntoIterator<Item = &'a Boulder>,
) -> HashSet<Cell> {
    let mut out = holes.clone();
    for one in standing {
        out.extend(one);
    }
    out
}

/// The big boulders on a ground as they stand now, and where a push can take one.
#[derive(Debug, Clone, PartialEq)]
pub struct Boulders {
    /// Each boulder no hole holds.
    pub standing: Vec<Boulder>,
    /// The cells of the holes none fills yet: a boulder wholly in one drops, and is floor.
    pub holes: HashSet<Cell>,
    /// The cells a boulder can stand in, a puzzle's own squares; None for wherever the player can
    /// stand on dry ground.
    pub floor: Option<HashSet<Cell>>,
    /// How many cells a push moves a boulder.
    pub stride: i64,
    /// How many cells off a boulder's side the player stands to push it (`pushed_from`).
    pub out: i64,
    /// Whether one is on its way from one place to the next now, so none is where a way has it.
    pub moving: bool,
    /// The pushes a way over this ground makes, from the boulders as they stand now (`plan`);
    /// None for a way round them all.
    pub planned: Option<Arc<Standing>>,
}

/// Python's `NO_BOULDERS`, `Boulders()`.
impl Default for Boulders {
    fn default() -> Self {
        Boulders {
            standing: Vec::new(),
            holes: HashSet::new(),
            floor: None,
            stride: 1,
            out: 1,
            moving: false,
            planned: None,
        }
    }
}

impl Boulders {
    pub fn layout(&self) -> Layout {
        self.standing.iter().cloned().collect()
    }

    /// These less the one standing in any of `boulder`'s cells, which no push is to move, nor
    /// to move another into.
    pub fn without(&self, boulder: &HashSet<Cell>) -> Boulders {
        Boulders {
            standing: self
                .standing
                .iter()
                .filter(|one| !one.iter().any(|cell| boulder.contains(cell)))
                .cloned()
                .collect(),
            floor: self
                .floor
                .as_ref()
                .map(|floor| floor.difference(boulder).copied().collect()),
            ..self.clone()
        }
    }

    /// Where they stand with no push to make.
    pub fn now(&self) -> Arc<Standing> {
        Standing::still(self.layout(), union(&self.holes, &self.standing))
    }

    /// These with none in anybody's way and no push to make, for the way there would be.
    pub fn walked_through(&self) -> Boulders {
        Boulders {
            planned: Some(Standing::still(self.layout(), self.holes.clone())),
            ..self.clone()
        }
    }

    /// The fewest pushes after which the player walks from `start` to one of `goals` over
    /// `ground`, as `Standing`s each with the next, or None where none is found.
    ///
    /// An A* over where the boulders stand and where that lets the player walk, each layout's
    /// cells the bits of one number, so the whole of what a player can reach is a few dozen
    /// shifts of it: the Trick House's ten boulders take 16 pushes to cross, found in 240
    /// layouts. At the least, each boulder between the player and the goals is pushed once.
    ///
    /// ponytail: the pushes are counted and not the steps between them, so of two plans as short
    /// in pushes the longer walk may be taken; and a plan is given up after `PLANS` layouts, a
    /// room pushed into a knot then saying it can't be continued from there. Bound the pushes
    /// left by how far each hole is from a boulder if a room that can be solved is missed.
    pub fn plan(
        &self,
        ground: &Ground,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
    ) -> Result<Option<Arc<Standing>>> {
        let mut room = Room::new(self, ground, start, goals)?;
        let first = room.layout(&room.near)?;
        let reach = room.flood(room.bits([&start])?, &room.shut(&first));
        let Some(left) = room.left(&reach, &first) else {
            return Ok(None);
        };
        // Python's `order`, a count no two entries share, so the heap's order is total.
        let mut order: i64 = 0;
        let mut front: BinaryHeap<Entry> = BinaryHeap::from([Entry {
            key: (left, 0, order),
            at: (first.clone(), reach.clone()),
        }]);
        let mut spent: HashMap<At, i64> = HashMap::from([((first, reach), 0)]);
        let mut came: Came = HashMap::new();
        let mut looked = 0;
        while looked < PLANS {
            let Some(Entry { at, .. }) = front.pop() else {
                break;
            };
            pathfind::check_stopped()?;
            looked += 1;
            if at.1.meets(&room.goals) {
                return room.standings(&came, at, self).map(Some);
            }
            let cost = spent[&at] + 1;
            for (boulder, way, after, stands) in room.pushes(&at.0, &at.1)? {
                let on = room.flood(stands, &room.shut(&after));
                let there = (after, on);
                if spent.get(&there).is_some_and(|&known| cost >= known) {
                    continue;
                }
                let Some(left) = room.left(&there.1, &there.0) else {
                    continue;
                };
                spent.insert(there.clone(), cost);
                came.insert(there.clone(), (at.clone(), boulder, way));
                order += 1;
                front.push(Entry {
                    key: (cost + left, -cost, order),
                    at: there,
                });
            }
        }
        Ok(None)
    }
}

/// Where a plan stands: the boulders, each the cells it stands in, and every cell the player can
/// walk to.
type At = (Vec<Bits>, Bits);
/// Each place in a plan, with the one before it, the boulder pushed there and the way.
type Came = HashMap<At, (At, Bits, &'static str)>;
/// A push (`Room.pushes`): the boulder, the way, the boulders after it, and the cells the player
/// stands in then.
type Push = (Bits, &'static str, Vec<Bits>, Bits);

/// A place in a plan's frontier, popped least first, as `heapq` pops Python's tuples.
struct Entry {
    key: (i64, i64, i64),
    at: At,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Entry {}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        Reverse(self.key).cmp(&Reverse(other.key))
    }
}

/// Cells as the bits of one number, Python's int: its words, the lowest first and the last never
/// zero, so that two numbers are equal where their words are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
struct Bits(Vec<u64>);

impl Ord for Bits {
    /// As the numbers are ordered.
    fn cmp(&self, other: &Self) -> Ordering {
        let long = self.0.len().cmp(&other.0.len());
        long.then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for Bits {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Bits {
    /// The number these words make.
    fn of(mut words: Vec<u64>) -> Bits {
        while words.last() == Some(&0) {
            words.pop();
        }
        Bits(words)
    }

    /// `self == 0`.
    fn none(&self) -> bool {
        self.0.is_empty()
    }

    /// `self |= 1 << place`.
    fn set(&mut self, place: usize) {
        if self.0.len() <= place / 64 {
            self.0.resize(place / 64 + 1, 0);
        }
        self.0[place / 64] |= 1 << (place % 64);
    }

    /// `self |= other`.
    fn add(&mut self, other: &Bits) {
        if self.0.len() < other.0.len() {
            self.0.resize(other.0.len(), 0);
        }
        for (word, more) in self.0.iter_mut().zip(&other.0) {
            *word |= more;
        }
    }

    /// `self & other != 0`.
    fn meets(&self, other: &Bits) -> bool {
        self.0.iter().zip(&other.0).any(|(a, b)| a & b != 0)
    }

    /// `self & other`.
    fn and(&self, other: &Bits) -> Bits {
        Bits::of(self.0.iter().zip(&other.0).map(|(a, b)| a & b).collect())
    }

    /// `self & ~other`.
    fn without(&self, other: &Bits) -> Bits {
        let others = other.0.iter().copied().chain(std::iter::repeat(0));
        Bits::of(self.0.iter().zip(others).map(|(a, b)| a & !b).collect())
    }

    /// `self << by if by > 0 else self >> -by`.
    fn shifted(&self, by: i64) -> Bits {
        let (words, bits) = ((by.unsigned_abs() / 64) as usize, by.unsigned_abs() % 64);
        // What of a word goes over into the one beside it.
        let over = |word: u64, left: bool| match (bits, left) {
            (0, _) => 0,
            (_, true) => word >> (64 - bits),
            (_, false) => word << (64 - bits),
        };
        if by > 0 {
            let mut out = vec![0; self.0.len() + words + 1];
            for (i, &word) in self.0.iter().enumerate() {
                out[i + words] |= word << bits;
                out[i + words + 1] |= over(word, true);
            }
            return Bits::of(out);
        }
        let kept = self.0.get(words..).unwrap_or(&[]);
        Bits::of(
            (0..kept.len())
                .map(|i| kept[i] >> bits | over(kept.get(i + 1).copied().unwrap_or(0), false))
                .collect(),
        )
    }

    /// The place of each bit set, the lowest first.
    fn places(&self) -> impl Iterator<Item = i64> + '_ {
        self.0.iter().enumerate().flat_map(|(i, &word)| {
            (0..64)
                .filter(move |bit| word >> bit & 1 != 0)
                .map(move |bit| i as i64 * 64 + bit)
        })
    }
}

/// What a plan asks of one ground, its cells the bits of a number: every move the ground has
/// with no boulder on it and every hole filled, and the boulders laid over that.
struct Room<'a> {
    boulders: &'a Boulders,
    bare: Ground,
    /// The boulders standing in the box a way is looked for in: the rest are in nobody's way,
    /// and have no bits.
    near: Vec<Boulder>,
    /// The box and the whole of each of those: no boulder is pushed out of it.
    span: Box,
    west: i64,
    north: i64,
    wide: i64,
    /// Each move of the ground's by how far it shifts a cell's bit, with the cells it is
    /// taken from.
    steps: Vec<(i64, Bits)>,
    goals: Bits,
    holes: Bits,
    fits: HashMap<Bits, bool>,
    sides: HashMap<(Bits, &'static str), (Bits, Bits)>,
}

impl<'a> Room<'a> {
    fn new(
        boulders: &'a Boulders,
        ground: &Ground,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
    ) -> Result<Room<'a>> {
        let bare = Ground {
            boulders: Arc::new(Boulders::default()),
            shoves: IndexMap::new(),
            filled: ground.filled.union(&boulders.holes).copied().collect(),
            standing: match &ground.search {
                None => ground.standing.clone(),
                Some(search) => search.stood(&ground.standing),
            },
            ..ground.clone()
        };
        let r#box = ground.r#box(start, goals.keys().copied())?;
        let near: Vec<Boulder> = boulders
            .standing
            .iter()
            .filter(|one| one.iter().any(|&cell| r#box.holds(cell)))
            .cloned()
            .collect();
        let mut corners = vec![(r#box.west, r#box.north), (r#box.east, r#box.south)];
        corners.extend(near.iter().flatten());
        let span = Box::around(corners, 0)?;
        // Wide enough that the player behind one, or where a push would take it, is on its own row.
        let pad = boulders.stride + 1;
        let mut room = Room {
            boulders,
            bare,
            near,
            span,
            west: span.west - pad,
            north: span.north - pad,
            wide: span.east - span.west + 1 + 2 * pad,
            steps: Vec::new(),
            goals: Bits::default(),
            holes: Bits::default(),
            fits: HashMap::new(),
            sides: HashMap::new(),
        };
        let steps = room.moves(r#box, start, goals)?;
        room.steps = steps
            .into_iter()
            .map(|((dx, dz), cells)| (dz * room.wide + dx, cells))
            .collect();
        room.goals = room.bits(goals.keys())?;
        room.holes = room.bits(boulders.holes.iter().filter(|&&cell| span.holds(cell)))?;
        Ok(room)
    }

    /// Every move of the bare ground's from a cell walked to from `start`, by how far it goes,
    /// with the cells it is taken from: the loop of Python's `__init__`.
    fn moves(
        &self,
        r#box: Box,
        start: Cell,
        goals: &IndexMap<Cell, Option<&'static str>>,
    ) -> Result<IndexMap<Cell, Bits>> {
        let bare = &self.bare;
        let walked: RefCell<HashMap<Cell, bool>> = RefCell::new(HashMap::new());
        let can_walk = |cell: Cell| -> Result<bool> {
            let known = walked.borrow().get(&cell).copied();
            if let Some(known) = known {
                return Ok(known);
            }
            let open = r#box.holds(cell) && (goals.contains_key(&cell) || bare.passable(cell)?);
            walked.borrow_mut().insert(cell, open);
            Ok(open)
        };
        let mut steps: IndexMap<Cell, Bits> = IndexMap::new();
        let (mut seen, mut todo) = (HashSet::from([start]), vec![start]);
        let mut next = 0;
        while let Some(&cell) = todo.get(next) {
            next += 1;
            pathfind::moves(
                cell,
                &can_walk,
                &r#box,
                &|cell| bare.ledge(cell),
                &|cell| bare.over(cell),
                &|cell, step| bare.walks(cell, step),
                &|_cell| Ok(None),
                &|cell, step| bare.slants(cell, step),
                "",
                &mut |_way, to, _cells| {
                    let taken = steps.entry((to.0 - cell.0, to.1 - cell.1)).or_default();
                    taken.set(self.place(cell)?);
                    if seen.insert(to) {
                        todo.push(to);
                    }
                    Ok(())
                },
            )?;
        }
        Ok(steps)
    }

    /// Where a cell's bit is, Python's `bit` being the number with that one set; one before the
    /// first cell of all raises, as a shift by less than none does.
    fn place(&self, cell: Cell) -> Result<usize> {
        usize::try_from((cell.1 - self.north) * self.wide + cell.0 - self.west)
            .map_err(|_| Error::value("negative shift count"))
    }

    /// Python's `_bits`.
    fn bits<'b>(&self, cells: impl IntoIterator<Item = &'b Cell>) -> Result<Bits> {
        let mut out = Bits::default();
        for &cell in cells {
            out.set(self.place(cell)?);
        }
        Ok(out)
    }

    /// Python's `_cells`, in the order its `frozenset` of them is in.
    fn cells(&self, bits: &Bits) -> Vec<Cell> {
        let out = PySet::of(bits.places().map(|place| {
            (
                place % self.wide + self.west,
                place / self.wide + self.north,
            )
        }));
        out.copy().iter().collect()
    }

    fn layout(&self, boulders: &[Boulder]) -> Result<Vec<Bits>> {
        let mut out: Vec<Bits> = boulders
            .iter()
            .map(|one| self.bits(one))
            .collect::<Result<_>>()?;
        out.sort();
        Ok(out)
    }

    /// The boulders no hole holds, and the cells of those one does. A hole holds one: the next
    /// pushed onto it stands there, as on any floor.
    fn standing(&self, layout: &[Bits]) -> (Vec<Bits>, Bits) {
        let mut standing: Vec<Bits> = Vec::new();
        let mut filled = Bits::default();
        for boulder in layout {
            if !boulder.without(&self.holes).none() || boulder.meets(&filled) {
                standing.push(boulder.clone());
            } else {
                filled.add(boulder);
            }
        }
        (standing, filled)
    }

    /// The cells no step goes into: the boulders' but those in holes, and the holes left.
    fn shut(&self, layout: &[Bits]) -> Bits {
        let (standing, filled) = self.standing(layout);
        let mut shut = self.holes.without(&filled);
        for boulder in &standing {
            shut.add(boulder);
        }
        shut
    }

    /// Every cell the player walks to from those in `reach`, none of `shut`.
    fn flood(&self, mut reach: Bits, shut: &Bits) -> Bits {
        loop {
            let mut grown = reach.clone();
            for (by, cells) in &self.steps {
                let taken = grown.and(cells);
                grown.add(&taken.shifted(*by).without(shut));
            }
            if grown == reach {
                return reach;
            }
            reach = grown;
        }
    }

    /// The fewest pushes that could bring the player from `reach` to a goal: one for each
    /// boulder in the way, the holes taken for floor, and one where only a hole is in it. None
    /// where a goal is not reached with every boulder gone.
    fn left(&self, reach: &Bits, layout: &[Bits]) -> Option<i64> {
        if reach.meets(&self.goals) {
            return Some(0);
        }
        let (mut standing, _filled) = self.standing(layout);
        let mut reach = reach.clone();
        let mut crossed = 0;
        loop {
            let mut shut = Bits::default();
            for boulder in &standing {
                shut.add(boulder);
            }
            reach = self.flood(reach, &shut);
            if reach.meets(&self.goals) {
                return Some(crossed.max(1));
            }
            let mut beside = Bits::default();
            for (by, cells) in &self.steps {
                beside.add(&reach.and(cells).shifted(*by));
            }
            let before = standing.len();
            standing.retain(|boulder| !boulder.meets(&beside));
            if standing.len() == before {
                return None;
            }
            crossed += 1;
        }
    }

    /// Each push the player makes from `reach`: the boulder, the way, the boulders after it
    /// and the cells the player stands in then, stepped up after the one pushed. A boulder moves
    /// where everything it moves into is floor or a hole, and none other stands there (spike
    /// 202); not where the player would step onto a hole it lay half over.
    fn pushes(&mut self, layout: &[Bits], reach: &Bits) -> Result<Vec<Push>> {
        let (standing, _filled) = self.standing(layout);
        let mut out: Vec<Push> = Vec::new();
        for boulder in &standing {
            let mut others = Bits::default();
            for other in &standing {
                if other != boulder {
                    others.add(other);
                }
            }
            let mut rest = layout.to_vec();
            let own = rest.iter().position(|one| one == boulder);
            rest.remove(own.expect("it is one of the layout's"));
            for (way, (dx, dz)) in pathfind::STEPS {
                let asked = (boulder.clone(), way);
                if !self.sides.contains_key(&asked) {
                    let found = self.side(boulder, way)?;
                    self.sides.insert(asked.clone(), found);
                }
                let (side, after) = self.sides[&asked].clone();
                let stands = side.and(reach);
                if stands.none() || after.meets(&others) || !self.fit(&after)? {
                    continue;
                }
                let by = (dz * self.wide + dx) * self.boulders.stride;
                let mut then = rest.clone();
                then.push(after);
                then.sort();
                let on = stands.shifted(by).without(&self.shut(&then));
                if !on.none() {
                    out.push((boulder.clone(), way, then, on));
                }
            }
        }
        Ok(out)
    }

    /// The cells a boulder is pushed `way` from, and those it moves to.
    fn side(&self, boulder: &Bits, way: &str) -> Result<(Bits, Bits)> {
        let cells: Boulder = self.cells(boulder).into_iter().collect();
        Ok((
            self.bits(&pushed_from(&cells, way, self.boulders.out)?)?,
            self.bits(&moved(&cells, way, self.boulders.stride)?)?,
        ))
    }

    /// Whether a boulder can stand where `boulder` has it, nothing but another in its way.
    fn fit(&mut self, boulder: &Bits) -> Result<bool> {
        if let Some(&known) = self.fits.get(boulder) {
            return Ok(known);
        }
        let mut fits = true;
        for cell in self.cells(boulder) {
            fits = self.span.holds(cell)
                && match &self.boulders.floor {
                    None => self.bare.open(cell)? && !self.bare.water(cell, None)?,
                    Some(floor) => floor.contains(&cell),
                };
            if !fits {
                break;
            }
        }
        self.fits.insert(boulder.clone(), fits);
        Ok(fits)
    }

    /// The plan ending in `end`, from its first layout on.
    fn standings(&self, came: &Came, mut end: At, boulders: &Boulders) -> Result<Arc<Standing>> {
        let mut pushes: Vec<(Boulder, &'static str)> = Vec::new();
        while let Some((before, boulder, way)) = came.get(&end) {
            pushes.push((self.cells(boulder).into_iter().collect(), way));
            end = before.clone();
        }
        pushes.reverse();
        let (mut standing, mut holes) = (boulders.layout(), boulders.holes.clone());
        // Where they stand before each push, and after the last.
        let mut stages = vec![(standing.clone(), holes.clone())];
        for (boulder, way) in &pushes {
            let to = moved(boulder, way, boulders.stride)?;
            standing.remove(boulder);
            if to.iter().all(|cell| holes.contains(cell)) {
                holes.retain(|cell| !to.contains(cell));
            } else {
                standing.insert(to);
            }
            stages.push((standing.clone(), holes.clone()));
        }
        let mut done = pushes.len() as i64;
        pushes.push((Boulder::new(), ""));
        let mut after: Option<Arc<Standing>> = None;
        for ((standing, holes), (boulder, way)) in stages.into_iter().zip(pushes).rev() {
            after = Some(Arc::new(Standing {
                done,
                shut: union(&holes, &standing),
                boulders: standing,
                boulder,
                way,
                after,
            }));
            done -= 1;
        }
        Ok(after.expect("the first layout is one"))
    }
}

/// A ground's big boulders, walls but for the one the way pushes next (`Boulders.planned`): its
/// state is where they all stand (`Standing`).
///
/// Here its state is the place of that among `stages`, Python's `first` and each after it.
pub struct Pushing {
    stages: Vec<Arc<Standing>>,
}

impl Pushing {
    pub fn on(ground: &Ground) -> Option<Arc<dyn Traversal>> {
        if !ground.hm || ground.boulders.standing.is_empty() {
            return None;
        }
        let planned = ground.boulders.planned.clone();
        let mut stages = Vec::new();
        let mut next = Some(planned.unwrap_or_else(|| ground.boulders.now()));
        while let Some(stage) = next {
            next = stage.after.clone();
            stages.push(stage);
        }
        Some(Arc::new(Pushing { stages }))
    }
}

impl Traversal for Pushing {
    fn start(&self, _ground: &Ground, _cell: Cell, _floor: i64) -> Result<State> {
        Ok(vec![0])
    }

    /// Where they stand after the step: as they did where it walks into none, the next push
    /// made where it walks into that boulder the way it is pushed, and None for any other.
    fn step(
        &self,
        _ground: &Ground,
        state: &[i64],
        cell: Cell,
        step: Cell,
        _floor: i64,
    ) -> Result<Option<State>> {
        let at = &self.stages[state[0] as usize];
        if !at.shut.contains(&step) {
            return Ok(Some(state.to_vec()));
        }
        let pushed = match &at.after {
            Some(after) if at.boulder.contains(&step) => {
                !after.shut.contains(&step) && pathfind::towards(cell, step) == at.way
            }
            _ => false,
        };
        Ok(pushed.then(|| vec![state[0] + 1]))
    }

    fn standing(&self, state: &[i64]) -> Option<Arc<Standing>> {
        self.stages.get(state[0] as usize).cloned()
    }
}
