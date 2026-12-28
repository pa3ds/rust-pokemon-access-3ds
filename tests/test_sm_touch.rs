//! Sun's touch targets, against views, buttons and a list laid out as spike 360 read them, and Poké
//! Pelago's isle through a camera looking straight down at it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_battle::{Made, record_with};
use crate::core::folders::data_path;
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::core::words::{self, Words};
use crate::games::common::screen::ScreenText;
use crate::games::common::touch::Target;
use crate::games::sm::lyt;
use crate::games::sm::pelago::{self, Line, Pelago};
use crate::games::sm::rotom::{self, RotomEyes};
use crate::games::sm::screens::lists::LIST_VIEW;
use crate::games::sm::screens::ride::{self, Rides};
use crate::games::sm::touch_targets::{ICON_REST, ICON_TEXT, SunTouchTargets};

const VIEW: i64 = 0x30001000;
const LIST: i64 = 0x30002000;
const MANAGER: i64 = 0x30003000;
const TABLE: i64 = 0x30004000;
const BUTTONS: i64 = 0x30005000;
const PANES: i64 = 0x30010000;
const LAYOUT: i64 = 0x30020000;
const MIDDLE: u8 = 0;
const LEFT: u8 = 1;
const UPPER_LEFT: u8 = 5;
const UPPER_RIGHT: u8 = 6;

fn line() -> Line {
    Rc::new(|file, line| {
        let said = match (file, line) {
            (36, 442) => "Town Map",
            (43, 143) => "Back",
            (76, 9) => "Poké Bean Crate",
            (36, 149) => "Cheri Berry",
            (36, 155) => "Oran Berry",
            (55, 0) => "Egg",
            _ => return None,
        };
        Some(said.to_string())
    })
}

pub fn sun_s_words() -> Rc<Words> {
    let game = data_path().unwrap().join("sm");
    let quiet = Rc::new(|_line: &str| {});
    Rc::new(Words::new("en", Some(&game), IndexMap::new(), quiet).unwrap())
}

/// Python's `words` fixture, in place for every test.
fn words() {
    words::r#use(Some(sun_s_words()));
}

fn write_f32(memory: &FakeMemory, address: i64, values: &[f64]) {
    for (i, &value) in values.iter().enumerate() {
        memory.write(address + 4 * i as i64, &(value as f32).to_le_bytes());
    }
}

/// A view's place in the list of views, and how it takes input.
struct ViewOf {
    parent: i64,
    modal: bool,
    passes: bool,
}

impl Default for ViewOf {
    fn default() -> Self {
        ViewOf {
            parent: 0,
            modal: false,
            passes: true,
        }
    }
}

/// What a button of a test's is, but for its pane and where it is.
struct ButtonOf {
    words: &'static str,
    anchor: u8,
    active: bool,
    takes: bool,
}

impl Default for ButtonOf {
    fn default() -> Self {
        ButtonOf {
            words: "",
            anchor: MIDDLE,
            active: true,
            takes: true,
        }
    }
}

/// Views with buttons on one layout, and the words on them.
struct Screen {
    memory: Arc<FakeMemory>,
    fake: FakeLayouts,
    group: i64,
    views: Rc<RefCell<Vec<(i64, String)>>>,
    words: Rc<RefCell<Vec<ScreenText>>>,
    managers: Cell<i64>,
    buttons: Cell<i64>,
    targets: SunTouchTargets,
}

impl Screen {
    fn new() -> Self {
        words();
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let fake = FakeLayouts::with_shape(&memory, &classes, lyt::SHAPE);
        let (work, group) = fake.screen(LAYOUT);
        memory.u32(LAYOUT + 0x800 + 4, &[work]);
        let views: Rc<RefCell<Vec<(i64, String)>>> = Rc::default();
        let words: Rc<RefCell<Vec<ScreenText>>> = Rc::default();
        let targets = Screen::targets_named_by(&memory, &fake, &views, &words, line());
        Screen {
            memory,
            fake,
            group,
            views,
            words,
            managers: Cell::new(0),
            buttons: Cell::new(0),
            targets,
        }
    }

    fn targets_named_by(
        memory: &Arc<FakeMemory>,
        fake: &FakeLayouts,
        views: &Rc<RefCell<Vec<(i64, String)>>>,
        words: &Rc<RefCell<Vec<ScreenText>>>,
        line: Line,
    ) -> SunTouchTargets {
        let (views, words) = (views.clone(), words.clone());
        SunTouchTargets::new(
            memory.clone(),
            Arc::new(ClassNames::new(memory.clone(), CODE)),
            fake.layouts.clone(),
            Rc::new(move || Ok(views.borrow().clone())),
            Rc::new(move || words.borrow().clone()),
            line,
            Some("Rotom".to_string()),
        )
    }

