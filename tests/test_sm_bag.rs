//! The Bag's cursor source in Ultra Sun: the item and pocket its frame has chosen (`sm.bag`).

use std::rc::Rc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::rtti::ClassNames;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::screen::ScreenText;
use crate::games::sm::text::SunText;
use crate::games::sm::{ULTRA_LAYOUT, bag, shop};

const PROCESS: i64 = 0x33F68198;
const FRAME: i64 = 0x300004E4;
const CURSOR: i64 = 0x30018038;
const POCKETS: [&str; 7] = [
    "Medicine",
    "Items",
    "Z-Crystals",
    "TMs",
    "Berries",
    "Key Items",
    "Free Space",
];

fn items() -> Vec<String> {
    let mut items: Vec<String> = vec![String::new(); 23];
    items[4] = "Poké Ball".into();
    items[17] = "Potion".into();
    items[22] = "Paralyze Heal".into();
    items
}

pub(crate) fn cursors(words: &[&str]) -> CursorPoll {
    let items = if words.is_empty() {
        Vec::new()
    } else {
        vec![CursorItem::new(
            CURSOR,
            words
                .iter()
                .enumerate()
                .map(|(i, word)| ScreenText::new(0x3000 + i as i64, *word, false))
                .collect(),
            false,
        )]
    };
    CursorPoll {
        items,
        ..CursorPoll::default()
    }
}

fn chosen(name: &str) -> IndexMap<i64, String> {
    IndexMap::from([(CURSOR, name.to_string())])
}

#[test]
fn test_the_bag_names_its_item_and_its_pocket_as_it_turns() {
    // Potion in Medicine, then Poké Ball in Items: the item for the cursor whose words name it,
    // the pocket said once as it turns (us_bag).
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    memory.u32(PROCESS, &[classes.add(bag::PROCESS)]);
    let (frame_at, item_at, pocket_at) = ULTRA_LAYOUT.bag_frame.unwrap_or((0, 0, 0));
    memory.u32(PROCESS + frame_at, &[FRAME]);
    memory.u32(FRAME, &[classes.add(bag::FRAME)]);
    let chose = |item: i64, pocket: i64| {
        memory.u16(FRAME + item_at, item);
        memory.u32(FRAME + pocket_at, &[pocket]);
    };
    let text = SunText {
        files: IndexMap::from([
            (shop::ITEM_NAMES, items()),
            (
                bag::POCKET_NAMES,
                POCKETS.iter().map(|p| p.to_string()).collect(),
            ),
        ]),
    };
    let mut source = bag::BagSource::new(
        memory.clone(),
        Rc::new(ClassNames::new(memory.clone(), CODE)),
        Some(Rc::new(text)),
        shop::ITEM_NAMES,
        Rc::new(|| Some(PROCESS)),
        ULTRA_LAYOUT.bag_frame,
    );
    chose(17, 1);
    assert_eq!(source.poll(&cursors(&[])).unwrap(), (IndexMap::new(), None));
    assert_eq!(
        source.poll(&cursors(&["Potion"])).unwrap(),
        (chosen("Potion"), Some("Medicine".into()))
    );
    chose(22, 1);
    assert_eq!(
        source.poll(&cursors(&[])).unwrap(),
        (chosen("Paralyze Heal"), None)
    );
    chose(4, 2);
    assert_eq!(
        source.poll(&cursors(&["Poké Ball"])).unwrap(),
        (chosen("Poké Ball"), Some("Items".into()))
    );
    assert_eq!(source.pocket.as_deref(), Some("Items"));
    memory.u32(PROCESS, &[classes.add("N5Field9FieldProcE")]);
    assert_eq!(
        source.poll(&cursors(&["Poké Ball"])).unwrap(),
        (IndexMap::new(), None)
    );
    assert_eq!(source.pocket, None);
}
