//! Touch mode's walk over the bottom screen's targets (`games.common.touch`), and the targets
//! (`games.common.touch_targets`).
//!
//! What a touch area is called is measured against the game (spike 171); what is tested here is
//! the walk: reading order row by row, the keys' moves, and that a tap only ever reaches the target
//! pa3ds has just named.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::config::{DRAG_HOLD, Touch};
use crate::core::rtti::ClassNames;
use crate::games::common::layout::{BUILT_POLLS, Layouts};
use crate::games::common::layout_file::LayoutFile;
use crate::games::common::lyt;
use crate::games::common::screen::ScreenText;
use crate::games::common::touch::{self, ModeOptions, Target, TouchMode};
use crate::games::common::touch_targets::{self, Options, TouchTargets};

fn dexnav() -> Target {
    Target::new(1, "DexNav", 285, 53, 67.0, 30.0)
}

fn area() -> Target {
    Target::new(2, "Route 101", 125, 105, 15.0, 210.0)
}

fn bar() -> Vec<Target> {
    ["POKÉMON", "POKÉDEX", "BAG"]
        .iter()
        .enumerate()
        .map(|(i, name)| Target::new(10 + i as i64, name, 60 + 40 * i as i64, 223, -103.0, 30.0))
        .collect()
}

/// The touch screen, each tap, slide and held press kept (`core.touch.TouchScreen`), and a
/// rub lasting until a tap, a slide or a release ends it, as the screen's own does.
#[derive(Default)]
struct Pressed {
    tapped: RefCell<Vec<(i64, i64)>>,
    slid: RefCell<Vec<Vec<(i64, i64)>>>,
    seconds: RefCell<Vec<f64>>,
    touches: RefCell<Vec<(&'static str, i64, i64)>>,
    rubs: RefCell<Vec<(Ends, Option<f64>, f64)>>,
    rubbed_on: RefCell<Vec<Ends>>,
    lasting: RefCell<Option<Ends>>,
}

/// The two ends a rub goes between.
type Ends = ((i64, i64), (i64, i64));

impl crate::core::touch::TouchScreen for Pressed {
    fn rub(&self, ends: Ends, seconds: Option<f64>, delay: f64) -> Option<String> {
        self.rubs.borrow_mut().push((ends, seconds, delay));
        *self.lasting.borrow_mut() = Some(ends);
        None
    }

    fn rub_on(&self, ends: Ends) -> bool {
        if self.lasting.borrow().is_none_or(|lasting| ends == lasting) {
            return false;
        }
        self.rubbed_on.borrow_mut().push(ends);
        *self.lasting.borrow_mut() = Some(ends);
        true
    }

    fn rubbing(&self) -> bool {
        self.lasting.borrow().is_some()
    }

    fn tap(&self, x: i64, y: i64) -> Option<String> {
        self.tapped.borrow_mut().push((x, y));
        *self.lasting.borrow_mut() = None;
        None
    }

    fn slide(&self, path: &[(i64, i64)], seconds: f64) -> Option<String> {
        self.slid.borrow_mut().push(path.to_vec());
        self.seconds.borrow_mut().push(seconds);
        *self.lasting.borrow_mut() = None;
        None
    }

    fn hold(&self, x: i64, y: i64) -> Option<String> {
        self.touches.borrow_mut().push(("hold", x, y));
        None
    }

    fn r#move(&self, x: i64, y: i64) {
        self.touches.borrow_mut().push(("move", x, y));
    }

    fn release(&self) {
        self.touches.borrow_mut().push(("release", 0, 0));
        *self.lasting.borrow_mut() = None;
    }
}

/// Touch mode over the targets `found` holds, in reading order, pressing a touch screen that
/// keeps every touch: the walk, and the touch screen. Python's `walk` returns the two; here they
/// are kept together, with the targets the test changes.
struct Screen {
    targets: TouchMode,
    pressed: Rc<Pressed>,
    found: Rc<RefCell<Vec<Target>>>,
}

impl Screen {
    fn new(found: Vec<Target>) -> Self {
        Screen::with_options(found, true, true, false, None)
    }

    /// `walk(found, wrap=wrap, next_row=next_row)`.
    fn wrapping(found: Vec<Target>, wrap: bool, next_row: bool) -> Self {
        Screen::with_options(found, wrap, next_row, false, None)
    }

    /// `walk(found, wrap, next_row, delayed, pace)`.
    fn with_options(
        found: Vec<Target>,
        wrap: bool,
        next_row: bool,
        delayed: bool,
        pace: Option<Rc<dyn Fn() -> f64>>,
    ) -> Self {
        Screen::walk(found, wrap, next_row, delayed, pace, None, DRAG_HOLD)
    }

    /// `walk(found, drag=drag)`.
    fn dragging(found: Vec<Target>, drag: &str) -> Self {
        Screen::walk(found, true, true, false, None, None, drag)
    }

    /// `walk(found, wrap, next_row, delayed, pace, sound, drag)`.
    fn walk(
        found: Vec<Target>,
        wrap: bool,
        next_row: bool,
        delayed: bool,
        pace: Option<Rc<dyn Fn() -> f64>>,
        sound: Option<Rc<dyn Fn(bool)>>,
        drag: &str,
    ) -> Self {
        let pressed = Rc::new(Pressed::default());
        let found = Rc::new(RefCell::new(found));
        let given = found.clone();
        let targets = TouchMode::new(
            Rc::new(move || {
                let found = given.borrow();
                Ok(touch::rows(&found)
                    .into_iter()
                    .flatten()
                    .map(|i| found[i].clone())
                    .collect())
            }),
            Rc::new(|_line: &str| {}),
            ModeOptions {
                screen: Some(pressed.clone()),
                settings: Touch {
                    wrap,
                    next_row,
                    drag: drag.to_string(),
                },
                delayed: Some(Rc::new(move || delayed)),
                pace,
                sound,
                ..ModeOptions::default()
            },
        );
        Screen {
            targets,
            pressed,
            found,
        }
    }

    fn start(&mut self) -> String {
        self.targets.start().unwrap()
    }

    fn press(&mut self, action: &str) -> String {
        self.targets.press(action).unwrap()
    }

    fn tapped(&self) -> Vec<(i64, i64)> {
        self.pressed.tapped.borrow().clone()
    }
}

/// ADR-0009 as amended 2026-11-09: a goal of Super Training's, charged by a press held on it,
/// and shot where it has drifted to as the press is let go.
#[test]
fn test_a_held_target_is_pressed_at_once_followed_as_it_moves_and_let_go_with_the_key() {
    let goal = |x: i64, y: i64| Target {
        held: true,
        ..Target::new(1, "goal", x, y, 60.0, 32.0)
    };
    let mut screen = Screen::new(vec![goal(100, 60)]);
    screen.start();
    screen.press(touch::DRAG);
    assert_eq!(*screen.pressed.touches.borrow(), [("hold", 100, 60)]);
    screen.found.borrow_mut()[0] = goal(110, 70);
    screen.targets.follow().unwrap();
    assert_eq!(
        screen.pressed.touches.borrow().last(),
        Some(&("move", 110, 70))
    );
    screen.targets.drop();
    assert_eq!(
        screen.pressed.touches.borrow().last(),
        Some(&("release", 0, 0))
    );
}

#[test]
fn test_targets_are_walked_row_by_row_from_the_top() {
    let mut screen = Screen::new([bar(), vec![area(), dexnav()]].concat());
    assert_eq!(screen.start(), "DexNav");
    assert_eq!(
        (0..5)
            .map(|_| screen.press(touch::ITEM_NEXT))
            .collect::<Vec<_>>(),
        ["Route 101", "POKÉMON", "POKÉDEX", "BAG", "DexNav"]
    );
    assert_eq!(screen.press(touch::ITEM_PREVIOUS), "BAG");
    assert_eq!(screen.press(touch::ROW_NEXT), "DexNav");
    assert_eq!(screen.press(touch::ROW_PREVIOUS), "BAG");
    assert_eq!(screen.press(touch::ITEM_READ), "BAG");
}

#[test]
fn test_a_row_key_moves_straight_up_or_down() {
    // Tile Puzzle's grid walked by column, to the nearest across.
    let grid: Vec<Target> = (0..6)
        .map(|i: i64| {
            let name = format!("{}{}", ['a', 'b'][(i / 3) as usize], i % 3);
            Target::new(
                20 + i,
                &name,
                40 + 60 * (i % 3),
                30 + 60 * (i / 3),
                90.0 - 60.0 * (i / 3) as f64,
                58.0,
            )
        })
        .collect();
    let mut screen = Screen::new(grid);
    screen.start();
    screen.press(touch::ITEM_NEXT);
    assert_eq!(
        (0..2)
            .map(|_| screen.press(touch::ROW_NEXT))
            .collect::<Vec<_>>(),
        ["b1", "a1"]
    );
    assert_eq!(screen.press(touch::ROW_PREVIOUS), "b1");
}

/// Two rows of three, "a0" to "b2", 60 apart.
fn grid() -> Vec<Target> {
    (0..6)
        .map(|i: i64| {
            let name = format!("{}{}", ['a', 'b'][(i / 3) as usize], i % 3);
            Target::new(
                20 + i,
                &name,
                40 + 60 * (i % 3),
                30 + 60 * (i / 3),
                90.0 - 60.0 * (i / 3) as f64,
                58.0,
            )
        })
        .collect()
}

/// O a few times always ends on the bottom row, and L at the last.
#[test]
fn test_with_wrapping_off_the_keys_stop_at_the_ends() {
    let mut screen = Screen::wrapping(grid(), false, true);
    screen.start();
    assert_eq!(
        (0..3)
            .map(|_| screen.press(touch::ROW_NEXT))
            .collect::<Vec<_>>(),
        ["b0", "b0", "b0"]
    );
    assert_eq!(
        (0..3)
            .map(|_| screen.press(touch::ITEM_NEXT))
            .collect::<Vec<_>>(),
        ["b1", "b2", "b2"]
    );
    assert_eq!(
        (0..2)
            .map(|_| screen.press(touch::ROW_PREVIOUS))
            .collect::<Vec<_>>(),
        ["a2", "a2"]
    );
    assert_eq!(screen.press(touch::ITEM_NEXT), "b0");
}

/// L a few times always ends at the row's right.
#[test]
fn test_with_the_next_row_off_left_and_right_keep_to_their_row() {
    let mut screen = Screen::wrapping(grid(), true, false);
    screen.start();
    assert_eq!(
        (0..3)
            .map(|_| screen.press(touch::ITEM_NEXT))
            .collect::<Vec<_>>(),
        ["a1", "a2", "a0"]
    );
    assert_eq!(
        Screen::wrapping(grid(), false, false).press(touch::ITEM_PREVIOUS),
        "a0"
    );
    let mut stopping = Screen::wrapping(grid(), false, false);
    stopping.start();
    assert_eq!(
        (0..3)
            .map(|_| stopping.press(touch::ITEM_NEXT))
            .collect::<Vec<_>>(),
        ["a1", "a2", "a2"]
    );
}

/// ADR-0009: with nothing chosen, and once the chosen target has left the screen, the tap key
/// only names the first: the player has not heard what it would touch.
#[test]
fn test_a_tap_reaches_only_the_target_just_named() {
    let mut screen = Screen::new([vec![dexnav()], bar()].concat());
    assert!(screen.press(touch::TAP) == "DexNav" && screen.tapped().is_empty());
    assert!(screen.press(touch::TAP).is_empty() && screen.tapped() == [(285, 53)]);
    *screen.found.borrow_mut() = bar();
    assert!(screen.press(touch::TAP) == "POKÉMON" && screen.tapped() == [(285, 53)]);
}

