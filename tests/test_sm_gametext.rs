//! Sun's own words for its field: the line a zone's script shows for a thing, a sign or a person,
//! the people by their trainers, and the doors by the Town Map and the plates (spike 291).

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::games::common::field::things::{FURNITURE_SOURCE, WARP_SOURCE};
use crate::games::common::pawn::{self, CALL, CASETBL, PROC, PUSH_C, RETN, SWITCH, SYSREQ_N};
use crate::games::sm::field::reader::place_of;
use crate::games::sm::field::zones::{self, Area, Record, SunZones};
use crate::games::sm::rom::gametext::{self, Sign};
use crate::games::sm::rom::script;
use crate::games::sm::rom::text::SunText;
use crate::py;

/// A packed push of a constant: the opcode low, the value high.
fn push(value: i64) -> i64 {
    (value & 0xFFFF) << 16 | pawn::PUSH_P_C
}

/// One cell in Pawn's compact encoding, 7 bits a byte, the first byte's 0x40 its sign.
fn compact(cell: i64) -> Vec<u8> {
    let mut value = if cell & 0x80000000 != 0 {
        cell - (1 << 32)
    } else {
        cell
    };
    let mut groups: Vec<i64> = Vec::new();
    loop {
        groups.insert(0, value & 0x7F);
        value >>= 7;
        if (value == 0 && groups[0] & 0x40 == 0) || (value == -1 && groups[0] & 0x40 != 0) {
            break;
        }
    }
    let last = groups.len() - 1;
    groups
        .iter()
        .enumerate()
        .map(|(i, &group)| (if i < last { group | 0x80 } else { group }) as u8)
        .collect()
}

fn le32(values: &[i64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as u32).to_le_bytes())
        .collect()
}

/// A zone's script as Sun's are laid out: case 3 calls a function showing line 5 through a
/// helper of three arguments, case 4 a sign's line 4 through one of one, and case 5 a function
/// whose call comes nowhere near the message window.
fn zone_script() -> Vec<u8> {
    let rel = |at: i64, target: i64| (target - at) & 0xFFFFFFFF;

    #[rustfmt::skip]
    let mut code: Vec<i64> = vec![
        PROC, SYSREQ_N, 0, 0, RETN,                                            // 0x00 shows text
        PROC, push(1), push(0), push(5), push(12), CALL, rel(0x28, 0), RETN,   // 0x14
        PROC, push(4), push(4), CALL, rel(0x40, 0), RETN,                      // 0x34
        PROC, RETN,                                                            // 0x4c shows none
        PROC, push(9), push(4), CALL, rel(0x60, 0x4C), RETN,                   // 0x54
        PROC, SWITCH, rel(0x70, 0xA0),                                         // 0x6c main
        push(0), CALL, rel(0x7C, 0x14),                                        // 0x78 case 3
        push(0), CALL, rel(0x88, 0x34),                                        // 0x84 case 4
        push(0), CALL, rel(0x94, 0x54),                                        // 0x90 case 5
        RETN,                                                                  // 0x9c
    ];
    let table = 0xA0;
    let pairs = [(3, 0x78), (4, 0x84), (5, 0x90)];
    code.extend([CASETBL, pairs.len() as i64, rel(table + 4, 0x9C)]);
    for (index, (value, target)) in pairs.iter().enumerate() {
        let at = table + 4 * (3 + 2 * index as i64);
        code.extend([*value, rel(at, *target)]);
    }
    let cod = 0x40;
    let body: Vec<u8> = code.iter().flat_map(|&cell| compact(cell)).collect();
    // struct.pack("<IHBBHHIIIIIIIIII", ...)
    let mut head: Vec<u8> = Vec::new();
    head.extend((cod + body.len() as u32).to_le_bytes());
    head.extend((pawn::MAGIC as u16).to_le_bytes());
    head.extend([10u8, 10u8]);
    head.extend(0x1Cu16.to_le_bytes());
    head.extend(8u16.to_le_bytes());
    head.extend(le32(&[
        cod as i64,
        cod as i64 + 4 * code.len() as i64,
        0,
        0,
        0x6C,
        0x38,
        0x38,
        0x40,
        0x40,
        0x40,
    ]));
    head.resize(0x38, 0);
    head.extend(le32(&[0, script::MESSAGE]));
    head.extend(body);
    head
}

#[test]
fn test_a_case_shows_the_first_line_passed_to_a_call_that_comes_to_the_message_window() {
    let read = script::ZoneScript::new(&zone_script()).unwrap();
    assert_eq!(read.cases(), HashSet::from([3, 4, 5]));
    assert_eq!(read.line(3, None).unwrap(), Some(5));
    assert_eq!(read.line(4, Some(1)).unwrap(), Some(4));
    assert_eq!(read.line(3, Some(1)).unwrap(), None);
    assert_eq!(read.line(5, None).unwrap(), None);
    assert_eq!(read.line(6, None).unwrap(), None);
}

