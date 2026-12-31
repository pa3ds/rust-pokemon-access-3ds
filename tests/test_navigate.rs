//! Navigation tests: the keys walking a fake map's list, and what each press says.

use std::cell::{Cell as Slot, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use crate::core::SyncCell;
use crate::core::config::Navigation;
use crate::core::keys::{SHIFT_DOWN, SHIFT_UP, key_name};
use crate::core::names::Names;
use crate::core::pathfind::{self, Cell, Leg, nearest};
use crate::core::speech::{Backend, Category, Speech, default_interrupts};
use crate::core::{azahar, keyfile};
use crate::games::common::field::boulder::Boulders;
use crate::games::common::field::chunk::{ANY_FLOOR, BLOCKED, CHUNK, Chunk, Floor, KIND_SHIFT};
use crate::games::common::field::climb::Walls;
use crate::games::common::field::cross::Hops;
use crate::games::common::field::grind::GrindRails;
use crate::games::common::field::ground::{
    CUT, Grid, Ground, IceRoom, NO_ZONE, Of, ROCK_SMASH, STRENGTH, SURF, Search, StepWords,
    WATERFALL, Word, ZoneOf,
};
use crate::games::common::field::guide::{FieldSource, Guidance, Place, rest, round};
use crate::games::common::field::keys::{
    BERRIES, BERRY_PICKER, CATEGORY_NEXT, CATEGORY_PREVIOUS, COORDINATES, DEFAULT_BINDINGS,
    DEFAULT_CONTEXTS, DIRECTION, EAST, ENEMY_SIDE, ITEM_COORDINATES, ITEM_NEXT, ITEM_PREVIOUS,
    ITEM_READ, LIST, MODE_TOGGLE, NORTH, OUR_SIDE, PATH_NEXT, PATH_PREVIOUS, PATHFIND, PATHFIND_HM,
    PATHFIND_OFF, POKEMON, RENAME, RENAME_SPEAKER, REPEAT, SOUTH, TOUCH, WEST, bound_keys,
    context_keys,
};
use crate::games::common::field::navigate::{
    DoorSign, LeadsTo, Navigator, Options, Part, Sides, Street,
};
use crate::games::common::field::pasture::dismounts;
use crate::games::common::field::rotating::RotatingDoor;
use crate::games::common::field::things::{
    CameraSettling, Circling, FURNITURE_SOURCE, Field, Interactable, LeanAt, TRIGGER_SOURCE,
    WARP_SOURCE, place_source,
};
use crate::games::common::field::vines::{End, Vines};
use crate::games::common::touch::{DRAG, ROW_NEXT, ROW_PREVIOUS, TAP};
use crate::games::gen6::field::landform::{Landform, gen6};
use crate::games::oras::{self, BIG_BOULDER, BUSH, CRACKED_BOULDER};
use crate::games::xy;
use crate::py::{self, Result};

/// Python's `Recorder`: what it was given to say, and whether each was said interrupting. The
/// shared `fake_speech::Recorder` keeps the text alone.
#[derive(Default)]
pub(crate) struct Recorder {
    spoken: RefCell<Vec<(String, bool)>>,
}

impl Backend for Recorder {
    fn speak(&self, text: &str, interrupt: bool) {
        self.spoken.borrow_mut().push((text.to_string(), interrupt));
    }

    fn braille(&self, _text: &str) {}
}

/// Petalburg Woods' ledges, jumped south in omega_ruby_ledges.ctm (spike 126).
const SOUTH_LEDGE: i64 = 0x75020021;
/// Jagged Pass's bumpy slopes, hopped up on the Acro Bike (omega_ruby_bike-jagged2.ctm,
/// spike 159).
const BUMPY: i64 = 0x6F000021;
/// Route 119's rails by the way each beam runs, walled (spikes 159 and 267).
const RAILS: [(&str, i64); 2] = [(pathfind::EAST, 0x6E000021), (pathfind::NORTH, 0x6D000021)];
/// Route 109's sea (omega_ruby_surf.ctm, spike 136).
const SEA: i64 = 0x3D1A0006;
/// Route 122's strip of shore, jumped over getting on the water and off (spike 162).
const SHORE: i64 = 0x40180023;
/// Ever Grande City's waterfall, climbed north (omega_ruby_waterfall.ctm, spike 170).
const FALLS: i64 = 0x3F180003;
/// Jagged Pass's sandy slopes, ridden up north on the Mach Bike (omega_ruby_bike.ctm, spike 158).
const SOUTH_SLOPE: i64 = 0x6C000020;
/// Route 132's current, which carried the player west (movie43, spike 208).
const WEST_CURRENT: i64 = 0x951A0002;
/// A jumping stone in X's Route 8 mud pit, hopped onto two cells at a time (x_route-8-3.ctm,
/// spike 235).
const STONE: i64 = 0x92000021;
/// Where the hops onto the stones start and end, at the pit's edge.
const LAUNCH: i64 = 0x93000020;
/// X's Route 9's spiky ground, blocked, crossed only riding a Rhyhorn (x_route_9_rhyhorn, spike
/// 238).
const SPIKY: i64 = 0x32000025;
/// The flat ground between the spikes and plain ground, where the Rhyhorn is got on and off.
const FLAT: i64 = 0x31000020;
/// The Rhyhorn's character, waiting on flat ground to be ridden.
const RHYHORN: i64 = 0x100F;
/// Route 9's rocks, `IROCK02`, which the Rhyhorn smashes with A.
const ROCK: i64 = 0x200D;
/// X's Route 17's deep snow, blocked, crossed only riding a Mamoswine (x_route_17_mamoswine,
/// spike 263).
const SNOW: i64 = 0x34007825;
/// The flat ground between the snow and plain ground, where the Mamoswine is got on and off.
const SNOW_FLAT: i64 = 0x33003820;
/// The Mamoswine's character, waiting on flat ground to be ridden.
const MAMOSWINE: i64 = 0x1007;
/// The strips at the foot of the ledges of Y's Route 12's pasture, whose meadow is of
/// `FLAT`'s kind (y_route12_skiddo, spike 332).
const STRIP: i64 = 0x35000020;
/// A ledge going down west, as the pasture's do.
const WEST_LEDGE: i64 = 0x73020021;
/// The Skiddo's character, waiting on the pasture to be ridden.
const SKIDDO: i64 = 0x1008;
/// Y's Frost Cavern's ice, slid on straight and diagonally (zone 0x13b).
const ICY: i64 = 0x91000020;

/// Lysandre Labs' arrow tiles by the way each pushes, open (`0x7N000020`, spike 265): Python's
/// `ARROW_WORDS`.
fn arrow_word(way: &str) -> i64 {
    let (kind, _) = xy::ARROWS
        .iter()
        .find(|(_, pushes)| *pushes == way)
        .expect("an arrow pushes one of the four ways");
    kind << KIND_SHIFT | 0x20
}

/// What the landforms call their steps, as the field reader gives a ground them: Python's
/// `WORDS`.
fn landform_words() -> Vec<Word> {
    let mut forms: Vec<Arc<dyn Landform>> = gen6();
    forms.push(Arc::new(xy::climbing()));
    forms.push(Arc::new(xy::belts()));
    forms
        .into_iter()
        .map(|form| {
            Arc::new(
                move |ground: &Ground, cell, step, floor, words: &StepWords| {
                    form.word(ground, cell, step, floor, words)
                },
            ) as Word
        })
        .collect()
}

/// What `FakeField.ground` is run through before it is handed over: Python's tests replace the
/// method itself, which Rust cannot do to a value behind a trait.
type Edit = Rc<dyn Fn(Ground) -> Ground>;

/// Stands in for the field reader: a fixed list, or none while off the map, over one loaded
/// chunk with `blocked` cells in it, `ledges` dropping south, `sea`, and `slopes` going down
/// south.
struct FakeField {
    r#where: RefCell<Option<Field>>,
    blocked: RefCell<HashSet<Cell>>,
    ledges: HashSet<Cell>,
    sea: HashSet<Cell>,
    slopes: HashSet<Cell>,
    /// Whether an event of the game's holds the player (`held`).
    holding: Slot<bool>,
    /// Cells of the Acro Bike's bumpy slopes, each hopped up north.
    bumpy: RefCell<HashSet<Cell>>,
    /// Cells of the Acro Bike's rails, each with the way its beam runs, north or east.
    rails: RefCell<IndexMap<Cell, &'static str>>,
    shore: RefCell<HashSet<Cell>>,
    /// Cells of a waterfall, each climbed north.
    falls: RefCell<HashSet<Cell>>,
    icy: RefCell<HashSet<Cell>>,
    /// Whether the ice is slid on diagonally too, as in X and Y.
    glides: Slot<bool>,
    /// Cells of a current carrying the player west.
    currents: RefCell<HashSet<Cell>>,
    /// Cells of a conveyor belt, each with the way it carries the player on foot.
    conveyors: RefCell<IndexMap<Cell, &'static str>>,
    /// Cells of Lysandre Labs' arrow tiles, each with the way it pushes the player.
    arrows: RefCell<IndexMap<Cell, &'static str>>,
    /// The belts as they run once `switch` is pressed.
    switched: RefCell<IndexMap<Cell, &'static str>>,
    switch: Slot<Option<Cell>>,
    surfaces: RefCell<IndexMap<Cell, Arc<HashSet<Cell>>>>,
    /// A stacked ground's cells, each with its lower floor's height and its upper's, None where
    /// that floor is closed; no cell, and the ground is not stacked.
    floors: RefCell<IndexMap<Cell, (Option<f64>, Option<f64>)>>,
    /// A cell and one of its floors, open there with no height: its mesh over none of it.
    bare: RefCell<HashSet<(Cell, usize)>>,
    /// A cell and one of its floors that is water there, as the pond under a bridge is.
    wet: RefCell<HashSet<(Cell, usize)>>,
    /// Whether the upper floor is a ramp's, and the streets floors of their own.
    ramp: Slot<bool>,
    /// The player's height on a stacked ground.
    level: Slot<Option<f64>>,
    /// A stacked ground's ladders, each step with the heights it leaves and lands at.
    ladders: RefCell<IndexMap<(Cell, Cell), (f64, f64)>>,
    ice: RefCell<Vec<IceRoom>>,
    stones: RefCell<HashSet<Cell>>,
    launches: RefCell<HashSet<Cell>>,
    spiky: RefCell<HashSet<Cell>>,
    flat: RefCell<HashSet<Cell>>,
    /// Cells of a pasture's meadow, with `strips` at the foot of its `west_ledges`.
    meadow: RefCell<HashSet<Cell>>,
    strips: RefCell<HashSet<Cell>>,
    west_ledges: RefCell<HashSet<Cell>>,
    /// The words of `spiky` and `flat`: Route 9's unless set.
    ridden: Slot<(i64, i64)>,
    walls: RefCell<Arc<Walls>>,
    grinds: RefCell<Arc<GrindRails>>,
    vines: RefCell<Arc<Vines>>,
    /// Steps between open cells a drop apart, as the reader finds them off the ROM's heights.
    cliffs: RefCell<HashSet<(Cell, Cell)>>,
    /// The ROM's ground heights, 0 where none is given; none at all, and none are known.
    heights: RefCell<IndexMap<Cell, f64>>,
    visit: Slot<Option<(i64, i64)>>,
    edit: RefCell<Option<Edit>>,
    /// The matrix's zones, a block at a time, or none.
    grid: RefCell<Option<Grid>>,
    /// The zone a cell is in where there is no grid, as Sun's ground says it.
    zone_of: RefCell<Option<ZoneOf>>,
    /// How many cells short of a way's end the player's body stops them, as a ride's.
    stands_off: Slot<i64>,
}

impl FakeField {
    fn new(
        r#where: Option<Field>,
        blocked: &[Cell],
        ledges: &[Cell],
        sea: &[Cell],
        slopes: &[Cell],
    ) -> Self {
        FakeField {
            r#where: RefCell::new(r#where),
            blocked: RefCell::new(blocked.iter().copied().collect()),
            ledges: ledges.iter().copied().collect(),
            sea: sea.iter().copied().collect(),
            slopes: slopes.iter().copied().collect(),
            holding: Slot::new(false),
            bumpy: RefCell::new(HashSet::new()),
            rails: RefCell::new(IndexMap::new()),
            shore: RefCell::new(HashSet::new()),
            falls: RefCell::new(HashSet::new()),
            icy: RefCell::new(HashSet::new()),
            glides: Slot::new(false),
            currents: RefCell::new(HashSet::new()),
            conveyors: RefCell::new(IndexMap::new()),
            arrows: RefCell::new(IndexMap::new()),
            switched: RefCell::new(IndexMap::new()),
            switch: Slot::new(None),
            surfaces: RefCell::new(IndexMap::new()),
            floors: RefCell::new(IndexMap::new()),
            bare: RefCell::new(HashSet::new()),
            wet: RefCell::new(HashSet::new()),
            ramp: Slot::new(false),
            level: Slot::new(None),
            ladders: RefCell::new(IndexMap::new()),
            ice: RefCell::new(Vec::new()),
            stones: RefCell::new(HashSet::new()),
            launches: RefCell::new(HashSet::new()),
            spiky: RefCell::new(HashSet::new()),
            flat: RefCell::new(HashSet::new()),
            meadow: RefCell::new(HashSet::new()),
            strips: RefCell::new(HashSet::new()),
            west_ledges: RefCell::new(HashSet::new()),
            ridden: Slot::new((SPIKY, FLAT)),
            walls: RefCell::new(Arc::new(Walls::default())),
            grinds: RefCell::new(Arc::new(GrindRails::default())),
            vines: RefCell::new(Arc::new(Vines::default())),
            cliffs: RefCell::new(HashSet::new()),
            heights: RefCell::new(IndexMap::new()),
            visit: Slot::new(Some((0x08D209B8, 0x6))),
            edit: RefCell::new(None),
            grid: RefCell::new(None),
            zone_of: RefCell::new(None),
            stands_off: Slot::new(0),
        }
    }
}

impl FieldSource for FakeField {
    fn visit(&self) -> Option<(i64, i64)> {
        self.visit.get()
    }

    fn poll(&self) -> Result<Option<Field>> {
        let r#where = self.r#where.borrow();
        let Some(r#where) = r#where.as_ref() else {
            return Ok(None);
        };
        Ok(Some(Field {
            interactables: Vec::new(),
            beyond: Vec::new(),
            ..r#where.clone()
        }))
    }

    fn interactables(&self, r#where: &Field) -> Result<Field> {
        let here = self.r#where.borrow();
        let here = here.as_ref().unwrap();
        Ok(Field {
            interactables: here.interactables.clone(),
            beyond: here.beyond.clone(),
            ..r#where.clone()
        })
    }

    fn held(&self) -> Result<bool> {
        Ok(self.holding.get())
    }

    fn ground(&self, r#where: &Field) -> Result<Ground> {
        let origin = (80, 160);
        let cells: Vec<Cell> = (0..CHUNK * CHUNK)
            .map(|i| (origin.0 + i % CHUNK, origin.1 + i / CHUNK))
            .collect();
        let blocked = self.blocked.borrow();
        let bumpy = self.bumpy.borrow();
        let rails = self.rails.borrow();
        let shore = self.shore.borrow();
        let falls = self.falls.borrow();
        let arrows = self.arrows.borrow();
        let currents = self.currents.borrow();
        let stones = self.stones.borrow();
        let icy = self.icy.borrow();
        let launches = self.launches.borrow();
        let spiky = self.spiky.borrow();
        let flat = self.flat.borrow();
        let meadow = self.meadow.borrow();
        let strips = self.strips.borrow();
        let west_ledges = self.west_ledges.borrow();
        let words: Vec<i64> = cells
            .iter()
            .map(|cell| {
                if self.ledges.contains(cell) {
                    SOUTH_LEDGE
                } else if let Some(way) = arrows.get(cell) {
                    arrow_word(way)
                } else if currents.contains(cell) {
                    WEST_CURRENT
                } else if self.sea.contains(cell) {
                    SEA
                } else if self.slopes.contains(cell) {
                    SOUTH_SLOPE
                } else if bumpy.contains(cell) {
                    BUMPY
                } else if let Some(way) = rails.get(cell) {
                    RAILS
                        .iter()
                        .find(|(runs, _)| runs == way)
                        .map(|&(_, word)| word)
                        .expect("a beam runs north or east")
                } else if shore.contains(cell) {
                    SHORE
                } else if falls.contains(cell) {
                    FALLS
                } else if stones.contains(cell) {
                    STONE
                } else if icy.contains(cell) {
                    ICY
                } else if launches.contains(cell) {
                    LAUNCH
                } else if west_ledges.contains(cell) {
                    WEST_LEDGE
                } else if strips.contains(cell) {
                    STRIP
                } else if meadow.contains(cell) {
                    FLAT
                } else if spiky.contains(cell) {
                    self.ridden.get().0
                } else if flat.contains(cell) {
                    self.ridden.get().1
                } else if blocked.contains(cell) {
                    BLOCKED
                } else {
                    0
                }
            })
            .collect();
        let floors = self.floors.borrow();
        if !floors.is_empty() {
            let one = |cell: &Cell, k: usize| {
                let (lower, upper) = floors.get(cell).copied().unwrap_or((None, None));
                if k == 0 { lower } else { upper }
            };
            let stack: Vec<Floor> = (0..2)
                .map(|k| Floor {
                    words: cells
                        .iter()
                        .map(|cell| {
                            if self.wet.borrow().contains(&(*cell, k)) {
                                SEA
                            } else if one(cell, k).is_some()
                                || self.bare.borrow().contains(&(*cell, k))
                            {
                                0
                            } else {
                                BLOCKED
                            }
                        })
                        .collect(),
                    heights: cells.iter().map(|cell| one(cell, k)).collect(),
                    ramp: self.ramp.get() && k == 1,
                })
                .collect();
            // The reader's: each cell on the first floor open there (`mapblock.flat`).
            let words: Vec<i64> = (0..(CHUNK * CHUNK) as usize)
                .map(|i| {
                    stack
                        .iter()
                        .map(|floor| floor.words[i])
                        .find(|word| word & BLOCKED == 0)
                        .unwrap_or(BLOCKED)
                })
                .collect();
            let mut ground = Ground::of(
                r#where,
                Of {
                    chunks: vec![Arc::new(Chunk {
                        floors: stack,
                        ..Chunk::new(origin, words)
                    })],
                    stacked: true,
                    ..Of::default()
                },
            )?;
            ground.level = self.level.get();
            ground.ladders = self.ladders.borrow().clone();
            ground.raised = self.ramp.get();
            ground.vines = self.vines.borrow().clone();
            ground.conveyors = self.conveyors.borrow().clone();
            ground.words = landform_words();
            return Ok(ground);
        }
        let mut ground = Ground::of(
            r#where,
            Of {
                chunks: vec![Arc::new(Chunk::new(origin, words))],
                grid: self.grid.borrow().clone(),
                clears: oras::game().clears.clone(),
                ..Of::default()
            },
        )?;
        ground.ice = self.ice.borrow().clone();
        ground.hops = bumpy
            .iter()
            .map(|&cell| (cell, pathfind::NORTH))
            .collect::<IndexMap<_, _>>();
        ground.rails = rails.clone();
        ground.falls = falls
            .iter()
            .map(|&cell| (cell, pathfind::NORTH))
            .collect::<IndexMap<_, _>>();
        ground.glides = self.glides.get();
        ground.surfaces = self.surfaces.borrow().clone();
        ground.walls = self.walls.borrow().clone();
        ground.cliffs = self
            .cliffs
            .borrow()
            .iter()
            .copied()
            .collect::<IndexSet<_>>();
        let heights = self.heights.borrow().clone();
        ground.ground_height = if heights.is_empty() {
            None
        } else {
            Some(Arc::new(move |cell: Cell| {
                Ok(Some(heights.get(&cell).copied().unwrap_or(0.0)))
            }))
        };
        ground.level = self.level.get();
        ground.grind_rails = self.grinds.borrow().clone();
        ground.conveyors = self.conveyors.borrow().clone();
        ground.switched = self.switched.borrow().clone();
        ground.switch = self.switch.get();
        ground.arrows = if arrows.is_empty() {
            IndexMap::new()
        } else {
            IndexMap::from(xy::ARROWS)
        };
        ground.words = landform_words();
        ground.zone_of = self.zone_of.borrow().clone();
        ground.stands_off = self.stands_off.get();
        if !meadow.is_empty() {
            let skiddo = xy::skiddo();
            let cells: HashSet<Cell> = meadow.union(&strips).copied().collect();
            let off = dismounts(&cells, &|cell| Ok(!ground.passable(cell)?), skiddo.reach)?;
            ground = ground.pastured(
                r#where,
                skiddo.riding(r#where),
                &skiddo.ground,
                &skiddo.mounts,
                skiddo.body,
                Arc::new(off),
            )?;
        } else if !spiky.is_empty() {
            let rides = xy::rides();
            ground = ground.mounted(
                r#where,
                &rides.ground,
                &rides.stops,
                &rides.mounts,
                &rides.smashes,
                rides.body,
            )?;
        }
        let edit = self.edit.borrow().clone();
        Ok(match edit {
            Some(edit) => edit(ground),
            None => ground,
        })
    }
}

/// The town: a door and an edge to the north, a sign, and two people.
fn town() -> Field {
    Field {
        interactables: vec![
            Interactable {
                zone: Some(0xDF),
                source: 0,
                ..Interactable::new("exits", "door", (94, 171))
            },
            Interactable {
                size: (40, 1),
                zone: Some(0x17),
                source: 0x17,
                ..Interactable::new("exits", "edge", (80, 159))
            },
            Interactable {
                source: 0,
                ..Interactable::new("signs", "sign", (97, 171))
            },
            Interactable {
                source: 0x08D1E9A8,
                ..Interactable::new("people", "person", (104, 179))
            },
            Interactable {
                source: 0x08D1F458,
                ..Interactable::new("people", "person", (90, 160))
            },
        ],
        ..Field::new(0x6, (94, 172))
    }
}

/// `navigator`'s arguments, each as the Python defaults it.
pub(crate) struct Want {
    r#where: Option<Field>,
    exits: bool,
    direction: bool,
    blocked: Vec<Cell>,
    ledges: Vec<Cell>,
    sea: Vec<Cell>,
    slopes: Vec<Cell>,
    names: Option<Arc<Names>>,
    leads_to: Option<LeadsTo>,
    street: Option<Street>,
    clock: Arc<dyn Fn() -> f64 + Send + Sync>,
    navigation: Option<Navigation>,
    door_sign: Option<DoorSign>,
    place: Option<Place>,
    part: Option<Part>,
    played: bool,
    working: Option<Rc<dyn Fn()>>,
}

impl Default for Want {
    fn default() -> Self {
        Want {
            r#where: Some(town()),
            exits: false,
            direction: false,
            blocked: Vec::new(),
            ledges: Vec::new(),
            sea: Vec::new(),
            slopes: Vec::new(),
            names: None,
            leads_to: None,
            street: None,
            clock: Arc::new(|| 0.0),
            navigation: None,
            door_sign: None,
            place: None,
            part: None,
            played: false,
            working: None,
        }
    }
}

/// A `Want` on the field the test names.
pub(crate) fn on(r#where: Field) -> Want {
    Want {
        r#where: Some(r#where),
        ..Want::default()
    }
}

/// What `navigator` hands back: the navigator, what it said, what it logged, and the field it
/// reads, which Python's tests reach through `nav._field`.
pub(crate) struct Rig {
    nav: Navigator,
    pub(crate) backend: Rc<Recorder>,
    log: Rc<RefCell<Vec<String>>>,
    field: Rc<FakeField>,
}

impl Rig {
    pub(crate) fn press(&mut self, action: &str) {
        self.nav.press(action).unwrap();
    }

    fn press_key(&mut self, key: &str) {
        self.nav.press_key(key).unwrap();
    }
}

/// A navigator on `where`, moved on to the exits category or into direction mode first if
/// asked, with what those presses said forgotten.
pub(crate) fn navigator(want: Want) -> Rig {
    let backend = Rc::new(Recorder::default());
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let field = Rc::new(FakeField::new(
        want.r#where,
        &want.blocked,
        &want.ledges,
        &want.sea,
        &want.slopes,
    ));
    let lines = log.clone();
    let nav = Navigator::new(
        field.clone(),
        Rc::new(Speech::plain(backend.clone())),
        Rc::new(move |line: &str| lines.borrow_mut().push(line.to_string())),
        Options {
            names: want.names,
            leads_to: want.leads_to,
            street: want.street,
            clock: Some(want.clock),
            navigation: want.navigation,
            door_sign: want.door_sign,
            place: want.place,
            part: want.part,
            played: want.played,
            working: want.working,
            moves: Some(IndexMap::from([
                (SURF, "Surf".to_string()),
                (CUT, "Cut".to_string()),
                (STRENGTH, "Strength".to_string()),
                (ROCK_SMASH, "Rock Smash".to_string()),
                (WATERFALL, "Waterfall".to_string()),
            ])),
            bike: Some("Mach Bike".to_string()),
            ..Options::default()
        },
    );
    let mut rig = Rig {
        nav,
        backend,
        log,
        field,
    };
    if want.exits {
        rig.press(CATEGORY_NEXT);
    }
    if want.direction {
        rig.press(MODE_TOGGLE);
    }
    rig.backend.spoken.borrow_mut().clear();
    rig.log.borrow_mut().clear();
    rig
}

pub(crate) fn said(backend: &Recorder) -> Vec<String> {
    backend
        .spoken
        .borrow()
        .iter()
        .map(|(text, _)| text.clone())
        .collect()
}

/// `said(backend)[-1]`.
fn last(backend: &Recorder) -> String {
    said(backend).pop().unwrap()
}

/// `said(backend)[-count:]`.
fn tail(backend: &Recorder, count: usize) -> Vec<String> {
    let said = said(backend);
    said[said.len() - count..].to_vec()
}

/// `said(backend)[start:]`.
fn from(backend: &Recorder, start: usize) -> Vec<String> {
    said(backend)[start..].to_vec()
}

/// `backend.spoken`, to compare with what was said and how.
fn heard(backend: &Recorder) -> Vec<(String, bool)> {
    backend.spoken.borrow().clone()
}

fn walk_to(rig: &Rig, cell: Cell) {
    let mut slot = rig.field.r#where.borrow_mut();
    let was = slot.as_ref().unwrap();
    *slot = Some(Field {
        cell,
        ..was.clone()
    });
}

/// Walk the player through `cells`, the runtime following each step as it polls.
fn step(rig: &mut Rig, cells: &[Cell]) {
    for &cell in cells {
        walk_to(rig, cell);
        let r#where = rig.field.poll().unwrap().unwrap();
        rig.nav.follow(&r#where).unwrap();
    }
}

fn guidance(rig: &Rig) -> Option<Rc<RefCell<Guidance>>> {
    rig.nav.guide.guidance.clone()
}

/// The cells of the way being walked.
fn path_of(way: &Option<Rc<RefCell<Guidance>>>) -> Vec<Cell> {
    way.as_ref().unwrap().borrow().path.clone()
}

fn cells(xs: std::ops::Range<i64>, z: i64) -> Vec<Cell> {
    xs.map(|x| (x, z)).collect()
}

#[test]
fn test_both_modes_start_on_everything_nearest_first() {
    let mut rig = navigator(Want::default());
    rig.press(ITEM_READ);
    rig.press(ITEM_NEXT);
    assert_eq!(
        said(&rig.backend),
        ["door, 1 of 5, 1 north", "sign, 2 of 5, 3 east 1 north"]
    );
}

/// Players asked that a thing keep its place, to tell which house they had been in by it.
#[test]
fn test_unsorted_the_list_keeps_the_tables_order_as_the_player_walks() {
    let unsorted = Navigation {
        sort_by_distance: false,
        ..Navigation::default()
    };
    let mut rig = navigator(Want {
        navigation: Some(unsorted.clone()),
        ..Want::default()
    });
    walk_to(&rig, (90, 161));
    rig.press(ITEM_READ);
    rig.press(ITEM_NEXT);
    let mut looking = navigator(Want {
        direction: true,
        navigation: Some(unsorted),
        ..Want::default()
    });
    walk_to(&looking, (90, 161));
    looking.press(NORTH);
    let mut heard = said(&rig.backend);
    heard.extend(said(&looking.backend));
    assert_eq!(
        heard,
        [
            "door, 1 of 5, 4 east 10 south",
            "path, 2 of 5, 2 north",
            "person, 1 of 2, 1 north"
        ]
    );
}

/// Asked for: "Nurse, 2 west 1 north, 1 of 9", and a setting for each.
#[test]
fn test_the_place_in_the_list_may_follow_the_way_or_be_left_out() {
    let mut after = navigator(Want {
        navigation: Some(Navigation {
            position_first: false,
            ..Navigation::default()
        }),
        ..Want::default()
    });
    after.press(ITEM_READ);
    let mut without = navigator(Want {
        navigation: Some(Navigation {
            positions: false,
            ..Navigation::default()
        }),
        ..Want::default()
    });
    without.press(ITEM_READ);
    let mut both = said(&after.backend);
    both.extend(said(&without.backend));
    assert_eq!(both, ["door, 1 north, 1 of 5", "door, 1 north"]);
}

/// One of room 0x69's boulders (`boulders`).
fn boulder(
    cell: Cell,
    source: i64,
    index: i64,
    start: Cell,
    pushes: &[(&'static str, bool)],
) -> Interactable {
    Interactable {
        size: (2, 2),
        code: 0x2009,
        source,
        move_model: true,
        record: Some((0x69, index)),
        start: Some(start),
        pushes: Some(pushes.to_vec()),
        ..Interactable::new("obstacles", "object", cell)
    }
}

/// Room 0x69 of Seafloor Cavern partway through movie37 (spike 202): record 5 pushed five east,
/// record 0 half onto the northwest hole, and record 1 against the east wall.
fn boulders() -> Field {
    Field {
        interactables: vec![
            boulder(
                (21, 25),
                0x08D21F18,
                5,
                (16, 25),
                &[("west", false), ("south", false)],
            ),
            boulder(
                (16, 19),
                0x08D1E9A8,
                0,
                (16, 20),
                &[("north", true), ("east", false), ("south", false)],
            ),
            boulder((23, 20), 0x08D1F458, 1, (23, 20), &[]),
        ],
        ..Field::new(0x69, (20, 30))
    }
}

/// What it can do, not what it is doing, and the push that drops it.
#[test]
fn test_a_big_boulder_says_the_ways_it_can_be_pushed_after_the_way_to_it() {
    let mut rig = navigator(on(boulders()));
    rig.press(CATEGORY_NEXT);
    for _ in boulders().interactables {
        rig.press(ITEM_NEXT);
    }
    assert_eq!(
        said(&rig.backend),
        [
            "obstacles, 3",
            "object, 2 of 3, 3 east 9 north, immoveable",
            "object, 3 of 3, 3 west 10 north, moveable north into a hole, east or south",
            "object, 1 of 3, 1 east 4 north, moveable west or south"
        ]
    );
}

/// Which boulders have been pushed, with the way to it as a teleporter's
/// way out is, the place in the list before or after them both; off unless asked for, since the
/// game never shows where one started.
#[test]
fn test_a_big_boulder_pushed_says_how_far_from_its_start_where_asked() {
    let mut first = navigator(Want {
        navigation: Some(Navigation {
            track_boulders: true,
            ..Navigation::default()
        }),
        ..on(boulders())
    });
    first.press(CATEGORY_NEXT);
    first.press(ITEM_READ);
    first.press(ITEM_PREVIOUS);
    first.press(ITEM_PREVIOUS);
    let mut after = navigator(Want {
        navigation: Some(Navigation {
            track_boulders: true,
            position_first: false,
            ..Navigation::default()
        }),
        ..on(boulders())
    });
    after.press(CATEGORY_NEXT);
    after.press(ITEM_READ);
    let mut both = said(&first.backend);
    both.extend(said(&after.backend));
    assert_eq!(
        both,
        [
            "obstacles, 3",
            "object, 1 of 3, 1 east 4 north, moved 5 east, moveable west or south",
            "object, 3 of 3, 3 west 10 north, moved 1 north, moveable north into a hole, east or \
             south",
            "object, 2 of 3, 3 east 9 north, immoveable",
            "obstacles, 3",
            "object, 1 east 4 north, moved 5 east, moveable west or south, 1 of 3"
        ]
    );
}

/// Mauville Hills' second floor: Apt. 13's plate, sign 12, which says only the name its door is
/// called, and Apt. 4's, which says the flat is vacant; and a person whose source is the plate's.
fn hills() -> Field {
    Field {
        interactables: vec![
            Interactable {
                code: 13,
                source: place_source(FURNITURE_SOURCE, 12).unwrap(),
                ..Interactable::new("signs", "sign", (51, 35))
            },
            Interactable {
                code: 4,
                source: place_source(FURNITURE_SOURCE, 3).unwrap(),
                ..Interactable::new("signs", "sign", (60, 35))
            },
            Interactable {
                code: 0x10,
                source: 12,
                move_model: true,
                ..Interactable::new("people", "person", (52, 38))
            },
        ],
        ..Field::new(0x1BE, (50, 40))
    }
}

/// Mauville Hills' doors are named by their plates, and each plate
/// listed beside its door said the name a second time. A person is never taken for one.
#[test]
fn test_a_sign_saying_only_its_doors_name_is_left_out_unless_asked_for() {
    let door_sign: DoorSign = Rc::new(|zone, slot| (zone, slot) == (0x1BE, 12));
    let mut hiding = navigator(Want {
        door_sign: Some(door_sign.clone()),
        ..on(hills())
    });
    hiding.press(CATEGORY_NEXT);
    hiding.press(CATEGORY_NEXT);
    let mut shown = navigator(Want {
        door_sign: Some(door_sign),
        navigation: Some(Navigation {
            hide_door_signs: false,
            ..Navigation::default()
        }),
        ..on(hills())
    });
    shown.press(CATEGORY_NEXT);
    let mut both = said(&hiding.backend);
    both.extend(said(&shown.backend));
    assert_eq!(both, ["interactables, 1", "people, 1", "interactables, 2"]);
}

#[test]
fn test_a_category_is_said_with_how_many_things_are_in_it() {
    let mut rig = navigator(Want::default());
    rig.press(CATEGORY_NEXT);
    rig.press(CATEGORY_NEXT);
    assert_eq!(said(&rig.backend), ["exits, 2", "interactables, 1"]);
}

/// or_secret_base_guild_bug: for the first poll in the Secret Base Guild the game had built
/// its models and not yet hidden the pals of the player's own Secret Base, and the list counted
/// 13, then 9. A key then waits for the next poll, and answers anyway after half a second.
#[test]
fn test_a_key_pressed_before_the_zones_models_are_set_up_waits_for_them() {
    let now = Arc::new(SyncCell::new(0.0));
    let clock = now.clone();
    let settling = || Field {
        settling: true,
        ..town()
    };
    let mut rig = navigator(Want {
        clock: Arc::new(move || clock.get()),
        ..on(settling())
    });
    rig.press(CATEGORY_PREVIOUS);
    assert!(said(&rig.backend).is_empty());
    assert_eq!(rig.nav.held().as_deref(), Some(CATEGORY_PREVIOUS));
    *rig.field.r#where.borrow_mut() = Some(town());
    let held = rig.nav.held().unwrap();
    rig.press(&held);
    assert_eq!(said(&rig.backend), ["people, 2"]);
    assert_eq!(rig.nav.held(), None);
    *rig.field.r#where.borrow_mut() = Some(settling());
    rig.press(CATEGORY_NEXT);
    now.set(0.6);
    rig.press(CATEGORY_NEXT);
    assert_eq!(last(&rig.backend), "all, 5");
    assert_eq!(rig.nav.held(), None);
}

/// A port player: "6 east 20 north, then I go 3 east and that swaps to 5 west and 19 north".
/// P waits while the camera turns, and says the way once it stops, or after a second anyway;
/// other keys do not wait.
#[test]
fn test_p_pressed_as_sun_s_camera_swings_waits_for_it_to_stop() {
    let now = Arc::new(SyncCell::new(0.0));
    let clock = now.clone();
    let settling = CameraSettling(Arc::new(|| Ok(true)));
    let swinging = move || Field {
        camera_settling: Some(settling.clone()),
        ..street()
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        clock: Arc::new(move || clock.get()),
        ..on(swinging())
    });
    rig.press_key("p");
    let held = rig.nav.held();
    assert!(said(&rig.backend).is_empty());
    let held = held.expect("P held");
    *rig.field.r#where.borrow_mut() = Some(street());
    rig.press(&held);
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    *rig.field.r#where.borrow_mut() = Some(swinging());
    rig.press_key("p");
    now.set(1.1);
    rig.press(&held);
    assert_eq!(last(&rig.backend), "5 east, 2 north");
    rig.press(CATEGORY_NEXT);
    assert_eq!(rig.nav.held(), None);
}

#[test]
fn test_empty_categories_are_skipped_either_way() {
    let mut rig = navigator(Want::default());
    rig.press(CATEGORY_PREVIOUS);
    assert_eq!(said(&rig.backend), ["people, 2"]);
    rig.press(CATEGORY_NEXT);
    rig.press(CATEGORY_NEXT);
    assert_eq!(tail(&rig.backend, 2), ["all, 5", "exits, 2"]);
}

#[test]
fn test_items_are_said_with_their_place_nearest_first_and_wrap() {
    let mut rig = navigator(Want {
        exits: true,
        ..Want::default()
    });
    rig.press(ITEM_NEXT);
    rig.press(ITEM_NEXT);
    rig.press(ITEM_PREVIOUS);
    assert_eq!(
        said(&rig.backend),
        [
            "path, 2 of 2, 13 north",
            "door, 1 of 2, 1 north",
            "path, 2 of 2, 13 north"
        ]
    );
}

/// ADR-0042: a thing of another part of the player's place says which, after the way to it,
/// so its compass word is not taken for the way: the door here stands in
/// "the next part", and the edge says nothing more.
#[test]
fn test_a_thing_in_another_part_says_the_part_after_its_bearing() {
    let part: Part = Rc::new(|item: &Interactable, _zone: i64| {
        Ok(if item.kind == "door" {
            Some("the next part".to_string())
        } else {
            None
        })
    });
    let mut rig = navigator(Want {
        exits: true,
        part: Some(part),
        ..Want::default()
    });
    rig.press(ITEM_NEXT);
    rig.press(ITEM_NEXT);
    assert_eq!(
        said(&rig.backend),
        [
            "path, 2 of 2, 13 north",
            "door, 1 of 2, 1 north, the next part"
        ]
    );
}

#[test]
fn test_reading_the_item_again_uses_the_bearing_from_where_the_player_stands() {
    let mut rig = navigator(Want {
        exits: true,
        ..Want::default()
    });
    rig.press(ITEM_READ);
    walk_to(&rig, (94, 180));
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        ["door, 1 of 2, 1 north", "door, 1 of 2, 9 north"]
    );
}

#[test]
fn test_with_nothing_on_the_map_every_key_says_so() {
    let here = town();
    let nothing = Field::new(here.zone, here.cell);
    let mut rig = navigator(on(nothing));
    rig.press(CATEGORY_NEXT);
    rig.press(ITEM_NEXT);
    rig.press(NORTH);
    assert_eq!(
        said(&rig.backend),
        ["nothing here", "nothing here", "nothing north"]
    );
}

#[test]
fn test_off_the_map_there_is_no_map() {
    let mut rig = navigator(Want {
        r#where: None,
        ..Want::default()
    });
    rig.press(ITEM_READ);
    rig.press(NORTH);
    assert_eq!(said(&rig.backend), ["no map", "no map"]);
    assert_eq!(*rig.log.borrow(), ["key: no map", "key: no map"]);
}

#[test]
fn test_c_says_the_players_cell_and_off_the_map_no_map() {
    let mut rig = navigator(Want::default());
    rig.press(COORDINATES);
    walk_to(&rig, (94, 180));
    rig.press(COORDINATES);
    let mut off = navigator(Want {
        r#where: None,
        ..Want::default()
    });
    off.press(COORDINATES);
    assert_eq!(
        [said(&rig.backend), said(&off.backend)].concat(),
        ["x 94, z 172", "x 94, z 180", "no map"]
    );
}

/// The cells of the thing the keys are on, as C says the player's, for
/// picturing the map; an edge 40 cells wide by the cells it spans.
#[test]
fn test_shift_c_says_where_the_chosen_thing_is_by_the_cells_it_spans() {
    let mut rig = navigator(Want {
        exits: true,
        ..Want::default()
    });
    rig.press_key("shift+c");
    rig.press(ITEM_NEXT);
    rig.press_key("shift+c");
    assert_eq!(
        said(&rig.backend),
        [
            "x 94, z 171",
            "path, 2 of 2, 13 north",
            "x 80 to 119, z 159"
        ]
    );
}

/// `[pa3ds.navigation] show_y`: y after x and z, in the game's own units, rounded, for the
/// player and for a thing whose height is read; none where it is not, as for a sign. Last,
/// as length, width and height go.
#[test]
fn test_show_y_says_how_high_the_player_and_the_thing_stand_where_known() {
    let door = Interactable {
        zone: Some(0xDF),
        source: 0,
        height: Some(36.4),
        ..Interactable::new("exits", "door", (94, 171))
    };
    let sign = Interactable {
        source: 0,
        ..Interactable::new("signs", "sign", (97, 171))
    };
    let r#where = Field {
        interactables: vec![door, sign],
        height: Some(20.0),
        ..Field::new(0x6, (94, 172))
    };
    let mut rig = navigator(Want {
        navigation: Some(Navigation {
            show_y: true,
            ..Navigation::default()
        }),
        ..on(r#where)
    });
    rig.press(COORDINATES);
    rig.press_key("shift+c");
    rig.press(ITEM_NEXT);
    rig.press_key("shift+c");
    assert_eq!(
        said(&rig.backend),
        [
            "x 94, z 172, y 20",
            "x 94, z 171, y 36",
            "sign, 2 of 2, 3 east 1 north",
            "x 97, z 171"
        ]
    );
}

/// A thing further above or below the player than it is walked up to from says how far, in
/// the game's units, whatever `show_y` says: an item ball under a cliff was "1 north" alone to a
/// player on top, who could not pick it up. Nearer, or with no height, it
/// says nothing more.
#[test]
fn test_a_thing_more_than_two_cells_above_or_below_says_how_far() {
    let ball = Interactable {
        source: 0x08D1E9A8,
        move_model: true,
        height: Some(6.0),
        ..Interactable::new("items", "item ball", (94, 171))
    };
    let sign = Interactable {
        source: 0,
        ..Interactable::new("signs", "sign", (94, 170))
    };
    let door = Interactable {
        zone: Some(0xDF),
        source: 0,
        height: Some(150.0),
        ..Interactable::new("exits", "door", (97, 171))
    };
    let person = Interactable {
        source: 0x08D1F458,
        move_model: true,
        height: Some(140.0),
        ..Interactable::new("people", "person", (90, 172))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![ball, sign, door, person],
        height: Some(110.0),
        ..Field::new(0x6, (94, 172))
    }));
    rig.press(ITEM_READ);
    for _ in 0..3 {
        rig.press(ITEM_NEXT);
    }
    assert_eq!(
        said(&rig.backend),
        [
            "item ball, 1 of 4, 1 north, 104 below",
            "sign, 2 of 4, 2 north",
            "door, 3 of 4, 3 east 1 north, 40 above",
            "person, 4 of 4, 4 west"
        ]
    );
}

#[test]
fn test_a_key_answer_interrupts() {
    let mut rig = navigator(Want {
        exits: true,
        ..Want::default()
    });
    rig.press(ITEM_READ);
    assert_eq!(
        heard(&rig.backend),
        [("door, 1 of 2, 1 north".to_string(), true)]
    );
    // `Speech(backend)._interrupts` is private to Speech here: a new Speech takes these.
    assert!(default_interrupts().contains(&Category::Key));
}

/// K tracked one person and then, a few steps on, another.
#[test]
fn test_the_chosen_person_stays_chosen_as_walking_reorders_the_list() {
    let mut rig = navigator(Want::default());
    rig.press(CATEGORY_PREVIOUS);
    rig.press(ITEM_NEXT);
    assert_eq!(last(&rig.backend), "person, 2 of 2, 10 east 7 south");
    // Walking towards them makes them the nearest; the list re-sorts, the choice does not move.
    walk_to(&rig, (104, 176));
    rig.press(ITEM_READ);
    assert_eq!(last(&rig.backend), "person, 1 of 2, 3 south");
    rig.press(ITEM_NEXT);
    assert_eq!(last(&rig.backend), "person, 2 of 2, 14 west 16 north");
}

#[test]
fn test_the_selection_is_kept_within_a_list_that_shrank() {
    let mut rig = navigator(Want {
        exits: true,
        ..Want::default()
    });
    rig.press(ITEM_NEXT);
    let here = town();
    walk_to(&rig, here.cell);
    *rig.field.r#where.borrow_mut() = Some(Field {
        interactables: here.interactables[..1].to_vec(),
        ..Field::new(here.zone, here.cell)
    });
    rig.press(ITEM_READ);
    assert_eq!(last(&rig.backend), "door, 1 of 1, 1 north");
}