#[test]
fn test_nothing_on_the_bottom_screen_is_said_so() {
    let mut screen = Screen::new(Vec::new());
    let started = screen.start();
    assert!(started == "nothing to touch" && "nothing to touch" == screen.press(touch::ITEM_NEXT));
}

/// The Bag, the PC and a battle are worked with the game's buttons, and touch
/// mode offers nothing there, nor reads their layouts (`gen6.profile.TOUCHED`).
#[test]
fn test_a_screen_the_games_buttons_work_has_nothing_to_touch() {
    let pressed = Rc::new(Pressed::default());
    let memory = FakeMemory::new();
    let layouts = Rc::new(Layouts::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        lyt::ORAS,
    ));
    let found = Rc::new(RefCell::new(TouchTargets::new(
        layouts,
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            offered: Some(Rc::new(|| false)),
            ..Options::default()
        },
    )));
    let mut targets = TouchMode::new(
        Rc::new(move || found.borrow_mut().targets()),
        Rc::new(|_line: &str| {}),
        ModeOptions {
            screen: Some(pressed.clone()),
            ..ModeOptions::default()
        },
    );
    let started = targets.start().unwrap();
    assert!(
        started == "nothing to touch" && "nothing to touch" == targets.press(touch::TAP).unwrap()
    );
    assert!(pressed.tapped.borrow().is_empty());
}

/// The X menu (layer 10) over the PokéNav (layer 1): its POKÉDEX button covers the DexNav, which a
/// tap would never reach; the shortcut bar, in no menu button, stays (movie21).
#[test]
fn test_a_target_under_a_layout_drawn_over_it_is_left_out() {
    let pokedex = Target {
        layer: 10,
        ..Target::new(30, "POKÉDEX", 240, 60, 60.0, 40.0)
    };
    let dexnav = Target {
        layer: 1,
        ..Target::new(1, "DexNav", 285, 53, 67.0, 30.0)
    };
    let areas = [(10, 240, 60, 160.0, 40.0), (1, 285, 53, 30.0, 30.0)];
    assert_eq!(
        touch_targets::uncovered(
            &[vec![pokedex.clone(), dexnav.clone()], bar()].concat(),
            &areas
        ),
        [vec![pokedex], bar()].concat()
    );
    assert_eq!(
        touch_targets::uncovered(std::slice::from_ref(&dexnav), &[(1, 240, 60, 160.0, 40.0)]),
        [dexnav]
    );
}

/// `{a, b}` of words.
fn words(items: &[&str]) -> HashSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// The party list's plates each hold a corner where a held item is drawn, its words all the
/// plate's, and a tap there did nothing (movie22); a button inside another with words of its own
/// stays.
#[test]
fn test_a_touch_area_inside_another_is_part_of_its_button() {
    let (plate, corner, other) = (1, 2, 3);
    let placed = IndexMap::from([
        (plate, (80, 35, 160.0, 60.0)),
        (corner, (125, 52, 30.0, 20.0)),
        (other, (240, 45, 160.0, 60.0)),
    ]);
    let mut own = IndexMap::from([
        (plate, words(&["Blaze", "L", "14"])),
        (corner, words(&["L", "14"])),
        (other, words(&["Beldum"])),
    ]);
    let none = HashSet::new();
    assert!(touch_targets::within_another(corner, &placed, &own, &none));
    assert!(!touch_targets::within_another(plate, &placed, &own, &none));
    own.insert(corner, words(&["ITEM"]));
    assert!(!touch_targets::within_another(corner, &placed, &own, &none));
}

/// The BuzzNav's NEXT lies within a touch area over its whole panel, hanging from the root, whose
/// words are all of the panel's, and only the panel was offered (movie24).
#[test]
fn test_a_button_inside_the_screens_own_touch_area_is_its_own() {
    let (panel, next) = (1, 2);
    let placed = IndexMap::from([
        (panel, (125, 105, 250.0, 210.0)),
        (next, (125, 140, 150.0, 30.0)),
    ]);
    let own = IndexMap::from([
        (panel, words(&["NEXT", "Welcome to BuzzNav!"])),
        (next, words(&["NEXT"])),
    ]);
    assert!(touch_targets::within_another(
        next,
        &placed,
        &own,
        &HashSet::new()
    ));
    assert!(!touch_targets::within_another(
        next,
        &placed,
        &own,
        &HashSet::from([panel])
    ));
}

/// The PC Box under "Continue operations?" drew its grid as bright as ever, and touch mode
/// offered it with YES and NO (movie22); a layout at a higher layer stays.
#[test]
fn test_while_a_list_window_is_up_only_its_buttons_are_offered() {
    let (r#box, bar, question, above) = (0x10, 0x20, 0x30, 0x40);
    let placed = |pane, name: &str, x, y, row, layer, root| Target {
        layer,
        root,
        ..Target::new(pane, name, x, y, row, 30.0)
    };
    let slot = placed(1, "BOX 1, row 1, column 1, empty", 30, 65, 55.0, 1, r#box);
    let exit = placed(2, "exit", 255, 225, -105.0, 1, bar);
    let yes = placed(3, "YES", 275, 155, -35.0, 1, question);
    let no = placed(4, "NO", 275, 185, -65.0, 1, question);
    let over = placed(5, "zoom in", 20, 20, 100.0, 2, above);
    let found = vec![slot, exit, yes.clone(), no.clone(), over.clone()];
    assert_eq!(
        touch_targets::answered_first(&found, &words(&["YES", "NO"])),
        [yes, no, over]
    );
    assert_eq!(
        touch_targets::answered_first(&found, &HashSet::new()),
        found
    );
    assert_eq!(
        touch_targets::answered_first(&found, &words(&["Buy", "Sell"])),
        found
    );
}

/// Tile Puzzle's finished menu stayed drawn over its picture and the next puzzle's Begin, and a
/// tap on View Picture began the puzzle (spike 255); a button of that name in another layout stays.
///
/// Python hands `TouchTargets` a stand-in with a `roots` method; here the three roots are fake
/// layouts' own, tracked.
#[test]
fn test_a_lists_buttons_are_left_out_while_the_list_is_not_up() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (menu, screen, other) = (0x14B00000 + 0x400, 0x14C00000 + 0x400, 0x14D00000 + 0x400);
    for root in [menu, screen, other] {
        fake.screen(root - 0x400);
    }
    fake.track().unwrap();
    let at = |pane: i64, name: &str, x: i64, y: i64, row: f64, root: i64| Target {
        layer: 1,
        root,
        ..Target::new(pane, name, x, y, row, 30.0)
    };
    let view = at(1, "View Picture", 160, 137, -17.0, menu);
    let again = at(2, "Play Again", 160, 171, -51.0, menu);
    let quit = at(3, "Quit", 160, 205, -85.0, menu);
    let begin = at(4, "Begin", 160, 142, -22.0, screen);
    let elsewhere = at(5, "Quit", 300, 225, -105.0, other);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    let up = words(&["View Picture", "Play Again", "Quit"]);
    let menu_buttons = vec![view.clone(), again.clone(), quit.clone()];
    assert_eq!(targets.unlisted(&menu_buttons, &up), menu_buttons);
    assert_eq!(
        targets.unlisted(
            &[
                view.clone(),
                again.clone(),
                quit.clone(),
                begin.clone(),
                elsewhere.clone()
            ],
            &HashSet::new()
        ),
        [begin, elsewhere]
    );
    assert_eq!(targets.unlisted(&menu_buttons, &up), menu_buttons);
}

/// The PlayNav's pages and the sub-screen tutorial's arrows both draw `button.bclim`, a ◀
/// mirrored by its material on the right; the same texture lower down is a plate (spike 198).
#[test]
fn test_a_bare_button_in_the_top_bars_corners_is_the_page_arrows() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let mut drawn: HashSet<i64> = HashSet::new();
    for (i, (x, y)) in [(-140.0f32, 105.0f32), (140.0, 105.0), (0.0, 0.0)]
        .into_iter()
        .enumerate()
    {
        let button = group + 0x1000 * (i as i64 + 1);
        fake.pane(button, group);
        fake.pane_with_vtable(button + 0x200, button, Some(bounding));
        fake.pane_with_vtable(button + 0x400, button, Some(picture));
        memory.write(button + 0x200 + lyt::X, &x.to_le_bytes());
        memory.write(button + 0x200 + lyt::Y, &y.to_le_bytes());
        memory.write(
            button + 0x200 + lyt::WIDTH,
            &[30.0f32.to_le_bytes(), 30.0f32.to_le_bytes()].concat(),
        );
        drawn.insert(button + 0x400);
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| {
            Ok(if drawn.contains(&pane) {
                Some("button.bclim".to_string())
            } else {
                None
            })
        }),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x, t.y))
            .collect::<Vec<_>>(),
        [
            ("previous", 20, 15),
            ("next", 300, 15),
            ("button", 160, 120)
        ]
    );
}

/// Super Training's party under its Use panel: drawn as bright as ever, its buttons read 0,
/// and a tap on Breloom did nothing (spike 228).
#[test]
fn test_a_touch_area_whose_button_is_switched_off_is_left_out() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (work, group) = fake.screen(0x08200000);
    for (i, (x, name)) in [(-140.0f32, b"2q"), (140.0, b"2r")].into_iter().enumerate() {
        let button = group + 0x1000 * (i as i64 + 1);
        fake.pane(button, group);
        fake.pane_with_vtable(button + 0x200, button, Some(bounding));
        fake.pane_with_vtable(button + 0x400, button, Some(picture));
        memory.write(button + 0x200 + lyt::NAME, name);
        memory.write(button + 0x200 + lyt::X, &x.to_le_bytes());
        memory.write(
            button + 0x200 + lyt::WIDTH,
            &[40.0f32.to_le_bytes(), 30.0f32.to_le_bytes()].concat(),
        );
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(Some("slot.bclim".to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            images: Some(IndexMap::from([(
                "slot.bclim".to_string(),
                "slot".to_string(),
            )])),
            off: Some(Rc::new(move || {
                Ok(HashSet::from([(work, "2q".to_string())]))
            })),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x))
            .collect::<Vec<_>>(),
        [("slot", 300)]
    );
}

/// The DexNav switches off the icon of a species not caught, and it is said by its species
/// (ADR-0037): Ralts was left out with its button (or_movie27_dex_nav_regression).
#[test]
fn test_a_button_switched_off_whose_picture_is_said_all_the_same_is_offered() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (work, group) = fake.screen(0x08200000);
    let mut icons: IndexMap<i64, String> = IndexMap::new();
    for (i, (x, name, species)) in [
        (-140.0f32, b"2q", "Ralts"),
        (140.0, b"2r", "Zigzagoon caught"),
    ]
    .into_iter()
    .enumerate()
    {
        let button = group + 0x1000 * (i as i64 + 1);
        fake.pane(button, group);
        fake.pane_with_vtable(button + 0x200, button, Some(bounding));
        fake.pane_with_vtable(button + 0x400, button, Some(picture));
        memory.write(button + 0x200 + lyt::NAME, name);
        memory.write(button + 0x200 + lyt::X, &x.to_le_bytes());
        memory.write(
            button + 0x200 + lyt::WIDTH,
            &[40.0f32.to_le_bytes(), 30.0f32.to_le_bytes()].concat(),
        );
        icons.insert(button + 0x400, species.to_string());
    }
    fake.track().unwrap();
    let icons = Rc::new(icons);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            picture_name: Some({
                let icons = icons.clone();
                Rc::new(move |pane| Ok(icons.get(&pane).cloned()))
            }),
            off: Some(Rc::new(move || {
                Ok(HashSet::from([(work, "2q".to_string())]))
            })),
            said_off: Some({
                let icons = icons.clone();
                Rc::new(move |pane| Ok(icons.contains_key(&pane)))
            }),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x))
            .collect::<Vec<_>>(),
        [("Ralts", 20), ("Zigzagoon caught", 300)]
    );
}

