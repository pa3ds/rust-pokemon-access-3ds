//! The place under the town map's cursor, ORAS's AreaNav's and X's Town Map's (spike 309).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{FakeClasses, FakeMemory};
use super::fake_rom::garc;
use super::fake_speech::Recorder;
use crate::core::speech::Speech;
use crate::games::common::field::ground::Ground;
use crate::games::common::field::guide::FieldSource;
use crate::games::common::field::keys::{
    CATEGORY_NEXT, ITEM_NEXT, MODE_TOGGLE, NORTH, PATHFIND, SOUTH,
};
use crate::games::common::field::navigate::{Navigator, Options};
use crate::games::common::field::things::Field;
use crate::games::common::lyt;
use crate::games::common::touch::Target;
use crate::games::gen6::screens::townmap;
use crate::games::xy::own;
use crate::py::Result;

const PROCESS: i64 = 0x08100000;
const MAIN: i64 = 0x08200000;
const GRAPHIC: i64 = 0x08300000;
const MAP: i64 = 0x08400000;
const NAMES: [(i64, &str); 2] = [(0x40, "Route 111"), (0x1F, "Mauville City")];

/// The app running, which the test changes: Python's one-item list.
type Running = Rc<RefCell<Option<String>>>;

/// The AreaNav's process leading to its `MapView`, the place under its cursor at +0xEC.
fn fly_map(place: i64) -> (Arc<FakeMemory>, Running, townmap::Places) {
    let memory = FakeMemory::new();
    memory.u32(PROCESS + townmap::ORAS.view[0], &[MAIN]);
    memory.u32(MAIN + townmap::ORAS.view[1], &[GRAPHIC]);
    memory.u32(GRAPHIC + townmap::ORAS.view[2], &[MAP]);
    memory.u32(
        MAP,
        &[FakeClasses::new(memory.clone()).add(townmap::MAP_VIEW_CLASS)],
    );
    memory.u32(MAP + townmap::ORAS.place, &[place]);
    let running: Running = Rc::new(RefCell::new(Some(townmap::APP.to_string())));
    let places = townmap::Places::new(
        memory.clone(),
        {
            let running = running.clone();
            Rc::new(move || running.borrow().clone())
        },
        Rc::new(|| Some(PROCESS)),
        Rc::new(|index: i64| {
            NAMES
                .iter()
                .find(|(each, _)| *each == index)
                .map(|(_, name)| name.to_string())
        }),
        townmap::ORAS,
    );
    (memory, running, places)
}

/// Spike M: the Fly map's cursor gliding from Route 111 into Mauville City.
#[test]
fn test_the_place_the_cursor_comes_onto_is_said_by_its_name() {
    let (memory, _running, mut places) = fly_map(0x40);
    // The map opening on where the player is.
    assert_eq!(places.poll(false).unwrap().as_deref(), Some("Route 111"));
    memory.u32(MAP + townmap::ORAS.place, &[0x1F]);
    assert!(places.turned().unwrap());
    assert_eq!(
        places.poll(false).unwrap().as_deref(),
        Some("Mauville City")
    );
    assert!(!places.turned().unwrap());
    assert_eq!(places.poll(false).unwrap(), None);
}

/// The cursor moved off a place onto none and back says it again; a list over the map says
/// its area only as it changes.
#[test]
fn test_a_place_moved_off_and_back_onto_is_said_again_but_not_over_a_list() {
    let (memory, _running, mut places) = fly_map(0x40);
    places.poll(false).unwrap();
    memory.u32(MAP + townmap::ORAS.place, &[0x1F]);
    assert_eq!(
        places.poll(false).unwrap().as_deref(),
        Some("Mauville City")
    );
    memory.u32(MAP + townmap::ORAS.place, &[townmap::NO_PLACE]);
    assert!(!places.turned().unwrap());
    assert_eq!(places.poll(false).unwrap(), None);
    assert_eq!(places.current().as_deref(), Some("Mauville City"));
    memory.u32(MAP + townmap::ORAS.place, &[0x1F]);
    assert!(places.turned().unwrap());
    // Off it a poll alone: a flicker on its edge.
    assert_eq!(places.poll(false).unwrap(), None);
    memory.u32(MAP + townmap::ORAS.place, &[townmap::NO_PLACE]);
    places.poll(false).unwrap();
    places.poll(false).unwrap();
    memory.u32(MAP + townmap::ORAS.place, &[0x1F]);
    assert_eq!(
        places.poll(false).unwrap().as_deref(),
        Some("Mauville City")
    );
    memory.u32(MAP + townmap::ORAS.place, &[townmap::NO_PLACE]);
    places.poll(true).unwrap();
    memory.u32(MAP + townmap::ORAS.place, &[0x1F]);
    assert_eq!(places.poll(true).unwrap(), None);
    memory.u32(MAP + townmap::ORAS.place, &[0x40]);
    assert_eq!(places.poll(true).unwrap().as_deref(), Some("Route 111"));
}