// Where an exit leads.

/// The town's place and Route 101's, as the profile has them from the zone table and the
/// ROM: the edge leads onto the route, the door into one of the town's own houses.
fn route_101() -> LeadsTo {
    Arc::new(|here: i64, there: i64, _kind: &str| {
        assert_eq!(here, town().zone);
        Ok(if there == 0x17 {
            Some("Route 101".to_string())
        } else {
            None
        })
    })
}

/// Nothing said that the gap north of Littleroot leads to Route 101.
/// The door into a house of the town leads nowhere new, and says nothing more.
#[test]
fn test_an_exit_into_another_place_says_the_place() {
    let mut rig = navigator(Want {
        exits: true,
        leads_to: Some(route_101()),
        ..Want::default()
    });
    rig.press(ITEM_READ);
    rig.press(ITEM_NEXT);
    assert_eq!(
        said(&rig.backend),
        [
            "door, 1 of 2, 1 north",
            "path to Route 101, 2 of 2, 13 north"
        ]
    );
}

/// The place is the game's own word, so a name of the player's comes before it rather than
/// instead of it; a name that already says it is left alone.
#[test]
fn test_a_named_exit_keeps_the_place_after_its_name() {
    let names = Arc::new(Names::default());
    names
        .name_place(town().zone, 0x17, "the gap in the trees")
        .unwrap();
    let mut rig = navigator(Want {
        exits: true,
        names: Some(names.clone()),
        leads_to: Some(route_101()),
        ..Want::default()
    });
    rig.press(ITEM_PREVIOUS);
    names
        .name_place(town().zone, 0x17, "the way to Route 101")
        .unwrap();
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        [
            "the gap in the trees to Route 101, 2 of 2, 13 north",
            "the way to Route 101, 2 of 2, 13 north"
        ]
    );
}

/// Spike 107: Lumiose's zones are all "Lumiose City", so the place says nothing of where a
/// warp between two of them comes out; the street it comes out on does.
#[test]
fn test_an_exit_within_one_place_says_the_street_it_comes_out_on() {
    let mut rig = navigator(Want {
        exits: true,
        street: Some(Arc::new(|_zone: i64, source: i64| {
            Ok(if source == 0 {
                Some("Vernal Avenue".to_string())
            } else {
                None
            })
        })),
        ..Want::default()
    });
    rig.press(ITEM_READ);
    rig.press(ITEM_NEXT);
    assert_eq!(
        said(&rig.backend),
        [
            "door to Vernal Avenue, 1 of 2, 1 north",
            "path, 2 of 2, 13 north"
        ]
    );
}

/// Team Aqua's Hideout (2026-10-06): both bearings are from the player.
#[test]
fn test_a_teleporter_says_where_it_comes_out_after_the_way_to_it() {
    let pad = Interactable {
        zone: Some(town().zone),
        source: 0,
        arrival: Some((111, 180)),
        ..Interactable::new("exits", "teleporter", (97, 172))
    };
    let mut rig = navigator(Want {
        r#where: Some(Field {
            interactables: vec![pad],
            ..Field::new(town().zone, town().cell)
        }),
        exits: true,
        ..Want::default()
    });
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        ["teleporter, 1 of 1, 3 east, out at 17 east 8 south"]
    );
}

/// Laverre Gym's panels (spike 258): one on the player's floor putting them on the floor above,
/// 90 up, says so after where.
#[test]
fn test_a_teleporter_onto_another_floor_says_how_far_above_or_below_it_puts_the_player() {
    let pad = Interactable {
        source: 0,
        height: Some(2.0),
        arrival: Some((111, 180)),
        landing: Some(90.0),
        ..Interactable::new("signs", "teleporter", (97, 172))
    };
    let mut rig = navigator(Want {
        r#where: Some(Field {
            interactables: vec![pad],
            height: Some(2.0),
            ..Field::new(town().zone, town().cell)
        }),
        ..Want::default()
    });
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        ["teleporter, 1 of 1, 3 east, out at 17 east 8 south, 88 above"]
    );
}

/// Anistar City Gym (spike 264): its parts lie apart in the corridor, so a thing in another is
/// "past a teleporter", and a teleporter landing in another says no "out at" nor how high.
#[test]
fn test_past_a_teleporter_a_thing_is_said_so_rather_than_how_far() {
    let pad = Interactable {
        source: 0,
        arrival: Some((300, 180)),
        landing: Some(90.0),
        lands_apart: true,
        ..Interactable::new("signs", "teleporter", (97, 172))
    };
    let leader = Interactable {
        source: 1,
        apart: true,
        ..Interactable::new("people", "person", (300, 170))
    };
    let mut rig = navigator(Want {
        r#where: Some(Field {
            interactables: vec![pad, leader],
            height: Some(2.0),
            ..Field::new(town().zone, town().cell)
        }),
        ..Want::default()
    });
    rig.press(ITEM_READ);
    rig.press(ITEM_NEXT);
    assert_eq!(
        said(&rig.backend),
        [
            "teleporter, 1 of 2, 3 east",
            "person, 2 of 2, past a teleporter"
        ]
    );
}

#[test]
fn test_without_the_games_words_an_exit_is_what_it_is() {
    let mut rig = navigator(Want {
        exits: true,
        ..Want::default()
    });
    rig.press(ITEM_PREVIOUS);
    assert_eq!(said(&rig.backend), ["path, 2 of 2, 13 north"]);
}

// Direction mode.

/// An example: M into direction mode, then O for north.
#[test]
fn test_standing_south_of_a_door_o_says_door_1_north() {
    let mut rig = navigator(Want::default());
    rig.press_key("'");
    rig.press_key("o");
    assert_eq!(
        said(&rig.backend),
        ["direction mode", "door, 1 of 2, 1 north"]
    );
    assert_eq!(rig.nav.mode(), DIRECTION);
}

#[test]
fn test_a_direction_cycles_its_side_nearest_first_and_wraps() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    for _ in 0..3 {
        rig.press(NORTH);
    }
    assert_eq!(
        said(&rig.backend),
        [
            "door, 1 of 2, 1 north",
            "sign, 2 of 2, 3 east 1 north",
            "door, 1 of 2, 1 north"
        ]
    );
}

/// The edge 13 north and the person 12 north are beyond it (2026-09-21: 10).
#[test]
fn test_a_direction_looks_ten_cells_each_way_and_no_further() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    walk_to(&rig, (94, 169));
    rig.press(NORTH);
    rig.press(NORTH);
    rig.press(NORTH);
    assert_eq!(
        said(&rig.backend),
        [
            "path, 1 of 2, 10 north",
            "person, 2 of 2, 4 west 9 north",
            "path, 1 of 2, 10 north"
        ]
    );
}

#[test]
fn test_a_thing_north_east_is_heard_under_north_and_under_east() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    rig.press(EAST);
    rig.press(EAST);
    rig.press(SOUTH);
    rig.press(WEST);
    assert_eq!(
        said(&rig.backend),
        [
            "sign, 1 of 2, 3 east 1 north",
            "person, 2 of 2, 10 east 7 south",
            "person, 1 of 1, 10 east 7 south",
            "nothing west"
        ]
    );
}

#[test]
fn test_another_direction_starts_again_from_its_nearest() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    rig.press(NORTH);
    rig.press(NORTH);
    rig.press(EAST);
    rig.press(NORTH);
    assert_eq!(
        tail(&rig.backend, 2),
        ["sign, 1 of 2, 3 east 1 north", "door, 1 of 2, 1 north"]
    );
}

#[test]
fn test_a_direction_with_nothing_that_way_says_so_by_category() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    rig.press(CATEGORY_NEXT);
    rig.press(CATEGORY_NEXT);
    rig.press(SOUTH);
    rig.press(EAST);
    let here = town();
    let only_door = Field {
        interactables: here.interactables[..1].to_vec(),
        ..Field::new(here.zone, here.cell)
    };
    let mut rig2 = navigator(Want {
        direction: true,
        ..on(only_door)
    });
    rig2.press(SOUTH);
    assert_eq!(
        said(&rig.backend),
        [
            "exits, 2",
            "interactables, 1",
            "no interactables south",
            "sign, 1 of 1, 3 east 1 north"
        ]
    );
    assert_eq!(said(&rig2.backend), ["nothing south"]);
}

#[test]
fn test_walking_keeps_the_chosen_and_steps_on_from_it() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    rig.press(NORTH);
    rig.press(NORTH);
    assert_eq!(last(&rig.backend), "sign, 2 of 2, 3 east 1 north");
    // Beside the sign, it is the nearest thing north; the next press steps on past it.
    walk_to(&rig, (97, 172));
    rig.press(NORTH);
    assert_eq!(last(&rig.backend), "door, 2 of 2, 3 west 1 north");
}

#[test]
fn test_the_category_keys_work_in_both_modes_and_forget_the_direction() {
    let mut rig = navigator(Want {
        direction: true,
        ..Want::default()
    });
    rig.press_key("]");
    rig.press(NORTH);
    rig.press_key("[");
    rig.press(NORTH);
    assert_eq!(
        said(&rig.backend),
        [
            "exits, 2",
            "door, 1 of 1, 1 north",
            "all, 5",
            "door, 1 of 2, 1 north"
        ]
    );
}

#[test]
fn test_the_toggle_switches_mode_and_a_key_means_what_its_mode_says() {
    let mut rig = navigator(Want::default());
    rig.press_key(";");
    rig.press_key("o");
    rig.press_key("'");
    rig.press_key("o");
    rig.press_key("'");
    rig.press_key("'");
    assert_eq!(
        said(&rig.backend),
        [
            "exits, 2",
            "direction mode",
            "door, 1 of 1, 1 north",
            "touch mode, nothing to touch",
            "list mode"
        ]
    );
    assert_eq!(rig.nav.mode(), LIST);
}

/// Asked for: the shaking-tail Pokémon under a category of its own.
#[test]
fn test_a_hidden_pokemon_is_its_own_category_after_items() {
    let grass = Field {
        interactables: vec![
            Interactable {
                code: 0x105,
                source: 0x08D374E4,
                ..Interactable::new("pokémon", "hidden Pokémon", (94, 129))
            },
            Interactable {
                source: 0x08D1F458,
                ..Interactable::new("people", "person", (99, 129))
            },
        ],
        ..Field::new(0x17, (99, 130))
    };
    let mut rig = navigator(on(grass));
    rig.press(CATEGORY_PREVIOUS);
    rig.press(ITEM_READ);
    rig.press(CATEGORY_PREVIOUS);
    assert_eq!(
        said(&rig.backend),
        [
            "pokémon, 1",
            "hidden Pokémon, 1 of 1, 5 west 1 north",
            "people, 1"
        ]
    );
    rig.press(MODE_TOGGLE);
    rig.press(CATEGORY_NEXT);
    rig.press(WEST);
    rig.press(SOUTH);
    assert_eq!(
        tail(&rig.backend, 3),
        [
            "pokémon, 1",
            "hidden Pokémon, 1 of 1, 5 west 1 north",
            "no pokémon south"
        ]
    );
}

// The way there.

/// A house's front wall, its door at (95, 172) blocked in it as spike 82 found doors.
fn house_front() -> Vec<Cell> {
    cells(88..101, 172)
}

fn street() -> Field {
    Field {
        interactables: vec![
            Interactable {
                zone: Some(0xDF),
                source: place_source(WARP_SOURCE, 0).unwrap(),
                ..Interactable::new("exits", "door", (95, 172))
            },
            Interactable {
                source: 0x08D1E9A8,
                move_model: true,
                ..Interactable::new("people", "person", (100, 180))
            },
        ],
        ..Field::new(0x6, (90, 175))
    }
}

/// An example: "5 east, 2 north", and at the end of the 5 east, north.
/// The door is solid, so the way ends in front of it, and says it there.
#[test]
fn test_p_says_the_way_leg_by_leg_and_the_next_leg_at_each_turn() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press_key("p");
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    step(&mut rig, &[(91, 175), (92, 175), (93, 175), (94, 175)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    step(&mut rig, &[(95, 175)]);
    assert_eq!(last(&rig.backend), "2 north");
    step(&mut rig, &[(95, 174), (95, 173)]);
    assert_eq!(from(&rig.backend, 1), ["2 north", "door, 1 north"]);
    assert!(!rig.nav.guiding());
}

/// Sun's path has two places to a step: P said "5 northwest, 3 northeast, 7 north", and at the
/// first turn "6 northeast".
#[test]
fn test_what_is_left_of_a_leg_is_counted_in_its_steps_not_the_places_along_the_path() {
    let left = |legs: &[Leg], asked: &[(usize, i64)]| -> Vec<i64> {
        asked
            .iter()
            .map(|&(i, at)| rest(legs, i, at).unwrap().steps)
            .collect()
    };
    let sun = [
        Leg::new("northwest", 5, 10),
        Leg::new("northeast", 3, 16),
        Leg::new("north", 7, 29),
    ];
    assert_eq!(
        left(&sun, &[(0, 0), (1, 10), (1, 13), (2, 16), (2, 28)]),
        [5, 3, 2, 7, 1]
    );
    let grid = [Leg::new("east", 5, 5), Leg::new("north", 2, 7)];
    assert_eq!(left(&grid, &[(0, 0), (0, 3), (1, 5), (1, 6)]), [5, 2, 2, 1]);
}

/// Sun's camera regions turn up 45 degrees west past the street's corner: the leg north from
/// there is walked by up and right together, said so as P lays the way out and again at the
/// turn; the first leg, from where the player stands, by the camera now.
#[test]
fn test_each_leg_after_the_first_is_said_by_the_camera_where_it_starts() {
    let lean_at = LeanAt(Arc::new(|cell: Cell| {
        Ok(if cell.0 >= 95 { Some(-1) } else { None })
    }));
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(Field {
            lean_at: Some(lean_at),
            ..street()
        })
    });
    rig.press_key("p");
    assert_eq!(said(&rig.backend), ["5 east, 2 northeast"]);
    step(
        &mut rig,
        &[(91, 175), (92, 175), (93, 175), (94, 175), (95, 175)],
    );
    assert_eq!(last(&rig.backend), "2 northeast");
}

/// Up Megalo Tower the camera turns with the player all along: up walks east along the
/// street and on round its corner, 7 of up. A step off the way, walking on, does not say it
/// again; P does, from where the player has got to.
#[test]
fn test_a_way_round_under_a_circling_camera_is_said_as_the_one_key_held() {
    let up_at = Circling(Arc::new(|_cell: Cell| Ok(50.0)));
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(Field {
            circling: Some(up_at),
            ..street()
        })
    });
    rig.press_key("p");
    assert_eq!(said(&rig.backend), ["7 north"]);
    step(&mut rig, &[(91, 175), (92, 175), (92, 176), (93, 176)]);
    assert_eq!(said(&rig.backend), ["7 north"]);
    rig.press_key("p");
    assert_eq!(from(&rig.backend, 1), ["5 north"]);
}

/// The eight ways the cells step by are up to 22 degrees off a circle's, and the two rounded
/// together said "223 northeast" from the elevator of Megalo Tower (us_nebby_story_finale_3).
#[test]
fn test_half_way_round_a_circle_is_one_key_each_way() {
    let up_at = Circling(Arc::new(|cell: Cell| {
        Ok((cell.1 as f64).atan2(cell.0 as f64).to_degrees())
    }));
    let ring: IndexSet<Cell> = (-157..158)
        .rev()
        .map(|at| {
            let at = at as f64 / 100.0;
            (
                py::round(24.0 * at.cos()).unwrap(),
                py::round(24.0 * at.sin()).unwrap(),
            )
        })
        .collect();
    let ring: Vec<Cell> = ring.into_iter().collect();
    let back: Vec<Cell> = ring.iter().rev().copied().collect();
    for (cells, way) in [(ring, "north"), (back, "south")] {
        let legs = round(pathfind::legs(&cells, None).unwrap(), &cells, &up_at).unwrap();
        let legs: Vec<String> = legs.iter().map(Leg::to_string).collect();
        assert_eq!(legs, [format!("{} {way}", cells.len() - 1)]);
    }
}

/// A fence across the whole chunk, crossed only with A at its pair of crossings (`crossed`).
fn fence() -> Vec<Cell> {
    (160..200).map(|z| (96, z)).collect()
}

/// The Trainers' School's fence, as Sun has it: a pair of things at one place, one a side,
/// listed as one, putting the player at a place of its own past the fence from each side; the
/// player east of it and someone west.
fn crossed() -> Field {
    Field {
        interactables: vec![
            Interactable {
                source: 1,
                crosses: vec![((92, 172), 0.0), ((100, 172), 0.0)],
                ..Interactable::new("signs", "object", (96, 172))
            },
            Interactable {
                source: 0x08D1E9A8,
                move_model: true,
                ..Interactable::new("people", "person", (88, 172))
            },
        ],
        ..Field::new(0x6, (104, 172))
    }
}

/// `nav.guide.to(where, where.interactables[1], heard.append)`: what it says.
fn way_to_the_person(rig: &mut Rig, r#where: &Field) -> Vec<String> {
    let heard: RefCell<Vec<String>> = RefCell::new(Vec::new());
    rig.nav
        .guide
        .to(
            r#where,
            &r#where.interactables[1],
            &|line: &str| heard.borrow_mut().push(line.to_string()),
            "",
            false,
            None,
            false,
            true,
            None,
        )
        .unwrap();
    heard.into_inner()
}

/// ADR-0024: the way to someone past a fence crossed with A walks to the cell before the
/// crossing, crosses, and walks on from where it puts the player, said by the thing's name
/// (Sun's Trainers' School's, which P had no way past).
#[test]
fn test_p_crosses_a_crossing_as_a_step_of_its_way_by_what_the_list_calls_it() {
    let r#where = crossed();
    let mut rig = navigator(Want {
        blocked: fence(),
        ..on(r#where.clone())
    });
    assert_eq!(
        way_to_the_person(&mut rig, &r#where),
        ["7 west, through the object, 3 west"]
    );
    let walked: Vec<Cell> = (97..104).rev().map(|x| (x, 172)).collect();
    step(&mut rig, &walked);
    assert_eq!(said(&rig.backend), ["through the object"]);
    step(&mut rig, &[(92, 172)]);
    assert_eq!(from(&rig.backend, 1), ["3 west"]);
    step(&mut rig, &[(91, 172), (90, 172), (89, 172)]);
    assert_eq!(from(&rig.backend, 2), ["person, 1 west"]);
}

/// A crosses only facing the crossing: a way walking south along the fence to the cell
/// before it says to face west there.
#[test]
fn test_a_crossing_reached_along_its_fence_says_the_way_to_face_it() {
    let r#where = Field {
        cell: (97, 165),
        ..crossed()
    };
    let mut rig = navigator(Want {
        blocked: fence(),
        ..on(r#where.clone())
    });
    assert_eq!(
        way_to_the_person(&mut rig, &r#where),
        ["7 south, face west, through the object, 3 west"]
    );
}

/// Verdant Cavern's tunnel puts the player at its mouth, in a cell the rock closes, and P
/// went round by the ledges rather than back through it: the way goes on from the first open
/// cell past where it puts them.
#[test]
fn test_a_crossing_putting_the_player_against_a_wall_goes_on_from_the_open_cell_past_it() {
    let end = Interactable {
        source: 1,
        crosses: vec![((93, 172), 0.0)],
        ..Interactable::new("signs", "object", (96, 172))
    };
    let r#where = Field {
        interactables: vec![end, crossed().interactables[1].clone()],
        ..crossed()
    };
    let mut blocked = fence();
    blocked.extend([(95, 172), (94, 172), (93, 172)]);
    let mut rig = navigator(Want {
        blocked,
        ..on(r#where.clone())
    });
    assert_eq!(
        way_to_the_person(&mut rig, &r#where),
        ["7 west, through the object, 3 west"]
    );
}

/// Wela Volcano Park's parts lie apart in one zone, joined by paths that put the player
/// where the path they come out at stands them: walked into from beside it, a path is crossed
/// as a fence's crossing is, and P had no way to the Totem's Den or a Hiker past one. It is
/// walked into from an open cell beside it, whichever side that is: a fence's crossing is
/// pressed at from the side away from where it puts the player, and the path's landing, west,
/// would have it pressed at from east, past the corridor's wall.
#[test]
fn test_a_warp_walked_into_within_its_own_ground_is_a_step_of_p_s_way() {
    let path = Interactable {
        source: place_source(WARP_SOURCE, 1).unwrap(),
        zone: Some(0x6),
        crosses: vec![((92, 172), 0.0)],
        ..Interactable::new("exits", "path", (100, 165))
    };
    let r#where = Field {
        interactables: vec![path, crossed().interactables[1].clone()],
        ..crossed()
    };
    let mut blocked = fence();
    blocked.extend((160..166).flat_map(|z| [(99, z), (101, z)]));
    blocked.push((100, 164));
    let mut rig = navigator(Want {
        blocked,
        ..on(r#where.clone())
    });
    assert_eq!(
        way_to_the_person(&mut rig, &r#where),
        ["6 north, 4 west, face north, through the path, 3 west"]
    );
}

/// Po Town's gaps are two warps one a side of a hedge, each putting the player before the
/// other, listed as one (`sm.field.reader._ends`), and P had no way past one: from before an
/// end it is a step of P's way to before the other, said by what the list calls it.
#[test]
fn test_a_gap_is_crossed_from_the_place_before_either_end_to_before_the_other() {
    let gap = Interactable {
        size: (2, 1),
        source: place_source(WARP_SOURCE, 1).unwrap(),
        zone: Some(0x6),
        pressed_from: vec![(97, 172), (94, 172)],
        crosses: vec![((94, 172), 0.0), ((97, 172), 0.0)],
        ..Interactable::new("exits", "gap", (95, 172))
    };
    let r#where = Field {
        interactables: vec![gap, crossed().interactables[1].clone()],
        ..crossed()
    };
    let mut blocked = fence();
    blocked.extend((160..200).map(|z| (95, z)));
    let mut rig = navigator(Want {
        blocked,
        ..on(r#where.clone())
    });
    assert_eq!(
        way_to_the_person(&mut rig, &r#where),
        ["7 west, through the gap, 5 west"]
    );
}

/// ADR-0024: a way to an exit A takes the player through ends "then interact", and so do
/// the words on arriving and P's from the place before it. They said the exit by its bearing
/// alone, "Pokémon Center, 1 north", and a player a step from a door heard less than they had
/// a few cells off.
#[test]
fn test_before_an_exit_pressed_at_p_says_then_interact_arriving_and_asked_there() {
    let door = Interactable {
        source: 1,
        pressed_from: vec![(95, 174)],
        ..Interactable::new("exits", "door", (95, 172))
    };
    let r#where = Field {
        interactables: vec![door.clone()],
        ..Field::new(0x6, (92, 174))
    };
    let mut rig = navigator(on(r#where.clone()));
    let heard: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let push = |line: &str| heard.borrow_mut().push(line.to_string());
    rig.nav
        .guide
        .to(&r#where, &door, &push, "", false, None, false, true, None)
        .unwrap();
    assert_eq!(*heard.borrow(), ["3 east, then interact"]);
    step(&mut rig, &[(93, 174), (94, 174), (95, 174)]);
    assert_eq!(last(&rig.backend), "door, 2 north, then interact");
    let there = rig.field.r#where.borrow().clone();
    let there = there.expect("the player placed");
    rig.nav
        .guide
        .to(&there, &door, &push, "", false, None, false, true, None)
        .unwrap();
    assert_eq!(
        heard.borrow().last().unwrap(),
        "door, 2 north, then interact"
    );
}

/// A ride's body keeps it further from a thing than a walker stands, Tauros's up to two
/// cells, and it never came into the cell the way ends in: arriving went unsaid.
#[test]
fn test_a_way_has_arrived_as_near_its_end_as_a_ride_stops() {
    let person = Interactable {
        source: 0x08D1E9A8,
        ..Interactable::new("people", "person", (96, 175))
    };
    let r#where = Field {
        interactables: vec![person.clone()],
        ..Field::new(0x6, (90, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![person.cell],
        ..on(r#where.clone())
    });
    rig.press_key("p");
    step(&mut rig, &[(91, 175), (92, 175), (93, 175), (94, 175)]);
    assert_eq!(said(&rig.backend), ["5 east"]);
    let mut rig = navigator(Want {
        blocked: vec![person.cell],
        ..on(r#where)
    });
    rig.field.stands_off.set(2);
    rig.press_key("p");
    step(&mut rig, &[(91, 175), (92, 175)]);
    assert_eq!(said(&rig.backend), ["5 east"]);
    step(&mut rig, &[(93, 175)]);
    assert_eq!(said(&rig.backend)[1..], ["person, 3 east"]);
}

#[test]
fn test_without_turn_by_turn_the_way_is_said_once_and_p_says_it_again() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        navigation: Some(Navigation {
            turn_by_turn: false,
            ..Navigation::default()
        }),
        ..on(street())
    });
    rig.press_key("p");
    assert!(!rig.nav.guiding());
    step(
        &mut rig,
        &[(91, 175), (92, 175), (93, 175), (94, 175), (95, 175)],
    );
    rig.press_key("p");
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "2 north"]);
}

#[test]
fn test_a_turn_is_said_without_interrupting_and_logged_as_the_path() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    step(
        &mut rig,
        &[(91, 175), (92, 175), (93, 175), (94, 175), (95, 175)],
    );
    assert_eq!(
        heard(&rig.backend),
        [
            ("5 east, 2 north".to_string(), true),
            ("2 north".to_string(), false)
        ]
    );
    assert_eq!(*rig.log.borrow(), ["key: 5 east, 2 north", "path: 2 north"]);
}

#[test]
fn test_p_searching_on_a_thread_says_its_way_at_the_first_poll_after_it_finishes() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        played: true,
        ..on(street())
    });
    rig.press(PATHFIND);
    let search = rig.nav.guide.search.as_ref().expect("a search");
    assert!(search.job.done.wait(10.0));
    assert!(said(&rig.backend).is_empty() && !rig.nav.guiding());
    rig.nav.poll_waits().unwrap();
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    assert!(rig.nav.guiding());
    step(
        &mut rig,
        &[(91, 175), (92, 175), (93, 175), (94, 175), (95, 175)],
    );
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "2 north"]);
}

