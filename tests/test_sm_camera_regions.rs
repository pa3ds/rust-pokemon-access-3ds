//! Where Sun's camera looks, out of an area's camera regions (`sm.field.camera_regions`).

use std::collections::HashMap;

use indexmap::IndexMap;

use crate::games::sm::field::camera_regions::{self, BLEND, FOLLOW, Regions, SINE, View};
use crate::games::sm::field::walls;
use crate::games::sm::field::zones::{self, SunZones};
use crate::games::sm::rom::text::SunText;
use crate::py::{self, Kind, Result};

fn f32s(values: &[f64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect()
}

fn u32s(values: &[i64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as u32).to_le_bytes())
        .collect()
}

fn ljust(mut data: Vec<u8>, size: i64) -> Vec<u8> {
    if data.len() < size as usize {
        data.resize(size as usize, 0);
    }
    data
}

/// A camera's parameters and its default flag: offset, rotation, field of view, distance.
fn camera(yaw: f64, default: bool) -> Vec<u8> {
    [
        f32s(&[0.0, 0.0, 0.0, -20.0, yaw, 0.0, 30.0, 500.0]),
        u32s(&[default as i64]),
    ]
    .concat()
}

/// `follow(yaw, priority, work, value, default)`.
fn follow_with(yaw: f64, priority: i64, work: i64, value: i64, default: bool) -> Vec<u8> {
    let record = [
        u32s(&[FOLLOW, 15, priority, work, value]),
        camera(yaw, default),
    ]
    .concat();
    ljust(record, camera_regions::SIZES[0])
}

/// `follow(yaw)`.
fn follow(yaw: f64) -> Vec<u8> {
    follow_with(yaw, 0, 0, 0, false)
}

fn blend(yaw: f64, to: f64, ease: i64) -> Vec<u8> {
    let record = [
        u32s(&[BLEND, 25, 0, 0, 0]),
        camera(yaw, false),
        camera(to, false),
        u32s(&[ease]),
    ]
    .concat();
    ljust(record, camera_regions::SIZES[1])
}

fn table(follows: &[Vec<u8>], blends: &[Vec<u8>]) -> Vec<u8> {
    [
        u32s(&[
            1,
            (follows.len() + blends.len()) as i64,
            follows.len() as i64,
            blends.len() as i64,
            0,
            0,
            0,
        ]),
        follows.concat(),
        blends.concat(),
    ]
    .concat()
}

fn circles(found: &[(f64, f64, f64, i64, f64)]) -> Vec<u8> {
    let mut data = u32s(&[0, 0, found.len() as i64]);
    for &(x, z, radius, region, inner) in found {
        data.extend(f32s(&[x, 0.0, z, radius]));
        data.extend(u32s(&[region]));
        data.extend(f32s(&[inner]));
    }
    data
}

type Corner = (f64, f64, f64);

fn mesh(found: &[([Corner; 3], i64, (u8, u8, u8))]) -> Vec<u8> {
    let mut data = walls::MESH.to_vec();
    data.extend(u32s(&[found.len() as i64]));
    for &(corners, region, weights) in found {
        for (x, y, z) in corners {
            data.extend(f32s(&[x, y, z, 1.0]));
        }
        data.extend(f32s(&[0.0, 1.0, 0.0, 0.0]));
        data.extend((region as i32).to_le_bytes());
        data.extend([weights.0, weights.1, weights.2, 0]);
    }
    data
}

/// A 'BG' pack of the sections, a fourth left empty.
fn area(sections: &[Vec<u8>]) -> Vec<u8> {
    let mut parts: Vec<Vec<u8>> = sections.to_vec();
    parts.push(Vec::new());
    let mut offsets: Vec<i64> = Vec::new();
    let mut at = 4 + 4 * (parts.len() as i64 + 1);
    for part in &parts {
        offsets.push(at);
        at += part.len() as i64;
    }
    offsets.push(at);
    let mut data = b"BG".to_vec();
    data.extend((parts.len() as u16).to_le_bytes());
    data.extend(u32s(&offsets));
    data.extend(parts.concat());
    data
}

fn no_works(_work: i64) -> Result<Option<i64>> {
    Ok(Some(0))
}