/// Six helpers each calling the next, the last calling the one that shows text, seven calls
/// in all, past `script.DEPTH`: case 3 hands line 7 to the first, and case 4 line 8 to the
/// last.
fn chained_script() -> Vec<u8> {
    let rel = |at: i64, target: i64| (target - at) & 0xFFFFFFFF;

    let mut code: Vec<i64> = vec![PROC, SYSREQ_N, 0, 0, RETN]; // 0x00 shows text
    let helpers: Vec<i64> = (0..6).map(|k| 0x14 + 0x14 * k).collect();
    for (k, &start) in helpers.iter().enumerate() {
        let next = if k < 5 { helpers[k + 1] } else { 0 };
        code.extend([PROC, push(0), CALL, rel(start + 8, next), RETN]);
    }
    #[rustfmt::skip]
    let cases = [
        PROC, push(7), push(4), CALL, rel(0x98, helpers[0]), RETN,    // 0x8c case 3's
        PROC, push(8), push(4), CALL, rel(0xB0, helpers[5]), RETN,    // 0xa4 case 4's
        PROC, SWITCH, rel(0xC0, 0xE4),                                 // 0xbc main
        push(0), CALL, rel(0xCC, 0x8C),                                // 0xc8 case 3
        push(0), CALL, rel(0xD8, 0xA4),                                // 0xd4 case 4
        RETN,                                                          // 0xe0
    ];
    code.extend(cases);
    let table = 0xE4;
    code.extend([
        CASETBL,
        2,
        rel(table + 4, 0xE0),
        3,
        rel(table + 12, 0xC8),
        4,
        rel(table + 20, 0xD4),
    ]);
    let cod: u32 = 0x40;
    let body: Vec<u8> = code.iter().flat_map(|&cell| compact(cell)).collect();
    // struct.pack("<IHBBHHIIIIIIIIII", ...)
    let mut head: Vec<u8> = Vec::new();
    head.extend((cod + body.len() as u32).to_le_bytes());
    head.extend((pawn::MAGIC as u16).to_le_bytes());
    head.extend([10u8, 10u8]);
    head.extend(0x1Cu16.to_le_bytes());
    head.extend(8u16.to_le_bytes());
    head.extend(le32(&[
        cod as i64,
        cod as i64 + 4 * code.len() as i64,
        0,
        0,
        0xBC,
        0x38,
        0x38,
        0x40,
        0x40,
        0x40,
    ]));
    head.resize(0x38, 0);
    head.extend(le32(&[0, script::MESSAGE]));
    head.extend(body);
    head
}

/// The last helper is met at the bottom of case 3's search, with no call left to follow to
/// the text, and was kept as showing nothing: case 4, calling it straight, showed no line.
#[test]
fn test_a_helper_first_met_too_deep_still_shows_its_line_when_called_nearer() {
    let read = script::ZoneScript::new(&chained_script()).unwrap();
    assert_eq!(read.line(3, None).unwrap(), None);
    assert_eq!(read.line(4, None).unwrap(), Some(8));
}

#[test]
fn test_a_pack_reads_each_zone_s_script_and_none_for_one_it_cannot() {
    let (first, broken) = (zone_script(), b"not a script".to_vec());
    let offsets = [
        16,
        16 + first.len() as i64,
        16 + first.len() as i64 + broken.len() as i64,
    ];
    let mut pack: Vec<u8> = b"ZS".to_vec();
    pack.extend(2u16.to_le_bytes());
    pack.extend(le32(&offsets));
    pack.extend(&first);
    pack.extend(&broken);
    let read = script::scripts(&pack).unwrap();
    assert!(read.len() == 2 && read[1].is_none());
    assert_eq!(read[0].as_ref().unwrap().line(3, None).unwrap(), Some(5));
}

/// Case 300 hands seven numbers to the helper that battles, trainers 2 and 3 first; case 301 calls
/// a function that hands it trainer 4 alone; case 302 calls one that does nothing.
fn battle_script() -> Vec<u8> {
    let rel = |at: i64, target: i64| (target - at) & 0xFFFFFFFF;
    // PROC, the seven pushed last to first, their size, and the call of the helper at 0.
    let handing = |at: i64, one: i64, two: i64| -> Vec<i64> {
        let mut code = vec![PROC];
        code.extend([0, 0, 0, 0, 20, two, one, 28].map(push));
        code.extend([CALL, rel(at + 0x24, 0), RETN]);
        code
    };

    let mut code: Vec<i64> = vec![PROC, SYSREQ_N, 0, 0, RETN]; // 0x00 battles
    code.extend(handing(0x14, 2, 3)); // case 300's
    code.extend(handing(0x44, 4, 0)); // an asker
    #[rustfmt::skip]
    code.extend([
        PROC, push(0), CALL, rel(0x7C, 0x44), RETN,                            // 0x74 case 301's
        PROC, RETN,                                                            // 0x88 no battle
        PROC, SWITCH, rel(0x94, 0xC4),                                         // 0x90 main
    ]);
    for (function, at) in [(0x14, 0x9C), (0x74, 0xA8), (0x88, 0xB4)] {
        code.extend([push(0), CALL, rel(at + 4, function)]);
    }
    code.push(RETN); // 0xc0
    code.extend([CASETBL, 3, rel(0xC8, 0xC0)]);
    code.extend([300, rel(0xD0, 0x9C), 301, rel(0xD8, 0xA8)]);
    code.extend([302, rel(0xE0, 0xB4)]);
    let cod = 0x40;
    let body: Vec<u8> = code.iter().flat_map(|&cell| compact(cell)).collect();
    // struct.pack("<IHBBHHIIIIIIIIII", ...)
    let mut head: Vec<u8> = Vec::new();
    head.extend((cod + body.len() as u32).to_le_bytes());
    head.extend((pawn::MAGIC as u16).to_le_bytes());
    head.extend([10u8, 10u8]);
    head.extend(0x1Cu16.to_le_bytes());
    head.extend(8u16.to_le_bytes());
    head.extend(le32(&[
        cod as i64,
        cod as i64 + 4 * code.len() as i64,
        0,
        0,
        0x90,
        0x38,
        0x38,
        0x40,
        0x40,
        0x40,
    ]));
    head.resize(0x38, 0);
    head.extend(le32(&[0, script::BATTLE]));
    head.extend(body);
    head
}

