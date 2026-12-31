//! Which button each Sun cursor is on, as its own screen says it (`sm.screens.chosen`,
//! `sm.screens.lists`).

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_battle::{Made, record_with};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::battle::{DISGUISED, RECORD_DISGUISE};
use crate::games::common::cursors::shared::{Buttons, CursorItem, CursorPoll};
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::games::common::{lyt, pokemon};
use crate::games::sm::lyt::SHAPE;
use crate::games::sm::screens::moved::{Word, Words};
use crate::games::sm::screens::{battle, chosen, lists};
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT, VersionLayout};
use crate::py::Result;

const VIEW: i64 = 0x34000000;
const CURSOR: i64 = 0x34002000;
const WORK: i64 = 0x34004000;
const ROOT: i64 = 0x34005000;
const BUTTON: i64 = 0x34006000;
const PANE: i64 = 0x34007000;
const HELD: i64 = 0x34008000;
const LISTED: i64 = 0x34009000;
const TABLE: i64 = 0x3400A000;
const STATIC: i64 = 0x3400B000;
const ROWS: i64 = 0x3400C000;

/// The fake memory, and once `moved_on`, a list moved on to its row 6 for whoever reads it past
/// what the poll holds: what Python sets on the memory as `fresh`.
struct Read {
    memory: Arc<FakeMemory>,
    moved_on: AtomicBool,
}

impl Memory for Read {
    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        self.memory.read(address, size)
    }

    fn fresh(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        let mut data = self.memory.read(address, size)?;
        if self.moved_on.load(Ordering::Relaxed) {
            data[lists::LIST_ROW as usize] = 6;
        }
        Ok(data)
    }
}

/// One view on screen with its `MenuCursor`, whose layout's root is `ROOT`. Python's panes are
/// known by a table of their parents: here each has its parent in the fake memory (`hang`).
struct Screen {
    memory: Arc<FakeMemory>,
    read: Arc<Read>,
    layouts: Rc<Layouts>,
    lists: Rc<lists::ListPlaces>,
    buttons: chosen::ChosenButtons,
    param_class: i64,
}

impl Screen {
    fn new(name: &str, version: VersionLayout) -> Screen {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        memory.u32(VIEW, &[classes.add(name)]);
        memory.u32(CURSOR, &[classes.add(chosen::CURSOR_CLASS)]);
        let param_class = classes.add(pokemon::PARAM_CLASS);
        memory.u32(CURSOR + chosen::CURSOR_LYTWK, &[WORK]);
        memory.u32(WORK + chosen::LYTWK_WORK, &[WORK + 0x100]);
        memory.u32(WORK + 0x100 + lyt::WORK_LAYOUT, &[WORK + 0x200]);
        memory.u32(WORK + 0x200 + lyt::LAYOUT_ROOT, &[ROOT]);
        let read = Arc::new(Read {
            memory: memory.clone(),
            moved_on: AtomicBool::new(false),
        });
        let names = Arc::new(ClassNames::new(memory.clone(), CODE));
        let layouts = Rc::new(Layouts::new(memory.clone(), names.clone(), SHAPE));
        let views = vec![(VIEW, name.to_string())];
        let places = Rc::new(lists::ListPlaces::new(
            read.clone(),
            names.clone(),
            layouts.clone(),
            {
                let listed = name == lists::LIST_VIEW;
                Rc::new(move || if listed { vec![VIEW] } else { Vec::new() })
            },
        ));
        let buttons = chosen::ChosenButtons::new(
            read.clone(),
            names,
            layouts.clone(),
            &version,
            Rc::new(move || views.clone()),
            places.clone(),
        );
        let screen = Screen {
            memory,
            read,
            layouts,
            lists: places,
            buttons,
            param_class,
        };
        screen.hang(PANE, BUTTON);
        screen.hang(BUTTON, 1);
        screen
    }

    fn hang(&self, pane: i64, parent: i64) {
        self.memory.u32(pane + lyt::PARENT, &[parent]);
    }