#[test]
fn test_another_app_reads_nothing_and_the_next_map_says_its_place() {
    let (memory, running, mut places) = fly_map(0x40);
    places.poll(false).unwrap();
    *running.borrow_mut() = Some("N3app8pokelist4ProcE".to_string());
    memory.u32(MAP + townmap::ORAS.place, &[0x1F]);
    assert!(!places.turned().unwrap());
    assert_eq!(places.poll(false).unwrap(), None);
    *running.borrow_mut() = Some(townmap::APP.to_string());
    assert_eq!(
        places.poll(false).unwrap().as_deref(),
        Some("Mauville City")
    );
}

/// Four of Omega Ruby's Fly map's places as the game draws them (or_riding_sharpedo): pane, place,
/// and its middle and size on the bottom screen, y up.
const AREAS: [(&str, &str, f32, f32, f32, f32); 4] = [
    ("1l", "Mossdeep City", 119.0, 45.0, 22.0, 11.0),
    ("1h", "Mauville City", -57.0, 30.0, 22.0, 12.0),
    ("2b", "Route 126", 92.0, 13.0, 33.0, 44.0),
    ("2p", "Seafloor Cavern", 116.0, -14.0, 11.0, 11.0),
];

/// Stands in for the profile's source of what the keys walk, with the town map up and its
/// cursor where Mossdeep City is.
struct Map {
    memory: Arc<FakeMemory>,
    fake: FakeLayouts,
    cursor: i64,
    targets: Rc<RefCell<Vec<Target>>>,
    list: townmap::MapList,
}

impl Map {
    fn new() -> Rc<Self> {
        let memory = FakeMemory::new();
        let fake = FakeLayouts::new(&memory, &FakeClasses::new(memory.clone()));
        let (_work, root) = fake.screen_with(0x08200000, false, false);
        let targets: Rc<RefCell<Vec<Target>>> = Rc::default();
        let cursor = root + 0x1000;
        fake.pane(cursor, root);
        memory.write(cursor + lyt::NAME, b"g");
        moved(&memory, cursor, 119.0, 45.0);
        for (at, (name, place, x, y, width, height)) in (2..).zip(AREAS) {
            let pane = root + 0x1000 * at;
            fake.pane(pane, root);
            memory.write(pane + lyt::NAME, name.as_bytes());
            moved(&memory, pane, x, y);
            memory.write(pane + lyt::WIDTH, &width.to_le_bytes());
            memory.write(pane + lyt::HEIGHT, &height.to_le_bytes());
            targets.borrow_mut().push(Target {
                root,
                ..Target::new(
                    pane,
                    place,
                    160 + x as i64,
                    120 - y as i64,
                    f64::from(y),
                    f64::from(height),
                )
            });
        }
        fake.track().unwrap();
        let list = townmap::MapList::new(
            {
                let targets = targets.clone();
                Rc::new(move || Ok(targets.borrow().clone()))
            },
            fake.layouts.clone(),
            AREAS
                .iter()
                .map(|area| (area.0.to_string(), area.1.to_string()))
                .collect(),
            IndexMap::from([
                ("Mossdeep City".to_string(), townmap::TOWNS),
                ("Mauville City".to_string(), townmap::TOWNS),
                ("Route 126".to_string(), townmap::ROUTES),
            ]),
            townmap::ORAS.cursor,
        );
        Rc::new(Map {
            memory,
            fake,
            cursor,
            targets,
            list,
        })
    }

    /// The keys over this map, and what they say.
    fn keys(self: &Rc<Self>) -> (Navigator, Rc<Recorder>) {
        let backend = Recorder::new();
        let nav = Navigator::new(
            self.clone(),
            Rc::new(Speech::plain(backend.clone())),
            Rc::new(|_line: &str| {}),
            Options {
                categories: self.list.categories.iter().map(|c| c.to_string()).collect(),
                ..Options::default()
            },
        );
        (nav, backend)
    }
}