/// A navigator on the street searching on P's thread, its clock `now` and every working sound
/// kept in `sounds` at the time it sounded.
fn timed(now: &Arc<SyncCell<f64>>, sounds: &Rc<RefCell<Vec<f64>>>) -> Rig {
    let (clock, heard, at) = (now.clone(), sounds.clone(), now.clone());
    navigator(Want {
        blocked: house_front(),
        played: true,
        clock: Arc::new(move || clock.get()),
        working: Some(Rc::new(move || heard.borrow_mut().push(at.get()))),
        ..on(street())
    })
}

/// `monkeypatch.setattr(Guide, "to", searching)`: P's thread waits on `let_go` in place of
/// finding a way.
fn searching(rig: &mut Rig, let_go: &Arc<pathfind::Event>) {
    let waiting = let_go.clone();
    rig.nav.guide.instead_of_to = Some(Arc::new(move || {
        waiting.wait(10.0);
    }));
}

#[test]
fn test_p_waiting_on_its_search_sounds_and_gives_up_after_ten_seconds() {
    let now = Arc::new(SyncCell::new(0.0));
    let sounds: Rc<RefCell<Vec<f64>>> = Rc::default();
    let let_go = Arc::new(pathfind::Event::new());
    let mut rig = timed(&now, &sounds);
    searching(&mut rig, &let_go);
    rig.press(PATHFIND);
    let stop = rig
        .nav
        .guide
        .search
        .as_ref()
        .expect("a search")
        .job
        .stop
        .clone();
    for at in [0.0, 0.3, 0.5, 0.8, 1.1, 1.2, 9.9] {
        now.set(at);
        rig.nav.poll_waits().unwrap();
    }
    assert_eq!(*sounds.borrow(), [0.5, 1.1, 9.9]);
    assert!(said(&rig.backend).is_empty());
    now.set(10.0);
    rig.nav.poll_waits().unwrap();
    assert_eq!(said(&rig.backend), ["no path found in time"]);
    assert!(stop.is_set());
    assert!(!rig.nav.guide.searching());
    let_go.set();
    rig.press(PATHFIND_OFF);
    assert_eq!(last(&rig.backend), "no path");
}

/// With `search_in_background` off no key is answered while P searches, so the search looks
/// at the clock itself: to Hau'oli City's shuttered mall it held pa3ds 29 s (spike 336).
/// A replay, which no player waits on, searches on however long it takes.
#[test]
fn test_p_searching_on_the_main_loop_gives_itself_up_after_ten_seconds() {
    let now = Arc::new(SyncCell::new(0.0));
    let clock: Arc<dyn Fn() -> f64 + Send + Sync> = Arc::new(move || {
        now.set(now.get() + 6.0);
        now.get()
    });
    let inline = Navigation {
        search_in_background: false,
        ..Navigation::default()
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        played: true,
        clock: clock.clone(),
        navigation: Some(inline.clone()),
        ..on(street())
    });
    rig.press(PATHFIND);
    assert!(said(&rig.backend) == ["no path found in time"] && !rig.nav.guiding());
    let mut replay = navigator(Want {
        blocked: house_front(),
        clock,
        navigation: Some(inline),
        ..on(street())
    });
    replay.press(PATHFIND);
    assert!(said(&replay.backend) == ["5 east, 2 north"] && replay.nav.guiding());
}

/// Only a key waiting sounds: found again each time the player walked off it in Hau'oli
/// City, the way sounded at every one.
#[test]
fn test_a_way_found_again_off_it_is_looked_for_without_the_working_sound() {
    let now = Arc::new(SyncCell::new(0.0));
    let sounds: Rc<RefCell<Vec<f64>>> = Rc::default();
    let mut rig = timed(&now, &sounds);
    rig.press(PATHFIND);
    let search = rig.nav.guide.search.as_ref().expect("a search");
    assert!(search.job.done.wait(10.0));
    rig.nav.poll_waits().unwrap();
    let let_go = Arc::new(pathfind::Event::new());
    searching(&mut rig, &let_go);
    step(&mut rig, &[(90, 176)]);
    assert!(rig.nav.guide.searching());
    for at in [0.0, 0.5, 1.1, 1.7] {
        now.set(at);
        rig.nav.poll_waits().unwrap();
    }
    let_go.set();
    assert!(sounds.borrow().is_empty());
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
}

/// Let P's thread finish its work, and press again the key that waited on it, as the next
/// poll does.
fn answered(rig: &mut Rig) {
    for job in rig.nav.guide.jobs.borrow().values() {
        assert!(job.done.wait(10.0));
    }
    let action = rig.nav.held().expect("a key waiting");
    rig.press(&action);
}

/// The ways a big boulder is pushed are worked out on P's thread, the key held meanwhile:
/// answered, it has moved the list on one, as it would have at once.
#[test]
fn test_a_key_waiting_on_a_big_boulder_s_pushes_moves_on_once_when_they_are_worked_out() {
    let mut rig = navigator(Want {
        played: true,
        ..on(boulders())
    });
    rig.press(CATEGORY_NEXT);
    rig.press(ITEM_NEXT);
    rig.press(ITEM_NEXT);
    assert_eq!(
        said(&rig.backend),
        ["obstacles, 3", "object, 2 of 3, 3 east 9 north, immoveable"]
    );
    assert_eq!(rig.nav.held().as_deref(), Some(ITEM_NEXT));
    answered(&mut rig);
    assert_eq!(
        last(&rig.backend),
        "object, 3 of 3, 3 west 10 north, moveable north into a hole, east or south"
    );
    assert_eq!(rig.nav.held(), None);
}

/// Judged once from where the player stands, on P's thread: the next key is answered at
/// once.
#[test]
fn test_a_key_waiting_on_what_is_reachable_is_answered_once_p_s_thread_has_judged_it() {
    let mut walls = pen(None);
    walls.extend([(95, 177), (96, 177)]);
    let mut rig = navigator(Want {
        blocked: walled(walls),
        played: true,
        ..on(pen_field())
    });
    rig.press_key("ctrl+p");
    rig.press(CATEGORY_PREVIOUS);
    assert_eq!(said(&rig.backend), ["unreachable hidden"]);
    assert_eq!(rig.nav.held().as_deref(), Some(CATEGORY_PREVIOUS));
    answered(&mut rig);
    rig.press(CATEGORY_NEXT);
    assert_eq!(
        said(&rig.backend),
        ["unreachable hidden", "obstacles, 1", "all, 2"]
    );
    assert_eq!(rig.nav.held(), None);
}

#[test]
fn test_p_goes_to_whatever_the_navigation_keys_are_on() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        direction: true,
        ..on(street())
    });
    rig.press(SOUTH);
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        ["person, 1 of 1, 10 east 5 south", "10 east, 4 south"]
    );
}

/// Sun's Iki Town has a scene spot over the whole stair up to Mahalo Trail, and P went
/// west into a dead end, "then can't continue"; it now goes north first, up the stair.
#[test]
fn test_a_scene_spot_over_the_only_way_is_crossed_and_one_with_a_way_round_is_not() {
    let mut wall: Vec<Cell> = (80..120).filter(|&x| x != 90).map(|x| (x, 175)).collect();
    wall.extend(
        [80, 119]
            .into_iter()
            .flat_map(|x| (160..200).map(move |z| (x, z))),
    );
    wall.extend((80..120).flat_map(|x| [160, 199].into_iter().map(move |z| (x, z))));
    let door = Interactable {
        zone: Some(0xDF),
        source: place_source(WARP_SOURCE, 0).unwrap(),
        ..Interactable::new("exits", "door", (90, 170))
    };
    let spot = Interactable {
        source: place_source(TRIGGER_SOURCE, 0).unwrap(),
        ..Interactable::new("signs", "scene spot", (90, 175))
    };
    let field = || Field {
        interactables: vec![door.clone(), spot.clone()],
        ..Field::new(0x6, (90, 180))
    };
    let mut rig = navigator(Want {
        exits: true,
        blocked: wall,
        ..on(field())
    });
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["10 north"]);
    let mut rig = navigator(Want {
        exits: true,
        ..on(field())
    });
    rig.press(PATHFIND);
    let spoken = said(&rig.backend);
    assert!(!spoken[0].contains("can't continue") && spoken[0] != "10 north");
}

/// On Route 1 Kukui's scene spot lay under the player after it turned them back, and P to
/// Iki Town said "no path to path" until they stepped off it.
#[test]
fn test_a_scene_spot_under_the_player_is_walked_off() {
    let door = Interactable {
        zone: Some(0xDF),
        source: place_source(WARP_SOURCE, 0).unwrap(),
        ..Interactable::new("exits", "door", (90, 170))
    };
    let spot = Interactable {
        size: (5, 5),
        source: place_source(TRIGGER_SOURCE, 0).unwrap(),
        ..Interactable::new("signs", "scene spot", (88, 178))
    };
    let mut rig = navigator(Want {
        exits: true,
        ..on(Field {
            interactables: vec![door, spot],
            ..Field::new(0x6, (90, 180))
        })
    });
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["10 north"]);
}

/// At Iki Town's festival every cell beside Hau was the scene spot that starts his talk, so
/// P had no cell to talk to him from, crossing spots or not: "no path to Pokémon Trainer Hau".
#[test]
fn test_someone_standing_in_a_scene_spot_is_walked_up_to_through_it() {
    let hau = Interactable {
        source: 0x08D1E9A8,
        move_model: true,
        ..Interactable::new("people", "person", (90, 170))
    };
    let spot = Interactable {
        size: (3, 3),
        source: place_source(TRIGGER_SOURCE, 0).unwrap(),
        ..Interactable::new("signs", "scene spot", (89, 169))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![hau, spot],
        ..Field::new(0x6, (90, 180))
    }));
    rig.press(CATEGORY_PREVIOUS);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["9 north"]);
}

/// Out of a house in Iki Town the player stood in the door's own cells, Sun's being cells
/// deep, and P to Hau said "no path to Pokémon Trainer Hau": every first step was the door's.
/// Another door is still walked round.
#[test]
fn test_a_door_the_player_came_out_of_is_walked_out_of() {
    let house = Interactable {
        size: (5, 5),
        zone: Some(0xDF),
        source: place_source(WARP_SOURCE, 0).unwrap(),
        ..Interactable::new("exits", "door", (88, 178))
    };
    let other = Interactable {
        size: (1, 9),
        zone: Some(0xE0),
        source: place_source(WARP_SOURCE, 1).unwrap(),
        ..Interactable::new("exits", "door", (95, 176))
    };
    let person = Interactable {
        source: 0x08D1E9A8,
        move_model: true,
        ..Interactable::new("people", "person", (90, 170))
    };
    for at in [(90, 180), (97, 180)] {
        let mut rig = navigator(on(Field {
            interactables: vec![house.clone(), other.clone(), person.clone()],
            ..Field::new(0x6, at)
        }));
        rig.press(CATEGORY_PREVIOUS);
        rig.backend.spoken.borrow_mut().clear();
        rig.press(PATHFIND);
        let heard = said(&rig.backend);
        if at == (90, 180) {
            assert_eq!(heard, ["9 north"]);
        } else {
            // From beside the other door the way goes round it, not through.
            assert!(
                !heard.is_empty()
                    && !heard[0].starts_with("no path")
                    && !heard[0].starts_with("7 west"),
                "{heard:?}"
            );
        }
    }
}

/// From the path into Hau'oli City's Beachfront, whose cells the player stood in, P to the
/// shut mall said "no path" (sun_pokefinder_tutorial), where from a step further on it led as
/// near as anything does.
#[test]
fn test_a_way_that_ends_short_leaves_the_doorway_the_player_stands_in() {
    let path = Interactable {
        size: (5, 5),
        zone: Some(0xDF),
        source: place_source(WARP_SOURCE, 0).unwrap(),
        ..Interactable::new("exits", "path", (88, 178))
    };
    let mall = Interactable {
        source: 0x08D1E9A8,
        move_model: true,
        ..Interactable::new("people", "person", (90, 171))
    };
    let shutter: Vec<Cell> = (87..94)
        .flat_map(|x| (168..175).map(move |z| (x, z)))
        .filter(|&(x, z): &Cell| (x - 90).abs().max((z - 171).abs()) > 1)
        .collect();
    let mut rig = navigator(Want {
        blocked: shutter,
        ..on(Field {
            interactables: vec![path, mall],
            ..Field::new(0x6, (90, 180))
        })
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["5 north, then can't continue"]);
}

/// Sun's lottery clerk in Festival Plaza stands in her stall, walled in, and P said "no
/// path"; the game speaks to her from where the range it gives her reaches over the counter,
/// and P now leads there and no further (spike 318).
#[test]
fn test_someone_walled_in_is_walked_to_where_their_talk_range_reaches() {
    let stall: Vec<Cell> = (97..104)
        .flat_map(|x| (176..183).map(move |z| (x, z)))
        .filter(|&cell| cell != (100, 179))
        .collect();
    let clerk = Interactable {
        source: 0x08D1E9A8,
        move_model: true,
        talked_from: vec![
            ((100, 183), Some(pathfind::NORTH)),
            ((96, 179), Some(pathfind::EAST)),
        ],
        ..Interactable::new("people", "person", (100, 179))
    };
    let field = |clerk: Interactable| Field {
        interactables: vec![clerk],
        ..Field::new(0x6, (100, 188))
    };
    let mut rig = navigator(Want {
        blocked: stall.clone(),
        ..on(field(clerk.clone()))
    });
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["5 north"]);
    let mut rig = navigator(Want {
        blocked: stall,
        ..on(field(Interactable {
            talked_from: Vec::new(),
            ..clerk
        }))
    });
    rig.press(PATHFIND);
    assert!(said(&rig.backend).last().unwrap().starts_with("no path"));
}

/// At a Pokémon Center's counter, in the nurse's range, P said "1 south" to the cell straight
/// before her (us_pokemon_center_pathfinding_glitch): where the game's own range reaches, the
/// player has arrived, beside the range or in it (us_cafe).
#[test]
fn test_a_player_in_someone_s_talk_range_is_already_there() {
    let nurse = Interactable {
        source: 0x08D1E9A8,
        move_model: true,
        talked_from: vec![((99, 181), Some(pathfind::NORTH)), ((99, 182), None)],
        ..Interactable::new("people", "person", (100, 179))
    };
    let field = |nurse: Interactable, cell: Cell| Field {
        interactables: vec![nurse],
        ..Field::new(0x6, cell)
    };
    for cell in [(99, 181), (99, 182)] {
        let mut rig = navigator(on(field(nurse.clone(), cell)));
        rig.press(PATHFIND);
        assert!(said(&rig.backend)[0].starts_with("person, "), "{cell:?}");
    }
    let mut rig = navigator(on(field(
        Interactable {
            talked_from: Vec::new(),
            ..nurse
        },
        (99, 181),
    )));
    rig.press(PATHFIND);
    assert!(!said(&rig.backend)[0].starts_with("person, "));
}

#[test]
fn test_alt_p_drops_the_way_and_nothing_more_of_it_is_said() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    rig.press_key("alt+p");
    assert!(!rig.nav.guiding());
    step(
        &mut rig,
        &[(91, 175), (92, 175), (93, 175), (94, 175), (95, 175)],
    );
    rig.press_key("alt+p");
    assert_eq!(
        said(&rig.backend),
        ["5 east, 2 north", "path off", "no path"]
    );
}

#[test]
fn test_a_step_the_wrong_way_says_the_new_way_from_there() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    step(&mut rig, &[(89, 175)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "6 east, 2 north"]);
}

/// A script walking the player off the way had a new way said at every cell, "5 north. 6
/// north. 7 north." out of Seafloor Cavern, and through Hau's scene in Ultra Sun the compass
/// turning with the camera had it said six times between his lines.
#[test]
fn test_a_way_left_while_the_game_holds_the_player_is_found_again_once_it_lets_go() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    rig.field.holding.set(true);
    step(&mut rig, &[(89, 175), (88, 175)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    rig.field.holding.set(false);
    step(&mut rig, &[(87, 175)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "8 east, 2 north"]);
}

/// A spin tile of Team Rocket's Castle takes the player at its rim, before the way's cell on
/// it, over floor the way walks later and past the thing itself, which was said as reached; the
/// leg after is said once, though the camera is not read as it lets them go.
#[test]
fn test_a_push_made_as_one_event_is_said_as_it_begins_and_nothing_until_it_ends() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    let way = guidance(&rig).expect("a way");
    {
        let mut way = way.borrow_mut();
        way.path.truncate(6);
        way.path.extend([(99, 171), (100, 171), (101, 171)]);
        way.legs = vec![
            Leg::new(pathfind::EAST, 5, 5),
            Leg {
                pushed: Some((4, -4)),
                ..Leg::new("", 1, 6)
            },
            Leg::new(pathfind::EAST, 2, 8),
        ];
        way.floors = vec![0; way.path.len()];
        way.camera = Some(0.0);
    }
    rig.field.holding.set(true);
    step(
        &mut rig,
        &[(94, 175), (97, 173), (100, 171), (101, 171), (98, 171)],
    );
    assert_eq!(from(&rig.backend, 1), ["arrow pushes 4 east 4 north"]);
    rig.field.holding.set(false);
    step(&mut rig, &[(99, 171)]);
    assert_eq!(from(&rig.backend, 2), ["2 east"]);
    assert_eq!(way.borrow().camera, Some(0.0));
}

/// North first where the path went east first heard the whole way again at every step
/// (poke_center_pc.ctm, 2026-09-24): going on the way the player walks is taken quietly.
#[test]
fn test_a_way_of_the_players_own_as_short_is_followed_and_its_turn_said() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    step(&mut rig, &[(91, 175), (92, 175), (93, 175), (93, 174)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    step(&mut rig, &[(93, 173)]);
    assert_eq!(last(&rig.backend), "2 east");
    step(&mut rig, &[(94, 173), (95, 173)]);
    assert_eq!(from(&rig.backend, 1), ["2 east", "door, 1 north"]);
}

#[test]
fn test_a_wall_in_a_chunk_loaded_since_finds_the_path_again() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    rig.field
        .blocked
        .borrow_mut()
        .extend((92..96).map(|x| (x, 174)));
    step(&mut rig, &[(91, 175)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "2 north, 4 east"]);
}

/// Issue 3: a ledge was a wall, walked round. The player's cell goes from before the ledge
/// to after it in one move (omega_ruby_ledges.ctm), which is still on the way.
#[test]
fn test_a_ledge_on_the_way_is_jumped_and_the_jump_followed() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ledges: cells(80..120, 177),
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["people, 1", "10 east, 4 south"]);
    let way = guidance(&rig);
    let mut walked = cells(91..101, 175);
    walked.extend([(100, 176), (100, 178)]);
    step(&mut rig, &walked);
    assert!(
        Rc::ptr_eq(
            way.as_ref().unwrap(),
            rig.nav.guide.guidance.as_ref().unwrap()
        ),
        "the way was found again"
    );
    step(&mut rig, &[(100, 179)]);
    assert_eq!(from(&rig.backend, 2), ["4 south", "person, 1 south"]);
}

fn sea_band() -> Vec<Cell> {
    (80..120)
        .flat_map(|x| [177, 178].into_iter().map(move |z| (x, z)))
        .collect()
}

/// Route 109: P walked the player into the sea, where the blocked bit is clear
/// (omega_ruby_surf.ctm). P goes round the water; Shift and P crosses it,
/// and says the move as the leg on the water begins.
#[test]
fn test_p_keeps_to_land_and_shift_p_says_the_leg_to_surf_when_the_player_reaches_it() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        sea: sea_band(),
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let way = path_of(&guidance(&rig));
    assert!(!way.iter().any(|cell| sea_band().contains(cell)));
    assert!(!last(&rig.backend).contains("Surf"));
    rig.press_key("shift+p");
    assert_eq!(
        last(&rig.backend),
        "10 east, 1 south, Surf 2 south, 1 south"
    );
    let mut walked = cells(91..101, 175);
    walked.push((100, 176));
    step(&mut rig, &walked);
    assert_eq!(tail(&rig.backend, 2), ["1 south", "Surf 2 south"]);
    step(&mut rig, &[(100, 177), (100, 178), (100, 179)]);
    assert_eq!(tail(&rig.backend, 2), ["1 south", "person, 1 south"]);
}

/// The Cave of Origin: P to Steven, across the water, went to where the cave came nearest him as
/// the crow flies, the other way. Where Shift and P reaches the thing, P says
/// its way as far as the first step that needs the move, and the move.
#[test]
fn test_where_only_shift_p_reaches_a_thing_p_goes_to_where_the_hm_is_needed() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        sea: sea_band(),
        ..on(street())
    });
    // The matrix is the one chunk, so that nothing leads round the sea.
    *rig.field.grid.borrow_mut() = Some(Grid {
        width: 12,
        height: 20,
        zones: (0..12 * 20)
            .map(|i| if i % 12 >= 8 { 0x6 } else { NO_ZONE })
            .collect(),
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "10 east, 1 south, then can't continue, requires Surf"
    );
    let way = path_of(&guidance(&rig));
    assert_eq!(way.last(), Some(&(100, 176)));
}

/// `UP_THE_PASS`: water across Jagged Pass's chunk past the top of its slope, the one way on
/// across it Surf.
fn up_the_pass() -> Vec<Cell> {
    (80..120)
        .flat_map(|x| [164, 165].into_iter().map(move |z| (x, z)))
        .collect()
}

/// Make the matrix the one chunk, so that nothing leads round its cliffs and water.
fn one_chunk(rig: &Rig) {
    *rig.field.grid.borrow_mut() = Some(Grid {
        width: 12,
        height: 20,
        zones: (0..12 * 20)
            .map(|i| if i % 12 >= 8 { 0x54 } else { NO_ZONE })
            .collect(),
    });
}

/// The Safari Zone: P said the Acro Bike alone where Surf was needed further on, and a player
/// who went for the bike would have passed it before learning they needed Surf too.
/// P names every move or bike the way needs, in the order it needs them.
#[test]
fn test_p_says_every_move_shift_p_s_whole_way_needs_before_the_player_sets_out() {
    let mut rig = navigator(Want {
        blocked: cliff(),
        slopes: slope(),
        sea: up_the_pass(),
        ..on(pass())
    });
    one_chunk(&rig);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 north, then can't continue, requires Mach Bike and Surf"
    );
}

/// Where the way needs moves and somebody stands in it as well, P says both,
/// "requires Acro Bike and Surf, Team Magma Grunt in the way", going as far as the first.
#[test]
fn test_p_says_what_the_way_needs_and_who_stands_in_it_where_both_stop_it() {
    let corridor: Vec<Cell> = (80..120)
        .filter(|&x| x != 95)
        .flat_map(|x| (161..164).map(move |z| (x, z)))
        .collect();
    let mut pass_ = pass();
    pass_.interactables.push(Interactable {
        source: 0x08D1F458,
        move_model: true,
        ..Interactable::new("people", "person", (95, 162))
    });
    let mut blocked = cliff();
    blocked.extend(corridor);
    let mut rig = navigator(Want {
        blocked,
        slopes: slope(),
        sea: up_the_pass(),
        ..on(pass_)
    });
    one_chunk(&rig);
    // The Hiker, past the one standing in the corridor, the second listed.
    rig.press(ITEM_PREVIOUS);
    rig.press(PATHFIND);
    let stopped = "2 north, then can't continue, requires Mach Bike and Surf, person in the way";
    assert_eq!(last(&rig.backend), stopped);
    // P again keeps the way, and still says why it stops; Shift and P says its own.
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), stopped);
    rig.press_key("shift+p");
    assert_eq!(
        last(&rig.backend),
        "2 north, Mach Bike 5 north, 2 north, Surf 2 north, 1 north, then can't continue, person in the way"
    );
}

/// ADR-0041: a replay presses no key of pa3ds's, so what P and Shift and P say of the way to
/// each thing listed is logged for a tape's diff to show, Shift and P's only where it differs:
/// Route 120's bridges taken for the pond under them went unheard 23 days (801d7b8). Nothing is
/// said, and the way being walked is left as it was.
#[test]
fn test_a_replays_census_logs_each_things_way_on_foot_and_with_hms_where_they_differ() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        sea: sea_band(),
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let walking = guidance(&rig).unwrap();
    rig.backend.spoken.borrow_mut().clear();
    let lines = rig.nav.ways(&street()).unwrap();
    let [door, person] = lines.as_slice() else {
        panic!("{lines:?}");
    };
    assert!(door.starts_with("way to door at (95, 172): ") && !door.contains("; with HMs"));
    assert!(person.starts_with("way to person at (100, 180): "));
    assert!(person.ends_with("; with HMs: 10 east, 1 south, Surf 2 south, 1 south"));
    assert!(said(&rig.backend).is_empty());
    assert!(Rc::ptr_eq(&guidance(&rig).unwrap(), &walking));
}

#[test]
fn test_p_from_the_water_crosses_it_without_saying_so() {
    let here = street();
    let water = Field {
        interactables: here.interactables.clone(),
        ..Field::new(here.zone, (100, 177))
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        sea: sea_band(),
        ..on(water)
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 south");
}

/// Route 122: the shore along the water is blocked, and Surf jumps the player over it, from
/// (22, 8) to (22, 10) and off from (54, 58) to (54, 56); P walled the water off at both
/// (omega_ruby_surf3.ctm, spike 162). Shift and P jumps it both ways, saying the
/// jump with the side it lands on, and P from the water lands.
#[test]
fn test_shift_p_jumps_the_shore_onto_the_water_and_off_it() {
    let here = street();
    let across = Field {
        interactables: here.interactables.clone(),
        ..Field::new(here.zone, (100, 175))
    };
    let sea: Vec<Cell> = cells(80..120, 177);
    let mut rig = navigator(Want {
        blocked: house_front(),
        sea: sea.clone(),
        ..on(across)
    });
    let shore: HashSet<Cell> = (80..120)
        .flat_map(|x| [176, 178].into_iter().map(move |z| (x, z)))
        .collect();
    *rig.field.shore.borrow_mut() = shore.clone();
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let way = path_of(&guidance(&rig));
    assert!(
        !way.iter()
            .any(|cell| sea.contains(cell) || shore.contains(cell))
    );
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "Surf 2 south, 2 south");
    step(&mut rig, &[(100, 177)]);
    assert_eq!(last(&rig.backend), "2 south");
    step(&mut rig, &[(100, 179)]);
    assert_eq!(last(&rig.backend), "person, 1 south");
    *rig.field.r#where.borrow_mut() = Some(Field {
        interactables: here.interactables.clone(),
        ..Field::new(here.zone, (100, 177))
    });
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 south");
}

/// Frost Cavern's hidden Escape Rope at (54, 34) is in rock on every side, and A finds it
/// from (55, 35) facing northwest, where P said "no path to hidden item"
/// (y_frost_cavern_hidden_item). P walks to the corner, and there says it by the corner.
#[test]
fn test_p_to_a_hidden_item_shut_in_rock_ends_at_its_open_corner() {
    let hidden = Interactable {
        source: 17 << 32 | 81,
        faced: true,
        ..Interactable::new("items", "hidden item", (100, 170))
    };
    let mut rock: Vec<Cell> = (96..101)
        .flat_map(|x| (166..175).map(move |z| (x, z)))
        .collect();
    rock.extend((101..106).flat_map(|x| (166..171).map(move |z| (x, z))));
    let mut rig = navigator(Want {
        blocked: rock,
        ..on(Field {
            interactables: vec![hidden],
            ..Field::new(0x139, (104, 171))
        })
    });
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "3 west");
    step(&mut rig, &[(103, 171), (102, 171), (101, 171)]);
    assert_eq!(last(&rig.backend), "hidden item, 1 northwest");
}

/// Water is listed under obstacles at its patch's edge cell nearest the player (2026-11-12):
/// P walks up to the edge nearest they can reach, facing it, where A starts Surf, and Shift and
/// P goes no further. In Ever Grande City the edge nearest was water beside a rock in the pond,
/// and P said "then can't continue, requires Surf", Shift and P "Surf 2 east", where the shore
/// was walked up to (or_water_pathfinding_weirdness). Here a rock stands before the shore's
/// nearest cell.
#[test]
fn test_p_to_water_walks_up_to_the_shore_surf_jumps() {
    let edge: Vec<Cell> = (80..120)
        .flat_map(|x| [176, 178].into_iter().map(move |z| (x, z)))
        .collect();
    let water = Interactable {
        source: 22 << 32,
        shape: edge.clone(),
        faced: true,
        ..Interactable::new("obstacles", "water", (100, 176))
    };
    let here = street();
    let mut interactables = here.interactables.clone();
    interactables.push(water);
    let across = Field {
        interactables,
        ..Field::new(here.zone, (100, 173))
    };
    let mut blocked = house_front();
    blocked.push((100, 175));
    let mut rig = navigator(Want {
        blocked,
        sea: cells(80..120, 177),
        ..on(across)
    });
    *rig.field.shore.borrow_mut() = edge.into_iter().collect();
    rig.press(CATEGORY_NEXT);
    rig.press(CATEGORY_NEXT);
    rig.press(PATHFIND);
    assert_eq!(tail(&rig.backend, 2), ["obstacles, 1", "1 east, 2 south"]);
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "1 east, 2 south");
    step(&mut rig, &[(101, 173), (101, 174), (101, 175)]);
    assert_eq!(last(&rig.backend), "water, 1 south");
}