/// The DexNav's magnifier over a hidden Pokémon holds a Poké Ball over one caught, and the same
/// magnifier with none over one never caught, which was said caught too (spike 195): by the ball
/// shown, never by the magnifier, nor by the ball hidden in its button.
#[test]
fn test_a_button_is_said_caught_only_while_it_shows_the_picture_that_says_so() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let button = group + 0x1000;
    let (area, magnifier, ball) = (button + 0x200, button + 0x400, button + 0x600);
    fake.pane(button, group);
    fake.pane_with_vtable(area, button, Some(bounding));
    fake.pane_with_vtable(magnifier, button, Some(picture));
    fake.pane_with_vtable(ball, magnifier, Some(picture));
    memory.write(
        area + lyt::WIDTH,
        &[120.0f32.to_le_bytes(), 120.0f32.to_le_bytes()].concat(),
    );
    fake.track().unwrap();
    let drawn: IndexMap<i64, String> = [
        (magnifier, "search_get_button.bclim".to_string()),
        (ball, "ball.bclim".to_string()),
    ]
    .into_iter()
    .collect();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(drawn.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            images: Some(
                [(
                    "search_get_button.bclim".to_string(),
                    "Hidden Pokémon".to_string(),
                )]
                .into_iter()
                .collect(),
            ),
            caught: HashSet::from(["ball.bclim".to_string()]),
            said_caught: Some(Rc::new(|words: &str| format!("{words} caught"))),
            ..Options::default()
        },
    );
    let names = |targets: &mut TouchTargets| -> Vec<String> {
        targets
            .targets()
            .unwrap()
            .into_iter()
            .map(|t| t.name)
            .collect()
    };
    assert_eq!(names(&mut targets), ["Hidden Pokémon caught"]);
    fake.visible(ball, false);
    fake.layouts.refresh();
    assert_eq!(names(&mut targets), ["Hidden Pokémon"]);
}

/// Touch mode over a bottom-screen layout drawing two of Super Training's training bags, a
/// Strength Bag in view and another off the screen's left edge, and a third picture, no touch
/// area holding any and a screen offering the bags: with those panes in order, and the root.
/// With `idle` the layout's buttons are locked, with `off` the Strength Bag's is switched off,
/// with `over` a layout drawn over it holds a touch area across the screen, and `anchor` is the
/// Strength Bag's base position, at a scale of 1.
fn offering(
    idle: bool,
    off: bool,
    over: bool,
    anchor: Option<u8>,
) -> (TouchTargets, Vec<i64>, i64) {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (work, group) = fake.screen(0x14B00000);
    let root = group - 0x200;
    memory.write(root + lyt::X, &(-5.0f32).to_le_bytes());
    let panes = vec![group + 0x100, group + 0x200, group + 0x300];
    for ((&pane, x), name) in panes
        .iter()
        .zip([-145.0f32, -245.0, -145.0])
        .zip([b"1d", b"1f", b"4e"])
    {
        fake.pane_with_vtable(pane, group, Some(picture));
        memory.write(pane + lyt::NAME, name);
        memory.write(pane + lyt::X, &x.to_le_bytes());
        memory.write(pane + lyt::Y, &76.0f32.to_le_bytes());
        memory.write(pane + lyt::HEIGHT, &30.0f32.to_le_bytes());
    }
    if over {
        let (menu, cover) = fake.screen(0x14C00000);
        memory.write(menu + lyt::WORK_LAYER, &1u16.to_le_bytes());
        fake.pane_with_vtable(cover + 0x100, cover, Some(bounding));
        memory.write(
            cover + 0x100 + lyt::WIDTH,
            &[320.0f32.to_le_bytes(), 240.0f32.to_le_bytes()].concat(),
        );
    }
    if let Some(anchor) = anchor {
        memory.write(panes[0] + lyt::ANCHOR, &[anchor]);
        memory.write(panes[0] + lyt::SCALE_X, &1.0f32.to_le_bytes());
        memory.write(panes[0] + lyt::SCALE_Y, &1.0f32.to_le_bytes());
    }
    fake.track().unwrap();
    let bags: Vec<i64> = panes[..2].to_vec();
    let targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            pictured: Some(Rc::new(move || {
                Ok(bags
                    .iter()
                    .map(|&pane| (pane, "Strength Bag".to_string()))
                    .collect())
            })),
            idle: Some(Rc::new(move || {
                Ok(if idle {
                    HashSet::from([work])
                } else {
                    HashSet::new()
                })
            })),
            off: Some(Rc::new(move || {
                Ok(if off {
                    HashSet::from([(work, "1d".to_string())])
                } else {
                    HashSet::new()
                })
            })),
            ..Options::default()
        },
    );
    (targets, panes, root)
}

/// Super Training's bags have no touch area, and a tap on the Strength Bag at its own place
/// less its root's opened its panel (omega_ruby_bottom-screen5).
#[test]
fn test_a_picture_a_screen_offers_is_a_target_where_it_is_drawn_if_on_the_screen() {
    let (mut targets, panes, root) = offering(false, false, false, None);
    assert_eq!(
        targets.targets().unwrap(),
        [Target {
            layer: 0,
            root,
            ..Target::new(panes[0], "Strength Bag", 20, 44, 76.0, 30.0)
        }]
    );
}

/// Super Training's bag hangs from its top, and a tap at its place missed it (spike 290).
#[test]
fn test_a_picture_offered_is_tapped_in_the_middle_of_what_it_draws() {
    let mut targets = offering(false, false, false, Some(0x11)).0; // the middle of its top
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.x, t.y))
            .collect::<Vec<_>>(),
        [(20, 59)]
    );
}

#[test]
fn test_a_picture_offered_is_left_out_while_its_layouts_buttons_are_locked() {
    assert!(
        offering(true, false, false, None)
            .0
            .targets()
            .unwrap()
            .is_empty()
    );
}

/// Under Super Training's Yes and No a tap on a bag did nothing (spike 228).
#[test]
fn test_a_picture_offered_is_left_out_while_its_button_is_switched_off() {
    assert!(
        offering(false, true, false, None)
            .0
            .targets()
            .unwrap()
            .is_empty()
    );
}

/// A tap lands on the layout drawn on top, as a touch area's does (`uncovered`).
#[test]
fn test_a_picture_offered_under_a_layout_drawn_over_it_is_left_out() {
    assert!(
        offering(false, false, true, None)
            .0
            .targets()
            .unwrap()
            .is_empty()
    );
}
/// Screen text names pictures as touch mode does: the Bag's party slots were offered as
/// "Torchic Torchic L14" and the Battle Maison's partners as "May May"
/// (or_multi_battle_partners).
#[test]
fn test_a_picture_screen_text_names_is_said_once() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let button = group + 0x1000;
    fake.pane(button, group);
    fake.pane_with_vtable(button + 0x200, button, Some(bounding));
    fake.pane_with_vtable(button + 0x400, button, Some(picture));
    memory.write(
        button + 0x200 + lyt::WIDTH,
        &[40.0f32.to_le_bytes(), 40.0f32.to_le_bytes()].concat(),
    );
    fake.track().unwrap();
    let words = vec![ScreenText::new(button + 0x400, "May", false)];
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            picture_name: Some(Rc::new(move |pane| {
                Ok((pane == button + 0x400).then(|| "May".to_string()))
            })),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>(),
        ["May"]
    );
}

/// The Pokémon-Amie page's PLAY is a picture of its word inside the touch area behind its
/// menu, which closes it: the backdrop took PLAY's word, and PLAY was left out (spike 198).
#[test]
fn test_a_button_the_game_names_inside_the_menus_backdrop_is_its_own() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let menu = group + 0x1000;
    let (backdrop, behind, play, area) = (menu + 0x200, menu + 0x400, menu + 0x600, menu + 0x800);
    fake.pane(menu, group);
    fake.pane_with_vtable(backdrop, menu, Some(bounding));
    fake.pane_with_vtable(behind, menu, Some(picture));
    fake.pane_with_vtable(play, menu, Some(picture));
    fake.pane_with_vtable(area, play, Some(bounding));
    memory.write(
        backdrop + lyt::WIDTH,
        &[320.0f32.to_le_bytes(), 180.0f32.to_le_bytes()].concat(),
    );
    for pane in [play, area] {
        memory.write(pane + lyt::Y, &(-61.0f32).to_le_bytes());
    }
    memory.write(
        area + lyt::WIDTH,
        &[90.0f32.to_le_bytes(), 54.0f32.to_le_bytes()].concat(),
    );
    fake.track().unwrap();
    let drawn: IndexMap<i64, String> = IndexMap::from([
        (behind, "msg_win_c.bclim".to_string()),
        (play, "kwg_button01.bclim".to_string()),
    ]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(drawn.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            images: Some(IndexMap::from([(
                "kwg_button01.bclim".to_string(),
                "PLAY".to_string(),
            )])),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x, t.y))
            .collect::<Vec<_>>(),
        [("close", 160, 120), ("PLAY", 160, 181)]
    );
}

fn floats(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// Super Training's carousel moves its party's pictures while their touch areas and parents
/// stay put, and a tap selects what is drawn there: the middle was said "Breloom" with Sceptile
/// drawn in it (2026-10-10, live from omega_ruby_bottom-screen5's end).
#[test]
fn test_a_touch_area_is_named_by_the_picture_now_lying_in_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let mut pictures: IndexMap<i64, String> = IndexMap::new();
    let mut places: Vec<i64> = Vec::new();
    for (i, (x, name)) in [(-80.0f32, "Sceptile"), (0.0, "Latios"), (80.0, "Breloom")]
        .into_iter()
        .enumerate()
    {
        let parent = group + 0x1000 * (i as i64 + 1);
        fake.pane(parent, group);
        fake.pane_with_vtable(parent + 0x200, parent, Some(bounding));
        fake.pane_with_vtable(parent + 0x400, parent, Some(picture));
        for pane in [parent + 0x200, parent + 0x400] {
            memory.write(pane + lyt::SCALE_X, &floats(&[1.0]));
            memory.write(pane + lyt::SCALE_Y, &floats(&[1.0]));
            memory.write(pane + lyt::WIDTH, &floats(&[40.0, 30.0]));
        }
        for pane in [parent + 0x200, parent + 0x400] {
            memory.write(pane + lyt::X, &floats(&[x]));
        }
        pictures.insert(parent + 0x400, name.to_string());
        places.push(parent + 0x400);
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            picture_name: Some(Rc::new(move |pane| Ok(pictures.get(&pane).cloned()))),
            ..Options::default()
        },
    );
    let named = |targets: &mut TouchTargets| -> IndexMap<i64, String> {
        targets
            .targets()
            .unwrap()
            .into_iter()
            .map(|t| (t.x, t.name))
            .collect()
    };
    assert_eq!(
        named(&mut targets),
        IndexMap::from([
            (80, "Sceptile".to_string()),
            (160, "Latios".to_string()),
            (240, "Breloom".to_string())
        ])
    );
    for (pane, x) in [(places[0], 80.0f32), (places[2], -80.0)] {
        memory.write(pane + lyt::X, &floats(&[x]));
    }
    fake.layouts.refresh();
    let after = named(&mut targets);
    assert_eq!(
        (
            after[&80].as_str(),
            after[&160].as_str(),
            after[&240].as_str()
        ),
        ("Breloom", "Latios", "Sceptile")
    );
    // Its own picture 53 off its middle, and the one in its middle drawn mirrored as it rests, its
    // touch area with it, which then holds its own picture: said by the one in its middle
    // (as_st_graveler_barrier).
    memory.write(places[0] + lyt::X, &floats(&[-27.0]));
    fake.layouts.refresh();
    assert_eq!(named(&mut targets)[&80], "Breloom");
    for pane in [places[2], group + 0x1000 + 0x200] {
        memory.write(pane + lyt::SCALE_X, &floats(&[-0.3]));
    }
    fake.layouts.refresh();
    assert_eq!(named(&mut targets)[&80], "Breloom");
    // Its own picture lying in it is its name, as the DexNav's icons are, whatever else lies there.
    for pane in [places[2], group + 0x1000 + 0x200] {
        memory.write(pane + lyt::SCALE_X, &floats(&[1.0]));
    }
    memory.write(places[0] + lyt::X, &floats(&[-62.0]));
    fake.layouts.refresh();
    assert_eq!(named(&mut targets)[&80], "Sceptile");
}