    /// The same targets, their game's text this instead.
    fn named_by(&mut self, line: Line) {
        self.targets =
            Screen::targets_named_by(&self.memory, &self.fake, &self.views, &self.words, line);
    }

    /// A view up and taking input, its manager without buttons yet.
    fn view(&self, mangled: &str) -> i64 {
        self.view_of(mangled, ViewOf::default())
    }

    fn view_of(&self, mangled: &str, of: ViewOf) -> i64 {
        let at = VIEW + 0x400 * self.views.borrow().len() as i64;
        let manager = self.manager();
        self.memory.u32(at + 0x10, &[manager]);
        self.memory.write(at + 0x2D, b"\x01");
        self.memory.u32(at + 0x40, &[of.parent]);
        self.memory
            .write(at + 0x6C, &[1, u8::from(of.modal), u8::from(of.passes)]);
        self.views.borrow_mut().push((at, mangled.to_string()));
        at
    }

    fn manager(&self) -> i64 {
        let at = MANAGER + 0x40 * self.managers.get();
        self.managers.set(self.managers.get() + 1);
        self.memory
            .u32(at + 0x10, &[TABLE + 0x100 * self.managers.get()]);
        self.memory.write(at + 0x25, b"\x01");
        at
    }

    fn button(&self, manager: i64, pane: &str, place: (f64, f64), size: (f64, f64)) {
        self.button_of(manager, pane, place, size, ButtonOf::default());
    }

    /// A button of a manager's, its touch area on its picture; its place from the middle of the
    /// screen, y up.
    fn button_of(
        &self,
        manager: i64,
        pane: &str,
        place: (f64, f64),
        size: (f64, f64),
        of: ButtonOf,
    ) {
        let shape = lyt::SHAPE;
        let at = BUTTONS + 0x80 * self.buttons.get();
        let picture = PANES + 0x400 * self.buttons.get();
        let (area, text) = (picture + 0x100, picture + 0x200);
        self.buttons.set(self.buttons.get() + 1);
        self.fake.pane(picture, self.group);
        self.fake.pane(area, picture);
        self.fake.pane(text, picture);
        self.memory.write(picture + shape.name, pane.as_bytes());
        for (field, value) in [
            (shape.x, place.0),
            (shape.y, place.1),
            (shape.width, size.0),
            (shape.height, size.1),
            (shape.scale_x, 1.0),
            (shape.scale_y, 1.0),
        ] {
            write_f32(&self.memory, area + field, &[value]);
        }
        self.memory.write(area + shape.anchor, &[of.anchor]);
        self.memory.u32(at + 8, &[LAYOUT + 0x800, picture, area]);
        self.memory.write(at + 0x39, &[u8::from(of.active)]);
        self.memory.write(at + 0x61, &[u8::from(of.takes)]);
        let count = self.word(manager + 0x18);
        let table = self.word(manager + 0x10);
        self.memory.u32(table + 4 * count, &[at]);
        self.memory.u32(manager + 0x18, &[count + 1]);
        if !of.words.is_empty() {
            self.words
                .borrow_mut()
                .push(ScreenText::new(text, of.words, false));
        }
    }

    fn word(&self, address: i64) -> i64 {
        let read = self.memory.read(address, 4).unwrap();
        i64::from(u32::from_le_bytes(read.try_into().unwrap()))
    }

    fn manager_of(&self, view: i64) -> i64 {
        self.word(view + 0x10)
    }

    fn found(&self) -> Vec<Target> {
        self.fake.layouts.refresh();
        self.fake.track().unwrap();
        self.targets.targets().unwrap()
    }

    fn names(&self) -> Vec<String> {
        self.found().into_iter().map(|target| target.name).collect()
    }
}

#[test]
fn test_the_rotom_dex_s_map_is_tapped_beside_the_face_drawn_over_it() {
    let screen = Screen::new();
    let manager = screen.manager_of(screen.view("N3App9FieldMenu8MenuBaseE"));
    screen.button(manager, "Bound_00", (0.0, -43.0), (256.0, 154.0));
    screen.button(manager, "Bound_08", (0.0, -38.0), (80.0, 60.0));
    screen.button(manager, "Bound_01", (-40.0, 20.0), (20.0, 20.0));
    let found: HashMap<String, (i64, i64)> = screen
        .found()
        .into_iter()
        .map(|target| (target.name, (target.x, target.y)))
        .collect();
    assert_eq!(
        found,
        HashMap::from([
            ("Town Map".to_string(), (64, 163)),
            ("Rotom".to_string(), (160, 158)),
        ])
    );
}

