//! The X menu's marks, over a save and icons laid out as both decompiles and Ultra Sun live had them
//! (us_sophocles's_trial's save).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{FakeClasses, FakeMemory};
use super::test_sm_touch::sun_s_words;
use crate::core::words;
use crate::games::common::lyt as common_lyt;
use crate::games::common::screen::ScreenText;
use crate::games::sm::screens::xmenu::{GIVEN, MenuMarks, PLAZA, SAVED, UNOPENED};
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT, lyt};

const VIEW: i64 = 0x30001000;
const SAVE: i64 = 0x30002000;
const LAYOUT: i64 = 0x30020000;
const PANES: i64 = 0x30030000;
const VIDEO: i64 = 10;
const ALL: i64 = 0xFFF;

/// Twelve icons in their first places, the Plaza's and the battle videos' among them.
struct Menu {
    memory: Arc<FakeMemory>,
    fake: FakeLayouts,
    word: i64,
    up: i64,
    marks: HashMap<i64, i64>,
    found: IndexMap<i64, ScreenText>,
    reader: MenuMarks,
}

impl Menu {
    fn new(version: (i64, i64, i64)) -> Self {
        words::r#use(Some(sun_s_words()));
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let fake = FakeLayouts::with_shape(&memory, &classes, lyt::SHAPE);
        let (_work, group) = fake.screen(LAYOUT);
        let (places, word, up) = version;
        memory.u32(VIEW + SAVED, &[SAVE]);
        memory.write(SAVE + places, &(0..12).collect::<Vec<u8>>());
        let mut marks = HashMap::new();
        let mut found = IndexMap::new();
        let textbox = classes.add(common_lyt::TEXTBOX_CLASS);
        for icon in 0..12 {
            let button = PANES + 0x1000 * icon;
            let (name, mark) = (button + 0x400, button + 0x800);
            marks.insert(icon, mark);
            for (pane, parent, called) in [
                (button, group, format!("CustomButton_{icon:02}")),
                (name, button, "TextBox_00".to_string()),
                (mark, button, "InfoMark".to_string()),
            ] {
                fake.pane_with_vtable(pane, parent, (pane == name).then_some(textbox));
                memory.write(pane + lyt::SHAPE.name, called.as_bytes());
            }
            fake.visible(mark, false);
            found.insert(name, ScreenText::new(name, format!("icon {icon}"), false));
        }
        let reader = MenuMarks::new(
            memory.clone(),
            fake.layouts.clone(),
            Rc::new(|| VIEW),
            version,
            " ",
        );
        let menu = Menu {
            memory,
            fake,
            word,
            up,
            marks,
            found,
            reader,
        };
        menu.saved(0, 0, ALL);
        menu
    }

    fn saved(&self, page: i64, unopened: i64, given: i64) {
        let flags = (page | unopened << UNOPENED | given << GIVEN) << self.up;
        self.memory.u32(SAVE + self.word, &[flags]);
    }

    fn waits(&self, icon: i64, on: bool) {
        self.fake.visible(self.marks[&icon], on);
    }

    /// The icons' names that are said with a mark, once the menu is polled.
    fn said(&self) -> Vec<String> {
        self.fake.layouts.refresh();
        self.fake.track().unwrap();
        // The layout's root is what its words are known by.
        let root = *self.fake.layouts.roots().first().unwrap();
        let found: IndexMap<i64, ScreenText> = self
            .found
            .iter()
            .map(|(&r#box, piece)| {
                let piece = ScreenText {
                    root,
                    ..piece.clone()
                };
                (r#box, piece)
            })
            .collect();
        let out = self.reader.reworded(found.clone()).unwrap();
        out.into_iter()
            .filter(|(r#box, piece)| piece.text != found[r#box].text)
            .map(|(_box, piece)| piece.text)
            .collect()
    }
}

#[test]
fn test_an_icon_is_said_with_its_mark() {
    for version in [SUN_LAYOUT.menu_save, ULTRA_LAYOUT.menu_save] {
        let menu = Menu::new(version);
        assert!(menu.said().is_empty());
        menu.saved(0, 1 << VIDEO, ALL);
        menu.waits(PLAZA, true);
        assert_eq!(
            menu.said(),
            [
                format!("icon {PLAZA} requests pending"),
                format!("icon {VIDEO} new")
            ]
        );
        assert_eq!(menu.reader.icon(VIDEO).unwrap().as_deref(), Some("new"));
        assert_eq!(menu.reader.icon(0).unwrap(), None);
        // Any other icon's "!", which is Poké Pelago's first visit, is no request.
        menu.waits(1, true);
        assert!(
            menu.said()
                .contains(&"icon 1 something waiting".to_string())
        );
        menu.waits(1, false);
        // Never opened, but not given yet either: no icon of the player's, and no mark.
        menu.saved(0, 1 << VIDEO, ALL & !(1 << VIDEO));
        assert_eq!(menu.said(), [format!("icon {PLAZA} requests pending")]);
    }
}

/// An icon never opened is new for good, and each opening of the menu would say so.
#[test]
fn test_the_other_page_s_mark_is_said_once() {
    let menu = Menu::new(ULTRA_LAYOUT.menu_save);
    let said = Some("new on the other page".to_string());
    menu.saved(0, 1 << VIDEO, ALL);
    assert_eq!(menu.reader.poll().unwrap(), None);
    menu.said();
    assert_eq!(menu.reader.poll().unwrap(), said);
    assert_eq!(menu.reader.other_page().unwrap().as_deref(), Some("new"));
    assert_eq!(menu.reader.poll().unwrap(), None);
    // Turned to, and back: nothing the player has not heard.
    menu.saved(1, 1 << VIDEO, ALL);
    assert_eq!(menu.reader.poll().unwrap(), None);
    assert_eq!(menu.reader.other_page().unwrap(), None);
    menu.saved(0, 1 << VIDEO, ALL);
    assert_eq!(menu.reader.poll().unwrap(), None);
    // Opened, and another given later.
    menu.saved(0, 0, ALL);
    assert_eq!(menu.reader.poll().unwrap(), None);
    menu.saved(0, 1 << (VIDEO + 1), ALL);
    assert_eq!(menu.reader.poll().unwrap(), said);
}

#[test]
fn test_a_page_s_mark_shows_the_plaza_s_first_and_no_other_icon_s() {
    let menu = Menu::new(ULTRA_LAYOUT.menu_save);
    menu.saved(1, 1, ALL);
    menu.waits(1, true);
    menu.said();
    assert_eq!(menu.reader.other_page().unwrap().as_deref(), Some("new"));
    menu.waits(PLAZA, true);
    menu.said();
    assert_eq!(
        menu.reader.other_page().unwrap().as_deref(),
        Some("requests pending")
    );
}