/// Amie's Interior Items move a page's pictures out from under touch areas that stay put, and
/// a slot empty on the next page was still said by the item it had held (or_pokemon_me2).
#[test]
fn test_a_touch_area_whose_picture_has_moved_away_is_not_said_by_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let parent = group + 0x1000;
    let (area, item) = (parent + 0x200, parent + 0x400);
    fake.pane(parent, group);
    fake.pane_with_vtable(area, parent, Some(bounding));
    fake.pane_with_vtable(item, parent, Some(picture));
    for pane in [area, item] {
        memory.write(pane + lyt::SCALE_X, &floats(&[1.0, 1.0]));
        memory.write(pane + lyt::WIDTH, &floats(&[40.0, 40.0]));
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            picture_name: Some(Rc::new(move |pane| {
                Ok((pane == item).then(|| "Leaf Cushion".to_string()))
            })),
            ..Options::default()
        },
    );
    let names = |targets: &mut TouchTargets| -> Vec<String> {
        targets
            .targets()
            .unwrap()
            .into_iter()
            .map(|t| t.name)
            .collect()
    };
    assert_eq!(names(&mut targets), ["Leaf Cushion"]);
    memory.write(item + lyt::X, &floats(&[280.0]));
    fake.layouts.refresh();
    assert!(names(&mut targets).is_empty());
}

/// Amie's decorate screen: a bar hanging from the root under its two tabs and its exit named
/// the exit by the tabs' words, and was offered at its middle, on a tab (x_pokemon-me).
#[test]
fn test_the_screens_bar_neither_names_a_button_nor_is_offered_over_one() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (bar, tab, back) = (root + 0x1000, root + 0x2000, root + 0x3000);
    let (tab_picture, tab_words, tab_touch, back_touch) =
        (tab + 0x200, tab + 0x400, tab + 0x600, back + 0x200);
    for (pane, parent, kind, x, size) in [
        (bar, root, Some(bounding), 0.0f32, [320.0f32, 30.0]),
        (tab, root, None, 0.0, [100.0, 25.0]),
        (tab_picture, tab, Some(picture), 0.0, [100.0, 25.0]),
        (tab_words, tab, Some(textbox), 0.0, [90.0, 20.0]),
        (tab_touch, tab, Some(bounding), 0.0, [100.0, 25.0]),
        (back, root, Some(picture), 145.0, [30.0, 30.0]),
        (back_touch, back, Some(bounding), 145.0, [30.0, 30.0]),
    ] {
        match kind {
            Some(kind) => fake.pane_with_vtable(pane, parent, Some(kind)),
            None => fake.pane(pane, parent),
        }
        memory.write(pane + lyt::X, &floats(&[x]));
        memory.write(pane + lyt::Y, &floats(&[-105.0]));
        memory.write(pane + lyt::WIDTH, &floats(&size));
    }
    fake.track().unwrap();
    let words = vec![ScreenText::new(tab_words, "Poké Puffs", false)];
    let drawn: IndexMap<i64, String> = IndexMap::from([
        (tab_picture, "button_system.bclim".to_string()),
        (back, "button_back.bclim".to_string()),
    ]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(move |pane| {
            Ok(if pane == tab_words {
                "Poké Puffs".to_string()
            } else {
                String::new()
            })
        }),
        Rc::new(move |pane| Ok(drawn.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x))
            .collect::<Vec<_>>(),
        [("Poké Puffs", 160), ("return", 305)]
    );
}

/// In the AreaNav a tap on a place on its map chooses it; its bar, drawn at the map's layer,
/// takes a tap on a place under it, and a place off the screen is none (or_area_nav). On the
/// field, where the map is a window, no place is offered. X's Town Map is another picture.
#[test]
fn test_the_areanavs_places_are_offered_by_name_where_a_tap_reaches_them() {
    let mut images = touch_targets::MAPS.to_vec();
    images.sort();
    for image in images {
        areanav_places(image);
    }
}

/// One case of the test above: the map drawn as `image`.
fn areanav_places(image: &'static str) {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (_bar_work, bar) = fake.screen_with(0x08300000, false, false);
    let land = root + 0x1000;
    fake.pane_with_vtable(land, root, Some(picture));
    for (pane, parent, kind, name, x, y, size) in [
        (
            land + 0x200,
            land,
            bounding,
            &b"m"[..],
            -100.0f32,
            -25.0f32,
            [11.0f32, 11.0],
        ),
        (
            land + 0x400,
            land,
            bounding,
            b"1p",
            -20.0,
            -105.0,
            [22.0, 11.0],
        ),
        (
            land + 0x600,
            land,
            bounding,
            b"zz",
            200.0,
            0.0,
            [11.0, 11.0],
        ),
        (
            bar + 0x1000,
            bar,
            bounding,
            b"5x",
            0.0,
            -105.0,
            [320.0, 30.0],
        ),
    ] {
        fake.pane_with_vtable(pane, parent, Some(kind));
        memory.write(pane + lyt::NAME, name);
        memory.write(pane + lyt::X, &floats(&[x]));
        memory.write(pane + lyt::Y, &floats(&[y]));
        memory.write(pane + lyt::WIDTH, &floats(&size));
    }
    fake.track().unwrap();
    let places: IndexMap<String, String> =
        [("m", "Route 101"), ("1p", "Route 102"), ("zz", "Route 103")]
            .into_iter()
            .map(|(pane, place)| (pane.to_string(), place.to_string()))
            .collect();
    let shown: Rc<RefCell<IndexMap<String, String>>> = Rc::new(RefCell::new(IndexMap::new()));
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok((pane == land).then(|| image.to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            places: Some({
                let shown = shown.clone();
                Rc::new(move || Ok(Rc::new(shown.borrow().clone())))
            }),
            ..Options::default()
        },
    );
    assert_eq!(targets.targets().unwrap(), []);
    shown.borrow_mut().extend(places);
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x, t.y))
            .collect::<Vec<_>>(),
        [("Route 101", 60, 145)]
    );
}

/// The Pokémon-Amie menu's backdrop, a touch area over the whole page, hangs from a pane
/// holding no picture of a Pokémon, and was said "Sceptile" by the one lying within it from
/// another pane, rather than "close" (omega_ruby_bottom-screen2: `68` in `f`, the Pokémon's
/// picture in `8`).
#[test]
fn test_a_touch_area_holding_no_such_picture_is_not_named_by_one_lying_in_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, group) = fake.screen(0x08200000);
    let (backdrop, pokemon) = (group + 0x1200, group + 0x2200);
    fake.pane(group + 0x1000, group);
    fake.pane(group + 0x2000, group);
    fake.pane_with_vtable(backdrop, group + 0x1000, Some(bounding));
    fake.pane_with_vtable(pokemon, group + 0x2000, Some(picture));
    for (pane, (width, height)) in [(backdrop, (320.0f32, 180.0f32)), (pokemon, (40.0, 30.0))] {
        memory.write(pane + lyt::SCALE_X, &floats(&[1.0]));
        memory.write(pane + lyt::SCALE_Y, &floats(&[1.0]));
        memory.write(pane + lyt::WIDTH, &floats(&[width, height]));
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            picture_name: Some(Rc::new(move |pane| {
                Ok((pane == pokemon).then(|| "Sceptile".to_string()))
            })),
            ..Options::default()
        },
    );
    assert!(targets.targets().unwrap().is_empty());
}

/// Amie's strip across its top bar, `3t`, hangs from the layout's root over its bar of Poké
/// Puffs, each a button of its own, and took the Sweet Poké Puff's name, and kept it with the
/// bar hidden (or_amie_pokepuffs).
#[test]
fn test_a_touch_area_is_named_by_no_picture_of_a_button_inside_it_nor_one_hidden() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (strip, bar, puff, area) = (root + 0x1000, root + 0x2000, root + 0x3000, root + 0x4000);
    fake.pane_with_vtable(strip, root, Some(bounding));
    fake.pane(bar, root);
    fake.pane_with_vtable(puff, bar, Some(picture));
    fake.pane_with_vtable(area, puff, Some(bounding));
    for (pane, (width, height)) in [
        (strip, (320.0f32, 50.0f32)),
        (puff, (40.0, 40.0)),
        (area, (40.0, 40.0)),
    ] {
        memory.write(pane + lyt::SCALE_X, &floats(&[1.0, 1.0]));
        memory.write(pane + lyt::WIDTH, &floats(&[width, height]));
    }
    memory.write(strip + lyt::X, &floats(&[-160.0]));
    for pane in [puff, area] {
        memory.write(pane + lyt::X, &floats(&[-65.0]));
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            picture_name: Some(Rc::new(move |pane| {
                Ok((pane == puff).then(|| "Sweet Poké Puff".to_string()))
            })),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x))
            .collect::<Vec<_>>(),
        [("Sweet Poké Puff", 95)]
    );
    fake.visible(bar, false);
    fake.layouts.refresh();
    assert!(targets.targets().unwrap().is_empty());
}

/// Pokémon-Amie's Poké Puffs are dragged to the Pokémon: Shift holds a touch on the puff said,
/// the keys carry it to each target they say, the Pokémon at its mouth, and letting go of Shift
/// lets go of it there; a tap meanwhile touches nothing (ADR-0009). Carried to the Pokémon's
/// middle, the puff covered Pikachu's eyes and fell (or_amie_dragging_puffs).
#[test]
fn test_a_drag_holds_the_target_named_carries_it_with_the_keys_and_lets_go() {
    let puff = Target::new(1, "Sweet Poké Puff", 95, 23, 97.0, 40.0);
    let pokemon = Target {
        path: vec![(110, 110), (210, 110)],
        seconds: 3.0,
        drop: Some((160, 157)),
        ..Target::new(2, "stroke Pikachu", 160, 120, 0.0, 240.0)
    };
    let mut screen = Screen::new(vec![puff, pokemon]);
    assert_eq!(screen.press(touch::ITEM_READ), "Sweet Poké Puff");
    assert_eq!(screen.targets.picked(), None);
    assert!(screen.press(touch::DRAG) == "holding Sweet Poké Puff" && screen.targets.holding());
    assert_eq!(screen.targets.picked().as_deref(), Some("Sweet Poké Puff"));
    assert!(screen.press(touch::DRAG).is_empty() && screen.press(touch::TAP).is_empty());
    assert_eq!(screen.press(touch::ITEM_NEXT), "stroke Pikachu");
    assert_eq!(screen.press(touch::ITEM_READ), "stroke Pikachu");
    assert!(screen.targets.drop() == "let go on stroke Pikachu" && !screen.targets.holding());
    assert_eq!(screen.targets.picked(), None);
    assert_eq!(screen.targets.drop(), "");
    assert_eq!(
        *screen.pressed.touches.borrow(),
        [("hold", 95, 23), ("move", 160, 157), ("release", 0, 0)]
    );
    assert_eq!(screen.tapped(), []);
}

