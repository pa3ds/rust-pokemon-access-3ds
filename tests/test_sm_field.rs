//! Sun's field: where the player is, what is around them, and the keys that walk it, in a fake laid
//! out as spike 113 read the player's bedroom.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_emulator::FakeEmulator;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::fake_rom::TmpDir;
use super::fake_speech::Recorder;
use super::fake_words::{english_of, words_in};
use crate::core::SyncRefCell;
use crate::core::config::Ui;
use crate::core::discovery::Found;
use crate::core::folders::data_path;
use crate::core::memory::{self, Cache, ExactCache, Memory, RpcMemory};
use crate::core::names::Names;
use crate::core::rpc::{MAX_READ, Process, Rpc, UdpRpc};
use crate::core::rtti::ClassNames;
use crate::core::speech::Speech;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::field::ground::{Ground, Of, ROCK_SMASH, STRENGTH};
use crate::games::common::field::pad;
use crate::games::common::field::things::{
    FURNITURE_SOURCE, Field, Interactable, OBSTACLES, TELEPORTER, WARP_SOURCE, own_name,
};
use crate::games::common::scenes::{Beat, Scene};
use crate::games::common::session::Profile;
use crate::games::sm::field::ambush;
use crate::games::sm::field::camera;
use crate::games::sm::field::camera_regions::{CameraSource, Circle, FOLLOW, Regions, View};
use crate::games::sm::field::castle::{self, Castle, Pad, Spin, StatueRoom};
use crate::games::sm::field::lattice;
use crate::games::sm::field::parts::{self, AreaParts};
use crate::games::sm::field::props;
use crate::games::sm::field::pushing;
use crate::games::sm::field::reader::{self as field, SunFieldReader, Walls};
use crate::games::sm::field::walls::{AreaWalls, Block, Floors, Ridden, Side};
use crate::games::sm::field::zones::{self, Area, Record, Shape, SunZones};
use crate::games::sm::heaps::{self, Heaps};
use crate::games::sm::profile::{Options, SunProfile};
use crate::games::sm::rom::gametext::SunGameText;
use crate::games::sm::rom::text::SunText;
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT, VersionLayout};
use crate::py::{self, Kind, PySet, Result};

const C: f64 = field::CELL;
const BEDROOM: i64 = 0x1A;
const LIVING_ROOM: i64 = 0x1B;
const OUTSIDE: i64 = 0x00;
const AREA: i64 = 21;
const MANAGER: i64 = 0x34197000;
const PLAYER: i64 = 0x34198180;
const MEOWTH: i64 = 0x34198DF4;
const FREE: i64 = 0x341992B8;
const STATE: i64 = 0x30000E18;
const FIELDMAP: i64 = 0x30382440;
const LOADED: i64 = 0x341C86DC;
const THING: i64 = 0x30372C30;
const WARP: i64 = 0x30372894;
const AGAIN: i64 = 0x30372D00;
const BALL: i64 = 0x3037AEF4;
const POST: i64 = 0x30372E00;
const PROP: i64 = 0x30373000;
const BODY: i64 = 0x30373200;
const BODY_SHAPE: i64 = 0x30373300;
const TALK: i64 = 0x30373400;
const TALK_SHAPE: i64 = 0x30373500;
const HERE: i64 = 0x30373600;
const HERE_SHAPE: i64 = 0x30373700;
const BODIES: i64 = 0x3036F064;
const RANGES: i64 = 0x3036F4D8;
const SCENE: i64 = 0x30000374;
const TRANSLATOR: i64 = 0x3000A834;
const BOX: i64 = 0x30373100;
const TERRAIN: i64 = 0x30004398;
/// What holds Meowth's drawable node, and the node, set visible.
const HOLDER: i64 = 0x3096DA00;
const NODE: i64 = 0x3096DB00;
/// Each object's block, as the sweep reads it.
const SIZES: &[(i64, i64)] = &[
    (MANAGER, 0x24C),
    (PLAYER, 0x780),
    (MEOWTH, 0x494),
    (FREE, 0x494),
    (STATE, 0x40),
    (FIELDMAP, 0x180),
    (LOADED, 0x9C),
    (THING, 0x24),
    (WARP, 0x24),
    (AGAIN, 0x24),
    (BALL, 0x24),
    (POST, 0x24),
    (0x30372F00, 0x24),
    (0x3037B068, 0x24),
    (PROP, 0x74),
    (BOX, 0x34),
    (TRANSLATOR, 0x24),
    (BODY, 0x74),
    (BODY_SHAPE, 0x18),
    (TALK, 0x74),
    (TALK_SHAPE, 0x18),
    (HERE, 0x74),
    (HERE_SHAPE, 0x18),
    (TERRAIN, 0x80),
    (HOLDER, field::HOLDER_SIZE),
    (NODE, field::NODE_VISIBLE + 4),
    (SCENE, 0x48),
];

type Span = (i64, i64);

fn size_of(at: i64) -> i64 {
    SIZES.iter().find(|entry| entry.0 == at).unwrap().1
}

fn served(memory: &FakeMemory) -> HashMap<i64, Vec<u8>> {
    let mut pages = HashMap::new();
    for (base, page) in memory.pages() {
        for at in (0..page.len()).step_by(MAX_READ as usize) {
            let end = (at + MAX_READ as usize).min(page.len());
            pages.insert(base + at as i64, page[at..end].to_vec());
        }
    }
    pages
}

/// `emu.memory.update(pages)`.
fn update(emu: &FakeEmulator, memory: &FakeMemory) {
    for (at, data) in served(memory) {
        emu.set_page(at, data);
    }
}

fn connect(emu: &FakeEmulator) -> Arc<dyn Rpc> {
    Arc::new(UdpRpc::connect(emu.port()).unwrap())
}

fn floats(memory: &FakeMemory, address: i64, values: &[f64]) {
    let data: Vec<u8> = values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect();
    memory.write(address, &data);
}

fn le16(value: i64) -> Vec<u8> {
    (value as u16).to_le_bytes().to_vec()
}

fn le32(value: i64) -> Vec<u8> {
    (value as u32).to_le_bytes().to_vec()
}

/// `struct.pack_into`: `data` at `at` in `buffer`.
fn put(buffer: &mut [u8], at: i64, data: &[u8]) {
    buffer[at as usize..at as usize + data.len()].copy_from_slice(data);
}

fn silent() -> Rc<dyn Fn(&str)> {
    Rc::new(|_line: &str| {})
}

fn names(memory: &Arc<dyn Memory>) -> Arc<ClassNames> {
    Arc::new(ClassNames::new(memory.clone(), CODE))
}

fn place_names() -> SunText {
    let mut lines = vec![String::new(); 25];
    lines[6] = "Route 1".to_string();
    lines[24] = "Iki Town".to_string();
    SunText::new(IndexMap::from([(zones::PLACE_NAMES, lines)]))
}

/// `rom(people=())`.
fn rom() -> SunZones {
    rom_placing(Vec::new())
}

/// The bedroom's area as the ROM has it: its door, three cells wide, and the Ditto pillow;
/// zone 0 is Iki Town here, so the door says where it goes. And any `people` it places.
fn rom_placing(people: Vec<Record>) -> SunZones {
    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x20) as usize];
    for (zone, place) in [(BEDROOM, 6), (LIVING_ROOM, 6), (OUTSIDE, 24)] {
        put(
            &mut rows,
            zone * zones::ZONE_ROW + zones::ROW_PLACE,
            &le16(place),
        );
    }
    // The bedroom and living room stand for Route 1's two zones where a test walks between
    // them: one ground, so outdoors.
    for zone in [BEDROOM, LIVING_ROOM] {
        put(
            &mut rows,
            zone * zones::ZONE_ROW + zones::ROW_KIND,
            &le16(zones::OUTDOORS),
        );
    }
    let door = Record {
        zone: Some(BEDROOM),
        leads_to: Some(OUTSIDE),
        kind: zones::WARP_DOOR,
        ..record(
            53.5 * C,
            60.5 * C,
            Some(Shape {
                west: 52.5 * C,
                north: 60.5 * C,
                east: 54.5 * C,
                south: 60.5 * C,
            }),
        )
    };
    let pillow = Record {
        kind: 0x31,
        code: 5,
        ..record(
            50.5 * C,
            57.5 * C,
            Some(Shape {
                west: 50.1 * C,
                north: 57.1 * C,
                east: 50.9 * C,
                south: 57.9 * C,
            }),
        )
    };
    let post = Record {
        kind: 0x12,
        code: 0xB,
        ..record(47.5 * C, 57.5 * C, None)
    };
    let ball = Record {
        kind: zones::ITEM_BALL,
        code: 4,
        ..record(48.5 * C, 62.5 * C, None)
    };
    let hidden = Record {
        kind: zones::HIDDEN_ITEM,
        code: 307,
        ..record(44.5 * C, 62.5 * C, None)
    };
    let other = Record {
        zone: Some(BEDROOM),
        kind: zones::ITEM_BALL,
        code: 5,
        ..record(46.5 * C, 63.5 * C, None)
    };
    SunZones {
        rows,
        text: place_names(),
        areas: IndexMap::from([(
            AREA,
            Area {
                warps: vec![vec![door]],
                things: vec![vec![pillow, post]],
                people: vec![people],
                items: vec![vec![ball, hidden, other]],
                ..Area::default()
            },
        )]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    }
}

/// `Record(x, z, shape)`: every other field at its default.
fn record(x: f64, z: f64, shape: Option<Shape>) -> Record {
    Record {
        x,
        z,
        shape,
        ..Record::default()
    }
}

/// The player in the bedroom at cell (50, 60), the door two cells east, the pillow three north
/// and Meowth four west.
struct Bedroom {
    layout: VersionLayout,
    memory: Arc<FakeMemory>,
    vtables: HashMap<&'static str, i64>,
    found: Found,
    recorder: Rc<Recorder>,
    reads: Arc<SyncRefCell<Vec<Span>>>,
}

fn pages_of(blocks: &[(i64, i64)]) -> IndexMap<i64, Vec<u8>> {
    blocks
        .iter()
        .map(|&(at, size)| (at, vec![0; size as usize]))
        .collect()
}

fn heap_of(found: &[(i64, &str)]) -> IndexMap<i64, String> {
    found
        .iter()
        .map(|&(at, name)| (at, name.to_string()))
        .collect()
}

impl Bedroom {
    fn new() -> Bedroom {
        Bedroom::laid_out(SUN_LAYOUT)
    }

    /// `Bedroom(layout)`.
    fn laid_out(layout: VersionLayout) -> Bedroom {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let vtables: HashMap<&'static str, i64> = [
            field::MANAGER,
            field::MODEL,
            field::PLAYER,
            field::STATE,
            field::THING,
            field::WARP,
            field::ITEM,
            field::SPOT,
            field::FISHING,
            field::STATIC,
            props::PROP,
            props::BOX,
            props::CYLINDER,
            camera::CLASS,
            field::TERRAIN,
            field::DRESSED,
        ]
        .into_iter()
        .map(|name| (name, classes.add(name)))
        .collect();
        memory.u32(MANAGER, &[vtables[field::MANAGER]]);
        memory.u32(MANAGER + field::MANAGER_PLAYER, &[PLAYER, MEOWTH, FREE]);
        for (model, name) in [
            (PLAYER, field::PLAYER),
            (MEOWTH, field::MODEL),
            (FREE, field::MODEL),
        ] {
            memory.u32(model, &[vtables[name]]);
        }
        memory.u32(PLAYER + field::MODEL_NODE, &[0x3090D96C]);
        // The scene the player is pushed back by whose props are the bodies' (spike 325).
        memory.u32(PLAYER + props::PUSHED_BACK[1], &[SCENE]);
        memory.u32(SCENE + props::SCENE_ROOT, &[BODIES]);
        floats(
            &memory,
            PLAYER + layout.model_place,
            &[50.5 * C, 5.0, 60.5 * C],
        );
        memory.u32(MEOWTH + field::MODEL_NODE, &[0x3096D9CC]);
        floats(
            &memory,
            MEOWTH + layout.model_place,
            &[46.5 * C, 1.0, 60.5 * C],
        );
        memory.u32(MEOWTH + field::MODEL_CODE, &[0x77]);
        memory.u32(MEOWTH + field::MODEL_NUMBER, &[0x66]);
        memory.u32(MEOWTH + layout.model_shown, &[1]);
        memory.u32(MEOWTH + field::MODEL_DRAWN, &[HOLDER]);
        memory.u32(HOLDER + field::HOLDER_NODE, &[NODE]);
        memory.u32(NODE + field::NODE_VISIBLE, &[1]);
        memory.u32(STATE, &[vtables[field::STATE]]);
        memory.u32(STATE + field::STATE_FIELD, &[FIELDMAP]);
        memory.u32(FIELDMAP + field::FIELD_AREA, &[LOADED, BEDROOM]);
        // The Ultra games keep a pointer before the area's number.
        if layout.area_number != 0 {
            memory.u32(LOADED, &[LOADED + 0xD0, AREA]);
        } else {
            memory.u32(LOADED, &[AREA]);
        }
        for (actor, name, (x, z)) in [
            (THING, field::THING, (50.5, 57.5)),
            (WARP, field::WARP, (53.5, 60.5)),
        ] {
            memory.u32(actor, &[vtables[name]]);
            memory.u32(actor + field::ITEM_LIVE, &[0x30370000, 1, 1]);
            floats(&memory, actor + field::ACTOR_X, &[x * C, 1.0, z * C]);
        }
        let found = Found {
            pages: pages_of(SIZES),
            heap: heap_of(&[
                (MANAGER, field::MANAGER),
                (STATE, field::STATE),
                (THING, field::THING),
                (WARP, field::WARP),
            ]),
            partial: false,
        };
        Bedroom {
            layout,
            memory,
            vtables,
            found,
            recorder: Recorder::new(),
            reads: Arc::new(SyncRefCell::new(Vec::new())),
        }
    }

    /// What the reader lists after a sweep that found `found`, this bedroom's by default.
    fn listed(&self, rom: Option<SunZones>, found: Option<&Found>) -> Option<Field> {
        self.listed_hidden(rom, found, "off")
    }

    /// `listed(..., hidden_items=...)`.
    fn listed_hidden(
        &self,
        rom: Option<SunZones>,
        found: Option<&Found>,
        hidden_items: &str,
    ) -> Option<Field> {
        self.listed_naming(rom, found, hidden_items, IndexMap::new())
    }

    /// `listed(..., hidden_items=..., models=...)`.
    fn listed_naming(
        &self,
        rom: Option<SunZones>,
        found: Option<&Found>,
        hidden_items: &str,
        models: IndexMap<i64, String>,
    ) -> Option<Field> {
        self.listed_with(rom, found, hidden_items, models, None)
    }

    /// `listed(..., hidden_items=..., models=..., works=...)`.
    fn listed_with(
        &self,
        rom: Option<SunZones>,
        found: Option<&Found>,
        hidden_items: &str,
        models: IndexMap<i64, String>,
        works: Option<field::Works>,
    ) -> Option<Field> {
        let emu = FakeEmulator::new(served(&self.memory));
        let memory: Arc<dyn Memory> = Arc::new(Watched {
            memory: RpcMemory::new(connect(&emu)),
            reads: self.reads.clone(),
        });
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            rom.map(Arc::new),
            None,
            None,
            self.layout,
            hidden_items,
            IndexMap::new(),
            models,
            None,
            None,
            None,
            None,
            works,
            Rc::new(py::time::monotonic),
        );
        reader.track(found.unwrap_or(&self.found));
        let at = reader.poll().unwrap();
        at.map(|at| reader.interactables(&at).unwrap())
    }

    fn keys(
        &self,
        keys: &[&str],
        walls: Option<Rc<dyn Walls>>,
        found: Option<&Found>,
        zones_rom: Option<SunZones>,
        game_text: Option<SunGameText>,
    ) -> Vec<String> {
        self.keys_named(keys, walls, found, zones_rom, game_text, None)
    }

    /// `keys(..., named=named)`.
    fn keys_named(
        &self,
        keys: &[&str],
        walls: Option<Rc<dyn Walls>>,
        found: Option<&Found>,
        zones_rom: Option<SunZones>,
        game_text: Option<SunGameText>,
        named: Option<Arc<Names>>,
    ) -> Vec<String> {
        let emu = FakeEmulator::new(served(&self.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let profile = SunProfile::with(
            memory.clone(),
            names(&memory),
            Rc::new(Speech::plain(self.recorder.clone())),
            silent(),
            Options {
                zones: Some(Arc::new(zones_rom.unwrap_or_else(rom))),
                walls,
                game_text: game_text.map(Arc::new),
                named,
                ..Options::default()
            },
        );
        profile.track(found.unwrap_or(&self.found)).unwrap();
        profile.poll_field().unwrap();
        for key in keys {
            profile.press(key).unwrap();
        }
        self.recorder.spoken()
    }
}

/// Memory that notes every read outside the code.
struct Watched {
    memory: RpcMemory,
    reads: Arc<SyncRefCell<Vec<Span>>>,
}

impl Memory for Watched {
    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        if !(CODE.0 <= address && address < CODE.1) {
            self.reads.borrow_mut().push((address, size));
        }
        self.memory.read(address, size)
    }
}

/// `Found(pages, heap)` with the heap given as a map.
fn found_of(pages: &IndexMap<i64, Vec<u8>>, heap: IndexMap<i64, String>) -> Found {
    Found {
        pages: pages.clone(),
        heap,
        partial: false,
    }
}

/// `{**heap, **added}`.
fn with_heap(bedroom: &Bedroom, added: &[(i64, &str)]) -> Found {
    let mut heap = bedroom.found.heap.clone();
    heap.extend(heap_of(added));
    found_of(&bedroom.found.pages, heap)
}

#[test]
fn test_the_player_is_in_the_zone_the_field_says_at_the_cell_their_model_stands_in() {
    let at = Bedroom::new().listed(None, None).unwrap();
    assert_eq!((at.zone, at.cell), (BEDROOM, (50, 60)));
}

#[test]
fn test_people_things_and_exits_are_listed_where_the_field_placed_them() {
    let at = Bedroom::new().listed(Some(rom()), None).unwrap();
    let listed: HashMap<(String, String), ((i64, i64), (i64, i64), Option<i64>)> = at
        .interactables
        .iter()
        .map(|item| {
            (
                (item.category.clone(), item.kind.clone()),
                (item.cell, item.size, item.zone),
            )
        })
        .collect();
    let key = |category: &str, kind: &str| (category.to_string(), kind.to_string());
    assert_eq!(
        listed,
        HashMap::from([
            (key("people", "person"), ((46, 60), (1, 1), None)),
            (key("signs", "object"), ((50, 57), (1, 1), None)),
            (key("exits", "door"), ((52, 60), (3, 1), Some(OUTSIDE))),
        ])
    );
    let meowth = at
        .interactables
        .iter()
        .find(|item| item.category == "people")
        .unwrap();
    assert_eq!(
        (meowth.code, meowth.source, meowth.move_model),
        (0x77, MEOWTH, true)
    );
}

/// Ultra Sun keeps a move model's place and its flag further on, and the area's number after
/// a pointer (spike 317): read through its layout, its bedroom lists as Sun's does.
#[test]
fn test_ultra_sun_s_bedroom_is_read_through_its_own_layout() {
    let sun = Bedroom::new().listed(Some(rom()), None);
    let ultra = Bedroom::laid_out(ULTRA_LAYOUT).listed(Some(rom()), None);
    let (Some(sun), Some(ultra)) = (sun, ultra) else {
        panic!("both bedrooms listed");
    };
    assert_eq!((ultra.zone, ultra.cell), (BEDROOM, (50, 60)));
    assert_eq!(ultra.interactables, sun.interactables);
}

#[test]
fn test_without_the_rom_each_thing_is_its_own_cell_and_an_exit_leads_nowhere_named() {
    let at = Bedroom::new().listed(None, None).unwrap();
    let exits: Vec<_> = at
        .of("exits")
        .iter()
        .map(|item| (item.cell, item.size, item.zone))
        .collect();
    assert_eq!(exits, [((53, 60), (1, 1), None)]);
}

/// The byte after an object may be the GPU's, and reading that takes the emulator down
/// (ADR-0035): a manager pointing past its blocks is not followed.
#[test]
fn test_nothing_is_read_outside_a_block_the_sweep_read() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(MANAGER + field::MANAGER_PLAYER + 8, &[0x3F000000]);
    assert!(bedroom.listed(Some(rom()), None).is_some());
    assert!(!bedroom.reads.borrow().is_empty());
    for &(address, size) in bedroom.reads.borrow().iter() {
        assert!(
            SIZES
                .iter()
                .any(|&(start, length)| start <= address && address + size <= start + length),
            "{address:#x}+{size:#x}"
        );
    }
}

/// An `Rpc` that notes each read sent alone, as against in a burst.
struct Singles {
    rpc: Arc<dyn Rpc>,
    alone: SyncRefCell<Vec<i64>>,
}

impl Rpc for Singles {
    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        self.alone.borrow_mut().push(address);
        self.rpc.read(address, size)
    }

    fn read_each(&self, reads: &[(i64, i64)]) -> Result<IndexMap<i64, Vec<u8>>> {
        self.rpc.read_each(reads)
    }

    fn reply_seconds(&self) -> f64 {
        self.rpc.reply_seconds()
    }

    fn unsure(&self) -> bool {
        self.rpc.unsure()
    }

    fn confirm(&self) -> Result<bool> {
        self.rpc.confirm()
    }

    fn attach(&self) -> Result<Process> {
        self.rpc.attach()
    }
}

/// An area loading answers each read in about 5 ms, and the listing on arriving on Route 1,
/// a read or two an actor and a model, held polling up 1.35 s (sun_10.ctm, spike 60).
#[test]
fn test_the_listing_reads_the_actors_and_the_models_in_one_burst() {
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let singles = Arc::new(Singles {
        rpc: connect(&emu),
        alone: SyncRefCell::new(Vec::new()),
    });
    let cache = Arc::new(ExactCache::new(singles.clone()));
    let memory: Arc<dyn Memory> = cache.clone();
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        Some({
            let cache = cache.clone();
            Rc::new(move |reads: &[(i64, i64)]| cache.read_each(reads))
        }),
        SUN_LAYOUT,
    );
    reader.track(&bedroom.found);
    let listed = memory::phase(&*cache, "field", || {
        let at = reader.poll()?;
        assert!(at.is_some());
        singles.alone.borrow_mut().clear();
        reader.interactables(&at.unwrap())
    })
    .unwrap();
    assert_eq!(listed.interactables.len(), 3);
    let alone = singles.alone.borrow();
    assert!(![THING, WARP, MEOWTH].iter().any(|at| alone.contains(at)));
}

/// A sweep between whole sweeps read only the blocks near what was found before, and the field
/// and the area loaded were not among them: read only inside what was swept, the keys said "no
/// map" in the bedroom (sun_3.ctm); the field is in heap 0x21, whose own blocks no walk reads.
#[test]
fn test_the_field_is_read_where_its_pointers_lead_whatever_the_sweep_read() {
    let bedroom = Bedroom::new();
    let near = found_of(
        &pages_of(&[MANAGER, PLAYER, STATE, THING, WARP].map(|at| (at, size_of(at)))),
        bedroom.found.heap.clone(),
    );
    let at = bedroom.listed(Some(rom()), Some(&near)).unwrap();
    assert_eq!((at.zone, at.interactables.len()), (BEDROOM, 3));
}

/// A map loaded in the field's own run, as Kukui walks the player on towards Iki Town, builds
/// another state, and until a sweep found it the keys said "no map" for 13 s
/// (us_getting_starter): the field the GameManager holds is read first.
#[test]
fn test_the_field_is_the_one_the_game_manager_holds_whatever_states_a_sweep_found() {
    let bedroom = Bedroom::new();
    let unswept = found_of(
        &bedroom.found.pages,
        bedroom
            .found
            .heap
            .iter()
            .filter(|(_at, name)| name.as_str() != field::STATE)
            .map(|(&at, name)| (at, name.clone()))
            .collect(),
    );
    for (fieldmap, zone) in [(FIELDMAP, Some(BEDROOM)), (0, None)] {
        let memory: Arc<dyn Memory> = bedroom.memory.clone();
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            Some(Arc::new(rom())),
            None,
            None,
            SUN_LAYOUT,
            "off",
            IndexMap::new(),
            IndexMap::new(),
            Some(Rc::new(move || Ok(fieldmap))),
            None,
            None,
            None,
            None,
            Rc::new(py::time::monotonic),
        );
        reader.track(&unswept);
        let at = reader.poll().unwrap();
        assert_eq!(at.map(|at| at.zone), zone, "{fieldmap:#x}");
    }
}