fn degrees(angle: Option<f64>) -> Option<f64> {
    angle.map(|angle| py::round_to(angle.to_degrees(), 1))
}

/// The zones' default: a yaw of 0, which looks north, an angle of 180 degrees.
fn north() -> View {
    View::new(FOLLOW, 0, 0, 0, Some(0.0))
}

/// Route 1's zone line: record 7's yaw of 22.8 is the -157.2 degrees the camera read there.
#[test]
fn test_a_region_s_yaw_is_turned_half_round_into_the_angle_up_walks() {
    let regions = Regions::parse(&area(&[
        table(&[follow(22.8)], &[]),
        circles(&[(100.0, 100.0, 50.0, 0, 0.0)]),
        mesh(&[]),
    ]))
    .unwrap();
    assert_eq!(
        degrees(
            regions
                .angle(110.0, 90.0, None, &no_works, Some(&north()))
                .unwrap()
        ),
        Some(-157.2)
    );
}

/// East of the tower's middle up walks north, north of it west, west of it south and south
/// of it east, as an angle of the pad's: half round for north.
#[test]
fn test_up_climbs_megalo_tower_along_its_circle() {
    let middle = camera_regions::MIDDLE;
    let angles = [(900.0, 0.0), (0.0, -900.0), (-900.0, 0.0), (0.0, 900.0)]
        .map(|(x, z)| degrees(camera_regions::circling(middle + x, middle + z).ok()));
    assert_eq!(angles, [Some(180.0), Some(-90.0), Some(0.0), Some(90.0)]);
}

#[test]
fn test_under_no_region_the_zone_s_default_holds() {
    let regions = Regions::parse(&area(&[
        table(&[follow(22.8)], &[]),
        circles(&[(100.0, 100.0, 50.0, 0, 0.0)]),
        mesh(&[]),
    ]))
    .unwrap();
    assert_eq!(
        degrees(
            regions
                .angle(500.0, 500.0, None, &no_works, Some(&north()))
                .unwrap()
        ),
        Some(180.0)
    );
    assert_eq!(
        regions.angle(500.0, 500.0, None, &no_works, None).unwrap(),
        None
    );
}

#[test]
fn test_the_highest_priority_wins_and_a_tie_goes_to_the_nearest_height() {
    let corners = [(0.0, 0.0, 0.0), (200.0, 0.0, 0.0), (0.0, 0.0, 200.0)];
    let high = [(0.0, 80.0, 0.0), (200.0, 80.0, 0.0), (0.0, 80.0, 200.0)];
    let regions = Regions::parse(&area(&[
        table(
            &[
                follow(10.0),
                follow_with(20.0, 5, 0, 0, false),
                follow_with(30.0, 5, 0, 0, false),
            ],
            &[],
        ),
        circles(&[]),
        mesh(&[
            (corners, 0, (0, 0, 0)),
            (corners, 1, (0, 0, 0)),
            (high, 2, (0, 0, 0)),
        ]),
    ]))
    .unwrap();
    assert_eq!(
        degrees(
            regions
                .angle(20.0, 20.0, Some(0.0), &no_works, Some(&north()))
                .unwrap()
        ),
        Some(-160.0)
    );
    assert_eq!(
        degrees(
            regions
                .angle(20.0, 20.0, Some(75.0), &no_works, Some(&north()))
                .unwrap()
        ),
        Some(-150.0)
    );
}

/// Hau'oli's record 11 blends a yaw of 60 into 77.3 with a sine: -120 degrees at its weight
/// of 0, where the player walked the city's street.
#[test]
fn test_a_blend_eases_by_the_weight_where_the_player_stands() {
    let corners = [(0.0, 0.0, 0.0), (100.0, 0.0, 0.0), (0.0, 0.0, 100.0)];
    let regions = Regions::parse(&area(&[
        table(&[], &[blend(60.0, 80.0, SINE)]),
        circles(&[]),
        mesh(&[(corners, 0, (0, 255, 0))]),
    ]))
    .unwrap();
    for (x, expected) in [(0.0, -120.0), (100.0, -100.0), (50.0, -110.0)] {
        assert_eq!(
            degrees(
                regions
                    .angle(x, 0.0, None, &no_works, Some(&north()))
                    .unwrap()
            ),
            Some(expected),
            "at {x}"
        );
    }
}