    fn poll(&self) -> Buttons {
        self.layouts.refresh();
        self.buttons.poll().unwrap()
    }
}

/// The third button of each, its empty pane's parent: the options, a battle's Pokémon and the
/// Pokédex's first menu, the last two at their version's place. None while its number is past
/// every button, as -1 for none chosen.
#[test]
fn test_a_table_s_button_is_the_one_its_number_names() {
    for version in [SUN_LAYOUT, ULTRA_LAYOUT] {
        let options = chosen::choices()[&chosen::options()];
        let dex = version.dex_menu;
        let cases: [(String, &[i64], i64, i64, i64); 3] = [
            (
                chosen::options(),
                options.cursor,
                options.number,
                options.buttons,
                options.each,
            ),
            (
                chosen::battle_pokemon(),
                &[0x290],
                0x278,
                0x294,
                version.battle_plate,
            ),
            (chosen::dex_menu(), &[0xA0, 0x18], dex, dex - 0x4C, 12),
        ];
        for (name, cursor, number, buttons, each) in cases {
            let screen = Screen::new(&name, version);
            let mut at = VIEW;
            for hop in &cursor[..cursor.len() - 1] {
                screen.memory.u32(at + hop, &[HELD]);
                at = HELD;
            }
            screen.memory.u32(at + cursor[cursor.len() - 1], &[CURSOR]);
            screen.memory.u32(VIEW + number, &[2]);
            screen.memory.u32(VIEW + buttons + 2 * each, &[PANE]);
            assert_eq!(screen.poll(), Buttons::from([(ROOT, BUTTON)]), "{name}");
            screen.memory.u32(VIEW + number, &[0xFFFFFFFF]);
            assert_eq!(screen.poll(), Buttons::new(), "{name}");
        }
    }
}

#[test]
fn test_a_list_window_s_row_is_the_button_itself() {
    let screen = Screen::new(&chosen::list_window(), SUN_LAYOUT);
    screen.memory.u32(VIEW + 0xCC, &[CURSOR]);
    screen.memory.write(VIEW + 0x159, &[1]);
    screen.memory.u32(VIEW + 0xD4, &[PANE, 0, 0, 0, BUTTON]);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, BUTTON)]));
}

/// The second move, whose entry keeps a button for a move and one for a Z-Move.
#[test]
fn test_a_battle_s_move_is_the_button_its_kind_shows() {
    for (kind, (held, pane)) in [(0u8, (0x04, 0xF8)), (1, (0x00, 0xA8))] {
        let screen = Screen::new(&chosen::battle_moves(), ULTRA_LAYOUT);
        screen
            .memory
            .u32(VIEW + ULTRA_LAYOUT.skill_cursor, &[CURSOR]);
        screen.memory.u32(VIEW + 0x114, &[1]);
        let entry = VIEW + 0x118 + 0x24;
        screen.memory.write(entry + 0x20, &[kind]);
        screen.memory.u32(entry + held, &[HELD]);
        screen.memory.u32(HELD + pane, &[PANE]);
        assert_eq!(screen.poll(), Buttons::from([(ROOT, BUTTON)]), "{kind}");
    }
}

/// On Z-Power the number is still the move the cursor came from (sun_battle_and_z_moves).
#[test]
fn test_the_button_beside_a_battle_s_moves_is_the_cursor_s_in_its_state() {
    let screen = Screen::new(&chosen::battle_moves(), ULTRA_LAYOUT);
    screen
        .memory
        .u32(VIEW + ULTRA_LAYOUT.skill_cursor, &[CURSOR]);
    screen.memory.write(VIEW + 0x110, &[3]);
    screen.memory.u32(VIEW + 0x1B4, &[HELD]);
    screen.memory.u32(HELD + 0x3C, &[PANE]);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, BUTTON)]));
}