/// Ultra Sun's eyes, as `sm.rotom` finds them: over the view's own bytes, where Python hands the
/// targets a stand-in for them.
#[test]
fn test_rotom_s_eyes_are_offered_while_they_ask_and_the_roto_loto_goes_on_by_a_tap() {
    let mut screen = Screen::new();
    let menu = screen.view("N3App9FieldMenu8MenuBaseE");
    screen.memory.u32(menu + rotom::SAVE, &[SAVE]);
    let names = Arc::new(ClassNames::new(screen.memory.clone(), CODE));
    screen.targets = SunTouchTargets::with(
        screen.memory.clone(),
        names.clone(),
        screen.fake.layouts.clone(),
        {
            let views = screen.views.clone();
            Rc::new(move || Ok(views.borrow().clone()))
        },
        {
            let words = screen.words.clone();
            Rc::new(move || words.borrow().clone())
        },
        line(),
        Some("Rotom".to_string()),
        Some(Rc::new(RotomEyes::new(
            screen.memory.clone(),
            names,
            Rc::new(move || menu),
            "Rotom".to_string(),
        ))),
        Rc::new(|_free| Ok(Vec::new())),
        " ",
    );
    let manager = screen.manager_of(menu);
    screen.button(manager, "Bound_08", (0.0, -38.0), (80.0, 60.0));
    screen.button(manager, "Bound_01", (-73.0, 77.0), (78.0, 86.0));
    screen.button(manager, "Bound_02", (73.0, 77.0), (78.0, 86.0));
    assert_eq!(screen.names(), ["Rotom"]);
    screen.memory.u32(menu + rotom::FACE, &[rotom::SAD]);
    assert_eq!(
        screen
            .found()
            .into_iter()
            .map(|target| (target.name, target.x, target.y))
            .collect::<Vec<_>>(),
        [
            ("Rotom's eyes".to_string(), 87, 43),
            ("Rotom".to_string(), 160, 158)
        ]
    );
    screen.memory.write(menu + rotom::LOTO, b"\x01");
    assert_eq!(screen.names(), ["continue"]);
}

#[test]
fn test_a_button_greyed_is_said_unavailable_and_one_taking_no_input_is_not_there() {
    let screen = Screen::new();
    let manager = screen.manager_of(screen.view("N3App6Resort21LowerCourseSelectDrawE"));
    screen.button_of(
        manager,
        "SelectButton",
        (0.0, -98.0),
        (124.0, 28.0),
        ButtonOf {
            words: "Confirm",
            active: false,
            ..ButtonOf::default()
        },
    );
    screen.button(manager, "BackButton", (-141.0, -104.0), (48.0, 32.0));
    screen.button_of(
        manager,
        "PageCursor_R",
        (148.0, 0.0),
        (18.0, 38.0),
        ButtonOf {
            active: false,
            takes: false,
            ..ButtonOf::default()
        },
    );
    assert_eq!(screen.names(), ["Back", "Confirm unavailable"]);
}

#[test]
fn test_nothing_is_offered_of_a_view_no_rule_names_or_one_taking_no_input() {
    let screen = Screen::new();
    screen.button_of(
        screen.manager_of(screen.view("N3app4tool10MenuWindowE")),
        "A",
        (0.0, 0.0),
        (9.0, 9.0),
        ButtonOf {
            words: "YES",
            ..ButtonOf::default()
        },
    );
    assert!(screen.names().is_empty());
    let view = screen.view("N3App6Resort11LowerUIDrawE");
    screen.button(
        screen.manager_of(view),
        "BackButton",
        (0.0, 50.0),
        (9.0, 9.0),
    );
    assert_eq!(screen.names(), ["Back"]);
    screen.memory.write(view + 0x2D, b"\0");
    assert!(screen.names().is_empty());
}

/// The button is there all through the battle, above the screen (sun_battle_and_z_moves).
#[test]
fn test_care_is_offered_once_a_won_battle_brings_it_onto_the_screen() {
    for (up, offered) in [(156.0, &[][..]), (92.0, &["Care"][..])] {
        let screen = Screen::new();
        let manager = screen.manager_of(screen.view("N3btl3app19BattleUIBGLowerDrawE"));
        screen.button_of(
            manager,
            "Btn_Care",
            (0.0, up),
            (128.0, 64.0),
            ButtonOf {
                words: "Care",
                ..ButtonOf::default()
            },
        );
        assert_eq!(screen.names(), offered);
    }
}