/// X's Route 8 (x_route-8-3.ctm, spike 235): a mud pit's stones are blocked in the cell table, and
/// the player hops from the launch at the pit's edge onto one two cells on, over the mud, then from
/// stone to stone and onto the launch on the far side, each hop one move. P took the pit for a
/// wall, "can't continue".
#[test]
fn test_p_hops_across_a_mud_pit_from_stone_to_stone() {
    let across = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            ..Interactable::new("people", "person", (101, 175))
        }],
        ..Field::new(street().zone, (90, 175))
    };
    let mut blocked: Vec<Cell> = (92..99)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .collect();
    blocked.push((101, 175));
    let mut rig = navigator(Want {
        blocked,
        ..on(across)
    });
    let stones: HashSet<Cell> = [(93, 175), (95, 175), (97, 175)].into_iter().collect();
    *rig.field.stones.borrow_mut() = stones.clone();
    *rig.field.launches.borrow_mut() = [(91, 175), (99, 175)].into_iter().collect();
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert_eq!(last(&rig.backend), "10 east");
    let path = path_of(&way);
    assert!(stones.iter().all(|stone| path.contains(stone)) && path.iter().all(|c| c.1 == 175));
    step(
        &mut rig,
        &[(91, 175), (93, 175), (95, 175), (97, 175), (99, 175)],
    );
    assert!(
        Rc::ptr_eq(
            way.as_ref().unwrap(),
            rig.nav.guide.guidance.as_ref().unwrap()
        ),
        "each hop is on the way"
    );
    step(&mut rig, &[(100, 175)]);
    assert_eq!(last(&rig.backend), "person, 1 east");
}

/// X's Victory Road (x_victory_road_stones): its stones stand in a pit whose
/// floor is open, and a stone is blocked to a player walking there. P walked the player into one,
/// "7 east" from (21, 49) with a stone at (22, 49).
#[test]
fn test_p_walks_round_a_stone_standing_in_open_floor() {
    let across = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            ..Interactable::new("people", "person", (95, 175))
        }],
        ..Field::new(street().zone, (90, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(95, 175)],
        ..on(across)
    });
    *rig.field.stones.borrow_mut() = [(92, 175)].into_iter().collect();
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_some() && !path_of(&way).contains(&(92, 175)));
}

/// Victory Road's launches stand on the pit's rim, over the floor between them and the
/// stones: the player at (44, 59), between the stone at (44, 58) and the launch at (44, 60),
/// pressed south onto the launch and did not move.
#[test]
fn test_p_never_steps_onto_a_launch_from_the_floor_hopped_over() {
    let across = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            ..Interactable::new("people", "person", (96, 175))
        }],
        ..Field::new(street().zone, (91, 178))
    };
    let mut blocked: Vec<Cell> = (160..200).filter(|&z| z != 175).map(|z| (92, z)).collect();
    blocked.push((96, 175));
    let mut rig = navigator(Want {
        blocked,
        ..on(across)
    });
    *rig.field.stones.borrow_mut() = [(90, 175)].into_iter().collect();
    *rig.field.launches.borrow_mut() = [(92, 175)].into_iter().collect();
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_none() || !path_of(&way).contains(&(92, 175)));
}

/// Victory Road's stones stand two apart over open floor, not mud: P hops them from the
/// launch at the pit's edge, over the floor between, as on Route 8.
#[test]
fn test_p_hops_from_stone_to_stone_over_open_floor() {
    let across = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            ..Interactable::new("people", "person", (101, 175))
        }],
        ..Field::new(street().zone, (90, 175))
    };
    let mut blocked: Vec<Cell> = (92..99)
        .flat_map(|x| (160..200).filter(|&z| z != 175).map(move |z| (x, z)))
        .collect();
    blocked.push((101, 175));
    let mut rig = navigator(Want {
        blocked,
        ..on(across)
    });
    let stones: HashSet<Cell> = [(93, 175), (95, 175), (97, 175)].into_iter().collect();
    *rig.field.stones.borrow_mut() = stones.clone();
    *rig.field.launches.borrow_mut() = [(91, 175), (99, 175)].into_iter().collect();
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert_eq!(last(&rig.backend), "10 east");
    assert!(way.is_some() && stones.iter().all(|stone| path_of(&way).contains(stone)));
}

/// A band of spiky ground across the chunk.
fn spikes() -> HashSet<Cell> {
    (92..98)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .collect()
}

/// A band of spiky ground across the chunk, with flat ground along each side.
fn flats() -> HashSet<Cell> {
    [90, 91, 98, 99]
        .into_iter()
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .collect()
}

/// The person east of the spikes, as Python's tests give it.
fn person_at(cell: Cell) -> Interactable {
    Interactable {
        source: 0x08D1E9A8,
        ..Interactable::new("people", "person", cell)
    }
}

/// A rock the Rhyhorn smashes.
fn rock_at(cell: Cell) -> Interactable {
    Interactable {
        code: ROCK,
        source: 0x08D21F18,
        move_model: true,
        ..Interactable::new("obstacles", "rock", cell)
    }
}

/// X's Route 9 (x_route_9_rhyhorn, spike 238): spiky ground is blocked in the cell table, and a
/// player riding the Rhyhorn, the bike's bits set, crosses it from flat ground to flat ground and
/// gets off onto plain ground. Riding at (31, 61), every way was "no path".
#[test]
fn test_p_riding_crosses_spiky_ground_and_gets_off_onto_plain_ground() {
    let riding = Field {
        interactables: vec![person_at((102, 175))],
        on_bike: true,
        ..Field::new(street().zone, (91, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(102, 175)],
        ..on(riding)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    *rig.field.flat.borrow_mut() = flats();
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "8 east, dismount 2 east");
}

/// Route 9 (spike 238): the player walked onto flat ground, faced the Rhyhorn waiting there and
/// pressed A, and the game moved them into its cell, riding. P stopped at the spikes, "then can't
/// continue".
#[test]
fn test_p_on_foot_gets_on_the_rhyhorn_waiting_on_flat_ground_to_cross_the_spikes() {
    let beside = Field {
        interactables: vec![
            Interactable {
                code: RHYHORN,
                source: 0x08D21F18,
                move_model: true,
                ..Interactable::new("people", "Rhyhorn", (90, 175))
            },
            person_at((102, 175)),
        ],
        ..Field::new(street().zone, (88, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(102, 175)],
        ..on(beside)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    *rig.field.flat.borrow_mut() = flats();
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "1 east, Rhyhorn 1 east, 9 east, dismount 2 east"
    );
}

/// Route 17 (spike 263): the player faced the Mamoswine waiting on flat ground at (66, 54) and
/// pressed A, and was moved into its cell riding, as on Route 9's Rhyhorn. P stopped at the snow,
/// "then can't continue".
#[test]
fn test_p_on_foot_gets_on_the_mamoswine_waiting_on_flat_ground_to_cross_the_snow() {
    let beside = Field {
        interactables: vec![
            Interactable {
                code: MAMOSWINE,
                source: 0x08D21F18,
                move_model: true,
                ..Interactable::new("people", "Mamoswine", (90, 175))
            },
            person_at((102, 175)),
        ],
        ..Field::new(street().zone, (88, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(102, 175)],
        ..on(beside)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    *rig.field.flat.borrow_mut() = flats();
    rig.field.ridden.set((SNOW, SNOW_FLAT));
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "1 east, Mamoswine 1 east, 9 east, dismount 2 east"
    );
}

/// Route 9 (spike 272): riding, the player's model stands in 3 by 3 cells round their own, and
/// held east along spikes beside a wall it stopped at (35, 61), the spikes going on east. P said
/// "20 north" along them, and riding through a gap two cells wide is no way at all.
#[test]
fn test_p_riding_keeps_the_ridden_pokemons_body_off_the_walls() {
    let wall: HashSet<Cell> = (160..200)
        .filter(|z| ![170, 171, 180, 181, 182].contains(z))
        .map(|z| (95, z))
        .collect();
    let riding = Field {
        interactables: vec![person_at((102, 171))],
        on_bike: true,
        ..Field::new(street().zone, (91, 171))
    };
    let mut blocked: Vec<Cell> = vec![(102, 171)];
    blocked.extend(wall.iter().copied());
    let mut rig = navigator(Want {
        blocked,
        ..on(riding)
    });
    *rig.field.spiky.borrow_mut() = spikes().difference(&wall).copied().collect();
    *rig.field.flat.borrow_mut() = flats();
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(
        way.is_some() && path_of(&way).contains(&(95, 181)) && !path_of(&way).contains(&(95, 171))
    );
}

/// Route 9 (spike 272): flat ground runs on into corners the ridden Pokémon's body does not
/// fit, as round the item ball at (58, 55); the player gets off on the flat ground and walks on.
#[test]
fn test_p_riding_gets_off_where_the_ridden_pokemon_no_longer_fits_on_flat_ground() {
    let nook: Vec<Cell> = [100, 101]
        .into_iter()
        .flat_map(|x| (160..200).filter(|&z| z != 175).map(move |z| (x, z)))
        .collect();
    let riding = Field {
        interactables: vec![person_at((103, 175))],
        on_bike: true,
        ..Field::new(street().zone, (95, 175))
    };
    let mut blocked: Vec<Cell> = vec![(103, 175)];
    blocked.extend(nook.iter().copied());
    let mut rig = navigator(Want {
        blocked,
        ..on(riding)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    let mut flat = flats();
    flat.extend([(100, 175), (101, 175)]);
    *rig.field.flat.borrow_mut() = flat;
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "3 east, dismount 4 east");
}

/// Route 17 (spike 272): a rock stands at the foot of the flat ground at (82, 92), across the
/// only way on; the Mamoswine smashes it, the player gets off beside it and walks on where it
/// stood. P said "dismount 1 south, then can't continue".
#[test]
fn test_p_riding_walks_on_over_the_rock_it_smashed_before_getting_off() {
    let nook: Vec<Cell> = [100, 101]
        .into_iter()
        .flat_map(|x| (160..200).filter(|&z| z != 175).map(move |z| (x, z)))
        .collect();
    let riding = Field {
        interactables: vec![person_at((103, 175)), rock_at((99, 175))],
        on_bike: true,
        ..Field::new(street().zone, (95, 175))
    };
    let mut blocked: Vec<Cell> = vec![(103, 175)];
    blocked.extend(nook.iter().copied());
    let mut rig = navigator(Want {
        blocked,
        ..on(riding)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    let mut flat = flats();
    flat.extend([(100, 175), (101, 175)]);
    *rig.field.flat.borrow_mut() = flat;
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 east, smash 1 east, dismount 4 east");
}

/// Route 9 (spike 238): only a player riding crosses the spikes, so with nothing to ride the way
/// goes round them, here past the chunk, never across.
#[test]
fn test_p_on_foot_with_no_rhyhorn_takes_spiky_ground_for_a_wall() {
    let alone = Field {
        interactables: vec![person_at((102, 175))],
        ..Field::new(street().zone, (88, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(102, 175)],
        ..on(alone)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    *rig.field.flat.borrow_mut() = flats();
    rig.press(PATHFIND);
    let way = guidance(&rig);
    let spiky = spikes();
    assert!(way.is_some() && !path_of(&way).iter().any(|cell| spiky.contains(cell)));
}

/// Route 9 (spike 238): two rocks close the only way east across the spikes at x 51, and the
/// player smashed them riding, pressing A at each: they were gone from the list after 103 s, and
/// the player at (58, 59) by 130 s. P riding stopped at them, "then can't continue". The smash
/// is said where the ridden Pokémon's body first reaches the rock (spike 272).
#[test]
fn test_p_riding_smashes_a_rock_standing_in_the_only_way_across_the_spikes() {
    let wall: HashSet<Cell> = (160..200)
        .filter(|z| ![174, 175, 176].contains(z))
        .map(|z| (94, z))
        .collect();
    let riding = Field {
        interactables: vec![person_at((102, 175)), rock_at((94, 175))],
        on_bike: true,
        ..Field::new(street().zone, (91, 175))
    };
    let mut blocked: Vec<Cell> = vec![(102, 175)];
    blocked.extend(wall.iter().copied());
    let mut rig = navigator(Want {
        blocked,
        ..on(riding)
    });
    *rig.field.spiky.borrow_mut() = spikes().difference(&wall).copied().collect();
    *rig.field.flat.borrow_mut() = flats();
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "1 east, smash 1 east, 6 east, dismount 2 east"
    );
}

/// Route 9 (spike 238): a rock is faced and smashed with A, so a way round it a step or two longer
/// is taken, as P goes round a cracked boulder, the ridden Pokémon's body kept clear of it
/// (spike 272).
#[test]
fn test_p_riding_goes_round_a_rock_where_that_costs_less_than_smashing_it() {
    let riding = Field {
        interactables: vec![person_at((102, 175)), rock_at((94, 176))],
        on_bike: true,
        ..Field::new(street().zone, (91, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(102, 175)],
        ..on(riding)
    });
    *rig.field.spiky.borrow_mut() = spikes();
    *rig.field.flat.borrow_mut() = flats();
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(
        way.is_some()
            && !path_of(&way)
                .iter()
                .any(|&(x, z)| (93..=95).contains(&x) && (175..=177).contains(&z))
    );
    assert!(!last(&rig.backend).contains("smash"));
}

/// Route 9 (spike 238): only the Rhyhorn smashes a rock, so on foot one in the gap into a pen is in
/// the way, as before.
#[test]
fn test_p_on_foot_takes_a_rock_for_somebody_in_the_way() {
    let gapped = Field {
        interactables: vec![
            Interactable {
                move_model: true,
                ..person_at((95, 182))
            },
            rock_at((95, 177)),
        ],
        ..Field::new(street().zone, (95, 175))
    };
    let mut blocked = pen(None);
    blocked.push((96, 177));
    let mut rig = navigator(Want {
        blocked,
        ..on(gapped)
    });
    *rig.field.spiky.borrow_mut() = (80..120).map(|x| (x, 199)).collect();
    *rig.field.flat.borrow_mut() = HashSet::from([(95, 177)]);
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "1 south, then can't continue, rock in the way"
    );
}

/// Where one of X's Cyllage Gym's rock walls meets the floor, blocked (x_gym_2, spike 245).
const FACE: i64 = 0x59000001;
/// The step off a wall's face east onto the ledge at its side, open.
const OFF_EAST: i64 = 0x51000020;
const LEDGE: Cell = (111, 172);

fn wall_ledge() -> Interactable {
    Interactable {
        source: 0,
        ..Interactable::new("climbing", "wall ledge", LEDGE)
    }
}

/// A person standing in `cell`, by the model `source`.
fn somebody(cell: Cell, source: i64) -> Interactable {
    Interactable {
        source,
        move_model: true,
        ..Interactable::new("people", "person", cell)
    }
}

/// The Gym's first wall, its rows 31 and 32 moved into the fake chunk (spike 245): blue spots at
/// (105, 172) and (106, 172) at its foot, 0, and the ledge at its side, (111, 172) at 54, stepped
/// onto east off (110, 172), a drop on foot; the face along row 171, and the ledge walled in but
/// for the face. The player stands at `level`. A `wide` ledge goes on to (112, 172), two spots
/// along the face as (29, 27) and (29, 28) are.
fn gym_wall(rig: &Rig, level: Option<f64>, wide: bool) {
    let end = if wide { 113 } else { 112 };
    let heights: IndexMap<Cell, f64> = (111..end)
        .flat_map(|x| [((x, 171), 54.0), ((x, 172), 54.0)])
        .collect();
    let mut words: IndexMap<Cell, i64> = (105..end)
        .map(|x| {
            let word = if x == 105 || x == 106 || x >= 111 {
                FACE
            } else {
                BLOCKED
            };
            ((x, 171), word)
        })
        .collect();
    words.extend((105..end).map(|x| ((x, 172), if x == 110 { OFF_EAST } else { 0 })));
    let table: IndexMap<Cell, (i64, Option<f64>)> = words
        .iter()
        .map(|(&cell, &word)| {
            (
                cell,
                (word, Some(heights.get(&cell).copied().unwrap_or(0.0))),
            )
        })
        .collect();
    let climbing = xy::climbing();
    *rig.field.walls.borrow_mut() = Arc::new(Walls::found(
        &table,
        climbing.face,
        &climbing.sideways,
        &climbing.slides,
    ));
    let mut blocked = rig.field.blocked.borrow_mut();
    blocked.extend(
        words
            .iter()
            .filter(|&(_, &word)| word & BLOCKED != 0)
            .map(|(&cell, _)| cell),
    );
    blocked.insert((end, 172));
    blocked.extend((111..end).map(|x| (x, 173)));
    *rig.field.cliffs.borrow_mut() = HashSet::from([((110, 172), LEDGE), (LEDGE, (110, 172))]);
    rig.field.level.set(level);
}

/// The top of a slide down one of Cyllage Gym's walls, open (x_gym_2_slide, spike 245).
const SLIDE: i64 = 0x8A000020;

/// The Gym's two slides south of Grant, its columns 14 to 16 and rows 18 to 33 moved into the
/// fake chunk (spike 245): the floor at 198, the first slide's top at 189 in row 170 and its
/// blocked cells falling 18 a row to 117, the floor between at 108, the second's top at 99 in
/// row 177 and its cells falling to 9, then the floor at 0; walls either side of each slide.
fn gym_slides(rig: &Rig) {
    let heights = [
        198.0, 198.0, 189.0, 171.0, 153.0, 135.0, 117.0, 108.0, 108.0, 99.0, 81.0, 63.0, 45.0,
        27.0, 9.0, 0.0,
    ];
    let rows: HashSet<i64> = (170..175).chain(177..183).collect();
    let mut table: IndexMap<Cell, (i64, Option<f64>)> = IndexMap::new();
    for x in 94..97 {
        for (z, &height) in (168..184).zip(heights.iter()) {
            let word = if z == 170 || z == 177 {
                SLIDE
            } else if rows.contains(&z) {
                BLOCKED
            } else {
                0
            };
            table.insert((x, z), (word, Some(height)));
        }
    }
    let climbing = xy::climbing();
    *rig.field.walls.borrow_mut() = Arc::new(Walls::found(
        &table,
        climbing.face,
        &climbing.sideways,
        &climbing.slides,
    ));
    let mut blocked = rig.field.blocked.borrow_mut();
    blocked.extend(
        table
            .iter()
            .filter(|&(_, &(word, _))| word & BLOCKED != 0)
            .map(|(&cell, _)| cell),
    );
    for x in [93, 97] {
        blocked.extend(rows.iter().map(|&z| (x, z)));
    }
}

/// Cyllage Gym (x_gym_2_slide, spike 245): south of Grant the player stepped onto the top of a
/// slide at (16, 20) and was carried down it onto the floor at (16, 25), walked on onto the next
/// and was carried down onto (16, 33), where P had said the long way round. A slide carries the
/// player one way only, so a way up goes round.
#[test]
fn test_p_goes_down_a_gyms_slides_and_never_up_one() {
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((96, 186), 0x08D1E9A8)],
        ..Field::new(street().zone, (96, 168))
    }));
    gym_slides(&rig);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 south, slide 5 south, 2 south, slide 6 south, 2 south"
    );
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((96, 166), 0x08D1E9A8)],
        ..Field::new(street().zone, (96, 185))
    }));
    gym_slides(&rig);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    let slides = rig.field.walls.borrow().clone();
    assert!(
        way.is_some()
            && !path_of(&way)
                .iter()
                .any(|cell| slides.slides.contains_key(cell))
    );
    let said = last(&rig.backend);
    assert!(!said.contains("slide") && !said.contains("can't continue"));
}

/// A cell of one of Shalour City Gym's grind rails, blocked (x_gym_3, spike 247).
const RAIL: i64 = 0x8C000021;
/// The cell past a rail's end, open, that it is skated onto from.
const RAIL_END: i64 = 0x8B000020;

/// Grind rails laid in the fake chunk, a table of words a floor, their cells blocked. `across`
/// walls off columns 91 to 101 but for what the floors open there, so the rails are the one way
/// across, as the entrance's rail is the one way north in Shalour Gym (spike 247).
///
/// Python's `across` defaults to True.
fn gym_rails(rig: &Rig, floors: &[IndexMap<Cell, i64>], across: bool) {
    *rig.field.grinds.borrow_mut() = Arc::new(GrindRails::found(
        floors,
        xy::GRINDING.rail,
        xy::GRINDING.end,
    ));
    let mut blocked = rig.field.blocked.borrow_mut();
    let words = || floors.iter().flat_map(|floor| floor.iter());
    blocked.extend(
        words()
            .filter(|&(_, &word)| word & BLOCKED != 0)
            .map(|(&cell, _)| cell),
    );
    let opened: HashSet<Cell> = words()
        .filter(|&(_, &word)| word & BLOCKED == 0)
        .map(|(&cell, _)| cell)
        .collect();
    if across {
        for x in 91..102 {
            for z in 160..200 {
                if !opened.contains(&(x, z)) {
                    blocked.insert((x, z));
                }
            }
        }
    }
}

/// Lays Route 12's pasture on the fake field, everything else a wall: meadow three rows deep
/// from (85, 170) to (99, 172), its west end two rows deep, a ledge going down west across it
/// at x 92 with the strip at its foot, and `plain` ground beside it.
fn pasture(rig: &Rig, plain: &[Cell]) {
    let field = &rig.field;
    let mut meadow: HashSet<Cell> = (85..100)
        .flat_map(|x| [170, 171, 172].into_iter().map(move |z| (x, z)))
        .filter(|&(x, z)| x > 92 || z < 172)
        .collect();
    let west_ledges: HashSet<Cell> = HashSet::from([(92, 170), (92, 171)]);
    let strips: HashSet<Cell> = [89, 90, 91]
        .into_iter()
        .flat_map(|x| [170, 171].into_iter().map(move |z| (x, z)))
        .collect();
    meadow.retain(|cell| !west_ledges.contains(cell) && !strips.contains(cell));
    let mut opened: HashSet<Cell> = meadow.union(&strips).copied().collect();
    opened.extend(plain.iter().copied());
    let mut blocked = field.blocked.borrow_mut();
    for x in 80..120 {
        for z in 160..200 {
            if !opened.contains(&(x, z)) {
                blocked.insert((x, z));
            }
        }
    }
    *field.meadow.borrow_mut() = meadow;
    *field.west_ledges.borrow_mut() = west_ledges;
    *field.strips.borrow_mut() = strips;
}

/// Plain ground running east off the pasture's south row, up to whoever stands at (105, 172).
fn lane() -> Vec<Cell> {
    (100..105).map(|x| (x, 172)).collect()
}

/// Y's Route 12 (y_route12_skiddo, spike 332): a Skiddo is got on by walking into it, keeps to
/// the pasture, and jumps a ledge up as well as down, its body's two cells and the ledge at
/// once; B puts the player beside its rear, south of it facing east. The ball at (583, 522),
/// walled in but for a ledge, was "no path".
#[test]
fn test_p_gets_on_a_skiddo_jumps_the_ledge_up_and_gets_off_to_walk_on() {
    let beside = Field {
        interactables: vec![
            Interactable {
                size: (2, 2),
                code: SKIDDO,
                source: 0x08D21F18,
                move_model: true,
                ..Interactable::new("people", "Skiddo", (87, 170))
            },
            Interactable {
                source: 0x08D1E9A8,
                ..Interactable::new("people", "person", (105, 172))
            },
        ],
        ..Field::new(street().zone, (85, 170))
    };
    let mut rig = navigator(Want {
        blocked: vec![(105, 172)],
        ..on(beside)
    });
    pasture(&rig, &lane());
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "1 east, Skiddo 1 east, 11 east, dismount, 6 east"
    );
}

#[test]
fn test_p_on_foot_jumps_no_ledge_up_where_no_skiddo_waits() {
    let on_foot = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            ..Interactable::new("people", "person", (105, 172))
        }],
        ..Field::new(street().zone, (85, 170))
    };
    let mut rig = navigator(Want {
        blocked: vec![(105, 172)],
        ..on(on_foot)
    });
    pasture(&rig, &lane());
    rig.press(PATHFIND);
    assert!(last(&rig.backend).ends_with("then can't continue"));
}

/// Route 12 (y_route12_skiddo): got off in front of the gap one cell wide to the Shiny
/// Stone, the Skiddo stood in it, "Skiddo in the way". The way gets off a cell short, where
/// its body leaves the gap's mouth open, and walks round it.
#[test]
fn test_p_leaves_the_skiddo_where_it_is_not_in_the_way_on() {
    let riding = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            ..Interactable::new("people", "person", (105, 170))
        }],
        on_bike: true,
        ride: Some(xy::skiddo().ride),
        ..Field::new(street().zone, (93, 170))
    };
    let mut rig = navigator(Want {
        blocked: vec![(105, 170)],
        ..on(riding)
    });
    let plain: Vec<Cell> = (100..105).map(|x| (x, 170)).collect();
    pasture(&rig, &plain);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "4 east, dismount, 2 east, 2 north, 5 east"
    );
    let way = path_of(&guidance(&rig));
    assert!(!way.is_empty() && !way.contains(&(98, 170)) && way.contains(&(99, 171)));
}

/// Route 12 (y_route12_skiddo): the bike sets the same bits over the same meadow, its ride
/// 2, and the Skiddo's 6 stays a poll or two after the bits clear as the player gets off.
#[test]
fn test_a_skiddo_is_ridden_by_the_ride_the_game_numbers_not_by_the_bike_s_bits() {
    let at = |on_bike: bool, ride: i64| Field {
        on_bike,
        ride: Some(ride),
        ..Field::new(street().zone, (93, 170))
    };
    assert!(xy::skiddo().riding(&at(true, 6)));
    assert!(!xy::skiddo().riding(&at(true, 2)));
    assert!(!xy::skiddo().riding(&at(false, 6)));
}

/// A row of a rail's cells, `RAIL` each, from `xs`.
fn rail_row(xs: std::ops::Range<i64>, z: i64) -> impl Iterator<Item = (Cell, i64)> {
    xs.map(move |x| ((x, z), RAIL))
}

/// Shalour City Gym (x_gym_3, spike 247): the player skated north onto the rail's end cell and
/// was carried along it to the far end in about 1.7 s. Its rails bend a cell at a time, so a ride
/// is said by where it lands, from the end cell it is skated onto at.
#[test]
fn test_p_rides_a_grind_rail_end_to_end_and_says_it_as_one_leg() {
    let mut rail: IndexMap<Cell, i64> = IndexMap::from([((90, 180), RAIL_END)]);
    rail.extend(rail_row(91..97, 180));
    rail.extend([((97, 181), RAIL), ((98, 182), RAIL)]);
    rail.extend(rail_row(99..102, 182));
    rail.insert((102, 182), RAIL_END);
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((105, 182), 0x08D1E9A8)],
        ..Field::new(street().zone, (87, 180))
    }));
    gym_rails(&rig, &[rail], true);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "3 east, grind the rail 12 east 2 south, 2 east"
    );
}

/// Shalour Gym's entrance rail runs up a corridor of open floor either side (spike 247): a rail
/// is got onto only from its end cell, in line, and left only at its far end, so a way across it
/// goes round by an end cell.
#[test]
fn test_p_never_gets_onto_a_grind_rail_sideways_nor_off_one_halfway() {
    let mut rail: IndexMap<Cell, i64> = IndexMap::from([((90, 180), RAIL_END)]);
    rail.extend(rail_row(91..102, 180));
    rail.insert((102, 180), RAIL_END);
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((95, 182), 0x08D1E9A8)],
        ..Field::new(street().zone, (95, 179))
    }));
    gym_rails(&rig, &[rail], false);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    let rails = rig.field.grinds.borrow().clone();
    assert!(way.is_some() && !path_of(&way).iter().any(|cell| rails.cells.contains(cell)));
    let said = last(&rig.backend);
    assert!(!said.contains("grind") && !said.contains("can't continue"));
}

/// Shalour Gym's way out has an end cell only at its top, by the centre, and lands on the
/// floor by the entrance: "take the south rail out" (spike 247). It is ridden from that end alone.
#[test]
fn test_p_rides_a_rail_with_one_end_cell_only_from_it() {
    let mut rail: IndexMap<Cell, i64> = IndexMap::from([((90, 175), RAIL_END)]);
    rail.extend(rail_row(91..102, 175));
    rail.insert((102, 175), 0);
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((105, 175), 0x08D1E9A8)],
        ..Field::new(street().zone, (87, 175))
    }));
    gym_rails(&rig, std::slice::from_ref(&rail), true);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "3 east, grind the rail 12 east, 2 east");
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((85, 175), 0x08D1E9A8)],
        ..Field::new(street().zone, (104, 175))
    }));
    gym_rails(&rig, &[rail], true);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    let rails = rig.field.grinds.borrow().clone();
    assert!(way.is_some() && !path_of(&way).iter().any(|cell| rails.cells.contains(cell)));
}

/// Shalour Gym's rail from (30, 49) crosses its way out at (40, 55), one on floor 0 and one on
/// floor 1 (spike 247): a ride goes on along the rail it is on, so the pocket only the other rail
/// lands in is out of reach from this one.
#[test]
fn test_p_never_changes_rails_where_two_cross() {
    let mut floor: IndexMap<Cell, i64> = IndexMap::from([((90, 178), RAIL_END)]);
    floor.extend(rail_row(91..102, 178));
    floor.insert((102, 178), RAIL_END);
    floor.extend((184..187).map(|z| ((96, z), 0)));
    let mut upper: IndexMap<Cell, i64> = IndexMap::from([((96, 172), RAIL_END)]);
    upper.extend((173..184).map(|z| ((96, z), RAIL)));
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((96, 187), 0x08D1E9A8)],
        ..Field::new(street().zone, (87, 178))
    }));
    gym_rails(&rig, &[floor, upper], true);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_some() && !path_of(&way).contains(&(96, 179)));
    assert!(last(&rig.backend).contains("can't continue"));
}

/// With Shalour Gym's centre shut, P to the gym leader's spot rode a rail 5 cells of 14 and
/// stopped on it, "grind the rail 5 west, then can't continue", that cell being nearest the
/// centre (spike 247). A ride goes to its end, so a way that falls short ends where the player can
/// stand, off the rail.
#[test]
fn test_p_short_of_a_thing_never_stops_on_a_grind_rail() {
    let mut rail: IndexMap<Cell, i64> = IndexMap::from([((90, 180), RAIL_END)]);
    rail.extend(rail_row(91..102, 180));
    rail.insert((102, 180), RAIL_END);
    rail.extend((183..186).map(|z| ((96, z), 0)));
    let mut rig = navigator(on(Field {
        interactables: vec![somebody((96, 186), 0x08D1E9A8)],
        ..Field::new(street().zone, (87, 180))
    }));
    gym_rails(&rig, &[rail], true);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    let rails = rig.field.grinds.borrow().clone();
    assert!(way.is_some() && !rails.cells.contains(path_of(&way).last().unwrap()));
    assert!(last(&rig.backend).contains("can't continue"));
}

const COUMARINE_GYM: i64 = 0xBF;

/// Vines on the fake stacked ground, as the reader finds Coumarine Gym's (spike 250).
fn gym_vines(rig: &Rig, ends: &[End]) {
    *rig.field.vines.borrow_mut() = Arc::new(Vines::found(ends));
}

/// `End(number, cell, height, swing, stand, faces)`.
fn end(number: i64, cell: Cell, height: f64, swing: bool, stand: Cell, faces: &'static str) -> End {
    End {
        number,
        cell,
        height,
        swing,
        stand,
        faces,
    }
}

/// Ramos, the Gym's leader, standing in `cell` at `height`.
fn ramos(cell: Cell, height: f64) -> Interactable {
    Interactable {
        height: Some(height),
        ..somebody(cell, 0x08D1E9A8)
    }
}

/// Coumarine City Gym (x_gym_4_climbed, spike 250): the player faced north at (59.6, 73.4) at
/// 3, under the vine at (59.6, 72.4), pressed A and landed at (59.6, 74.4) at 148, the spot of
/// its other end at 145. The step that grabs it and the climb are one leg, said with the way
/// faced.
#[test]
fn test_p_climbs_a_vine_up_from_its_spot_and_goes_on_from_the_other_ends() {
    let mut rig = navigator(on(Field {
        interactables: vec![ramos((94, 177), 145.0)],
        ..Field::new(COUMARINE_GYM, (90, 180))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for z in [175, 176, 178, 179, 180] {
            floors.insert((90, z), (Some(0.0), None));
        }
        floors.insert((90, 177), (Some(0.0), Some(145.0)));
        for x in 91..95 {
            floors.insert((x, 177), (None, Some(145.0)));
        }
    }
    rig.field.level.set(Some(0.0));
    gym_vines(
        &rig,
        &[
            end(0x1B, (90, 176), 145.0, false, (90, 177), "north"),
            end(0x1C, (90, 175), 0.0, false, (90, 176), "north"),
        ],
    );
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "4 north, face north, climb the vine up, 3 east"
    );
}

/// Coumarine Gym's swinging vines hang off the two ends of a gap between platforms of one
/// level, each touching the end at a corner: x_gym_4_climbed's player swung from (64.8, 74.2)
/// to (71.2, 67.8), the ends of the platforms either side, ten times so (spike 250).
#[test]
fn test_p_swings_on_a_vine_from_the_end_of_a_platform_to_the_next_ones() {
    let mut rig = navigator(on(Field {
        interactables: vec![ramos((99, 180), 145.0)],
        ..Field::new(COUMARINE_GYM, (90, 180))
    }));
    for x in [90, 91, 92, 96, 97, 98, 99] {
        rig.field
            .floors
            .borrow_mut()
            .insert((x, 180), (Some(145.0), None));
    }
    rig.field.level.set(Some(145.0));
    gym_vines(
        &rig,
        &[
            end(1, (93, 179), 145.0, true, (92, 180), "east"),
            end(2, (95, 179), 145.0, true, (96, 180), "west"),
        ],
    );
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 east, face east, swing on the vine, 2 east"
    );
}