/// An SOS battle's two foes of one species, the second shiny, each target's button holding its
/// Pokémon's battle record. A shiny one under an Illusion is said as the one it is drawn as.
#[test]
fn test_a_battle_s_target_is_said_shiny_where_its_own_pokemon_is_drawn_so() {
    let screen = Screen::new(&chosen::battle_targets(), SUN_LAYOUT);
    let names = [0x34041000, 0x34042000];
    let param = |at: i64, name: &str, shiny: bool| -> i64 {
        screen
            .memory
            .u32(at, &[screen.param_class, at + pokemon::RECORD_IN_PARAM]);
        let made = Made {
            shiny,
            ..Made::default()
        };
        screen
            .memory
            .write(at + pokemon::RECORD_IN_PARAM, &record_with(name, 0, made));
        at
    };
    let said = || -> Vec<String> {
        let items = names
            .iter()
            .map(|&name| {
                CursorItem::new(
                    CURSOR,
                    vec![ScreenText::new(name, "Rattata ", false)],
                    false,
                )
            })
            .collect();
        let polled = CursorPoll {
            items,
            under: Vec::new(),
            lists: IndexMap::new(),
            moving: HashSet::new(),
            rows: HashSet::new(),
            chased: false,
        };
        let polled = screen.buttons.shiny(polled).unwrap();
        polled
            .items
            .iter()
            .map(|item| item.pieces[0].text.clone())
            .collect()
    };

    let mut held = 0;
    for (number, name) in (0..).zip(names) {
        let [target, button, record] = [0, 1, 2].map(|n| 0x34010000 + 0x1000 * n + 0x100 * number);
        held = record;
        screen
            .memory
            .u32(VIEW + chosen::TARGETS + 4 * number, &[target]);
        screen
            .memory
            .u32(target + chosen::TARGET_PANE, &[name + 0x100]);
        screen.memory.u32(target + chosen::TARGET_RECORD, &[held]);
        let foe = param(0x34020000 + 0x200 * number, "Rattata", number == 1);
        screen.memory.u32(held, &[foe]);
        screen.hang(name, button);
        screen.hang(name + 0x100, button);
    }
    assert_eq!(said(), ["Rattata ", "Shiny Rattata"]);
    let disguise = param(0x34030000, "Rattata", false);
    screen.memory.u32(held + RECORD_DISGUISE, &[disguise]);
    assert_eq!(said(), ["Rattata ", "Shiny Rattata"]);
    screen
        .memory
        .write(held + battle::RECORD_FLAGS, &[DISGUISED]);
    assert_eq!(said(), ["Rattata ", "Rattata "]);
}

/// Asked where a Pokémon goes, the cursor in use is the first; its slot, 1, stands on plate 4
/// by the list's table, as the plates are laid out.
#[test]
fn test_the_party_s_cursor_is_on_the_plate_its_slot_stands_on() {
    let screen = Screen::new(&chosen::party()[0], SUN_LAYOUT);
    screen.memory.u32(VIEW + 0xC8, &[LISTED]);
    screen.memory.u32(LISTED, &[HELD]);
    screen.memory.u32(LISTED + 0x08, &[CURSOR]);
    screen.memory.u32(LISTED + 0x14, &[TABLE, 6]);
    screen.memory.u32(LISTED + 0x1C + 4 * 4, &[PANE]);
    screen.memory.u32(HELD + 0x0C, &[STATIC]);
    screen.memory.write(STATIC + 0x50, &[1, 8, 0]);
    screen.memory.write(TABLE + 6, &[1]);
    assert_eq!(screen.poll(), Buttons::new());
    screen.memory.write(TABLE + 6, &[4]);
    screen.memory.write(TABLE + 6 * 4, &[4]);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, BUTTON)]));
}

/// The name entry's own object, no view; none till it has built its keys.
#[test]
fn test_the_keyboard_s_key_is_read_every_tick_from_its_own_object() {
    let screen = Screen::new(&chosen::options(), SUN_LAYOUT);
    let keys = || screen.buttons.keys(&[STATIC]).unwrap();
    assert_eq!(keys(), Words::from([(STATIC, Word::Key(0))]));
    screen.memory.u32(STATIC + 0x6C, &[LISTED]);
    screen.memory.u32(LISTED, &[HELD]);
    screen.memory.u32(HELD + 0x40, &[BUTTON]);
    assert_eq!(keys(), Words::from([(STATIC, Word::Key(BUTTON))]));
}