/// A target a screen's own key moves is chosen there, and a drag picked up goes with it.
#[test]
fn test_a_target_a_screens_key_moves_carries_a_drag_wherever_it_goes() {
    let mut screen = Screen::new(vec![Target::new(2, "stylus, head", 160, 120, 0.0, 240.0)]);
    assert_eq!(screen.targets.choose(2).unwrap(), "stylus, head");
    assert_eq!(screen.press(touch::DRAG), "holding stylus, head");
    screen.found.borrow_mut()[0] = Target::new(2, "stylus, head", 166, 120, 0.0, 240.0);
    assert_eq!(screen.targets.choose(2).unwrap(), "stylus, head");
    screen.found.borrow_mut()[0] = Target::new(2, "stylus, body", 166, 126, 0.0, 240.0);
    assert!(
        screen.targets.choose(2).unwrap() == "stylus, body"
            && screen.targets.choose(2).unwrap() == "stylus, body"
    );
    assert_eq!(screen.targets.choose(3).unwrap(), ""); // nothing there to choose
    assert_eq!(screen.targets.drop(), "let go on stylus, body");
    assert_eq!(
        *screen.pressed.touches.borrow(),
        [
            ("hold", 160, 120),
            ("move", 166, 120),
            ("move", 166, 126),
            ("release", 0, 0)
        ]
    );
    // Moved with nothing picked up, it is only chosen: a tap taps where it is now.
    screen.found.borrow_mut()[0] = Target::new(2, "stylus, head", 100, 90, 0.0, 240.0);
    screen.targets.choose(2).unwrap();
    screen.press(touch::TAP);
    assert!(screen.tapped() == [(100, 90)] && screen.pressed.touches.borrow().len() == 4);
}

const CHIN: Ends = ((150, 120), (170, 120));

fn stylus(x: i64, ends: Ends) -> Target {
    Target {
        rub: Some(ends),
        ..Target::new(2, "stylus, chin", x, 120, 0.0, 240.0)
    }
}

/// Pokémon-Amie's stylus: a tap rubs it about a second, and another tap
/// or a move of the stylus before the second is out carries the rub on, never lifting, as Amie
/// counts a pet afresh at every press (spike 287).
#[test]
fn test_a_tap_on_a_target_rubbed_rubs_a_second_and_a_move_carries_it_on() {
    let mut screen = Screen::new(vec![stylus(160, CHIN)]);
    assert!(
        screen.targets.choose(2).unwrap() == "stylus, chin"
            && screen.pressed.rubs.borrow().is_empty()
    );
    assert_eq!(screen.press(touch::TAP), "");
    assert_eq!(
        *screen.pressed.rubs.borrow(),
        [(CHIN, Some(touch::RUB_SECONDS), 0.0)]
    );
    screen.found.borrow_mut()[0] = stylus(166, ((156, 120), (176, 120)));
    screen.targets.carry(2).unwrap();
    assert!(
        *screen.pressed.rubbed_on.borrow() == [((156, 120), (176, 120))]
            && screen.pressed.rubs.borrow().len() == 1
    );
    screen.targets.carry(2).unwrap(); // the ends as they were: nothing sent again
    assert!(
        screen.pressed.rubbed_on.borrow().len() == 1
            && screen.tapped().is_empty()
            && screen.pressed.touches.borrow().is_empty()
    );
}

/// or_amie_moods: walked off the stylus onto "return", a tap still petted, as the
/// stylus kept on its part chose itself again each time it moved. Carried on, it chooses
/// nothing; a tap's rub goes on with it only while the stylus is chosen.
#[test]
fn test_a_target_the_screen_moves_takes_nothing_from_the_target_chosen() {
    let back = Target::new(3, "return", 285, 223, -103.0, 30.0);
    let mut screen = Screen::new(vec![stylus(160, CHIN), back]);
    screen.targets.choose(2).unwrap();
    screen.press(touch::TAP);
    assert_eq!(screen.press(touch::ITEM_NEXT), "return");
    screen.found.borrow_mut()[0] = stylus(166, ((156, 120), (176, 120)));
    screen.targets.carry(2).unwrap();
    // not carried on: return is chosen
    assert!(
        screen.pressed.rubs.borrow().len() == 1 && screen.pressed.rubbed_on.borrow().is_empty()
    );
    screen.press(touch::TAP);
    assert_eq!(screen.tapped(), [(285, 223)]);
}

/// ADR-0009: a touch only on the player's tap or drag. A beckon tapped in a tap's second
/// ended its rub, and the next arrow, choosing the stylus where it had moved, pressed again
/// (a review of feat/amie-greys, 2026-11-08): whether a rub lasts is the screen's to say.
#[test]
fn test_a_rub_another_touch_ended_is_not_carried_on() {
    let beckon = Target {
        path: vec![(160, 130)],
        seconds: 0.4,
        ..Target::new(1, "beckon", 160, 120, 0.0, 240.0)
    };
    let mut screen = Screen::new(vec![beckon, stylus(160, CHIN)]);
    screen.targets.choose(2).unwrap();
    screen.press(touch::TAP);
    screen.press(touch::ITEM_PREVIOUS);
    screen.press(touch::TAP);
    screen.found.borrow_mut()[1] = stylus(166, ((156, 120), (176, 120)));
    screen.targets.choose(2).unwrap();
    screen.targets.carry(2).unwrap();
    assert!(
        screen.pressed.rubs.borrow().len() == 1 && screen.pressed.rubbed_on.borrow().is_empty()
    );
}

/// Held, the drag rubs once the key has been down a moment, Shift alone being a screen
/// reader's key as well (ADR-0009); toggled, at once. Moved, the rub goes with the stylus; let
/// go, it lifts.
#[test]
fn test_a_drag_on_a_target_rubbed_rubs_until_let_go() {
    let mut screen = Screen::new(vec![stylus(160, CHIN)]);
    screen.targets.choose(2).unwrap();
    assert_eq!(screen.press(touch::DRAG), "holding stylus, chin");
    assert_eq!(
        *screen.pressed.rubs.borrow(),
        [(CHIN, None, touch::RUB_DELAY)]
    );
    screen.found.borrow_mut()[0] = stylus(166, ((156, 120), (176, 120)));
    screen.targets.choose(2).unwrap();
    assert_eq!(
        *screen.pressed.rubbed_on.borrow(),
        [((156, 120), (176, 120))]
    );
    assert_eq!(screen.press(touch::TAP), ""); // a tap while the drag rubs touches nothing more
    assert_eq!(screen.targets.drop(), "let go on stylus, chin");
    assert!(
        *screen.pressed.touches.borrow() == [("release", 0, 0)]
            && screen.pressed.rubs.borrow().len() == 1
    );
    let mut toggled = Screen::dragging(vec![stylus(160, CHIN)], "toggle");
    toggled.targets.choose(2).unwrap();
    toggled.press(touch::DRAG);
    assert_eq!(*toggled.pressed.rubs.borrow(), [(CHIN, None, 0.0)]);
}

/// ADR-0009 as amended 2026-10-28: Shift alone picks up, and Shift pressed and let go to pause a
/// screen reader would otherwise tap; Berry Picker's tree drops a berry tapped (spike 260).
#[test]
fn test_a_drag_let_go_where_it_was_picked_up_touches_nothing() {
    let mut screen = Screen::new(bar());
    screen.start();
    assert_eq!(screen.press(touch::DRAG), "holding POKÉMON");
    assert_eq!(screen.targets.drop(), "let go on POKÉMON");
    let pressed = &screen.pressed;
    assert!(
        pressed.touches.borrow().is_empty()
            && pressed.tapped.borrow().is_empty()
            && pressed.slid.borrow().is_empty()
    );
}

/// Saying "holding" and "let go on" slowed a timed game; the game's own sounds say
/// it, and nothing names what was picked up.
#[test]
fn test_with_feedback_sounds_a_drag_is_heard_not_said() {
    let played: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let kept = played.clone();
    let mut screen = Screen::walk(
        bar(),
        true,
        true,
        false,
        None,
        Some(Rc::new(move |up| kept.borrow_mut().push(up))),
        DRAG_HOLD,
    );
    screen.start();
    assert!(screen.press(touch::DRAG).is_empty() && screen.targets.holding());
    assert_eq!(screen.press(touch::ITEM_NEXT), "POKÉDEX");
    assert!(screen.targets.drop().is_empty() && *played.borrow() == [true, false]);
}

/// ADR-0009 as amended 2026-10-28: in Berry Picker a berry carried over a Pokémon wanting another
/// sends it off at once (spike 260), so the keys only choose, and letting go drags the berry
/// straight from the tree to the Pokémon chosen.
#[test]
fn test_where_the_screen_drags_on_letting_go_nothing_moves_until_then() {
    let berry = Target::new(1, "Pinap Berry", 268, 40, 80.0, 40.0);
    let other = Target::new(2, "Gyarados wants Razz Berry", 56, 215, -95.0, 50.0);
    let wants = Target::new(3, "Pikachu wants Pinap Berry", 160, 215, -95.0, 50.0);
    let mut screen = Screen::with_options(vec![berry, other, wants], true, true, true, None);
    screen.start();
    assert_eq!(screen.press(touch::DRAG), "holding Pinap Berry");
    assert_eq!(screen.press(touch::ITEM_NEXT), "Gyarados wants Razz Berry");
    assert_eq!(screen.press(touch::ITEM_NEXT), "Pikachu wants Pinap Berry");
    assert!(screen.pressed.touches.borrow().is_empty() && screen.pressed.slid.borrow().is_empty());
    assert_eq!(screen.targets.drop(), "let go on Pikachu wants Pinap Berry");
    assert_eq!(
        *screen.pressed.slid.borrow(),
        [vec![(268, 40), (268, 40), (160, 215), (160, 215)]]
    );
    assert!(screen.pressed.touches.borrow().is_empty() && !screen.targets.holding());
}

/// The drag was asked for shorter (2026-10-29): 0.15 s fed the most berries at full speed, and a
/// drag of a game frame and a half a third fed few (spike 260), so at a lower speed limit, as a
/// player sets for a higher score, it takes as much longer.
#[test]
fn test_a_drag_made_on_letting_go_lasts_as_many_of_the_games_frames_at_any_speed() {
    let speed = Rc::new(Cell::new(1.0));
    let berry = Target::new(1, "Pinap Berry", 268, 40, 80.0, 40.0);
    let wants = Target::new(3, "Pikachu wants Pinap Berry", 160, 215, -95.0, 50.0);
    let pace: Rc<dyn Fn() -> f64> = {
        let speed = speed.clone();
        Rc::new(move || speed.get())
    };
    let screen = Screen::with_options(
        vec![berry.clone(), wants.clone()],
        true,
        true,
        true,
        Some(pace),
    );
    assert_eq!(
        screen.targets.give(&berry, &wants),
        "let go on Pikachu wants Pinap Berry"
    );
    speed.set(0.3);
    screen.targets.give(&berry, &wants);
    assert_eq!(
        *screen.pressed.seconds.borrow(),
        [touch::DROP_SECONDS, touch::DROP_SECONDS / 0.3]
    );
    assert_eq!(touch::DROP_SECONDS, 0.15);
}

