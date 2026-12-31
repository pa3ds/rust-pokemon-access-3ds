//! Sun's zones out of the ROM: every kind of record of an area's event data, and the zone table's
//! kind of place, laid out as spike 115 read Route 1 and Iki Town.

use std::collections::HashSet;

use indexmap::IndexMap;

use super::fake_rom::{
    GarcFile, MessageLine, TmpDir, garc_with, lz11_literals, message_file, rom_image, zone_shapes,
};
use crate::core::rom::Rom;
use crate::games::sm::field::parts;
use crate::games::sm::field::zones::{self, Area, Record, Shape, SunZones};
use crate::games::sm::rom::text::{SunText, TEXT_ARCHIVES};
use crate::games::sm::{MOON, SUN, ULTRA_MOON};
use crate::py;

const ROUTE: i64 = 0x0;
const NORTH: i64 = 0x1;
const TOWN: i64 = 0xA;
const AREA: i64 = 0;

pub(crate) fn u32le(value: i64) -> Vec<u8> {
    (value as u32).to_le_bytes().to_vec()
}

pub(crate) fn f32s(values: &[f64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect()
}

/// An 'ED' of 16 sections, each with the parts given, a zone each, or empty ones. Python's
/// `tags` defaults to none (`event_data_tagged`).
pub(crate) fn event_data(parts: &IndexMap<i64, Vec<Vec<u8>>>) -> Vec<u8> {
    event_data_tagged(parts, &IndexMap::new())
}

/// An 'ED' of 16 sections, each with the parts given, a zone each, or empty ones, and the
/// tag given where a section is found by its own.
fn event_data_tagged(parts: &IndexMap<i64, Vec<Vec<u8>>>, tags: &IndexMap<i64, &[u8]>) -> Vec<u8> {
    let zone_count = parts.values().map(Vec::len).max().unwrap();
    let mut sections: Vec<Vec<u8>> = Vec::new();
    for number in 0..16 {
        let given = parts
            .get(&number)
            .cloned()
            .unwrap_or_else(|| vec![u32le(0); zone_count]);
        let head = 4 + 4 * (zone_count as i64 + 1);
        let mut offsets = vec![head];
        for part in &given {
            offsets.push(offsets[offsets.len() - 1] + part.len() as i64);
        }
        let mut section = tags.get(&number).copied().unwrap_or(b"EM").to_vec();
        section.extend((zone_count as u16).to_le_bytes());
        for offset in offsets {
            section.extend(u32le(offset));
        }
        section.extend(given.concat());
        sections.push(section);
    }
    let mut at = 4 + 4 * (sections.len() as i64 + 1);
    let mut starts: Vec<i64> = Vec::new();
    for section in &sections {
        starts.push(at);
        at += section.len() as i64;
    }
    let mut head = b"ED".to_vec();
    head.extend((sections.len() as u16).to_le_bytes());
    for start in starts {
        head.extend(u32le(start));
    }
    head.extend(u32le(at));
    head.extend(sections.concat());
    head
}

/// A part: its count, its records, and each record's shape after them, the record's field at
/// the given offset pointing at it.
pub(crate) fn part(mut records: Vec<(Vec<u8>, Option<Vec<u8>>, Option<i64>)>) -> Vec<u8> {
    let body_length: usize = records.iter().map(|(record, _, _)| record.len()).sum();
    let mut tail: Vec<u8> = Vec::new();
    for (record, shape, at) in records.iter_mut() {
        if let (Some(shape), Some(at)) = (shape.as_ref(), *at) {
            let pointer = 4 + body_length + tail.len();
            record[at as usize..at as usize + 4].copy_from_slice(&u32le(pointer as i64));
            tail.extend(shape);
        }
    }
    let mut part = u32le(records.len() as i64);
    for (record, _shape, _at) in &records {
        part.extend(record);
    }
    part.extend(tail);
    part
}

pub(crate) fn record(
    size: i64,
    what: i64,
    x: f64,
    z: f64,
    number: i64,
    fields: &[(i64, &str, i64)],
) -> Vec<u8> {
    let mut data = vec![0u8; size as usize];
    data[0..4].copy_from_slice(&u32le(what));
    data[4..16].copy_from_slice(&f32s(&[x, 0.0, z]));
    let at = zones::NUMBER as usize;
    data[at..at + 4].copy_from_slice(&u32le(number));
    for &(offset, form, value) in fields {
        let bytes = match form {
            "<H" => (value as u16).to_le_bytes().to_vec(),
            "<I" => u32le(value),
            _ => panic!("no form {form}"),
        };
        data[offset as usize..offset as usize + bytes.len()].copy_from_slice(&bytes);
    }
    data
}

fn cylinder(x: f64, z: f64, radius: f64, height: f64) -> Vec<u8> {
    [
        u32le(1),
        u32le(zones::CYLINDER),
        f32s(&[x, 0.0, z, radius, height]),
    ]
    .concat()
}

fn line(ax: f64, az: f64, bx: f64, bz: f64) -> Vec<u8> {
    [
        u32le(1),
        u32le(zones::LINE),
        f32s(&[ax, 0.0, az, bx, 0.0, bz, 300.0]),
    ]
    .concat()
}

fn warp(x: f64, z: f64, zone: i64, to: i64, kind: i64) -> Vec<u8> {
    record(
        zones::WARP_RECORD,
        3,
        x,
        z,
        0x12E,
        &[
            (zones::WARP_ZONE, "<H", zone),
            (zones::WARP_TO, "<H", to),
            (zones::WARP_TYPE, "<I", kind),
        ],
    )
}

/// Route 1's area as spike 115 read it, cut down: a zone with the lab's door and a Potion and
/// a hidden Pearl, and the zone to the north with the edge to Iki Town, a person and a
/// trainer.
fn route_1() -> SunZones {
    let door = warp(29442.5, 21798.7, ROUTE, 0x25, zones::WARP_DOOR);
    let edge = warp(18497.5, 14483.25, NORTH, TOWN, zones::WARP_EDGE);
    let potion = record(
        zones::ITEM_RECORD,
        0xA,
        22357.5,
        20872.5,
        0xCE,
        &[
            (zones::ITEM_ITEM, "<I", 17),
            (zones::ITEM_LIES, "<I", zones::ITEM_BALL),
        ],
    );
    let pearl = record(
        zones::ITEM_RECORD,
        0xA,
        29241.3,
        23196.0,
        0xCA,
        &[
            (zones::ITEM_ITEM, "<I", 88),
            (zones::ITEM_LIES, "<I", zones::HIDDEN_ITEM),
        ],
    );
    let person = record(
        zones::PERSON_RECORD,
        1,
        22197.0,
        15793.0,
        0x18,
        &[
            (zones::PERSON_TALK, "<I", 0x2AA),
            (zones::PERSON_MODEL, "<I", 0x43),
        ],
    );
    let sign = record(
        zones::THING_RECORD,
        2,
        24588.3,
        20168.2,
        0x385,
        &[
            (zones::THING_CODE, "<I", 0xB),
            (zones::THING_KIND, "<I", 0x12),
        ],
    );
    let to_town = line(18651.75, 14483.25, 18342.25, 14483.25);
    let data = event_data(&IndexMap::from([
        (
            zones::WARPS,
            vec![
                part(vec![(
                    door,
                    Some(cylinder(29442.5, 21798.7, 70.0, 200.0)),
                    Some(zones::WARP_SHAPE),
                )]),
                part(vec![(edge, Some(to_town), Some(zones::WARP_SHAPE))]),
            ],
        ),
        (
            zones::ITEMS,
            vec![
                part(vec![
                    (
                        potion,
                        Some(cylinder(22357.5, 20872.5, 60.0, 150.0)),
                        Some(zones::ITEM_SHAPE),
                    ),
                    (
                        pearl,
                        Some(cylinder(29241.3, 23196.0, 60.0, 150.0)),
                        Some(zones::ITEM_SHAPE),
                    ),
                ]),
                part(vec![]),
            ],
        ),
        (
            zones::PEOPLE,
            vec![part(vec![]), part(vec![(person, None, None)])],
        ),
        (
            zones::THINGS,
            vec![
                part(vec![(
                    sign,
                    Some(
                        [
                            u32le(1),
                            u32le(zones::BOX),
                            f32s(&[24636.7, 0.0, 20255.7, 0.0, 0.0, 0.0, 1.0, 80.0]),
                        ]
                        .concat(),
                    ),
                    Some(zones::THING_SHAPE),
                )]),
                part(vec![]),
            ],
        ),
    ]));
    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x30) as usize];
    for (zone, kind) in [
        (ROUTE, zones::OUTDOORS),
        (NORTH, zones::OUTDOORS),
        (TOWN, zones::OUTDOORS),
        (0x25, zones::INDOORS),
    ] {
        let at = (zone * zones::ZONE_ROW + zones::ROW_KIND) as usize;
        rows[at..at + 2].copy_from_slice(&(kind as u16).to_le_bytes());
    }
    let area = zones::area(&data).unwrap();
    SunZones {
        rows,
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::from([(AREA, area)]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    }
}