/// Climbing Coumarine Gym guided by P (spike 250): every press said all 17 vines to
/// Ramos and the legs between them, again after every step. The way is said as far as its
/// first vine, and then how many more it rides.
#[test]
fn test_a_way_up_several_vines_is_said_as_far_as_the_first_and_how_many_more() {
    let mut rig = navigator(on(Field {
        interactables: vec![ramos((100, 177), 145.0)],
        ..Field::new(COUMARINE_GYM, (90, 180))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for z in [175, 176, 178, 179, 180] {
            floors.insert((90, z), (Some(0.0), None));
        }
        floors.insert((90, 177), (Some(0.0), Some(145.0)));
        for x in [91, 92, 96, 97, 98, 99] {
            floors.insert((x, 177), (None, Some(145.0)));
        }
    }
    rig.field.level.set(Some(0.0));
    gym_vines(
        &rig,
        &[
            end(0x1B, (90, 176), 145.0, false, (90, 177), "north"),
            end(0x1C, (90, 175), 0.0, false, (90, 176), "north"),
            end(1, (93, 176), 145.0, true, (92, 177), "east"),
            end(2, (95, 176), 145.0, true, (96, 177), "west"),
        ],
    );
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "4 north, face north, climb the vine up, then 1 more vine"
    );
}

/// Coumarine Gym (x_gym_4_climbed, spike 250): the way to Ramos climbs the ground's vine from
/// (59, 73) into (59, 72) and walks the same two cells again at 720, which P said as a second
/// climb, "1 east, 2 north, face north, climb the vine up, 2 north".
#[test]
fn test_a_vine_climbed_is_said_once_where_the_way_walks_its_cells_again_higher_up() {
    let mut rig = navigator(on(Field {
        interactables: vec![ramos((90, 172), 145.0)],
        ..Field::new(COUMARINE_GYM, (90, 178))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for z in [176, 178] {
            floors.insert((90, z), (Some(0.0), Some(145.0)));
        }
        floors.insert((90, 177), (Some(0.0), Some(145.0)));
        for z in [173, 174, 175] {
            floors.insert((90, z), (None, Some(145.0)));
        }
    }
    rig.field.level.set(Some(0.0));
    gym_vines(
        &rig,
        &[
            end(0x1B, (91, 177), 145.0, false, (90, 177), "east"),
            end(0x1C, (90, 175), 0.0, false, (90, 176), "north"),
        ],
    );
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 north, face north, climb the vine up, 4 north"
    );
}

/// Coumarine Gym's top level, 720, walks over (59, 72), where the vine at 0 stopped the player
/// (spike 250): a vine is in the way only at its own level, and there only grabbed.
#[test]
fn test_a_vines_cell_is_floor_on_another_level_and_never_walked_into_at_its_own() {
    for (level, said_as) in [(145.0, "4 east"), (0.0, "1 south, 5 east")] {
        let mut rig = navigator(on(Field {
            interactables: vec![ramos((93, 175), level)],
            ..Field::new(COUMARINE_GYM, (88, 175))
        }));
        {
            let mut floors = rig.field.floors.borrow_mut();
            for x in 88..94 {
                floors.insert((x, 175), (Some(0.0), Some(145.0)));
                floors.insert((x, 176), (Some(0.0), None));
            }
            floors.insert((90, 173), (None, Some(145.0)));
        }
        rig.field.level.set(Some(level));
        gym_vines(
            &rig,
            &[
                end(0x1B, (90, 174), 145.0, false, (90, 173), "south"),
                end(0x1C, (90, 175), 0.0, false, (90, 176), "north"),
            ],
        );
        rig.press(PATHFIND);
        assert_eq!(last(&rig.backend), said_as, "level {level}");
    }
}

/// A teleporter as the reader lists Laverre Gym's (spike 258).
fn panel(i: i64, cell: Cell, height: f64, lands: Cell, landing: f64) -> Interactable {
    Interactable {
        source: place_source(TRIGGER_SOURCE, i).unwrap(),
        height: Some(height),
        arrival: Some(lands),
        landing: Some(landing),
        ..Interactable::new("signs", "teleporter", cell)
    }
}

/// A pair of panels each putting the player on the other, one from by the player up to the far
/// side of the room above, and a pair from there down to the room past it.
fn laverre_panels() -> Vec<Interactable> {
    vec![
        panel(0, (94, 172), 0.0, (100, 172), 90.0),
        panel(1, (100, 172), 90.0, (94, 172), 0.0),
        panel(2, (91, 172), 0.0, (103, 171), 90.0),
        panel(3, (104, 174), 90.0, (110, 172), 0.0),
        panel(4, (110, 172), 0.0, (104, 174), 90.0),
    ]
}

/// Three rooms of Laverre Gym's side by side, the middle a floor above the others and no floor
/// joining them, x 90 to 94 at 0, 100 to 104 at 90 and 110 to 114 at 0, z 170 to 174, with
/// `LAVERRE_PANELS` and `items`, the player at `at` on the floor at `level` (spike 258).
///
/// Python's `at` and `level` default to (92, 172) and 0.0.
fn laverre_gym(items: &[Interactable], at: Cell, level: f64) -> (Rig, Field) {
    let r#where = Field {
        interactables: laverre_panels()
            .into_iter()
            .chain(items.iter().cloned())
            .collect(),
        height: Some(level),
        ..Field::new(xy::LAVERRE_GYM, at)
    };
    let rig = navigator(on(r#where.clone()));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for z in 170..175 {
            for x in (90..95).chain(110..115) {
                floors.insert((x, z), (Some(0.0), None));
            }
            for x in 100..105 {
                floors.insert((x, z), (None, Some(90.0)));
            }
        }
    }
    rig.field.level.set(Some(level));
    (rig, r#where)
}

fn gym_way(rig: &Rig, r#where: &Field, item: &Interactable) -> (Ground, Vec<pathfind::Step>) {
    let ground = rig.field.ground(r#where).unwrap();
    let way = ground
        .find(
            r#where.cell,
            &ground.goals(item).unwrap(),
            "",
            Some(item),
            false,
            None,
        )
        .unwrap()
        .expect("a way");
    (ground, way)
}

/// Laverre Gym (spike 258): a teleporter stepped onto puts the player on its partner's panel on
/// the floor above, and the way goes on from there, that panel doing nothing until stepped off
/// and back onto.
#[test]
fn test_a_way_through_a_teleporter_goes_on_from_its_partner_which_does_not_fire() {
    let grant = Interactable {
        height: Some(90.0),
        ..somebody((100, 170), 0x08D1E9A8)
    };
    let (rig, r#where) = laverre_gym(std::slice::from_ref(&grant), (92, 172), 0.0);
    let (ground, path) = gym_way(&rig, &r#where, &grant);
    assert_eq!(
        pathfind::cells(&path),
        vec![(92, 172), (93, 172), (94, 172), (100, 172), (100, 171)]
    );
    assert_eq!(ground.walked(&path).unwrap(), vec![0, 0, 0, 1, 1]);
    assert_eq!(
        ground.named(&path, &|_| Ok(String::new())).unwrap(),
        IndexMap::from([(3, "teleporter".to_string())])
    );
}

/// The distance to the goals is no measure of a way across a teleporter: the one a step west,
/// away from the person, puts the player beside them, where the nearer the person as the crow
/// flies leaves 3 east 1 north to walk.
#[test]
fn test_of_two_teleporters_the_way_takes_the_cheaper_however_far_from_the_goal_it_stands() {
    let grant = Interactable {
        height: Some(90.0),
        ..somebody((103, 170), 0x08D1E9A8)
    };
    let (rig, r#where) = laverre_gym(std::slice::from_ref(&grant), (92, 172), 0.0);
    assert_eq!(
        pathfind::cells(&gym_way(&rig, &r#where, &grant).1),
        vec![(92, 172), (91, 172), (103, 171)]
    );
}

/// Ctrl and P's walk out follows teleporters as P does, and a teleporter nothing puts the
/// player onto is reached as a way to it ends on it.
#[test]
fn test_the_walk_out_reaches_the_room_a_teleporter_leads_to_and_the_teleporter() {
    let (rig, r#where) = laverre_gym(&[], (92, 172), 0.0);
    let reached = rig
        .field
        .ground(&r#where)
        .unwrap()
        .reached((92, 172), &[(104, 174), (91, 172)])
        .unwrap();
    assert_eq!(reached[&(104, 174)], HashSet::from([1]));
    assert_eq!(reached[&(91, 172)], HashSet::from([0]));
}

/// Laverre Gym (spike 258): the way to a person two rooms off is said as far as the first
/// teleporter, then how many more it takes.
#[test]
fn test_p_says_a_way_through_teleporters_as_far_as_the_first_and_how_many_more() {
    let grant = Interactable {
        height: Some(0.0),
        ..somebody((113, 172), 0x08D1E9A8)
    };
    let (mut rig, r#where) = laverre_gym(std::slice::from_ref(&grant), (92, 172), 0.0);
    let heard: RefCell<Vec<String>> = RefCell::new(Vec::new());
    rig.nav
        .guide
        .to(
            &r#where,
            &grant,
            &|line: &str| heard.borrow_mut().push(line.to_string()),
            "",
            false,
            None,
            false,
            true,
            None,
        )
        .unwrap();
    assert_eq!(
        heard.into_inner(),
        vec!["1 west, teleporter, then 1 more teleporter"]
    );
}

/// The player at `cell` at `height`, the runtime following them as it polls.
fn gym_step(rig: &mut Rig, cell: Cell, height: f64) {
    {
        let mut slot = rig.field.r#where.borrow_mut();
        let was = slot.as_ref().expect("a field").clone();
        *slot = Some(Field {
            cell,
            height: Some(height),
            ..was
        });
    }
    let r#where = rig.field.poll().unwrap().expect("a field");
    rig.nav.follow(&r#where).unwrap();
}

/// ADR-0024: a teleport keeps the player's model (spike 258), and the way goes on across it.
#[test]
fn test_guiding_says_nothing_on_a_teleporter_and_the_next_leg_where_it_puts_the_player() {
    let grant = Interactable {
        height: Some(90.0),
        ..somebody((100, 170), 0x08D1E9A8)
    };
    let (mut rig, r#where) = laverre_gym(std::slice::from_ref(&grant), (92, 172), 0.0);
    let heard: RefCell<Vec<String>> = RefCell::new(Vec::new());
    rig.nav
        .guide
        .to(
            &r#where,
            &grant,
            &|line: &str| heard.borrow_mut().push(line.to_string()),
            "",
            false,
            None,
            false,
            true,
            None,
        )
        .unwrap();
    for (cell, height) in [
        ((93, 172), 2.0),
        ((94, 172), 2.0),
        ((100, 172), 92.0),
        ((100, 171), 92.0),
    ] {
        gym_step(&mut rig, cell, height);
    }
    let mut all = heard.into_inner();
    all.extend(said(&rig.backend));
    assert_eq!(
        all,
        vec!["2 east, teleporter, 1 north", "1 north", "person, 1 north"]
    );
}

/// Laverre Gym's floors are the same cells: a teleporter off the way can put the player on a
/// cell of it on another floor, which is not that far along.
#[test]
fn test_a_cell_the_way_walks_on_two_floors_is_along_it_on_the_floor_the_player_is_on() {
    let guidance = Guidance {
        key: ("people".to_string(), "person".to_string(), 0, None),
        name: "person".to_string(),
        visit: None,
        path: vec![(1, 1), (2, 1), (1, 1)],
        legs: vec![
            Leg::new(pathfind::EAST, 1, 1),
            Leg::new(pathfind::WEST, 1, 2),
        ],
        floors: vec![0, 0, 1],
        cell: (2, 1),
        leg: 1,
        camera: None,
        seen: None,
        since: 0.0,
        hm: false,
        ice: false,
        short: false,
        blocker: String::new(),
        asked: true,
        push: None,
        place: None,
        still: 0.0,
        judged: None,
        nudge: None,
        crossings: IndexMap::new(),
        boulders: Vec::new(),
        waiting: false,
    };
    assert_eq!(
        [
            guidance.at((1, 1), 1, &None).unwrap(),
            guidance.at((1, 1), 0, &None).unwrap(),
            guidance.at((1, 1), ANY_FLOOR, &None).unwrap()
        ],
        [Some(2), Some(0), Some(2)]
    );
    assert_eq!(guidance.at((2, 1), 1, &None).unwrap(), None);
}

/// X's Cyllage Gym (x_gym_2, spike 245): the player walked from the entrance to the blue spot at
/// (25, 32), climbed up in place from 3 to 57, three handholds, went east along the face and
/// stepped off east onto the ledge (31, 32) at 54, a drop from the floor on foot.
#[test]
fn test_p_climbs_a_wall_from_a_blue_spot_onto_the_ledge_at_its_side() {
    let floor = Field {
        interactables: vec![wall_ledge()],
        ..Field::new(street().zone, (100, 179))
    };
    let mut rig = navigator(on(floor));
    gym_wall(&rig, None, false);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "7 north, 5 east, climb 3 up, 6 east");
}

/// Cyllage Gym's ledge at (29, 27) and (29, 28) is two spots along its face's line (spike 245).
/// A way that steps off the face onto it and walks on along it climbs up first, and walks the
/// rest: P said "climb 6 south, 1 south" on the way to Grant, with no handholds.
#[test]
fn test_p_climbs_up_onto_a_wide_ledge_and_walks_on_along_it() {
    let floor = Field {
        interactables: vec![Interactable {
            source: 0,
            ..Interactable::new("climbing", "wall ledge", (112, 172))
        }],
        ..Field::new(street().zone, (100, 179))
    };
    let mut rig = navigator(on(floor));
    gym_wall(&rig, None, true);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "7 north, 5 east, climb 3 up, 6 east, 1 east"
    );
}

/// Cyllage Gym (spike 245): back from the ledge at 57, the player went west along the face and
/// climbed down at the blue spot (25, 32) to 3, then walked off west onto (24, 32).
#[test]
fn test_p_climbs_down_from_the_ledge_and_says_the_holds_at_the_foot() {
    let ledge = Field {
        interactables: vec![somebody((103, 172), 0x08D1E9A8)],
        ..Field::new(street().zone, LEDGE)
    };
    let mut rig = navigator(on(ledge));
    gym_wall(&rig, Some(57.0), false);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "climb 6 west, climb 3 down, 1 west");
    let cells: Vec<Cell> = (105..111).rev().map(|x| (x, 172)).collect();
    step(&mut rig, &cells);
    assert_eq!(last(&rig.backend), "climb 3 down, 1 west");
}

/// Guiding says each leg as the player reaches it (ADR-0024), and a climb up is in place: the
/// cell does not change from 3 to 57 at (25, 32) (spike 245). So its handholds are said with the
/// leg along the face, as the player reaches the spot, and nothing more until the ledge.
#[test]
fn test_p_following_a_climb_says_the_holds_up_as_the_player_reaches_the_blue_spot() {
    let floor = Field {
        interactables: vec![wall_ledge()],
        ..Field::new(street().zone, (100, 179))
    };
    let mut rig = navigator(on(floor));
    gym_wall(&rig, None, false);
    rig.press(PATHFIND);
    let way = guidance(&rig).unwrap();
    let mut cells: Vec<Cell> = (172..179).rev().map(|z| (100, z)).collect();
    cells.extend((101..106).map(|x| (x, 172)));
    step(&mut rig, &cells);
    assert_eq!(from(&rig.backend, 1), ["5 east", "climb 3 up, 6 east"]);
    let cells: Vec<Cell> = (106..111).map(|x| (x, 172)).collect();
    step(&mut rig, &cells);
    assert!(
        Rc::ptr_eq(&way, rig.nav.guide.guidance.as_ref().unwrap()),
        "along the face is on the way"
    );
    step(&mut rig, &[LEDGE]);
    assert_eq!(last(&rig.backend), "wall ledge, here");
}

/// Cyllage Gym (spike 245): a face is got onto at a blue spot, "start from one of those blue
/// spots", the Gym's guide says, so with both of the wall's taken the ledge is out of reach from
/// the floor in front of the face.
#[test]
fn test_p_never_takes_a_ledge_off_a_face_walked_onto_from_the_side() {
    let floor = Field {
        interactables: vec![
            wall_ledge(),
            somebody((105, 172), 0x08D1E9A8),
            somebody((106, 172), 0x08D1F458),
        ],
        ..Field::new(street().zone, (110, 175))
    };
    let mut rig = navigator(on(floor));
    gym_wall(&rig, None, false);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_some() && *path_of(&way).last().unwrap() != LEDGE);
    assert!(last(&rig.backend).contains("then can't continue"));
}

/// Cyllage Gym (spike 245): on the face at 54 the player went along it to the blue spot and
/// climbed down there, the one place a face is got off but onto a ledge.
#[test]
fn test_p_on_the_face_gets_off_only_at_a_blue_spot() {
    let face = Field {
        interactables: vec![somebody((106, 175), 0x08D1E9A8)],
        ..Field::new(street().zone, (108, 172))
    };
    let mut rig = navigator(on(face));
    gym_wall(&rig, Some(54.0), false);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "climb 2 west, climb 3 down, 2 south");
}

/// Cyllage Gym (spike 245): the step off a face onto its ledge is a drop on foot, and only that.
/// Past the ledge somebody stands in the one way on, and P says who, as anywhere else (spike
/// 160), rather than stopping at the face.
#[test]
fn test_p_stopped_past_a_walls_ledge_by_somebody_says_who_is_in_the_way() {
    let floor = Field {
        interactables: vec![
            somebody((114, 172), 0x08D1E9A8),
            somebody((112, 172), 0x08D1F458),
        ],
        ..Field::new(street().zone, (100, 179))
    };
    let mut rig = navigator(on(floor));
    gym_wall(&rig, None, false);
    {
        let mut blocked = rig.field.blocked.borrow_mut();
        blocked.remove(&(112, 172));
        blocked.extend((112..115).flat_map(|x| [(x, 171), (x, 173)]));
        blocked.insert((115, 172));
    }
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "7 north, 5 east, climb 3 up, 6 east, then can't continue, person in the way"
    );
}

/// Ever Grande City: the waterfall is a row of blocked water, and Waterfall carries the player up
/// over it, from (51, 52) to (51, 50); they came back down over it with no question, knowing the
/// move (omega_ruby_waterfall.ctm, spike 170). Shift and P climbs it and goes down it, saying the
/// move both ways; P from the water stops at it either way.
#[test]
fn test_shift_p_climbs_a_waterfall_and_goes_down_it_and_p_keeps_off_it() {
    let falls: HashSet<Cell> = (80..120).map(|x| (x, 178)).collect();
    let sea: Vec<Cell> = (80..120)
        .flat_map(|x| (174..186).map(move |z| (x, z)))
        .filter(|cell| !falls.contains(cell))
        .collect();
    let below = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("people", "person", (100, 172))
        }],
        ..Field::new(0x15, (100, 182))
    };
    let mut rig = navigator(Want {
        sea,
        ..on(below.clone())
    });
    *rig.field.falls.borrow_mut() = falls.clone();
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_some() && !path_of(&way).iter().any(|cell| falls.contains(cell)));
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "3 north, Waterfall 2 north, 4 north");
    let above = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("people", "person", (100, 187))
        }],
        ..Field::new(0x15, (100, 175))
    };
    *rig.field.r#where.borrow_mut() = Some(above);
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "2 south, Waterfall 2 south, 7 south");
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_some() && !path_of(&way).iter().any(|cell| falls.contains(cell)));
    *rig.field.r#where.borrow_mut() = Some(Field {
        cell: (100, 177),
        ..below
    });
    rig.press(PATHFIND);
    let spoken = said(&rig.backend).len();
    step(&mut rig, &[(100, 178)]);
    assert_eq!(said(&rig.backend).len(), spoken);
}

/// Y: the player surfing down a waterfall bumped into it until they had the badge that lets
/// Waterfall be used (y_hm_mixup). Shift and P says the move going down, and P names it among
/// what the way requires.
#[test]
fn test_p_names_waterfall_among_what_a_way_down_one_requires() {
    let falls: HashSet<Cell> = (81..119).map(|x| (x, 178)).collect();
    let sea: Vec<Cell> = (81..119)
        .flat_map(|x| (174..186).map(move |z| (x, z)))
        .filter(|cell| !falls.contains(cell))
        .collect();
    let above = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("people", "person", (100, 187))
        }],
        on_bike: true,
        surfing: true,
        ..Field::new(0x15, (100, 175))
    };
    let rim: Vec<Cell> = [80, 119]
        .into_iter()
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .chain((80..120).flat_map(|x| [160, 199].into_iter().map(move |z| (x, z))))
        .collect();
    let mut rig = navigator(Want {
        sea,
        blocked: rim,
        ..on(above)
    });
    *rig.field.falls.borrow_mut() = falls;
    rig.press(CATEGORY_PREVIOUS);
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "2 south, Waterfall 2 south, 7 south");
    rig.press(PATHFIND);
    assert!(last(&rig.backend).contains("requires Waterfall"));
}

/// Y's Frost Cavern, zone 0x13b, x 58 to 77 and z 58 to 70 as the ROM has them, moved 25 east and
/// 110 south into the test's chunk: stairs down onto floor at the northwest, ice with rocks in it,
/// and the floor round the ball at (69, 69) south of it, open only from the ice at (69, 66).
const FROST_ROOM: [&str; 13] = [
    "####################",
    "####################",
    "##...~~~~~~~~~~~~~##",
    "##...#~~~~~~~~~~#~##",
    "##...~~####~~~~~~~##",
    "#####~~###~~~~~~~~##",
    "#####~~###~~~~~~~~##",
    "#####~#~~~~~~~~~~~##",
    "#####~~~~~~~~~~~~~##",
    "###########.########",
    "##########...#######",
    "##########..########",
    "####################",
];

/// A navigator in the room, the player on the floor at (62, 60), the ball at (69, 69).
fn frost_room(glides: bool) -> Rig {
    let cells: Vec<(Cell, char)> = FROST_ROOM
        .iter()
        .enumerate()
        .flat_map(|(z, row)| {
            row.chars()
                .enumerate()
                .map(move |(x, one)| ((83 + x as i64, 168 + z as i64), one))
        })
        .collect();
    let ball = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("items", "item ball", (94, 179))
        }],
        ..Field::new(0x13B, (87, 170))
    };
    let rig = navigator(Want {
        blocked: cells
            .iter()
            .filter(|(_, one)| *one == '#')
            .map(|&(cell, _)| cell)
            .collect(),
        ..on(ball)
    });
    *rig.field.icy.borrow_mut() = cells
        .iter()
        .filter(|(_, one)| *one == '~')
        .map(|&(cell, _)| cell)
        .collect();
    rig.field.glides.set(glides);
    rig
}

/// Y: the ball in Frost Cavern holding the Frost Breath TM, which no straight slide from the
/// stairs reaches. The walkthroughs' way slides east, south, then northwest from the corner
/// and south into the ball's nook, and on the rig the player slid from (75, 66) to (69, 60).
/// Priced by the cells, P had eleven slides, six of a cell; priced by the presses, the four.
#[test]
fn test_p_slides_diagonally_on_ice_that_takes_it() {
    let mut rig = frost_room(true);
    rig.press(PATHFIND);
    assert!(
        last(&rig.backend)
            .starts_with("slide 13 east, slide 6 south, slide 6 northwest, slide 7 south, 1 south"),
        "{}",
        last(&rig.backend)
    );
    let mut rig = frost_room(false);
    rig.press(PATHFIND);
    assert!(last(&rig.backend).contains("can't continue"));
}

/// Y's Frost Cavern, on the rig: from (64, 64), rocks both sides of the corner to (65, 65),
/// down and right moved nothing; a slide meeting a rock beside its corner stopped; and where a
/// slide would run onto floor past a corner open both sides, where it stops is not known, so
/// none is taken there.
#[test]
fn test_a_diagonal_slide_goes_only_where_the_game_is_seen_to_stop_it() {
    let rig = frost_room(true);
    let field = &rig.field;
    let r#where = field.r#where.borrow().clone().expect("on the map");
    let cell = |x: i64, z: i64| -> Cell { (x + 25, z + 110) };
    let ground = field.ground(&r#where).unwrap();
    assert!(!ground.slants(cell(64, 64), cell(65, 65)).unwrap());
    assert!(!ground.slants(cell(68, 61), cell(69, 62)).unwrap());
    assert!(ground.slants(cell(75, 66), cell(74, 65)).unwrap());
    // From (67, 60) the slide stops on (68, 61), the rock at (68, 62) beside its next corner.
    assert!(ground.slants(cell(67, 60), cell(68, 61)).unwrap());
    // Floor at (70, 61), on the way northwest from (75, 66), its corner's sides both ice.
    field.icy.borrow_mut().remove(&cell(70, 61));
    assert!(
        !field
            .ground(&r#where)
            .unwrap()
            .slants(cell(75, 66), cell(74, 65))
            .unwrap()
    );
}

fn current_sea() -> HashSet<Cell> {
    (80..120)
        .flat_map(|x| (174..186).map(move |z| (x, z)))
        .collect()
}

/// A row of current carrying the player west, rock at either end, the one way south across it.
fn current() -> HashSet<Cell> {
    (90..106).map(|x| (x, 178)).collect()
}

fn rocks() -> HashSet<Cell> {
    let current = current();
    (80..120)
        .map(|x| (x, 178))
        .filter(|cell| !current.contains(cell))
        .collect()
}

/// Route 132: the player surfing north of the current, a Swimmer south of it (movie43).
fn swimmer() -> Field {
    Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("people", "person", (95, 181))
        }],
        surfing: true,
        ..Field::new(0x3D, (100, 176))
    }
}

/// A navigator on `where` over the current's sea, the current laid.
fn on_the_current(r#where: Field) -> Rig {
    let rocks = rocks();
    let rig = navigator(Want {
        blocked: rocks.iter().copied().collect(),
        sea: current_sea().difference(&rocks).copied().collect(),
        ..on(r#where)
    });
    *rig.field.currents.borrow_mut() = current();
    rig
}

/// Carry the player through `cells`, the runtime following each and its field poll looking
/// at each, as on a current.
fn drift(rig: &mut Rig, cells: &[Cell]) {
    for &cell in cells {
        {
            let mut slot = rig.field.r#where.borrow_mut();
            let was = slot.take().unwrap();
            *slot = Some(Field { cell, ..was });
        }
        let r#where = rig.field.poll().unwrap().unwrap();
        rig.nav.follow(&r#where).unwrap();
        rig.nav.swept(&r#where).unwrap();
    }
}

/// Route 132: a current carries a player surfing on it its own way, a cell at a time, and
/// they cannot turn (movie43, spike 208). P's way says the current as one leg, by where it leaves
/// the player, as they reach it, and nothing while it carries them. Rocks along its western
/// half's north side leave the current the way: swimming west and down across its last cell
/// costs the same, and of two ways as cheap P says the one whose legs run longest first.
#[test]
fn test_p_rides_a_current_saying_where_it_leaves_the_player_and_nothing_on_it() {
    let shoal: HashSet<Cell> = (90..100).map(|x| (x, 177)).collect();
    let rocks = rocks();
    let mut rig = navigator(Want {
        blocked: rocks.union(&shoal).copied().collect(),
        sea: current_sea()
            .difference(&rocks)
            .copied()
            .filter(|cell| !shoal.contains(cell))
            .collect(),
        ..on(swimmer())
    });
    *rig.field.currents.borrow_mut() = current();
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 south, ride the current 10 west, 3 south, 4 east"
    );
    drift(&mut rig, &[(100, 177), (100, 178)]);
    let all = said(&rig.backend);
    assert_eq!(
        all[all.len() - 2..],
        [
            "2 south, ride the current 10 west, 3 south, 4 east",
            "ride the current 10 west"
        ]
    );
    let spoken = all.len();
    let carried: Vec<Cell> = (91..100).rev().map(|x| (x, 178)).collect();
    drift(&mut rig, &carried);
    assert_eq!(said(&rig.backend).len(), spoken);
    drift(&mut rig, &[(90, 178)]);
    assert_eq!(last(&rig.backend), "3 south");
    *rig.field.r#where.borrow_mut() = Some(Field {
        cell: (103, 178),
        ..swimmer()
    });
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "ride the current 13 west, 3 south, 4 east"
    );
}

/// Route 133: P was found again and said at every one of 63 cells a current carried the
/// player (movie43). Off the way, the current is said as it catches the player, by where it
/// leaves them, and the way is found again there.
#[test]
fn test_a_current_off_the_way_is_said_as_it_catches_the_player_and_the_way_found_after() {
    let upstream = Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("people", "person", (100, 173))
        }],
        ..swimmer()
    };
    let mut rig = on_the_current(upstream);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 north");
    drift(&mut rig, &[(100, 177)]);
    let spoken = said(&rig.backend).len();
    drift(&mut rig, &[(100, 178)]);
    assert_eq!(said(&rig.backend)[spoken..], ["ride the current 10 west"]);
    let carried: Vec<Cell> = (91..100).rev().map(|x| (x, 178)).collect();
    drift(&mut rig, &carried);
    assert_eq!(said(&rig.backend)[spoken..], ["ride the current 10 west"]);
    drift(&mut rig, &[(90, 178)]);
    assert_eq!(
        said(&rig.backend)[spoken..],
        ["ride the current 10 west", "5 north, 9 east"]
    );
}

/// A conveyor belt up a column and west along a walkway, setting the player down at (90, 169).
fn belt() -> IndexMap<Cell, &'static str> {
    (170..173)
        .map(|z| ((100, z), pathfind::NORTH))
        .chain((91..101).map(|x| ((x, 169), pathfind::WEST)))
        .collect()
}

fn factory_walks() -> HashSet<Cell> {
    (173..177)
        .map(|z| (100, z))
        .chain(belt().into_keys())
        .chain((164..170).map(|z| (90, z)))
        .collect()
}

/// X's Poké Ball Factory: the player south of a belt's first cell, a Team Flare Grunt up the
/// walkway past where it sets them down (spike 259).
fn factory() -> Field {
    Field {
        interactables: vec![somebody((90, 163), 0x08D1E9A8)],
        ..Field::new(0x136, (100, 176))
    }
}

/// X's Poké Ball Factory: a belt carries a player on foot along its walkway to its end,
/// turning corners, whatever they hold, and P's way was found again at each cell it carried them,
/// the player never getting where it led (x_poke_ball_factory_belts, spike 259). P's way says the
/// ride as one leg, by where it sets the player down, and nothing while it carries them.
#[test]
fn test_p_rides_a_conveyor_belt_as_one_leg_and_finds_no_way_again_while_it_carries() {
    let walks = factory_walks();
    let walls: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !walks.contains(cell))
        .collect();
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(factory())
    });
    *rig.field.conveyors.borrow_mut() = belt();
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "4 north, ride the belt 10 west 3 north, 5 north"
    );
    drift(&mut rig, &[(100, 173), (100, 172)]);
    let spoken = said(&rig.backend).len();
    let mut carried: Vec<Cell> = vec![(100, 171), (100, 170), (100, 169)];
    carried.extend((91..100).rev().map(|x| (x, 169)));
    drift(&mut rig, &carried);
    assert_eq!(said(&rig.backend).len(), spoken);
    drift(&mut rig, &[(90, 169)]);
    assert_eq!(last(&rig.backend), "5 north");
}

fn west_belt() -> IndexMap<Cell, &'static str> {
    (95..100).map(|x| ((x, 170), pathfind::WEST)).collect()
}

fn east_belt() -> IndexMap<Cell, &'static str> {
    (95..100).map(|x| ((x, 170), pathfind::EAST)).collect()
}

fn switch() -> Interactable {
    Interactable {
        source: 0,
        ..Interactable::new("signs", "switch", (92, 168))
    }
}