/// Pokémon-Amie's Pokémon is stroked, not tapped: its target's key slides along the path
/// (spike 200).
#[test]
fn test_a_stroke_slides_along_its_path_where_a_tap_would_press() {
    let stroke = Target {
        path: vec![(110, 110), (210, 110)],
        seconds: 3.0,
        ..Target::new(1, "stroke Sceptile", 160, 120, 0.0, 240.0)
    };
    let mut screen = Screen::new(vec![stroke]);
    assert_eq!(screen.press(touch::TAP), "stroke Sceptile");
    assert_eq!(screen.press(touch::TAP), "");
    assert_eq!(
        *screen.pressed.slid.borrow(),
        [vec![(110, 110), (210, 110)]]
    );
    assert!(*screen.pressed.seconds.borrow() == [3.0] && screen.tapped().is_empty());
}

/// Amie's beckon and its Pokémon brought between the screens: its still picture is taken
/// anew, and only for the press itself, not as touch mode comes to the target.
#[test]
fn test_a_target_that_moves_what_the_screen_shows_is_told_it_has_been_pressed() {
    let told: Rc<RefCell<Vec<i64>>> = Rc::new(RefCell::new(Vec::new()));
    let kept = told.clone();
    let beckon = Target {
        path: vec![(160, 130)],
        seconds: 0.4,
        after: touch::After(Some(Rc::new(move || kept.borrow_mut().push(1)))),
        ..Target::new(1, "beckon Sceptile", 160, 120, 0.0, 240.0)
    };
    let mut screen = Screen::new(vec![beckon]);
    screen.press(touch::TAP);
    assert!(told.borrow().is_empty());
    screen.press(touch::TAP);
    assert_eq!(*told.borrow(), [1]);
}

/// A pane at (x, y) from the layout's middle, up the screen, as big as given and drawn from its
/// middle at its own size.
#[allow(clippy::too_many_arguments)]
fn placed(
    fake: &FakeLayouts,
    pane: i64,
    parent: i64,
    kind: Option<i64>,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) {
    fake.pane_with_vtable(pane, parent, kind);
    fake.memory
        .write(pane + lyt::WIDTH, &floats(&[width, height]));
    for (offset, value) in [
        (lyt::X, x),
        (lyt::Y, y),
        (lyt::SCALE_X, 1.0),
        (lyt::SCALE_Y, 1.0),
    ] {
        fake.memory.write(pane + offset, &floats(&[value]));
    }
    fake.memory.write(pane + lyt::ANCHOR, &[0x04]);
}

/// `ScreenText(box, text, False, root=root)`.
fn text_in(r#box: i64, text: &str, root: i64) -> ScreenText {
    ScreenText {
        root,
        ..ScreenText::new(r#box, text, false)
    }
}

/// The PSS's menu draws Battle as an icon, its touch area under it, and writes "Battle" below
/// it, hanging from the menu's backdrop: touch mode said "pss taisen" (or_pss_singleplayer). An
/// icon with only another pane's words under it keeps its picture's words, as Amie's games menu's
/// first button does, and one the data names its word. ADR-0013: the label is among the words
/// naming a target, which the field's bottom screen leaves to touch mode.
#[test]
fn test_an_icon_the_data_does_not_name_is_named_by_the_words_under_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let [backdrop, battle, label, wonder, back, other] =
        [1, 2, 3, 4, 5, 6].map(|i: i64| root + 0x1000 * i);
    placed(&fake, backdrop, root, Some(picture), 0.0, 0.0, 320.0, 240.0);
    placed(
        &fake,
        battle,
        backdrop,
        Some(picture),
        -70.0,
        70.0,
        40.0,
        40.0,
    );
    placed(
        &fake,
        battle + 0x200,
        battle,
        Some(bounding),
        -70.0,
        65.0,
        60.0,
        50.0,
    );
    placed(
        &fake,
        label,
        backdrop,
        Some(textbox),
        -70.0,
        35.0,
        120.0,
        30.0,
    );
    placed(
        &fake,
        wonder,
        backdrop,
        Some(picture),
        70.0,
        0.0,
        40.0,
        40.0,
    );
    placed(
        &fake,
        wonder + 0x200,
        wonder,
        Some(bounding),
        70.0,
        -5.0,
        60.0,
        50.0,
    );
    placed(&fake, back, root, Some(picture), 145.0, -105.0, 30.0, 30.0);
    placed(
        &fake,
        back + 0x200,
        back,
        Some(bounding),
        145.0,
        -105.0,
        40.0,
        30.0,
    );
    placed(&fake, other, root, None, 70.0, -35.0, 120.0, 30.0);
    placed(
        &fake,
        other + 0x200,
        other,
        Some(textbox),
        70.0,
        -35.0,
        120.0,
        30.0,
    );
    fake.track().unwrap();
    let words = vec![
        text_in(label, "Battle", root),
        text_in(other + 0x200, "Head It", root),
    ];
    let drawn: IndexMap<i64, &str> = IndexMap::from([
        (battle, "pss_taisen_icon.bclim"),
        (wonder, "pss_random_icon.bclim"),
        (back, "return_pss.bclim"),
    ]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(drawn.get(&pane).map(|image| image.to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>(),
        ["Battle", "pss random", "return"]
    );
    assert_eq!(targets.button_words().unwrap(), HashSet::from([label]));
}

/// The PSS's Favorites List hangs its return's touch area from the bar along the bottom, and
/// it was said "touch bar" (or_pss_singleplayer).
#[test]
fn test_a_touch_area_is_named_by_the_picture_lying_in_it_not_the_bar_it_hangs_from() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (bar, back) = (root + 0x1000, root + 0x2000);
    placed(&fake, bar, root, Some(picture), 0.0, -105.0, 320.0, 30.0);
    placed(&fake, back, bar, Some(picture), 145.0, -105.0, 30.0, 30.0);
    placed(
        &fake,
        bar + 0x200,
        bar,
        Some(bounding),
        145.0,
        -105.0,
        40.0,
        30.0,
    );
    fake.track().unwrap();
    let drawn: IndexMap<i64, &str> =
        IndexMap::from([(bar, "touch_bar.bclim"), (back, "return_pss.bclim")]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(drawn.get(&pane).map(|image| image.to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>(),
        ["return"]
    );
}

/// ADR-0013: the field's bottom screen leaves a button's words to touch mode, and only a
/// button's. The AreaNav's window on the field says the place as the field comes back, the
/// DexNav's panel "It couldn't be found nearby", the BuzzNav's its news: each a touch area as
/// large as most of the screen, holding a button of its own, NEXT.
#[test]
fn test_the_words_of_a_touch_area_over_half_the_screen_are_the_screens() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, textbox) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::TEXTBOX_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (panel, next) = (root + 0x1000, root + 0x2000);
    placed(&fake, panel, root, None, -35.0, 15.0, 250.0, 210.0);
    placed(
        &fake,
        panel + 0x200,
        panel,
        Some(textbox),
        -35.0,
        60.0,
        230.0,
        60.0,
    );
    placed(
        &fake,
        panel + 0x400,
        panel,
        Some(bounding),
        -35.0,
        15.0,
        250.0,
        210.0,
    );
    placed(&fake, next, panel, None, -35.0, -20.0, 150.0, 30.0);
    placed(
        &fake,
        next + 0x200,
        next,
        Some(textbox),
        -35.0,
        -20.0,
        60.0,
        20.0,
    );
    placed(
        &fake,
        next + 0x400,
        next,
        Some(bounding),
        -35.0,
        -20.0,
        150.0,
        30.0,
    );
    fake.track().unwrap();
    let words = vec![
        text_in(panel + 0x200, "Welcome to BuzzNav!", root),
        text_in(next + 0x200, "NEXT", root),
    ];
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets.button_words().unwrap(),
        HashSet::from([next + 0x200])
    );
}

/// ADR-0013, amended 2026-11-24: the Pokédex's registration said "Rotate Zoom Next" after each
/// entry (or_groudon_master_ball), and touch mode offers nothing in the Pokédex. Its Next is a
/// button all the same, and its arrows, touch areas no word names, are named by nothing and
/// logged by nothing.
#[test]
fn test_a_buttons_words_are_known_where_touch_mode_offers_nothing() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, textbox) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::TEXTBOX_CLASS),
    );
    let window = classes.add(lyt::WINDOW_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (arrow, next) = (root + 0x1000, root + 0x2000);
    placed(&fake, arrow, root, None, -140.0, -103.0, 30.0, 30.0);
    placed(
        &fake,
        arrow + 0x200,
        arrow,
        Some(bounding),
        -140.0,
        -103.0,
        30.0,
        30.0,
    );
    placed(&fake, next, root, None, 115.0, -103.0, 90.0, 30.0);
    placed(
        &fake,
        next + 0x200,
        next,
        Some(window),
        115.0,
        -103.0,
        90.0,
        30.0,
    );
    placed(
        &fake,
        next + 0x400,
        next + 0x200,
        Some(textbox),
        120.0,
        -103.0,
        70.0,
        20.0,
    );
    placed(
        &fake,
        next + 0x600,
        next,
        Some(bounding),
        115.0,
        -103.0,
        90.0,
        30.0,
    );
    fake.track().unwrap();
    let words = vec![text_in(next + 0x400, "Next", root)];
    let logged: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let log = logged.clone();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(move |line: &str| log.borrow_mut().push(line.to_string())),
        Options {
            offered: Some(Rc::new(|| false)),
            ..Options::default()
        },
    );
    assert!(targets.targets().unwrap().is_empty());
    assert_eq!(
        targets.button_words().unwrap(),
        HashSet::from([next + 0x400])
    );
    assert!(logged.borrow().is_empty());
}

/// A ▶ beside the menu's right edge on its first page, a ◀ beside its left on its second, said
/// "arrow" (or_pss_singleplayer).
#[test]
fn test_the_pss_menus_arrow_turns_the_page_by_its_side() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    for (i, x) in [137.0f32, -143.0].into_iter().enumerate() {
        let arrow = root + 0x1000 * (i as i64 + 1);
        placed(&fake, arrow, root, Some(picture), x, 0.0, 20.0, 40.0);
        placed(
            &fake,
            arrow + 0x200,
            arrow,
            Some(bounding),
            x,
            0.0,
            40.0,
            60.0,
        );
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(Some("arrow_button.bclim".to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    let mut names: Vec<String> = targets
        .targets()
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    names.sort();
    assert_eq!(names, ["next", "previous"]);
}

/// The PSS Settings' Yes and No are windows, `2w` and `34`, each holding its word and no
/// touch area, and the game takes a tap on the window: touch mode offered neither (spike 312). A
/// window that is no button, or holds a touch area of its own, is none.
#[test]
fn test_a_window_holding_its_words_that_is_a_button_switched_on_is_a_touch_area() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (window_class, textbox) = (
        classes.add(lyt::WINDOW_CLASS),
        classes.add(lyt::TEXTBOX_CLASS),
    );
    let bounding = classes.add(lyt::BOUNDING_CLASS);
    let (work, root) = fake.screen_with(0x08200000, false, false);
    for (i, (name, y)) in [(b"2w", -10.0f32), (b"34", -70.0), (b"35", 50.0)]
        .into_iter()
        .enumerate()
    {
        let window = root + 0x1000 * (i as i64 + 1);
        placed(&fake, window, root, Some(window_class), 0.0, y, 260.0, 40.0);
        memory.write(window + lyt::NAME, name);
        placed(
            &fake,
            window + 0x200,
            window,
            Some(textbox),
            0.0,
            y,
            90.0,
            20.0,
        );
    }
    let held = root + 0x5000;
    placed(
        &fake,
        held,
        root,
        Some(window_class),
        0.0,
        100.0,
        40.0,
        30.0,
    );
    memory.write(held + lyt::NAME, b"1r");
    placed(
        &fake,
        held + 0x200,
        held,
        Some(textbox),
        0.0,
        100.0,
        40.0,
        30.0,
    );
    placed(
        &fake,
        held + 0x400,
        held,
        Some(bounding),
        0.0,
        100.0,
        40.0,
        30.0,
    );
    fake.track().unwrap();
    let said: IndexMap<i64, &str> = IndexMap::from([
        (root + 0x1200, "Yes"),
        (root + 0x2200, "No"),
        (root + 0x3200, "Is this OK?"),
        (held + 0x200, "PSS menu"),
    ]);
    let words: Vec<ScreenText> = said
        .iter()
        .map(|(&r#box, &text)| text_in(r#box, text, root))
        .collect();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(move |r#box| Ok(said.get(&r#box).copied().unwrap_or_default().to_string())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            on: Some(Rc::new(move || {
                Ok(HashSet::from([
                    (work, "2w".to_string()),
                    (work, "34".to_string()),
                    (work, "1r".to_string()),
                ]))
            })),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x, t.y))
            .collect::<Vec<_>>(),
        [("PSS menu", 160, 20), ("Yes", 160, 130), ("No", 160, 190)]
    );
}