/// `Map.move`.
fn moved(memory: &FakeMemory, pane: i64, x: f32, y: f32) {
    memory.write(pane + lyt::X, &x.to_le_bytes());
    memory.write(pane + lyt::Y, &y.to_le_bytes());
}

impl FieldSource for Map {
    fn visit(&self) -> Option<(i64, i64)> {
        None
    }

    fn poll(&self) -> Result<Option<Field>> {
        self.list.listed()
    }

    fn interactables(&self, r#where: &Field) -> Result<Field> {
        Ok(r#where.clone())
    }

    fn ground(&self, _where: &Field) -> Result<Ground> {
        panic!("no ground on the town map")
    }

    fn held(&self) -> Result<bool> {
        panic!("Map has no held")
    }
}

/// A player asked for the Fly map's towns and routes in the list, as soaring has them.
#[test]
fn test_the_keys_walk_the_town_maps_places_by_category_from_its_cursor() {
    let source = Map::new();
    let (mut nav, backend) = source.keys();
    for key in [
        CATEGORY_NEXT,
        ITEM_NEXT,
        PATHFIND,
        CATEGORY_NEXT,
        PATHFIND,
        CATEGORY_NEXT,
    ] {
        nav.press(key).unwrap();
    }
    // Mossdeep City is under the cursor; what the game's table groups in no way is a landmark.
    assert_eq!(
        backend.spoken(),
        [
            "towns, 2",
            "Mauville City, 2 of 2, 15 west 1 south",
            "Mauville City, 15 west 1 south",
            "routes, 1",
            "Route 126, 1 southwest",
            "landmarks, 1"
        ]
    );
    // The cursor moved south onto Route 126, and the route is where it is.
    moved(&source.memory, source.cursor, 92.0, 20.0);
    source.fake.layouts.refresh(); // As every poll of the screen does.
    nav.press(PATHFIND).unwrap();
    assert_eq!(
        backend.spoken().last().unwrap(),
        "Seafloor Cavern, 2 east 3 south"
    );
}

/// North is up on the map, where soaring's list is in the player's own frame.
#[test]
fn test_direction_mode_on_the_town_map_looks_by_the_compass() {
    let source = Map::new();
    let (mut nav, backend) = source.keys();
    nav.press(MODE_TOGGLE).unwrap();
    nav.press(SOUTH).unwrap();
    nav.press(NORTH).unwrap();
    assert_eq!(
        backend.spoken()[1..],
        ["Route 126, 1 of 3, 1 southwest", "nothing north"]
    );
}

/// Under a list drawn over it, touch mode offers the list's rows and none of its places.
#[test]
fn test_a_map_offering_no_place_lists_nothing() {
    let source = Map::new();
    *source.targets.borrow_mut() = vec![Target::new(
        source.cursor,
        "Roseli Berry",
        160,
        120,
        0.0,
        20.0,
    )];
    assert!(source.poll().unwrap().is_none());
}

#[test]
fn test_xs_town_list_says_which_places_are_towns_routes_and_landmarks() {
    let mut rows = Vec::new();
    for (zone, kind) in [(0u16, 0u16), (258, 1), (357, 1), (286, 2), (9, 7), (99, 0)] {
        let mut row = vec![0u8; own::ROW as usize];
        row[..2].copy_from_slice(&zone.to_le_bytes());
        let at = own::KIND as usize;
        row[at..at + 2].copy_from_slice(&kind.to_le_bytes());
        rows.extend(row);
    }
    let names = |zone: i64| {
        match zone {
            0 => Some("Vaniville Town"),
            258 => Some("Route 1"),
            357 => Some("Azure Bay"),
            286 => Some("Santalune Forest"),
            9 => Some("nowhere"),
            _ => None,
        }
        .map(str::to_string)
    };
    assert_eq!(
        own::map_kinds(&garc(&[rows.into()]), &names).unwrap(),
        IndexMap::from([
            ("Vaniville Town".to_string(), townmap::TOWNS),
            ("Route 1".to_string(), townmap::ROUTES),
            ("Azure Bay".to_string(), townmap::ROUTES),
            ("Santalune Forest".to_string(), townmap::LANDMARKS)
        ])
    );
    assert!(own::map_kinds(b"", &names).unwrap().is_empty());
}