#[test]
fn test_a_case_battles_as_the_trainers_first_handed_to_what_battles() {
    let read = script::ZoneScript::new(&battle_script()).unwrap();
    assert_eq!(
        [300, 301, 302, 303].map(|case| read.battles(case).unwrap()),
        [
            HashSet::from([2, 3]),
            HashSet::from([4]),
            HashSet::new(),
            HashSet::new()
        ]
    );
    assert_eq!(
        script::battling(&[b"no script".to_vec(), zone_script(), battle_script()]).unwrap(),
        IndexMap::from([(300, HashSet::from([2, 3])), (301, HashSet::from([4]))])
    );
}

/// The swimmers Kylie and Ashlyn battle together, each drawn as their own class; two drawn alike
/// are not told apart; and a look one name is drawn as is that person already.
#[test]
fn test_a_person_whose_script_battles_is_the_trainer_drawn_as_they_are() {
    let person = |number: i64, model: i64, case: i64| Record {
        zone: Some(TOWN),
        code: model,
        number,
        script: case,
        ..Record::default()
    };
    let zones_of = SunZones {
        rows: vec![0; zones::ZONE_ROW as usize],
        areas: IndexMap::from([(
            0,
            Area {
                people: vec![vec![
                    person(1, 0x47, 300),
                    person(2, 0x64, 300),
                    person(3, 0x47, 301),
                    person(4, 0x47, 302),
                    person(5, 0x15, 301),
                ]],
                ..Area::default()
            },
        )]),
        ..doors_rom()
    };
    let strings = |words: &[&str]| -> Vec<String> { words.iter().map(|w| w.to_string()).collect() };
    let names = strings(&["", "Ada", "Kylie", "Ashlyn", "Kiawe", "Rea"]);
    let named = |classes: &[i64]| -> IndexMap<i64, String> {
        let found = gametext::battling_by(
            &[battle_script()],
            &|_number| Ok(None),
            &zones_of,
            classes,
            &strings(&["Swimmer", "Swimmer", "Captain"]),
            &names,
            &[0x47, 0x64, 0x15],
        )
        .unwrap();
        found
            .into_iter()
            .map(|((_zone, number), said)| (number, said))
            .collect()
    };
    assert_eq!(
        named(&[0, 0, 0, 1, 2, 1]),
        IndexMap::from([
            (1, "Swimmer Kylie".to_string()),
            (2, "Swimmer Ashlyn".to_string())
        ])
    );
    assert_eq!(named(&[0, 0, 0, 0, 2, 1]), IndexMap::<i64, String>::new());
}

/// Numbers a tunnel's case hands a helper before the place: read as one, (64, 0) on the ground.
const OTHER: [f64; 4] = [-1.0, 64.0, 500.0, 0.0];