#[test]
fn test_a_circle_weighs_from_its_inner_ratio_out() {
    let regions = Regions::parse(&area(&[
        table(&[], &[blend(0.0, 40.0, camera_regions::EVEN)]),
        circles(&[(0.0, 0.0, 100.0, 0, 0.5)]),
        mesh(&[]),
    ]))
    .unwrap();
    assert_eq!(
        degrees(
            regions
                .angle(40.0, 0.0, None, &no_works, Some(&north()))
                .unwrap()
        ),
        Some(180.0)
    );
    assert_eq!(
        degrees(
            regions
                .angle(75.0, 0.0, None, &no_works, Some(&north()))
                .unwrap()
        ),
        Some(-160.0)
    );
}

/// Route 1's regions on work 0x40a8 = 2, which the movie's save holds at 0 (spike 325).
#[test]
fn test_a_region_on_an_event_work_counts_only_while_it_holds_its_value() {
    let regions = Regions::parse(&area(&[
        table(&[follow(22.8), follow_with(0.6, 9, 0x40A8, 2, false)], &[]),
        circles(&[(0.0, 0.0, 100.0, 0, 0.0), (0.0, 0.0, 100.0, 1, 0.0)]),
        mesh(&[]),
    ]))
    .unwrap();
    assert_eq!(
        degrees(
            regions
                .angle(0.0, 0.0, None, &no_works, Some(&north()))
                .unwrap()
        ),
        Some(-157.2)
    );
    let held = HashMap::from([(0x40A8, 2)]);
    let works = |work: i64| -> Result<Option<i64>> { Ok(held.get(&work).copied()) };
    assert_eq!(
        degrees(
            regions
                .angle(0.0, 0.0, None, &works, Some(&north()))
                .unwrap()
        ),
        Some(-179.4)
    );
    assert_eq!(
        regions
            .angle(0.0, 0.0, None, &|_work| Ok(None), Some(&north()))
            .unwrap(),
        None
    );
}

#[test]
fn test_a_record_may_say_the_zone_s_default_instead_of_a_yaw_of_its_own() {
    let regions = Regions::parse(&area(&[
        table(&[follow_with(22.8, 0, 0, 0, true)], &[]),
        circles(&[(0.0, 0.0, 100.0, 0, 0.0)]),
        mesh(&[]),
    ]))
    .unwrap();
    let default = View::new(FOLLOW, 0, 0, 0, Some(45.0));
    assert_eq!(
        degrees(
            regions
                .angle(0.0, 0.0, None, &no_works, Some(&default))
                .unwrap()
        ),
        Some(-135.0)
    );
}

#[test]
fn test_a_zone_s_default_is_its_row_s_index_into_the_table() {
    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x28) as usize];
    rows[(0x27 * zones::ZONE_ROW + camera_regions::ROW_DEFAULT) as usize] = 0;
    rows[(8 * zones::ZONE_ROW + camera_regions::ROW_DEFAULT) as usize] = 1;
    rows[(9 * zones::ZONE_ROW + camera_regions::ROW_DEFAULT) as usize] = 2;
    let table_of = SunZones {
        rows,
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::new(),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    let defaults = camera_regions::views(&table(&[follow(0.0), follow(5.0)], &[])).unwrap();

    let default = |zone: i64| -> Option<View> {
        camera_regions::default_of(
            table_of.row(zone, camera_regions::ROW_DEFAULT, 1),
            &defaults,
        )
    };

    assert_eq!(default(8), Some(defaults[1].clone()));
    assert_eq!(default(0x27), Some(defaults[0].clone()));
    assert_eq!(default(9), None);
    assert_eq!(default(0x400), None);
}

#[test]
fn test_a_file_that_is_not_a_camera_file_is_a_rom_error() {
    let mut data = b"ED".to_vec();
    data.extend([0u8; 30]);
    let error = Regions::parse(&data).unwrap_err();
    assert!(error.is(Kind::RomError));
}