#[test]
fn test_a_modal_view_that_kept_the_input_takes_a_tap_but_not_under_another() {
    let screen = Screen::new();
    let view = screen.view_of(
        "N9NetAppLib11JoinFestaUI38JoinFestaPlayerListSelectLowerViewBaseE",
        ViewOf {
            modal: true,
            passes: false,
            ..ViewOf::default()
        },
    );
    screen.button(
        screen.manager_of(view),
        "BackButton",
        (0.0, 50.0),
        (9.0, 9.0),
    );
    let over = screen.view_of(
        "N3app4tool18InfoWindowBookTypeE",
        ViewOf {
            parent: view,
            ..ViewOf::default()
        },
    );
    assert_eq!(screen.names(), ["Back"]);
    screen.memory.write(over + 0x6E, b"\0");
    assert!(screen.names().is_empty());
}

/// Pokémon Refresh's first visit: touch mode said there was nothing to touch, and B, L and R alone
/// did anything (sun_pokemon_refresh_tutorial).
#[test]
fn test_the_pages_that_tell_of_a_screen_are_turned_and_closed() {
    let screen = Screen::new();
    let pages = screen.view_of(
        "N3app4tool18InfoWindowBookTypeE",
        ViewOf {
            modal: true,
            passes: false,
            ..ViewOf::default()
        },
    );
    let manager = screen.manager_of(pages);
    screen.button(manager, "BackButton", (-140.0, -100.0), (40.0, 30.0));
    screen.button(manager, "Cursor_L", (-150.0, 0.0), (20.0, 40.0));
    screen.button(manager, "Cursor_R", (150.0, 0.0), (20.0, 40.0));
    // Where the game's own buttons turn them, none is offered.
    assert!(screen.names().is_empty());
    let refresh = screen.view("N3App9Kawaigari18KawaigariUIManagerE");
    screen.memory.write(refresh + 0x2D, &[0]);
    assert_eq!(screen.names(), ["previous page", "next page", "Back"]);
}

/// Ultra Sun live: an icon pressed still lifts, and the manager then takes no input and the icons'
/// words are hidden; the edge first of the new page's targets had turned it back.
#[test]
fn test_the_x_menu_s_icons_are_dragged_and_a_page_s_edge_is_the_last_place_to_take_one() {
    let mut screen = Screen::new();
    screen.named_by(Rc::new(|file, line| {
        let icons = ["Pokémon", "Pokédex", "Bag", "QR Scanner"];
        let named = icons.get(line as usize).filter(|_| file == ICON_TEXT);
        named.map(|name| name.to_string())
    }));
    screen.targets.icons = vec![0, 1, 2, 3];
    let view = screen.view("N3App9FieldMenu8MenuDrawE");
    let manager = screen.manager_of(view);
    let icon = (115.0, 52.0);
    screen.button(manager, "Cursor_R", (136.0, 104.0), (16.0, 24.0));
    screen.button(manager, "PageButton_01", (16.0, 104.0), (30.0, 14.0));
    screen.button(manager, "CustomButton_01", (-70.0, 67.0), icon);
    screen.button(manager, "CustomButton_00", (73.0, 67.0), icon);
    screen.button(manager, "CustomButton_02", (250.0, 67.0), icon);
    let greyed = ButtonOf {
        active: false,
        ..ButtonOf::default()
    };
    screen.button_of(manager, "CustomButton_03", (-70.0, 7.0), icon, greyed);
    let rests: Vec<(String, f64)> = screen
        .found()
        .into_iter()
        .map(|target| (target.name, target.rest))
        .collect();
    assert_eq!(
        rests,
        [
            ("next page".to_string(), 0.0),
            ("Pokédex".to_string(), ICON_REST),
            ("Pokémon".to_string(), ICON_REST),
            ("empty".to_string(), ICON_REST),
        ]
    );
    screen.words.borrow_mut().clear();
    screen.memory.write(manager + 0x25, &[0]);
    assert!(screen.names().is_empty());
    // The Pokédex carried: still where it was, to be put back.
    screen.memory.write(view + 0xAD, &[1]);
    screen.memory.write(view + 0xCC, &[1]);
    let drops: Vec<(String, Option<(i64, i64)>)> = screen
        .found()
        .into_iter()
        .map(|target| (target.name, target.drop))
        .collect();
    assert_eq!(
        drops,
        [
            ("Pokédex".to_string(), None),
            ("Pokémon".to_string(), None),
            ("empty".to_string(), None),
            ("next page".to_string(), Some((310, 120))),
        ]
    );
}

/// The Ride Pager's list, Tauros on left, Lapras on none and greyed, Charizard on up.
struct Pager {
    screen: Screen,
    pager: Rc<Cell<i64>>,
    rides: Rc<Rides>,
}

impl Pager {
    const SAVED: i64 = 0x30009000;
    const ARROWS: i64 = 0x18;

