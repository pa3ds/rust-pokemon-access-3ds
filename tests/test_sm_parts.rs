//! Sun's zone shapes: which zone a place is in, and where two zones of an area meet (ADR-0042).

use std::collections::HashSet;

use indexmap::IndexMap;

use super::fake_rom::{TmpDir, garc_with, lz11_literals, rom_image, zone_shapes};
use crate::core::rom::Rom;
use crate::games::sm::field::parts::{self, AreaParts};

/// A cell, in the world's units, as Sun's field has it.
const C: f64 = 50.0;

fn load(files: Vec<Vec<u8>>) -> IndexMap<i64, AreaParts> {
    let tmp_path = TmpDir::new();
    let path = tmp_path.path().join("sun.3ds");
    let files: Vec<_> = files.into_iter().map(Into::into).collect();
    let archive = garc_with(&files, 0x0600);
    std::fs::write(&path, rom_image(&[(parts::SHAPES, &archive)], 0x1)).unwrap();
    let rom = Rom::new(&path).unwrap();
    parts::load(&rom).unwrap()
}

/// Route 1, two zones side by side, and an area of one zone, which is in no parts; one file
/// packed in LZ11, as Sun's are.
#[test]
fn test_an_area_of_two_zones_says_which_a_place_is_in() {
    let route = zone_shapes(&[
        (0, 0, &[(0.0, 0.0, 10.0 * C, 20.0 * C)]),
        (1, 0, &[(10.0 * C, 0.0, 30.0 * C, 20.0 * C)]),
        (10, 1, &[(0.0, 0.0, 5.0 * C, 5.0 * C)]),
    ]);
    let found = load(vec![lz11_literals(&route)]);
    assert_eq!(found.keys().copied().collect::<Vec<i64>>(), vec![0]);
    let route_1 = &found[&0];
    assert_eq!(route_1.zone_at(5.0 * C, 5.0 * C), Some(0));
    assert_eq!(route_1.zone_at(15.0 * C, 5.0 * C), Some(1));
    assert_eq!(route_1.zone_at(40.0 * C, 5.0 * C), None);
}

/// The line runs north to south at x 10 cells, from z 0 to 4: the zone's own cells at x 10,
/// the other's at x 9, z 0 to 4, and a cell at its end, z 4, the line's corner. A zone shares
/// no line with one it only touches at a corner.
#[test]
fn test_where_two_zones_meet_is_the_cells_either_side_of_their_line() {
    let found = load(vec![zone_shapes(&[
        (0, 0, &[(10.0 * C, 0.0, 20.0 * C, 4.0 * C)]),
        (1, 0, &[(0.0, 0.0, 10.0 * C, 4.0 * C)]),
        (2, 0, &[(20.0 * C, 4.0 * C, 30.0 * C, 8.0 * C)]),
    ])]);
    let lines = found[&0].lines(0, C).unwrap();
    let mut others: Vec<i64> = lines.keys().copied().collect();
    others.sort();
    assert_eq!(others, vec![1]);
    assert_eq!(
        lines[&1]
            .iter()
            .map(|&(mine, _theirs)| mine)
            .collect::<HashSet<_>>(),
        (0..5).map(|z| (10, z)).collect::<HashSet<_>>()
    );
    assert_eq!(
        lines[&1]
            .iter()
            .map(|&(_mine, theirs)| theirs)
            .collect::<HashSet<_>>(),
        (0..5).map(|z| (9, z)).collect::<HashSet<_>>()
    );
    let mut others: Vec<i64> = found[&0].lines(1, C).unwrap().keys().copied().collect();
    others.sort();
    assert_eq!(others, vec![0]);
}
