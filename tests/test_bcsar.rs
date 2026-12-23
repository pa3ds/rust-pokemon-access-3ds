//! A sound archive that keeps no names, as Sun's: its sounds go by their sequences' own labels
//! (`core.bcsar`).

use indexmap::IndexMap;

use super::fake_rom::{TmpDir, rom_image};
use crate::core::bcsar::{self, Archive};
use crate::core::rom::{NONE, Rom};

const INFO_AT: i64 = 0x100;
const FILE_AT: i64 = 0x400;

/// `struct.pack("<I...", *values)`.
fn words(values: &[i64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as u32).to_le_bytes())
        .collect()
}

/// A sequence with nothing to play, and its labels.
fn cseq(labels: &[&str]) -> Vec<u8> {
    let entries: Vec<Vec<u8>> = labels
        .iter()
        .map(|label| {
            let mut entry = words(&[0x1F00, 0, label.len() as i64]);
            entry.extend(label.as_bytes());
            entry.extend([0; 4]);
            entry
        })
        .collect();
    let mut at = 4 + 8 * entries.len() as i64;
    let mut out = vec![0; 0x24];
    out.extend(words(&[0x28]));
    out.extend(b"LABL\0\0\0\0");
    out.extend(words(&[entries.len() as i64]));
    for entry in &entries {
        out.extend(words(&[0x5100, at]));
        at += entry.len() as i64;
    }
    out.extend(entries.concat());
    out
}

fn table(records: &[Vec<u8>]) -> Vec<u8> {
    let mut at = 4 + 8 * records.len() as i64;
    let mut out = words(&[records.len() as i64]);
    for record in records {
        out.extend(words(&[0, at]));
        at += record.len() as i64;
    }
    out.extend(records.concat());
    out
}

/// An archive of `sounds`, each its kind and its file, with its names' block missing.
fn archive(sounds: &[(i64, Vec<u8>)]) -> Vec<u8> {
    let mut start = 0;
    let (mut played, mut files) = (Vec::new(), Vec::new());
    for (i, (kind, file)) in sounds.iter().enumerate() {
        played.push(words(&[i as i64, 0, 0, *kind]));
        files.push(words(&[0, 8, 0, start, file.len() as i64]));
        start += file.len() as i64;
    }
    let (played, files) = (table(&played), table(&files));
    let mut info = vec![0; 8];
    let mut tables = vec![
        (bcsar::SOUNDS, 64),
        (bcsar::FILES, 64 + played.len() as i64),
    ];
    tables.resize(8, (0, 0));
    for (kind, at) in tables {
        info.extend(words(&[kind, at])); // the kind's halfword and a 0 are the one word
    }
    info.extend(played);
    info.extend(files);
    let mut out = b"CSAR".to_vec();
    out.extend([0; 12]);
    out.extend(words(&[3]));
    for (kind, at, size) in [
        (bcsar::STRG, NONE, NONE),
        (bcsar::INFO, INFO_AT, info.len() as i64),
        (bcsar::FILE, FILE_AT, 0),
    ] {
        out.extend(words(&[kind, at, size]));
    }
    out.resize(INFO_AT as usize, 0);
    out.extend(info);
    out.resize(FILE_AT as usize + 8, 0);
    for (_, file) in sounds {
        out.extend(file);
    }
    out
}

/// Python's archive is read out of a stand-in with its `read_part`; here it is in a small ROM.
#[test]
fn test_without_its_names_a_sound_goes_by_its_sequence_s_labels_the_first_to_have_one() {
    let data = archive(&[
        (0x2201, b"a music stream's file, no sequence".to_vec()),
        (bcsar::SEQUENCE, cseq(&["SE_CATCH"])),
        (bcsar::SEQUENCE, cseq(&["DELAY_L", "ROTOM_WAKE_L"])),
        (bcsar::SEQUENCE, cseq(&["DELAY_L", "SE_CATCH"])),
    ]);
    let folder = TmpDir::new();
    let path = folder.path().join("sun.3ds");
    std::fs::write(
        &path,
        rom_image(&[("sound.bcsar", &data)], 0x0004000000164800),
    )
    .unwrap();
    let rom = Rom::new(&path).unwrap();
    let names = Archive::new(&rom, "sound.bcsar").unwrap().names().unwrap();
    assert_eq!(
        names,
        IndexMap::from([
            ("SE_CATCH".to_string(), 0x01000001),
            ("DELAY_L".to_string(), 0x01000002),
            ("ROTOM_WAKE_L".to_string(), 0x01000002),
        ])
    );
}