/// The sparkle under Route 2's tree, 20 round and 150 tall: read 150 deep, P led to it from
/// behind the wall north of it, where A did nothing (spike 370).
#[test]
fn test_a_cylinder_that_fits_in_a_cell_is_as_deep_as_it_is_wide() {
    let shape = |radius: f64| zones::shape(&cylinder(6705.0, 11910.0, radius, 150.0), 0).unwrap();
    let small = Shape {
        west: 6695.0,
        north: 11900.0,
        east: 6715.0,
        south: 11920.0,
    };
    assert_eq!(shape(20.0), Some(small));
    let wide = Shape {
        west: 6655.0,
        north: 11835.0,
        east: 6755.0,
        south: 11985.0,
    };
    assert_eq!(shape(100.0), Some(wide));
}

#[test]
fn test_a_warp_keeps_its_type_and_says_where_it_leads() {
    let rom = route_1();
    let door = rom
        .record(AREA, zones::WARPS, 29442.5, 21798.7)
        .unwrap()
        .unwrap();
    let edge = rom
        .record(AREA, zones::WARPS, 18497.5, 14483.25)
        .unwrap()
        .unwrap();
    assert_eq!(
        (door.kind, door.leads_to, door.number),
        (zones::WARP_DOOR, Some(0x25), 0x12E)
    );
    assert_eq!(
        (edge.kind, edge.zone, edge.leads_to),
        (zones::WARP_EDGE, Some(NORTH), Some(TOWN))
    );
    assert_eq!(
        edge.shape,
        Some(Shape {
            west: 18342.25,
            north: 14483.25,
            east: 18651.75,
            south: 14483.25,
        })
    );
}