/// The PSS draws its menu, its Yes and No and its other windows itself, each over a picture as
/// big as the screen, at the layer of its page on the field's draw list: the page's Friends was
/// offered under each, and a tap on it did nothing (or_pss_singleplayer). The field menu, at a
/// higher layer, is drawn under them too: another player's challenge hid its bars, and the bars'
/// buttons, which nothing locked, were offered around its Yes and No (the PSS's multiplayer).
/// With no window up the page is offered.
#[test]
fn test_a_window_drawn_off_the_draw_list_over_a_backdrop_covers_the_page_under_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (page_work, page) = fake.screen_with(0x08200000, false, false);
    let (frame_work, frame) = fake.screen_with(0x08300000, false, false);
    let (window_work, window) = fake.screen_with(0x08400000, false, false);
    for (work, layer) in [(page_work, 1u16), (frame_work, 10), (window_work, 1)] {
        memory.write(work + lyt::WORK_LAYER, &layer.to_le_bytes());
    }
    for work in [page_work, frame_work] {
        memory.write(work + lyt::WORK_LISTED, &[1]);
    }
    let (tab, yes, pokemon) = (page + 0x1000, window + 0x2000, frame + 0x1000);
    placed(&fake, tab, page, None, -100.0, 80.0, 120.0, 20.0);
    placed(
        &fake,
        tab + 0x200,
        tab,
        Some(textbox),
        -90.0,
        78.0,
        100.0,
        20.0,
    );
    placed(
        &fake,
        tab + 0x400,
        tab,
        Some(bounding),
        -100.0,
        80.0,
        120.0,
        20.0,
    );
    placed(&fake, pokemon, frame, None, -100.0, -103.0, 30.0, 30.0);
    placed(
        &fake,
        pokemon + 0x200,
        pokemon,
        Some(textbox),
        -100.0,
        -103.0,
        30.0,
        30.0,
    );
    placed(
        &fake,
        pokemon + 0x400,
        pokemon,
        Some(bounding),
        -100.0,
        -103.0,
        30.0,
        30.0,
    );
    placed(
        &fake,
        window + 0x1000,
        window,
        Some(picture),
        0.0,
        0.0,
        320.0,
        240.0,
    );
    placed(&fake, yes, window, None, 0.0, -10.0, 280.0, 40.0);
    placed(
        &fake,
        yes + 0x200,
        yes,
        Some(textbox),
        0.0,
        -10.0,
        90.0,
        20.0,
    );
    placed(
        &fake,
        yes + 0x400,
        yes,
        Some(bounding),
        0.0,
        -10.0,
        280.0,
        40.0,
    );
    fake.track().unwrap();
    let words: Rc<RefCell<Vec<ScreenText>>> = Rc::new(RefCell::new(vec![
        text_in(tab + 0x200, "Friends", page),
        text_in(pokemon + 0x200, "POKÉMON", frame),
        text_in(yes + 0x200, "Yes", window),
    ]));
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        {
            let words = words.clone();
            Rc::new(move || words.borrow().clone())
        },
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    let names = |targets: &mut TouchTargets| -> Vec<String> {
        targets
            .targets()
            .unwrap()
            .into_iter()
            .map(|t| t.name)
            .collect()
    };
    assert_eq!(names(&mut targets), ["Yes"]);
    // A window built after it covers it too: the Shout-Out's Yes and No over the menu.
    let (later_work, later) = fake.screen_with(0x08500000, false, false);
    memory.write(later_work + lyt::WORK_LAYER, &1u16.to_le_bytes());
    placed(
        &fake,
        later + 0x1000,
        later,
        Some(picture),
        0.0,
        0.0,
        320.0,
        240.0,
    );
    placed(&fake, later + 0x2000, later, None, 0.0, 50.0, 280.0, 40.0);
    placed(
        &fake,
        later + 0x2200,
        later + 0x2000,
        Some(textbox),
        0.0,
        50.0,
        90.0,
        20.0,
    );
    placed(
        &fake,
        later + 0x2400,
        later + 0x2000,
        Some(bounding),
        0.0,
        50.0,
        280.0,
        40.0,
    );
    fake.track().unwrap();
    words
        .borrow_mut()
        .push(text_in(later + 0x2200, "No", later));
    fake.layouts.refresh();
    assert_eq!(names(&mut targets), ["No"]);
    fake.visible(later + 0x1000, false);
    fake.visible(window + 0x1000, false);
    fake.layouts.refresh();
    assert_eq!(names(&mut targets), ["Friends", "No", "Yes", "POKÉMON"]);
}

/// The names of the targets on the bottom screen now, in reading order.
fn names_of(targets: &mut TouchTargets) -> Vec<String> {
    targets
        .targets()
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect()
}

/// The PSS profile's messages to choose from are pictures, `prof_btn`, each holding its
/// message, that its manager lists as buttons: touch mode offered only return
/// (or_pss_singleplayer_2). Its bar along the bottom is one too, holding its count's words and
/// return, whose touch area hangs under return's picture: the bar is no touch area.
#[test]
fn test_a_picture_holding_its_words_that_is_a_button_switched_on_is_a_touch_area() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (picture, textbox) = (
        classes.add(lyt::PICTURE_CLASS),
        classes.add(lyt::TEXTBOX_CLASS),
    );
    let bounding = classes.add(lyt::BOUNDING_CLASS);
    let (work, root) = fake.screen_with(0x08200000, false, false);
    let (message, bar) = (root + 0x1000, root + 0x2000);
    placed(&fake, message, root, Some(picture), 0.0, 89.0, 290.0, 40.0);
    memory.write(message + lyt::NAME, b"ah");
    placed(
        &fake,
        message + 0x200,
        message,
        Some(textbox),
        0.0,
        89.0,
        270.0,
        20.0,
    );
    placed(&fake, bar, root, Some(picture), 0.0, -105.0, 320.0, 30.0);
    memory.write(bar + lyt::NAME, b"c");
    placed(
        &fake,
        bar + 0x200,
        bar,
        Some(textbox),
        -65.0,
        -107.0,
        190.0,
        20.0,
    );
    placed(
        &fake,
        bar + 0x400,
        bar,
        Some(picture),
        145.0,
        -105.0,
        30.0,
        30.0,
    );
    placed(
        &fake,
        bar + 0x600,
        bar + 0x400,
        Some(bounding),
        145.0,
        -105.0,
        40.0,
        30.0,
    );
    fake.track().unwrap();
    let said: IndexMap<i64, &str> = IndexMap::from([
        (message + 0x200, "Enter your own message"),
        (bar + 0x200, "Total number of people met: 4"),
    ]);
    let words: Vec<ScreenText> = said
        .iter()
        .map(|(&r#box, &text)| text_in(r#box, text, root))
        .collect();
    let drawn: IndexMap<i64, &str> =
        IndexMap::from([(bar, "touch_bar.bclim"), (bar + 0x400, "return_pss.bclim")]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(move |r#box| Ok(said.get(&r#box).copied().unwrap_or_default().to_string())),
        Rc::new(move |pane| Ok(drawn.get(&pane).map(|image| image.to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            on: Some(Rc::new(move || {
                Ok(HashSet::from([
                    (work, "ah".to_string()),
                    (work, "c".to_string()),
                ]))
            })),
            ..Options::default()
        },
    );
    assert_eq!(names_of(&mut targets), ["Enter your own message", "return"]);
}

/// The O-Power list's seventh row lies under its gauge, `assist_bg` 320 by 24, drawn after it,
/// until the list scrolls: a tap on Stealth Power did nothing (or_pss_singleplayer_2). A bar
/// drawn before a row is under it, and one see-through hides nothing.
#[test]
fn test_a_touch_area_under_a_bar_drawn_over_it_is_left_out() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let [header, first, seventh, gauge] = [1, 2, 3, 4].map(|i: i64| root + 0x1000 * i);
    placed(&fake, header, root, Some(picture), 0.0, 100.0, 320.0, 30.0);
    for (row, y) in [(first, 100.0f32), (seventh, -80.0)] {
        placed(&fake, row, root, None, 25.0, y, 240.0, 30.0);
        placed(
            &fake,
            row + 0x200,
            row,
            Some(textbox),
            -10.0,
            y,
            140.0,
            20.0,
        );
        placed(
            &fake,
            row + 0x400,
            row,
            Some(bounding),
            25.0,
            y,
            240.0,
            30.0,
        );
    }
    placed(&fake, gauge, root, Some(picture), 0.0, -78.0, 320.0, 24.0);
    fake.track().unwrap();
    let words = vec![
        text_in(first + 0x200, "Hatching Power", root),
        text_in(seventh + 0x200, "Stealth Power", root),
    ];
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(names_of(&mut targets), ["Hatching Power"]);
    fake.fade(gauge, 0xC8);
    fake.layouts.refresh();
    assert_eq!(names_of(&mut targets), ["Hatching Power", "Stealth Power"]);
}

/// Another player's Battle, Trade and O-Power in the PSS, offline: switched off, their icons
/// drawn at alpha 100 where the menu draws them at 255, and said as screen text, not offered
/// (or_pss_singleplayer_2). A button switched off and drawn as ever is still left out, and so
/// is one with no animation to grey it however faded: Super Training's party under its panels
/// has none, its picture at alpha 200, and was said "Ralts unavailable".
#[test]
fn test_a_button_the_game_shows_greyed_is_offered_said_so() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (work, group) = fake.screen(0x08200000);
    for (i, (x, name)) in [(-140.0f32, b"2q"), (0.0, b"2r"), (140.0, b"2s")]
        .into_iter()
        .enumerate()
    {
        let button = group + 0x1000 * (i as i64 + 1);
        fake.pane(button, group);
        fake.pane_with_vtable(button + 0x200, button, Some(bounding));
        fake.pane_with_vtable(button + 0x400, button, Some(picture));
        memory.write(button + 0x200 + lyt::NAME, name);
        memory.write(button + 0x200 + lyt::X, &floats(&[x]));
        memory.write(button + 0x200 + lyt::WIDTH, &floats(&[40.0, 30.0]));
    }
    fake.fade(group + 0x1400, 100);
    fake.fade(group + 0x3400, 200);
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(Some("slot.bclim".to_string()))),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options {
            images: Some(IndexMap::from([(
                "slot.bclim".to_string(),
                "slot".to_string(),
            )])),
            off: Some(Rc::new(move || {
                Ok(HashSet::from([
                    (work, "2q".to_string()),
                    (work, "2r".to_string()),
                    (work, "2s".to_string()),
                ]))
            })),
            said_unavailable: Some(Rc::new(|words: &str| format!("{words}, unavailable"))),
            greyed: Some(Rc::new(move || {
                Ok(HashSet::from([
                    (work, "2q".to_string()),
                    (work, "2r".to_string()),
                ]))
            })),
            ..Options::default()
        },
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x))
            .collect::<Vec<_>>(),
        [("slot, unavailable", 20)]
    );
}