/// X's Poké Ball Factory: past a Team Flare Grunt on the walkway, the way to the northeast room
/// is a belt the switch turns round, and a player, stuck at the Grunt, pressed the switch and heard
/// nothing new (2026-10-29, spike 259). Where the belts as they run lead nowhere and a way goes by
/// the switch, P says the way to it first; pressed, the way on is said. Nothing past the switch
/// is unreachable.
#[test]
fn test_p_goes_by_the_belts_switch_where_the_belts_as_they_run_lead_nowhere() {
    let grunt = somebody((105, 170), 0x08D269E8);
    let now = Arc::new(SyncCell::new(0.0));
    let open: HashSet<Cell> = (90..106).map(|x| (x, 170)).chain([(92, 169)]).collect();
    let blocked: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !open.contains(cell))
        .collect();
    let clock = now.clone();
    let mut rig = navigator(Want {
        blocked,
        clock: Arc::new(move || clock.get()),
        ..on(Field {
            interactables: vec![switch(), grunt.clone()],
            ..Field::new(0x136, (92, 170))
        })
    });
    *rig.field.conveyors.borrow_mut() = west_belt();
    *rig.field.switched.borrow_mut() = east_belt();
    rig.field.switch.set(Some(switch().cell));
    let r#where = rig.field.poll().unwrap().unwrap();
    let listed = rig.field.interactables(&r#where).unwrap();
    assert!(
        rig.nav
            .guide
            .reachable(&listed)
            .unwrap()
            .contains(&grunt.key())
    );
    rig.press(ITEM_READ);
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "switch first, 1 north");
    walk_to(&rig, (92, 169));
    let r#where = rig.field.poll().unwrap().unwrap();
    rig.nav.follow(&r#where).unwrap();
    assert_eq!(last(&rig.backend), "switch, 1 north");
    rig.nav.follow(&r#where).unwrap();
    assert_eq!(last(&rig.backend), "switch, 1 north");
    *rig.field.conveyors.borrow_mut() = east_belt();
    *rig.field.switched.borrow_mut() = west_belt();
    now.set(1.0);
    rig.nav.follow(&r#where).unwrap();
    assert_eq!(
        last(&rig.backend),
        "1 south, 3 east, ride the belt 5 east, 4 east"
    );
}

/// A corridor of Lysandre Labs' floor, x 90 to 100 along z 170, walls all round.
fn corridor() -> Vec<Cell> {
    (90..101).map(|x| (x, 170)).collect()
}

/// A search of a ground's own, asked nothing: Python's test gives the ground a bare object.
pub(crate) struct Unasked;

impl Search for Unasked {
    fn find(
        &self,
        _standing: &IndexSet<Cell>,
        _stepped: &IndexSet<Cell>,
        _box: pathfind::Box,
        _start: Cell,
        _goals: &IndexMap<Cell, Option<&'static str>>,
        _closest: bool,
        _hops: &Hops,
        _through: Option<&IndexSet<Cell>>,
        _surf: bool,
    ) -> Result<Option<Vec<pathfind::Step>>> {
        unreachable!("asked for a way")
    }

    fn legs(&self, _way: &[pathfind::Step], _legs: &[Leg]) -> Result<Option<Vec<Leg>>> {
        unreachable!("asked for legs")
    }

    fn faced(&self, _way: &[pathfind::Step]) -> Option<&'static str> {
        unreachable!("asked for the way to face")
    }

    fn push(
        &self,
        _standing: &IndexSet<Cell>,
        _stepped: &IndexSet<Cell>,
        _box: pathfind::Box,
        _start: Cell,
        _goals: &IndexMap<Cell, Option<&'static str>>,
        _hops: &Hops,
        _surf: bool,
        _boulders: &Boulders,
    ) -> Result<Option<Vec<pathfind::Step>>> {
        unreachable!("asked for a way past boulders")
    }

    fn pushed(&self, _way: &[pathfind::Step]) -> HashSet<i64> {
        unreachable!("asked for the pushes")
    }

    fn stood(&self, _standing: &IndexSet<Cell>) -> IndexSet<Cell> {
        unreachable!("asked who stands")
    }
}

/// Route 12: beside Rising Star Leilani, P found ways to Punk Girl Yoko and Punk Guy Lane by
/// Sun's own walk, through the corner of two cells, which the cells' walk, side to side, never
/// reached, and Ctrl and P left them out (the save mudsdale_gallop_pathfinding_glitch). On
/// Sun's ground, whose search is its own and which closes every pocket nothing joins to the
/// player's, what has an open cell for a way to end on is kept; a sign walled in is not.
#[test]
fn test_ctrl_and_p_keeps_in_sun_what_a_way_can_end_beside() {
    let open = |x: i64, z: i64| {
        ((90..95).contains(&x) && (165..170).contains(&z))
            || ((95..100).contains(&x) && (170..175).contains(&z))
    };
    let yoko = grunt((97, 172));
    let sign = Interactable::new("signs", "sign", (110, 180));
    let walls: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|&(x, z)| !open(x, z))
        .collect();
    for searching in [false, true] {
        let rig = navigator(Want {
            blocked: walls.clone(),
            ..on(Field {
                interactables: vec![yoko.clone(), sign.clone()],
                ..Field::new(0x95, (91, 166))
            })
        });
        if searching {
            *rig.field.edit.borrow_mut() = Some(Rc::new(|ground| Ground {
                search: Some(Arc::new(Unasked)),
                ..ground
            }));
        }
        let r#where = rig.field.poll().unwrap().expect("a field");
        let listed = rig.field.interactables(&r#where).unwrap();
        let reached = rig.nav.guide.reachable(&listed).unwrap();
        assert_eq!(reached.contains(&yoko.key()), searching);
        assert!(!reached.contains(&sign.key()));
    }
}

/// Lysandre Labs (zone 0x60): walls but at `walks` and `arrows`, each arrow with the way it
/// pushes, the player at `player` and `items` listed (spike 265).
fn labs(
    player: Cell,
    walks: &[Cell],
    arrows: &[(Cell, &'static str)],
    items: &[Interactable],
) -> Rig {
    let open: HashSet<Cell> = walks
        .iter()
        .copied()
        .chain(arrows.iter().map(|(cell, _)| *cell))
        .collect();
    let walls: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !open.contains(cell))
        .collect();
    let rig = navigator(Want {
        blocked: walls,
        ..on(Field {
            interactables: items.to_vec(),
            ..Field::new(0x60, player)
        })
    });
    *rig.field.arrows.borrow_mut() = arrows.iter().copied().collect();
    rig.field.visit.set(Some((0x08D209B8, 0x60)));
    rig
}

fn grunt(cell: Cell) -> Interactable {
    somebody(cell, 0x08D1E9A8 + cell.0 * 0x100)
}

/// What P says of the way to `item` from where the player stands, the guide following it.
fn heard_to(rig: &mut Rig, item: &Interactable) -> Vec<String> {
    let r#where = rig.field.poll().unwrap().expect("a field");
    let listed = rig.field.interactables(&r#where).unwrap();
    let heard: RefCell<Vec<String>> = RefCell::new(Vec::new());
    rig.nav
        .guide
        .to(
            &listed,
            item,
            &|line: &str| heard.borrow_mut().push(line.to_string()),
            "",
            false,
            None,
            false,
            true,
            None,
        )
        .unwrap();
    heard.into_inner()
}

/// Lysandre Labs: the player walked west onto (25, 26) and was pushed on to (22, 26), the wall
/// stopping them, and P's way to a Grunt was said again at each cell (x_lysandre_labs, spike 265).
/// The push is one leg, by where it sets the player down, said as they step onto the arrow;
/// nothing is said while it pushes them, and the next leg once it stops.
#[test]
fn test_p_says_an_arrows_push_as_one_leg_by_where_it_sets_the_player_down() {
    let up = grunt((90, 164));
    let mut walks = corridor();
    walks.extend((165..170).map(|z| (90, z)));
    let mut rig = labs(
        (100, 170),
        &walks,
        &[((98, 170), pathfind::WEST)],
        std::slice::from_ref(&up),
    );
    let r#where = rig.field.poll().unwrap().expect("a field");
    let listed = rig.field.interactables(&r#where).unwrap();
    assert!(
        rig.nav
            .guide
            .reachable(&listed)
            .unwrap()
            .contains(&up.key())
    );
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 west, arrow pushes 8 west, 5 north");
    step(&mut rig, &[(99, 170), (98, 170)]);
    assert_eq!(last(&rig.backend), "arrow pushes 8 west");
    let spoken = said(&rig.backend).len();
    let pushed: Vec<Cell> = (91..98).rev().map(|x| (x, 170)).collect();
    step(&mut rig, &pushed);
    assert_eq!(said(&rig.backend).len(), spoken);
    step(&mut rig, &[(90, 170)]);
    assert_eq!(last(&rig.backend), "5 north");
}

/// x_lysandre_labs: the way to a Grunt was said again a cell at a time, "4 north", "5 north", as
/// an arrow pushed the player (spike 265). Off the way, a push says nothing while it carries them,
/// and the way is found again where it stops.
#[test]
fn test_a_push_off_the_way_finds_no_way_until_it_sets_the_player_down() {
    let mut walks = corridor();
    walks.extend((90..101).map(|x| (x, 171)));
    walks.extend((165..170).map(|z| (100, z)));
    let mut rig = labs(
        (100, 170),
        &walks,
        &[((98, 170), pathfind::WEST)],
        &[grunt((100, 164))],
    );
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "5 north");
    step(&mut rig, &[(99, 170)]);
    let spoken = said(&rig.backend).len();
    let pushed: Vec<Cell> = (91..99).rev().map(|x| (x, 170)).collect();
    step(&mut rig, &pushed);
    assert_eq!(said(&rig.backend).len(), spoken);
    step(&mut rig, &[(90, 170)]);
    assert_eq!(from(&rig.backend, spoken), ["1 south, 10 east, 6 north"]);
}

/// Lysandre Labs' arrows push the player on to the next, "pushed around to a bunch of different
/// arrow tiles", the walkthroughs say (spike 265): a push east onto an arrow north goes on north,
/// said as one leg by where it sets them down.
#[test]
fn test_an_arrow_crossed_on_a_push_turns_it_and_the_push_is_one_leg_still() {
    let mut walks = corridor();
    walks.extend((165..170).map(|z| (96, z)));
    let mut rig = labs(
        (90, 170),
        &walks,
        &[((92, 170), pathfind::EAST), ((96, 170), pathfind::NORTH)],
        &[grunt((97, 165))],
    );
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 east, arrow pushes 4 east 5 north");
}

/// A push goes on until the cell on cannot be stood in, a person's as a wall's (spike 265).
#[test]
fn test_a_push_stops_short_of_somebody_standing_in_its_way() {
    let up = grunt((94, 164));
    let mut walks = corridor();
    walks.extend((165..170).map(|z| (94, z)));
    let mut rig = labs(
        (100, 170),
        &walks,
        &[((98, 170), pathfind::WEST)],
        &[grunt((93, 170)), up.clone()],
    );
    assert_eq!(
        heard_to(&mut rig, &up),
        ["2 west, arrow pushes 4 west, 5 north"]
    );
}

/// A sign read from a cell a push carries the player over is walked back to from where the push
/// stops: the player cannot stop on the way (spike 265).
#[test]
fn test_a_way_ends_only_where_a_push_sets_the_player_down() {
    let sign = Interactable {
        source: 0,
        ..Interactable::new("signs", "sign", (94, 169))
    };
    let mut rig = labs(
        (100, 170),
        &corridor(),
        &[((98, 170), pathfind::WEST)],
        &[sign],
    );
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "2 west, arrow pushes 8 west, 4 east");
}

/// A teleporter pad as the reader lists Lysandre Labs' (spike 265).
fn pad(i: i64, cell: Cell, lands: Cell) -> Interactable {
    Interactable {
        zone: Some(0x60),
        source: place_source(WARP_SOURCE, i).unwrap(),
        height: Some(0.0),
        arrival: Some(lands),
        landing: Some(0.0),
        ..Interactable::new("exits", "teleporter", cell)
    }
}

/// `PADS`: a pair of pads each putting the player on the other.
fn pads() -> [Interactable; 2] {
    [pad(0, (93, 172), (102, 172)), pad(1, (102, 172), (93, 172))]
}

/// Two rooms of Lysandre Labs, x 90 to 95 and 100 to 105, z 170 to 174, a wall between, joined
/// by a pair of pads each putting the player on the other.
fn rooms() -> Vec<Cell> {
    (170..175)
        .flat_map(|z| (90..96).chain(100..106).map(move |x| (x, z)))
        .collect()
}

/// Lysandre Labs: P's way to a Grunt in a room a pad leads to was "then can't continue"
/// (spike 265). A pad's warp into its own zone is a teleporter P walks through,
/// and its partner does nothing until stepped off; Ctrl and P reaches past it.
#[test]
fn test_p_walks_through_a_teleporter_pad_onto_its_partner() {
    let beyond = grunt((104, 172));
    let [one, other] = pads();
    let mut rig = labs((91, 172), &rooms(), &[], &[one, other, beyond.clone()]);
    let r#where = rig.field.poll().unwrap().expect("a field");
    let listed = rig.field.interactables(&r#where).unwrap();
    assert!(
        rig.nav
            .guide
            .reachable(&listed)
            .unwrap()
            .contains(&beyond.key())
    );
    assert_eq!(heard_to(&mut rig, &beyond), ["2 east, teleporter, 1 east"]);
}

/// A pad's warp may build the player a new model (spike 265): one that puts them in the same zone
/// where the way's teleport lands goes on with the way, said from there.
#[test]
fn test_guiding_goes_on_past_a_pads_warp_where_it_lands_the_player() {
    let beyond = grunt((104, 172));
    let [one, other] = pads();
    let mut rig = labs((91, 172), &rooms(), &[], &[one, other, beyond.clone()]);
    heard_to(&mut rig, &beyond);
    step(&mut rig, &[(92, 172), (93, 172)]);
    rig.field.visit.set(Some((0x08D20000, 0x60)));
    step(&mut rig, &[(102, 172)]);
    assert_eq!(last(&rig.backend), "1 east");
    assert!(rig.nav.guide.guidance.is_some());
}

/// ADR-0024: a warp ends the guiding, the pad's own but where it lands the player on the way.
#[test]
fn test_any_other_warp_leaves_the_way() {
    let beyond = grunt((104, 172));
    let [one, other] = pads();
    let mut rig = labs((91, 172), &rooms(), &[], &[one, other, beyond.clone()]);
    heard_to(&mut rig, &beyond);
    step(&mut rig, &[(92, 172)]);
    rig.field.visit.set(Some((0x08D20000, 0x60)));
    step(&mut rig, &[(100, 170)]);
    assert!(rig.nav.guide.guidance.is_none());
}

/// A sandy slope going down south, the one way up through a cliff across the chunk at z 170.
fn slope() -> Vec<Cell> {
    (168..173).map(|z| (95, z)).collect()
}

fn cliff() -> Vec<Cell> {
    let mut out: Vec<Cell> = (80..120).filter(|&x| x != 95).map(|x| (x, 170)).collect();
    for x in [94, 96] {
        out.extend((168..173).map(|z| (x, z)));
    }
    out
}

/// Jagged Pass: the Hiker up the slope from the player (omega_ruby_bike.ctm).
fn pass() -> Field {
    Field {
        interactables: vec![Interactable {
            source: 0x08D1E9A8,
            move_model: true,
            ..Interactable::new("people", "person", (95, 160))
        }],
        ..Field::new(0x54, (95, 175))
    }
}

/// Jagged Pass: P to the Hiker up the sandy slope. On foot P goes round it, and Shift and P
/// too, either bike being hard to steer by ear; with no way round, Shift and P on foot says the
/// leg up it with the bike, as the player reaches the slope; on the bike P rides up it.
#[test]
fn test_p_rides_up_a_slope_only_on_the_bike_and_shift_p_says_the_bike_on_foot() {
    let mut rig = navigator(Want {
        blocked: cliff(),
        slopes: slope(),
        ..on(pass())
    });
    for shifted in [false, true] {
        if shifted {
            rig.press_key("shift+p");
        } else {
            rig.press(PATHFIND);
        }
        let way = path_of(&guidance(&rig));
        assert!(!way.iter().any(|cell| slope().contains(cell)));
    }
    one_chunk(&rig);
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "2 north, Mach Bike 5 north, 7 north");
    step(&mut rig, &[(95, 174), (95, 173)]);
    assert_eq!(last(&rig.backend), "Mach Bike 5 north");
    *rig.field.r#where.borrow_mut() = Some(Field {
        on_bike: true,
        ..pass()
    });
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "14 north");
}

/// The Safari Zone: on the Acro Bike P said to go north up a slope only the Mach Bike climbs.
/// The model says which bike is ridden (or_which_bike, spike 271), and P
/// takes only that bike's ground; both where it is not known.
#[test]
fn test_p_on_the_acro_bike_rides_up_no_slope_and_on_the_mach_bike_along_no_rail() {
    let mut rig = navigator(Want {
        blocked: cliff(),
        slopes: slope(),
        ..on(Field {
            on_bike: true,
            acro: Some(true),
            ..pass()
        })
    });
    rig.press(PATHFIND);
    let way = path_of(&guidance(&rig));
    assert!(!way.iter().any(|cell| slope().contains(cell)));
    *rig.field.r#where.borrow_mut() = Some(Field {
        on_bike: true,
        acro: Some(false),
        ..pass()
    });
    one_chunk(&rig);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "14 north");
    let mut rig = railed((95, 175), true);
    let r#where = rig.field.r#where.borrow().clone().expect("the field");
    *rig.field.r#where.borrow_mut() = Some(Field {
        acro: Some(false),
        ..r#where
    });
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 east, then can't continue, requires rail"
    );
}

/// Jagged Pass: the player hopped north up the bumpy slope at (49, 30) on the Acro Bike, from
/// (49, 31) to (49, 29). P goes round it, and Shift and P too where a way round goes; with
/// none, Shift and P hops it, said as the bunny hop it takes (or_safari_zone, spike 267).
#[test]
fn test_shift_p_hops_up_a_bumpy_slope_and_says_a_bunny_hop() {
    let mut rig = navigator(Want {
        blocked: cliff(),
        ..on(pass())
    });
    *rig.field.bumpy.borrow_mut() = HashSet::from([(95, 170)]);
    for shifted in [false, true] {
        if shifted {
            rig.press_key("shift+p");
        } else {
            rig.press(PATHFIND);
        }
        let way = path_of(&guidance(&rig));
        assert!(!way.contains(&(95, 170)));
    }
    one_chunk(&rig);
    rig.press_key("shift+p");
    assert_eq!(last(&rig.backend), "4 north, bunny hop 2 north, 8 north");
}

/// The Safari Zone: the player bunny hopped down both of the entrance's bumpy slopes, B held
/// and down pressed, which P took for walls from above (or_safari_zone, spike 267).
#[test]
fn test_p_on_the_bike_hops_down_a_bumpy_slope() {
    let mut rig = navigator(Want {
        blocked: cliff(),
        ..on(Field {
            interactables: vec![Interactable {
                source: 0x08D1E9A8,
                move_model: true,
                ..Interactable::new("people", "person", (95, 178))
            }],
            on_bike: true,
            ..Field::new(0x54, (95, 162))
        })
    });
    *rig.field.bumpy.borrow_mut() = HashSet::from([(95, 170)]);
    one_chunk(&rig);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "7 south, bunny hop 2 south, 6 south");
}

/// Jagged Pass: with bumpy slopes hopped down, P on the bike hopped one where the way round
/// was as long, and a bunny hop is B held two seconds and the way (or_jagged_pass_slopes).
#[test]
fn test_p_on_the_bike_walks_round_a_bumpy_slope_a_hop_saves_little_on() {
    let mut rig = navigator(Want {
        blocked: (80..97).map(|x| (x, 170)).collect(),
        ..on(Field {
            interactables: vec![Interactable {
                source: 0x08D1E9A8,
                move_model: true,
                ..Interactable::new("people", "person", (97, 173))
            }],
            on_bike: true,
            ..Field::new(0x54, (97, 168))
        })
    });
    *rig.field.bumpy.borrow_mut() = HashSet::from([(97, 170)]);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "1 east, 5 south");
}

/// Route 119's top (or_acro_bike_pathfinding, spike 267): a beam running east, two bars lying east
/// and west stepping south from its end, and another beam running on east, river either side.
///
/// Python's `RAILED`; `railed` is the navigator on them.
fn railed_beams() -> IndexMap<Cell, &'static str> {
    let mut out: IndexMap<Cell, &'static str> =
        (98..107).map(|x| ((x, 175), pathfind::EAST)).collect();
    out.insert((106, 176), pathfind::EAST);
    out.insert((106, 177), pathfind::EAST);
    out.extend((106..112).map(|x| ((x, 178), pathfind::EAST)));
    out
}

fn river() -> HashSet<Cell> {
    (99..106)
        .chain(107..111)
        .flat_map(|x| [176, 177].map(|z| (x, z)))
        .collect()
}

fn banks() -> HashSet<Cell> {
    (90..98)
        .map(|x| (x, 175))
        .chain((112..119).map(|x| (x, 178)))
        .collect()
}

fn keeper() -> Interactable {
    Interactable {
        source: 0x08D1E9A8,
        ..Interactable::new("people", "person", (117, 178))
    }
}

/// A navigator on the rails of `RAILED`, the player at `cell`, the Bird Keeper past them.
fn railed(cell: Cell, on_bike: bool) -> Rig {
    let banks = banks();
    let chunk: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !banks.contains(cell))
        .collect();
    let rig = navigator(Want {
        blocked: chunk,
        sea: river().into_iter().collect(),
        ..on(Field {
            interactables: vec![keeper()],
            on_bike,
            ..Field::new(street().zone, cell)
        })
    });
    *rig.field.rails.borrow_mut() = railed_beams();
    rig
}

/// Spike 267: on Route 119's top the player rode east along a beam, and at its end down alone
/// did nothing; B and down together hopped them across each bar south of it onto the next beam,
/// which they rode east and off. Walled in the cell table, the rails were no way at all.
#[test]
fn test_p_on_the_acro_bike_rides_a_rail_and_hops_across_its_bars() {
    let mut rig = railed((95, 175), true);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "2 east, rail 9 east, hop 3 south, rail 6 east, 5 east"
    );
}

/// Spike 267: stopped on a rail, P said "no path to" everything listed, the rail's cells being
/// walls, and the player on one boxed in by them.
#[test]
fn test_p_from_a_rail_finds_the_way_on() {
    let mut rig = railed((102, 175), true);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "rail 4 east, hop 3 south, rail 6 east, 5 east"
    );
}

/// Spike 267: P to the Bird Keeper on Route 119's top said "then can't continue" with nothing of
/// what it needed. Shift and P takes the rails as it takes a bumpy slope, never off a bar into the
/// river either side of it.
#[test]
fn test_on_foot_p_says_the_rail_needs_the_acro_bike_and_shift_p_rides_it() {
    let mut rig = railed((95, 175), false);
    rig.press(PATHFIND);
    rig.press_key("shift+p");
    assert_eq!(
        tail(&rig.backend, 2),
        [
            "2 east, then can't continue, requires rail",
            "2 east, rail 9 east, hop 3 south, rail 6 east, 5 east"
        ]
    );
}

/// The Safari Zone (or_safari_zone): a rail 36 over the ground runs east from a terrace at 36
/// to an end over the low ground, where the player stopped, P saying "Acro Bike 1 east" off it
/// onto the ground below, and the rail went nowhere. Off the terrace a ledge drops south.
#[test]
fn test_p_gets_off_a_raised_rail_only_onto_ground_as_high() {
    let terrace: HashSet<Cell> = (90..98).flat_map(|x| [175, 176].map(|z| (x, z))).collect();
    let beam: IndexMap<Cell, &'static str> =
        (98..107).map(|x| ((x, 175), pathfind::EAST)).collect();
    let low: HashSet<Cell> = (90..119)
        .flat_map(|x| (178..181).map(move |z| (x, z)))
        .chain((107..119).flat_map(|x| (175..178).map(move |z| (x, z))))
        .collect();
    let blocked: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !terrace.contains(cell) && !low.contains(cell))
        .collect();
    let mut rig = navigator(Want {
        blocked,
        ledges: vec![(92, 177)],
        ..on(Field {
            interactables: vec![Interactable {
                source: 0x08D1E9A8,
                ..Interactable::new("people", "person", (112, 175))
            }],
            on_bike: true,
            ..Field::new(street().zone, (106, 175))
        })
    });
    *rig.field.rails.borrow_mut() = beam.clone();
    *rig.field.heights.borrow_mut() = terrace
        .iter()
        .chain(beam.keys())
        .map(|&cell| (cell, 36.0))
        .collect();
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "rail 9 west, 5 west, 3 south, 20 east, 3 north"
    );
}

/// A wall across the chunk, its one gap at (95, 177) with a bush or a rock in it.
fn hedge() -> Vec<Cell> {
    (80..120).filter(|&x| x != 95).map(|x| (x, 177)).collect()
}

/// South of the hedge's one-cell gap, an item ball north through it: Seafloor Cavern's gap
/// between two pillars, where the player was refused "2 north" off its line (movie38).
fn gap(place: (f64, f64)) -> Field {
    Field {
        interactables: vec![Interactable {
            source: place_source(FURNITURE_SOURCE, 1).unwrap(),
            ..Interactable::new("items", "item ball", (95, 174))
        }],
        place: Some(place),
        ..Field::new(street().zone, (95, 179))
    }
}

/// movie38 (spike 202): told "2 north" a third of a cell east of the gap's line, the player was
/// refused it for a hundred seconds. Lined up, or off the line with no corner to catch, nothing
/// more is said.
#[test]
fn test_p_says_to_line_up_first_where_a_corner_would_catch_a_player_off_the_line() {
    let mut said_for: Vec<String> = Vec::new();
    for (place, blocked) in [
        ((95.31, 179.0), hedge()),
        ((95.0, 179.0), hedge()),
        ((94.72, 179.0), hedge()),
        ((95.31, 179.0), Vec::new()),
    ] {
        let mut rig = navigator(Want {
            blocked,
            ..on(gap(place))
        });
        rig.press(PATHFIND);
        said_for.extend(said(&rig.backend));
    }
    assert_eq!(
        said_for,
        [
            "a little west, then 5 north",
            "5 north",
            "a little east, then 5 north",
            "5 north"
        ]
    );
}

/// Stopped off the line before the gap: "a little west", once, then "lined up" as soon as
/// the player is on it, sneaking or not.
#[test]
fn test_guiding_says_which_way_to_line_up_once_stopped_and_lined_up_once_there() {
    let now = Arc::new(SyncCell::new(0.0));
    let clock = now.clone();
    let mut rig = navigator(Want {
        blocked: hedge(),
        clock: Arc::new(move || clock.get()),
        ..on(gap((95.0, 179.0)))
    });
    rig.press(PATHFIND);

    fn stand(rig: &mut Rig, now: &SyncCell<f64>, x: f64, after: f64) {
        now.set(now.get() + after);
        *rig.field.r#where.borrow_mut() = Some(gap((x, 179.0)));
        let r#where = rig.field.poll().unwrap().unwrap();
        rig.nav.follow(&r#where).unwrap();
    }

    stand(&mut rig, &now, 95.43, 0.1);
    stand(&mut rig, &now, 95.43, 0.1);
    stand(&mut rig, &now, 95.43, 0.3);
    stand(&mut rig, &now, 95.43, 0.3);
    stand(&mut rig, &now, 95.14, 0.1);
    stand(&mut rig, &now, 95.0, 0.1);
    stand(&mut rig, &now, 95.0, 0.5);
    assert_eq!(said(&rig.backend), ["5 north", "a little west", "lined up"]);
}

/// Walls round the cells from (91, 178) to (100, 185), but for a gap two cells wide at (95,
/// 177) for a big boulder and, where asked, a gate.
fn pen(gate: Option<Cell>) -> Vec<Cell> {
    let walls = (90..102).flat_map(|x| [(x, 177), (x, 186)]).chain(
        [90, 101]
            .into_iter()
            .flat_map(|x| (178..186).map(move |z| (x, z))),
    );
    walls
        .filter(|&cell| cell != (95, 177) && cell != (96, 177) && Some(cell) != gate)
        .collect()
}

/// The street with a big boulder in the way into a pen, and an item ball inside it.
fn pen_field() -> Field {
    let here = street();
    let mut interactables = here.interactables.clone();
    interactables.push(Interactable {
        size: (2, 2),
        code: BIG_BOULDER,
        source: 0x08D1F458,
        move_model: true,
        ..Interactable::new("obstacles", "object", (95, 177))
    });
    interactables.push(Interactable {
        source: place_source(FURNITURE_SOURCE, 1).unwrap(),
        ..Interactable::new("items", "item ball", (95, 182))
    });
    Field {
        interactables,
        ..Field::new(here.zone, here.cell)
    }
}

/// The house front and these walls.
fn walled(more: Vec<Cell>) -> Vec<Cell> {
    let mut walls = house_front();
    walls.extend(more);
    walls
}

/// A big boulder on the street that moves north, or east into a hole.
fn loose() -> Field {
    let here = street();
    Field {
        interactables: vec![
            Interactable {
                size: (2, 2),
                code: BIG_BOULDER,
                source: 0x08D1F458,
                move_model: true,
                pushes: Some(vec![("north", false), ("east", true)]),
                ..Interactable::new("obstacles", "object", (95, 177))
            },
            Interactable {
                source: place_source(FURNITURE_SOURCE, 1).unwrap(),
                ..Interactable::new("items", "item ball", (99, 182))
            },
        ],
        ..Field::new(here.zone, here.cell)
    }
}

/// P left the player south of a boulder that moved only east, with no way to
/// tell how to get round to its west. P goes to the nearest side it can be pushed from and says
/// the push; comma and period choose another, and P goes there, round the boulder.
#[test]
fn test_p_goes_to_a_side_a_boulder_is_pushed_from_and_comma_and_period_choose_which() {
    let mut rig = navigator(on(loose()));
    rig.press(ITEM_READ);
    rig.press(PATHFIND);
    rig.press(PATH_NEXT);
    rig.press(PATH_NEXT);
    rig.press(PATH_NEXT);
    rig.press(PATHFIND);
    let way = guidance(&rig);
    let end = *path_of(&way).last().unwrap();
    assert!([(95, 179), (96, 179)].contains(&end));
    assert_eq!(way.unwrap().borrow().push, Some("north"));
    rig.press(PATH_PREVIOUS);
    rig.press(ITEM_NEXT);
    rig.press(PATH_NEXT);
    assert_eq!(
        said(&rig.backend),
        [
            "object, 1 of 2, 5 east 2 south, moveable north or east into a hole",
            "to push east: 2 south, 4 east",
            "push north, 1 of 2",
            "push east into a hole, 2 of 2",
            "push north, 1 of 2",
            "to push north: 4 south, 5 east",
            "push east into a hole, 2 of 2",
            "item ball, 2 of 2, 9 east 7 south",
            "one way to it"
        ]
    );
}

/// A big boulder filling a path two cells wide, the player against its east side.
fn filled_path(pushes: &[&'static str]) -> Field {
    Field {
        interactables: vec![Interactable {
            size: (2, 2),
            code: BIG_BOULDER,
            source: 0x08D1F458,
            move_model: true,
            pushes: Some(pushes.iter().map(|&way| (way, false)).collect()),
            ..Interactable::new("obstacles", "object", (95, 177))
        }],
        ..Field::new(street().zone, (97, 178))
    }
}

/// `PATH_WALLS`.
fn path_walls() -> Vec<Cell> {
    let mut walls: Vec<Cell> = (80..120).flat_map(|x| [176, 179].map(|z| (x, z))).collect();
    walls.extend(
        [80, 119]
            .into_iter()
            .flat_map(|x| [177, 178].map(|z| (x, z))),
    );
    walls
}

/// Fiery Path (or_boulder_pathfinding_glitch): from its east side, "moveable east or west",
/// and P had no way to push it east. Only the sides the player can get to count.
#[test]
fn test_a_boulder_filling_a_path_moves_only_the_way_it_can_be_got_behind() {
    let mut rig = navigator(Want {
        blocked: path_walls(),
        ..on(filled_path(&["east", "west"]))
    });
    rig.press(ITEM_READ);
    rig.press(PATH_NEXT);
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        [
            "object, 1 of 1, 1 west, moveable west",
            "push west, 1 of 1",
            "to push west: object, 1 west"
        ]
    );
}

/// Shift and P said "to push east: Strength 2 west, 1 west" from a boulder's east side: a way
/// through it to where it is pushed from. Every way it moves is still said, none being open.
#[test]
fn test_no_way_to_a_boulders_far_side_goes_through_the_boulder() {
    let mut rig = navigator(Want {
        blocked: path_walls(),
        ..on(filled_path(&["east"]))
    });
    rig.press(ITEM_READ);
    rig.press_key("shift+p");
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        [
            "object, 1 of 1, 1 west, moveable east",
            "no path to object, object in the way",
            "no path to object"
        ]
    );
}

/// Off the way to push it north, the way found again still ends south of it, though its west
/// side, pushed east from, is nearer.
#[test]
fn test_a_way_to_push_a_boulder_found_again_keeps_to_its_side() {
    let mut rig = navigator(on(loose()));
    rig.press(ITEM_READ);
    rig.press(PATH_NEXT);
    rig.press(PATHFIND);
    step(&mut rig, &[(90, 174)]);
    let way = guidance(&rig);
    let end = *path_of(&way).last().unwrap();
    assert!([(95, 179), (96, 179)].contains(&end));
    assert_eq!(way.unwrap().borrow().push, Some("north"));
}

/// Route 104's bush stands in the way to an item ball (omega_ruby_bush.ctm), Rusturf
/// Tunnel's rock in the way on (omega_ruby_smash.ctm, spike 137). P walks round either as round
/// anything standing; Shift and P clears it, and says the move as the player reaches it. One
/// chosen itself is walked up to, with HMs or not.
#[test]
fn test_p_goes_round_a_bush_or_a_rock_and_shift_p_clears_it() {
    for (sprite, r#move) in [(BUSH, "Cut"), (CRACKED_BOULDER, "Rock Smash")] {
        let here = street();
        let mut interactables = here.interactables.clone();
        interactables.push(Interactable {
            code: sprite,
            source: 0x08D1F458,
            move_model: true,
            ..Interactable::new("obstacles", "object", (95, 177))
        });
        let blocked = Field {
            interactables,
            ..Field::new(here.zone, here.cell)
        };
        let mut walls = house_front();
        walls.extend(hedge());
        let mut rig = navigator(Want {
            blocked: walls,
            ..on(blocked)
        });
        rig.press(CATEGORY_PREVIOUS);
        rig.press(PATHFIND);
        let way = path_of(&guidance(&rig));
        assert!(!way.contains(&(95, 177)), "{move}");
        rig.press_key("shift+p");
        assert_eq!(
            last(&rig.backend),
            format!("5 east, 1 south, {move} 1 south, 3 south, 4 east"),
            "{move}"
        );
        let mut walked = cells(91..96, 175);
        walked.push((95, 176));
        step(&mut rig, &walked);
        assert_eq!(
            tail(&rig.backend, 2),
            ["1 south".to_string(), format!("{move} 1 south")],
            "{move}"
        );
        rig.press(CATEGORY_NEXT);
        rig.press(ITEM_READ);
        rig.press_key("shift+p");
        assert_eq!(last(&rig.backend), "object, 1 south", "{move}");
    }
}