/// Route 1's Pokémon Center in Ultra Sun: the door's record holds a second place, 70 units
/// before it the way it faces, where the game stands a player come out of it; and so does
/// Melemele Meadow's hole into Seaward Cave, 120 out. Each record says how the player goes in
/// (`WARP_ENTERED`); a warp walked across says nothing there, and P is given no such place
/// (spike 337).
#[test]
fn test_a_warp_a_takes_the_player_through_keeps_the_place_before_it() {
    let front = zones::WARP_FRONT as usize;
    let entered = zones::WARP_ENTERED as usize;
    let mut door = warp(25760.57, 19297.38, ROUTE, 0x4D, zones::WARP_DOOR);
    door[front..front + 12].copy_from_slice(&f32s(&[25792.79, -969.0, 19359.45]));
    door[entered..entered + 4].copy_from_slice(&1u32.to_le_bytes());
    let mut hole = warp(1432.0, 3131.0, ROUTE, 0x16, zones::WARP_HOLE);
    hole[front..front + 12].copy_from_slice(&f32s(&[1524.0, -100.0, 3208.0]));
    hole[entered..entered + 4].copy_from_slice(&0x22u32.to_le_bytes());
    let mut edge = warp(18497.5, 14483.25, ROUTE, TOWN, zones::WARP_EDGE);
    edge[front..front + 12].copy_from_slice(&f32s(&[18497.5, 0.0, 14553.25]));
    let data = event_data(&IndexMap::from([(
        zones::WARPS,
        vec![part(vec![
            (
                door,
                Some(cylinder(25760.57, 19297.38, 100.0, 200.0)),
                Some(zones::WARP_SHAPE),
            ),
            (
                hole,
                Some(cylinder(1432.0, 3131.0, 70.0, 300.0)),
                Some(zones::WARP_SHAPE),
            ),
            (
                edge,
                Some(line(18651.75, 14483.25, 18342.25, 14483.25)),
                Some(zones::WARP_SHAPE),
            ),
        ])],
    )]));
    let area = zones::area(&data).unwrap();
    let [in_, through, across] = &area.warps[0][..] else {
        panic!("{:?}", area.warps[0])
    };
    // `pytest.approx`: within a millionth of each.
    let (x, z) = in_.front.expect("a place before the door");
    assert!((x - 25792.79).abs() <= 25792.79 * 1e-6 && (z - 19359.45).abs() <= 19359.45 * 1e-6);
    let (x, z) = through.front.expect("a place before the hole");
    assert!((x - 1524.0).abs() <= 1524.0 * 1e-6 && (z - 3208.0).abs() <= 3208.0 * 1e-6);
    assert_eq!(across.front, None);
}

/// Vast Poni Canyon's ways to the two altars, a unit apart: two for Sun, 30, and two for Moon,
/// each hidden by a flag of its own.
#[test]
fn test_a_warp_is_its_own_version_s_and_says_what_the_story_waits_on() {
    let ways = [
        (0xF6, 30, 0x2DD),
        (0xF8, 30, 0x2DE),
        (0xF8, 31, 0x2DD),
        (0xF6, 31, 0x2DE),
    ];
    let ways = (0..).zip(ways).map(|(at, (to, version, flag))| {
        let z = 933.0 - at as f64;
        let mut way = warp(2320.0, z, 0xF5, to, zones::WARP_OPENING);
        let placed = zones::WARP_VERSION as usize;
        way[placed..placed + 12].copy_from_slice(&[u32le(version), u32le(flag), u32le(0)].concat());
        let shape = cylinder(2320.0, z, 70.0, 300.0);
        (way, Some(shape), Some(zones::WARP_SHAPE))
    });
    let events = event_data(&IndexMap::from([(
        zones::WARPS,
        vec![part(ways.collect())],
    )]));
    let read = |version: i64| zones::area_of(&events, version).unwrap().warps[0].clone();
    let sun: Vec<_> = read(30)
        .iter()
        .map(|way| (way.leads_to, way.when))
        .collect();
    assert_eq!(
        sun,
        [
            (Some(0xF6), Some((0x2DD, 0))),
            (Some(0xF8), Some((0x2DE, 0)))
        ]
    );
    // A ROM of no version known keeps them all.
    assert_eq!(read(0).len(), 4);
}

/// Wela Volcano Park's paths 305 and 306 join two of its parts, lying apart in one zone:
/// walking into 305 puts the player where 306's record says a player coming in through it is,
/// 150 units inside it and 1,347 units higher, and back. A warp into another zone holds none.
#[test]
fn test_a_warp_walked_into_another_of_its_own_zone_crosses_to_where_that_one_puts_the_player() {
    let park = 0x56;
    let walked = |x: f64, z: f64, to: i64, number: i64, pair: i64, put: [f64; 3]| -> Vec<u8> {
        let mut data = warp(x, z, park, to, zones::WARP_OPENING);
        for (at, value) in [(zones::NUMBER, number), (zones::WARP_PAIR, pair)] {
            data[at as usize..at as usize + 4].copy_from_slice(&u32le(value));
        }
        let front = zones::WARP_FRONT as usize;
        data[front..front + 12].copy_from_slice(&f32s(&put));
        data
    };
    let east = walked(9660.0, 5040.0, park, 305, 306, [9810.0, 246.5, 5045.0]);
    let west = walked(3713.0, 5560.0, park, 306, 305, [3563.0, 1593.8, 5580.0]);
    let out = walked(8422.0, 11965.0, 0x47, 301, 302, [8295.0, -773.2, 11885.0]);
    let shaped = |data: Vec<u8>, shape: Vec<u8>| (data, Some(shape), Some(zones::WARP_SHAPE));
    let events = event_data(&IndexMap::from([(
        zones::WARPS,
        vec![part(vec![
            shaped(east, line(9660.0, 4923.0, 9660.0, 5152.0)),
            shaped(west, line(3713.0, 5439.0, 3713.0, 5676.0)),
            shaped(out, cylinder(8422.0, 11965.0, 266.0, 411.0)),
        ])],
    )]));
    let area = zones::area(&events).unwrap();
    let [into_west, into_east, left] = &area.warps[0][..] else {
        panic!("{:?}", area.warps[0])
    };
    // Each float as an f32 holds it.
    let held = |x: f64, y: f64, z: f64| vec![(x, y as f32 as f64, z)];
    assert_eq!(into_west.crosses, held(3563.0, 1593.8, 5580.0));
    assert_eq!(into_east.crosses, held(9810.0, 246.5, 5045.0));
    assert!(left.crosses.is_empty());
}