#[test]
fn test_the_field_is_not_up_until_the_player_has_a_model_on_it() {
    let bedroom = Bedroom::new();
    bedroom.memory.u32(PLAYER + field::MODEL_NODE, &[0]);
    assert_eq!(bedroom.listed(Some(rom()), None), None);
}

#[test]
fn test_the_keys_walk_the_list_nearest_first_and_p_says_there_is_no_route() {
    assert_eq!(
        Bedroom::new().keys(&["k", "l", "l", "p"], None, None, None, None),
        [
            "Route 1",
            "door to Iki Town, 1 of 3, 2 east",
            "object, 2 of 3, 3 north",
            "person, 3 of 3, 4 west",
            "person, 4 west, no route in this game yet",
        ]
    );
}

/// The layout of 'ED' as spike 113 read area 21 out of `a/0/8/2`: a section a kind, a part a
/// zone, each part's records and then the shapes they point at.
#[test]
fn test_an_area_s_warps_and_things_are_read_from_its_event_data() {
    let mut warp = vec![0u8; zones::WARP_RECORD as usize];
    put(&mut warp, 4, &f32s(&[2075.0, 1.0, 2565.0]));
    put(
        &mut warp,
        zones::WARP_ZONE,
        &[le16(BEDROOM), le16(LIVING_ROOM)].concat(),
    );
    let line = [
        le32(1),
        le32(zones::LINE),
        f32s(&[2140.0, 1.0, 2565.0, 2010.0, 1.0, 2565.0, 400.0]),
    ]
    .concat();
    let after = 4 + warp.len() as i64;
    put(&mut warp, zones::WARP_SHAPE, &le32(after));
    let mut thing = vec![0u8; zones::THING_RECORD as usize];
    put(&mut thing, 4, &f32s(&[2454.0, -5.0, 1977.0]));
    put(&mut thing, zones::THING_HIDDEN, &le32(0x378));
    let r#box = [
        le32(1),
        le32(zones::CYLINDER),
        f32s(&[2454.0, -5.0, 1977.0, 100.0, 150.0]),
    ]
    .concat();
    let after = 4 + thing.len() as i64;
    put(&mut thing, zones::THING_SHAPE, &le32(after));
    let parts: HashMap<i64, Vec<u8>> = HashMap::from([
        (zones::WARPS, [le32(1), warp, line].concat()),
        (zones::THINGS, [le32(1), thing, r#box].concat()),
    ]);
    let mut sections: Vec<Vec<u8>> = Vec::new();
    for number in 0..4 {
        let part = parts.get(&number).cloned().unwrap_or_else(|| le32(0));
        sections.push(
            [
                b"EM".to_vec(),
                le16(1),
                le32(12),
                le32(12 + part.len() as i64),
                part,
            ]
            .concat(),
        );
    }
    let mut offsets: Vec<i64> = Vec::new();
    let mut at = 4 + 4 * (sections.len() as i64 + 1);
    for section in &sections {
        offsets.push(at);
        at += section.len() as i64;
    }
    let mut data = [b"ED".to_vec(), le16(sections.len() as i64)].concat();
    for offset in offsets {
        data.extend(le32(offset));
    }
    data.extend(le32(at));
    data.extend(sections.concat());
    let area = zones::area(&data).unwrap();
    let rom = SunZones {
        rows: vec![0; (zones::ZONE_ROW * 0x20) as usize],
        text: place_names(),
        areas: IndexMap::from([(AREA, area)]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    let door = rom
        .record(AREA, zones::WARPS, 2075.0, 2565.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        (door.zone, door.leads_to, door.shape),
        (
            Some(BEDROOM),
            Some(LIVING_ROOM),
            Some(Shape {
                west: 2010.0,
                north: 2565.0,
                east: 2140.0,
                south: 2565.0
            })
        )
    );
    let shelf = rom
        .record(AREA, zones::THINGS, 2454.0, 1977.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        (shelf.when, shelf.shape),
        (
            Some((0x378, 0)),
            Some(Shape {
                west: 2404.0,
                north: 1902.0,
                east: 2504.0,
                south: 2052.0
            })
        )
    );
    assert_eq!(
        rom.record(AREA, zones::THINGS, 2454.0, 1978.0).unwrap(),
        None
    );
}

fn f32s(values: &[f64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect()
}

/// Heap 0x0b is under heap 3: met first as a root, its siblings were not followed, and heap
/// 3's walk lost the 34 heaps after it (spike 113).
#[test]
fn test_a_wanted_heap_under_another_still_has_the_heaps_after_it_walked() {
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    let table = 0x08000000;
    let heap = |at: i64, ident: i64, used: i64, child: i64, sibling: i64| -> i64 {
        memory.u32(at, &[ctr]);
        memory.u32(at + heaps::ID, &[ident]);
        memory.write(at + heaps::HEAD, heaps::EXPH);
        memory.u32(at + heaps::HEAD + heaps::NEXT, &[sibling, child]);
        memory.u32(at + heaps::HEAD + heaps::USED, &[used]);
        memory.u32(table + ident * heaps::ENTRY, &[at]);
        at + heaps::HEAD
    };
    let block = |at: i64, size: i64| -> Span {
        memory.u16(at, heaps::USED_BLOCK);
        memory.u32(at + heaps::BLOCK_SIZE, &[size]);
        (at + heaps::BLOCK_HEADER, at + heaps::BLOCK_HEADER + size)
    };
    let models = block(0x34197000, 0x4B4);
    let dialogue = block(0x32A70000, 0x114);
    let after = heap(0x33000000, 0x24, models.0 - heaps::BLOCK_HEADER, 0, 0);
    let under = heap(
        0x32A6913C - heaps::HEAD,
        0x0B,
        dialogue.0 - heaps::BLOCK_HEADER,
        0,
        after,
    );
    heap(0x32869038 - heaps::HEAD, 3, 0, under, 0);
    let emu = FakeEmulator::new(served(&memory));
    let classes: Arc<dyn Memory> = memory.clone();
    let wanted: Vec<i64> = PySet::of([3, 0x0B]).iter().collect();
    let mut spans = Heaps::with(
        connect(&emu),
        names(&classes),
        Rc::new(|_line: &str| {}),
        &wanted,
        &heaps::UNREAD,
    )
    .spans()
    .unwrap();
    spans.sort();
    assert_eq!(spans, [dialogue, models]);
}

/// On Route 1's second zone the word read 0x10001, and every key said "no map" from there to
/// Iki Town (sun_4.ctm, 2026-09-26).
#[test]
fn test_a_zone_is_the_field_s_low_half_word() {
    let bedroom = Bedroom::new();
    bedroom.memory.u16(FIELDMAP + field::FIELD_ZONE + 2, 1);
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert_eq!(at.zone, BEDROOM);
}

/// A model that keeps a trainer record's number, drawn as its model, is that trainer, wherever
/// they have walked to from the record's place; a thing is what it says, and a door the building
/// behind it (spike 291).
#[test]
fn test_the_keys_say_the_game_s_own_words_for_a_trainer_a_thing_and_a_door() {
    let bedroom = rom();
    let trainer = Record {
        x: 40.5 * C,
        z: 63.5 * C,
        shape: None,
        zone: Some(BEDROOM),
        kind: 25,
        code: 0x77,
        number: 0x66,
        ..Default::default()
    };
    let mut areas = bedroom.areas.clone();
    areas[&AREA] = Area {
        trainers: vec![vec![trainer]],
        ..bedroom.areas[&AREA].clone()
    };
    let zones_rom = SunZones { areas, ..bedroom };
    let words = SunGameText {
        trainers: IndexMap::from([((BEDROOM, 0x66), "Youngster Jimmy".to_string())]),
        places: IndexMap::from([
            (
                (
                    BEDROOM,
                    field::place_of(WARP_SOURCE, 53.5 * C, 60.5 * C).unwrap(),
                ),
                "Pokémon Center".to_string(),
            ),
            (
                (
                    BEDROOM,
                    field::place_of(FURNITURE_SOURCE, 50.5 * C, 57.5 * C).unwrap(),
                ),
                "It's a Ditto pillow".to_string(),
            ),
        ]),
        ..SunGameText::default()
    };
    assert_eq!(
        Bedroom::new().keys(&["k", "l", "l"], None, None, Some(zones_rom), Some(words)),
        [
            "Route 1",
            "Pokémon Center to Iki Town, 1 of 3, 2 east",
            "It's a Ditto pillow, 2 of 3, 3 north",
            "Youngster Jimmy, 3 of 3, 4 west",
        ]
    );
}

/// A model that keeps a person record's number is that one person, as a trainer is: naming
/// one old man named every old man, with no "only this one" to choose (2026-12-11).
#[test]
fn test_a_townsperson_is_their_own_record_so_one_can_be_named_alone() {
    let person = Record {
        zone: Some(BEDROOM),
        code: 0x77,
        number: 0x66,
        ..record(40.5 * C, 63.5 * C, None)
    };
    let r#where = Bedroom::new()
        .listed(Some(rom_placing(vec![person])), None)
        .unwrap();
    let own: Vec<_> = r#where
        .of("people")
        .iter()
        .map(|item| item.own().unwrap())
        .collect();
    assert_eq!(own, [Some(own_name(BEDROOM, 0x66).unwrap())]);
}

/// ADR-0023: a Pokémon Center's café owner is drawn as every old man is, so the shipped table names
/// them by the shared script they run, ahead of the look's name; the player's own name for that one
/// still comes first.
#[test]
fn test_a_cafe_owner_is_named_apart_from_the_old_men_drawn_alike() {
    let tmp_path = TmpDir::new();
    let person = Record {
        zone: Some(BEDROOM),
        code: 0x77,
        number: 0x66,
        script: 5290,
        ..record(40.5 * C, 63.5 * C, None)
    };
    let zones_rom = rom_placing(vec![person]);
    let words = Words::new(
        ENGLISH,
        Some(&field::names()),
        IndexMap::new(),
        Rc::new(|_line: &str| {}),
    )
    .unwrap();
    let named =
        Arc::new(Names::load("niji_loc", Some(tmp_path.path()), "", Some(&words), None).unwrap());

    let owner = || {
        Bedroom::new()
            .keys_named(
                &["k", "l", "l"],
                None,
                None,
                Some(zones_rom.clone()),
                Some(SunGameText::default()),
                Some(named.clone()),
            )
            .last()
            .cloned()
            .unwrap()
    };
    assert_eq!(owner(), "Café owner, 3 of 3, 4 west");
    let (_, zone, slot) = own_name(BEDROOM, 0x66).unwrap();
    named.name_place(zone, slot, "Grandpa").unwrap();
    assert_eq!(owner(), "Grandpa, 3 of 3, 4 west");
}

/// After Giovanni the list had Cosmoem, which the game keeps behind the chair of the white
/// room (us_episode_rr_vs_giovani): left out in that cell, and listed once a scene moves it.
#[test]
fn test_someone_waiting_out_of_sight_for_a_scene_is_not_listed() {
    let people = |x: f64, z: f64| -> Vec<(i64, i64)> {
        let bedroom = Bedroom::new();
        floats(
            &bedroom.memory,
            MEOWTH + SUN_LAYOUT.model_place,
            &[x * C, 1.0, z * C],
        );
        let r#where = bedroom.listed(Some(rom_placing(Vec::new())), None).unwrap();
        r#where.of("people").iter().map(|item| item.cell).collect()
    };

    field::PARKED_NOW.with(|parked| parked.set(&[(BEDROOM, (43, 8))]));
    let (behind, moved) = (people(43.5, 8.5), people(43.5, 35.5));
    field::PARKED_NOW.with(|parked| parked.set(field::PARKED));
    assert_eq!(behind, []);
    assert_eq!(moved, [(43, 35)]);
}

/// An item actor is a ball still on the ground; a thing of a signpost's kind is a sign; Iki
/// Town built five of its things twice, once for each of two scripts (spike 115).
#[test]
fn test_a_ball_on_the_ground_a_signpost_and_a_thing_built_twice_are_each_said_once() {
    let bedroom = Bedroom::new();
    let added = [
        (BALL, field::ITEM, (48.5, 62.5)),
        (AGAIN, field::THING, (50.5, 57.5)),
        (POST, field::THING, (47.5, 57.5)),
    ];
    for (actor, name, (x, z)) in added {
        bedroom.memory.u32(actor, &[bedroom.vtables[name]]);
        bedroom.memory.u32(actor + field::ARMED, &[1]);
        bedroom.memory.u32(actor + field::ITEM_LIVE, &[0x3037B600]);
        floats(
            &bedroom.memory,
            actor + field::ACTOR_X,
            &[x * C, 1.0, z * C],
        );
    }
    let found = with_heap(&bedroom, &added.map(|(actor, name, _at)| (actor, name)));
    let at = bedroom.listed(Some(rom()), Some(&found)).unwrap();
    let mut listed: Vec<(String, String, (i64, i64), i64)> = at
        .interactables
        .iter()
        .filter(|item| item.category != "people")
        .map(|item| {
            (
                item.category.clone(),
                item.kind.clone(),
                item.cell,
                item.code,
            )
        })
        .collect();
    listed.sort();
    let row = |category: &str, kind: &str, cell, code| {
        (category.to_string(), kind.to_string(), cell, code)
    };
    assert_eq!(
        listed,
        [
            row("exits", "door", (52, 60), zones::WARP_DOOR),
            row("items", "item ball", (48, 62), 4),
            row("signs", "object", (50, 57), 0),
            row("signs", "sign", (47, 57), 0),
        ]
    );
}

/// Route 1's Pokémon Center's PC is a thing with no script running case 5011, as is every
/// Center's (spike 318), and Paniola Ranch's, of another kind, said "object" in play.
#[test]
fn test_a_thing_running_the_pc_s_case_is_the_pc() {
    let ranch = Record {
        kind: 0x3F,
        code: zones::PC,
        ..record(0.0, 0.0, None)
    };
    assert_eq!(
        field::thing(Some(&ranch), &IndexMap::new(), &IndexMap::new()),
        field::PC
    );
    let bedroom = Bedroom::new();
    let pc = Record {
        kind: 0x08,
        code: zones::PC,
        ..record(49.5 * C, 57.5 * C, None)
    };
    let base = rom();
    let area = base.areas[&AREA].clone();
    let mut things = area.things[0].clone();
    things.push(pc);
    let ground = SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                things: vec![things],
                ..area
            },
        )]),
        ..base
    };
    let actor = 0x3037B068;
    bedroom.memory.u32(actor, &[bedroom.vtables[field::THING]]);
    bedroom.memory.u32(actor + field::ARMED, &[1]);
    floats(
        &bedroom.memory,
        actor + field::ACTOR_X,
        &[49.5 * C, 1.0, 57.5 * C],
    );
    let found = with_heap(&bedroom, &[(actor, field::THING)]);
    let at = bedroom.listed(Some(ground), Some(&found)).unwrap();
    let kinds: Vec<String> = at
        .of("signs")
        .iter()
        .filter(|item| item.cell == (49, 57))
        .map(|item| item.kind.clone())
        .collect();
    assert_eq!(kinds, [field::PC]);
}

/// Hau'oli City's photo spot, where R opens the Poké Finder: the game builds an actor for it
/// and plays a sound as the player walks onto it (sun_pokefinder_tutorial).
#[test]
fn test_a_photo_spot_s_actor_is_a_photo_spot_walked_onto() {
    let bedroom = Bedroom::new();
    let base = rom();
    let area = base.areas[&AREA].clone();
    let ground = SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                spots: vec![vec![Record {
                    zone: Some(BEDROOM),
                    ..record(49.5 * C, 62.5 * C, None)
                }]],
                ..area
            },
        )]),
        ..base
    };
    let actor = 0x3037B068;
    bedroom.memory.u32(actor, &[bedroom.vtables[field::SPOT]]);
    floats(
        &bedroom.memory,
        actor + field::ACTOR_X,
        &[49.5 * C, 1.0, 62.5 * C],
    );
    let found = with_heap(&bedroom, &[(actor, field::SPOT)]);
    let r#where = bedroom.listed(Some(ground), Some(&found)).unwrap();
    let spots: Vec<Interactable> = r#where
        .of("signs")
        .into_iter()
        .filter(|item| item.kind == field::PHOTO_SPOT)
        .collect();
    let [spot] = &spots[..] else {
        panic!("{spots:?}")
    };
    assert_eq!(spot.cell, (49, 62));
    assert_eq!(
        Ground::of(&r#where, Of::default())
            .unwrap()
            .goals(spot)
            .unwrap(),
        IndexMap::from([((49, 62), None)])
    );
}

/// Brooklet Hill's fishing spots, piles of rocks in the water where a rod is cast, were
/// listed nowhere, and a player fished from Lapras not knowing where one was (sun_fishing). Its
/// actor stands at its record's place; one of the last area's, with no record here, is not.
#[test]
fn test_a_fishing_spot_s_actor_is_listed_as_one() {
    let bedroom = Bedroom::new();
    let base = rom();
    let area = base.areas[&AREA].clone();
    let ground = SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                fishing: vec![vec![Record {
                    zone: Some(BEDROOM),
                    ..record(49.5 * C, 62.5 * C, None)
                }]],
                ..area
            },
        )]),
        ..base
    };
    let (actor, stale) = (0x3037B068, 0x3037B200);
    for (at, x) in [(actor, 49.5), (stale, 45.5)] {
        bedroom.memory.u32(at, &[bedroom.vtables[field::FISHING]]);
        floats(
            &bedroom.memory,
            at + field::ACTOR_X,
            &[x * C, 1.0, 62.5 * C],
        );
    }
    let found = with_heap(
        &bedroom,
        &[(actor, field::FISHING), (stale, field::FISHING)],
    );
    let r#where = bedroom.listed(Some(ground), Some(&found)).unwrap();
    let cells: Vec<(i64, i64)> = r#where
        .of("signs")
        .iter()
        .filter(|item| item.kind == field::FISHING_SPOT)
        .map(|item| item.cell)
        .collect();
    assert_eq!(cells, [(49, 62)]);
}

/// Lana's trial's sprays of water were in no list, and a player found one by its sound over
/// the pond's, the music's and Lapras's (sun_brooklet_hill_3). A spray is a static model's actor,
/// and other models of the trial's stand at its place (spike 342): one is listed where its own
/// record is a spray's and its model is shown; a spray hidden, the fish gone, is not, though
/// another model stands shown where it was.
#[test]
fn test_a_spray_is_listed_while_its_own_model_is_shown() {
    let bedroom = Bedroom::new();
    let (ground, found) = shown_models(
        &bedroom,
        &[
            (49.5, 701, 0x87, 1),
            (45.5, 702, 0x87, 0),
            (45.5, 703, 0x88, 1),
        ],
    );
    let r#where = bedroom.listed(Some(ground), Some(&found)).unwrap();
    let cells: Vec<(i64, i64)> = r#where
        .of("signs")
        .iter()
        .filter(|item| item.kind == field::SPRAY)
        .map(|item| item.cell)
        .collect();
    assert_eq!(cells, [(49, 62)]);
}

/// The game shows no Zygarde Cell before the Zygarde Cube, and none once it is picked up: its
/// model's actor is built with the area, out of the scene till then and again after (spike
/// 342's statics over sun_pokefinder_tutorial and sun_zygarde_cube). One shown is listed under
/// items by its model's name, and one hidden is not.
#[test]
fn test_a_zygarde_cell_is_an_item_while_the_game_shows_its_model() {
    let bedroom = Bedroom::new();
    let (ground, found) = shown_models(&bedroom, &[(49.5, 601, 0x23, 1), (45.5, 602, 0x23, 0)]);
    let models = IndexMap::from([(0x23, "Zygarde Cell".to_string())]);
    let r#where = bedroom
        .listed_naming(Some(ground), Some(&found), "off", models)
        .unwrap();
    let items: Vec<(String, (i64, i64))> = r#where
        .of("items")
        .iter()
        .map(|item| (item.kind.clone(), item.cell))
        .collect();
    assert_eq!(items, [("Zygarde Cell".to_string(), (49, 62))]);
}

/// Ultra Sun's Totem Stickers: the five that are fished up hang over water, four with no
/// ground beside them, and P to one said "no path". The thing that runs its case, under the
/// model's number, has the ground it is faced from and how high that is, the model up a wall;
/// and it is not listed beside its model as an object.
#[test]
fn test_a_sticker_fished_up_is_taken_from_where_its_thing_reaches() {
    let bedroom = Bedroom::laid_out(ULTRA_LAYOUT);
    let (ground, found) = shown_models(&bedroom, &[(49.5, 606, 0x27, 1)]);
    let thing = Record {
        zone: Some(BEDROOM),
        code: 5706,
        number: 606,
        height: Some(0.0),
        ..record(
            49.5 * C,
            64.5 * C,
            Some(Shape {
                west: 49.2 * C,
                north: 64.2 * C,
                east: 50.8 * C,
                south: 64.8 * C,
            }),
        )
    };
    bedroom.memory.u32(AGAIN, &[bedroom.vtables[field::THING]]);
    floats(
        &bedroom.memory,
        AGAIN + field::ACTOR_X,
        &[thing.x, 0.0, thing.z],
    );
    let area = Area {
        things: vec![vec![thing]],
        ..ground.areas[&AREA].clone()
    };
    let ground = SunZones {
        areas: IndexMap::from([(AREA, area)]),
        ..ground
    };
    let mut heap = found.heap.clone();
    heap.insert(AGAIN, field::THING.to_string());
    let found = found_of(&found.pages, heap);
    let models = IndexMap::from([(0x27, "Totem Sticker".to_string())]);
    let r#where = bedroom
        .listed_naming(Some(ground), Some(&found), "off", models)
        .unwrap();
    let items: Vec<_> = r#where
        .of("items")
        .iter()
        .map(|item| {
            (
                item.kind.clone(),
                item.cell,
                item.height,
                item.talked_from.clone(),
            )
        })
        .collect();
    assert_eq!(
        items,
        [(
            "Totem Sticker".to_string(),
            (49, 62),
            Some(0.0),
            vec![((49, 64), Some("north")), ((50, 64), Some("north"))],
        )]
    );
    assert!(r#where.of("signs").iter().all(|item| item.cell != (49, 64)));
}

/// The Trainers' School's corners in the Ultra games, a sparkle on each, each on a thing that
/// runs no case, which is not listed: the bulletin board's mystery has the player walk onto them
/// in turn (us_trainer_school_mystery). One hidden is not listed, and one on a thing that runs a
/// case is that thing, listed already.
#[test]
fn test_a_sparkle_on_a_thing_that_runs_nothing_is_listed_while_shown() {
    let bedroom = Bedroom::laid_out(ULTRA_LAYOUT);
    let (ground, found) = shown_models(
        &bedroom,
        &[
            (49.5, 603, 0x20, 1),
            (45.5, 604, 0x20, 0),
            (41.5, 605, 0x20, 1),
        ],
    );
    let things = [(49.5, 603, 0), (45.5, 604, 0), (41.5, 605, 50226)]
        .map(|(x, number, code)| Record {
            zone: Some(BEDROOM),
            code,
            number,
            ..record(x * C, 62.5 * C, None)
        })
        .to_vec();
    let area = Area {
        things: vec![things],
        ..ground.areas[&AREA].clone()
    };
    let ground = SunZones {
        areas: IndexMap::from([(AREA, area)]),
        ..ground
    };
    let models = IndexMap::from([(0x20, "sparkle".to_string())]);
    let r#where = bedroom
        .listed_naming(Some(ground), Some(&found), "off", models)
        .unwrap();
    let sparkles: Vec<_> = r#where
        .of("signs")
        .iter()
        .filter(|item| item.kind == "sparkle")
        .map(|item| item.cell)
        .collect();
    assert_eq!(sparkles, [(49, 62)]);
}

/// Hau'oli City's Shopping District: six things an errand has the player pick up, each drawn as
/// a sparkle under its number, were listed as objects before the errand and once picked up. The
/// actor stays, its byte 0 while the thing's flag hides it (spike 370); with nothing else in the
/// zone, the ROM's records are listed, and the flag is read for them.
#[test]
fn test_a_thing_the_story_hides_is_unlisted_and_a_sparkle_s_is_called_one() {
    let bedroom = Bedroom::new();
    let trash = Record {
        zone: Some(BEDROOM),
        code: 50226,
        number: 601,
        when: Some((0x589, 0)),
        drawn: Some(0x20),
        ..record(50.5 * C, 57.5 * C, None)
    };
    let signs = |flag: i64| -> Vec<(String, (i64, i64))> {
        let base = rom();
        let area = Area {
            things: vec![vec![trash.clone()]],
            ..base.areas[&AREA].clone()
        };
        let ground = SunZones {
            areas: IndexMap::from([(AREA, area)]),
            ..base
        };
        bedroom.memory.u32(THING + field::ARMED, &[1 - flag]);
        let r#where = bedroom
            .listed_with(
                Some(ground),
                None,
                "off",
                IndexMap::from([(0x20, "sparkle".to_string())]),
                Some(Rc::new(move |number| Ok((number == 0x589).then_some(flag)))),
            )
            .unwrap();
        let signs = r#where.of("signs");
        signs
            .iter()
            .map(|item| (item.kind.clone(), item.cell))
            .collect()
    };
    assert_eq!(signs(0), [("sparkle".to_string(), (50, 57))]);
    assert_eq!(signs(1), []);
}

/// The bedroom's area with a static model at each of `models`' places, cell x and z 62.5,
/// under its number and model, its actor's model in the scene or not, and the sweep finding them
/// all.
fn shown_models(bedroom: &Bedroom, models: &[(f64, i64, i64, u8)]) -> (SunZones, Found) {
    let base = rom();
    let records: Vec<Record> = models
        .iter()
        .map(|&(x, number, code, _shown)| Record {
            zone: Some(BEDROOM),
            code,
            number,
            ..record(x * C, 62.5 * C, None)
        })
        .collect();
    let area = base.areas[&AREA].clone();
    let ground = SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                models: vec![records],
                ..area
            },
        )]),
        ..base
    };
    let mut heap = bedroom.found.heap.clone();
    for (index, &(x, number, code, shown)) in models.iter().enumerate() {
        let index = index as i64;
        let (actor, record) = (0x3037B068 + index * 0x60, 0x3037C000 + index * 0x40);
        bedroom.memory.u32(actor, &[bedroom.vtables[field::STATIC]]);
        floats(
            &bedroom.memory,
            actor + field::ACTOR_X,
            &[x * C, 1.0, 62.5 * C],
        );
        bedroom.memory.write(actor + field::STATIC_SHOWN, &[shown]);
        bedroom.memory.u32(actor + field::STATIC_RECORD, &[record]);
        floats(&bedroom.memory, record + 4, &[x * C, 1.0, 62.5 * C]);
        bedroom.memory.u32(record + zones::NUMBER, &[number]);
        bedroom.memory.u32(record + zones::MODEL_MODEL, &[code]);
        heap.insert(actor, field::STATIC.to_string());
    }
    (ground, found_of(&bedroom.found.pages, heap))
}