/// A zone's script as the Trainers' School's: each case calls a function of its own handing
/// a helper these numbers, the last pushed first, as Pawn passes them; the helper's code is
/// `helper`, then a return. A case of `native` hands the helper `OTHER` first and then its
/// numbers to the script's one native, whose hash is `named`, as Sun's tunnel does.
fn crossing_script(
    cases: &[(i64, Vec<f64>)],
    helper: &[i64],
    native: &[i64],
    named: i64,
) -> Vec<u8> {
    let rel = |at: i64, target: i64| (target - at) & 0xFFFFFFFF;
    let bits = |number: f64| (number as f32).to_bits() as i64;

    let mut code: Vec<i64> = vec![PROC];
    code.extend(helper);
    code.push(RETN); // 0x00 the helper
    let mut starts: Vec<i64> = Vec::new();
    for (case, numbers) in cases {
        starts.push(4 * code.len() as i64);
        code.push(PROC);
        let first: &[f64] = if native.contains(case) {
            &OTHER
        } else {
            numbers
        };
        for &number in first.iter().rev() {
            code.extend([PUSH_C, bits(number)]);
        }
        code.extend([push(4 * first.len() as i64), CALL]);
        code.push(rel(4 * (code.len() as i64 - 1), 0));
        if native.contains(case) {
            for &number in numbers.iter().rev() {
                code.extend([PUSH_C, bits(number)]);
            }
            code.extend([SYSREQ_N, 0, 4 * numbers.len() as i64]);
        }
        code.push(RETN);
    }
    let main = 4 * code.len() as i64;
    code.extend([PROC, SWITCH, 0]);
    let mut entries: Vec<i64> = Vec::new();
    for &start in &starts {
        entries.push(4 * code.len() as i64);
        code.extend([push(0), CALL]);
        code.push(rel(4 * (code.len() as i64 - 1), start));
    }
    code.push(RETN);
    let table = 4 * code.len() as i64;
    code[(main / 4 + 2) as usize] = rel(main + 4, table);
    code.extend([CASETBL, cases.len() as i64, rel(table + 4, table - 4)]);
    for (index, ((value, _numbers), &entry)) in cases.iter().zip(&entries).enumerate() {
        code.extend([*value, rel(table + 4 * (3 + 2 * index as i64), entry)]);
    }
    let cod = 0x40;
    let body: Vec<u8> = code.iter().flat_map(|&cell| compact(cell)).collect();
    // struct.pack("<IHBBHHIIIIIIIIII", ...)
    let mut head: Vec<u8> = Vec::new();
    head.extend((cod + body.len() as u32).to_le_bytes());
    head.extend((pawn::MAGIC as u16).to_le_bytes());
    head.extend([10u8, 10u8]);
    head.extend(0x1Cu16.to_le_bytes());
    head.extend(8u16.to_le_bytes());
    head.extend(le32(&[
        cod as i64,
        cod as i64 + 4 * code.len() as i64,
        0,
        0,
        main,
        0x38,
        0x38,
        0x40,
        0x40,
        0x40,
    ]));
    head.resize(0x38, 0);
    head.extend(le32(&[0, named]));
    head.extend(body);
    head
}

/// The Trainers' School's fence's two cases, the angle and the place each puts the player, west
/// and east; and a case handing three numbers, no place.
fn school() -> Vec<(i64, Vec<f64>)> {
    vec![
        (12, vec![270.0, 896.1, 0.0, 725.36]),
        (13, vec![90.0, 1215.57, 0.0, 725.36]),
        (14, vec![1.0, 2.0, 3.0]),
    ]
}

const FENCE: (f64, f64) = (1056.0, 724.6);
const REACH: f64 = zones::CROSSING_REACH;

/// `found == pytest.approx(expected)`: within a millionth of each.
fn approx(found: Option<(f64, f64, f64)>, expected: (f64, f64, f64)) -> bool {
    found.is_some_and(|(x, y, z)| {
        [(x, expected.0), (y, expected.1), (z, expected.2)]
            .iter()
            .all(|&(value, expected)| {
                (value - expected).abs() <= f64::max(1e-6 * f64::abs(expected), 1e-12)
            })
    })
}

#[test]
fn test_a_case_handing_an_angle_and_a_place_first_says_where_it_puts_the_player() {
    let read =
        script::ZoneScript::new(&crossing_script(&school(), &[], &[], script::MESSAGE)).unwrap();
    let moved = read.moves_to(12, FENCE, REACH).unwrap();
    assert!(moved.is_some() && approx(moved, (896.1, 0.0, 725.36)));
    assert_eq!(
        read.moves_to(12, (2000.0, 724.6), REACH).unwrap(),
        None,
        "a place far from the thing"
    );
    assert_eq!(read.moves_to(14, FENCE, REACH).unwrap(), None);
    assert_eq!(read.moves_to(15, FENCE, REACH).unwrap(), None);
}

/// Verdant Cavern's tunnel: Sun's case of the end at the top of the east ramp, handing the native
/// the place and an angle, and Ultra Sun's of the other end, handing a helper who is moved and the
/// place.
fn tunnel() -> Vec<(i64, Vec<f64>)> {
    vec![
        (3, vec![3122.35, 440.0, 1107.4, 180.0]),
        (2, vec![-1.0, 3043.56, 440.0, 1492.24]),
    ]
}
const RAMP: (f64, f64) = (3034.4, 1486.0);
const LEDGE: (f64, f64) = (3123.5, 1121.3);

/// Verdant Cavern's tunnel was two objects no way went through, and the den on the terrace
/// past it had none (sun_verdant_cavern_pathfinding_glitch): each end's case hands on the place
/// at the other, after numbers that are no place near it.
#[test]
fn test_a_tunnel_s_end_says_where_it_puts_the_player_handed_to_the_native_or_a_helper() {
    let read =
        script::ZoneScript::new(&crossing_script(&tunnel(), &[], &[3], script::PUT)).unwrap();
    assert!(approx(
        read.moves_to(3, RAMP, REACH).unwrap(),
        (3122.35, 440.0, 1107.4)
    ));
    assert!(approx(
        read.moves_to(2, LEDGE, REACH).unwrap(),
        (3043.56, 440.0, 1492.24)
    ));
    let other =
        script::ZoneScript::new(&crossing_script(&tunnel(), &[], &[3], script::MESSAGE)).unwrap();
    assert_eq!(
        other.moves_to(3, RAMP, REACH).unwrap(),
        None,
        "numbers handed to another native"
    );

    let end = |place: (f64, f64), code: i64| Record {
        x: place.0,
        z: place.1,
        shape: None,
        zone: Some(0x18),
        kind: 0x3C,
        code,
        ..Default::default()
    };
    let area = Area {
        warps: Vec::new(),
        things: vec![vec![end(RAMP, 3), end(LEDGE, 2)]],
        ..Default::default()
    };
    let crossed = zones::crossed(&area, &[Some(read)]).unwrap();
    let [ramp, ledge] = &crossed.things[0][..] else {
        panic!("two records");
    };
    assert_eq!(
        [ramp.crosses.len(), ledge.crosses.len()],
        [1, 1],
        "an end holds its one place"
    );
    assert!(approx(Some(ramp.crosses[0]), (3122.35, 440.0, 1107.4)));
}