#[test]
fn test_the_zone_table_says_which_zones_are_outdoors() {
    let rom = route_1();
    assert!(rom.outdoors(ROUTE).unwrap() && rom.outdoors(TOWN).unwrap());
    assert!(!rom.outdoors(0x25).unwrap());
    assert_eq!(rom.zone_kind(0x25).unwrap(), Some(zones::INDOORS));
    assert_eq!(rom.zone_kind(0x400).unwrap(), None);
}

#[test]
fn test_the_flag_the_ultra_games_set_beside_a_zone_s_kind_is_not_its_kind() {
    let mut rows = vec![0u8; (zones::ZONE_ROW * 2) as usize];
    let at = (zones::ZONE_ROW + zones::ROW_KIND) as usize;
    rows[at..at + 2].copy_from_slice(&((0x08 | zones::OUTDOORS) as u16).to_le_bytes());
    let rom = SunZones {
        rows,
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::new(),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    assert!(rom.outdoors(1).unwrap());
}

#[test]
fn test_items_are_read_with_the_item_and_how_they_lie() {
    let rom = route_1();
    let potion = rom
        .record(AREA, zones::ITEMS, 22357.5, 20872.5)
        .unwrap()
        .unwrap();
    let pearl = rom
        .record(AREA, zones::ITEMS, 29241.3, 23196.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        (potion.code, potion.kind, potion.zone),
        (17, zones::ITEM_BALL, Some(ROUTE))
    );
    // As far round as A takes it: read at half that, a ball was to be come to nearer than its own
    // body lets a player.
    assert_eq!(
        potion.shape,
        Some(Shape {
            west: 22297.5,
            north: 20812.5,
            east: 22417.5,
            south: 20932.5,
        })
    );
    assert_eq!((pearl.code, pearl.kind), (88, zones::HIDDEN_ITEM));
}

#[test]
fn test_people_are_read_with_their_models_in_their_part_s_zone() {
    let rom = route_1();
    let person = rom
        .record(AREA, zones::PEOPLE, 22197.0, 15793.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        (person.code, person.script, person.zone),
        (0x43, 0x2AA, Some(NORTH))
    );
    assert_eq!(
        rom.record(AREA, zones::PEOPLE, 25608.0, 13975.0).unwrap(),
        None
    );
}

/// Hau'oli City's photo spot, section 13 ('FS'), where the tutorial opens the Poké Finder
/// (sun_pokefinder_tutorial).
#[test]
fn test_a_photo_spot_is_read_in_its_part_s_zone() {
    let door = warp(29442.5, 21798.7, ROUTE, 0x25, zones::WARP_DOOR);
    let spot = record(zones::SPOT_RECORD, zones::SPOTS, 15845.8, 18274.4, 1, &[]);
    let area = zones::area(&event_data(&IndexMap::from([
        (
            zones::WARPS,
            vec![part(vec![(
                door,
                Some(cylinder(29442.5, 21798.7, 70.0, 200.0)),
                Some(zones::WARP_SHAPE),
            )])],
        ),
        (zones::SPOTS, vec![part(vec![(spot, None, None)])]),
    ])))
    .unwrap();
    let found = SunZones {
        rows: vec![],
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::from([(AREA, area)]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    }
    .record(AREA, zones::SPOTS, 15845.8, 18274.4)
    .unwrap();
    assert!(found.is_some_and(|found| found.zone == Some(ROUTE)));
}

/// Brooklet Hill's fishing spot at (8926, 3334), section 12, tagged 'FS' as the photo spots'
/// is, its records 0x58 bytes (sun_fishing).
#[test]
fn test_a_fishing_spot_is_read_in_its_part_s_zone() {
    let door = warp(10350.0, 2555.0, ROUTE, 0x45, zones::WARP_EDGE);
    let spot = record(zones::FISHING_RECORD, 12, 8926.3, 3333.5, 0x4B3, &[]);
    let other = record(zones::FISHING_RECORD, 12, 7750.1, 3263.3, 0x4B2, &[]);
    let area = zones::area(&event_data(&IndexMap::from([
        (
            zones::WARPS,
            vec![part(vec![(
                door,
                Some(cylinder(10350.0, 2555.0, 70.0, 200.0)),
                Some(zones::WARP_SHAPE),
            )])],
        ),
        (
            zones::FISHING,
            vec![part(vec![(other, None, None), (spot, None, None)])],
        ),
    ])))
    .unwrap();
    let read: Vec<(i64, Option<i64>)> = area.fishing[0]
        .iter()
        .map(|found| (py::round(found.x).unwrap(), found.zone))
        .collect();
    assert_eq!(read, [(7750, Some(ROUTE)), (8926, Some(ROUTE))]);
    let found = SunZones {
        rows: vec![],
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::from([(AREA, area)]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    }
    .record(AREA, zones::FISHING, 8926.3, 3333.5)
    .unwrap();
    assert!(found.is_some_and(|found| found.zone == Some(ROUTE)));
}

/// Brooklet Hill's first spray, model 0x87 under number 701, and another model of the trial's
/// under 703 at its place, whose fish flee (spike 342): both are kept, each by what it is drawn
/// as, and the first found where it stands.
#[test]
fn test_an_area_keeps_every_model_and_finds_one_by_its_place() {
    let door = warp(10350.0, 2555.0, ROUTE, 0x45, zones::WARP_EDGE);

    let model = |x: f64, z: f64, number: i64, drawn: i64| -> Vec<u8> {
        record(
            zones::MODEL_RECORD,
            4,
            x,
            z,
            number,
            &[(zones::MODEL_MODEL, "<I", drawn)],
        )
    };

    let area = zones::area(&event_data(&IndexMap::from([
        (
            zones::WARPS,
            vec![part(vec![(
                door,
                Some(cylinder(10350.0, 2555.0, 70.0, 200.0)),
                Some(zones::WARP_SHAPE),
            )])],
        ),
        (
            zones::MODELS,
            vec![part(vec![
                (model(2940.0, 5190.0, 701, 0x87), None, None),
                (model(2940.0, 5190.0, 703, 0x88), None, None),
            ])],
        ),
    ])))
    .unwrap();
    let kept: Vec<(i64, i64, Option<i64>)> = area.models[0]
        .iter()
        .map(|found| (found.number, found.code, found.zone))
        .collect();
    assert_eq!(kept, [(701, 0x87, Some(ROUTE)), (703, 0x88, Some(ROUTE))]);
    let found = SunZones {
        rows: vec![],
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::from([(AREA, area)]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    }
    .record(AREA, zones::MODELS, 2940.0, 5190.0)
    .unwrap();
    assert!(found.is_some_and(|found| found.code == 0x87));
}

/// Lusamine's room's step on its teleporter's panel, as area 235 has it: work 0x4185 at 2,
/// over a cylinder 50 round and 150 high (`zones.Record.armed`).
#[test]
fn test_a_story_step_keeps_its_range_and_the_work_and_value_that_arm_it() {
    let door = warp(900.0, 1290.0, 0x117, 0x116, zones::WARP_OUT);
    let step = record(
        zones::STEP_RECORD,
        0,
        899.8,
        288.8,
        34803,
        &[
            (zones::STEP_WORK, "<I", 0x4185),
            (zones::STEP_VALUE, "<I", 2),
        ],
    );
    let area = zones::area(&event_data(&IndexMap::from([
        (
            zones::WARPS,
            vec![part(vec![(
                door,
                Some(line(500.0, 1290.0, 1300.0, 1290.0)),
                Some(zones::WARP_SHAPE),
            )])],
        ),
        (
            zones::STEPS,
            vec![part(vec![(
                step,
                Some(cylinder(899.8, 288.8, 50.0, 150.0)),
                Some(zones::STEP_SHAPE),
            )])],
        ),
    ])))
    .unwrap();
    let [found] = &area.steps[0][..] else {
        panic!("{:?}", area.steps[0])
    };
    assert_eq!(
        (found.number, found.zone, found.armed),
        (34803, Some(0x117), Some((0x4185, 2)))
    );
    let shape = found.shape.as_ref().expect("a range");
    for (value, expected) in [
        (shape.west, 849.8),
        (shape.north, 238.8),
        (shape.east, 949.8),
        (shape.south, 338.8),
    ] {
        assert!((value - expected).abs() <= 1e-6 * expected, "{shape:?}");
    }
}

/// Verdant Cavern's last chamber as its events have it, cut down (spike 335): a rock is a model
/// and a `BREAK` action under one number. A rock in the water, which the Sharpedo Jet breaks, is
/// drawn as another model and is a rock too (sun_sharpedo_jet); an action of another type
/// stands at no model, and a `BREAK` under a model of something else is no rock.
#[test]
fn test_a_rock_is_its_action_with_the_model_under_its_number() {
    let door = warp(1656.9, 3460.2, 0x19, 0x18, zones::WARP_OUT);

    let model = |x: f64, z: f64, number: i64, drawn: i64| -> Vec<u8> {
        record(
            zones::MODEL_RECORD,
            4,
            x,
            z,
            number,
            &[(zones::MODEL_MODEL, "<I", drawn)],
        )
    };
    let action = |x: f64, z: f64, number: i64, kind: i64| -> Vec<u8> {
        record(
            zones::ACTION_RECORD,
            5,
            x,
            z,
            number,
            &[(zones::ACTION_TYPE, "<I", kind)],
        )
    };

    let area = zones::area(&event_data(&IndexMap::from([
        (
            zones::WARPS,
            vec![part(vec![(
                door,
                Some(cylinder(1656.9, 3460.2, 70.0, 200.0)),
                Some(zones::WARP_SHAPE),
            )])],
        ),
        (
            zones::MODELS,
            vec![part(vec![
                (model(1650.0, 956.0, 0x259, 0x20), None, None),
                (model(2287.0, 1941.0, 0x1F5, 0xB), None, None),
                (model(2480.0, 1069.8, 0x1F6, 0xC), None, None),
                (model(3102.0, 2659.2, 0x200, 0xD), None, None),
                (model(3300.0, 2700.0, 0x201, 0x20), None, None),
            ])],
        ),
        (
            zones::ACTIONS,
            vec![part(vec![
                (action(2287.0, 1941.0, 0x1F5, zones::BREAK), None, None),
                (action(2480.0, 1069.8, 0x1F6, zones::BREAK), None, None),
                (action(3102.0, 2659.2, 0x200, zones::BREAK), None, None),
                (action(3300.0, 2700.0, 0x201, zones::BREAK), None, None),
                (action(1063.0, 4298.0, 0x191, 0), None, None),
            ])],
        ),
    ])))
    .unwrap();
    let rocks: Vec<(f64, f64, i64, Option<i64>)> = area.rocks[0]
        .iter()
        .map(|rock| (rock.x, rock.z, rock.code, rock.zone))
        .collect();
    // pytest.approx: within a millionth.
    let approx = |value: f64, expected: f64| (value - expected).abs() <= 1e-6 * expected.abs();
    let [first, second, third] = rocks.as_slice() else {
        panic!("three rocks: {rocks:?}");
    };
    assert_eq!(*first, (2287.0, 1941.0, 0xB, Some(0x19)));
    assert!(
        approx(second.0, 2480.0)
            && approx(second.1, 1069.8)
            && (second.2, second.3) == (0xC, Some(0x19)),
        "{second:?}"
    );
    assert!(
        third.0 == 3102.0 && approx(third.1, 2659.2) && (third.2, third.3) == (0xD, Some(0x19)),
        "{third:?}"
    );
}

/// A puzzle as Ten Carat Hill's events have theirs (spike 339), three squares down: 300 a side
/// from the record's place, a boulder in the second across and a hole in the first and at the
/// foot. The section is found by its tag, Sun's fourteenth and not Ultra Sun's.
#[test]
fn test_a_pushing_puzzle_is_its_squares_from_its_record_s_place_found_by_its_tag() {
    let door = warp(1656.9, 3460.2, 0x19, 0x18, zones::WARP_OUT);
    let mut record = [u32le(1), u32le(0xCB), f32s(&[2420.0, 0.0, 3900.0])].concat();
    let squares = 4 + zones::PUSH_RECORD;
    for value in [0, 2, 3, 300, 1, 2, 0, 0, squares, 2, 3, 1, 0, 0, 2] {
        record.extend(u32le(value));
    }
    let area = zones::area(&event_data_tagged(
        &IndexMap::from([
            (
                zones::WARPS,
                vec![part(vec![(
                    door,
                    Some(cylinder(1656.9, 3460.2, 70.0, 200.0)),
                    Some(zones::WARP_SHAPE),
                )])],
            ),
            (9, vec![record]),
        ]),
        &IndexMap::from([(9, zones::PUSHES)]),
    ))
    .unwrap();
    let [puzzle] = area.puzzles.as_slice() else {
        panic!("one puzzle: {:?}", area.puzzles);
    };
    assert_eq!(puzzle.code, 0xCB);
    assert_eq!(puzzle.squares, [[2, 3], [1, 0], [0, 2]]);
    let holes = puzzle.squares_of(zones::HOLE_SQUARE);
    let middles: Vec<(f64, f64)> = holes.iter().map(|&one| puzzle.middle(one)).collect();
    assert_eq!(middles, [(2420.0, 3900.0), (2720.0, 4500.0)]);
    assert_eq!(puzzle.floor(), [(0, 0), (1, 0), (1, 1), (0, 2), (1, 2)]);
    assert_eq!(
        [(2569.0, 3900.0), (2571.0, 3900.0), (2420.0, 4651.0)]
            .map(|(x, z)| puzzle.square(x, z).unwrap()),
        [Some((0, 0)), Some((1, 0)), None]
    );
    // Six cells across from a place that is not on the cells' own lines.
    let mut cells = puzzle.cells((0, 0), 50.0).unwrap();
    cells.sort();
    assert_eq!((cells.len(), cells[0], cells[35]), (36, (45, 75), (50, 80)));
}

/// Ten Carat Hill's cave as its events have it, cut down (spike 339): the line along its
/// shelf's edge, turned towards the shelf, and so down to the southeast. A line of another
/// type, up the edge of a slope, and a rock are no ledge, and neither is a file that is no
/// events.
#[test]
fn test_a_ledge_the_events_draw_a_line_along_is_its_two_ends_and_the_way_down() {
    let action = |x: f64, z: f64, number: i64, kind: i64| -> Vec<u8> {
        let mut data = record(
            zones::ACTION_RECORD,
            5,
            x,
            z,
            number,
            &[(zones::ACTION_TYPE, "<I", kind)],
        );
        let at = zones::ACTION_TURNED as usize;
        data[at..at + 16].copy_from_slice(&f32s(&[0.0, -0.97, 0.0, 0.239]));
        data
    };
    let line = |ends: &[f64]| -> Vec<u8> {
        [u32le(1), u32le(zones::LINE), f32s(ends), f32s(&[200.0])].concat()
    };

    let data = event_data(&IndexMap::from([(
        zones::ACTIONS,
        vec![part(vec![
            (
                action(5048.0, 2681.0, 0x191, zones::LEDGE),
                Some(line(&[5755.0, 77.8, 2309.6, 4340.9, 77.8, 3051.5])),
                Some(zones::ACTION_SHAPE),
            ),
            (
                action(1180.0, 3499.0, 0x195, 2),
                Some(line(&[1237.0, 466.6, 3529.7, 1123.2, 466.6, 3467.3])),
                Some(zones::ACTION_SHAPE),
            ),
            (action(7093.0, 1568.0, 0x1F5, zones::BREAK), None, None),
        ])],
    )]));

    let found = zones::ledge_lines(&data).unwrap();
    let [(one, other, down)] = found[..] else {
        panic!("{found:?}")
    };
    // `pytest.approx`: within a millionth of each.
    let approx = |value: f64, expected: f64| (value - expected).abs() <= 1e-6 * expected.abs();
    assert!(approx(one.0, 5755.0) && approx(one.1, 77.8) && approx(one.2, 2309.6));
    assert!(approx(other.0, 4340.9) && approx(other.1, 77.8) && approx(other.2, 3051.5));
    assert!((down.0 - 0.4646).abs() <= 1e-3 && (down.1 - 0.8855).abs() <= 1e-3);
    assert!(zones::ledge_lines(b"").unwrap().is_empty());
}

#[test]
fn test_a_thing_keeps_the_kind_that_says_it_is_a_sign() {
    let sign = route_1()
        .record(AREA, zones::THINGS, 24588.3, 20168.2)
        .unwrap()
        .unwrap();
    assert!(zones::SIGNS.contains(&sign.kind));
    assert_eq!((sign.code, sign.when, sign.zone), (0xB, None, Some(ROUTE)));
}

/// The Pokémon League's west door, as Sun's area 178 has it: turned 81 degrees from south to
/// east, its range a cylinder 450 round it, and the end of its bridge the place before it.
#[test]
fn test_a_league_door_is_opened_from_where_its_range_ends_before_it() {
    let half = 81.0_f64.to_radians() / 2.0;
    let kind = [(zones::THING_KIND, "<I", zones::CHAMBER_DOOR)];
    let mut door = record(zones::THING_RECORD, 2, 108.3, 1739.4, 703, &kind);
    let turned = zones::THING_TURNED as usize;
    door[turned..turned + 16].copy_from_slice(&f32s(&[0.0, half.sin(), 0.0, half.cos()]));
    let area = zones::area(&event_data(&IndexMap::from([(
        zones::THINGS,
        vec![part(vec![(
            door,
            Some(cylinder(108.3, 1739.4, 450.0, 50.0)),
            Some(zones::THING_SHAPE),
        )])],
    )])))
    .unwrap();
    let [found] = &area.things[0][..] else {
        panic!("{:?}", area.things[0])
    };
    let front = found.front.expect("a place before it");
    assert!(
        (front.0 - 552.8).abs() <= 0.1 && (front.1 - 1809.8).abs() <= 0.1,
        "{front:?}"
    );
}

#[test]
fn test_an_area_built_with_its_warps_and_things_alone_has_no_people() {
    let rom = SunZones {
        rows: vec![0; zones::ZONE_ROW as usize],
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::from([(
            AREA,
            Area {
                warps: vec![],
                things: vec![],
                ..Default::default()
            },
        )]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    assert_eq!(
        rom.record(AREA, zones::PEOPLE, 22197.0, 15793.0).unwrap(),
        None
    );
    assert_eq!(rom.record(1, zones::ITEMS, 0.0, 0.0).unwrap(), None);
}

/// Hano Grand Resort's area: the resort's part has a warp, and the beach's, where the swimmers
/// stand, none. Where two parts lack one, which is which is not known, and both stay of none.
#[test]
fn test_a_part_with_no_warp_is_the_zone_its_area_s_shapes_have_to_spare() {
    let at = |place: f64, zone: Option<i64>| Record {
        x: place,
        z: place,
        zone,
        ..Default::default()
    };
    let area = Area {
        warps: vec![vec![at(0.0, Some(86))], vec![]],
        things: vec![vec![], vec![at(1.0, None)]],
        trainers: vec![vec![], vec![at(2.0, None), at(3.0, None)]],
        ..Default::default()
    };
    let homed = zones::homed(area, &[86, 87]);
    let trainers: Vec<_> = homed.trainers.iter().flatten().map(|r| r.zone).collect();
    assert_eq!(trainers, [Some(87), Some(87)]);
    assert_eq!(homed.things[1][0].zone, Some(87));
    assert_eq!(homed.warps[0][0].zone, Some(86));
    let two = Area {
        warps: vec![vec![], vec![]],
        things: vec![vec![at(1.0, None)], vec![at(1.0, None)]],
        ..Default::default()
    };
    assert_eq!(zones::homed(two.clone(), &[86, 87]), two);
}

/// Area 0's events as they lie, area 1's packed in LZ11, and area 2's first file not events,
/// where the reading stops. The event archive is never read whole: Sun's is 332 MB.
///
/// The Python also had `Rom.read` assert it was never asked for the event archive. A Rust `Rom`
/// cannot be patched, so that guard is not here: `load` reaching the events through `read_part`
/// alone is only read off its source.
#[test]
fn test_the_rom_s_areas_are_read_file_by_file_from_their_events() {
    let events = |zone: i64| -> Vec<u8> {
        let door = warp(100.0, 200.0, zone, 0x25, zones::WARP_DOOR);
        event_data(&IndexMap::from([(
            zones::WARPS,
            vec![part(vec![(
                door,
                Some(cylinder(100.0, 200.0, 70.0, 200.0)),
                Some(zones::WARP_SHAPE),
            )])],
        )]))
    };

    let others = || -> Vec<GarcFile> {
        (0..zones::AREA_FILES - 1)
            .map(|_| GarcFile::from(b"other".as_slice()))
            .collect()
    };
    let mut files: Vec<GarcFile> = vec![events(ROUTE).into()];
    files.extend(others());
    files.push(lz11_literals(&events(TOWN)).into());
    files.extend(others());
    files.push(b"not events".as_slice().into());
    files.extend(others());
    let archive = garc_with(&files, 0x0600);

    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x10) as usize];
    let at = (TOWN * zones::ZONE_ROW + zones::ROW_PLACE) as usize;
    rows[at..at + 2].copy_from_slice(&1u16.to_le_bytes());
    let mut names: Vec<GarcFile> = (0..zones::PLACE_NAMES)
        .map(|_| GarcFile::from(Vec::new()))
        .collect();
    names.push(message_file(&[MessageLine::from("Route 1"), MessageLine::from("Iki Town")]).into());
    names[zones::PLAZA.0 as usize] = message_file(&[MessageLine::from("FESTIVAL PLAZA")]).into();
    let text = garc_with(&names, 0x0600);
    let english = TEXT_ARCHIVES
        .iter()
        .find(|(language, _)| *language == "en")
        .map(|&(_, archive)| archive)
        .unwrap();
    let tmp_path = TmpDir::new();
    let path = tmp_path.path().join("sun.3ds");
    let shapes = zone_shapes(&[
        (ROUTE, 0, &[(0.0, 0.0, 100.0, 100.0)]),
        (6, 0, &[(100.0, 0.0, 200.0, 100.0)]),
    ]);
    let zone_table = garc_with(&[lz11_literals(&rows).into()], 0x0600);
    let shapes = garc_with(&[shapes.into()], 0x0600);
    std::fs::write(
        &path,
        rom_image(
            &[
                (zones::ZONE_TABLE, &zone_table),
                (english, &text),
                (zones::EVENTS, &archive),
                (parts::SHAPES, &shapes),
            ],
            0x1,
        ),
    )
    .unwrap();

    let rom = Rom::new(&path).unwrap();
    let loaded = SunZones::load(&rom, &SunText::load(&rom, "en").unwrap()).unwrap();
    let mut numbers: Vec<i64> = loaded.areas.keys().copied().collect();
    numbers.sort();
    assert_eq!(numbers, vec![0, 1]);
    let door = loaded
        .record(1, zones::WARPS, 100.0, 200.0)
        .unwrap()
        .unwrap();
    assert_eq!((door.zone, door.leads_to), (Some(TOWN), Some(0x25)));
    assert_eq!(loaded.place(TOWN).unwrap(), Some("Iki Town".to_string()));
    assert_eq!(loaded.parts.keys().copied().collect::<Vec<i64>>(), vec![0]);
}

/// A ROM has an event archive for either version of its pair and leaves the other's empty:
/// Moon read Sun's, and had no names, no scenes and no ways (the Moon and Ultra Moon ROMs).
#[test]
fn test_each_version_reads_its_own_event_archive() {
    for (title, kept, empty) in [
        (SUN, zones::EVENTS, zones::MOON_EVENTS),
        (MOON, zones::MOON_EVENTS, zones::EVENTS),
        (ULTRA_MOON, zones::MOON_EVENTS, zones::EVENTS),
    ] {
        let data = event_data(&IndexMap::from([(zones::WARPS, vec![u32le(0)])]));
        let archive = garc_with(&[data.into()], 0x0600);
        let tmp_path = TmpDir::new();
        let path = tmp_path.path().join("game.3ds");
        std::fs::write(&path, rom_image(&[(kept, &archive), (empty, b"")], title)).unwrap();
        let rom = Rom::new(&path).unwrap();
        let files = zones::AreaFiles::of(&rom).unwrap();
        assert_eq!(files.archive, kept, "{title:#x}");
        let events = files.read(0, 0).unwrap().expect("the area's events");
        assert_eq!(&events[..2], zones::ED, "{title:#x}");
    }
}

/// Hau'oli City's Marina: the place names are in pairs, a place and its part, the part's
/// line empty for a place in no parts (spike 330).
#[test]
fn test_a_zone_s_part_is_the_line_after_its_place_s() {
    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x10) as usize];
    let at = (9 * zones::ZONE_ROW + zones::ROW_PLACE) as usize;
    rows[at..at + 2].copy_from_slice(&22u16.to_le_bytes());
    let mut places = vec![String::new(); 24];
    places[22] = "Hau'oli City".to_string();
    places[23] = "Marina".to_string();
    let named = SunZones {
        rows,
        text: SunText::new(IndexMap::from([(zones::PLACE_NAMES, places)])),
        areas: IndexMap::new(),
        plaza: HashSet::new(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    assert_eq!(
        (
            named.place(9).unwrap(),
            named.part(9).unwrap(),
            named.part(0).unwrap()
        ),
        (
            Some("Hau'oli City".to_string()),
            Some("Marina".to_string()),
            None
        )
    );
}

#[test]
fn test_festival_plaza_is_named_by_the_x_menu_s_line_not_its_centre_s_place() {
    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x120) as usize];
    for zone in [0x41, 0x119] {
        let at = (zone * zones::ZONE_ROW + zones::ROW_PLACE) as usize;
        rows[at..at + 2].copy_from_slice(&6u16.to_le_bytes());
    }
    let mut places = vec![String::new(); 10];
    places[6] = "Route 1".to_string();
    let mut menu = vec![String::new(); 10];
    menu[zones::PLAZA.1 as usize] = "FESTIVAL PLAZA".to_string();
    let rom = SunZones {
        rows,
        text: SunText::new(IndexMap::from([
            (zones::PLACE_NAMES, places),
            (zones::PLAZA.0, menu),
        ])),
        areas: IndexMap::new(),
        plaza: HashSet::from([0x119]),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    assert_eq!(
        (rom.place(0x41).unwrap(), rom.place(0x119).unwrap()),
        (
            Some("Route 1".to_string()),
            Some("FESTIVAL PLAZA".to_string())
        )
    );
}