/// Fiery Path's boulder fills a path two cells wide (omega_ruby_strength-boulders.ctm): P
/// walks round it, and Shift and P goes through both its rows, said with Strength, where it is
/// the one way in. Pushed two cells south it stands before the player, and the way goes on round
/// it there: it was said on through it, "Strength 2 south, 4 south".
#[test]
fn test_p_goes_round_a_big_boulder_and_shift_p_pushes_through_all_of_it() {
    let mut rig = navigator(Want {
        blocked: walled(pen(None)),
        ..on(pen_field())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "5 east, 1 south, then can't continue, object in the way"
    );
    rig.press_key("shift+p");
    assert_eq!(
        last(&rig.backend),
        "5 east, 1 south, Strength 2 south, 1 west, 4 south, 1 east"
    );
}

/// Shift and P's way says two pushes south and then a step round the boulder. Pushed as it
/// says, the way is followed leg by leg; pushed once more, the boulder stands elsewhere than the
/// way has it, and the way is found again with it there.
#[test]
fn test_the_way_past_a_big_boulder_is_found_again_where_it_was_pushed_too_far() {
    let shove = |rig: &Rig, at: Cell| {
        let mut r#where = rig.field.r#where.borrow_mut();
        for item in &mut r#where.as_mut().unwrap().interactables {
            if item.code == BIG_BOULDER {
                item.cell = at;
            }
        }
    };

    for further in [false, true] {
        let mut rig = navigator(Want {
            blocked: walled(pen(None)),
            ..on(pen_field())
        });
        rig.press(CATEGORY_PREVIOUS);
        rig.press_key("shift+p");
        rig.backend.spoken.borrow_mut().clear();
        let mut walked = cells(91..96, 175);
        walked.push((95, 176));
        step(&mut rig, &walked);
        shove(&rig, (95, 178));
        step(&mut rig, &[(95, 177)]);
        shove(&rig, (95, 179));
        step(&mut rig, &[(95, 178)]);
        assert_eq!(
            said(&rig.backend),
            ["1 south", "Strength 2 south", "1 west"]
        );
        if further {
            shove(&rig, (95, 180));
            // The game holds the player as they step up after it.
            rig.field.holding.set(true);
            step(&mut rig, &[(95, 179), (95, 179)]);
            assert_eq!(said(&rig.backend).len(), 3);
            rig.field.holding.set(false);
            step(&mut rig, &[(95, 179), (95, 179)]);
            assert_eq!(from(&rig.backend, 3), ["1 west, 3 south, 1 east"]);
            continue;
        }
        step(&mut rig, &[(94, 178)]);
        assert_eq!(from(&rig.backend, 3), ["4 south"]);
    }
}

/// Team Magma's Hideout listed every teleporter of the place, most in rooms the player was not
/// in. Walled into the pen, the item ball and the person are hidden, and the
/// boulder in its wall is not; pressed again, all are listed, as they are when pa3ds starts.
#[test]
fn test_ctrl_p_hides_what_shift_p_finds_no_way_to_and_shows_it_again() {
    let mut walls = pen(None);
    walls.extend([(95, 177), (96, 177)]);
    let mut rig = navigator(Want {
        blocked: walled(walls),
        ..on(pen_field())
    });
    rig.press_key("ctrl+p");
    rig.press(CATEGORY_PREVIOUS);
    rig.press_key("ctrl+p");
    rig.press(CATEGORY_NEXT);
    assert_eq!(
        said(&rig.backend),
        [
            "unreachable hidden",
            "obstacles, 1",
            "unreachable shown",
            "people, 1"
        ]
    );
}

/// Shift and P goes to a side a big boulder is pushed from, and this one, moved north or east,
/// is pushed from inside the pen alone: its north side, on the street, is no way to it, and
/// Ctrl and P hides it as Shift and P falls short of it.
#[test]
fn test_ctrl_p_hides_a_big_boulder_whose_push_sides_shift_p_finds_no_way_to() {
    let mut rig = navigator(Want {
        blocked: pen(None),
        ..on(loose())
    });
    rig.press_key("shift+p");
    rig.press_key("ctrl+p");
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        [
            "5 east, 1 south, then can't continue, object in the way",
            "unreachable hidden",
            "nothing here"
        ]
    );
}

/// Seafloor Cavern (movie36): a boulder pushed the wrong way can shut the way it was pushed to
/// open, so Shift and P goes round one however far that is.
#[test]
fn test_shift_p_goes_round_a_big_boulder_wherever_a_way_round_lies() {
    let mut rig = navigator(Want {
        blocked: walled(pen(Some((95, 186)))),
        ..on(pen_field())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press_key("shift+p");
    assert!(!last(&rig.backend).contains("Strength"));
    let way = path_of(&guidance(&rig));
    assert_eq!(way.last(), Some(&(95, 182)));
    assert!(
        !way.iter()
            .any(|cell| [(95, 177), (96, 177), (95, 178), (96, 178)].contains(cell))
    );
}

/// Victory Road (movie46): a boulder pushed into the foot of a corridor stuck there, and Shift and
/// P went on saying "Strength 2 south" through it. It goes into a boulder only a way a push moves
/// it, and as far as the player must walk into it: the pen's one way in is south through it, a wall
/// against its south side stops it, and so does one it meets a push short of the player being past
/// the gap.
#[test]
fn test_shift_p_pushes_a_big_boulder_only_a_way_it_moves() {
    for wall in [Some(179), Some(180), None] {
        let mut walls = pen(None);
        walls.extend(wall.into_iter().flat_map(|z| [(95, z), (96, z)]));
        let mut rig = navigator(Want {
            blocked: walled(walls),
            ..on(pen_field())
        });
        rig.press(CATEGORY_PREVIOUS);
        rig.press(PATHFIND);
        rig.press_key("alt+p");
        rig.press_key("shift+p");
        let stopped = "5 east, 1 south, then can't continue, object in the way";
        assert_eq!(
            tail(&rig.backend, 3),
            [
                stopped,
                "path off",
                if wall.is_some() {
                    stopped
                } else {
                    "5 east, 1 south, Strength 2 south, 1 west, 4 south, 1 east"
                }
            ]
        );
    }
}

/// As it does of a bush. One no push gets out of the way is in the way, whatever is brought.
#[test]
fn test_p_says_the_move_a_big_boulder_needs_only_where_a_push_opens_the_way() {
    for (wall, why) in [
        (None, "requires Strength"),
        (Some(179), "object in the way"),
    ] {
        let mut moving = pen_field();
        let boulder = moving.interactables.len() - 2;
        moving.interactables[boulder].pushes = Some(vec![("south", false)]);
        let mut walls = pen(None);
        walls.extend(wall.into_iter().flat_map(|z| [(95, z), (96, z)]));
        let mut rig = navigator(Want {
            blocked: walled(walls),
            ..on(moving)
        });
        rig.press(CATEGORY_PREVIOUS);
        rig.press(PATHFIND);
        assert_eq!(
            last(&rig.backend),
            format!("5 east, 1 south, then can't continue, {why}")
        );
    }
}

/// Ever Grande City's way into Victory Road's lower floor, walked into north off the water below
/// it, with the ground running on over it (movie45).
fn cave_mouth() -> Interactable {
    Interactable {
        size: (3, 1),
        zone: Some(0x7D),
        source: place_source(WARP_SOURCE, 3).unwrap(),
        way_in: Some(pathfind::NORTH),
        ..Interactable::new("exits", "passage", (95, 177))
    }
}

fn cave_cliff() -> Vec<Cell> {
    cells(80..120, 177)
}

fn under_cliff() -> Vec<Cell> {
    (80..120).flat_map(|x| [(x, 178), (x, 179)]).collect()
}

/// movie45: P took the player onto the ground over the cave mouth, "passage, 1 south", where no
/// step south is taken. The way to it ends on the water below, facing north.
#[test]
fn test_a_passage_is_walked_up_to_on_the_side_it_is_walked_into_from() {
    let walls = [house_front(), cave_cliff()].concat();
    let above = Field {
        interactables: vec![cave_mouth()],
        ..Field::new(street().zone, street().cell)
    };
    let mut rig = navigator(Want {
        blocked: walls.clone(),
        sea: under_cliff(),
        ..on(above)
    });
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_none() || path_of(&way).last().unwrap().1 != 176);
    let heard = last(&rig.backend);
    assert!(heard.contains("can't continue") || heard.starts_with("no path"));
    let below = Field {
        interactables: vec![cave_mouth()],
        ..Field::new(street().zone, (100, 178))
    };
    let mut rig = navigator(Want {
        blocked: walls,
        sea: under_cliff(),
        ..on(below)
    });
    rig.press(PATHFIND);
    let way = guidance(&rig);
    assert!(way.is_some() && path_of(&way).last() == Some(&(97, 178)));
}

/// Three of Rusturf Tunnel's rocks have a sign in their cell and a script of their own, and
/// stand across the tunnel between its halves: they are the rocks Rock Smash breaks to join
/// them, and Shift and P found no way to Verdanturf Town while they were walls (2026-09-29).
#[test]
fn test_a_rock_with_a_sign_under_it_is_smashed_all_the_same() {
    let here = street();
    let mut interactables = here.interactables.clone();
    interactables.push(Interactable {
        code: CRACKED_BOULDER,
        source: 0x08D1F458,
        move_model: true,
        ..Interactable::new("obstacles", "object", (95, 177))
    });
    interactables.push(Interactable {
        source: place_source(FURNITURE_SOURCE, 0).unwrap(),
        ..Interactable::new("signs", "sign", (95, 177))
    });
    let scripted = Field {
        interactables,
        ..Field::new(here.zone, here.cell)
    };
    let mut walls = house_front();
    walls.extend(hedge());
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(scripted)
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press_key("shift+p");
    assert_eq!(
        last(&rig.backend),
        "5 east, 1 south, Rock Smash 1 south, 3 south, 4 east"
    );
}

/// The game puts the player in a door's own cell before the warp, and the Pokémon Center's
/// door said a path to the Poké Mart a moment before it (poke_center_pc.ctm, 2026-09-24).
#[test]
fn test_a_door_walked_into_on_the_way_is_left_to_its_warp() {
    let here = street();
    let mut interactables = here.interactables.clone();
    interactables.push(Interactable {
        zone: Some(0xE1),
        source: place_source(WARP_SOURCE, 1).unwrap(),
        ..Interactable::new("exits", "door", (99, 172))
    });
    let street = Field {
        interactables,
        ..Field::new(here.zone, here.cell)
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street)
    });
    rig.press(PATHFIND);
    step(&mut rig, &[(99, 172)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    assert!(rig.nav.guiding());
    rig.field.visit.set(Some((0x08D1FF08, 0xE1)));
    step(&mut rig, &[(4, 9)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north"]);
    assert!(!rig.nav.guiding());
}

#[test]
fn test_a_warp_ends_the_path_quietly_and_a_field_rebuilt_in_place_does_not() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    rig.field.visit.set(Some((0x08D1FF08, 0x6)));
    step(&mut rig, &[(90, 175)]);
    step(
        &mut rig,
        &[(91, 175), (92, 175), (93, 175), (94, 175), (95, 175)],
    );
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "2 north"]);
    rig.field.visit.set(Some((0x08D1FF08, 0xDF)));
    step(&mut rig, &[(16, 18)]);
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "2 north"]);
    assert!(!rig.nav.guiding());
}

#[test]
fn test_beside_the_thing_p_says_where_it_is() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    walk_to(&rig, (95, 173));
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["door, 1 north"]);
    assert!(!rig.nav.guiding());
}

/// Asked for: "find a path to the closest it can be before saying can't continue", where P
/// on Route 119 said "no path to edge" and nothing more.
#[test]
fn test_with_no_way_there_p_goes_as_near_as_it_can_and_says_it_can_t_continue() {
    let ring: Vec<Cell> = (98..103)
        .flat_map(|x| (178..183).map(move |z| (x, z)))
        .filter(|&(x, z)| (x - 100i64).abs().max((z - 180i64).abs()) == 2)
        .collect();
    let mut walls = house_front();
    walls.extend(ring);
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        ["people, 1", "5 south, 7 east, then can't continue"]
    );
    let mut walked: Vec<Cell> = (176..181).map(|z| (90, z)).collect();
    walked.extend((91..98).map(|x| (x, 180)));
    step(&mut rig, &walked);
    assert_eq!(
        from(&rig.backend, 2),
        ["7 east", "can't continue, person, 3 east"]
    );
    assert!(!rig.nav.guiding());
}

/// Spike 165: under Route 126 the player's light rose into a pond, and the way into Sootopolis
/// City is in a pocket of its own. P goes to the light in theirs whose sea above reaches a dive
/// spot over the thing's pocket, and says that spot from there.
#[test]
fn test_under_the_water_p_goes_to_the_light_whose_sea_reaches_the_things_pocket() {
    let wall: Vec<Cell> = (80..101)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|&(x, z)| x == 80 || x == 100 || z == 160 || z == 199)
        .collect();
    let (pond, sea, theirs) = ((85, 168), (90, 170), (110, 175));
    let under = Field {
        interactables: vec![Interactable {
            size: (5, 1),
            zone: Some(0x4C),
            source: 0,
            ..Interactable::new("exits", "entrance", (115, 180))
        }],
        ..Field::new(0x42, (85, 170))
    };
    let open: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !wall.contains(cell))
        .collect();
    let mut rig = navigator(Want {
        blocked: wall,
        sea: open,
        ..on(under)
    });
    *rig.field.surfaces.borrow_mut() = IndexMap::from([
        (pond, Arc::new(HashSet::from([pond]))),
        (sea, Arc::new(HashSet::from([sea, theirs]))),
        (theirs, Arc::new(HashSet::from([sea, theirs]))),
    ]);
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        ["5 east, then can't continue, surface and go to the dive spot 20 east 5 south"]
    );
    step(&mut rig, &cells(86..91, 170));
    assert_eq!(
        last(&rig.backend),
        "can't continue, surface and go to the dive spot 20 east 5 south, entrance, 25 east 10 south"
    );
}

/// Spike 167: Sootopolis Gym's lower floor lies under the corridor to its way out, and a stair
/// climbs from it to the entrance's room. From the lower floor P led the player to the cell
/// under the way out, and on the corridor the Lass pacing below stood in the player's way.
#[test]
fn test_floor_over_floor_each_is_walked_as_itself_and_joined_by_the_stairs() {
    let way_out = Interactable {
        zone: Some(0x14),
        source: place_source(WARP_SOURCE, 0).unwrap(),
        height: Some(198.0),
        ..Interactable::new("exits", "way out", (100, 183))
    };
    let lass = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(-18.0),
        ..Interactable::new("people", "person", (100, 172))
    };
    let mut rig = navigator(Want {
        exits: true,
        ..on(Field {
            interactables: vec![way_out, lass],
            ..Field::new(0x1BC, (100, 175))
        })
    });
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 96..101 {
            floors.insert((x, 170), (None, Some(198.0)));
            floors.insert((x, 182), (Some(if x == 96 { -9.0 } else { -18.0 }), None));
        }
        for z in 171..182 {
            floors.insert((96, z), (Some(189.0 - 18.0 * (z - 171) as f64), None));
        }
        for z in 171..183 {
            floors.insert((100, z), (Some(-18.0), Some(198.0)));
        }
        floors.insert((100, 183), (None, Some(198.0)));
    }
    rig.field.level.set(Some(-18.0));
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        ["7 south, 4 west, 12 north, 4 east, 13 south"]
    );
    walk_to(&rig, (100, 171));
    rig.field.level.set(Some(198.0));
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "12 south");
}

/// X's Poké Ball Factory: its walkway at 90 crosses over a belt at 18, and P's ways off the
/// walkway were none, the belt carrying the player off it into nothing; the player stuck in the
/// factory's east room heard "can't continue" for both doors up there (spike
/// 259). A belt carries the player on its own floor, the ground's, and on no floor above it.
#[test]
fn test_a_walkway_over_a_conveyor_belt_is_walked_across_and_the_belt_carries_only_below() {
    let grunt = Interactable {
        height: Some(90.0),
        ..somebody((89, 170), 0x08D269E8)
    };
    let mut rig = navigator(on(Field {
        interactables: vec![grunt.clone()],
        ..Field::new(0x136, (100, 170))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 89..101 {
            floors.insert((x, 170), (None, Some(90.0)));
        }
        for z in 167..174 {
            let upper = floors.get(&(95, z)).and_then(|floor| floor.1);
            floors.insert((95, z), (Some(18.0), upper));
        }
    }
    *rig.field.conveyors.borrow_mut() = (168..174).map(|z| ((95, z), pathfind::NORTH)).collect();
    rig.field.level.set(Some(90.0));
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["10 west"]);
    walk_to(&rig, (95, 173));
    rig.field.level.set(Some(18.0));
    let below = Interactable {
        cell: (95, 166),
        height: Some(18.0),
        ..grunt
    };
    *rig.field.r#where.borrow_mut() = Some(Field {
        interactables: vec![below],
        ..Field::new(0x136, (95, 173))
    });
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "ride the belt 6 north");
}

/// X's Poké Ball Factory: the floor at (1, 20) is 36 under the switch's at (1, 21), and P's way
/// stepped straight up it, "1 south, 15 north", the player pressing south and hearing it again
/// (spike 259). Along one floor a step rises no more than a stair's: the way goes up the
/// ramp beside it.
#[test]
fn test_along_one_floor_a_step_up_a_wall_is_not_taken_and_a_ramp_beside_it_is() {
    let grunt = Interactable {
        height: Some(36.0),
        ..somebody((98, 170), 0x08D269E8)
    };
    let mut rig = navigator(on(Field {
        interactables: vec![grunt],
        ..Field::new(0x136, (90, 170))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 90..96 {
            floors.insert((x, 170), (Some(0.0), None));
        }
        for x in [96, 97] {
            floors.insert((x, 170), (Some(36.0), None));
        }
        floors.insert((90, 171), (Some(0.0), None));
        for x in 90..97 {
            floors.insert((x, 172), (Some(6.0 * (x - 90) as f64), None));
        }
        floors.insert((96, 171), (Some(36.0), None));
    }
    rig.field.level.set(Some(0.0));
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["2 south, 6 east, 2 north, 1 east"]);
}

/// x_tower_2 (spike 248): the Tower of Mastery's ramp curves round its statue, and P said each
/// curve of it as a leg of its own, "4 southeast, 9 south, 5 southwest, 11 west", which was
/// walked a key at a time, where one key held carries the player round. A run up a ramp is one
/// leg, said the way the ramp goes where it starts, whichever way the way zig-zags across it.
#[test]
fn test_a_run_up_a_ramp_is_one_leg_said_the_way_the_ramp_goes() {
    let stairs = Interactable {
        zone: Some(0x6),
        source: place_source(WARP_SOURCE, 0).unwrap(),
        height: Some(100.0),
        ..Interactable::new("exits", "stairs up", (113, 172))
    };
    let mut rig = navigator(Want {
        exits: true,
        ..on(Field {
            interactables: vec![stairs],
            ..Field::new(0x6, (94, 172))
        })
    });
    rig.field.ramp.set(true);
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 94..100 {
            floors.insert((x, 172), (Some(0.0), None));
        }
        for x in 100..110 {
            floors.insert((x, 172), (None, Some(10.0 * (x - 99) as f64)));
            floors.insert((x, 173), (None, Some(10.0 * (x - 99) as f64)));
        }
        for x in 110..113 {
            floors.insert((x, 172), (Some(100.0), None));
        }
    }
    rig.field.level.set(Some(0.0));
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["6 east, up the ramp 9 east, 3 east"]);
}

/// Spike 193: outside Sky Pillar the terraces stand 108 apart on three floors, and the one stair
/// up to Zinnia's goes from floor 0 at 108 onto floor 1 at 216. P went only as far as the sand
/// under her, "then can't continue".
#[test]
fn test_a_ladder_climbs_from_one_floor_onto_another() {
    let zinnia = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(216.0),
        ..Interactable::new("people", "person", (105, 174))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![zinnia],
        ..Field::new(0xB0, (98, 175))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 96..101 {
            floors.insert((x, 175), (Some(108.0), None));
        }
        for x in 101..106 {
            floors.insert((x, 175), (None, Some(216.0)));
        }
        floors.insert((105, 174), (None, Some(216.0)));
    }
    rig.field.level.set(Some(108.0));
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["2 east, then can't continue"]);
    rig.field.ladders.borrow_mut().extend([
        (((100, 175), (101, 175)), (108.0, 216.0)),
        (((101, 175), (100, 175)), (216.0, 108.0)),
    ]);
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "7 east");
}

/// movie47: in Victory Road, a stacked ground, Ctrl and P hid none of the
/// 8 things Shift and P fell short of, its walk taking a step onto any floor of a cell. Outside
/// Sky Pillar Zinnia's terrace stands 108 over the player's, and is hidden until the stair up to
/// it is there (spike 193).
#[test]
fn test_ctrl_p_hides_what_is_on_a_floor_no_step_climbs_to() {
    let zinnia = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(216.0),
        ..Interactable::new("people", "person", (105, 174))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![zinnia],
        ..Field::new(0xB0, (98, 175))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 96..101 {
            floors.insert((x, 175), (Some(108.0), None));
        }
        for x in 101..106 {
            floors.insert((x, 175), (None, Some(216.0)));
        }
        floors.insert((105, 174), (None, Some(216.0)));
    }
    rig.field.level.set(Some(108.0));
    rig.press_key("ctrl+p");
    rig.press(ITEM_READ);
    rig.field.ladders.borrow_mut().extend([
        (((100, 175), (101, 175)), (108.0, 216.0)),
        (((101, 175), (100, 175)), (216.0, 108.0)),
    ]);
    walk_to(&rig, (99, 175));
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        [
            "unreachable hidden",
            "nothing here",
            "person, 1 of 1, 6 east 1 north"
        ]
    );
}

/// Fortree City's bridge at 103 ends on a platform at 103, and under its last cell the ground
/// is open with no height. P went onto the platform and back onto the ground under the bridge,
/// "8 east, 2 west, 9 north" (omega_ruby_tree-city-regression.ctm, 2026-10-06).
#[test]
fn test_a_way_does_not_drop_off_a_bridge_through_a_floor_with_no_height() {
    let girl = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(0.0),
        ..Interactable::new("people", "person", (99, 172))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![girl],
        ..Field::new(0x11, (97, 175))
    }));
    {
        let mut floors = rig.field.floors.borrow_mut();
        for x in 96..101 {
            floors.insert((x, 175), (Some(0.0), Some(103.0)));
        }
        floors.insert((100, 175), (None, Some(103.0)));
        rig.field.bare.borrow_mut().insert(((100, 175), 0));
        for x in 101..104 {
            floors.insert((x, 175), (Some(103.0), None));
        }
        floors.insert((99, 174), (Some(0.0), None));
        floors.insert((99, 173), (Some(0.0), None));
    }
    rig.field.level.set(Some(103.0));
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["3 east, then can't continue"]);
}

/// Route 120's pond: water at -63 on the ground's floor from x 97 to 103 and z 174 to 176, a
/// bridge's deck at 0 over its middle row, and land at 0 at both ends of the bridge.
fn pond_under_a_bridge(rig: &Rig) {
    let mut floors = rig.field.floors.borrow_mut();
    for x in 97..104 {
        for z in [174, 175, 176] {
            floors.insert((x, z), (Some(-63.0), (z == 175).then_some(0.0)));
            rig.field.wet.borrow_mut().insert(((x, z), 0));
        }
    }
    for x in (94..97).chain(104..108) {
        floors.insert((x, 175), (Some(0.0), None));
    }
}

/// or_route-120: Route 120's bridges are decks at 0 over a pond at -63, and a
/// stacked ground read each cell's water off its ground, the pond: P on foot towards Fortree City
/// stopped at a bridge, "then can't continue", and Shift and P crossed with Surf.
#[test]
fn test_a_bridge_over_water_is_walked_on_foot_and_never_surfed() {
    let ranger = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(0.0),
        ..Interactable::new("people", "person", (107, 175))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![ranger],
        ..Field::new(0x31, (94, 175))
    }));
    pond_under_a_bridge(&rig);
    rig.field.level.set(Some(0.0));
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    rig.press(PATHFIND_HM);
    walk_to(&rig, (100, 175));
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["12 east", "12 east", "6 east"]);
}

/// or_acro_bike_pathfinding: on Route 119 Shift and P's way crossed a
/// bridge's deck and later surfed back under it, and the deck's cell it crossed again on the
/// river said "8 east, Surf 1 east, 15 east": water was looked for by cell, not by the floor.
#[test]
fn test_a_bridge_crossed_and_surfed_under_says_surf_only_on_the_water() {
    let ball = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(-63.0),
        ..Interactable::new("items", "item ball", (100, 173))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![ball],
        ..Field::new(0x31, (94, 175))
    }));
    pond_under_a_bridge(&rig);
    // A bank at the pond's level, a stair down from the bridge's end: no step along one floor
    // drops 63 onto the water.
    rig.field
        .floors
        .borrow_mut()
        .insert((104, 176), (Some(-63.0), None));
    *rig.field.ladders.borrow_mut() = IndexMap::from([
        (((104, 175), (104, 176)), (0.0, -63.0)),
        (((104, 176), (104, 175)), (-63.0, 0.0)),
    ]);
    rig.field.level.set(Some(0.0));
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND_HM);
    assert_eq!(
        said(&rig.backend),
        ["10 east, 1 south, Surf 4 west, Surf 2 north"]
    );
}

/// Under Route 120's bridges the pond runs on at -63, and a player surfing there keeps to it,
/// under the deck at 0 (or_route-120).
#[test]
fn test_a_player_surfing_under_a_bridge_stays_on_the_water() {
    let ball = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(-63.0),
        ..Interactable::new("items", "item ball", (100, 177))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![ball],
        ..Field::new(0x31, (97, 174))
    }));
    pond_under_a_bridge(&rig);
    rig.field.level.set(Some(-63.0));
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["3 east, 2 south"]);
}

/// Spike 193: outside Sky Pillar the sand runs on under the stair from the terrace at 324 down to
/// Zinnia's at 216, and P walked up the sand and onto her terrace by that stair, "6 south".
#[test]
fn test_a_ladder_is_not_climbed_from_the_floor_under_it() {
    let zinnia = Interactable {
        source: 0x08D269E8,
        move_model: true,
        height: Some(216.0),
        ..Interactable::new("people", "person", (105, 174))
    };
    let mut rig = navigator(on(Field {
        interactables: vec![zinnia],
        ..Field::new(0xB0, (105, 177))
    }));
    rig.field.floors.borrow_mut().extend([
        ((105, 177), (Some(0.0), None)),
        ((105, 176), (Some(0.0), Some(324.0))),
        ((105, 175), (Some(0.0), Some(216.0))),
        ((105, 174), (None, Some(216.0))),
    ]);
    rig.field.ladders.borrow_mut().extend([
        (((105, 176), (105, 175)), (324.0, 216.0)),
        (((105, 175), (105, 176)), (216.0, 324.0)),
    ]);
    rig.field.level.set(Some(0.0));
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["2 north, then can't continue"]);
}

/// Spike 167: each of Sootopolis Gym's corridors up to Wallace is shut until the room of thin ice
/// below it is cleared, by stepping on every tile once and last on an exit, and P to him stopped
/// at the shut corridor. The way goes over the ice instead, round the floor in its middle that is
/// no ice, and says the room is cleared where it ends.
#[test]
fn test_a_way_shut_beyond_thin_ice_goes_over_every_tile_and_clears_it() {
    let sign = Interactable {
        source: place_source(FURNITURE_SOURCE, 0).unwrap(),
        ..Interactable::new("signs", "sign", (96, 165))
    };
    let mut ways: HashSet<Cell> = (95..98)
        .flat_map(|x| (170..173).map(move |z| (x, z)))
        .collect();
    ways.extend([
        (95, 173),
        (95, 174),
        (95, 175),
        (96, 169),
        (96, 168),
        (96, 166),
    ]);
    let walls: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !ways.contains(cell))
        .collect();
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(Field {
            interactables: vec![sign],
            ..Field::new(0x1BC, (95, 175))
        })
    });
    *rig.field.ice.borrow_mut() = vec![IceRoom::new(
        (95, 170),
        (3, 3),
        254.0,
        vec![0, 0, 0, 0, 2, 0, 0, 0, 0],
        vec![(95, 170), (96, 170), (97, 170)],
    )];
    rig.press(CATEGORY_NEXT);
    rig.backend.spoken.borrow_mut().clear();
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        ["3 north, 2 east, 1 north, 2 west, 1 north, 2 east, and the ice is cleared"]
    );
    step(
        &mut rig,
        &[
            (95, 174),
            (95, 173),
            (95, 172),
            (96, 172),
            (97, 172),
            (97, 171),
            (96, 171),
            (95, 171),
            (95, 170),
            (96, 170),
            (97, 170),
        ],
    );
    assert_eq!(last(&rig.backend), "ice cleared, sign, 1 west 5 north");
}

/// Shift and P to the sign past the shut corridor goes over the ice and clears it, so Ctrl
/// and P keeps the sign, though no step reaches it before the room is cleared.
#[test]
fn test_ctrl_p_keeps_what_shift_p_reaches_by_clearing_thin_ice() {
    let sign = Interactable {
        source: place_source(FURNITURE_SOURCE, 0).unwrap(),
        ..Interactable::new("signs", "sign", (96, 165))
    };
    let mut ways: HashSet<Cell> = (95..98)
        .flat_map(|x| (170..173).map(move |z| (x, z)))
        .collect();
    ways.extend([
        (95, 173),
        (95, 174),
        (95, 175),
        (96, 169),
        (96, 168),
        (96, 166),
    ]);
    let walls: Vec<Cell> = (80..120)
        .flat_map(|x| (160..200).map(move |z| (x, z)))
        .filter(|cell| !ways.contains(cell))
        .collect();
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(Field {
            interactables: vec![sign],
            ..Field::new(0x1BC, (95, 175))
        })
    });
    *rig.field.ice.borrow_mut() = vec![IceRoom::new(
        (95, 170),
        (3, 3),
        254.0,
        vec![0, 0, 0, 0, 2, 0, 0, 0, 0],
        vec![(95, 170), (96, 170), (97, 170)],
    )];
    rig.press_key("ctrl+p");
    rig.press(ITEM_READ);
    assert_eq!(
        said(&rig.backend),
        ["unreachable hidden", "sign, 1 of 1, 1 east 10 north"]
    );
}

/// Spike 160: Fortree City's invisible Kecleon stands in the one way to the Gym, and the way as
/// near as the player could get as the crow flies ended behind a wall from it, on a walkway 7
/// cells south of the door. The way goes up to whoever stands in it instead, and says them.
#[test]
fn test_a_person_in_the_one_way_is_walked_up_to_and_said() {
    let ring: Vec<Cell> = (98..103)
        .flat_map(|x| (178..183).map(move |z| (x, z)))
        .filter(|&(x, z)| (x - 100i64).abs().max((z - 180i64).abs()) == 2 && (x, z) != (98, 180))
        .collect();
    let guard = Interactable {
        source: 0x08D1F000,
        move_model: true,
        ..Interactable::new("people", "person", (98, 180))
    };
    let here = street();
    let mut interactables = here.interactables.clone();
    interactables.push(guard);
    let street = Field {
        interactables,
        ..here
    };
    let mut walls = house_front();
    walls.extend(ring);
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(street)
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        "5 south, 7 east, then can't continue, person in the way"
    );
}

/// Route 7: the way west went through Shauna, standing in the open, on its way to the
/// Snorlax filling the road, and P said she was in the way (2026-10-19). The way goes round
/// whoever it can, and says who it cannot.
#[test]
fn test_somebody_the_way_goes_round_is_not_in_the_way() {
    let ring: Vec<Cell> = (98..103)
        .flat_map(|x| (178..183).map(move |z| (x, z)))
        .filter(|&(x, z)| (x - 100i64).abs().max((z - 180i64).abs()) == 2 && (x, z) != (98, 180))
        .collect();
    let guard = Interactable {
        source: 0x08D1F000,
        move_model: true,
        ..Interactable::new("people", "Snorlax", (98, 180))
    };
    let shauna = Interactable {
        source: 0x08D1FAB0,
        move_model: true,
        ..Interactable::new("people", "Shauna", (94, 180))
    };
    let here = street();
    let mut interactables = here.interactables.clone();
    interactables.extend([guard, shauna]);
    let street = Field {
        interactables,
        ..here
    };
    let mut walls = house_front();
    walls.extend(ring);
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(street)
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(ITEM_NEXT);
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    let said = last(&rig.backend);
    assert!(
        said.ends_with("then can't continue, Snorlax in the way"),
        "{said}"
    );
}

/// The Secret Base Guild listed a hidden Swimmer on the player's own cell, and P to the Fairy
/// Tale Girl beside them failed: the way as far as whoever stood in it first was no cells at all
/// (or_secret_base_guild_bug). Walled on her other three sides, as Aarune and the tables did.
#[test]
fn test_somebody_on_the_players_own_cell_is_not_in_the_way() {
    let swimmer = Interactable {
        source: 0x08D1F000,
        move_model: true,
        ..Interactable::new("people", "Swimmer", (90, 175))
    };
    let girl = Interactable {
        source: 0x08D1FAB0,
        move_model: true,
        ..Interactable::new("people", "Girl", (91, 175))
    };
    let mut rig = navigator(Want {
        blocked: vec![(91, 174), (92, 175), (91, 176)],
        ..on(Field {
            interactables: vec![swimmer, girl],
            ..Field::new(0x134, (90, 175))
        })
    });
    rig.press(ITEM_NEXT);
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["Girl, 2 of 2, 1 east", "Girl, 1 east"]);
}