/// Facing a thing of case 0 runs nothing, as Iki Town's fifteen that P led to with nothing
/// said, and the game shows no Zygarde Cell before the Zygarde Cube; in Heahea City a thing of
/// case 0 stands on the cell of one with words, and comes first (a census of Sun's things,
/// 2026-11-28).
#[test]
fn test_a_thing_that_runs_nothing_or_a_zygarde_cell_is_unlisted_and_hides_none_that_does() {
    let bedroom = Bedroom::new();
    let nothing = Record {
        when: Some((0x260, 0)),
        ..record(50.2 * C, 57.2 * C, None)
    };
    let cell = Record {
        when: Some((0x40C8, 1)),
        kind: 3,
        code: 5705,
        ..record(49.5 * C, 57.5 * C, None)
    };
    let base = rom();
    let area = base.areas[&AREA].clone();
    let mut things = vec![nothing, cell];
    things.extend(area.things[0].clone());
    let ground = SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                things: vec![things],
                ..area
            },
        )]),
        ..base
    };
    for (actor, (x, z)) in [
        (THING, (50.2, 57.2)),
        (AGAIN, (50.5, 57.5)),
        (0x3037B068, (49.5, 57.5)),
    ] {
        bedroom.memory.u32(actor, &[bedroom.vtables[field::THING]]);
        bedroom.memory.u32(actor + field::ARMED, &[1]);
        floats(
            &bedroom.memory,
            actor + field::ACTOR_X,
            &[x * C, 1.0, z * C],
        );
    }
    let found = with_heap(
        &bedroom,
        &[(AGAIN, field::THING), (0x3037B068, field::THING)],
    );
    let where_ = bedroom.listed(Some(ground), Some(&found)).unwrap();
    let listed: Vec<(String, (i64, i64), i64)> = where_
        .of("signs")
        .iter()
        .map(|item| (item.kind.clone(), item.cell, item.code))
        .collect();
    assert_eq!(listed, [("object".to_string(), (50, 57), 0)]);
}

/// ADR-0024: in Sun a door is pressed A at, from the place before it. Route 1's Pokémon
/// Center in Ultra Sun: P said "here" over the fifteen cells of the door's box while the player
/// pushed up at its wall for half a minute, and A opened it only faced
/// (us_pokemon_center_pathfinding_glitch, spike 337). The door is its own cell, and a way to it
/// ends in the cell of the place its record gives before it.
#[test]
fn test_a_door_is_listed_where_it_stands_and_reached_at_the_place_before_it() {
    let record = Record {
        x: 25760.57,
        z: 19297.38,
        shape: Some(Shape {
            west: 25710.57,
            north: 19197.38,
            east: 25810.57,
            south: 19397.38,
        }),
        zone: Some(0),
        leads_to: Some(0x4D),
        kind: zones::WARP_DOOR,
        front: Some((25792.79, 19359.45)),
        ..Record::default()
    };
    // Python's `_made`, its `hidden`, `height` and `furniture` defaulted.
    let made = |record: &Record| {
        field::made(
            field::WARP,
            record.x,
            record.z,
            Some(record),
            0,
            false,
            None,
            &IndexMap::new(),
            &IndexMap::new(),
        )
        .unwrap()
    };
    let door = made(&record).expect("a door");
    assert_eq!(
        (
            door.kind.as_str(),
            door.cell,
            door.size,
            door.pressed_from.clone()
        ),
        ("door", (515, 385), (1, 1), vec![(515, 387)])
    );
    let ground = Ground::of(
        &Field {
            interactables: vec![door.clone()],
            ..Field::new(0, (515, 387))
        },
        Of::default(),
    )
    .unwrap();
    assert_eq!(
        ground.goals(&door).unwrap(),
        IndexMap::from([((515, 387), None)])
    );
    // Someone standing there is the search's to go round, and a cell the cells close with open
    // ground beside it is walked to (sun_mahalo_trail's door on a platform); ground the player
    // cannot walk to is no goal, as it is none for anything else (us_getting_starter, 84.5 s).
    let standing = Ground {
        standing: [(515, 387)].into_iter().collect(),
        ..ground.clone()
    };
    assert_eq!(
        standing.goals(&door).unwrap(),
        IndexMap::from([((515, 387), None)])
    );
    let shut = Ground {
        shut: HashSet::from([(515, 387)]),
        ..ground.clone()
    };
    assert_eq!(
        shut.goals(&door).unwrap(),
        IndexMap::from([((515, 387), None)])
    );
    let round_it: HashSet<(i64, i64)> = [-1, 0, 1]
        .into_iter()
        .flat_map(|dx| [-1, 0, 1].map(|dz| (515 + dx, 387 + dz)))
        .collect();
    let shut = Ground {
        shut: round_it,
        ..ground.clone()
    };
    assert!(shut.goals(&door).unwrap().is_empty());
    // A warp with no such place is its box still: the mat out, walked onto.
    let out = made(&Record {
        kind: zones::WARP_OUT,
        front: None,
        ..record.clone()
    })
    .expect("a mat out");
    assert_eq!((out.size, out.pressed_from), ((3, 5), Vec::new()));
}

/// Melemele Meadow's hole into Seaward Cave: P said "warp, here" over its box, where walking
/// in does nothing. Faced, the game draws its A over it, and A takes the player through from
/// the place its record gives before it, as at a door (spike 337). So it is a gap, at its own
/// cell, and the way to it ends before it with "then interact": no key is named, a player's
/// keys being theirs to set. A warp walked across ends its way with nothing.
#[test]
fn test_the_way_to_a_hole_crawled_through_ends_before_it_and_says_to_interact() {
    let bedroom = rom();
    let hole = Record {
        zone: Some(BEDROOM),
        leads_to: Some(OUTSIDE),
        kind: zones::WARP_HOLE,
        front: Some((52.5 * C, 60.5 * C)),
        ..record(
            53.5 * C,
            60.5 * C,
            Some(Shape {
                west: 52.5 * C,
                north: 59.5 * C,
                east: 54.5 * C,
                south: 61.5 * C,
            }),
        )
    };
    let with_warp = |warp: Record| {
        let mut areas = bedroom.areas.clone();
        areas[&AREA] = Area {
            warps: vec![vec![warp]],
            ..bedroom.areas[&AREA].clone()
        };
        SunZones {
            areas,
            ..bedroom.clone()
        }
    };
    let through = with_warp(hole.clone());
    assert_eq!(
        Bedroom::new().keys(
            &["k", "p"],
            Some(TestWalls::walls()),
            None,
            Some(through),
            None
        ),
        [
            "Route 1",
            "gap to Iki Town, 1 of 3, 3 east",
            "2 east, then interact"
        ]
    );
    // Standing before it already, the same last words: a step from a door P said its bearing
    // alone, and "then interact" a few cells off. Within reach of it, the way to face it.
    let beside = Record {
        x: 51.5 * C,
        front: Some((50.5 * C, 60.5 * C)),
        ..hole.clone()
    };
    let stood = with_warp(beside);
    assert_eq!(
        Bedroom::new()
            .keys(
                &["k", "p"],
                Some(TestWalls::walls()),
                None,
                Some(stood),
                None
            )
            .last()
            .unwrap(),
        "gap, east, then interact"
    );
    let across = Record {
        kind: zones::WARP_OPENING,
        front: None,
        ..hole
    };
    let walked = with_warp(across);
    assert_eq!(
        Bedroom::new()
            .keys(
                &["k", "p"],
                Some(TestWalls::walls()),
                None,
                Some(walked),
                None
            )
            .last()
            .unwrap(),
        "1 east"
    );
}

/// Iki Town's sign, the direction signs and the Island Challenge Markers were said "object" in
/// play (2026-11-28): their kinds show lines of the signs' file, as the others' do, and a
/// password board's finds one only by chance.
#[test]
fn test_a_town_s_sign_a_direction_sign_and_a_challenge_marker_are_signs() {
    let none = IndexMap::new();
    let things: Vec<String> = [0x10, 0x11, 0x14]
        .into_iter()
        .map(|kind| {
            field::thing(
                Some(&Record {
                    kind,
                    code: 12,
                    ..record(0.0, 0.0, None)
                }),
                &none,
                &none,
            )
        })
        .collect();
    assert_eq!(things, ["sign"; 3]);
    assert_eq!(
        field::thing(
            Some(&Record {
                kind: 0x27,
                code: 2,
                ..record(0.0, 0.0, None)
            }),
            &none,
            &none,
        ),
        "object"
    );
}

/// Konikoni City's beds and the others are things of kinds 0x16 to 0x18 running their zones'
/// own cases, said "object" before 2026-12-07; a chair is not one.
#[test]
fn test_a_thing_of_a_bed_s_kind_is_a_bed() {
    let none = IndexMap::new();
    let things: Vec<String> = [0x16, 0x17, 0x18]
        .into_iter()
        .map(|kind| {
            field::thing(
                Some(&Record {
                    kind,
                    code: 2,
                    ..record(0.0, 0.0, None)
                }),
                &none,
                &none,
            )
        })
        .collect();
    assert_eq!(things, [field::BED; 3]);
    assert_eq!(
        field::thing(
            Some(&Record {
                kind: 0x1A,
                code: 3,
                ..record(0.0, 0.0, None)
            }),
            &none,
            &none,
        ),
        "object"
    );
}

/// Sun's eight vending machines are things of kind 0x1d, each running a case of its own,
/// four of them found in play as "object" (2026-12-11).
#[test]
fn test_a_thing_of_the_vending_machines_kind_is_a_vending_machine() {
    let machine = Record {
        kind: 0x1D,
        code: 50260,
        ..record(0.0, 0.0, None)
    };
    assert_eq!(
        field::thing(Some(&machine), &IndexMap::new(), &IndexMap::new()),
        field::VENDING_MACHINE
    );
}

/// Every house's TV runs shared case 5042, and the shipped table calls it "TV"; a thing
/// running its zone's own script is an object, and a sign is a sign whatever it runs.
#[test]
fn test_a_thing_running_a_shared_script_is_what_the_shipped_table_calls_it() {
    let furniture = IndexMap::from([(5042, "TV".to_string())]);
    let thing = |kind: i64, code: i64| {
        field::thing(
            Some(&Record {
                kind,
                code,
                ..record(0.0, 0.0, None)
            }),
            &furniture,
            &IndexMap::new(),
        )
    };
    assert_eq!(thing(0x07, 5042), "TV");
    assert_eq!(thing(0x07, 3), "object");
    assert_eq!(thing(0x10, 5042), "sign");
}

/// The bedroom's area with a wall two cells west of the player, from z 58 to 62.
struct TestWalls {
    walls: Arc<AreaWalls>,
    /// The variants the walls were last asked for with.
    variants: RefCell<Option<IndexMap<Block, i64>>>,
}

impl TestWalls {
    fn new(walls: AreaWalls) -> TestWalls {
        TestWalls {
            walls: Arc::new(walls),
            variants: RefCell::new(None),
        }
    }

    /// `_Walls()`.
    fn bedroom() -> TestWalls {
        let side = 84;
        let mut cells = vec![1u8; side * side];
        for z in 58..63 {
            cells[z * side + 48] = 0;
        }
        TestWalls::new(AreaWalls::new(
            side as i64,
            IndexMap::from([((0, 0), cells)]),
            None,
            Vec::new(),
        ))
    }

    fn walls() -> Rc<dyn Walls> {
        Rc::new(TestWalls::bedroom())
    }
}

impl Walls for TestWalls {
    fn prefetch(&self, area: i64) {
        let _ = self.area(area, None);
    }

    fn area(
        &self,
        area: i64,
        variants: Option<&IndexMap<Block, i64>>,
    ) -> Result<Option<Arc<AreaWalls>>> {
        *self.variants.borrow_mut() = variants.cloned();
        Ok((area == AREA).then(|| self.walls.clone()))
    }
}

/// Sun's walls are the ROM's meshes, made into cells (spike 114): P walks round the wall
/// between the player and Meowth rather than saying there is no route, round its south end along
/// the pad's diagonals (`sm.field.lattice`).
#[test]
fn test_p_finds_the_way_round_the_walls_out_of_the_rom() {
    let spoken = Bedroom::new().keys(&["l", "l", "p"], Some(TestWalls::walls()), None, None, None);
    assert_eq!(spoken[2], "person, 3 of 3, 4 west");
    assert_eq!(spoken[3..], ["1 south, 3 southwest, 3 northwest"]);
}

/// Against Route 3's southern wall the player stood in a pocket of three cells, shut from
/// the route by cells a wall closes and a body walks through, and P had "no path" to every
/// path, sign and item on it (the save route3_pathfinding_glitch). On Route 8 the pocket was
/// a strip of 31 cells, joined to the road by a diagonal alone, and P had no way to anything
/// from it (sun_route8_pathfinding_glitch). Here the player's pocket is a corridor of 20 cells
/// running south, the cell past its end closed with floor under it: too far from the door and
/// the pillow for a walk out from them to reach. What Sun's own walk reaches from where the
/// player stands is theirs too, however big their pocket.
#[test]
fn test_p_finds_the_way_out_of_a_pocket_the_cells_close_off() {
    let mut closed = vec![(50, 59), (50, 80)];
    closed.extend(
        [49, 51]
            .into_iter()
            .flat_map(|x| (59..81).map(move |z| (x, z))),
    );
    let spoken = Bedroom::new().keys(
        &["k", "p", "l", "p"],
        Some(Rc::new(pocketed(&closed, (50, 80)))),
        None,
        None,
        None,
    );
    assert_eq!(
        spoken[1..],
        [
            "door to Iki Town, 1 of 3, 2 east",
            "21 south, 2 east, 20 north",
            "object, 2 of 3, 3 north",
            "21 south, 2 west, 22 north, 3 northeast"
        ]
    );
}

/// The bedroom's floor with the cells `closed`, one of them, `floored`, with floor under it.
fn pocketed(closed: &[(usize, usize)], floored: (i64, i64)) -> TestWalls {
    let side = 84;
    let mut cells = vec![1u8; side * side];
    for &(x, z) in closed {
        cells[z * side + x] = 0;
    }
    TestWalls::new(AreaWalls::new(
        side as i64,
        IndexMap::from([((0, 0), cells)]),
        Some(Floors {
            walled: IndexMap::from([(floored, vec![(0, 0)])]),
            ..Floors::default()
        }),
        Vec::new(),
    ))
}

/// An item ball in Wela Volcano Park lies in a channel the cells cut into pockets of a few
/// cells each, and P ended its way on the cliff's top 3 cells off, saying the player had
/// arrived (the save volcano_park_pathfinding). Here the pillow's cell is a pocket of its own,
/// the cell south of it closed with floor under it: what Sun's own walk reaches from a thing
/// in no pocket of the player's is theirs too, and the way goes to the pillow, not 2 cells
/// short of it across the closed cell.
#[test]
fn test_p_finds_the_way_into_a_pocket_the_cells_close_off_round_a_thing() {
    let closed = [
        (49, 56),
        (50, 56),
        (51, 56),
        (49, 57),
        (51, 57),
        (49, 58),
        (50, 58),
        (51, 58),
    ];
    let spoken = Bedroom::new().keys(
        &["l", "p"],
        Some(Rc::new(pocketed(&closed, (50, 58)))),
        None,
        None,
        None,
    );
    assert_eq!(spoken[1..], ["object, 2 of 3, 3 north", "3 north"]);
}

/// An item ball on Route 14 lies at the top of a slope of 278 cells, joined to the ground at its
/// far end alone, by a bend the cells close, and P said "no path" to it from everywhere but beside
/// the bend (us_route14_item_ball_pathfinding_glitch). Here the pillow is at the south end of a
/// room of 121 cells whose way in, at the north end, is closed with floor under it.
#[test]
fn test_p_finds_the_way_out_of_a_large_pocket_the_cells_close_off_round_a_thing() {
    let mut closed: Vec<(usize, usize)> = Vec::new();
    closed.extend((44..57).flat_map(|x| [(x, 46), (x, 58)]));
    closed.extend(
        [44, 56]
            .into_iter()
            .flat_map(|x| (46..59).map(move |z| (x, z))),
    );
    let spoken = |closed: &[(usize, usize)]| {
        let rooms: Rc<dyn Walls> = Rc::new(pocketed(closed, (50, 46)));
        Bedroom::new().keys(&["l", "p"], Some(rooms), None, None, None)
    };
    let into = spoken(&closed);
    assert_eq!(into[1], "object, 2 of 3, 3 north");
    assert!(
        into[2].ends_with(" south") && !into[2].contains("no path"),
        "{into:?}"
    );
    // A thing on closed ground, as a sign is, is walked out to from the ground beside it: Route
    // 12's Trainer Tips sign (sun_mudsdale_gallop_pathfinding_glitch).
    closed.push((50, 57));
    let beside = spoken(&closed);
    assert!(beside[2].ends_with(" south"), "{beside:?}");
}

/// Beside Hau'oli City's way out to Route 2 the player stands in the next area's blocks,
/// which the city's walls do not hold. With no floor known under them there was no search of
/// Sun's, and the cells' took 14 s wherever nothing reached the thing: 29 s to say the way to
/// the shuttered Shopping Mall (spike 336). Their own height is the floor there.
#[test]
fn test_p_searches_sun_s_own_way_where_no_block_of_the_area_holds_the_player() {
    let bedroom = Bedroom::new();
    let side = 84;
    let rooms = TestWalls::new(AreaWalls::new(
        side,
        IndexMap::from([((1, 0), vec![1u8; (side * side) as usize])]),
        None,
        Vec::new(),
    ));
    let walls = rooms.walls.clone();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        Some(Rc::new(rooms)),
        None,
        bedroom.layout,
    );
    reader.track(&bedroom.found);
    let r#where = reader.poll().unwrap();
    let r#where = r#where.expect("the player placed");
    assert!(walls.open(r#where.cell).is_none());
    let ground = reader
        .ground(&reader.interactables(&r#where).unwrap())
        .unwrap();
    assert!(ground.search.is_some());
}

/// A story's barrier holds while someone stands in it, as one across Iki Town's way does,
/// and is walked through once the story has moved them (spike 317).
#[test]
fn test_a_barrier_is_closed_while_a_person_stands_beside_it_and_open_once_they_are_gone() {
    let bedroom = Bedroom::new();
    let side = 84;
    let beside: HashSet<(i64, i64)> = HashSet::from([(47, 60), (47, 61)]);
    let apart: HashSet<(i64, i64)> = HashSet::from([(52, 70), (53, 70)]);
    let rooms: Rc<dyn Walls> = Rc::new(TestWalls::new(AreaWalls::new(
        side,
        IndexMap::from([((0, 0), vec![1u8; (side * side) as usize])]),
        None,
        vec![beside.clone(), apart.clone()],
    )));
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        Some(rooms),
        None,
        bedroom.layout,
    );
    reader.track(&bedroom.found);
    let at = reader.poll().unwrap().expect("the player placed");
    let standing = reader
        .ground(&reader.interactables(&at).unwrap())
        .unwrap()
        .standing;
    assert!(
        beside.iter().all(|cell| standing.contains(cell)),
        "Meowth stands at (46, 60), beside it"
    );
    assert!(!apart.iter().any(|cell| standing.contains(cell)));
}

/// A fence's pair holds a place each side of it; an end of Verdant Cavern's tunnel holds
/// the one place past it, and the floor it is pressed from is its own cell's.
#[test]
fn test_a_tunnel_s_end_joins_where_it_stands_to_the_one_place_it_puts_the_player() {
    let fence = Interactable {
        crosses: vec![((17, 14), 0.0), ((24, 14), 0.0)],
        ..Interactable::new("signs", "object", (21, 14))
    };
    let end = Interactable {
        crosses: vec![((62, 22), 440.0)],
        ..Interactable::new("signs", "object", (60, 29))
    };
    let sign = Interactable::new("signs", "sign", (5, 5));
    assert_eq!(
        field::past(&[fence, end, sign], 0),
        vec![vec![(17, 14), (24, 14)], vec![(60, 29), (62, 22)]]
    );
}

/// Po Town's gap at (21, 163) is two warps a cell apart, each putting the player before the
/// other, and both were listed: one thing over both cells, pressed at from before either, and
/// its floors joined at those places, not at the hedge between. Vast Poni Canyon's ends lie
/// (81, 59) and (91, 53), a ramp between them, and the ramp is not the gap's: taken for it, P
/// walked round it (sun_vast_poni_canyon_ledge).
#[test]
fn test_a_gap_s_two_ends_are_listed_as_one_joined_at_the_places_before_them() {
    let south = Interactable {
        source: 2,
        pressed_from: vec![(21, 165)],
        crosses: vec![((21, 162), 0.0)],
        ..Interactable::new("exits", "gap", (21, 164))
    };
    let north = Interactable {
        source: 1,
        pressed_from: vec![(21, 162)],
        crosses: vec![((21, 165), 0.0)],
        ..Interactable::new("exits", "gap", (21, 163))
    };
    let door = Interactable {
        source: 3,
        pressed_from: vec![(61, 151)],
        ..Interactable::new("exits", "door", (62, 151))
    };
    let joined = field::ends(&[south, door.clone(), north]);
    let [gap, kept] = &joined[..] else {
        panic!("two things, not {}", joined.len());
    };
    assert_eq!((gap.cells(), gap.source), (vec![(21, 163), (21, 164)], 1));
    assert_eq!(gap.pressed_from, [(21, 162), (21, 165)]);
    assert_eq!(*kept, door);
    assert_eq!(
        field::past(&joined[..1], 0),
        [[(21, 162), (21, 165), (21, 165), (21, 162)]]
    );
    let low = Interactable {
        source: 1,
        pressed_from: vec![(79, 60)],
        crosses: vec![((92, 53), 555.0)],
        ..Interactable::new("exits", "gap", (81, 59))
    };
    let high = Interactable {
        source: 2,
        pressed_from: vec![(92, 53)],
        crosses: vec![((79, 60), 540.0)],
        ..Interactable::new("exits", "gap", (91, 53))
    };
    let joined = field::ends(&[low, high]);
    let [far] = &joined[..] else {
        panic!("one thing, not {}", joined.len());
    };
    assert_eq!(far.cells(), [(81, 59), (91, 53)]);
    assert_eq!(far.bearing((73, 53), None).unwrap(), "8 east 6 south");
}

/// Lusamine's room ends north in a panel on the floor, a story step on it moving the player
/// into her collection, and nothing listed it (sun_aether_paradise_story). A panel's model with
/// a step on it is a teleporter under exits, over the step's box, while the step's work holds
/// the value it is armed at, and wherever the works are not read; a way to anything else goes
/// round it.
#[test]
fn test_a_teleporter_s_panel_is_an_exit_while_its_step_is_armed_and_walked_round() {
    let panel = Record {
        code: 0xE7,
        ..record(56.5 * C, 59.5 * C, None)
    };
    let step = Record {
        armed: Some((0x4185, 2)),
        ..record(
            56.5 * C,
            59.6 * C,
            Some(Shape {
                west: 56.1 * C,
                north: 58.6 * C,
                east: 56.9 * C,
                south: 60.4 * C,
            }),
        )
    };
    let base = rom();
    let area = base.areas[&AREA].clone();
    let panelled = Arc::new(SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                models: vec![vec![panel]],
                steps: vec![vec![step]],
                ..area
            },
        )]),
        ..base
    });

    let exits = |held: Option<i64>| -> Vec<(String, (i64, i64), (i64, i64))> {
        let bedroom = Bedroom::new();
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            Some(panelled.clone()),
            Some(TestWalls::walls()),
            None,
            bedroom.layout,
            "off",
            IndexMap::new(),
            IndexMap::new(),
            None,
            None,
            None,
            None,
            Some(Rc::new(move |work| {
                Ok(if work == 0x4185 { held } else { None })
            })),
            Rc::new(py::time::monotonic),
        );
        reader.track(&bedroom.found);
        let r#where = reader.poll().unwrap().expect("the player placed");
        let listed = reader.interactables(&r#where).unwrap();
        if held.is_none() {
            let ground = reader.ground(&listed).unwrap();
            let exits = listed.of("exits");
            let teleporter = exits
                .iter()
                .find(|item| item.kind == "teleporter")
                .expect("a teleporter");
            assert!(
                teleporter
                    .cells()
                    .iter()
                    .all(|cell| ground.stepped.contains(cell))
            );
        }
        let mut exits: Vec<(String, (i64, i64), (i64, i64))> = listed
            .of("exits")
            .iter()
            .map(|item| (item.kind.clone(), item.cell, item.size))
            .collect();
        exits.sort();
        exits
    };

    let door = ("door".to_string(), (52, 60), (3, 1));
    let panel = ("teleporter".to_string(), (56, 58), (1, 3));
    assert_eq!(exits(Some(2)), [door.clone(), panel.clone()]);
    assert_eq!(exits(None), [door.clone(), panel]);
    assert_eq!(exits(Some(3)), [door]);
}

