//! What a picture of Sun's draws now, by the name of its image's file (`sm.images`).

use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::rtti::ClassNames;
use crate::games::sm::images::{self, Images};
use crate::games::sm::screens::summary;

const ARCHIVE: i64 = 0x30B0A880;
const PICTURE: i64 = 0x30B907E8;
const MATERIAL: i64 = 0x30B90928;
const MAP: i64 = 0x30B909DC;
const WORK: i64 = 0x30B7D204;

/// An archive up to its files' bytes, which start at `data`.
fn sarc(files: &[(&str, u32)], data: usize) -> Vec<u8> {
    let (mut names, mut nodes): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
    for &(name, start) in files {
        for word in [
            0,
            0x01000000 | (names.len() / 4) as u32,
            start,
            start + 0x1028,
        ] {
            nodes.extend(word.to_le_bytes());
        }
        names.extend(name.as_bytes());
        names.resize(names.len() + 4 - name.len() % 4, 0);
    }
    let mut head = b"SARC".to_vec();
    head.extend([0x14, 0, 0xFF, 0xFE]);
    for word in [0x72CC0, data as u32, 0x100] {
        head.extend(word.to_le_bytes());
    }
    head.extend(b"SFAT");
    head.extend([0x0C, 0, files.len() as u8, 0]);
    head.extend(0x65u32.to_le_bytes());
    head.extend(nodes);
    head.extend(b"SFNT");
    head.extend([8, 0, 0, 0]);
    head.extend(names);
    if head.len() < data {
        head.resize(data, 0);
    }
    head
}

/// Python's stands a class of its own in for `Layouts`; here one layout is laid out in fake memory
/// with the picture on it, its work at `WORK`.
fn one_layout(memory: &Arc<FakeMemory>, classes: &FakeClasses) -> FakeLayouts {
    let fake = FakeLayouts::new(memory, classes);
    let (_work, root) = fake.screen_with(WORK, false, false);
    fake.pane(PICTURE, root);
    fake.track().unwrap();
    fake
}

fn images_of(memory: &Arc<FakeMemory>, fake: &FakeLayouts) -> Images {
    Images::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        fake.layouts.clone(),
    )
}

/// A battle's move buttons share one tag pane, given the image for how well the move works
/// (sun_battle_and_z_moves): the image's address is a file's of the archive the layout came
/// from. Another archive loaded where that one was is read again.
#[test]
fn test_a_picture_goes_by_the_file_of_the_image_it_draws() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = one_layout(&memory, &classes);
    let (accessor, link) = (0x30B7E7C8, 0x30B7E734);
    memory.u32(PICTURE + images::PICTURE_MATERIAL, &[MATERIAL]);
    memory.u32(MATERIAL + images::MATERIAL_MAPS, &[MAP]);
    memory.u32(WORK + images::WORK_BUILT_FROM, &[0x30B7B74C]);
    memory.u32(0x30B7B74C, &[accessor]);
    memory.u32(accessor, &[classes.add(images::ACCESSOR_CLASS), 1, link]);
    let end = accessor + images::ACCESSOR_LINKS;
    memory.u32(link, &[end, end, ARCHIVE]);
    let files = [
        ("timg/Battle_Kouka_00.bflim", 0x4B200),
        ("timg/Battle_Kouka_03.bflim", 0x16400),
    ];
    memory.write(ARCHIVE, &sarc(&files, 0x200));
    let reader = images_of(&memory, &fake);
    let draws = |start: i64| {
        memory.u32(
            MAP + images::MAP_IMAGE,
            &[ARCHIVE + 0x200 + start - 0x10000000],
        );
    };
    let name = || reader.name(PICTURE).unwrap();

    draws(0x16400);
    assert_eq!(name().as_deref(), Some("Battle_Kouka_03.bflim"));
    draws(0x4B200);
    assert_eq!(name().as_deref(), Some("Battle_Kouka_00.bflim"));
    draws(0x100);
    assert_eq!(name(), None);
    memory.write(ARCHIVE, &sarc(&[("timg/Other.bflim", 0x100)], 0x200));
    reader.keep(&IndexSet::new());
    assert_eq!(name().as_deref(), Some("Other.bflim"));
    memory.u32(PICTURE + images::PICTURE_MATERIAL, &[0]);
    assert_eq!(name(), None);
}

#[test]
fn test_bytes_that_are_no_archive_name_nothing() {
    assert_eq!(
        images::sarc_files(&[0; 0x200]).unwrap(),
        IndexMap::<String, i64>::new()
    );
    let mut cut = sarc(&[("a", 0)], 0x100)[..0x14].to_vec();
    cut.resize(0x114, 0);
    assert_eq!(
        images::sarc_files(&cut).unwrap(),
        IndexMap::<String, i64>::new()
    );
}

/// A type's icon is cut from one sheet of them all, Fairy's, the last, from its bottom
/// right.
#[test]
fn test_a_picture_of_a_sheet_goes_by_the_place_it_is_cut_from() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = one_layout(&memory, &classes);
    let coords = 0x30B91000;
    memory.u32(PICTURE + images::PICTURE_MATERIAL, &[MATERIAL]);
    memory.u32(MATERIAL + images::MATERIAL_MAPS, &[MAP]);
    memory.write(MAP + images::MAP_SIZE, &[0, 1, 0, 1]);
    memory.write(PICTURE + images::PICTURE_SETS, &[1]);
    memory.u32(PICTURE + images::PICTURE_COORDS, &[coords]);
    for (at, share) in [(coords, 162.0f32 / 256.0), (coords + 4, 198.0 / 256.0)] {
        memory.write(at, &share.to_le_bytes());
    }
    let reader = images_of(&memory, &fake);
    assert_eq!(reader.cut_from(PICTURE).unwrap(), Some((162, 198)));
    assert_eq!(summary::cut_type((162, 198)), Some(summary::TYPE_COUNT - 1));
    memory.write(PICTURE + images::PICTURE_SETS, &[0]);
    assert_eq!(reader.cut_from(PICTURE).unwrap(), None);
}

#[test]
fn test_every_type_has_its_place_on_the_sheet() {
    for kind in 0..summary::TYPE_COUNT {
        assert_eq!(summary::cut_type(summary::on_sheet(kind)), Some(kind));
    }
    assert_eq!(
        [(146, 110), (200, 110), (0, 132), (54, 154)].map(summary::cut_type),
        [Some(0), Some(1), Some(2), Some(7)]
    );
}