/// Spike 161: Fortree Gym's doors stand across its ways, and are walked through by walking into
/// an arm, which turns the door. A wall with one gap, a door's arm standing across it.
#[test]
fn test_p_walks_through_a_rotating_door_and_says_the_push() {
    let wall: Vec<Cell> = (80..120).filter(|&x| x != 94).map(|x| (x, 177)).collect();
    let mut walls = house_front();
    walls.extend(wall);
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(street())
    });
    let door = RotatingDoor::new((95, 178), IndexMap::from([(pathfind::WEST, 1)]));
    *rig.field.edit.borrow_mut() = Some(Rc::new(move |ground: Ground| Ground {
        doors: vec![door.clone()],
        ..ground
    }));
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert!(last(&rig.backend).contains("push 1 south"));
}

/// A Linoone the DexNav found on Route 120 (movie26).
fn hidden() -> Interactable {
    Interactable {
        code: 264,
        source: 0x08D374E4,
        ..Interactable::new("pokémon", "hidden Pokémon", (98, 175))
    }
}

/// `replace(TOWN, interactables=(*TOWN.interactables, HIDDEN))`.
fn town_and_hidden() -> Field {
    let mut where_ = town();
    where_.interactables.push(hidden());
    where_
}

/// movie26: out of touch mode and along the list to it took long enough to lose it.
#[test]
fn test_a_hidden_pokemon_found_is_guided_to_and_p_is_on_it() {
    let r#where = town_and_hidden();
    let mut rig = navigator(Want {
        r#where: Some(r#where.clone()),
        exits: true,
        ..Want::default()
    });
    rig.nav.found(&r#where, &hidden(), true).unwrap();
    let spoken = rig.backend.spoken.borrow().clone();
    assert_eq!(spoken.len(), 1);
    let (first, interrupted) = &spoken[0];
    assert!(first.starts_with("hidden Pokémon, ") && !interrupted);
    assert!(rig.nav.guiding());
    rig.press(PATHFIND);
    assert_eq!(
        last(&rig.backend),
        first.strip_prefix("hidden Pokémon, ").unwrap()
    );
}

/// Walking away from a hidden Pokémon the DexNav found said a new way at every step
/// (movie26's replay); P asks for it, and is answered.
#[test]
fn test_walking_off_a_way_nobody_asked_for_finds_it_again_quietly() {
    let r#where = town_and_hidden();
    let mut rig = navigator(on(r#where.clone()));
    rig.nav.found(&r#where, &hidden(), true).unwrap();
    step(&mut rig, &[(93, 172), (92, 172)]);
    assert!(rig.backend.spoken.borrow().len() == 1 && rig.nav.guiding());
    assert!(
        rig.log
            .borrow()
            .iter()
            .any(|line| line.starts_with("path, quietly: "))
    );
    rig.press(PATHFIND);
    assert_eq!(rig.backend.spoken.borrow().len(), 2);
}

#[test]
fn test_a_hidden_pokemon_found_is_left_alone_unless_asked() {
    let r#where = town_and_hidden();
    let mut rig = navigator(Want {
        r#where: Some(r#where.clone()),
        navigation: Some(Navigation {
            guide_to_hidden: false,
            ..Navigation::default()
        }),
        ..Want::default()
    });
    rig.nav.found(&r#where, &hidden(), true).unwrap();
    assert!(rig.backend.spoken.borrow().is_empty() && !rig.nav.guiding());
}

#[test]
fn test_with_nowhere_nearer_p_says_there_is_no_path() {
    let mut walls = house_front();
    walls.extend([(89, 175), (91, 175), (90, 174), (90, 176)]);
    let mut rig = navigator(Want {
        blocked: walls,
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["people, 1", "no path to person"]);
    assert!(!rig.nav.guiding());
}

/// omega_ruby_movil.ctm (spike 142): P again halfway up Route 110 found no new way, said "no
/// path to path", and left nothing to follow. The way being walked stays, and P says what is
/// left of it.
#[test]
fn test_p_again_that_finds_no_way_keeps_the_way_being_walked_and_says_the_rest() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(PATHFIND);
    step(&mut rig, &[(91, 175), (92, 175), (93, 175)]);
    let held = guidance(&rig).unwrap();
    // Python makes `pathfind.find` answer None. `find` is called by name here, so the door's
    // approaches are made cells a way only goes round (`stepped`, which `open` ignores): the door
    // has no goal left to walk to, and `find` answers None for want of one, with every cell of
    // the way still open for `follow`.
    *rig.field.edit.borrow_mut() = Some(Rc::new(|mut ground: Ground| {
        ground.stepped.extend([(95, 173), (95, 171)]);
        ground
    }));
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["5 east, 2 north", "2 east, 2 north"]);
    assert!(rig.nav.guiding());
    // Not in the Python: with the real `find` P again finds the same way anew and says the same
    // words, so only the way kept tells the branch the test is for from the one beside it.
    assert!(
        Rc::ptr_eq(&held, rig.nav.guide.guidance.as_ref().unwrap()),
        "the way being walked is kept"
    );
    step(&mut rig, &[(94, 175), (95, 175)]);
    assert_eq!(last(&rig.backend), "2 north");
}

/// or_pathfinding_through_multiple_entrances: from Verdanturf Town's east end the way to its
/// houses goes out onto Route 117 and back, and "10 east" led the player out of the town with
/// no word of why; asked for: "10 east into Route 117". A leg between two
/// zones of one place says nothing more.
#[test]
fn test_a_leg_into_another_place_says_it() {
    let places: IndexMap<i64, &str> = IndexMap::from([
        (0x6, "Littleroot Town"),
        (0x2C, "Route 101"),
        (0x2D, "Route 101"),
    ]);
    let here = street();
    let (door, person) = (here.interactables[0].clone(), here.interactables[1].clone());
    let mut rig = navigator(Want {
        blocked: house_front(),
        place: Some(Arc::new(move |zone| {
            Ok(places.get(&zone).map(|place| place.to_string()))
        })),
        ..on(Field {
            cell: (102, 175),
            interactables: vec![door],
            ..street()
        })
    });
    let zones: IndexMap<i64, i64> = IndexMap::from([(10, 0x2C), (11, 0x2D)]);
    *rig.field.grid.borrow_mut() = Some(Grid {
        width: 12,
        height: 20,
        zones: (0..12 * 20)
            .map(|i| zones.get(&(i % 12)).copied().unwrap_or(0x6))
            .collect(),
    });
    rig.press(PATHFIND);
    assert_eq!(said(&rig.backend), ["7 west into Littleroot Town, 2 north"]);
    *rig.field.r#where.borrow_mut() = Some(Field {
        cell: (112, 180),
        interactables: vec![person],
        ..street()
    });
    rig.press(PATHFIND);
    assert_eq!(last(&rig.backend), "11 west");
}

#[test]
fn test_a_thing_gone_while_the_player_was_off_the_path_is_said_gone() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let here = street();
    *rig.field.r#where.borrow_mut() = Some(Field {
        interactables: here.interactables[..1].to_vec(),
        ..Field::new(here.zone, here.cell)
    });
    step(&mut rig, &[(90, 174)]);
    assert_eq!(last(&rig.backend), "person gone");
    assert!(!rig.nav.guiding());
}

/// Listed a part at a time, Sun's Hau'oli City has who stands in its Marina beyond the
/// Shopping District's list (`Field.beyond`): a way that crosses the line keeps to them
/// (ADR-0042).
#[test]
fn test_a_thing_in_another_part_of_the_place_is_not_gone() {
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(street())
    });
    rig.press(CATEGORY_PREVIOUS);
    rig.press(PATHFIND);
    let here = street();
    *rig.field.r#where.borrow_mut() = Some(Field {
        interactables: here.interactables[..1].to_vec(),
        beyond: here.interactables[1..].to_vec(),
        ..Field::new(here.zone, here.cell)
    });
    step(&mut rig, &[(90, 174)]);
    assert!(!said(&rig.backend).contains(&"person gone".to_string()));
    assert!(rig.nav.guiding());
}

/// Sun's zones are no grid of blocks: its ground says which zone a cell is in
/// (`Ground.zone_of`), and a leg into Hau'oli City's Marina says so (ADR-0042).
#[test]
fn test_a_leg_into_another_part_says_it_by_the_ground_s_own_zones() {
    let places: IndexMap<i64, &str> = IndexMap::from([
        (0x8, "Hau'oli City Shopping District"),
        (0x9, "Hau'oli City Marina"),
    ]);
    let door = street().interactables[0].clone();
    let mut rig = navigator(Want {
        blocked: house_front(),
        place: Some(Arc::new(move |zone| {
            Ok(places.get(&zone).map(|place| place.to_string()))
        })),
        ..on(Field {
            cell: (102, 175),
            interactables: vec![door],
            ..street()
        })
    });
    *rig.field.zone_of.borrow_mut() = Some(Arc::new(|cell: Cell| {
        Some(if cell.0 < 100 { 0x9 } else { 0x8 })
    }));
    rig.press(PATHFIND);
    assert_eq!(
        said(&rig.backend),
        ["7 west into Hau'oli City Marina, 2 north"]
    );
}

/// `DEFAULT_BINDINGS[mode][key]`.
fn bound(mode: &str, key: &str) -> &'static str {
    // The bindings live as long as the program; a `LazyLock` hands out `&'static` to them.
    let keys = &DEFAULT_BINDINGS[mode];
    keys[key].as_str()
}

/// ADR-0022 as amended 2026-10-29: a screen's own keys are taken from Azahar only while
/// it runs, so a number that is a button elsewhere stays one there.
#[test]
fn test_berry_pickers_number_row_is_taken_only_while_it_runs() {
    let digits: HashSet<String> = "1234567890".chars().map(|c| c.to_string()).collect();
    assert!(bound_keys(&DEFAULT_BINDINGS).is_disjoint(&digits));
    let mut taken = digits.clone();
    taken.extend(["c".to_string(), "r".to_string()]);
    assert_eq!(context_keys(&DEFAULT_CONTEXTS, Some(BERRY_PICKER)), taken);
    assert_eq!(
        "17890"
            .chars()
            .map(|key| DEFAULT_CONTEXTS[BERRY_PICKER][&key.to_string()].as_str())
            .collect::<Vec<_>>(),
        [BERRIES[0], BERRIES[6], POKEMON[0], POKEMON[1], POKEMON[2]]
    );
    assert!(context_keys(&DEFAULT_CONTEXTS, None).is_empty());
}

#[test]
fn test_the_users_keys_map_to_the_actions() {
    assert_eq!(
        "iojlk"
            .chars()
            .map(|key| bound(LIST, &key.to_string()))
            .collect::<Vec<_>>(),
        [
            CATEGORY_PREVIOUS,
            CATEGORY_NEXT,
            ITEM_PREVIOUS,
            ITEM_NEXT,
            ITEM_READ
        ]
    );
    assert_eq!(
        "o;lk"
            .chars()
            .map(|key| bound(DIRECTION, &key.to_string()))
            .collect::<Vec<_>>(),
        [NORTH, EAST, SOUTH, WEST]
    );
    for mode in [LIST, DIRECTION] {
        assert_eq!(
            "[]'p"
                .chars()
                .map(|key| bound(mode, &key.to_string()))
                .collect::<Vec<_>>(),
            [CATEGORY_PREVIOUS, CATEGORY_NEXT, MODE_TOGGLE, PATHFIND],
            "{mode}"
        );
    }
    let mut expected: HashSet<String> = "iojlk[];'prc,.uy"
        .chars()
        .map(|key| key.to_string())
        .collect();
    expected.extend(
        [
            "shift+k", "shift+j", "shift+p", "alt+p", "ctrl+p", "shift+r", "shift+c", "shift",
        ]
        .map(str::to_string),
    );
    assert_eq!(bound_keys(&DEFAULT_BINDINGS), expected);
    assert_eq!(DEFAULT_BINDINGS[TOUCH]["shift"], DRAG);
    for mode in [LIST, DIRECTION, TOUCH] {
        assert_eq!(
            [",", "."].map(|key| bound(mode, key)),
            [PATH_PREVIOUS, PATH_NEXT],
            "{mode}"
        );
    }
    assert_eq!(
        ["j", "l", "i", "o", "k", "u"].map(|key| bound(TOUCH, key)),
        [
            ITEM_PREVIOUS,
            ITEM_NEXT,
            ROW_PREVIOUS,
            ROW_NEXT,
            ITEM_READ,
            TAP
        ]
    );
    for mode in [LIST, DIRECTION, TOUCH] {
        assert_eq!(bound(mode, "'"), MODE_TOGGLE, "{mode}");
    }
    for mode in [LIST, DIRECTION] {
        assert_eq!(bound(mode, "shift+k"), RENAME, "{mode}");
        assert_eq!(bound(mode, "shift+j"), RENAME_SPEAKER, "{mode}");
        assert_eq!(bound(mode, "shift+p"), PATHFIND_HM, "{mode}");
        assert_eq!(bound(mode, "r"), OUR_SIDE, "{mode}");
        assert_eq!(bound(mode, "shift+r"), ENEMY_SIDE, "{mode}");
    }
    for mode in [LIST, DIRECTION, TOUCH] {
        assert_eq!(bound(mode, "c"), COORDINATES, "{mode}");
        assert_eq!(bound(mode, "shift+c"), ITEM_COORDINATES, "{mode}");
        assert_eq!(bound(mode, "alt+p"), PATHFIND_OFF, "{mode}");
        assert_eq!(bound(mode, "y"), REPEAT, "{mode}");
    }
}

/// M was the mode toggle for a day, and M is this machine's Start (`pa3ds.core.keyfile`): a key
/// pa3ds takes is a button the game never gets. The C-stick, the debug button and GPIO 14 are
/// the ones ORAS does not use, so those are the only overlaps the defaults are allowed: P, the
/// way there, is GPIO 14 here.
#[test]
fn test_no_key_of_the_default_bindings_is_a_button_the_player_presses() {
    // `read_text` reads a file with universal newlines.
    let config = include_str!("fake_qt_config.ini")
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let taken = keyfile::taken(&DEFAULT_BINDINGS, &azahar::emulator_keys(&config).unwrap());
    let controls: HashSet<String> = taken.into_iter().map(|(control, _, _)| control).collect();
    assert_eq!(
        controls,
        HashSet::from([
            "the C-stick".to_string(),
            "the debug button".to_string(),
            "the GPIO 14 button".to_string()
        ])
    );
}

#[test]
fn test_virtual_keys_are_named_as_their_letters_and_us_punctuation() {
    assert!(key_name(0x4B) == "k" && key_name(0x31) == "1");
    assert_eq!(
        [0xBA, 0xDB, 0xDD].map(key_name),
        [";".to_string(), "[".to_string(), "]".to_string()]
    );
    assert_eq!(key_name(0x70), "vk0x70");
}

/// Spike 102: on Lumiose's boulevards the chunks mark every cell a wall, so a way cannot be
/// found; the thing and its bearing still can, and the player hears why there is no more.
#[test]
fn test_p_on_a_rail_says_where_the_thing_is_and_that_no_route_is_known() {
    let here = street();
    let rail = Field {
        on_rail: true,
        ..here
    };
    let mut rig = navigator(on(rail));
    rig.press_key("p");
    assert_eq!(
        last(&rig.backend),
        "door, 5 east 3 north, no route on these streets"
    );
    assert!(!rig.nav.guiding());
}

/// Spike 105: on Lumiose's boulevards up walks the way the camera looks and a held left or
/// right turns it, so P says the holds and the steps, and the list says where things are from
/// the way the camera looks.
#[test]
fn test_on_a_rail_the_way_and_the_bearing_are_said_from_the_camera() {
    let rail = Field {
        heading: Some("east"),
        bearing: Some(92.0),
        ..street()
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(rail)
    });
    rig.press_key("p");
    assert_eq!(last(&rig.backend), "5 forward, hold left, 2 forward");
    rig.press(ITEM_PREVIOUS);
    assert_eq!(last(&rig.backend), "person, 2 of 2, 10 ahead 5 right");
}

/// Glittering Cave (spike 239): left and right turn the player and the camera swings after them,
/// so P says each turn, then the steps forward.
#[test]
fn test_under_a_camera_that_turns_with_the_player_p_says_the_turns() {
    let cave = Field {
        heading: Some("north"),
        bearing: Some(352.3),
        turning: true,
        ..street()
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(cave)
    });
    rig.press_key("p");
    assert_eq!(
        last(&rig.backend),
        "turn right, 5 forward, turn left, 2 forward"
    );
}

/// A tap of left or right leaves the camera between two ways, and up walks the player across
/// the street at its angle (spike 105).
#[test]
fn test_on_a_rail_a_camera_left_at_an_angle_is_straightened_first() {
    let rail = Field {
        heading: Some("east"),
        bearing: Some(60.0),
        ..street()
    };
    let mut rig = navigator(Want {
        blocked: house_front(),
        ..on(rail)
    });
    rig.press_key("p");
    assert_eq!(
        last(&rig.backend),
        "camera angled, hold left, hold right, 5 forward, hold left, 2 forward"
    );
}

/// A hold turns the camera and a tap leaves it partway: once it has stopped, the player
/// standing still hears the way from where it looks now, and nothing while it still turns
/// (spike 105).
#[test]
fn test_the_way_is_said_again_once_the_camera_stops_somewhere_new() {
    let now = Arc::new(SyncCell::new(0.0));
    let rail = Field {
        heading: Some("east"),
        bearing: Some(90.0),
        ..street()
    };
    let clock = now.clone();
    let mut rig = navigator(Want {
        blocked: house_front(),
        clock: Arc::new(move || clock.get()),
        ..on(rail.clone())
    });
    rig.press_key("p");

    /// The camera at `bearing` for `seconds`, the runtime polling every twentieth.
    fn camera(rig: &mut Rig, now: &SyncCell<f64>, rail: &Field, bearing: f64, seconds: f64) {
        *rig.field.r#where.borrow_mut() = Some(Field {
            heading: Some(nearest(bearing).unwrap()),
            bearing: Some(bearing),
            ..rail.clone()
        });
        for _ in 0..py::round(seconds * 20.0).unwrap() {
            now.set(now.get() + 0.05);
            let r#where = rig.field.poll().unwrap().unwrap();
            rig.nav.follow(&r#where).unwrap();
        }
    }

    camera(&mut rig, &now, &rail, 89.0, 1.0);
    assert_eq!(said(&rig.backend), ["5 forward, hold left, 2 forward"]);
    for bearing in [60.0, 30.0, 5.0] {
        camera(&mut rig, &now, &rail, bearing, 0.1);
    }
    assert_eq!(said(&rig.backend).len(), 1);
    camera(&mut rig, &now, &rail, 1.0, 0.5);
    assert_eq!(
        last(&rig.backend),
        "hold right, 5 forward, hold left, 2 forward"
    );
    camera(&mut rig, &now, &rail, 65.0, 0.5);
    assert_eq!(
        last(&rig.backend),
        "camera angled, hold left, hold right, 5 forward, hold left, 2 forward"
    );
    assert_eq!(said(&rig.backend).len(), 3);
}

/// Sun's field gives the eighth its ways are said by as its bearing: the player standing,
/// the camera swung 45 degrees west and stopped, the way is said again in the keys that walk it
/// now, the leg in hand and those after.
#[test]
fn test_in_sun_the_way_is_said_again_once_the_camera_settles_on_another_eighth() {
    let now = Arc::new(SyncCell::new(0.0));
    let street = Field {
        bearing: Some(0.0),
        ..street()
    };
    let clock = now.clone();
    let mut rig = navigator(Want {
        blocked: house_front(),
        clock: Arc::new(move || clock.get()),
        ..on(street.clone())
    });
    rig.press_key("p");
    *rig.field.r#where.borrow_mut() = Some(Field {
        bearing: Some(315.0),
        ..street
    });
    pathfind::leaning(-1, Some(-45.0));
    for _ in 0..10 {
        now.set(now.get() + 0.05);
        let r#where = rig.field.poll().unwrap().unwrap();
        rig.nav.follow(&r#where).unwrap();
    }
    assert_eq!(
        said(&rig.backend),
        ["5 east, 2 north", "5 southeast, 2 northeast"]
    );
}

/// For when the line was missed, and while the HP box is off the screen (ADR-0015; the
/// user's keys, 2026-09-29). A key's answer interrupts.
/// The touch screen, each held press kept (`core.touch.TouchScreen`), where Python's test gives the
/// navigator a stand-in for touch mode: touch mode is a `TouchMode` here, given its targets.
struct Holding {
    touches: RefCell<Vec<(&'static str, i64, i64)>>,
}

impl crate::core::touch::TouchScreen for Holding {
    fn tap(&self, _x: i64, _y: i64) {}

    fn slide(&self, _path: &[(i64, i64)], _seconds: f64) {}

    fn hold(&self, x: i64, y: i64, _rest: f64) {
        self.touches.borrow_mut().push(("hold", x, y));
    }

    fn r#move(&self, x: i64, y: i64) {
        self.touches.borrow_mut().push(("move", x, y));
    }

    fn release(&self) {
        self.touches.borrow_mut().push(("release", 0, 0));
    }
}

/// Shift stays down the whole drag, so Shift and J walks back as J does, where it would rename
/// the speaker; Shift coming up lets go, and so does leaving touch mode (ADR-0009).
///
/// Python's stand-in records the actions asked of touch mode; here a `TouchMode` holding a
/// Poké Puff and the Pokémon's stroke answers them, and its drag's touches say what was asked.
#[test]
fn test_while_a_touch_is_held_shift_keys_walk_and_letting_go_of_shift_lets_go() {
    use crate::games::common::touch::{self, Target, TouchMode};

    let backend = Rc::new(Recorder::default());
    let held = Rc::new(Holding {
        touches: RefCell::new(Vec::new()),
    });
    let targets = TouchMode::new(
        Rc::new(|| {
            Ok(vec![
                Target::new(1, "Sweet Poké Puff", 95, 23, 97.0, 40.0),
                Target::new(2, "stroke Pikachu", 160, 120, 0.0, 240.0),
            ])
        }),
        Rc::new(|_line: &str| {}),
        touch::ModeOptions {
            screen: Some(held.clone()),
            ..touch::ModeOptions::default()
        },
    );
    let mut nav = Navigator::new(
        Rc::new(FakeField::new(Some(town()), &[], &[], &[], &[])),
        Rc::new(Speech::plain(backend.clone())),
        Rc::new(|_line: &str| {}),
        Options {
            touch: Some(targets),
            drags: Some(Rc::new(|| Ok(true))),
            ..Options::default()
        },
    );
    nav.press(MODE_TOGGLE).unwrap();
    nav.press(MODE_TOGGLE).unwrap();
    nav.press_key(SHIFT_DOWN).unwrap();
    nav.press_key("shift+l").unwrap();
    nav.press_key("shift+j").unwrap();
    nav.press_key(SHIFT_UP).unwrap();
    nav.press_key(SHIFT_UP).unwrap();
    assert_eq!(
        *held.touches.borrow(),
        [
            ("hold", 95, 23),
            ("move", 160, 120),
            ("move", 95, 23),
            ("release", 0, 0)
        ]
    );
    assert_eq!(last(&backend), "let go on Sweet Poké Puff");
    nav.press_key(SHIFT_DOWN).unwrap();
    backend.spoken.borrow_mut().clear();
    nav.press(MODE_TOGGLE).unwrap();
    assert_eq!(said(&backend), ["let go on Sweet Poké Puff", "list mode"]);
    assert!(!nav.touch.as_ref().unwrap().holding());
}

/// A navigator in touch mode over a Poké Puff and the Pokémon's stroke, its drag's touches kept:
/// the Rust stand-in for Python's `Holding`, which records the actions asked of touch mode.
fn holding_navigator(
    toggle: bool,
    drags: Option<Rc<dyn Fn() -> bool>>,
    bindings: Option<crate::games::common::field::keys::Bindings>,
) -> (Navigator, Rc<Holding>, Rc<Recorder>) {
    use crate::games::common::touch::{self, Target, TouchMode};

    let backend = Rc::new(Recorder::default());
    let held = Rc::new(Holding {
        touches: RefCell::new(Vec::new()),
    });
    let targets = TouchMode::new(
        Rc::new(|| {
            Ok(vec![
                Target::new(1, "Sweet Poké Puff", 95, 23, 97.0, 40.0),
                Target::new(2, "stroke Pikachu", 160, 120, 0.0, 240.0),
            ])
        }),
        Rc::new(|_line: &str| {}),
        touch::ModeOptions {
            screen: Some(held.clone()),
            ..touch::ModeOptions::default()
        },
    );
    let mut nav = Navigator::new(
        Rc::new(FakeField::new(Some(town()), &[], &[], &[], &[])),
        Rc::new(Speech::plain(backend.clone())),
        Rc::new(|_line: &str| {}),
        Options {
            touch: Some(targets),
            toggle,
            drags: drags.map(|drags| Rc::new(move || Ok(drags())) as Rc<dyn Fn() -> _>),
            bindings,
            ..Options::default()
        },
    );
    nav.press(MODE_TOGGLE).unwrap();
    nav.press(MODE_TOGGLE).unwrap();
    (nav, held, backend)
}

/// ADR-0009 as amended 2026-10-28: in touch mode on a screen that drags, Pokémon-Amie's,
/// Shift alone picks up and lets go as it comes up, or with `drag` "toggle" one press picks up and
/// the next lets go; elsewhere Shift alone drags nothing, and touch mode keeps its keys with
/// Shift.
///
/// Python's stand-in records the actions asked, DRAG and ITEM_NEXT; here the drag's touches say
/// them: pressed on the move to the Pokémon, and let go.
#[test]
fn test_shift_alone_drags_on_the_screens_that_drag_held_or_tapped() {
    for (drag, keys) in [
        ("hold", vec![SHIFT_DOWN, "l", SHIFT_UP]),
        (
            "toggle",
            vec![SHIFT_DOWN, SHIFT_UP, "l", SHIFT_DOWN, SHIFT_UP],
        ),
    ] {
        let amie = Rc::new(Slot::new(true));
        let drags: Rc<dyn Fn() -> bool> = {
            let amie = amie.clone();
            Rc::new(move || amie.get())
        };
        let (mut nav, held, backend) = holding_navigator(drag == "toggle", Some(drags), None);
        for key in keys {
            nav.press_key(key).unwrap();
        }
        let touched = [("hold", 95, 23), ("move", 160, 120), ("release", 0, 0)];
        assert_eq!(*held.touches.borrow(), touched, "{drag}");
        assert!(
            last(&backend) == "let go on stroke Pikachu" && !nav.touch.as_ref().unwrap().holding(),
            "{drag}"
        );
        amie.set(false);
        nav.press_key(SHIFT_DOWN).unwrap();
        nav.press_key(SHIFT_UP).unwrap();
        assert!(
            *held.touches.borrow() == touched && !nav.touch.as_ref().unwrap().holding(),
            "{drag}"
        );
    }
}

/// ADR-0009 as amended 2026-10-29 and 2026-11-01: drag is bound as any action is,
/// Shift alone as it ships; bound to a key of the player's, held or tapped as `drag` says, with
/// Shift or without, Shift alone drags nothing. Where nothing drags the key says so, a key the
/// player chose that would otherwise be heard doing nothing.
#[test]
fn test_a_key_bound_to_drag_drags_as_shift_alone_did_and_shift_no_longer_does() {
    for (drag, key, keys) in [
        ("hold", "d", vec!["d", "l", "d up"]),
        ("toggle", "d", vec!["d", "d up", "l", "d", "d up"]),
        ("hold", "shift+d", vec!["shift+d", "shift+l", "shift+d up"]),
        (
            "toggle",
            "shift+d",
            vec!["shift+d", "shift+d up", "shift+l", "shift+d"],
        ),
    ] {
        let amie = Rc::new(Slot::new(true));
        let drags: Rc<dyn Fn() -> bool> = {
            let amie = amie.clone();
            Rc::new(move || amie.get())
        };
        let mut bindings = DEFAULT_BINDINGS.clone();
        let touch = bindings.get_mut(TOUCH).unwrap();
        touch.retain(|_, action| action != DRAG);
        touch.insert(key.to_string(), DRAG.to_string());
        let (mut nav, held, backend) =
            holding_navigator(drag == "toggle", Some(drags), Some(bindings));
        nav.press_key(SHIFT_DOWN).unwrap();
        nav.press_key(SHIFT_UP).unwrap();
        assert!(held.touches.borrow().is_empty(), "{keys:?}");
        for each in &keys {
            nav.press_key(each).unwrap();
        }
        let touched = [("hold", 95, 23), ("move", 160, 120), ("release", 0, 0)];
        assert_eq!(*held.touches.borrow(), touched, "{keys:?}");
        assert!(
            last(&backend) == "let go on stroke Pikachu" && !nav.touch.as_ref().unwrap().holding(),
            "{keys:?}"
        );
        amie.set(false);
        nav.press_key(key).unwrap();
        nav.press_key(&format!("{key} up")).unwrap();
        assert!(
            *held.touches.borrow() == touched && last(&backend) == "nothing to drag",
            "{keys:?}"
        );
    }
}

/// A press is never left down (ADR-0009): picked up on a screen that drags, it is let go by Shift
/// however the screen has changed since, held or tapped; and with `drag` "toggle" the tap key lets
/// go too, as it taps.
#[test]
fn test_a_drag_is_let_go_after_its_screen_has_gone() {
    for (drag, keys) in [
        ("hold", vec![SHIFT_DOWN, "l", SHIFT_UP]),
        ("toggle", vec![SHIFT_DOWN, SHIFT_UP, "l", SHIFT_DOWN]),
        ("toggle", vec![SHIFT_DOWN, SHIFT_UP, "l", "u"]),
    ] {
        let dragging = Rc::new(Slot::new(true));
        let drags: Rc<dyn Fn() -> bool> = {
            let dragging = dragging.clone();
            Rc::new(move || dragging.get())
        };
        let (mut nav, held, backend) = holding_navigator(drag == "toggle", Some(drags), None);
        nav.press_key(keys[0]).unwrap();
        dragging.set(false);
        for key in &keys[1..] {
            nav.press_key(key).unwrap();
        }
        assert!(
            *held.touches.borrow() == [("hold", 95, 23), ("move", 160, 120), ("release", 0, 0)]
                && !nav.touch.as_ref().unwrap().holding(),
            "{keys:?}"
        );
        assert_eq!(last(&backend), "let go on stroke Pikachu", "{keys:?}");
    }
}

#[test]
fn test_r_says_our_side_again_and_shift_r_the_enemys() {
    let backend = Rc::new(Recorder::default());
    let sides: Sides = Rc::new(|ours: bool| {
        Ok(Some(
            if ours {
                "Blaze♂ L10 20/30"
            } else {
                "Zigzagoon♂ L2 50%"
            }
            .to_string(),
        ))
    });
    let mut nav = Navigator::new(
        Rc::new(FakeField::new(Some(town()), &[], &[], &[], &[])),
        Rc::new(Speech::plain(backend.clone())),
        Rc::new(|_line: &str| {}),
        Options {
            sides: Some(sides),
            ..Options::default()
        },
    );
    nav.press(OUR_SIDE).unwrap();
    nav.press(ENEMY_SIDE).unwrap();
    assert_eq!(
        heard(&backend),
        [
            ("Blaze♂ L10 20/30".to_string(), true),
            ("Zigzagoon♂ L2 50%".to_string(), true)
        ]
    );
}

/// In any mode, off the map too; before anything is said, it says so.
#[test]
fn test_y_says_the_last_line_again_whatever_said_it() {
    let backend = Rc::new(Recorder::default());
    let speech = Rc::new(Speech::plain(backend.clone()));
    let mut nav = Navigator::new(
        Rc::new(FakeField::new(None, &[], &[], &[], &[])),
        speech.clone(),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    nav.press(REPEAT).unwrap();
    speech.say("Will you\ntrade?", Category::Dialogue);
    nav.press(REPEAT).unwrap();
    assert_eq!(
        heard(&backend),
        [
            ("nothing said yet".to_string(), true),
            ("Will you trade?".to_string(), false),
            ("Will you trade?".to_string(), true)
        ]
    );
}

/// A press is never silent: the player cannot tell a key that did nothing from one that was
/// not heard.
#[test]
fn test_the_sides_keys_say_no_battle_out_of_one() {
    let mut rig = navigator(Want {
        r#where: None,
        ..Want::default()
    });
    rig.press(OUR_SIDE);
    rig.press(ENEMY_SIDE);
    assert_eq!(said(&rig.backend), ["no battle", "no battle"]);
}

/// Kukui's loft is 248 above the lab's floor in Sun's units, its things listed with the
/// floor's and nothing said of it. Sun's player steps up 50 where gen 6's steps up 18, so what
/// is twice that is said, and a bed a little higher than the floor is not.
#[test]
fn test_a_thing_on_another_floor_says_how_far_above_in_the_games_own_steps() {
    let loft = Interactable {
        height: Some(253.0),
        ..Interactable::new("signs", "object", (90, 170))
    };
    let bed = Interactable {
        height: Some(60.0),
        ..Interactable::new("signs", "object", (92, 176))
    };
    for (thing, heard) in [(loft, Some("248 above")), (bed, None)] {
        let mut rig = navigator(on(Field {
            interactables: vec![thing],
            height: Some(5.0),
            climb: Some(50.0),
            ..Field::new(0x6, (90, 180))
        }));
        rig.press(ITEM_NEXT);
        let last = said(&rig.backend).last().unwrap().clone();
        match heard {
            Some(heard) => assert!(last.contains(heard), "{last}"),
            None => assert!(!last.contains("above"), "{last}"),
        }
    }
}