/// The castle's list of panels by number, each on or off.
fn switch(bedroom: &Bedroom, panels: &[(i64, bool)]) {
    let (lists, entries) = (0x30374000, 0x30374100);
    bedroom.memory.u32(FIELDMAP + castle::LIST, &[lists]);
    bedroom
        .memory
        .u32(lists + castle::ENTRIES, &[entries, panels.len() as i64]);
    for (at, &(number, on)) in (0..).zip(panels) {
        let entry = entries + at * castle::ENTRY;
        bedroom.memory.write(entry + castle::USED, &[1]);
        bedroom.memory.write(entry + castle::ON, &[u8::from(on)]);
        bedroom.memory.u32(entry + castle::NUMBER, &[number]);
    }
}

/// `words.use(words.Words(game=data_path() / "sm"))`.
fn use_sm_words() {
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&data_path().unwrap().join("sm")),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
}

/// The bedroom's reader over `emu`, with the castle's list read of the field.
fn castle_reader(
    bedroom: &Bedroom,
    emu: &FakeEmulator,
    ground: SunZones,
    walls: Option<Rc<dyn Walls>>,
    models: IndexMap<i64, String>,
    works: Option<field::Works>,
) -> SunFieldReader {
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(emu)));
    SunFieldReader::with_furniture(
        memory.clone(),
        names(&memory),
        Some(Arc::new(ground)),
        walls,
        None,
        bedroom.layout,
        "off",
        IndexMap::new(),
        models,
        Some(Rc::new(|| Ok(FIELDMAP))),
        None,
        None,
        None,
        works,
        Rc::new(py::time::monotonic),
    )
}

/// The bedroom's zones with the castle's tables and `edit` made to its area.
fn castled(base: SunZones, castle: Castle, edit: impl FnOnce(Area) -> Area) -> SunZones {
    let area = edit(base.areas[&AREA].clone());
    SunZones {
        areas: IndexMap::from([(AREA, area)]),
        castle,
        ..base
    }
}