/// Hau'oli City's gates of wet paint hand their helper a 1 after the place, and the helper,
/// given it, moves nobody while work 0x4143 holds under 5; the other gates hand a 0, and the
/// Trainers' School's fence no fifth number at all.
#[test]
fn test_a_gate_handing_its_helper_a_fifth_number_opens_once_the_work_the_helper_tests_holds_enough()
{
    let tests = [
        push(0x4143),
        SYSREQ_N,
        0,
        4,
        (5 << 16) | pawn::CONST_P_ALT,
        pawn::JSGEQ,
        8,
    ];
    let school = school();
    let read = script::ZoneScript::new(&crossing_script(
        &[
            (40, vec![0.0, 10301.9, -1000.0, 19497.1, 1.0]),
            (33, vec![0.0, 10300.7, -1000.0, 18747.5, 0.0]),
            school[0].clone(),
        ],
        &tests,
        &[],
        script::MESSAGE,
    ))
    .unwrap();
    assert_eq!(read.opens(40).unwrap(), Some((0x4143, 5)));
    assert!(read.opens(33).unwrap().is_none() && read.opens(12).unwrap().is_none());
    assert!(approx(
        read.moves_to(40, (10301.9, 19397.1), REACH).unwrap(),
        (10301.9, -1000.0, 19497.1)
    ));
}

/// The field lists two things at one place as one, so each of the pair holds where the
/// other puts the player too; a thing of a crossing's kind putting the player further than ten
/// cells is no crossing, nor one of another kind.
#[test]
fn test_both_things_of_a_crossings_pair_carry_both_places() {
    let thing = |x: f64, code: i64, kind: i64| Record {
        x,
        z: 724.6,
        shape: None,
        zone: Some(0x35),
        kind,
        code,
        ..Default::default()
    };
    let area = Area {
        warps: Vec::new(),
        things: vec![vec![
            thing(1056.0, 12, 0x2A),
            thing(1056.0, 13, 0x2A),
            thing(1056.0, 13, 0x15),
            thing(2000.0, 12, 0x2A),
        ]],
        ..Default::default()
    };
    let scripts = [Some(
        script::ZoneScript::new(&crossing_script(&school(), &[], &[], script::MESSAGE)).unwrap(),
    )];
    let read = zones::crossed(&area, &scripts).unwrap();
    let [first, second, sign, far] = &read.things[0][..] else {
        panic!("four records");
    };
    assert_eq!(first.crosses, second.crosses);
    let rounded: Vec<(f64, f64, f64)> = first
        .crosses
        .iter()
        .map(|&(x, y, z)| (py::round_to(x, 2), py::round_to(y, 2), py::round_to(z, 2)))
        .collect();
    assert_eq!(rounded, [(896.1, 0.0, 725.36), (1215.57, 0.0, 725.36)]);
    assert!(sign.crosses.is_empty() && far.crosses.is_empty());
}

const TOWN: i64 = 0x0;
const CITY: i64 = 0x1;
const CENTER: i64 = 0x10;
const HOUSE: i64 = 0x11;
const LIBRARY: i64 = 0x12;
const OTHER_CENTER: i64 = 0x13;
const PLACE_LINES: [&str; 2] = ["Iki Town", "Malie City"];

fn pack_u16(rows: &mut [u8], at: i64, value: i64) {
    rows[at as usize..at as usize + 2].copy_from_slice(&(value as u16).to_le_bytes());
}