/// An O-Power's panel grows from nothing as it opens, its buttons not laid out as their words
/// come: Y said "Use: Give, Cancel" at every opening but the first (y_pss_singleplayer). Known by
/// its layout's file and its pane's name, as the PSS's profile is built again.
#[test]
fn test_a_buttons_words_stay_its_own_while_its_layout_lives() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, textbox) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::TEXTBOX_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let r#use = root + 0x1000;
    placed(&fake, r#use, root, None, -105.0, -105.0, 90.0, 30.0);
    placed(
        &fake,
        r#use + 0x200,
        r#use,
        Some(textbox),
        -105.0,
        -105.0,
        60.0,
        20.0,
    );
    placed(
        &fake,
        r#use + 0x400,
        r#use,
        Some(bounding),
        -105.0,
        -105.0,
        90.0,
        30.0,
    );
    memory.write(r#use + 0x200 + lyt::NAME, b"3x");
    fake.track().unwrap();
    for _ in 0..BUILT_POLLS {
        fake.layouts.revive().unwrap();
    }
    let words = vec![text_in(r#use + 0x200, "Use", root)];
    let panel = Rc::new(LayoutFile {
        name: "assist_lower.bclyt".to_string(),
        ..LayoutFile::new(
            vec!["RootPane".to_string()],
            IndexMap::new(),
            IndexMap::new(),
        )
    });
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(move |_root| Some(panel.clone())),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets.button_words().unwrap(),
        HashSet::from([r#use + 0x200])
    );
    for pane in [r#use, r#use + 0x400] {
        memory.write(pane + lyt::SCALE_X, &floats(&[0.0]));
    }
    fake.visible(r#use + 0x400, false);
    fake.layouts.refresh();
    assert_eq!(
        targets.button_words().unwrap(),
        HashSet::from([r#use + 0x200])
    );
}

/// Another player's window in the PSS hangs Battle's icon, its touch area and the word
/// "Battle" under them all from one pane, where the menu hangs its touch area from the icon:
/// touch mode said it by its icon's base, "pss icon base" (or_pss_singleplayer_2).
#[test]
fn test_an_icon_is_named_by_the_words_under_it_beside_its_touch_area() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let battle = root + 0x1000;
    placed(&fake, battle, root, None, -55.0, 10.0, 100.0, 100.0);
    placed(
        &fake,
        battle + 0x200,
        battle,
        Some(picture),
        -55.0,
        10.0,
        50.0,
        50.0,
    );
    placed(
        &fake,
        battle + 0x400,
        battle,
        Some(textbox),
        -55.0,
        -25.0,
        100.0,
        30.0,
    );
    placed(
        &fake,
        battle + 0x600,
        battle,
        Some(bounding),
        -55.0,
        10.0,
        50.0,
        50.0,
    );
    fake.track().unwrap();
    let words = vec![text_in(battle + 0x400, "Battle", root)];
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(
            move |pane| Ok((pane == battle + 0x200).then(|| "pss_icon_base.bclim".to_string())),
        ),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(names_of(&mut targets), ["Battle"]);
    assert_eq!(
        targets.button_words().unwrap(),
        HashSet::from([battle + 0x400])
    );
}

/// The Colosseum's return draws the end of the bar it sits on, `topbar_mini`, before its
/// arrow, `return_pss`, and was said "topbar" (the PSS's multiplayer).
#[test]
fn test_a_touch_area_is_named_by_the_picture_the_data_has_a_word_for() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let back = root + 0x1000;
    placed(&fake, back, root, None, 140.0, -100.0, 40.0, 40.0);
    placed(
        &fake,
        back + 0x200,
        back,
        Some(picture),
        140.0,
        -100.0,
        40.0,
        40.0,
    );
    placed(
        &fake,
        back + 0x400,
        back,
        Some(picture),
        140.0,
        -100.0,
        30.0,
        30.0,
    );
    placed(
        &fake,
        back + 0x600,
        back,
        Some(bounding),
        140.0,
        -100.0,
        40.0,
        40.0,
    );
    fake.track().unwrap();
    let drawn: HashMap<i64, String> = HashMap::from([
        (back + 0x200, "topbar_mini.bclim".to_string()),
        (back + 0x400, "return_pss.bclim".to_string()),
    ]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(drawn.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(names_of(&mut targets), ["return"]);
}

/// X and Y's PSS sits another player's Battle, Trade, Trainer PR Video and O-Power each on
/// `pss_icon_base`, as it does its hidden Game Chat, whose words named all four "Game Chat" (the
/// PSS's multiplayer). Their own words are written under them.
#[test]
fn test_a_picture_two_buttons_without_words_draw_names_neither() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let (battle, trade, chat) = (root + 0x1000, root + 0x2000, root + 0x3000);
    for (button, x) in [(battle, -55.0), (trade, 55.0)] {
        placed(&fake, button, root, None, x, 10.0, 100.0, 100.0);
        placed(
            &fake,
            button + 0x200,
            button,
            Some(picture),
            x,
            10.0,
            50.0,
            50.0,
        );
        placed(
            &fake,
            button + 0x400,
            button,
            Some(textbox),
            x,
            -25.0,
            100.0,
            30.0,
        );
        placed(
            &fake,
            button + 0x600,
            button,
            Some(bounding),
            x,
            10.0,
            50.0,
            50.0,
        );
    }
    placed(&fake, chat, root, None, 0.0, -65.0, 100.0, 100.0);
    placed(
        &fake,
        chat + 0x200,
        chat,
        Some(picture),
        0.0,
        -65.0,
        50.0,
        50.0,
    );
    placed(
        &fake,
        chat + 0x400,
        chat,
        Some(textbox),
        0.0,
        -65.0,
        50.0,
        30.0,
    );
    placed(
        &fake,
        chat + 0x600,
        chat,
        Some(bounding),
        0.0,
        -65.0,
        50.0,
        50.0,
    );
    fake.visible(chat, false);
    fake.track().unwrap();
    let words = vec![
        text_in(battle + 0x400, "Battle", root),
        text_in(trade + 0x400, "Trade", root),
    ];
    let written: HashMap<i64, String> = HashMap::from([(chat + 0x400, "Game Chat".to_string())]);
    let base: HashMap<i64, String> = [battle, trade, chat]
        .into_iter()
        .map(|pane| (pane + 0x200, "pss_icon_base.bclim".to_string()))
        .collect();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(move |r#box| Ok(written.get(&r#box).cloned().unwrap_or_default())),
        Rc::new(move |pane| Ok(base.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(names_of(&mut targets), ["Battle", "Trade"]);
}

/// Another player's profile ticks a box beside "Add to Favorites List", and it was said by its
/// picture, "checkmark2" (the PSS's multiplayer).
#[test]
fn test_a_box_is_named_by_the_words_beside_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let bar = root + 0x1000;
    placed(&fake, bar, root, None, 0.0, -107.0, 320.0, 30.0);
    placed(
        &fake,
        bar + 0x200,
        bar,
        Some(picture),
        -135.0,
        -107.0,
        30.0,
        30.0,
    );
    placed(
        &fake,
        bar + 0x400,
        bar,
        Some(bounding),
        -135.0,
        -107.0,
        40.0,
        30.0,
    );
    placed(
        &fake,
        bar + 0x600,
        bar,
        Some(textbox),
        0.0,
        -107.0,
        230.0,
        20.0,
    );
    fake.track().unwrap();
    let words = vec![text_in(bar + 0x600, "Add to Favorites List", root)];
    let pictures: HashMap<i64, String> =
        HashMap::from([(bar + 0x200, "checkmark2.bclim".to_string())]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(pictures.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(names_of(&mut targets), ["Add to Favorites List"]);
    assert_eq!(
        targets.button_words().unwrap(),
        HashSet::from([bar + 0x600])
    );
}

/// Another player's delete in the PSS hangs half off the left edge, and a tap on its middle,
/// x 0, did nothing; one at x 7 asked whether to remove them (the PSS's multiplayer).
#[test]
fn test_a_button_half_off_the_screen_is_tapped_on_its_half_on_it() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let (_work, root) = fake.screen_with(0x08200000, false, false);
    let delete = root + 0x1000;
    placed(&fake, delete, root, None, -160.0, -100.0, 30.0, 40.0);
    placed(
        &fake,
        delete + 0x200,
        delete,
        Some(picture),
        -160.0,
        -100.0,
        30.0,
        40.0,
    );
    placed(
        &fake,
        delete + 0x400,
        delete,
        Some(bounding),
        -160.0,
        -100.0,
        30.0,
        40.0,
    );
    fake.track().unwrap();
    let pictures: HashMap<i64, String> =
        HashMap::from([(delete + 0x200, "delete_pss.bclim".to_string())]);
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(Vec::new),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(move |pane| Ok(pictures.get(&pane).cloned())),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert_eq!(
        targets
            .targets()
            .unwrap()
            .iter()
            .map(|t| (t.name.as_str(), t.x, t.y))
            .collect::<Vec<_>>(),
        [("delete", 8, 220)]
    );
}

/// A pa3ds started with another player's window up and "Remove Brendan from your
/// Acquaintances?" over it took both in at one track, as a set iterates, the window last: the
/// window covered the question, and its buttons were offered in place of the question's Yes (the
/// PSS's multiplayer). The question, built later, has its work further on in the heap.
#[test]
fn test_windows_taken_in_at_once_go_by_their_works() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let fake = FakeLayouts::new(&memory, &classes);
    let (bounding, picture) = (
        classes.add(lyt::BOUNDING_CLASS),
        classes.add(lyt::PICTURE_CLASS),
    );
    let textbox = classes.add(lyt::TEXTBOX_CLASS);
    let (page_work, _page) = fake.screen_with(0x08200000, false, false);
    let (window_work, window) = fake.screen_with(0x08654b40, false, false);
    let (question_work, question) = fake.screen_with(0x08665338, false, false);
    for work in [page_work, window_work, question_work] {
        memory.write(work + lyt::WORK_LAYER, &1u16.to_le_bytes());
    }
    memory.write(page_work + lyt::WORK_LISTED, &[1]);
    let mut words: Vec<ScreenText> = Vec::new();
    for (root, name) in [(window, "Battle"), (question, "Yes")] {
        placed(
            &fake,
            root + 0x1000,
            root,
            Some(picture),
            0.0,
            0.0,
            320.0,
            240.0,
        );
        placed(&fake, root + 0x2000, root, None, 0.0, -10.0, 280.0, 40.0);
        placed(
            &fake,
            root + 0x2200,
            root + 0x2000,
            Some(textbox),
            0.0,
            -10.0,
            90.0,
            20.0,
        );
        placed(
            &fake,
            root + 0x2400,
            root + 0x2000,
            Some(bounding),
            0.0,
            -10.0,
            280.0,
            40.0,
        );
        words.push(text_in(root + 0x2200, name, root));
    }
    fake.track().unwrap();
    let mut targets = TouchTargets::new(
        fake.layouts.clone(),
        Rc::new(move || words.clone()),
        Rc::new(|_box| Ok(String::new())),
        Rc::new(|_pane| Ok(None)),
        Rc::new(|_root| None),
        Rc::new(|_line: &str| {}),
        Options::default(),
    );
    assert!(fake.layouts.order(window) < fake.layouts.order(question));
    assert_eq!(names_of(&mut targets), ["Yes"]);
}