/// Team Rocket's Castle: a panel switched on is a teleporter, one leading within the room with
/// where it comes out, and one switched off is in no list; one out of the room is known to lead
/// back where the panel there leads to it; a coloured tile is a sign always, but walked round only
/// while on; and a spin tile, a story step, is an arrow by the way it points, with where it lets
/// the player go.
#[test]
fn test_the_castle_s_panels_and_tiles_are_listed_and_walked_round_while_switched_on() {
    let bedroom = Bedroom::laid_out(ULTRA_LAYOUT);
    let (panel, tile) = (castle::WARP_PANELS[0], castle::TILES[0].0);
    let placed = [
        (50.5, 601, panel, true),
        (60.5, 602, panel, true),
        (55.5, 603, panel, false),
        (45.5, 604, tile, false),
        (65.5, 605, panel, true),
        (70.5, 606, panel, true),
    ];
    switch(
        &bedroom,
        &placed.map(|(_x, number, _code, on)| (number, on)),
    );
    let models = placed.map(|(x, number, code, _on)| Record {
        zone: Some(BEDROOM),
        code,
        number,
        ..record(x * C, 70.5 * C, None)
    });
    let spin = Record {
        number: castle::SPIN_STEPS.start,
        zone: Some(BEDROOM),
        ..record(
            40.5 * C,
            70.5 * C,
            Some(Shape {
                west: 39.5 * C,
                north: 69.5 * C,
                east: 41.5 * C,
                south: 71.5 * C,
            }),
        )
    };
    let rooms = Castle {
        warps: IndexMap::from([
            ((BEDROOM, 601), (BEDROOM, Some(602))),
            ((BEDROOM, 602), (BEDROOM, Some(601))),
            ((BEDROOM, 603), (OUTSIDE, None)),
            ((BEDROOM, 605), (OUTSIDE, Some(601))),
            ((OUTSIDE, 601), (BEDROOM, Some(605))),
            ((BEDROOM, 606), (OUTSIDE, None)),
        ]),
        spins: IndexMap::from([(
            castle::SPIN_STEPS.start,
            Spin {
                way: "west",
                lands: (35.5 * C, 60.5 * C),
            },
        )]),
        ..Castle::default()
    };
    let ground = castled(rom(), rooms, |area| Area {
        models: vec![models.to_vec()],
        steps: vec![vec![spin]],
        ..area
    });
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let named = IndexMap::from([(tile, "red tile".to_string())]);
    let reader = castle_reader(&bedroom, &emu, ground, None, named, None);
    reader.track(&bedroom.found);
    let r#where = reader.poll().unwrap().expect("the player placed");
    let listed = reader.interactables(&r#where).unwrap();
    let pads = reader.pads(AREA, BEDROOM).unwrap();
    let exits: Vec<_> = listed
        .of("exits")
        .iter()
        .filter(|item| item.kind == TELEPORTER)
        .map(|item| (item.cell, item.arrival))
        .collect();
    assert_eq!(
        exits,
        [
            ((50, 70), Some((60, 70))),
            ((60, 70), Some((50, 70))),
            ((65, 70), None),
            ((70, 70), None)
        ]
    );
    let tiles: Vec<_> = listed
        .of("signs")
        .iter()
        .filter(|item| item.kind == "red tile")
        .map(|item| item.cell)
        .collect();
    assert_eq!(tiles, [(45, 70)]);
    let arrows: Vec<_> = listed
        .of("arrows")
        .iter()
        .map(|item| (item.kind.clone(), item.cell, item.arrival))
        .collect();
    assert_eq!(
        arrows,
        [("arrow west".to_string(), (40, 70), Some((35, 60)))]
    );
    let pads: Vec<_> = pads
        .iter()
        .map(|pad| (pad.x / C, pad.round, pad.lands, pad.pushes, pad.back))
        .collect();
    assert_eq!(
        pads,
        [
            (40.5, false, Some((35.5 * C, 60.5 * C)), true, false),
            (50.5, true, Some((60.5 * C, 70.5 * C)), false, false),
            (60.5, true, Some((50.5 * C, 70.5 * C)), false, false),
            (65.5, true, None, false, true),
            (70.5, true, None, false, false)
        ]
    );
}

/// The castle's table gives each tile the next, or a place: by the first run's way, and where
/// the last ends, a panel's too. A run that is not straight, or never ends, is no such table.
#[test]
fn test_a_spin_tile_is_followed_from_tile_to_tile_to_where_it_lets_the_player_go() {
    let row = |x: f32, z: f32, to: i64, lands: (f32, f32)| -> Vec<i64> {
        let bits = |float: f32| i64::from(float.to_bits());
        vec![bits(x), bits(z), to, bits(lands.0), bits(lands.1)]
    };
    let spin = |rows: &[Vec<i64>], at: usize| {
        let rows: Vec<&[i64]> = rows.iter().map(Vec::as_slice).collect();
        castle::spin(&rows, at, 0x171)
    };
    let rows = [
        row(900.0, 400.0, 1, (0.0, 0.0)),
        row(200.0, 400.0, 2, (0.0, 0.0)),
        row(200.0, 800.0, 602, (600.0, 800.0)),
    ];
    for (at, way) in ["west", "south", "east"].into_iter().enumerate() {
        let lands = (600.0, 800.0);
        assert_eq!(spin(&rows, at).unwrap(), Spin { way, lands });
    }
    for wrong in [
        vec![row(900.0, 400.0, -1, (200.0, 800.0))],
        vec![
            row(900.0, 400.0, 1, (0.0, 0.0)),
            row(200.0, 400.0, 0, (0.0, 0.0)),
        ],
    ] {
        assert!(spin(&wrong, 0).unwrap_err().is(Kind::RomError));
    }
}

/// The castle's memory puzzle lights its tiles in turn while its monitor's script runs, and the
/// order is said as that ends with them on: again when shown again, though it be the same one, and
/// not for tiles a field just up has on, nor for a monitor that showed nothing.
#[test]
fn test_a_memory_room_s_order_is_said_once_as_its_tiles_come_on() {
    use_sm_words();
    let bedroom = Bedroom::laid_out(ULTRA_LAYOUT);
    let codes = castle::TILES.map(|(code, _colour)| code);
    let named = codes
        .into_iter()
        .zip(["red", "blue", "green", "yellow"].map(str::to_string))
        .collect();
    let models: Vec<Record> = (0..)
        .zip(codes)
        .map(|(at, code)| Record {
            zone: Some(BEDROOM),
            code,
            number: 604 + at,
            ..record((40.5 + at as f64) * C, 70.5 * C, None)
        })
        .collect();
    let rooms = Castle {
        warps: IndexMap::from([((BEDROOM, 602), (OUTSIDE, None))]),
        orders: IndexMap::from([(
            BEDROOM,
            vec![vec![604, 605], vec![607, 604, 604, 606], vec![605, 604]],
        )]),
        ..Castle::default()
    };
    let ground = castled(rom(), rooms, |area| Area {
        models: vec![models],
        ..area
    });
    let held = Rc::new(Cell::new(0));
    let running = Rc::new(Cell::new(0));
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let works: field::Works = {
        let held = held.clone();
        Rc::new(move |work| Ok((work == castle::ORDER_WORK).then(|| held.get())))
    };
    let script: field::Script = {
        let running = running.clone();
        Rc::new(move || Ok(running.get()))
    };
    let reader = castle_reader(&bedroom, &emu, ground, None, named, Some(works))
        .with_castle(Some(script), false);
    reader.track(&bedroom.found);
    assert!(reader.poll().unwrap().is_some());
    let monitor = castle::MONITORS.start;
    let mut said: Vec<Option<String>> = Vec::new();
    for (script, on, order) in [
        (0, true, 1),
        (monitor, false, 0),
        (0, true, 1),
        (0, true, 1),
        (monitor, true, 1),
        (0, true, 1),
        (0x111, true, 1),
        (0, true, 1),
        (monitor, true, 1),
        (0, true, 7),
        (monitor, false, 0),
        (0, false, 0),
        (monitor, false, 0),
        (0, true, 0),
    ] {
        running.set(script);
        switch(&bedroom, &[604, 605, 606, 607].map(|number| (number, on)));
        held.set(order);
        update(&emu, &bedroom.memory);
        said.push(reader.lights(BEDROOM).unwrap());
    }
    let (yellow, red) = ("Lights yellow, red, red, green", "Lights red, blue");
    let mut wanted = vec![None, None, Some(yellow), None, None, Some(yellow)];
    wanted.extend([None; 7]);
    wanted.push(Some(red));
    let said: Vec<Option<&str>> = said.iter().map(Option::as_deref).collect();
    assert_eq!(said, wanted);
}

/// A Meowth statue is a person's record, turned by talking to it, and listed under signs: its
/// work says which of two ways it looks, and one whose work is not read says neither.
#[test]
fn test_a_castle_statue_says_the_way_it_looks_now_and_the_way_it_turns() {
    use_sm_words();
    let bedroom = Bedroom::laid_out(ULTRA_LAYOUT);
    bedroom
        .memory
        .u32(MEOWTH + field::MODEL_CODE, &[castle::STATUE]);
    let statue = Record {
        zone: Some(BEDROOM),
        code: castle::STATUE,
        number: 0x66,
        ..record(46.5 * C, 60.5 * C, None)
    };
    let ground = SunZones {
        castle: Castle {
            statues: IndexMap::from([((BEDROOM, 0x66), (17239, ("south", "east")))]),
            ..Castle::default()
        },
        ..rom_placing(vec![statue])
    };
    let mut seen: Vec<(Option<&'static str>, Option<(String, String)>)> = Vec::new();
    for held in [Some(0), Some(1), None] {
        let r#where = bedroom
            .listed_with(
                Some(ground.clone()),
                None,
                "off",
                IndexMap::new(),
                Some(Rc::new(move |_work| Ok(held))),
            )
            .unwrap();
        assert!(r#where.of("people").is_empty());
        seen.extend(
            r#where
                .of("signs")
                .iter()
                .filter(|item| item.code == castle::STATUE)
                .map(|item| (item.way_in, item.about.clone())),
        );
    }
    let looks = |about: &str| Some(("statue-looks".to_string(), about.to_string()));
    assert_eq!(
        seen,
        [
            (Some("south"), looks("south, turns east")),
            (Some("east"), looks("east, turns south")),
            (None, None)
        ]
    );
}

/// A passage from west to east, its way on past two sights: the first statue opens the one,
/// the second the other, but shuts the way back to the ball at the west end. The ball is first
/// while it lies there, a statue turned too soon is turned back for it, and with no order of turns
/// left the statue whose sight can be walked into is what starts the room over. The way on is not
/// walked onto by its rim while a statue looks across its middle.
#[test]
fn test_a_room_of_statues_is_solved_a_step_at_a_time() {
    let (ball, first, second, out) = (
        (100.0, 100.0),
        (300.0, 300.0),
        (800.0, 300.0),
        (1500.0, 100.0),
    );
    let across = |x: f64| Pad::new(x, 100.0, 50.0, 200.0);
    let clear = |point: (f64, f64)| {
        Ok((0.0..=2000.0).contains(&point.0) && (0.0..=200.0).contains(&point.1))
    };

    let (west, east) = ((200.0, 100.0), (900.0, 100.0));
    let room = StatueRoom::new(
        vec![(first, ("south", "east")), (second, ("south", "west"))],
        vec![17239, 17240],
        IndexMap::from([
            ((0, 0), across(600.0)),
            ((0, 1), across(3000.0)),
            ((1, 0), across(1200.0)),
            ((1, 1), across(500.0)),
        ]),
        &[out],
        &clear,
        west,
    )
    .unwrap();
    let step = |looks: &[i64], at, balls: &[(f64, f64)]| room.step(looks, at, balls, out).unwrap();
    assert_eq!(step(&[0, 0], west, &[ball]), Some(ball));
    assert_eq!(step(&[0, 0], west, &[]), Some(first));
    assert_eq!(step(&[1, 0], west, &[]), Some(second));
    assert_eq!(step(&[1, 1], east, &[]), Some(out));
    assert_eq!(step(&[1, 0], east, &[ball]), Some(ball));

    let one = |sight: f64| {
        StatueRoom::new(
            vec![(second, ("south", "west"))],
            vec![17240],
            IndexMap::from([((0, 0), across(sight)), ((0, 1), across(3000.0))]),
            &[out],
            &clear,
            west,
        )
        .unwrap()
    };
    let shut = one(600.0);
    assert_eq!(shut.step(&[0], west, &[], out).unwrap(), None);
    assert_eq!(shut.seen_by(&[0], west).unwrap(), Some(second));

    let lit = one(1520.0);
    assert_eq!(lit.step(&[0], west, &[], out).unwrap(), Some(second));
    assert_eq!(lit.step(&[1], west, &[], out).unwrap(), Some(out));
}

/// `puzzle_aid`: the statue to turn next says so in the list, then the panel once its sight is
/// off the way, and a statue that shuts the panel both ways is to be seen by. Off, as it ships,
/// each says only what it is. For a player come back by the panel on, though the room is listed
/// before they are on it, it is the other one.
#[test]
fn test_the_next_step_in_a_room_of_statues_is_named_in_the_list_when_asked_for() {
    use_sm_words();
    let statue = Record {
        zone: Some(BEDROOM),
        code: castle::STATUE,
        number: 0x66,
        ..record(46.5 * C, 60.5 * C, None)
    };
    let panel = |x: f64, number: i64| Record {
        zone: Some(BEDROOM),
        code: castle::WARP_PANELS[0],
        number,
        ..record(x * C, 70.5 * C, None)
    };

    // Python's `shut` and `back` default to False.
    let told = |held: i64, puzzle_aid: bool, shut: bool, back: bool| -> Vec<(String, String)> {
        let bedroom = Bedroom::laid_out(ULTRA_LAYOUT);
        bedroom
            .memory
            .u32(MEOWTH + field::MODEL_CODE, &[castle::STATUE]);
        prop(
            &bedroom,
            BODY,
            BODY_SHAPE,
            BODIES,
            (46.5, 60.5),
            &[40.0, 150.0],
        );
        switch(&bedroom, &[(601, back), (602, true)]);
        let sights = [(0, 60.5), (1, if shut { 60.5 } else { 20.5 })].map(|(number, x)| Record {
            number,
            armed: Some((17239, number)),
            ..record(
                x * C,
                70.5 * C,
                Some(Shape {
                    west: (x - 4.0) * C,
                    north: 66.0 * C,
                    east: (x + 4.0) * C,
                    south: 75.0 * C,
                }),
            )
        });
        let rooms = Castle {
            warps: IndexMap::from([((BEDROOM, 602), (OUTSIDE, None))]),
            statues: IndexMap::from([((BEDROOM, 0x66), (17239, ("east", "south")))]),
            ..Castle::default()
        };
        let ground = castled(rom_placing(vec![statue.clone()]), rooms, |area| Area {
            models: vec![vec![panel(40.5, 601), panel(60.5, 602)]],
            steps: vec![sights.to_vec()],
            ..area
        });
        let found = with_heap(&bedroom, &[(BODY, props::PROP)]);
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let reader = castle_reader(
            &bedroom,
            &emu,
            ground,
            Some(TestWalls::walls()),
            IndexMap::new(),
            Some(Rc::new(move |_work| Ok(Some(held)))),
        )
        .with_castle(None, puzzle_aid);
        reader.track(&found);
        let mut listed: Vec<Interactable> = Vec::new();
        let walked = [(50.5, 60.5), (60.5, 70.5), (50.5, 60.5)];
        for &(x, z) in if back { &walked[..] } else { &walked[..1] } {
            floats(
                &bedroom.memory,
                PLAYER + bedroom.layout.model_place,
                &[x * C, 5.0, z * C],
            );
            update(&emu, &bedroom.memory);
            let r#where = reader.poll().unwrap().expect("the player placed");
            if x != 60.5 {
                listed = reader.interactables(&r#where).unwrap().interactables;
            }
        }
        let next: Vec<i64> = listed
            .iter()
            .filter(|item| item.about == Some(("step-next".to_string(), String::new())))
            .map(|item| item.cell.0)
            .collect();
        assert!(next.is_empty() || next == [if back { 40 } else { 60 }]);
        listed.into_iter().filter_map(|item| item.about).collect()
    };

    let about = |message: &str, about: &str| (message.to_string(), about.to_string());
    assert_eq!(
        told(0, false, false, false),
        [about("statue-looks", "east, turns south")]
    );
    assert_eq!(
        told(0, true, false, false),
        [about("statue-next", "east, turns south")]
    );
    assert_eq!(
        told(1, true, false, false),
        [
            about("statue-looks", "south, turns east"),
            about("step-next", "")
        ]
    );
    assert_eq!(
        told(0, true, true, false),
        [about("statue-over", "east, turns south")]
    );
    assert_eq!(
        told(1, true, false, true),
        [
            about("statue-looks", "south, turns east"),
            about("step-next", "")
        ]
    );
    assert_eq!(
        words::own(
            "statue-next",
            &[
                ("person", &"Meowth statue"),
                ("about", &"east, turns south")
            ]
        ),
        "next step, Meowth statue facing east, turns south"
    );
}

/// What `pick` takes of the bedroom's listing with `steps` its area's, every work holding
/// `held` and case 5450 of the shared scripts a fitting room's, with the ground laid for it.
fn stepped<T>(steps: [Record; 2], held: i64, pick: impl Fn(&Field, &Ground) -> T) -> T {
    let base = rom();
    let mut areas = base.areas.clone();
    areas[&AREA].steps = vec![steps.to_vec()];
    let zones = Arc::new(SunZones { areas, ..base });
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with_furniture(
        memory.clone(),
        names(&memory),
        Some(zones),
        Some(TestWalls::walls()),
        None,
        bedroom.layout,
        "off",
        IndexMap::from([(5450, "fitting room".to_string())]),
        IndexMap::new(),
        None,
        None,
        None,
        None,
        Some(Rc::new(move |_work| Ok(Some(held)))),
        Rc::new(py::time::monotonic),
    );
    reader.track(&bedroom.found);
    let r#where = reader.poll().unwrap().expect("the player placed");
    let found = reader.interactables(&r#where).unwrap();
    pick(&found, &reader.ground(&found).unwrap())
}

/// "You should stand over there", and nothing listed where: six minutes of looking for a
/// stone platform in a pool (sun_nebby_story_finale). Its step is the one waiting on work 0x4198,
/// listed while that holds 2, at its middle, so that a way there goes well over its edge; a step
/// waiting on any other work is still in no list.
#[test]
fn test_the_altar_s_platform_is_a_sign_walked_onto_while_its_step_is_armed() {
    let steps = [(57.0, field::PLATFORM_WORK), (62.0, 0x4199)].map(|(x, work)| Record {
        armed: Some((work, 2)),
        ..record(
            x * C,
            59.5 * C,
            Some(Shape {
                west: (x - 0.9) * C,
                north: 58.6 * C,
                east: (x + 0.9) * C,
                south: 60.4 * C,
            }),
        )
    });
    let listed = |held: i64| {
        stepped(steps.clone(), held, |found, ground| {
            let signs = found.of("signs");
            let platforms = signs.iter().filter(|item| item.kind == field::PLATFORM);
            for cell in platforms.flat_map(|item| item.cells()) {
                assert!(!ground.stepped.contains(&cell));
            }
            found
                .interactables
                .iter()
                .filter(|item| [56, 57, 61, 62].contains(&item.cell.0))
                .map(|item| (item.kind.clone(), item.cell, item.size))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(listed(2), [(field::PLATFORM.to_string(), (57, 59), (1, 1))]);
    assert_eq!(listed(3), []);
}

/// An alcove whose step runs case 5450 of the game's shared scripts, in no list: a player had
/// no way to find the fitting room. No work arms it; a step of another number is still in no
/// list.
#[test]
fn test_a_boutique_s_fitting_room_is_a_sign_walked_onto() {
    let steps = [(57.5, 5450), (62.5, 2)].map(|(x, number)| Record {
        number,
        armed: Some((0, 0)),
        ..record(
            x * C,
            59.5 * C,
            Some(Shape {
                west: (x - 2.0) * C,
                north: 57.5 * C,
                east: (x + 2.0) * C,
                south: 61.5 * C,
            }),
        )
    });
    let listed = stepped(steps, 1, |found, _ground| {
        found
            .of("signs")
            .iter()
            .filter(|item| [57, 62].contains(&item.cell.0))
            .map(|item| (item.kind.clone(), item.cell, item.size))
            .collect::<Vec<_>>()
    });
    assert_eq!(listed, [("fitting room".to_string(), (57, 59), (1, 1))]);
}

/// The errand for Mimikium Z leads round the store of the trial before it, whose belt, cart and
/// dolls are drawn there still, with no record: only the photo spot and the way out were listed,
/// nothing to find one's way by (us_mimikium_z_sidequest). A thing of another kind is not.
#[test]
fn test_a_room_drawn_as_another_lists_the_other_s_things_still_in_it() {
    let things = [(57.5, 0x40), (62.5, 1)].map(|(x, kind)| Record {
        zone: Some(0xDC),
        kind,
        code: 36461,
        ..record(
            x * C,
            59.5 * C,
            Some(Shape {
                west: (x - 0.5) * C,
                north: 59.0 * C,
                east: (x + 0.5) * C,
                south: 60.0 * C,
            }),
        )
    });
    let base = rom();
    let mut areas = base.areas.clone();
    let mut trial = areas[&AREA].clone();
    (trial.warps, trial.people, trial.items) = Default::default();
    trial.things = vec![things.to_vec()];
    areas.insert(AREA + 1, trial);
    let zones = Arc::new(SunZones { areas, ..base });
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(zones),
        Some(TestWalls::walls()),
        None,
        VersionLayout {
            scenery: &[(BEDROOM, (0xDC, &[0x40]))],
            ..bedroom.layout
        },
    );
    reader.track(&bedroom.found);
    let r#where = reader.poll().unwrap().expect("the player placed");
    let found = reader.interactables(&r#where).unwrap();
    let listed: Vec<_> = found
        .of("signs")
        .iter()
        .filter(|item| [57, 62].contains(&item.cell.0))
        .map(|item| (item.cell, item.home))
        .collect();
    assert_eq!(listed, [((57, 59), Some(BEDROOM))]);
}

/// The platform behind each of the Elite Four, which takes the player back to the hall once
/// they are beaten, was in no list (sun_elite4_hala). Its step is number 2 of its zone, waiting
/// for work 0x4001 to hold 1; another step waiting on the same work is not one.
#[test]
fn test_the_league_s_platform_is_an_exit_walked_round_while_its_step_is_armed() {
    let steps = [(57.5, 2), (62.5, 52800)].map(|(x, number)| Record {
        number,
        armed: Some((0x4001, 1)),
        ..record(
            x * C,
            59.5 * C,
            Some(Shape {
                west: (x - 1.0) * C,
                north: 58.5 * C,
                east: (x + 1.0) * C,
                south: 60.5 * C,
            }),
        )
    });
    let listed = |held: i64| {
        stepped(steps.clone(), held, |found, ground| {
            let exits = found.of("exits");
            let platforms = exits.iter().filter(|item| item.kind == field::PLATFORM);
            for cell in platforms.clone().flat_map(|item| item.cells()) {
                assert!(ground.stepped.contains(&cell));
            }
            platforms
                .map(|item| (item.kind.clone(), item.cell, item.size))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(listed(1), [(field::PLATFORM.to_string(), (56, 58), (3, 3))]);
    assert_eq!(listed(0), []);
}

/// Two of Hau'oli City's gates say "Caution! Wet paint!" in place of moving the player while
/// work 0x4143 holds under 5 (`zones.Record.opens`), and P led through one: its ground crosses
/// it once the work holds 5, and where the work is not read, as before.
#[test]
fn test_a_gate_whose_paint_is_still_wet_is_crossed_only_once_the_story_opens_it() {
    let gate = Record {
        x: 52.5 * C,
        z: 64.5 * C,
        shape: None,
        zone: Some(LIVING_ROOM),
        kind: 0x29,
        code: 40,
        crosses: vec![(52.5 * C, 0.0, 62.5 * C), (52.5 * C, 0.0, 66.5 * C)],
        opens: Some((0x4143, 5)),
        ..Default::default()
    };
    let base = rom();
    let area = base.areas[&AREA].clone();
    let mut things = area.things.clone();
    things.push(vec![gate]);
    let gated = Arc::new(SunZones {
        areas: IndexMap::from([(AREA, Area { things, ..area })]),
        ..base
    });

    let crossings = |held: Option<i64>| -> usize {
        let bedroom = Bedroom::new();
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            Some(gated.clone()),
            Some(TestWalls::walls()),
            None,
            bedroom.layout,
            "off",
            IndexMap::new(),
            IndexMap::new(),
            None,
            None,
            None,
            None,
            Some(Rc::new(move |work| {
                Ok(if work == 0x4143 { held } else { None })
            })),
            Rc::new(py::time::monotonic),
        );
        reader.track(&bedroom.found);
        let r#where = reader.poll().unwrap().expect("the player placed");
        reader
            .ground(&reader.interactables(&r#where).unwrap())
            .unwrap()
            .crossings
            .len()
    };

    assert_eq!(crossings(Some(4)), 0);
    assert_eq!(crossings(Some(5)), 1);
    assert_eq!(crossings(None), 1);
}

/// Vast Poni Canyon's way on leads to one altar in the player's own world and to the other in
/// the world through it, two warps at one place, each hidden by a flag: pa3ds said the first
/// in both. Where the flags are not read, the first is said as before.
#[test]
fn test_of_two_ways_at_one_place_the_one_the_story_has_there_is_listed() {
    let base = rom();
    let mut areas = base.areas.clone();
    let door = areas[&AREA].warps[0][0].clone();
    areas[&AREA].warps = vec![vec![
        Record {
            when: Some((0x2DD, 0)),
            ..door.clone()
        },
        Record {
            leads_to: Some(LIVING_ROOM),
            when: Some((0x2DE, 0)),
            ..door
        },
    ]];
    let worlds = Arc::new(SunZones { areas, ..base });

    let leads = |flags: [Option<i64>; 2]| -> Vec<Option<i64>> {
        let bedroom = Bedroom::new();
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            Some(worlds.clone()),
            None,
            None,
            bedroom.layout,
            "off",
            IndexMap::new(),
            IndexMap::new(),
            None,
            None,
            None,
            None,
            Some(Rc::new(move |number| Ok(flags[(number - 0x2DD) as usize]))),
            Rc::new(py::time::monotonic),
        );
        reader.track(&bedroom.found);
        let r#where = reader.poll().unwrap().expect("the player placed");
        let listed = reader.interactables(&r#where).unwrap();
        listed.of("exits").iter().map(|item| item.zone).collect()
    };

    assert_eq!(leads([Some(0), Some(1)]), [Some(OUTSIDE)]);
    assert_eq!(leads([Some(1), Some(0)]), [Some(LIVING_ROOM)]);
    assert_eq!(leads([Some(1), Some(1)]), []);
    assert_eq!(leads([None, None]), [Some(OUTSIDE)]);
}

/// Mahalo Trail's two blocks were in variant 2 with the Plank Bridge broken, and P led across
/// it read whole (spike 317): each loaded block's variant goes to the walls.
#[test]
fn test_the_walls_are_asked_for_with_each_loaded_block_in_its_variant() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TERRAIN, &[bedroom.vtables[field::TERRAIN], 0, 1]);
    bedroom.memory.u32(TERRAIN + field::TERRAIN_VARIANT, &[2]);
    let found = with_heap(&bedroom, &[(TERRAIN, field::TERRAIN)]);
    let rooms = Rc::new(TestWalls::bedroom());
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        Some(rooms.clone()),
        None,
        bedroom.layout,
    );
    reader.track(&found);
    let r#where = reader.poll().unwrap().expect("the player placed");
    reader.ground(&r#where).unwrap();
    assert_eq!(
        *rooms.variants.borrow(),
        Some(IndexMap::from([((0, 1), 2)]))
    );
}

/// Walking out of the house, every person stood at the world's corner for a listing, as
/// "39 west 219 north" (sun_4.ctm, 2026-09-26).
#[test]
fn test_a_model_the_area_has_not_placed_yet_is_not_listed() {
    let bedroom = Bedroom::new();
    floats(
        &bedroom.memory,
        MEOWTH + field::MODEL_PLACE,
        &[0.0, 0.0, 0.0],
    );
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert!(at.of("people").is_empty());
}

/// Walking back into the house, Route 1's doors were still actors until the next sweep, and
/// were listed in the living room as six warps (sun_1.ctm, 2026-09-26).
#[test]
fn test_an_actor_the_loaded_area_has_no_record_of_is_the_last_area_s_and_is_not_listed() {
    let bedroom = Bedroom::new();
    let stale = 0x30372F00;
    bedroom.memory.u32(stale, &[bedroom.vtables[field::WARP]]);
    floats(
        &bedroom.memory,
        stale + field::ACTOR_X,
        &[20.5 * C, 1.0, 30.5 * C],
    );
    let found = with_heap(&bedroom, &[(stale, field::WARP)]);
    let at = bedroom.listed(Some(rom()), Some(&found)).unwrap();
    let cells: Vec<(i64, i64)> = at.of("exits").iter().map(|item| item.cell).collect();
    assert_eq!(cells, [(52, 60)]);
}

/// A splash the player surfed past was a person, a bush that shook was in no list, and a
/// Wimpod was somebody too: each is Pokémon, where its slot of the area's gimmicks has it now,
/// and only while the game shows it. A tree is one only while it shakes, and one that goes is
/// from before it is set off: a Wimpod stood in plain sight in no list until it ran. One the
/// game has not placed yet is not listed, 293 cells off, nor one waiting off the map's edge, as
/// Dividing Peak Tunnel's Wimpod does. The model it walks as is nobody besides.
#[test]
fn test_a_spot_a_pokemon_leaps_out_at_is_listed_where_it_is_while_shown() {
    for (layout, tree) in [(SUN_LAYOUT, 0x6F), (ULTRA_LAYOUT, 0x70)] {
        let bedroom = Bedroom::laid_out(layout);
        let memory = &bedroom.memory;
        let manager = 0x30374000;
        let classes = FakeClasses::starting(memory.clone(), CODE.0 + 0x8000);
        memory.u32(manager, &[classes.add(ambush::MANAGER)]);
        memory.u32(FIELDMAP + ambush::MANAGER_AT, &[manager]);
        // The model, how it goes, in use and reached now and before, put in the field, held back.
        let spots: [(i64, u8, [u8; 3], u8, i64); 9] = [
            (0x76, 1, [1, 1, 0], 1, 0),
            (tree, 0, [1, 0, 1], 1, 0),
            (0x78, 3, [1, 0, 0], 1, 0),
            (tree, 0, [1, 0, 0], 1, 0),
            (0x72, 1, [1, 1, 1], 0, 0),
            (0x74, 1, [1, 1, 1], 1, 1),
            (0x73, 1, [0, 1, 1], 1, 0),
            (0x78, 3, [1, 0, 0], 1, 0),
            (0x78, 3, [1, 0, 0], 1, 0),
        ];
        for (i, (model, goes, does, put, held)) in (0..).zip(spots) {
            let slot = manager + ambush::SLOTS + i * ambush::SLOT;
            let (actor, record) = (0x30375000 + 0x100 * i, 0x30376000 + 0x40 * i);
            memory.write(slot + ambush::IN_USE, &does);
            memory.write(slot + ambush::GOES, &[goes]);
            floats(
                memory,
                slot + ambush::PLACE,
                &[(40.5 + i as f64) * C, 2.0, 70.5 * C],
            );
            memory.u32(slot + ambush::PART, &[actor + ambush::PART_OF]);
            memory.write(actor + ambush::PUT, &[put]);
            memory.u32(actor + ambush::HELD, &[held]);
            memory.u32(actor + ambush::PART_OF + ambush::RECORD, &[record]);
            memory.u32(record + ambush::NUMBER, &[10 + i]);
            memory.u32(record + ambush::MODEL, &[model]);
        }
        let last = manager + ambush::SLOTS + (spots.len() as i64 - 1) * ambush::SLOT;
        floats(memory, last + ambush::PLACE, &[0.5 * C, 0.0, -19.5 * C]);
        // Not placed yet.
        floats(
            memory,
            last - ambush::SLOT + ambush::PLACE,
            &[0.0, 0.0, 0.0],
        );
        memory.u32(MEOWTH + field::MODEL_CODE, &[0x76]);
        let emu = FakeEmulator::new(served(memory));
        let reader = castle_reader(&bedroom, &emu, rom(), None, IndexMap::new(), None);
        reader.track(&bedroom.found);
        let at = reader.poll().unwrap().unwrap();
        let at = reader.interactables(&at).unwrap();
        let (going, standing): (Vec<Interactable>, Vec<Interactable>) = at
            .of("pokémon")
            .into_iter()
            .partition(|item| item.move_model);
        assert_eq!(
            going
                .iter()
                .map(|item| (item.kind.as_str(), item.cell, item.naming(BEDROOM)))
                .collect::<Vec<_>>(),
            [
                ("object", (42, 70), Some(("sprite", 0x78, 0))),
                ("object", (40, 70), Some(("sprite", 0x76, 0)))
            ]
        );
        assert_eq!(
            standing
                .iter()
                .map(|item| (item.kind.as_str(), item.cell))
                .collect::<Vec<_>>(),
            [("shaking tree", (41, 70))]
        );
        assert!(at.of("people").is_empty());
    }
}

/// The living room held five models nobody sees, one in the player's own cell, and P led the
/// user to it: their +0x308 is 0, as every model not drawn had (spike 117).
#[test]
fn test_a_model_on_the_field_that_is_not_drawn_is_not_listed() {
    let bedroom = Bedroom::new();
    bedroom.memory.u32(MEOWTH + field::MODEL_SHOWN, &[0]);
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert!(at.of("people").is_empty());
}

/// The Spearow on the Plank Bridge once Tapu Koko scattered them, the starters before Hala
/// sent them out and Hau in the lab before he came in were listed: loaded, +0x308 1, but their
/// drawable nodes set not visible (spike 321).
#[test]
fn test_a_model_loaded_but_not_drawn_is_not_listed() {
    let bedroom = Bedroom::new();
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert!(at.of("people").len() == 1 && !at.settling);
    bedroom.memory.u32(NODE + field::NODE_VISIBLE, &[0]);
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert!(at.of("people").is_empty());
}

/// The Festival Plaza's first guest was not listed: a model dressed as a player keeps its
/// body's node not visible, and draws the clothes over it (sun_festival_plaza_tutorial).
#[test]
fn test_a_guest_is_drawn_by_their_clothes() {
    let bedroom = Bedroom::new();
    let memory = &bedroom.memory;
    let (dressed, clothes) = (0x3096E000, 0x3096F000);
    memory.u32(MEOWTH + field::MODEL_DRAWN, &[dressed]);
    memory.u32(dressed, &[bedroom.vtables[field::DRESSED], NODE]);
    memory.u32(
        dressed + field::PART_NODE + 13 * field::PART_SIZE,
        &[clothes],
    );
    memory.u32(NODE + field::NODE_VISIBLE, &[0]);
    memory.u32(clothes + field::NODE_VISIBLE, &[1]);
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert_eq!(at.of("people").len(), 1);
    memory.u32(clothes + field::NODE_VISIBLE, &[0]);
    let at = bedroom.listed(Some(rom()), None).unwrap();
    assert!(at.of("people").is_empty());
}

/// Taken as drawn before their nodes could be read, the starters on Iki Town's stage, Hau in
/// the lab and the starters back from the Pokédex were listed (sun_getting_starter,
/// sun_kukui_research_lab): left out, the field settling so a key waits it out, until the model
/// holds its node.
#[test]
fn test_a_model_whose_node_is_not_yet_set_waits_to_be_listed() {
    let bedroom = Bedroom::new();
    bedroom.memory.u32(MEOWTH + field::MODEL_DRAWN, &[0]);
    let memory: Arc<dyn Memory> = bedroom.memory.clone();
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    reader.track(&bedroom.found);
    let at = reader.poll().unwrap().expect("the player placed");
    assert!(!at.settling);
    assert!(reader.interactables(&at).unwrap().of("people").is_empty());
    let at = reader.poll().unwrap().expect("the player placed");
    assert!(at.settling);
    bedroom.memory.u32(MEOWTH + field::MODEL_DRAWN, &[HOLDER]);
    let at = reader.poll().unwrap().expect("the player placed");
    assert_eq!(reader.interactables(&at).unwrap().of("people").len(), 1);
    let at = reader.poll().unwrap().expect("the player placed");
    assert!(!at.settling);
}

/// Three of the seven item actors beside the house were hidden items, and P led the user onto
/// one where nothing was (sun_4.ctm, 2026-09-26).
#[test]
fn test_a_hidden_item_is_not_listed_though_the_field_builds_it_an_actor() {
    let bedroom = Bedroom::new();
    let hidden = 0x3037B068;
    for (actor, (x, z)) in [(BALL, (48.5, 62.5)), (hidden, (44.5, 62.5))] {
        bedroom.memory.u32(actor, &[bedroom.vtables[field::ITEM]]);
        bedroom.memory.u32(actor + field::ARMED, &[1]);
        bedroom.memory.u32(actor + field::ITEM_LIVE, &[0x3037B600]);
        floats(
            &bedroom.memory,
            actor + field::ACTOR_X,
            &[x * C, 1.0, z * C],
        );
    }
    let found = with_heap(&bedroom, &[(BALL, field::ITEM), (hidden, field::ITEM)]);
    let at = bedroom.listed(Some(rom()), Some(&found)).unwrap();
    let cells: Vec<(i64, i64)> = at.of("items").iter().map(|item| item.cell).collect();
    assert_eq!(cells, [(48, 62)]);
    let at = bedroom
        .listed_hidden(Some(rom()), Some(&found), "all")
        .unwrap();
    let mut items: Vec<((i64, i64), String, i64)> = at
        .of("items")
        .iter()
        .map(|item| (item.cell, item.kind.clone(), item.code))
        .collect();
    items.sort();
    assert_eq!(
        items,
        [
            ((44, 62), field::HIDDEN_ITEM.to_string(), 307),
            ((48, 62), "item ball".to_string(), 4)
        ]
    );
}

/// The Shady House's ball lies past a table: its shape, how far off A takes it, reached over the
/// table's near side as a box 150 deep, and P led there and said the player had arrived.
#[test]
fn test_a_ball_is_where_it_lies_and_not_as_wide_as_it_is_taken_from() {
    let record = Record {
        kind: zones::ITEM_BALL,
        ..record(
            46.58 * C,
            50.46 * C,
            Some(Shape {
                west: 46.0 * C,
                north: 49.0 * C,
                east: 47.2 * C,
                south: 52.0 * C,
            }),
        )
    };
    let ball = field::made(
        field::ITEM,
        record.x,
        record.z,
        Some(&record),
        BEDROOM,
        false,
        None,
        &IndexMap::new(),
        &IndexMap::new(),
    )
    .unwrap()
    .unwrap();
    assert_eq!((ball.cell, ball.size, ball.faced), ((46, 50), (1, 1), true));
}

/// Jetting through a rock on Route 15 dropped a Stardust where the rock stood, and nothing
/// listed it (sun_sharpedo_jet, spike 348): an item's actor no record of the ROM places, built in
/// the field's list of items dropped. It is listed under items, over its one cell, as an item
/// of no kind the game names; picked up, its actor unarmed, it goes. A ball or a hidden item
/// the ROM places is listed as before.
#[test]
fn test_an_item_a_broken_rock_drops_is_listed_till_it_is_picked_up() {
    let bedroom = Bedroom::new();
    let dropped = 0x3037B568;
    for (actor, (x, z)) in [(BALL, (48.5, 62.5)), (dropped, (41.5, 58.5))] {
        bedroom.memory.u32(actor, &[bedroom.vtables[field::ITEM]]);
        bedroom.memory.u32(actor + field::ARMED, &[1]);
        bedroom.memory.u32(actor + field::ITEM_LIVE, &[0x3037B600]);
        floats(
            &bedroom.memory,
            actor + field::ACTOR_X,
            &[x * C, 1.0, z * C],
        );
    }
    let found = with_heap(&bedroom, &[(BALL, field::ITEM), (dropped, field::ITEM)]);
    let r#where = bedroom.listed(Some(rom()), Some(&found)).unwrap();
    let mut items: Vec<((i64, i64), String, (i64, i64))> = r#where
        .of("items")
        .iter()
        .map(|item| (item.cell, item.kind.clone(), item.size))
        .collect();
    items.sort();
    assert_eq!(
        items,
        [
            ((41, 58), field::DROPPED_ITEM.to_string(), (1, 1)),
            ((48, 62), "item ball".to_string(), (1, 1))
        ]
    );
    bedroom.memory.u32(dropped + field::ARMED, &[0]);
    let r#where = bedroom.listed(Some(rom()), Some(&found)).unwrap();
    let kinds: Vec<String> = r#where
        .of("items")
        .iter()
        .map(|item| item.kind.clone())
        .collect();
    assert_eq!(kinds, ["item ball"]);
}

/// The field takes the actor away as one is picked up, where a ball's stays unarmed: with no
/// other item of its zone loaded it stayed listed until the player left the area.
#[test]
fn test_an_item_dropped_goes_with_its_actor() {
    let bedroom = Bedroom::new();
    let dropped = 0x3037B568;
    bedroom.memory.u32(dropped, &[bedroom.vtables[field::ITEM]]);
    bedroom.memory.u32(dropped + field::ARMED, &[1]);
    bedroom
        .memory
        .u32(dropped + field::ITEM_LIVE, &[0x3037B600]);
    floats(
        &bedroom.memory,
        dropped + field::ACTOR_X,
        &[41.5 * C, 1.0, 58.5 * C],
    );
    let memory: Arc<dyn Memory> = bedroom.memory.clone();
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    for (added, listed) in [
        (vec![(dropped, field::ITEM)], vec![field::DROPPED_ITEM]),
        (Vec::new(), Vec::new()),
    ] {
        reader.track(&with_heap(&bedroom, &added));
        let at = reader.poll().unwrap().unwrap();
        let items = reader.interactables(&at).unwrap().of("items");
        let kinds: Vec<&str> = items.iter().map(|item| item.kind.as_str()).collect();
        assert_eq!(kinds, listed);
    }
}

/// A prop in a collision group at a cell's centre: a box if `values` are a box's twelve
/// floats, a cylinder of the radius given otherwise.
fn prop(bedroom: &Bedroom, actor: i64, shape: i64, group: i64, at: (f64, f64), values: &[f64]) {
    let kind = if values.len() == 12 {
        props::BOX
    } else {
        props::CYLINDER
    };
    bedroom.memory.u32(actor, &[bedroom.vtables[props::PROP]]);
    bedroom.memory.u32(actor + props::PROP_SCENE, &[group]);
    bedroom.memory.u32(actor + props::PROP_ACTIVE, &[1]);
    bedroom.memory.u32(actor + props::PROP_SHAPE, &[shape]);
    floats(
        &bedroom.memory,
        actor + props::PROP_X,
        &[at.0 * C, 0.0, at.1 * C],
    );
    bedroom.memory.u32(shape, &[bedroom.vtables[kind]]);
    let laid: Vec<f64> = if kind == props::CYLINDER {
        [&[0.0, 0.0, 0.0], values].concat()
    } else {
        values.to_vec()
    };
    floats(&bedroom.memory, shape + props::SHAPE_X, &laid);
}

/// A flower pot on the porch is a box 104 units a side round a record of a unit: P led the
/// user to the cell beside the record, inside the pot, and never said they had arrived
/// (sun_5.ctm, 2026-09-26). The pot is in the bodies' group, a scene the player is pushed back
/// by, so its cells are closed and the way ends a cell further out; the range Meowth is talked
/// to from is another group's, and closes nothing.
#[test]
fn test_a_path_to_a_thing_ends_where_the_player_can_stand_outside_its_prop() {
    let bedroom = Bedroom::new();
    prop(
        &bedroom,
        PROP,
        BOX,
        BODIES,
        (50.5, 57.5),
        &[
            0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 52.0, 52.0, 150.0,
        ],
    );
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (46.5, 60.5),
        &[40.0, 150.0],
    );
    prop(
        &bedroom,
        TALK,
        TALK_SHAPE,
        RANGES,
        (46.5, 60.5),
        &[160.0, 150.0],
    );
    let found = with_heap(
        &bedroom,
        &[
            (PROP, props::PROP),
            (BODY, props::PROP),
            (TALK, props::PROP),
        ],
    );
    let spoken = bedroom.keys(
        &["l", "p"],
        Some(TestWalls::walls()),
        Some(&found),
        None,
        None,
    );
    assert_eq!(spoken[1], "object, 2 of 3, 3 north");
    assert_eq!(spoken.last().unwrap(), "1 north");
}

/// `rom()` with one rock in its area.
fn rocky(rock: Record) -> SunZones {
    let held = rom();
    let area = held.areas[&AREA].clone();
    SunZones {
        areas: IndexMap::from([(
            AREA,
            Area {
                rocks: vec![vec![rock]],
                ..area
            },
        )]),
        ..held
    }
}

/// Verdant Cavern's last chamber has five rocks across the only way up to two items, and P
/// said "then can't continue" with nothing listed to say why (spike 335). A rock is the ROM's
/// record of one with a solid prop still round its place, listed over the cells that prop
/// closes, which the ground has as cleared by its ride; with the prop in no group it is
/// neither listed nor cleared, nor with the prop put out in its group, as a rock just broken
/// is until the field is next loaded (sun_tauros_charge). A prop put out where the ROM has no
/// rock closes its cells still: what the game means by it is measured of a rock alone.
#[test]
fn test_a_rock_a_ride_breaks_is_an_obstacle_while_its_body_stands_and_its_cells_are_cleared() {
    let bedroom = Bedroom::new();
    let held = Arc::new(rom());
    let rock = Record {
        x: 44.5 * C,
        z: 58.5 * C,
        shape: None,
        zone: Some(BEDROOM),
        kind: zones::BREAK,
        code: 0xB,
        ..Default::default()
    };
    let rocky = Arc::new(rocky(rock));
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (44.5, 58.5),
        &[40.0, 150.0],
    );
    let found = with_heap(&bedroom, &[(BODY, props::PROP)]);

    // The cells within half a cell of its body, 40 round: its box but for the corners, which a
    // way to it would otherwise end in.
    let cells = vec![(43, 58), (44, 57), (44, 58), (44, 59), (45, 58)];

    type Listed = Vec<(String, (i64, i64), Vec<(i64, i64)>)>;
    // Python's `has` defaults to `rocky`.
    let read = |has: &Arc<SunZones>| -> (Listed, IndexMap<(i64, i64), i64>, bool) {
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            Some(has.clone()),
            Some(TestWalls::walls()),
            None,
            SUN_LAYOUT,
            "off",
            IndexMap::new(),
            IndexMap::from([(0xB, "sturdy-looking rock".to_string())]),
            None,
            None,
            None,
            None,
            None,
            Rc::new(py::time::monotonic),
        );
        reader.track(&found);
        let r#where = reader.poll().unwrap().expect("the player placed");
        let listed = reader.interactables(&r#where).unwrap();
        let ground = reader.ground(&listed).unwrap();
        let obstacles = listed
            .interactables
            .iter()
            .filter(|item| item.category == OBSTACLES)
            .map(|item| (item.kind.clone(), item.cell, item.cells()))
            .collect();
        let stood = cells.iter().all(|cell| ground.standing.contains(cell));
        (obstacles, ground.cleared, stood)
    };

    assert_eq!(
        read(&rocky),
        (
            vec![("sturdy-looking rock".to_string(), (43, 57), cells.clone())],
            cells.iter().map(|&cell| (cell, ROCK_SMASH)).collect(),
            true
        )
    );
    bedroom.memory.u32(BODY + props::PROP_ACTIVE, &[0]);
    assert_eq!(read(&rocky), (Vec::new(), IndexMap::new(), false));
    assert_eq!(read(&held), (Vec::new(), IndexMap::new(), true));
    bedroom.memory.u32(BODY + props::PROP_ACTIVE, &[1]);
    bedroom.memory.u32(BODY + props::PROP_SCENE, &[0]);
    assert_eq!(read(&rocky), (Vec::new(), IndexMap::new(), false));
}

/// A corridor three cells wide from the player west to Meowth, a rock filling it two cells
/// on. P said "then can't continue" alone (spike 335); the ride is the game's own name for it.
#[test]
fn test_p_past_a_rock_says_the_ride_it_needs_and_shift_and_p_the_steps_through_it() {
    let bedroom = Bedroom::new();
    let rock = Record {
        x: 48.5 * C,
        z: 60.5 * C,
        shape: None,
        zone: Some(BEDROOM),
        kind: zones::BREAK,
        code: 0xB,
        ..Default::default()
    };
    let rocky = rocky(rock);
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (48.5, 60.5),
        &[60.0, 150.0],
    );
    let found = with_heap(&bedroom, &[(BODY, props::PROP)]);
    let side = 84;
    let mut cells = vec![0u8; side * side];
    for z in [59, 60, 61] {
        cells[z * side + 44..z * side + 53].copy_from_slice(&[1u8; 9]);
    }
    let walls: Rc<dyn Walls> = Rc::new(TestWalls::new(AreaWalls::new(
        side as i64,
        IndexMap::from([((0, 0), cells)]),
        None,
        Vec::new(),
    )));
    let spoken = bedroom.keys(
        &["l", "l", "l", "p", "shift+p"],
        Some(walls),
        Some(&found),
        Some(rocky),
        Some(SunGameText {
            rides: vec!["Tauros Charge".to_string()],
            ..SunGameText::default()
        }),
    );
    // Meowth stands right behind the rock, so Shift and P's way ends in the rock's last cell,
    // beside it: a cell short, it was talked to across the rock as across its own body.
    assert_eq!(
        spoken[spoken.len() - 3..],
        [
            "person, 4 of 4, 4 west",
            "1 west, then can't continue, requires Tauros Charge",
            "1 west, Tauros Charge 2 west"
        ]
    );
}

/// Brooklet Hill's pond was in no list, and a player stumbled round it looking for where to
/// call Lapras (sun_brooklet_hill_2). Here the bedroom's floor runs south to a shore wall at
/// z 62 and water past it: one patch, its shore with it, listed under obstacles at its edge
/// nearest the player, and P's way ends on the floor before the shore, its last leg walked
/// toward the water and so facing it, as a way to a door ends; Shift and P's too, where Lapras
/// is called, as gen 6's ends where Surf starts. Listed in a cave not in parts too, as Seaward
/// Cave and the totem's den are; never indoors, where no water is.
#[test]
fn test_water_is_an_obstacle_walked_up_to_on_its_shore_and_faced() {
    let side = 84;
    let mut cells = vec![0u8; side * side];
    for z in 56..67 {
        if z != 62 {
            cells[z * side + 44..z * side + 57].copy_from_slice(&[1u8; 13]);
        }
    }
    let wet: IndexMap<(i64, i64), f64> = (44..57)
        .flat_map(|x| (63..67).map(move |z| ((x, z), 0.0)))
        .collect();
    let shore: HashSet<(i64, i64)> = (44..57).map(|x| (x, 62)).collect();
    let walls = || -> Option<Rc<dyn Walls>> {
        Some(Rc::new(TestWalls::new(
            AreaWalls::with_faces(
                side as i64,
                IndexMap::from([((0, 0), cells.clone())]),
                None,
                Vec::new(),
                &[],
                1.0,
                Vec::new(),
                Ridden {
                    wet: wet.clone(),
                    shore: shore.clone(),
                    ..Default::default()
                },
            )
            .unwrap(),
        )))
    };
    let spoken = Bedroom::new().keys(
        &["o", "o", "o", "k", "p", "shift+p"],
        walls(),
        None,
        None,
        None,
    );
    assert_eq!(
        spoken[spoken.len() - 4..],
        [
            "obstacles, 1",
            "water, 1 of 1, 2 south",
            "1 south",
            "1 south"
        ]
    );
    let cave = Bedroom::new().keys(
        &["o", "o", "o", "k"],
        walls(),
        None,
        Some(kinded(rom(), zones::ENCLOSED)),
        None,
    );
    assert_eq!(
        cave[cave.len() - 2..],
        ["obstacles, 1", "water, 1 of 1, 2 south"]
    );
    let indoors = Bedroom::new().keys(
        &["o", "o", "o"],
        walls(),
        None,
        Some(kinded(rom(), zones::INDOORS)),
        None,
    );
    assert!(
        !indoors
            .iter()
            .any(|line| line.contains("water") || line.contains("obstacles")),
        "{indoors:?}"
    );
}

/// Meowth west across water, a shore each side of it: P goes as far as the shore and says
/// the ride it needs, and Shift and P calls Lapras there, rides over and lands on the far
/// shore, the ride said by the game's own name as Surf is in gen 6 (`walls.AreaWalls.shores`).
/// A player already on the water is not told the ride.
#[test]
fn test_p_across_water_says_lapras_paddle_and_shift_and_p_rides_it() {
    let bedroom = Bedroom::new();
    floats(
        &bedroom.memory,
        MEOWTH + SUN_LAYOUT.model_place,
        &[41.5 * C, 1.0, 60.5 * C],
    );
    let side = 84;
    let mut cells = vec![0u8; side * side];
    for z in [59, 60, 61] {
        cells[z * side + 38..z * side + 44].copy_from_slice(&[1u8; 6]);
        cells[z * side + 45..z * side + 48].copy_from_slice(&[1u8; 3]);
        cells[z * side + 49..z * side + 54].copy_from_slice(&[1u8; 5]);
    }
    let wet: IndexMap<(i64, i64), f64> = (44..49)
        .flat_map(|x| [59, 60, 61].map(|z| ((x, z), 0.0)))
        .collect();
    let shore: HashSet<(i64, i64)> = [44, 48]
        .into_iter()
        .flat_map(|x| [59, 60, 61].map(|z| (x, z)))
        .collect();
    let walls = || -> Option<Rc<dyn Walls>> {
        Some(Rc::new(TestWalls::new(
            AreaWalls::with_faces(
                side as i64,
                IndexMap::from([((0, 0), cells.clone())]),
                None,
                Vec::new(),
                &[],
                1.0,
                Vec::new(),
                Ridden {
                    wet: wet.clone(),
                    shore: shore.clone(),
                    ..Default::default()
                },
            )
            .unwrap(),
        )))
    };
    let lapras = || SunGameText {
        rides: ["Tauros Charge", "", "", "", "", "", "Lapras Paddle"]
            .map(String::from)
            .to_vec(),
        ..SunGameText::default()
    };
    let spoken = bedroom.keys(
        &["l", "l", "l", "p", "shift+p"],
        walls(),
        None,
        None,
        Some(lapras()),
    );
    assert_eq!(
        spoken[spoken.len() - 3..],
        [
            "person, 4 of 4, 9 west",
            "1 west, then can't continue, requires Lapras Paddle",
            "1 west, Lapras Paddle 4 west, 3 west"
        ]
    );
    let afloat = Bedroom::new();
    floats(
        &afloat.memory,
        MEOWTH + SUN_LAYOUT.model_place,
        &[41.5 * C, 1.0, 60.5 * C],
    );
    floats(
        &afloat.memory,
        PLAYER + SUN_LAYOUT.model_place,
        &[46.5 * C, 5.0, 60.5 * C],
    );
    afloat.memory.u32(PLAYER + field::MODEL_RIDE, &[15]);
    let spoken = afloat.keys(&["l", "l", "l", "p"], walls(), None, None, Some(lapras()));
    assert_eq!(
        spoken[spoken.len() - 2..],
        ["person, 1 of 3, 5 west", "4 west"]
    );
}

/// Route 15's water has rocks across it that the Sharpedo Jet breaks, models 0xd and 0xe, and
/// P said "then can't continue" with nothing listed (sun_sharpedo_jet). Here Meowth is west
/// across water nine cells wide, a rock filling it partway over: the rock is listed as one on
/// land is, P says the jet the way past it needs, and Shift and P rides the jet across the
/// whole of the water, as Sharpedo crosses it as Lapras does, not Lapras Paddle up to the rock
/// and after it. A player already on the water is told the jet for the rock alone.
#[test]
fn test_a_rock_in_the_water_is_listed_and_broken_by_the_sharpedo_jet() {
    // Python's `afloat` defaults to False.
    let keys = |keys: &[&str], afloat: bool| -> Vec<String> {
        let bedroom = Bedroom::new();
        floats(
            &bedroom.memory,
            MEOWTH + SUN_LAYOUT.model_place,
            &[35.5 * C, 1.0, 60.5 * C],
        );
        if afloat {
            floats(
                &bedroom.memory,
                PLAYER + SUN_LAYOUT.model_place,
                &[47.5 * C, 5.0, 60.5 * C],
            );
            bedroom.memory.u32(PLAYER + field::MODEL_RIDE, &[15]);
        }
        let rock = Record {
            zone: Some(BEDROOM),
            kind: zones::BREAK,
            code: 0xD,
            ..record(44.5 * C, 60.5 * C, None)
        };
        prop(
            &bedroom,
            BODY,
            BODY_SHAPE,
            BODIES,
            (44.5, 60.5),
            &[60.0, 150.0],
        );
        let found = with_heap(&bedroom, &[(BODY, props::PROP)]);
        let side = 84;
        let mut cells = vec![0u8; side * side];
        for z in [59, 60, 61] {
            cells[z * side + 30..z * side + 38].copy_from_slice(&[1u8; 8]);
            cells[z * side + 39..z * side + 48].copy_from_slice(&[1u8; 9]);
            cells[z * side + 49..z * side + 54].copy_from_slice(&[1u8; 5]);
        }
        let walls = AreaWalls::with_faces(
            side as i64,
            IndexMap::from([((0, 0), cells)]),
            None,
            Vec::new(),
            &[],
            1.0,
            Vec::new(),
            Ridden {
                wet: (38..49)
                    .flat_map(|x| [59, 60, 61].map(|z| ((x, z), 0.0)))
                    .collect(),
                shore: [38, 48]
                    .into_iter()
                    .flat_map(|x| [59, 60, 61].map(|z| (x, z)))
                    .collect(),
                ..Default::default()
            },
        )
        .unwrap();
        let rides = SunGameText {
            rides: [
                "Tauros Charge",
                "",
                "",
                "",
                "",
                "",
                "Lapras Paddle",
                "Sharpedo Jet",
            ]
            .map(String::from)
            .to_vec(),
            ..SunGameText::default()
        };
        bedroom.keys(
            keys,
            Some(Rc::new(TestWalls::new(walls))),
            Some(&found),
            Some(rocky(rock)),
            Some(rides),
        )
    };

    let spoken = keys(
        &["l", "l", "l", "l", "p", "shift+p", "o", "o", "o", "k", "l"],
        false,
    );
    assert_eq!(
        spoken[spoken.len() - 8..],
        [
            "person, 5 of 5, 15 west",
            "1 west, then can't continue, requires Sharpedo Jet",
            "1 west, Sharpedo Jet 10 west, 3 west",
            "exits, 1",
            "interactables, 1",
            "obstacles, 2",
            "water, 1 of 2, 2 west",
            "object, 2 of 2, 5 west"
        ]
    );
    let spoken = keys(&["l", "l", "l", "p", "shift+p"], true);
    assert_eq!(
        spoken[spoken.len() - 3..],
        [
            "person, 4 of 4, 12 west",
            "2 west, then can't continue, requires Sharpedo Jet",
            "2 west, Sharpedo Jet 3 west, 6 west"
        ]
    );
}

/// The game's name for the ride over rough ground.
fn mudsdale() -> Option<SunGameText> {
    Some(SunGameText {
        rides: ["Tauros Charge", "", "", "", "", "Mudsdale Gallop"]
            .map(String::from)
            .to_vec(),
        ..SunGameText::default()
    })
}

/// Meowth west across rough ground, its edge each side of it: rough ground is crossed on
/// Mudsdale as water is on Lapras, P going as far as the edge and saying the ride, Shift and P
/// riding it, and a player on Mudsdale on the rough ground not told it (`walls.ROUGH`), the ride
/// stopping a step further off than a walker (`RIDES`). Not listed as water, which it is not.
#[test]
fn test_p_across_rough_ground_says_mudsdale_gallop_and_shift_and_p_rides_it() {
    let side = 84;
    let mut cells = vec![0u8; side * side];
    for z in [59, 60, 61] {
        cells[z * side + 38..z * side + 44].copy_from_slice(&[1u8; 6]);
        cells[z * side + 45..z * side + 48].copy_from_slice(&[1u8; 3]);
        cells[z * side + 49..z * side + 54].copy_from_slice(&[1u8; 5]);
    }
    let walls = || -> Option<Rc<dyn Walls>> {
        Some(Rc::new(TestWalls::new(
            AreaWalls::with_faces(
                side as i64,
                IndexMap::from([((0, 0), cells.clone())]),
                None,
                Vec::new(),
                &[],
                1.0,
                Vec::new(),
                Ridden {
                    rough: (44..49)
                        .flat_map(|x| [59, 60, 61].map(|z| ((x, z), 0.0)))
                        .collect(),
                    edge: [44, 48]
                        .into_iter()
                        .flat_map(|x| [59, 60, 61].map(|z| (x, z)))
                        .collect(),
                    ..Default::default()
                },
            )
            .unwrap(),
        )))
    };
    let bedroom = || {
        let bedroom = Bedroom::new();
        floats(
            &bedroom.memory,
            MEOWTH + SUN_LAYOUT.model_place,
            &[41.5 * C, 1.0, 60.5 * C],
        );
        bedroom
    };
    let spoken = bedroom().keys(&["l", "l", "p", "shift+p"], walls(), None, None, mudsdale());
    assert_eq!(
        spoken[spoken.len() - 3..],
        [
            "person, 3 of 3, 9 west",
            "1 west, then can't continue, requires Mudsdale Gallop",
            "1 west, Mudsdale Gallop 4 west, 3 west"
        ]
    );
    assert!(!spoken.iter().any(|line| line.contains("water")));
    let riding = bedroom();
    floats(
        &riding.memory,
        PLAYER + SUN_LAYOUT.model_place,
        &[46.5 * C, 5.0, 60.5 * C],
    );
    riding.memory.u32(PLAYER + field::MODEL_RIDE, &[13]);
    let spoken = riding.keys(&["l", "l", "l", "p"], walls(), None, None, mudsdale());
    assert_eq!(
        spoken[spoken.len() - 2..],
        ["person, 1 of 3, 5 west", "3 west"]
    );
    // Called anywhere, Mudsdale is ridden up to rough ground: P on it takes it there too.
    let mounted = bedroom();
    mounted.memory.u32(PLAYER + field::MODEL_RIDE, &[13]);
    let spoken = mounted.keys(&["l", "l", "p"], walls(), None, None, mudsdale());
    assert_eq!(
        spoken[spoken.len() - 2..],
        ["person, 3 of 3, 9 west", "7 west"]
    );
}

/// Mudsdale's body is 100 round, as Tauros's, and rides over rough ground's edge (spike
/// 346): on it P rides west across a patch of rough ground, its edge each side, with nothing
/// said of the ride, and gets off before a gap 150 across that a walker's 74 fits and the
/// ride's 200 does not (`RIDES`).
#[test]
fn test_on_mudsdale_p_rides_over_rough_ground_s_edge_and_gets_off_where_it_does_not_fit() {
    let side = 84;
    let rows = 52..69;
    let mut cells = vec![0u8; side * side];
    for z in rows.clone() {
        cells[z * side + 30..z * side + 61].copy_from_slice(&[1u8; 31]);
        cells[z * side + 44] = 0;
        cells[z * side + 48] = 0;
    }
    let rows = rows.start as i64..rows.end as i64;
    let edge: Vec<(i64, i64)> = [44, 48]
        .into_iter()
        .flat_map(|x| rows.clone().map(move |z| (x, z)))
        .collect();
    let edges: Vec<Side> = [44.5, 48.5]
        .map(|x| (x * C, 52.0 * C, x * C, 69.0 * C, -10.0, 300.0))
        .to_vec();
    let gap: [Side; 2] = [
        (40.0 * C, 52.0 * C, 40.0 * C, 59.0 * C, -10.0, 300.0),
        (40.0 * C, 62.0 * C, 40.0 * C, 69.0 * C, -10.0, 300.0),
    ];
    let ridden = |sides: &[Side]| -> String {
        let walls = AreaWalls::with_faces(
            side as i64,
            IndexMap::from([((0, 0), cells.clone())]),
            Some(Floors {
                walled: edge.iter().map(|&cell| (cell, vec![(0, 0)])).collect(),
                ..Floors::default()
            }),
            Vec::new(),
            &[],
            1.0,
            [&edges, sides].concat(),
            Ridden {
                rough: (44..49)
                    .flat_map(|x| rows.clone().map(move |z| ((x, z), 0.0)))
                    .collect(),
                edge: edge.iter().copied().collect(),
                edges: edges.clone(),
                ..Default::default()
            },
        )
        .unwrap();
        let bedroom = Bedroom::new();
        floats(
            &bedroom.memory,
            MEOWTH + SUN_LAYOUT.model_place,
            &[36.5 * C, 1.0, 60.5 * C],
        );
        floats(
            &bedroom.memory,
            PLAYER + SUN_LAYOUT.model_place,
            &[52.5 * C, 5.0, 60.5 * C],
        );
        bedroom.memory.u32(PLAYER + field::MODEL_RIDE, &[13]);
        bedroom
            .keys(
                &["l", "l", "p"],
                Some(Rc::new(TestWalls::new(walls))),
                None,
                None,
                mudsdale(),
            )
            .pop()
            .unwrap()
    };

    assert_eq!(ridden(&[]), "13 west");
    assert_eq!(ridden(&gap), "11 west, dismount, 4 west");
}

/// Ten Carat Hill's boulder was listed as "person", and P to the paths west of it led off
/// north and said "then can't continue" (sun/big_boulder, spike 339); the Ruins of Hope's were
/// too, and their holes not at all (sun/machamp_shove, spike 351). The boulder is a model as a
/// person is, drawn as the puzzle's own, and the hole is the puzzle's: each is an obstacle over
/// its square until the boulder lies in the hole, under the floor, and both are floor.
#[test]
fn test_a_pushing_puzzle_s_boulder_and_its_hole_are_obstacles_until_one_fills_the_other() {
    let bedroom = Bedroom::new();
    let held = rom();
    let puzzle = zones::Puzzle {
        code: 0xCC,
        x: 43.5 * C,
        y: 0.0,
        z: 60.5 * C,
        side: py::round(3.0 * C).unwrap(),
        squares: vec![vec![2, 3, 0]],
    };
    let mut areas = held.areas.clone();
    areas[&AREA] = Area {
        puzzles: vec![Arc::new(puzzle)],
        ..held.areas[&AREA].clone()
    };
    let with_it = Arc::new(SunZones { areas, ..held });
    // Meowth drawn as the boulder.
    bedroom.memory.u32(MEOWTH + field::MODEL_CODE, &[0xCC]);
    bedroom
        .memory
        .u32(MEOWTH + field::MODEL_NUMBER, &[pushing::FIRST]);
    let r#box = [
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 75.0, 75.0, 150.0,
    ];
    prop(&bedroom, BODY, BODY_SHAPE, BODIES, (46.5, 60.5), &r#box);
    prop(&bedroom, PROP, BOX, BODIES, (43.5, 60.5), &r#box);
    let found = with_heap(&bedroom, &[(BODY, props::PROP), (PROP, props::PROP)]);
    let side = 84;
    let mut cells = vec![0u8; side * side];
    for z in [59, 60, 61] {
        cells[z * side + 39..z * side + 53].copy_from_slice(&[1u8; 14]);
    }
    let walls: Rc<dyn Walls> = Rc::new(TestWalls::new(AreaWalls::new(
        side as i64,
        IndexMap::from([((0, 0), cells)]),
        None,
        Vec::new(),
    )));

    let moved: RefCell<Vec<(i64, i64)>> = RefCell::new(Vec::new());

    type Listed = (String, i64, Option<Vec<(&'static str, bool)>>);
    let obstacles = || -> (Vec<Listed>, HashSet<(i64, i64)>) {
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let reader = SunFieldReader::with_furniture(
            memory.clone(),
            names(&memory),
            Some(with_it.clone()),
            Some(walls.clone()),
            None,
            SUN_LAYOUT,
            "off",
            IndexMap::new(),
            IndexMap::from([(0xCC, "big heavy-looking boulder".to_string())]),
            None,
            None,
            None,
            None,
            None,
            Rc::new(py::time::monotonic),
        );
        reader.track(&found);
        let r#where = reader.poll().unwrap().expect("the player placed");
        let listed = reader.interactables(&r#where).unwrap();
        let ground = reader.ground(&listed).unwrap();
        assert!(ground.cleared.values().all(|&r#move| r#move == STRENGTH));
        assert!((ground.cleared.keys()).all(|cell| ground.standing.contains(cell)));
        *moved.borrow_mut() = listed
            .interactables
            .iter()
            .filter_map(|item| {
                let start = item.start?;
                Some((item.cell.0 - start.0, item.cell.1 - start.1))
            })
            .collect();
        let listed = listed
            .interactables
            .iter()
            .filter(|item| item.category == OBSTACLES)
            .map(|item| (item.kind.clone(), item.cell.0, item.pushes.clone()))
            .collect();
        (listed, ground.cleared.keys().copied().collect())
    };

    let shut: HashSet<(i64, i64)> = (42..48)
        .flat_map(|x| [59, 60, 61].map(|z| (x, z)))
        .collect();
    let here: Vec<Listed> = vec![
        ("hole".to_string(), 42, None),
        (
            "big heavy-looking boulder".to_string(),
            45,
            Some(vec![("west", true)]),
        ),
    ];
    assert_eq!(obstacles(), (here.clone(), shut.clone()));
    assert_eq!(*moved.borrow(), [(0, 0)]);
    // Its model is loaded only near the player, and it stands there from the first: the hole known
    // and the boulder not, P said "can't continue" from across the cave (sun_tauros_charge).
    bedroom.memory.u32(MEOWTH + field::MODEL_SHOWN, &[0]);
    assert_eq!(obstacles(), (here, shut));
    bedroom.memory.u32(MEOWTH + field::MODEL_SHOWN, &[1]);
    let spoken = bedroom.keys(
        &["l", "p"],
        Some(walls.clone()),
        Some(&found),
        Some((*with_it).clone()),
        None,
    );
    assert_eq!(
        spoken[spoken.len() - 2..],
        [
            "object, 2 of 4, 3 west, moveable west into a hole",
            "to push west: object, 3 west"
        ]
    );
    // Pushed a square east of where the puzzle starts it.
    floats(
        &bedroom.memory,
        MEOWTH + SUN_LAYOUT.model_place,
        &[49.5 * C, 0.0, 60.5 * C],
    );
    obstacles();
    assert_eq!(*moved.borrow(), [(3, 0)]);
    let dropped = [43.5 * C, -150.0, 60.5 * C];
    floats(&bedroom.memory, MEOWTH + SUN_LAYOUT.model_place, &dropped);
    floats(&bedroom.memory, BODY + props::PROP_X, &dropped);
    bedroom.memory.u32(PROP + props::PROP_SCENE, &[0]);
    assert_eq!(obstacles(), (Vec::new(), HashSet::new()));
}

/// Kukui walks off after his catching lesson as the screen fades, and his model stays drawn
/// where he stopped, his body and talking range there in no group; the player walked through his
/// cell (sun_10.ctm, 2026-11-26). Before a sweep has found any shape round them, they stay.
#[test]
fn test_someone_whose_shapes_are_in_no_group_has_left_and_is_not_listed() {
    let bedroom = Bedroom::new();
    let people = |found: &Found| -> Vec<String> {
        let at = bedroom
            .listed(Some(rom()), Some(found))
            .expect("the field up");
        at.of("people")
            .iter()
            .map(|item| item.kind.clone())
            .collect()
    };

    assert_eq!(people(&bedroom.found), ["person"]);
    prop(&bedroom, BODY, BODY_SHAPE, 0, (46.5, 60.5), &[40.0, 150.0]);
    prop(&bedroom, TALK, TALK_SHAPE, 0, (46.5, 60.5), &[160.0, 150.0]);
    let found = with_heap(&bedroom, &[(BODY, props::PROP), (TALK, props::PROP)]);
    assert!(people(&found).is_empty());
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (46.5, 60.5),
        &[40.0, 150.0],
    );
    assert_eq!(people(&found), ["person"]);
}

/// Sun loads a person's model only near the player, and a Pokémon Center's nurse not at all as
/// the game loads in it (us_pokemon_center_pathfinding_glitch): listed where the area places
/// someone drawn as them with something to say, in range to be talked to; not the starters the
/// living room places for a scene, with nothing to say (sun_kukui_research_lab).
#[test]
fn test_someone_placed_whose_model_is_not_loaded_is_listed_where_they_can_be_talked_to() {
    let bedroom = Bedroom::new();
    let memory = &bedroom.memory;
    let (holder, node) = (HOLDER + 0x10, NODE + 0x10);
    memory.u32(FREE + field::MODEL_NODE, &[0x3096D9DC]);
    floats(
        memory,
        FREE + SUN_LAYOUT.model_place,
        &[44.5 * C, 1.0, 57.5 * C],
    );
    memory.u32(FREE + field::MODEL_CODE, &[0x42]);
    memory.u32(FREE + field::MODEL_DRAWN, &[holder]);
    memory.u32(holder + field::HOLDER_NODE, &[node]);
    memory.u32(node + field::NODE_VISIBLE, &[1]);
    // The nurse's range is a group of its own beside the bodies'.
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (46.5, 60.5),
        &[40.0, 150.0],
    );
    prop(
        &bedroom,
        TALK,
        TALK_SHAPE,
        RANGES,
        (44.5, 57.5),
        &[160.0, 150.0],
    );
    let found = with_heap(&bedroom, &[(BODY, props::PROP), (TALK, props::PROP)]);

    let people = |script: i64| -> Vec<i64> {
        let nurse = Record {
            zone: Some(BEDROOM),
            script,
            code: 0x42,
            ..record(44.5 * C, 57.5 * C, None)
        };
        let at = bedroom
            .listed(Some(rom_placing(vec![nurse])), Some(&found))
            .expect("the field up");
        let mut codes: Vec<i64> = at.of("people").iter().map(|item| item.code).collect();
        codes.sort();
        codes
    };

    assert_eq!(people(5030), [0x42, 0x77]);
    assert_eq!(people(0), [0x77]);
}

/// A Pokémon Center's café Old man stands behind a counter deeper than a cylinder reaches
/// over, and the game gives him a box along it; the player spoke to him from inside it, as to
/// the nurse from inside her cylinder, and P said "no path" to him and "1 south" at her counter
/// (us_cafe). A range's own cells are where they are talked to from, facing any way; a cylinder
/// is the range where there is one.
#[test]
fn test_someone_is_talked_to_from_inside_their_range_and_from_a_box_where_they_have_no_cylinder() {
    let bedroom = Bedroom::new();
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (46.5, 60.5),
        &[40.0, 150.0],
    );
    // A cell wide and three deep, from the cell south of Meowth.
    prop(
        &bedroom,
        PROP,
        BOX,
        RANGES,
        (46.5, 60.5),
        &[
            0.0,
            0.0,
            2.0 * C,
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            25.0,
            75.0,
            150.0,
        ],
    );

    let ranged = |shapes: &[i64]| -> IndexMap<(i64, i64), Option<&'static str>> {
        let mut added: Vec<(i64, &str)> = vec![(BODY, props::PROP)];
        added.extend(shapes.iter().map(|&shape| (shape, props::PROP)));
        let found = with_heap(&bedroom, &added);
        let r#where = bedroom
            .listed(Some(rom()), Some(&found))
            .expect("the field up");
        let meowth: Vec<_> = r#where
            .of("people")
            .into_iter()
            .filter(|item| item.source == MEOWTH)
            .collect();
        assert_eq!(meowth.len(), 1);
        meowth[0].talked_from.iter().copied().collect()
    };

    let by_box = ranged(&[PROP]);
    assert_eq!(
        [61, 62, 63, 64].map(|z| by_box[&(46, z)]),
        [None, None, None, Some("north")]
    );
    prop(
        &bedroom,
        TALK,
        TALK_SHAPE,
        RANGES,
        (46.5, 60.5),
        &[60.0, 150.0],
    );
    let by_cylinder = ranged(&[PROP, TALK]);
    assert!(by_cylinder[&(46, 61)].is_none() && by_cylinder[&(46, 62)] == Some("north"));
    assert!(!by_cylinder.contains_key(&(46, 63)));
}

/// ADR-0035: a prop is solid only in a scene the player's model is walked against. The game
/// walks it against six of the field's collision scenes (`field.PUSHED_BACK`): a prop in one is
/// solid with no one's body read, where until a drawn person's showed the bodies' group none
/// was. A prop in another group, a range, a warp's line, a camera's box, walled the player in at
/// their own door taken as solid (sun_6.ctm, 2026-09-26).
#[test]
fn test_a_prop_is_solid_only_in_a_scene_the_player_is_pushed_back_by() {
    for (group, said) in [(BODIES, "1 north"), (RANGES, "3 north")] {
        let bedroom = Bedroom::new();
        prop(
            &bedroom,
            PROP,
            BOX,
            group,
            (50.5, 57.5),
            &[
                0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 52.0, 52.0, 150.0,
            ],
        );
        let found = with_heap(&bedroom, &[(PROP, props::PROP)]);
        let spoken = bedroom.keys(
            &["l", "p"],
            Some(TestWalls::walls()),
            Some(&found),
            None,
            None,
        );
        assert_eq!(spoken.last().unwrap(), said, "{group:#x}");
    }
}

/// Outside the user's front door a box covered the cell they stood in, and P said "no path"
/// to everything on Route 1 (sun_6.ctm, 2026-09-26).
#[test]
fn test_a_prop_round_the_player_s_own_cell_does_not_wall_them_in() {
    let bedroom = Bedroom::new();
    prop(
        &bedroom,
        BODY,
        BODY_SHAPE,
        BODIES,
        (46.5, 60.5),
        &[40.0, 150.0],
    );
    prop(
        &bedroom,
        HERE,
        HERE_SHAPE,
        BODIES,
        (50.5, 60.5),
        &[120.0, 150.0],
    );
    let found = with_heap(&bedroom, &[(BODY, props::PROP), (HERE, props::PROP)]);
    let spoken = bedroom.keys(
        &["l", "p"],
        Some(TestWalls::walls()),
        Some(&found),
        None,
        None,
    );
    assert_eq!(spoken.last().unwrap(), "3 north");
}

/// On the porch the camera looks west, and up walked the user to the door that pa3ds called
/// "2 west" (sun_5.ctm, spike 119). Turned, the door two cells east of the player is behind them,
/// and the way round the wall to Meowth, four cells west, is ahead.
#[test]
fn test_facing_west_north_is_the_way_up_walks_and_the_way_is_said_so() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(
        &bedroom.memory,
        TRANSLATOR + camera::ANGLE,
        &[-std::f64::consts::PI / 2.0],
    );
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let spoken = bedroom.keys(
        &["k", "l", "l", "p"],
        Some(TestWalls::walls()),
        Some(&found),
        None,
        None,
    );
    assert_eq!(
        spoken,
        [
            "Route 1",
            "door to Iki Town, 1 of 3, 2 south",
            "object, 2 of 3, 3 east",
            "person, 3 of 3, 4 north",
            "2 west, 3 northwest, 3 northeast"
        ]
    );
}

/// One region over cell (100, 100), looking 50 degrees east of the bedroom's north while its
/// work holds 1: up walks 50 degrees west of north there.
struct TestCameras {
    asked: SyncRefCell<Vec<i64>>,
}

impl CameraSource for TestCameras {
    fn circled(&self) -> Option<i64> {
        None
    }

    fn works(&self, number: i64) -> Result<Option<i64>> {
        self.asked.borrow_mut().push(number);
        Ok(Some(1))
    }

    fn regions(&self, _area: i64) -> Result<Option<Arc<Regions>>> {
        Ok(Some(Arc::new(Regions {
            views: vec![View::new(FOLLOW, 0, 0x40A8, 1, Some(50.0))],
            circles: vec![Circle {
                x: 100.5 * field::CELL,
                y: 0.0,
                z: 100.5 * field::CELL,
                radius: 30.0,
                region: 0,
                inner: 0.0,
            }],
            triangles: vec![],
        })))
    }

    fn default(&self, _zones: &SunZones, _zone: i64) -> Option<View> {
        None
    }
}

/// Under the bedroom's camera up walks north, and a leg starting under the region is said an
/// eighth on; where no region lies and no default is known, by the camera now. The region's
/// work is read once a press however many legs ask.
#[test]
fn test_the_field_says_where_the_camera_regions_turn_up_at_a_cell() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(
        &bedroom.memory,
        TRANSLATOR + camera::ANGLE,
        &[std::f64::consts::PI],
    );
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let cameras = Arc::new(TestCameras {
        asked: SyncRefCell::new(Vec::new()),
    });
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with_furniture(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
        "off",
        IndexMap::new(),
        IndexMap::new(),
        None,
        None,
        None,
        Some(cameras.clone() as Arc<dyn CameraSource>),
        None,
        Rc::new(py::time::monotonic),
    );
    reader.track(&found);
    let r#where = reader.poll().unwrap().unwrap();
    let lean_at = r#where.lean_at.expect("a lean_at");
    assert_eq!(
        [
            (lean_at.0)((100, 100)).unwrap(),
            (lean_at.0)((100, 100)).unwrap(),
            (lean_at.0)((90, 90)).unwrap()
        ],
        [Some(-1), Some(-1), None]
    );
    assert_eq!(*cameras.asked.borrow(), [0x40A8]);
}

/// The bedroom's region, and another over no cell, with a work of its own.
struct Two(TestCameras);

impl CameraSource for Two {
    fn circled(&self) -> Option<i64> {
        self.0.circled()
    }

    fn works(&self, number: i64) -> Result<Option<i64>> {
        self.0.works(number)
    }

    fn regions(&self, _area: i64) -> Result<Option<Arc<Regions>>> {
        Ok(Some(Arc::new(Regions {
            views: vec![
                View::new(FOLLOW, 0, 0x40A8, 1, Some(50.0)),
                View::new(FOLLOW, 0, 0x40B0, 1, Some(90.0)),
            ],
            circles: vec![Circle {
                x: 100.5 * field::CELL,
                y: 0.0,
                z: 100.5 * field::CELL,
                radius: 30.0,
                region: 0,
                inner: 0.0,
            }],
            triangles: vec![],
        })))
    }

    fn default(&self, zones: &SunZones, zone: i64) -> Option<View> {
        self.0.default(zones, zone)
    }
}

/// P's thread asks where up walks at each leg's start, and reads nothing of the game: the
/// main loop has read every work the area's regions may ask for first (`Field.lean_read`).
#[test]
fn test_the_main_loop_reads_every_work_the_camera_regions_ask_for_before_p_s_thread() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(
        &bedroom.memory,
        TRANSLATOR + camera::ANGLE,
        &[std::f64::consts::PI],
    );
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let cameras = Arc::new(Two(TestCameras {
        asked: SyncRefCell::new(Vec::new()),
    }));
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with_furniture(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
        "off",
        IndexMap::new(),
        IndexMap::new(),
        None,
        None,
        None,
        Some(cameras.clone() as Arc<dyn CameraSource>),
        None,
        Rc::new(py::time::monotonic),
    );
    reader.track(&found);
    let r#where = reader.poll().unwrap().unwrap();
    let (Some(lean_read), Some(lean_at)) = (r#where.lean_read, r#where.lean_at) else {
        panic!("a lean_read and a lean_at");
    };
    (lean_read.0)().unwrap();
    let mut asked = cameras.0.asked.borrow().clone();
    asked.sort();
    assert_eq!(asked, [0x40A8, 0x40B0]);
    assert_eq!((lean_at.0)((100, 100)).unwrap(), Some(-1));
    assert_eq!(cameras.0.asked.borrow().len(), 2);
}

/// The region over the player's own cell, (50, 60): `_Here(_Cameras)`, the rest its base's.
struct Here(TestCameras);

impl CameraSource for Here {
    fn circled(&self) -> Option<i64> {
        self.0.circled()
    }

    fn works(&self, number: i64) -> Result<Option<i64>> {
        self.0.works(number)
    }

    fn regions(&self, _area: i64) -> Result<Option<Arc<Regions>>> {
        Ok(Some(Arc::new(Regions {
            views: vec![View::new(FOLLOW, 0, 0, 0, Some(50.0))],
            circles: vec![Circle {
                x: 50.5 * field::CELL,
                y: 0.0,
                z: 60.5 * field::CELL,
                radius: 30.0,
                region: 0,
                inner: 0.0,
            }],
            triangles: vec![],
        })))
    }

    fn default(&self, zones: &SunZones, zone: i64) -> Option<View> {
        self.0.default(zones, zone)
    }
}

/// Standing still, the pad follows the camera: turning away from what the region over the
/// player says, as a scene's does, P waits for it; held still, it does not. Walking, the held
/// key keeps its angle, and the first leg is said by where the region eases the camera to.
#[test]
fn test_p_waits_for_a_camera_turning_against_its_regions_and_walking_says_where_it_eases() {
    let now = Rc::new(Cell::new(0.0));
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(
        &bedroom.memory,
        TRANSLATOR + camera::ANGLE,
        &[std::f64::consts::PI],
    );
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let clock = now.clone();
    let reader = SunFieldReader::with_furniture(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
        "off",
        IndexMap::new(),
        IndexMap::new(),
        None,
        None,
        None,
        Some(Arc::new(Here(TestCameras {
            asked: SyncRefCell::new(Vec::new()),
        }))),
        None,
        Rc::new(move || clock.get()),
    );
    reader.track(&found);

    let poll = |at: f64| -> Field {
        now.set(at);
        update(&emu, &bedroom.memory);
        let r#where = reader.poll().unwrap().expect("the field");
        assert!(r#where.lean_here.is_some() && r#where.camera_settling.is_some());
        r#where
    };

    poll(0.0);
    let still = poll(1.0);
    floats(
        &bedroom.memory,
        TRANSLATOR + camera::ANGLE,
        &[std::f64::consts::PI - 0.2],
    );
    let swinging = poll(1.1);
    let stopped = poll(1.5);
    floats(
        &bedroom.memory,
        PLAYER + SUN_LAYOUT.model_place,
        &[50.6 * field::CELL, 5.0, 60.5 * field::CELL],
    );
    let walking = poll(2.0);
    let settling: Vec<bool> = [&still, &swinging, &stopped, &walking]
        .into_iter()
        .filter_map(|r#where| r#where.camera_settling.as_ref())
        .map(|settling| (settling.0)().unwrap())
        .collect();
    assert_eq!(settling, [false, true, false, false]);
    let here = |r#where: &Field| (r#where.lean_here.as_ref().unwrap().0)().unwrap();
    assert_eq!((here(&still), here(&walking)), (None, Some(-1)));
}

/// Back from Kukui's catching tutorial the field builds its camera again, and until it has an
/// angle it reads 0.0, south: Route 1 looks north, and the field was listed turned half round
/// (sun_10.ctm, 2026-09-27).
#[test]
fn test_a_camera_given_no_angle_yet_keeps_the_compass_as_it_was() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(
        &bedroom.memory,
        TRANSLATOR + camera::ANGLE,
        &[std::f64::consts::PI],
    );
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    reader.track(&found);
    let before = reader.poll().unwrap();
    floats(&bedroom.memory, TRANSLATOR + camera::ANGLE, &[0.0]);
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[0]);
    update(&emu, &bedroom.memory);
    let building = reader.poll().unwrap();
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    update(&emu, &bedroom.memory);
    let south = reader.poll().unwrap();
    let (before, building, south) = (before.unwrap(), building.unwrap(), south.unwrap());
    assert_eq!(before.cell, building.cell);
    assert_eq!(building.cell, (50, 60));
    assert_eq!(south.cell, camera::turned((50, 60), 2));
}

/// Started with the camera 50 degrees west of north, as on Route 1 by its boulders, the
/// compass is west: held at north until past the edge, P sent the stick into them (spike 317).
#[test]
fn test_the_first_angle_read_takes_the_nearest_quarter() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(&bedroom.memory, TRANSLATOR + camera::ANGLE, &[-2.269]);
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    reader.track(&found);
    let at = reader.poll().unwrap();
    assert!(at.is_some_and(|at| at.cell == camera::turned((50, 60), 3)));
}

/// Route 1's two zones are one area: walking from one to the other dropped the way home as
/// though through a door (sun_6.ctm, 2026-09-26).
#[test]
fn test_walking_into_another_zone_of_the_area_is_not_a_warp() {
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    reader.track(&bedroom.found);
    assert!(reader.poll().unwrap().is_some());
    let before = reader.visit();
    bedroom
        .memory
        .u16(FIELDMAP + field::FIELD_ZONE, LIVING_ROOM);
    update(&emu, &bedroom.memory);
    let at = reader.poll().unwrap();
    assert!(at.is_some() && at.unwrap().zone == LIVING_ROOM);
    assert_eq!(reader.visit(), before);
}

/// X's tone for a quarter, in Sun for an eighth: the camera swung 50 degrees east, up walks
/// northeast, and back. None as the field first comes, where X's camera looked south a moment,
/// and none while an event holds the player, but one as it lets go with the camera turned.
#[test]
fn test_a_tone_as_the_way_up_walks_turns_an_eighth_but_not_as_the_field_arrives() {
    use std::f64::consts::PI;
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u32(TRANSLATOR, &[bedroom.vtables[camera::CLASS]]);
    floats(&bedroom.memory, TRANSLATOR + camera::ANGLE, &[PI]);
    bedroom.memory.u32(TRANSLATOR + camera::SET, &[1]);
    let found = with_heap(&bedroom, &[(TRANSLATOR, camera::CLASS)]);
    let logged: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let log = logged.clone();
    let profile = SunProfile::with(
        memory.clone(),
        names(&memory),
        Rc::new(Speech::plain(bedroom.recorder.clone())),
        Rc::new(move |line: &str| log.borrow_mut().push(line.to_string())),
        Options {
            zones: Some(Arc::new(rom())),
            ..Options::default()
        },
    );
    profile.track(&found).unwrap();
    let holding = Rc::new(Cell::new(false));
    {
        let holding = holding.clone();
        *profile.field.holding.borrow_mut() = Some(Rc::new(move || holding.get()));
    }
    let turned = PI - 50f64.to_radians();
    for (at, angle, held) in [
        (0.0, PI, false),
        (0.5, turned, false),
        (2.0, turned, false),
        (2.5, PI, false),
        (3.0, turned, false),
        (3.5, 0.0, true),
        (4.0, PI, true),
        (4.5, 0.0, false),
    ] {
        profile.now.set(at);
        holding.set(held);
        floats(&bedroom.memory, TRANSLATOR + camera::ANGLE, &[angle]);
        update(&emu, &bedroom.memory);
        profile.poll_field().unwrap();
    }
    let tones: Vec<String> = logged
        .borrow()
        .iter()
        .filter(|line| line.contains("tone"))
        .cloned()
        .collect();
    assert_eq!(
        tones,
        [
            "field: tone for facing north",
            "field: tone for facing north-east",
            "field: tone for facing south"
        ]
    );
}

#[test]
fn test_the_facing_tone_of_an_eighth_is_halfway_between_its_quarters() {
    let tones: Vec<(f64, f64)> = [0, 1, 2, 7].into_iter().map(pad::facing_tone).collect();
    assert_eq!(tones, [(0.5, 0.0), (0.75, 0.25), (1.0, 0.5), (0.25, 0.25)]);
}

/// The chase after Kukui's call ends on the field, Route 1's zone 0x0, and the beats over its
/// arrival waited out a timer from the demo's start (movie1_opening.ctm, 2026-10-13).
#[test]
fn test_a_beat_waiting_for_a_zone_comes_as_the_field_arrives_there() {
    let bedroom = Bedroom::new();
    let scene = Scene {
        lines: Vec::new(),
        zone: None,
        beats: vec![Beat {
            message: "field-1".to_string(),
            demo: false,
            zones: HashSet::from([BEDROOM]),
            at: 0.0,
            app: None,
            within: None,
        }],
        demo: Some(6),
        trigger: None,
        app: None,
        since: None,
        work: None,
        unless: None,
    };
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let profile = SunProfile::with(
        memory.clone(),
        names(&memory),
        Rc::new(Speech::plain(bedroom.recorder.clone())),
        silent(),
        Options {
            ui: Some(Ui {
                descriptions: true,
                ..Ui::default()
            }),
            zones: Some(Arc::new(rom())),
            scenes: vec![scene],
            said: Some(Rc::new(|message: &str| {
                (message == "field-1").then(|| "A field.".to_string())
            })),
            ..Options::default()
        },
    );
    profile.track(&bedroom.found).unwrap();
    let scenes = profile.scenes.as_ref().unwrap();
    scenes
        .borrow_mut()
        .demo(Some(6), &mut |_: &str| {})
        .unwrap();
    assert!(bedroom.recorder.spoken().is_empty());
    profile.poll_field().unwrap();
    assert!(
        bedroom
            .recorder
            .spoken()
            .iter()
            .any(|line| line.contains("A field."))
    );
}

/// Out of Kukui's lab the navigation keys went unanswered for seconds: the navigator held
/// each while the field was unsure who is drawn, and Sun's profile never pressed one again.
///
/// Python stands in for the navigator's `held` and `press`, which Rust cannot: here the key is
/// held while Meowth's node is not set, and said at the first `poll_renames` once it is.
#[test]
fn test_a_key_held_for_the_zone_to_settle_is_pressed_again_at_the_next_poll() {
    let bedroom = Bedroom::new();
    bedroom.memory.u32(MEOWTH + field::MODEL_DRAWN, &[0]);
    let memory: Arc<dyn Memory> = bedroom.memory.clone();
    let profile = SunProfile::with(
        memory.clone(),
        names(&memory),
        Rc::new(Speech::plain(bedroom.recorder.clone())),
        silent(),
        Options {
            zones: Some(Arc::new(rom())),
            ..Options::default()
        },
    );
    profile.track(&bedroom.found).unwrap();
    profile.poll_field().unwrap();
    profile.press("l").unwrap();
    assert!(profile.navigator.borrow().held().is_some());
    bedroom.memory.u32(MEOWTH + field::MODEL_DRAWN, &[HOLDER]);
    profile.poll_field().unwrap();
    let said = bedroom.recorder.spoken().len();
    profile.poll_renames().unwrap();
    assert!(profile.navigator.borrow().held().is_none());
    assert!(bedroom.recorder.spoken().len() > said);
}

/// Sun's player walks anywhere, a body a cell and a half across: counted as leaving the way,
/// every step a cell off it found a new one and said it (sun_6.ctm, 2026-09-26).
#[test]
fn test_drifting_a_cell_off_the_way_is_still_walking_it() {
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let profile = SunProfile::with(
        memory.clone(),
        names(&memory),
        Rc::new(Speech::plain(bedroom.recorder.clone())),
        silent(),
        Options {
            zones: Some(Arc::new(rom())),
            walls: Some(TestWalls::walls()),
            ..Options::default()
        },
    );
    profile.track(&bedroom.found).unwrap();
    profile.poll_field().unwrap();
    for key in ["l", "l", "p"] {
        profile.press(key).unwrap();
    }
    let said = bedroom.recorder.spoken().len();
    // A cell east of the start and one north: off the way, which goes north first.
    floats(
        &bedroom.memory,
        PLAYER + field::MODEL_PLACE,
        &[51.5 * C, 5.0, 59.5 * C],
    );
    update(&emu, &bedroom.memory);
    profile.poll_guidance().unwrap();
    assert_eq!(bedroom.recorder.spoken()[said..], Vec::<String>::new());
    floats(
        &bedroom.memory,
        PLAYER + field::MODEL_PLACE,
        &[55.5 * C, 5.0, 59.5 * C],
    );
    update(&emu, &bedroom.memory);
    profile.poll_guidance().unwrap();
    assert_eq!(bedroom.recorder.spoken().len(), said + 1);
}

/// Through a door the area loaded changes before the player's model is placed in it, and for
/// two seconds everything was said from where it had stood in the house (sun_4.ctm).
#[test]
fn test_the_field_is_not_up_until_the_player_is_placed_in_the_area_loaded() {
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    reader.track(&bedroom.found);
    assert!(reader.poll().unwrap().is_some());
    bedroom.memory.u32(LOADED, &[0]);
    update(&emu, &bedroom.memory);
    assert!(reader.poll().unwrap().is_none());
    floats(
        &bedroom.memory,
        PLAYER + field::MODEL_PLACE,
        &[561.5 * C, 5.0, 362.5 * C],
    );
    update(&emu, &bedroom.memory);
    let at = reader.poll().unwrap();
    assert!(at.is_some() && at.unwrap().cell == (561, 362));
}

/// Walking from Route 1's first zone into its second made the thing P led to "gone"
/// (sun_6.ctm, 2026-09-26): a thing's zone is its record's.
#[test]
fn test_a_thing_is_the_same_thing_from_either_zone_of_its_area() {
    let bedroom = Bedroom::new();
    let before = bedroom.listed(Some(rom()), None);
    bedroom
        .memory
        .u16(FIELDMAP + field::FIELD_ZONE, LIVING_ROOM);
    let after = bedroom.listed(Some(rom()), None);
    let (before, after) = (before.unwrap(), after.unwrap());
    let keys = |at: &Field| -> Vec<_> { at.of("exits").iter().map(|item| item.key()).collect() };
    assert_eq!(keys(&before), keys(&after));
}

/// The field keeps only the zone's actors the player is in: stepping over the line between
/// Route 1's two zones, the thing P was leading to was "gone" (sun_6.ctm, 2026-09-26). An exit
/// stays; a ball is gone once its zone's balls are there without it, or once its actor is
/// unarmed: picked up on Route 1, a Potion's actor stayed, its +0x10 0 (2026-11-26).
#[test]
fn test_things_of_the_area_s_other_zones_are_kept_until_their_own_zone_has_them_gone() {
    let bedroom = Bedroom::new();
    let second = 0x3037B200;
    for (actor, (x, z)) in [(BALL, (48.5, 62.5)), (second, (46.5, 63.5))] {
        bedroom.memory.u32(actor, &[bedroom.vtables[field::ITEM]]);
        bedroom.memory.u32(actor + field::ARMED, &[1]);
        bedroom.memory.u32(actor + field::ITEM_LIVE, &[0x3037B600]);
        floats(
            &bedroom.memory,
            actor + field::ACTOR_X,
            &[x * C, 1.0, z * C],
        );
    }
    let mut heap = bedroom.found.heap.clone();
    heap.extend(heap_of(&[(BALL, field::ITEM), (second, field::ITEM)]));
    let mut blocks = bedroom.found.pages.clone();
    blocks.insert(second, vec![0; 0x24]);
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        None,
        None,
        SUN_LAYOUT,
    );
    let listed = |category: &str| -> Vec<(i64, i64)> {
        let at = reader.poll().unwrap().unwrap();
        let mut cells: Vec<(i64, i64)> = reader
            .interactables(&at)
            .unwrap()
            .of(category)
            .iter()
            .map(|item| item.cell)
            .collect();
        cells.sort();
        cells
    };

    reader.track(&found_of(&blocks, heap.clone()));
    assert_eq!(listed("items"), [(46, 63), (48, 62)]);
    bedroom
        .memory
        .u16(FIELDMAP + field::FIELD_ZONE, LIVING_ROOM);
    update(&emu, &bedroom.memory);
    reader.track(&found_of(
        &blocks,
        heap.iter()
            .filter(|(_at, name)| !field::ACTORS.contains(&name.as_str()))
            .map(|(&at, name)| (at, name.clone()))
            .collect(),
    ));
    assert_eq!(listed("items"), [(46, 63), (48, 62)]);
    assert_eq!(listed("exits"), [(52, 60)]);
    bedroom.memory.u16(FIELDMAP + field::FIELD_ZONE, BEDROOM);
    update(&emu, &bedroom.memory);
    reader.track(&found_of(
        &blocks,
        heap.iter()
            .filter(|&(&at, _)| at != BALL)
            .map(|(&at, name)| (at, name.clone()))
            .collect(),
    ));
    assert_eq!(listed("items"), [(46, 63)]);
    assert_eq!(listed("exits"), [(52, 60)]);
    // Torn down as its zone is left, a ball is kept as last seen.
    bedroom.memory.u32(second + field::ARMED, &[0]);
    bedroom.memory.u32(second + field::ITEM_LIVE, &[0]);
    update(&emu, &bedroom.memory);
    assert_eq!(listed("items"), [(46, 63)]);
    // Picked up, a ball keeps its actor, unarmed.
    bedroom.memory.u32(second + field::ITEM_LIVE, &[0x3037B600]);
    update(&emu, &bedroom.memory);
    assert!(listed("items").is_empty());
}

/// Route 1's two zones are one ground with a line between them the player cannot see, and
/// the field builds only the zone they are in (sun_7.ctm, 2026-09-26).
#[test]
fn test_an_exit_of_a_zone_the_player_has_not_been_in_is_listed_from_the_rom() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u16(FIELDMAP + field::FIELD_ZONE, LIVING_ROOM);
    let found = found_of(
        &bedroom.found.pages,
        bedroom
            .found
            .heap
            .iter()
            .filter(|(_at, name)| !field::ACTORS.contains(&name.as_str()))
            .map(|(&at, name)| (at, name.clone()))
            .collect(),
    );
    let at = bedroom.listed(Some(rom()), Some(&found)).unwrap();
    let exits: Vec<_> = at
        .of("exits")
        .iter()
        .map(|item| (item.kind.clone(), item.cell, item.zone))
        .collect();
    assert_eq!(exits, [("door".to_string(), (52, 60), Some(OUTSIDE))]);
}

/// `zones_rom` with the bedroom's area in two parts side by side, as Route 1's two zones
/// are: the living room's zone west of x 47, where Meowth stands, "Route 1 Hau'oli Outskirts",
/// and the bedroom's east of it, "Route 1".
fn parted(zones_rom: SunZones) -> SunZones {
    let rect = |west: f64, east: f64| -> Vec<parts::Triangle> {
        let (north, south) = (0.0, 100.0 * C);
        vec![
            ((west, north), (east, north), (east, south)),
            ((west, north), (east, south), (west, south)),
        ]
    };
    let mut rows = zones_rom.rows.clone();
    put(
        &mut rows,
        LIVING_ROOM * zones::ZONE_ROW + zones::ROW_PLACE,
        &le16(8),
    );
    let mut lines = vec![String::new(); 25];
    lines[6] = "Route 1".to_string();
    lines[8] = "Route 1".to_string();
    lines[9] = "Hau'oli Outskirts".to_string();
    lines[24] = "Iki Town".to_string();
    SunZones {
        rows,
        text: SunText::new(IndexMap::from([(zones::PLACE_NAMES, lines)])),
        parts: IndexMap::from([(
            AREA,
            AreaParts::of(IndexMap::from([
                (LIVING_ROOM, rect(0.0, 47.0 * C)),
                (BEDROOM, rect(47.0 * C, 100.0 * C)),
            ])),
        )]),
        ..zones_rom
    }
}

/// Hau'oli City's Shopping District listed a worker standing in the Marina (2026-12-06):
/// outdoors each zone of an area is a part, listed alone, and the zone beside it one exit over
/// the line, walked to at its nearest cell; who stands in the other is the guide's to find,
/// not listed (ADR-0042).
#[test]
fn test_outdoors_a_zone_of_an_area_in_parts_is_listed_alone_with_a_path_into_the_next() {
    let r#where = Bedroom::new()
        .listed(Some(parted(rom())), None)
        .expect("listed");
    assert!(r#where.of("people").is_empty());
    let mut beyond: Vec<(String, Option<i64>)> = r#where
        .beyond
        .iter()
        .map(|item| (item.kind.clone(), item.home))
        .collect();
    beyond.sort();
    assert_eq!(
        beyond,
        [
            ("path".to_string(), Some(LIVING_ROOM)),
            ("person".to_string(), None)
        ]
    );
    let paths: Vec<_> = r#where
        .of("exits")
        .iter()
        .filter(|item| item.kind == "path")
        .map(|item| (item.zone, item.home, item.nearest((50, 60))))
        .collect();
    assert_eq!(paths, [(Some(LIVING_ROOM), Some(BEDROOM), (46, 60))]);
}

/// Between two of Hau'oli City's gates no walk reaches the Marina's line, and its path, which
/// P was leading to, was "gone" once the player was through the first (sun_parts_glitch): a
/// part's line is reached through a gate, as P's ground is.
#[test]
fn test_a_path_into_a_part_is_listed_where_only_a_gate_leads_to_its_line() {
    let side = 84;
    let mut cells = vec![1u8; side * side];
    for z in 0..side {
        cells[z * side + 48] = 0;
    }
    let fenced: Rc<dyn Walls> = Rc::new(TestWalls::new(AreaWalls::new(
        side as i64,
        IndexMap::from([((0, 0), cells)]),
        None,
        Vec::new(),
    )));
    let gate = Record {
        zone: Some(LIVING_ROOM),
        kind: 0x29,
        code: 40,
        crosses: vec![(49.5 * C, 0.0, 60.5 * C), (46.5 * C, 0.0, 60.5 * C)],
        ..record(48.5 * C, 60.5 * C, None)
    };
    let base = parted(rom());
    let mut area = base.areas[&AREA].clone();
    area.things.push(vec![gate]);
    let gated = SunZones {
        areas: IndexMap::from([(AREA, area)]),
        ..base.clone()
    };

    let paths = |zones_rom: SunZones| -> Vec<Option<i64>> {
        let bedroom = Bedroom::new();
        let emu = FakeEmulator::new(served(&bedroom.memory));
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
        let reader = SunFieldReader::with(
            memory.clone(),
            names(&memory),
            Some(Arc::new(zones_rom)),
            Some(fenced.clone()),
            None,
            bedroom.layout,
        );
        reader.track(&bedroom.found);
        let r#where = reader.poll().unwrap().expect("the player placed");
        reader
            .interactables(&r#where)
            .unwrap()
            .of("exits")
            .iter()
            .filter(|item| item.kind == "path")
            .map(|item| item.zone)
            .collect()
    };

    assert_eq!(paths(base), [], "the fence alone shuts the line off");
    assert_eq!(paths(gated), [Some(LIVING_ROOM)]);
}

/// "path to Route 1 Hau'oli Outskirts": the place names' line after a place's is its part,
/// which the sign shows walking in (ADR-0042).
#[test]
fn test_a_path_into_a_part_says_the_part_as_the_game_s_sign_does() {
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&data_path().unwrap().join("sm")),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
    let spoken = Bedroom::new().keys(&["l", "l", "l"], None, None, Some(parted(rom())), None);
    assert!(
        spoken
            .iter()
            .any(|text| text.starts_with("path to Route 1 Hau'oli Outskirts, ")),
        "{spoken:?}"
    );
}

/// The player's house is one area whose rooms are zones laid out far apart, and from the
/// porch the other rooms' mats were listed hundreds of cells away (2026-09-27).
#[test]
fn test_indoors_only_the_player_s_own_zone_is_listed() {
    let bedroom = Bedroom::new();
    bedroom
        .memory
        .u16(FIELDMAP + field::FIELD_ZONE, LIVING_ROOM);
    let mut rows = rom().rows;
    for zone in [BEDROOM, LIVING_ROOM] {
        put(
            &mut rows,
            zone * zones::ZONE_ROW + zones::ROW_KIND,
            &le16(zones::INDOORS),
        );
    }
    let indoors = SunZones {
        rows,
        text: place_names(),
        areas: rom().areas,
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    let found = found_of(
        &bedroom.found.pages,
        bedroom
            .found
            .heap
            .iter()
            .filter(|(_at, name)| !field::ACTORS.contains(&name.as_str()))
            .map(|(&at, name)| (at, name.clone()))
            .collect(),
    );
    let at = bedroom.listed(Some(indoors), Some(&found)).unwrap();
    assert!(at.of("exits").is_empty());
}

/// `zones_rom` with the bedroom's and the living room's zones of `kind`.
fn kinded(zones_rom: SunZones, kind: i64) -> SunZones {
    let mut rows = zones_rom.rows.clone();
    for zone in [BEDROOM, LIVING_ROOM] {
        put(
            &mut rows,
            zone * zones::ZONE_ROW + zones::ROW_KIND,
            &le16(kind),
        );
    }
    SunZones { rows, ..zones_rom }
}

/// Brooklet Hill is two zones of a trail, kind 2, whose line the player walks over: Lana,
/// gone up the trail into the second, was listed nowhere and nothing led there
/// (sun_brooklet_hill_1). A cave's area in parts is one ground as an outdoor one is; indoors,
/// the player's own zone is still the map.
#[test]
fn test_a_cave_whose_zones_meet_is_listed_a_part_at_a_time_as_outdoors() {
    let r#where = Bedroom::new()
        .listed(Some(kinded(parted(rom()), zones::ENCLOSED)), None)
        .expect("listed");
    assert!(r#where.of("people").is_empty());
    let mut beyond: Vec<(String, Option<i64>)> = r#where
        .beyond
        .iter()
        .map(|item| (item.kind.clone(), item.home))
        .collect();
    beyond.sort();
    assert_eq!(
        beyond,
        [
            ("path".to_string(), Some(LIVING_ROOM)),
            ("person".to_string(), None)
        ]
    );
    let paths: Vec<_> = r#where
        .of("exits")
        .iter()
        .filter(|item| item.kind == "path")
        .map(|item| (item.zone, item.home))
        .collect();
    assert_eq!(paths, [(Some(LIVING_ROOM), Some(BEDROOM))]);
    let indoors = Bedroom::new()
        .listed(Some(kinded(parted(rom()), zones::INDOORS)), None)
        .expect("listed");
    assert!(indoors.of("exits").iter().all(|item| item.kind != "path"));
    assert!(indoors.beyond.is_empty());
}

/// "path" alone was said of the way into Brooklet Hill's Totem's Den, a part of the place's
/// own, where outdoors a part is said (sun_brooklet_hill_finale).
#[test]
fn test_a_path_into_a_cave_s_part_says_it_and_one_into_a_room_does_not() {
    let base = kinded(parted(rom()), zones::ENCLOSED);
    assert!(base.named_apart(LIVING_ROOM).unwrap());
    assert!(
        !kinded(base.clone(), zones::INDOORS)
            .named_apart(LIVING_ROOM)
            .unwrap()
    );
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&data_path().unwrap().join("sm")),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
    let spoken = Bedroom::new().keys(&["l", "l", "l"], None, None, Some(base), None);
    assert!(
        spoken
            .iter()
            .any(|text| text.starts_with("path to Route 1 Hau'oli Outskirts, ")),
        "{spoken:?}"
    );
}

/// Route 1's zones have place lines of their own, both "Route 1", and it was said at every
/// step over the line between them (sun_7.ctm, 2026-09-26).
#[test]
fn test_walking_between_two_zones_of_one_name_says_it_once() {
    let bedroom = Bedroom::new();
    let mut rows = rom().rows;
    put(
        &mut rows,
        LIVING_ROOM * zones::ZONE_ROW + zones::ROW_PLACE,
        &le16(7),
    );
    let mut lines = vec![String::new(); 25];
    lines[6] = "Route 1".to_string();
    lines[7] = "Route 1".to_string();
    let named = SunZones {
        rows,
        text: SunText::new(IndexMap::from([(zones::PLACE_NAMES, lines)])),
        areas: rom().areas,
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let profile = SunProfile::with(
        memory.clone(),
        names(&memory),
        Rc::new(Speech::plain(bedroom.recorder.clone())),
        silent(),
        Options {
            zones: Some(Arc::new(named)),
            ..Options::default()
        },
    );
    profile.track(&bedroom.found).unwrap();
    for zone in [BEDROOM, LIVING_ROOM, BEDROOM] {
        bedroom.memory.u16(FIELDMAP + field::FIELD_ZONE, zone);
        update(&emu, &bedroom.memory);
        profile.poll_field().unwrap();
    }
    assert_eq!(bedroom.recorder.spoken(), ["Route 1"]);
}

/// Lush Jungle's five zones are one name on the game's sign, with wild Pokémon of their own
/// (spike 378): pa3ds's part is said on walking in from either side, and by the ways into it. The
/// Ultra games number their zones apart, so Sun's names are not theirs.
#[test]
fn test_a_part_the_game_does_not_name_is_said_each_time_it_is_walked_into() {
    let tmp_path = TmpDir::new();
    let bedroom = Bedroom::new();
    let lines = ["Lush Jungle", ""].repeat(13);
    let named = SunZones {
        text: SunText::new(IndexMap::from([(
            zones::PLACE_NAMES,
            lines.into_iter().map(str::to_string).collect(),
        )])),
        ..kinded(rom(), zones::ENCLOSED)
    };
    words_in(
        tmp_path.path(),
        &format!(
            "place-part = {{ $place }} {{ $part }}\npart-{BEDROOM:#x} = South\n\
             part-{LIVING_ROOM:#x} = West\n"
        ),
        "oras",
        "en",
        "zones.ftl",
    );
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let profile = SunProfile::with(
        memory.clone(),
        names(&memory),
        Rc::new(Speech::plain(bedroom.recorder.clone())),
        silent(),
        Options {
            zones: Some(Arc::new(named.clone())),
            ..Options::default()
        },
    );
    profile.track(&bedroom.found).unwrap();
    for zone in [BEDROOM, LIVING_ROOM, LIVING_ROOM, BEDROOM] {
        bedroom.memory.u16(FIELDMAP + field::FIELD_ZONE, zone);
        update(&emu, &bedroom.memory);
        profile.poll_field().unwrap();
    }
    assert!(named.named_apart(LIVING_ROOM).unwrap());
    assert_eq!(named.part(LIVING_ROOM).unwrap().as_deref(), Some("West"));
    assert_eq!(
        bedroom.recorder.spoken(),
        ["Lush Jungle South", "Lush Jungle West", "Lush Jungle South"]
    );
    english_of(&data_path().unwrap().join("sm"));
    assert_eq!(named.own_part(0x5B).as_deref(), Some("South"));
    let ultra = SunZones {
        ultra: true,
        ..named
    };
    assert_eq!(ultra.own_part(0x5B), None);
    assert_eq!(ultra.own_part(0x69).as_deref(), Some("South"));
}

/// Every way out of Haina Desert was "path", where the game stacks 1 to 4 stones beside each
/// and somebody says the answer is 2-1-4-3 (spike 379): 2 from Route 13's end, 1, 4, then 3.
#[test]
fn test_a_crossroads_of_haina_desert_says_the_stones_by_each_way_out() {
    let words = english_of(&data_path().unwrap().join("sm"));
    let names = Names::load("niji_loc", None, "", Some(&words), None).unwrap();
    let ends: [[(i64, i64); 4]; 4] = [
        [(1820, 3701), (3694, 1875), (2060, 505), (493, 2244)],
        [(10532, 3688), (12094, 1804), (10490, 510), (8904, 2449)],
        [(2121, 3730), (3704, 1992), (2092, 507), (502, 2202)],
        [(10520, 3699), (12099, 1993), (10489, 501), (8904, 2204)],
    ];
    let stones = [
        "path by 1 stone",
        "path by 2 stones",
        "path by 3 stones",
        "path by 4 stones",
    ];
    for zones_of in [[0x99, 0x9A, 0x9D, 0x9E], [0xB1, 0xB2, 0xB5, 0xB6]] {
        let mut ways: Vec<Vec<String>> = Vec::new();
        for (zone, cells) in zones_of.into_iter().zip(ends) {
            let said = cells.map(|(x, z)| {
                let slot = field::place_of(WARP_SOURCE, x as f64, z as f64).unwrap();
                names.place(zone, slot).unwrap()
            });
            ways.push(said.to_vec());
        }
        for said in &ways {
            let mut said = said.clone();
            said.sort();
            assert_eq!(said, stones);
        }
        let (north, east) = (2, 1);
        assert_eq!(
            [
                &ways[0][north],
                &ways[1][east],
                &ways[2][east],
                &ways[3][north]
            ],
            [stones[1], stones[0], stones[3], stones[2]]
        );
    }
}

/// The player's model holds 5 at +0x2c on Tauros, 13 on Mudsdale and 1 on foot, and the
/// ride's body is 100 round where the walker's is 37 (sun_tauros_charge, spikes 339 and 340;
/// sun_mudsdale_gallop, spike 346): riding, the way is
/// found with a lattice of that body beside the walker's, and on foot with none. The ride
/// stops 63 further from a thing than a walker stands, two cells at the most, and has arrived
/// there (`Ground.stands_off`).
#[test]
fn test_a_player_on_tauros_or_mudsdale_is_searched_for_with_the_ride_s_body() {
    let bedroom = Bedroom::new();
    let emu = FakeEmulator::new(served(&bedroom.memory));
    let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(connect(&emu)));
    let reader = SunFieldReader::with(
        memory.clone(),
        names(&memory),
        Some(Arc::new(rom())),
        Some(TestWalls::walls()),
        None,
        bedroom.layout,
    );
    reader.track(&bedroom.found);

    let rider = || -> (Option<f64>, i64) {
        let r#where = reader.poll().unwrap().expect("the player placed");
        let ground = reader
            .ground(&reader.interactables(&r#where).unwrap())
            .unwrap();
        let search = ground.search.clone().expect("Sun's own search");
        let search = (&*search as &dyn Any)
            .downcast_ref::<lattice::Search>()
            .expect("Sun's lattice");
        (
            search.rider().map(|ridden| ridden.walls.radius),
            ground.stands_off,
        )
    };

    assert_eq!(rider(), (None, 0));
    bedroom.memory.u32(PLAYER + field::MODEL_RIDE, &[5]);
    update(&emu, &bedroom.memory);
    assert_eq!(rider(), (Some(100.0), 2));
    bedroom.memory.u32(PLAYER + field::MODEL_RIDE, &[13]);
    update(&emu, &bedroom.memory);
    assert_eq!(rider(), (Some(100.0), 2));
    bedroom.memory.u32(PLAYER + field::MODEL_RIDE, &[1]);
    update(&emu, &bedroom.memory);
    assert_eq!(rider(), (None, 0));
}