/// A town with a Pokémon Center, a house and a library, and a city with a Pokémon Center of
/// the same music, each building's door a record of the town's area.
fn doors_rom() -> SunZones {
    let mut rows = vec![0u8; (zones::ZONE_ROW * 0x20) as usize];
    for (zone, place, kind, music) in [
        (TOWN, 0, zones::OUTDOORS, 1),
        (CITY, 1, zones::OUTDOORS, 2),
        (CENTER, 0, zones::INDOORS, 14),
        (HOUSE, 0, zones::INDOORS, 28),
        (LIBRARY, 0, zones::INDOORS, 51),
        (OTHER_CENTER, 1, zones::INDOORS, 14),
    ] {
        let at = zone * zones::ZONE_ROW;
        pack_u16(&mut rows, at + gametext::ROW_MUSIC, music);
        pack_u16(&mut rows, at + zones::ROW_PLACE, place);
        pack_u16(&mut rows, at + zones::ROW_KIND, kind);
    }

    let door = |x: f64, zone: i64, to: i64| Record {
        x,
        z: 1000.0,
        shape: None,
        zone: Some(zone),
        leads_to: Some(to),
        kind: zones::WARP_DOOR,
        ..Default::default()
    };
    let town = vec![
        door(1000.0, TOWN, CENTER),
        door(3000.0, TOWN, HOUSE),
        door(5000.0, TOWN, LIBRARY),
    ];
    let city = vec![door(2000.0, CITY, OTHER_CENTER)];
    SunZones {
        rows,
        text: SunText::new(IndexMap::from([(
            zones::PLACE_NAMES,
            PLACE_LINES.iter().map(|line| line.to_string()).collect(),
        )])),
        areas: IndexMap::from([
            (
                0,
                Area {
                    warps: vec![town],
                    things: vec![],
                    ..Default::default()
                },
            ),
            (
                1,
                Area {
                    warps: vec![city],
                    things: vec![],
                    ..Default::default()
                },
            ),
        ]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    }
}

/// Town Map records of (zone, how it is marked, x, z, facility line).
fn town_map(records: &[(i64, i64, i64, i64, i64)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for &(zone, marked, x, z, line) in records {
        let mut record = vec![0u8; gametext::TOWN_MAP_RECORD as usize];
        record[..20].copy_from_slice(&le32(&[0, zone, marked, x, z]));
        pack_u16(&mut record, gametext::TOWN_MAP_LINE, line);
        out.extend(record);
    }
    out
}

fn plate_at(x: f64, z: f64) -> Record {
    Record {
        x,
        z,
        shape: None,
        zone: Some(TOWN),
        kind: gametext::PLATE,
        ..Default::default()
    }
}

/// The town's Center by its mark on the door, the city's by the music both share and both
/// towns list, the library by its plate six cells off, and the house by a plate that says only
/// its name, a door sign. A description on the map names no door.
#[test]
fn test_doors_are_named_by_the_town_map_s_mark_its_kind_and_the_plate_beside_them() {
    let mut facilities: Vec<String> = vec![String::new(); 30];
    facilities.push("A route of\nmany trainers.".to_string());
    facilities[20] = "Pokémon Center".to_string();
    let rom = doors_rom();
    let marks = town_map(&[
        (TOWN, gametext::MARKED_CENTER, 1000, 1000, 20),
        (CITY, gametext::MARKED_FACILITY, 0, 0, 20),
        (TOWN, gametext::MARKED_FACILITY, 3000, 1000, 30),
    ]);
    let plate = plate_at(5000.0, 1300.0);
    let small = plate_at(3000.0, 1100.0);
    let route = plate_at(1000.0, 1100.0);
    let signs = [
        Sign {
            area: 0,
            record: plate,
            said: "Malie Library\n“Read it all!”".to_string(),
        },
        Sign {
            area: 0,
            record: small,
            said: "Old House".to_string(),
        },
        Sign {
            area: 0,
            record: route,
            said: "Iki Town".to_string(),
        },
    ];
    let (named, door_signs) = gametext::doors(&rom, &marks, &facilities, &signs).unwrap();

    let door = |x: f64, zone: i64| -> Option<&str> {
        named
            .get(&(zone, place_of(WARP_SOURCE, x, 1000.0).unwrap()))
            .map(String::as_str)
    };
    assert_eq!(door(1000.0, TOWN), Some("Pokémon Center"));
    assert_eq!(door(2000.0, CITY), Some("Pokémon Center"));
    assert_eq!(door(5000.0, TOWN), Some("Malie Library"));
    assert_eq!(door(3000.0, TOWN), Some("Old House"));
    assert_eq!(
        door_signs,
        HashSet::from([(TOWN, place_of(FURNITURE_SOURCE, 3000.0, 1100.0).unwrap())])
    );
}

#[test]
fn test_a_mark_far_from_every_door_names_none() {
    let rom = doors_rom();
    let marks = town_map(&[(TOWN, gametext::MARKED_FACILITY, 2000, 1000, 20)]);
    let mut facilities: Vec<String> = vec![String::new(); 20];
    facilities.push("Pokémon Center".to_string());
    let (named, _signs) = gametext::doors(&rom, &marks, &facilities, &[]).unwrap();
    assert!(!named.contains_key(&(TOWN, place_of(WARP_SOURCE, 1000.0, 1000.0).unwrap())));
    assert!(!named.contains_key(&(TOWN, place_of(WARP_SOURCE, 3000.0, 1000.0).unwrap())));
}

/// Hau'oli City's Shopping Mall is walked into where no door is, and the Town Map marks it in
/// no zone, 1.3 cells from its entrance, as Ultra Sun marks every facility: listed "path" with
/// no name, the one way a player could not walk through led nobody knew where
/// (sun_parts_glitch). A cave's mouth nearer the mark is no building, and with no town of the
/// mark's island on the map it names nothing.
#[test]
fn test_a_facility_of_no_zone_names_the_opening_into_a_room_its_mark_is_at() {
    let (mall, cave) = (0x14, 0x15);
    let base = doors_rom();
    let mut rows = base.rows.clone();
    for (zone, kind) in [(mall, zones::INDOORS), (cave, zones::ENCLOSED)] {
        pack_u16(&mut rows, zone * zones::ZONE_ROW + zones::ROW_KIND, kind);
    }

    let opening = |x: f64, to: i64| Record {
        x,
        z: 1000.0,
        shape: None,
        zone: Some(TOWN),
        leads_to: Some(to),
        kind: zones::WARP_OPENING,
        ..Default::default()
    };
    let mut town = base.areas[&0].warps[0].clone();
    town.extend([opening(7000.0, mall), opening(7100.0, cave)]);
    let mut areas = base.areas.clone();
    areas.insert(
        0,
        Area {
            warps: vec![town],
            things: vec![],
            ..Default::default()
        },
    );
    let rom = SunZones {
        rows,
        areas,
        ..base
    };
    let mut facilities: Vec<String> = vec![String::new(); 21];
    facilities.extend(["Battle Buffet".to_string(), "Shopping Mall".to_string()]);
    let loose = (gametext::NO_ZONE, 0x11, 7060, 1000, 22);
    let (named, _signs) = gametext::doors(
        &rom,
        &town_map(&[(TOWN, gametext::MARKED_FACILITY, 0, 0, 21), loose]),
        &facilities,
        &[],
    )
    .unwrap();
    assert_eq!(
        named[&(TOWN, place_of(WARP_SOURCE, 7000.0, 1000.0).unwrap())],
        "Shopping Mall"
    );
    assert!(!named.contains_key(&(TOWN, place_of(WARP_SOURCE, 7100.0, 1000.0).unwrap())));
    let (named, _signs) = gametext::doors(&rom, &town_map(&[loose]), &facilities, &[]).unwrap();
    assert!(named.is_empty());
}

/// Mount Hokulani's Pokémon Center was said "door" where every other was named
/// (sun/mislabeled_pokemon_center): the zone table counts the mountain a cave's ground, and the
/// Town Map lists its Center under Route 10, so the mountain lists no facility. A door into a
/// room from a cave's ground is a building's, and a place listing none says nothing of a kind;
/// a cave's mouth into another cave is no building.
#[test]
fn test_a_mountain_s_pokemon_center_is_one_by_its_kind_though_the_mountain_lists_none() {
    let (mountain, center, tunnel) = (0x14, 0x15, 0x16);
    let base = doors_rom();
    let mut rows = base.rows.clone();
    for (zone, kind, music) in [
        (mountain, zones::ENCLOSED, 3),
        (center, zones::INDOORS, 14),
        (tunnel, zones::ENCLOSED, 4),
    ] {
        let at = zone * zones::ZONE_ROW;
        pack_u16(&mut rows, at + gametext::ROW_MUSIC, music);
        pack_u16(&mut rows, at + zones::ROW_PLACE, 2);
        pack_u16(&mut rows, at + zones::ROW_KIND, kind);
    }

    let door = |x: f64, to: i64| Record {
        x,
        z: 1000.0,
        shape: None,
        zone: Some(mountain),
        leads_to: Some(to),
        kind: zones::WARP_DOOR,
        ..Default::default()
    };
    let mut areas = base.areas.clone();
    areas.insert(
        2,
        Area {
            warps: vec![vec![door(9000.0, center), door(9500.0, tunnel)]],
            things: vec![],
            ..Default::default()
        },
    );
    let rom = SunZones {
        rows,
        areas,
        ..base
    };
    let marks = town_map(&[
        (TOWN, gametext::MARKED_CENTER, 1000, 1000, 20),
        (CITY, gametext::MARKED_FACILITY, 0, 0, 20),
    ]);
    let mut facilities: Vec<String> = vec![String::new(); 20];
    facilities.push("Pokémon Center".to_string());
    let (named, _signs) = gametext::doors(&rom, &marks, &facilities, &[]).unwrap();
    let at = |x: f64| (mountain, place_of(WARP_SOURCE, x, 1000.0).unwrap());
    assert_eq!(named[&at(9000.0)], "Pokémon Center");
    assert!(!named.contains_key(&at(9500.0)));
}

#[test]
fn test_a_model_trainers_of_one_class_stand_as_is_that_class_and_each_trainer_their_own() {
    let trainer = |number: i64, model: i64, record: i64| Record {
        x: 0.0,
        z: 0.0,
        shape: None,
        zone: Some(TOWN),
        kind: number,
        code: model,
        number: record,
        ..Default::default()
    };

    let rom = SunZones {
        rows: vec![0u8; zones::ZONE_ROW as usize],
        text: SunText::new(IndexMap::new()),
        areas: IndexMap::from([(
            0,
            Area {
                warps: vec![],
                things: vec![],
                trainers: vec![vec![
                    trainer(25, 0x43, 0x66),
                    trainer(26, 0x43, 0x67),
                    trainer(1, 0x44, 0x65),
                ]],
                ..Default::default()
            },
        )]),
        plaza: Default::default(),
        parts: IndexMap::new(),
        castle: Default::default(),
        ultra: false,
    };
    let classes: Vec<String> = ["", "", "Youngster", "Lass"]
        .iter()
        .map(|class| class.to_string())
        .collect();
    let mut names: Vec<String> = vec![String::new(); 30];
    names[1] = "Madison".to_string();
    names[25] = "Jimmy".to_string();
    names[26] = "Kevin".to_string();
    let mut trainers: Vec<i64> = vec![0; 30];
    trainers[1] = 3;
    trainers[25] = 2;
    trainers[26] = 2;
    let (sprites, own) = gametext::people(&rom, &trainers, &classes, &names, &[-1; 4]);
    assert_eq!(sprites, IndexMap::from([(0x43, "Youngster".to_string())]));
    assert_eq!(
        own,
        IndexMap::from([
            ((TOWN, 0x66), "Youngster Jimmy".to_string()),
            ((TOWN, 0x67), "Youngster Kevin".to_string()),
            ((TOWN, 0x65), "Lass Madison".to_string()),
        ])
    );
}

#[test]
fn test_a_model_is_what_every_trainer_of_the_classes_drawn_as_it_is() {
    let classes: Vec<String> = [
        "Pokémon Trainer",
        "Youngster",
        "Pokémon Trainer",
        "Island Kahuna",
        "Elite Four",
        "Trial Guide",
        "Captain",
        "Pokémon Trainer",
        "Aether Foundation",
        "Team Skull",
        "Lass",
        "Beauty",
        "Janitor",
        "Flareon User",
        "Pokémon Trainer",
        "Captain",
    ]
    .iter()
    .map(|class| class.to_string())
    .collect();
    let models = [
        0x02, 0x43, 0x04, 0x1B, 0x1B, 0x6B, 0x127, 0x127, 0x0B, 0x13, 0x50, 0x50, 0x62, 0x62, 0x1A,
        0x1A,
    ];
    let people = [
        ("", 0),
        ("Jimmy", 1),
        ("Kevin", 1),
        ("Hau", 2),
        ("Hau", 2),
        ("Hala", 3),
        ("Hala", 4),
        ("Hala", 4),
        ("Ben", 5),
        ("Ilima", 6),
        ("Ilima", 6),
        ("●●●", 6),
        ("", 6),
        ("", 7),
        ("", 8),
        ("", 8),
        ("Grunt", 9),
        ("Grunt", 9),
        ("", 9),
        ("Audrey", 10),
        ("Jess", 11),
        ("Melvin", 12),
        ("Shawn", 12),
        ("Chad", 13),
        ("", 15),
        ("", 15),
    ];
    let names: Vec<String> = people.iter().map(|(name, _)| name.to_string()).collect();
    let trainers: Vec<i64> = people.iter().map(|&(_, kind)| kind).collect();
    let sprites = gametext::drawn(&trainers, &classes, &names, &models);
    assert_eq!(
        sprites,
        IndexMap::from([
            (0x43, "Youngster".to_string()),
            (0x04, "Pokémon Trainer Hau".to_string()),
            (0x1B, "Hala".to_string()),
            (0x127, "Captain Ilima".to_string()),
            (0x0B, "Aether Foundation".to_string()),
            (0x13, "Team Skull Grunt".to_string()),
            (0x62, "Janitor".to_string()),
        ])
    );
}

/// A sentence names nothing: "It's Cosmog's bed..." in Kukui's lab is an object. A board's
/// first line over its slogan is its name, and so is a board of one line that nothing closes.
#[test]
fn test_a_thing_that_is_no_sign_is_named_only_as_a_board() {
    let board = gametext::board;
    assert_eq!(
        board(Some("Hau'oli Police Station\n“Keep our roads safe!”")).as_deref(),
        Some("Hau'oli Police Station")
    );
    assert_eq!(
        board(Some("Burnet Building")).as_deref(),
        Some("Burnet Building")
    );
    assert_eq!(board(Some("It's all Meowth's favorite Berries!")), None);
    assert_eq!(
        board(Some(
            "It's Cosmog's bed... It looks like Rockruff has chewed on it."
        )),
        None
    );
    assert_eq!(
        board(Some(
            "It's a cute stuffed doll that looks like Pikachu,\nthe Mouse Pokémon!"
        )),
        None
    );
    assert_eq!(board(None), None);
}

#[test]
fn test_a_thing_is_named_by_its_first_sentence_or_a_board_by_its_first_line() {
    let sentence = |said: &str| gametext::sentence(Some(said));
    assert_eq!(
        sentence(
            "It's a cute stuffed doll that looks like Pikachu,\nthe Mouse Pokémon!\n\
             It looks soft."
        )
        .as_deref(),
        Some("It's a cute stuffed doll that looks like Pikachu, the Mouse Pokémon!")
    );
    assert_eq!(
        sentence("Lush Jungle\n\u{201c}A treasure trove!\u{201d}").as_deref(),
        Some("Lush Jungle")
    );
    let stop = "\u{ff01}";
    assert_eq!(
        sentence(&format!(
            "ねずみポケモン ピカチュウの ぬいぐるみだ{stop}\nかわいい"
        )),
        Some(format!("ねずみポケモン ピカチュウの ぬいぐるみだ{stop}"))
    );
    assert_eq!(
        sentence("It's Meowth's bed.").as_deref(),
        Some("It's Meowth's bed")
    );
    assert_eq!(
        sentence("It's Cosmog's bed...").as_deref(),
        Some("It's Cosmog's bed...")
    );
    assert_eq!(sentence("..."), None);
    assert_eq!(sentence("\u{2019}s House"), None);
    assert_eq!(sentence(&("A".repeat(120) + ".")), None);
}