    fn new(gap: &str) -> Self {
        let mut screen = Screen::new();
        let view = screen.view("N3App9FieldMenu8RideDrawE");
        let pager = Rc::new(Cell::new(view));
        let rides = Rc::new(Rides::new(
            screen.memory.clone(),
            screen.fake.layouts.clone(),
            {
                let pager = pager.clone();
                Rc::new(move || pager.get())
            },
            Self::ARROWS,
            gap,
        ));
        screen.targets.rides = Some(rides.clone());
        screen.memory.u32(view + ride::SAVED, &[Self::SAVED]);
        screen.memory.u32(view + ride::COUNT, &[3]);
        screen.memory.write(view + ride::RIDES, &[0, 2, 5]);
        screen.memory.write(view + ride::BARRED + 2, &[1]);
        screen
            .memory
            .write(Self::SAVED + Self::ARROWS, &[5, 0xFF, 0, 0xFF]);
        let manager = screen.manager_of(view);
        let named = ["Tauros Charge", "Lapras Paddle", "Charizard Glide"];
        for at in 0..10 {
            let row = ButtonOf {
                words: named.get(at).copied().unwrap_or_default(),
                ..ButtonOf::default()
            };
            let place = (20.0, 90.0 - 40.0 * at as f64);
            screen.button_of(
                manager,
                &format!("Button_{at:02}"),
                place,
                (200.0, 36.0),
                row,
            );
        }
        for at in 0..10 {
            let place = (-116.0, 90.0 - 40.0 * at as f64);
            screen.button(manager, &format!("Parts_{at:02}"), place, (30.0, 30.0));
        }
        screen.button(manager, "BackButton", (-140.0, -104.0), (40.0, 30.0));
        Pager {
            screen,
            pager,
            rides,
        }
    }