/// `struct.pack("<3f", *values)`.
fn pack(values: &[f64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&value| (value as f32).to_le_bytes())
        .collect()
}

/// A list reuses its rows' panes as it scrolls under a cursor that stands still: on its third
/// row, the pane there is the one that was above the top before. While it slides no pane stands
/// on a row, and the cursor is between two.
#[test]
fn test_a_list_s_row_is_the_pane_standing_under_its_cursor() {
    let screen = Screen::new(lists::LIST_VIEW, SUN_LAYOUT);
    screen.memory.u32(VIEW + lists::VIEW_LIST, &[LISTED]);
    screen.memory.u32(LISTED + lists::LIST_PANES, &[TABLE, 4]);
    screen.memory.u32(LISTED + lists::LIST_ROW, &[2]);
    screen.memory.u32(LISTED + lists::LIST_CURSOR, &[CURSOR]);
    screen
        .memory
        .write(LISTED + lists::LIST_TOP, &pack(&[102.0, 100.0, 28.0]));
    let stand = |heights: [f64; 4]| {
        for (index, y) in (0..).zip(heights) {
            let pane = ROWS + 0x100 * index;
            screen
                .memory
                .u32(TABLE + lists::PANE_ENTRY * index, &[pane]);
            screen.memory.write(pane + lists::PANE_Y, &pack(&[y]));
            screen.hang(pane, ROOT);
        }
    };
    stand([102.0, 74.0, 46.0, 130.0]);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, ROWS + 0x200)]));
    stand([95.0, 67.0, 39.0, 123.0]);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, chosen::BETWEEN)]));
    stand([74.0, 46.0, 18.0, 102.0]);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, ROWS + 0x100)]));
    assert_eq!(
        *screen.lists.places.borrow(),
        IndexMap::from([(VIEW, (2, 0.0))])
    );
}

/// Box Search's conditions wrapped from the first row to the last between the two reads, and
/// "TMs Raichu" was said, the last row's label with the first's value (us_pc).
#[test]
fn test_a_list_moved_on_since_its_words_were_read_is_between_two_rows() {
    let screen = Screen::new(lists::LIST_VIEW, SUN_LAYOUT);
    screen.memory.u32(VIEW + lists::VIEW_LIST, &[LISTED]);
    screen.memory.u32(LISTED + lists::LIST_PANES, &[TABLE, 1]);
    screen.memory.u32(LISTED + lists::LIST_CURSOR, &[CURSOR]);
    screen.memory.u32(TABLE, &[ROWS]);
    screen.hang(ROWS, ROOT);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, ROWS)]));
    screen.read.moved_on.store(true, Ordering::Relaxed);
    assert_eq!(screen.poll(), Buttons::from([(ROOT, chosen::BETWEEN)]));
}

/// Closing a choice list with B, the conditions' view holds the list the choices' still holds
/// a poll (us_pc).
#[test]
fn test_two_views_of_one_list_are_the_first_s() {
    let memory = FakeMemory::new();
    let vtable = FakeClasses::new(memory.clone()).add(lists::LIST_VIEW);
    for view in [VIEW, VIEW + 0x200] {
        memory.u32(view, &[vtable]);
        memory.u32(view + lists::VIEW_LIST, &[LISTED]);
    }
    let names = Arc::new(ClassNames::new(memory.clone(), CODE));
    let places = lists::ListPlaces::new(
        memory.clone(),
        names.clone(),
        Rc::new(Layouts::new(memory, names, SHAPE)),
        Rc::new(|| vec![VIEW + 0x200, VIEW]),
    );
    places.poll().unwrap();
    let held: Vec<i64> = places.places.borrow().keys().copied().collect();
    assert_eq!(held, [VIEW]);
}