    fn said(&self) -> Vec<String> {
        self.screen.fake.layouts.refresh();
        self.screen.fake.track().unwrap();
        let words = self.screen.words.borrow().clone();
        let found = words.into_iter().map(|piece| (piece.r#box, piece));
        let said = self.rides.reworded(found.collect()).unwrap();
        said.into_values().map(|piece| piece.text).collect()
    }
}

#[test]
fn test_a_ride_s_row_says_its_arrow_and_that_it_cannot_be_called() {
    assert_eq!(
        Pager::new(" ").said(),
        [
            "Tauros Charge left",
            "Lapras Paddle unavailable",
            "Charizard Glide up"
        ]
    );
    assert_eq!(Pager::new(", ").said()[0], "Tauros Charge, left");
}

#[test]
fn test_a_ride_s_d_pad_is_offered_and_the_arrows_it_opens_with_the_ride_on_each() {
    let pager = Pager::new(" ");
    pager.said();
    assert_eq!(
        pager.screen.names(),
        [
            "register Tauros Charge left",
            "register Lapras Paddle",
            "register Charizard Glide up",
            "Back"
        ]
    );
    let arrows: Vec<Option<String>> = (21..25).map(|at| pager.rides.button(at).unwrap()).collect();
    assert_eq!(
        arrows,
        ["up Charizard Glide", "down", "left Tauros Charge", "right"]
            .map(|said| Some(said.to_string()))
    );
    pager.pager.set(0);
    assert_eq!(
        pager.said(),
        ["Tauros Charge", "Lapras Paddle", "Charizard Glide"]
    );
}

/// The Berries to plant, two on the list and a third under its edge.
fn planting(scroll: f64) -> Screen {
    let screen = Screen::new();
    let planting = screen.view("N3App6Resort17LowerFarmListDrawE");
    let own = screen.manager_of(planting);
    screen.button_of(
        own,
        "SelectButton",
        (0.0, -98.0),
        (124.0, 28.0),
        ButtonOf {
            words: "Confirm",
            ..ButtonOf::default()
        },
    );
    for row in 0..3 {
        screen.button_of(
            own,
            "InfoButton",
            (132.0, 73.0 - 30.0 * row as f64),
            (20.0, 20.0),
            ButtonOf {
                anchor: UPPER_LEFT,
                ..ButtonOf::default()
            },
        );
    }
    screen.button_of(
        own,
        "OffButton_00",
        (-106.0, 72.0),
        (44.0, 40.0),
        ButtonOf {
            anchor: UPPER_RIGHT,
            ..ButtonOf::default()
        },
    );
    screen.button_of(
        own,
        "OffButton_01",
        (-62.0, 72.0),
        (44.0, 40.0),
        ButtonOf {
            anchor: UPPER_RIGHT,
            active: false,
            ..ButtonOf::default()
        },
    );
    screen.memory.u16(planting + 0x1F8, 149);
    let view = screen.view_of(
        LIST_VIEW,
        ViewOf {
            parent: planting,
            ..ViewOf::default()
        },
    );
    screen.memory.u32(view + 0x88, &[LIST]);
    let rows = screen.manager();
    for (row, name) in ["Pecha Berry", "Oran Berry", "Lum Berry"]
        .into_iter()
        .enumerate()
    {
        screen.button_of(
            rows,
            "KinomiSelectBtn_",
            (-60.0, 63.0 - 30.0 * row as f64),
            (190.0, 28.0),
            ButtonOf {
                words: name,
                anchor: LEFT,
                ..ButtonOf::default()
            },
        );
    }
    for (field, value) in [
        (0x28, 30.0),
        (0x58, -67.0),
        (0x5C, 157.0),
        (0x60, 74.0),
        (0x64, 15.0),
        (0x68, 1.0),
        (0x6C, scroll),
    ] {
        write_f32(&screen.memory, LIST + field, &[value]);
    }
    screen.memory.u32(LIST + 0x78, &[rows]);
    screen.memory.write(LIST + 0xCD, b"\x01");
    screen
}

#[test]
fn test_a_list_s_rows_are_offered_with_their_help_and_the_slide_to_more() {
    let screen = planting(0.0);
    assert_eq!(
        screen.names(),
        [
            "remove Cheri Berry",
            "Pecha Berry",
            "help Pecha Berry",
            "Oran Berry",
            "help Oran Berry",
            "scroll down",
            "Confirm",
        ]
    );
    let found: HashMap<String, Target> = screen
        .found()
        .into_iter()
        .map(|target| (target.name.clone(), target))
        .collect();
    let at = |name: &str| (found[name].x, found[name].y);
    assert_eq!(at("Pecha Berry"), (195, 57));
    assert_eq!(at("help Pecha Berry"), (302, 57));
    assert_eq!(at("remove Cheri Berry"), (32, 68));
    assert_eq!(found["scroll down"].path, [(205, 90), (205, 61), (205, 61)]);
}

#[test]
fn test_a_list_at_its_end_is_turned_back_only() {
    let names = planting(1.0).names();
    assert!(names.contains(&"scroll up".to_string()));
    assert!(!names.contains(&"scroll down".to_string()));
}

#[test]
fn test_the_bean_crate_s_arrows_are_named_by_their_bean_and_those_not_drawn_left_out() {
    let screen = Screen::new();
    let manager = screen.manager_of(screen.view("N3App6Resort20LowerBeansSelectDrawE"));
    screen.button(manager, "BackButton", (-141.0, -104.0), (48.0, 32.0));
    screen.button_of(
        manager,
        "SelectButton",
        (0.0, -98.0),
        (124.0, 28.0),
        ButtonOf {
            words: "Confirm",
            ..ButtonOf::default()
        },
    );
    for kind in 0..3 {
        for arrow in 0..4 {
            screen.button_of(
                manager,
                &format!("CounterCursor_{arrow:02}"),
                (
                    (88 * kind - 76 + 20 * (arrow / 2)) as f64,
                    (-26 - 24 * (arrow % 2)) as f64,
                ),
                (16.0, 20.0),
                ButtonOf {
                    active: kind != 1,
                    ..ButtonOf::default()
                },
            );
        }
    }
    assert_eq!(
        screen.names(),
        [
            "Plain Beans up 10",
            "Plain Beans up 1",
            "Rainbow Beans up 10",
            "Rainbow Beans up 1",
            "Plain Beans down 10",
            "Plain Beans down 1",
            "Rainbow Beans down 10",
            "Rainbow Beans down 1",
            "Back",
            "Confirm",
        ]
    );
    let arrow = pelago::arrow("CounterCursor_03", None).unwrap();
    assert_eq!(arrow.as_deref(), Some("down 1"));
    assert_eq!(pelago::arrow("PageCursor_L", Some(0)).unwrap(), None);
}

const DRAW: i64 = 0x32000000;
const DATA: i64 = 0x32002000;
const CAMERA: i64 = 0x32004000;
const SAVE: i64 = 0x32006000;
const THINGS: i64 = 0x32008000;
const MODELS: i64 = 0x32010000;
const JOINTS: i64 = 0x32012000;
const PROCESS: i64 = 0x32014000;

const WIDE_OVER_TALL: f64 = 320.0 / 240.0;

/// Isle Abeens under a camera straight over it, 120 up and as many across a pixel: `beans` by kind
/// and place, the crate, and a Pikachu. With the memory it is in, which the Python's tests reach
/// through the `Pelago`.
fn isle(
    beans: &[(u8, f64, f64)],
    crate_: (f64, f64),
    pokemon: (f64, f64),
) -> (Arc<FakeMemory>, Pelago) {
    words();
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    memory.u32(DRAW, &[classes.add(pelago::DRAW_CLASS)]);
    memory.u32(PROCESS + pelago::DRAW, &[DRAW]);
    memory.u32(DRAW + pelago::DATA, &[DATA]);
    memory.u32(DRAW + pelago::CAMERA, &[CAMERA]);
    for at in pelago::TAKES {
        memory.write(DRAW + at, b"\x01");
    }
    memory.u32(DATA + pelago::SAVE, &[SAVE]);
    memory.u32(DATA + pelago::OPEN, &[1]);
    write_f32(&memory, CAMERA + pelago::AT, &[0.0, 120.0, 0.0]);
    // A quarter turn about x: the camera looks down, the north of the isle up the screen.
    let turn = 0.5f64.sqrt();
    write_f32(&memory, CAMERA + pelago::TURN, &[-turn, 0.0, 0.0, turn]);
    write_f32(
        &memory,
        CAMERA + pelago::TALL,
        &[std::f64::consts::FRAC_PI_2, WIDE_OVER_TALL],
    );
    memory.u32(
        SAVE + pelago::PROGRESS,
        &[pelago::THINGS_OPEN | pelago::POKEMON_OPEN],
    );
    memory.write(SAVE + pelago::LEVELS, b"\x01");
    memory.write(
        SAVE + pelago::KINDS,
        &[pelago::NO_BEAN as u8; pelago::MOST_BEANS as usize],
    );
    for (i, &(kind, x, z)) in beans.iter().enumerate() {
        let i = i as i64;
        let model = MODELS + 0x80 * i;
        memory.u32(DRAW + pelago::BEANS + pelago::BEAN * i, &[model]);
        memory.u32(model + 4, &[model + 0x40]);
        write_f32(&memory, model + 0x40 + pelago::PLACE, &[x, 0.0, z]);
        memory.write(SAVE + pelago::KINDS + i, &[kind]);
    }
    memory.u32(DRAW + pelago::THINGS[0], &[THINGS]);
    write_f32(&memory, THINGS, &[crate_.0, 0.0, crate_.1]);
    memory.u16(THINGS + 12, 0);
    memory.u16(THINGS + 14, pelago::CRATE);
    memory.u16(THINGS + pelago::THING + 12, 6);
    memory.u32(DRAW + pelago::HERE, &[1]);
    memory.u16(DRAW + pelago::SPECIES, 25);
    memory.u32(DRAW + pelago::JOINTS, &[JOINTS]);
    memory.u32(JOINTS + 4, &[JOINTS + 0x100]);
    memory.u32(JOINTS + 0x100 + 0xD0, &[1]);
    memory.u32(JOINTS + 0x100 + 0x100, &[JOINTS + 0x400]);
    memory.u32(JOINTS + 0x400 + pelago::JOINT_NAME, &[JOINTS + 0x800]);
    memory.write(JOINTS + 0x800, b"joint01\0");
    for (at, value) in [(0x54, pokemon.0), (0x64, 0.0), (0x74, pokemon.1)] {
        write_f32(&memory, JOINTS + 0x400 + at, &[value]);
    }
    let under = Pelago::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Rc::new(|| Some(PROCESS)),
        line(),
        Rc::new(|number| (number == 25).then(|| "Pikachu".to_string())),
    );
    (memory, under)
}

#[test]
fn test_an_isle_s_things_are_placed_by_its_camera_the_beans_first() {
    let (_memory, under) = isle(
        &[(14, 50.0, 60.0), (0, -50.0, -60.0)],
        (0.0, 0.0),
        (-100.0, 80.0),
    );
    let found: Vec<(String, i64, i64)> = under
        .targets(&|_x, _y| true)
        .unwrap()
        .into_iter()
        .map(|target| (target.name, target.x, target.y))
        .collect();
    assert_eq!(
        found,
        [
            ("Plain Bean".to_string(), 109, 59),
            ("Rainbow Bean".to_string(), 209, 179),
            ("Poké Bean Crate".to_string(), 159, 107),
            ("Pikachu".to_string(), 59, 187),
        ]
    );
}

#[test]
fn test_the_beans_held_and_those_in_the_crate_while_their_time_lasts() {
    let (memory, under) = isle(&[], (0.0, 0.0), (0.0, 0.0));
    // As sun_champion's_chamber's save has them, and the screen: seven colours of each.
    memory.write(
        SAVE + pelago::HAVE,
        &[19, 19, 7, 31, 7, 19, 31, 0, 2, 0, 0, 0, 0, 1, 1, 9],
    );
    assert_eq!(
        under.beans().unwrap(),
        ["Plain Beans 133", "Patterned Beans 3", "Rainbow Beans 1"]
    );
    memory.write(SAVE + pelago::IN_CRATES, b"\x14");
    for (left, said) in [
        (b"\xff\xff\xff", "0"),
        (b"\0\0\0", "0"),
        (b"\x1e\0\0", "20"),
        (b"\0\x28\x06", "20"),
    ] {
        memory.write(SAVE + pelago::CRATE_TIMES[0], left);
        assert_eq!(
            under.crate_().unwrap(),
            Some(format!("Poké Bean Crate: {said}"))
        );
    }
    memory.write(SAVE + pelago::LEVELS, b"\0");
    assert_eq!(
        under.crate_().unwrap(),
        None,
        "an isle not yet developed has none"
    );
}

/// The top screen draws them as icons alone: Aplenny's six plants a field, and Evelup's and Avue's
/// six Pokémon a group, an Egg in the springs with no level.
#[test]
fn test_each_field_s_berries_and_each_group_s_pokemon_are_the_save_s() {
    let (memory, under) = isle(&[], (0.0, 0.0), (0.0, 0.0));
    let none = IndexMap::new();
    assert!(
        under.groups(&none).unwrap().is_empty(),
        "Isle Abeens has neither"
    );
    memory.u32(DATA + pelago::ISLE, &[pelago::APLENNY]);
    let berries = [[155, 149, 155, 0, 0, 0], [149; 6], [0; 6]].concat();
    for (i, berry) in berries.into_iter().enumerate() {
        memory.u16(SAVE + pelago::BERRIES + 2 * i as i64, berry);
    }
    assert_eq!(
        under.groups(&none).unwrap(),
        ["Oran Berry 2, Cheri Berry 1", "Cheri Berry 6", ""]
    );
    let pikachu = |egg: bool| {
        let made = Made {
            species: 25,
            egg,
            ..Made::default()
        };
        record_with("", 0, made)
    };
    for (number, at) in [(pelago::EVELUP, 0x34A6), (pelago::AVUE, 0x453E)] {
        memory.u32(DATA + pelago::ISLE, &[number]);
        memory.write(
            SAVE + at,
            &vec![0; (pelago::STAY * pelago::MOST_PLANTS) as usize],
        );
        memory.write(SAVE + at + pelago::STAY, &pikachu(false));
        memory.write(SAVE + at + 7 * pelago::STAY, &pikachu(true));
        assert_eq!(
            under
                .groups(&IndexMap::from([(1, "Lv.15".to_string())]))
                .unwrap(),
            ["Pikachu Lv.15", "Egg", ""]
        );
    }
}

#[test]
fn test_a_tap_keeps_off_the_buttons_and_off_what_the_game_tests_first() {
    let (_memory, under) = isle(&[(7, 0.0, -12.0)], (0.0, 0.0), (4.0, 2.0));
    let by_name: HashMap<String, (i64, i64)> = under
        .targets(&|x, _y| x >= 155)
        .unwrap()
        .into_iter()
        .map(|target| (target.name, (target.x, target.y)))
        .collect();
    // The bean is under the crate: each point near it hits the crate, tested first.
    assert!(!by_name.contains_key("Patterned Bean"));
    assert_eq!(by_name["Poké Bean Crate"], (159, 107));
    assert!(by_name.get("Pikachu").is_none_or(|at| at.0 >= 174));
}

/// Its window has no button of its own, and is on the list of views before it opens.
#[test]
fn test_a_berry_s_description_is_tapped_away() {
    let screen = planting(0.0);
    let sheet = screen.view("N3app4tool19InfoWindowSheetTypeE");
    assert!(!screen.names().contains(&"continue".to_string()));
    screen.memory.write(sheet + 0x6D, &[1, 0]);
    let found: Vec<(String, i64, i64)> = screen
        .found()
        .into_iter()
        .map(|target| (target.name, target.x, target.y))
        .collect();
    assert_eq!(found, [("continue".to_string(), 160, 120)]);
}

/// Once Mohn has told of it, until his raft hut is visited.
#[test]
fn test_the_crate_is_left_out_while_it_answers_nothing() {
    let (memory, under) = isle(&[], (0.0, 0.0), (-100.0, 80.0));
    let said = [
        pelago::THINGS_OPEN,
        pelago::THINGS_OPEN | pelago::CRATE_TOLD,
        pelago::THINGS_OPEN | pelago::CRATE_TOLD | pelago::POKEMON_OPEN,
    ]
    .map(|done| {
        memory.u32(SAVE + pelago::PROGRESS, &[done]);
        let found = under.targets(&|_x, _y| true).unwrap();
        found.iter().any(|target| target.name == "Poké Bean Crate")
    });
    assert_eq!(said, [true, false, true]);
}

#[test]
fn test_nothing_on_an_isle_is_offered_while_mohn_talks() {
    let (memory, under) = isle(&[(0, 0.0, 60.0)], (0.0, 0.0), (-100.0, 80.0));
    memory.write(DRAW + pelago::TAKES[1], b"\0");
    assert!(under.targets(&|_x, _y| true).unwrap().is_empty());
}
