//! Pokémon Refresh, its fields as Sun keeps them (spike 363): petting, feeding and grooming.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_memories::record;
use super::test_sm_touch::sun_s_words;
use crate::core::rtti::ClassNames;
use crate::core::words;
use crate::games::common::petting::{self, Moods, Petted};
use crate::games::common::pokemon;
use crate::games::common::screen::ScreenText;
use crate::games::common::touch::{Target, Touching};
use crate::games::sm::lyt;
use crate::games::sm::refresh::{self, PROCESS, Refresh};
use crate::py::Result;

const VIEW: i64 = 0x31000000;
const FRAME: i64 = 0x31010000;
const RENDERER: i64 = 0x31020000;
const PIPELINE: i64 = 0x31030000;
const OPENED: i64 = 0x31040000;
const TROUBLE: i64 = 0x31050000;
const MODEL: i64 = 0x31060000;
const RECORD: i64 = 0x31070000;
const BUFFER: i64 = 0x32000000;
const BRAIN: i64 = FRAME + refresh::BRAIN;
const HAIR: &str = "N3App9Kawaigari19KawaigariHairObjectE";
const SICK: &str = refresh::SICK;

fn tools(file: i64, line: i64) -> Option<String> {
    let said = match (file, line) {
        (refresh::WORDS, 11) => "Medicine\nFor healing status conditions",
        (refresh::WORDS, 12) => "Comb\nFor grooming",
        (refresh::WORDS, 13) => "Brush\nFor dusting off sand",
        (refresh::WORDS, 14) => "Towel\nFor wiping off dirt",
        (refresh::WORDS, 15) => "Dryer\nFor drying wet Pokémon",
        (refresh::WORDS, 3) => "Affection",
        (refresh::WORDS, 4) => "Fullness",
        (refresh::WORDS, 5) => "Enjoyment",
        _ => return None,
    };
    Some(said.to_string())
}

/// Touch mode, as Refresh asks it.
#[derive(Default)]
struct Touch {
    holding: Rc<Cell<bool>>,
    carried: Vec<i64>,
}

impl Touching for Touch {
    fn targets(&mut self) -> Result<Vec<Target>> {
        Ok(Vec::new())
    }

    fn give(&mut self, _picked: &Target, _over: &Target) -> String {
        String::new()
    }

    fn tap(&mut self, _target: &Target) -> String {
        String::new()
    }

    fn carry(&mut self, pane: i64) -> Result<()> {
        self.carried.push(pane);
        Ok(())
    }
}

/// Refresh open on a Pokémon, its buttons up, and nothing wrong with it. Python's is a `Refresh`
/// itself; here it holds one, shared as the profile shares it.
struct Open {
    page: Rc<RefCell<Refresh>>,
    memory: Arc<FakeMemory>,
    classes: FakeClasses,
    keys: Touch,
    columns: Rc<RefCell<Vec<Vec<u8>>>>,
}

/// `be`'s defaults: the step, which buttons are up and the tool in use.
struct Being {
    step: i64,
    mode: i64,
    tool: i64,
}

impl Default for Being {
    fn default() -> Self {
        Being {
            step: 1,
            mode: refresh::MAIN,
            tool: refresh::NONE,
        }
    }
}

fn mode(mode: i64) -> Being {
    Being {
        mode,
        ..Being::default()
    }
}

fn write_f32(memory: &FakeMemory, address: i64, values: &[f64]) {
    for (i, &value) in values.iter().enumerate() {
        memory.write(address + 4 * i as i64, &(value as f32).to_le_bytes());
    }
}

impl Open {
    fn new() -> Open {
        words::r#use(Some(sun_s_words()));
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let keys = Touch::default();
        memory.u32(VIEW + refresh::FRAME, &[FRAME]);
        memory.u32(FRAME, &[OPENED]);
        memory.u32(OPENED + refresh::PARAM, &[0]);
        memory.u32(FRAME + refresh::RENDERER, &[RENDERER]);
        memory.u32(RENDERER + refresh::PIPELINE, &[PIPELINE]);
        memory.write(RENDERER + refresh::SCREEN, b"\x00");
        memory.u32(PIPELINE + refresh::WHICH, &[1, 0, BUFFER]);
        // Looked at straight on, from where a unit is a pixel: the middle of the scene is the
        // middle of the screen.
        write_f32(
            &memory,
            RENDERER + refresh::PROJECTION,
            &[
                2.0 / 319.0,
                0.0,
                0.0,
                0.0,
                0.0,
                2.0 / 239.0,
                0.0,
                0.0,
                0.0,
                0.0,
                1.0,
                0.0,
                0.0,
                0.0,
                0.0,
                1.0,
            ],
        );
        write_f32(
            &memory,
            RENDERER + refresh::LOOKED,
            &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        );
        memory.write(
            FRAME + refresh::TROUBLES,
            &vec![0; 4 * refresh::MOST_TROUBLES as usize],
        );
        let columns = Rc::new(RefCell::new(vec![vec![0u8; refresh::NARROW as usize]; 320]));
        let drawn = {
            let columns = columns.clone();
            Rc::new(move |reads: &[(i64, i64)]| {
                let first = BUFFER + refresh::PICTURE;
                Ok(reads
                    .iter()
                    .map(|&(at, size)| {
                        let column = &columns.borrow()[((at - first) / refresh::NARROW) as usize];
                        (at, column[..size as usize].to_vec())
                    })
                    .collect::<IndexMap<i64, Vec<u8>>>())
            })
        };
        let page = Refresh::new(
            memory.clone(),
            Arc::new(ClassNames::new(memory.clone(), CODE)),
            Rc::new(|| Ok(Some(VIEW))),
            keys.holding.clone(),
            Rc::new(tools),
            Some(drawn),
        )
        .shared();
        let open = Open {
            page,
            memory,
            classes,
            keys,
            columns,
        };
        open.be(refresh::IDLE, 1);
        open
    }

    /// Draw a part of the Pokémon over a box, the picture read before forgotten.
    fn paint(&self, (left, top, right, bottom): (usize, usize, usize, usize), part: u8) {
        *self.page.borrow().whole.borrow_mut() = (f64::NEG_INFINITY, None);
        for column in &mut self.columns.borrow_mut()[left..=right] {
            for y in top..=bottom {
                column[3 * (239 - y) + 2] = part;
            }
        }
    }

    fn be(&self, state: i64, part: i64) {
        self.be_with(state, part, Being::default(), &[]);
    }

    /// `be(state, part, step, mode, tool, **brain)`, each of `brain` by where it is kept.
    fn be_with(&self, state: i64, part: i64, being: Being, brain: &[(i64, i64)]) {
        self.memory.u32(VIEW + refresh::MODE, &[being.mode]);
        self.memory
            .write(BRAIN, &vec![0; refresh::BITES as usize + 4]);
        self.memory
            .u32(BRAIN + refresh::STATE, &[state, part, being.step]);
        self.memory.u32(BRAIN + refresh::SPECIES, &[0]); // none, so no sentence of a species
        for &(at, value) in brain {
            self.memory.u32(BRAIN + at, &[value]);
        }
        self.memory.u32(FRAME + refresh::TOOL, &[being.tool]);
    }

    /// Put troubles on the Pokémon: a class, and how far right and up of the middle it is.
    fn wrong(&self, what: &[(&str, f64, f64)]) {
        for i in 0..refresh::MOST_TROUBLES {
            let (at, model) = (TROUBLE + 0x100 * i, MODEL + 0x100 * i);
            let one = what.get(i as usize);
            self.memory.u32(
                FRAME + refresh::TROUBLES + 4 * i,
                &[if one.is_some() { at } else { 0 }],
            );
            if let Some(&(name, x, y)) = one {
                self.memory.write(at, &[0; 0xA8]);
                self.memory.u32(at, &[self.classes.add(name), model]);
                self.memory.u32(at + 0xA4, &[0x10]);
                write_f32(&self.memory, model, &[0.0, x, y, 0.0, 0.0, 0.0, 0.0]);
            }
        }
    }

    fn have(&self, first: i64, beans: &[(i64, u8)]) {
        let mut kinds: Vec<i64> = beans.iter().map(|&(kind, _count)| kind).collect();
        kinds.resize(15, refresh::NONE);
        self.memory.u32(FRAME + refresh::KINDS, &kinds);
        let mut counts: Vec<u8> = beans.iter().map(|&(_kind, count)| count).collect();
        counts.resize(16, 0);
        self.memory.write(FRAME + refresh::COUNTS, &counts);
        self.memory.u32(FRAME + refresh::FIRST, &[first]);
    }

    fn poll(&mut self, running: Option<&str>) -> Vec<String> {
        Refresh::poll(&self.page, running, &mut self.keys)
            .unwrap()
            .into_iter()
            .map(|(_log, line, _category)| line)
            .collect()
    }

    fn offered(&mut self) -> Vec<Target> {
        self.poll(Some(PROCESS));
        self.page.borrow_mut().targets().unwrap()
    }

    fn named(&mut self) -> Vec<String> {
        names(&self.offered())
    }

    fn said(&mut self) -> Vec<String> {
        self.poll(Some(PROCESS))
    }
}

fn names(targets: &[Target]) -> Vec<String> {
    targets.iter().map(|target| target.name.clone()).collect()
}

/// With tangles on it the Pokémon takes no pet, whatever picture of its parts a tool left.
#[test]
fn test_the_stylus_is_offered_only_where_the_game_draws_parts_to_pet() {
    let mut page = Open::new();
    assert!(page.named().is_empty());
    let mut page = Open::new();
    page.paint((100, 60, 220, 200), 8);
    assert_eq!(page.named(), ["stylus"]);
    page.be(refresh::UNWELL, 1);
    assert!(page.named().is_empty());
    page.be(10, 1);
    assert!(page.named().is_empty(), "closing");
}

/// Asleep or with its back turned it keeps the buttons away, Back too, until it is touched.
#[test]
fn test_a_pokemon_that_waits_for_a_touch_as_refresh_opens_is_offered_to_beckon() {
    let mut page = Open::new();
    for part in [
        refresh::BACK_TURNED,
        refresh::NODDING_OFF,
        refresh::SLEEPING,
        refresh::LOOKING_ABOUT,
    ] {
        page.be_with(refresh::ARRIVING, part, mode(refresh::AWAY), &[]);
        let offered = page.offered();
        let [beckon] = offered.as_slice() else {
            panic!("{offered:?}");
        };
        assert_eq!(
            (beckon.name.trim(), beckon.path.as_slice(), beckon.seconds),
            ("beckon", &[petting::BECKON][..], refresh::BECKON_SECONDS)
        );
    }
    page.be_with(refresh::ARRIVING, 13, mode(refresh::AWAY), &[]);
    assert!(page.named().is_empty(), "coming up by itself");
}

#[test]
fn test_the_bar_offers_the_beans_it_shows_by_colour_and_the_way_to_the_rest() {
    let mut page = Open::new();
    page.be_with(refresh::FEEDING, refresh::BAR_OPEN, mode(refresh::BAR), &[]);
    let mut beans: Vec<(i64, u8)> = (0..7).map(|kind| (kind, kind as u8 + 1)).collect();
    beans.extend([(7, 2), (14, 1)]);
    page.have(0, &beans);
    assert_eq!(
        page.named(),
        [
            "Plain Beans red 1",
            "Plain Beans blue 2",
            "Plain Beans light blue 3",
            "Plain Beans green 4",
            "Plain Beans yellow 5",
            "Plain Beans purple 6",
            "scroll right",
        ]
    );
    page.have(3, &beans);
    let found = page.offered();
    assert_eq!(
        names(&found),
        [
            "scroll left",
            "Plain Beans green 4",
            "Plain Beans yellow 5",
            "Plain Beans purple 6",
            "Plain Beans orange 7",
            "Patterned Beans red 2",
            "Rainbow Beans 1",
        ]
    );
    assert!(
        found[1..].iter().all(|target| target.rest != 0.0),
        "pressed until it comes out of the bar"
    );
}

#[test]
fn test_a_bean_picked_up_goes_to_the_mouth_or_back_while_it_is_whole() {
    let mut page = Open::new();
    page.be_with(refresh::FEEDING, 3, mode(refresh::BAR), &[]);
    page.keys.holding.set(true);
    assert_eq!(page.named(), ["", "put back"]);
    page.be_with(
        refresh::FEEDING,
        1,
        mode(refresh::BAR),
        &[(refresh::BITES, 1)],
    );
    assert_eq!(page.named(), [""]);
}

#[test]
fn test_the_tray_offers_the_tools_and_a_tool_in_use_only_what_is_wrong() {
    let mut page = Open::new();
    page.wrong(&[(HAIR, 0.0, 0.0), (HAIR, 40.0, 50.0)]);
    page.be_with(refresh::GROOMING, 2, mode(refresh::TRAY), &[]);
    let found = page.offered();
    assert_eq!(
        names(&found),
        [
            "Medicine", "Comb", "Towel", "Brush", "Dryer", "tangle", "tangle",
        ]
    );
    let places: Vec<(i64, i64)> = found[5..].iter().map(|at| (at.x, at.y)).collect();
    assert_eq!(places, [(160, 120), (199, 70)]);
    assert!(
        found[..5].iter().all(|target| target.rest != 0.0),
        "pressed before it is carried off"
    );
    page.paint((175, 60, 220, 200), 8); // the first one's middle hangs beside it
    page.keys.holding.set(true);
    let using = |tool| Being {
        mode: refresh::TRAY,
        tool,
        ..Being::default()
    };
    page.be_with(refresh::GROOMING, 1, using(refresh::COMB), &[]);
    let found = page.offered();
    assert_eq!(names(&found), ["tangle, head", "tangle, head"]);
    assert_eq!(
        page.keys.carried,
        [found[0].pane, found[1].pane],
        "the press follows it as it moves"
    );
    page.be_with(refresh::GROOMING, 1, using(refresh::DRYER), &[]);
    let ((start, _), (end, _)) = page.offered()[0].rub.unwrap();
    assert_eq!(
        (start + end) / 2,
        160 + refresh::BLOWN,
        "the dryer blows to its left"
    );
}

#[test]
fn test_what_is_wrong_is_said_once_the_buttons_are_up_and_as_each_goes() {
    let mut page = Open::new();
    page.wrong(&[(HAIR, 0.0, 0.0), (HAIR, 40.0, 50.0)]);
    page.be_with(0, 0, mode(refresh::AWAY), &[]);
    assert!(page.said().is_empty());
    page.be(refresh::UNWELL, 1);
    assert_eq!(page.said(), [" has 2 tangles"]);
    page.wrong(&[(HAIR, 0.0, 0.0)]);
    assert_eq!(page.said(), ["clean, 1 left"]);
    page.wrong(&[]);
    assert_eq!(page.said(), ["all clean"]);
    page.wrong(&[(SICK, 0.0, 0.0)]);
    page.poll(None);
    assert_eq!(page.said(), [" is poisoned"]);
    page.wrong(&[]);
    assert_eq!(page.said(), [" is cured"]);
}

#[test]
fn test_leaving_with_a_tangle_on_it_is_not_called_clean() {
    let mut page = Open::new();
    page.wrong(&[(HAIR, 0.0, 0.0)]);
    page.be(refresh::UNWELL, 1);
    assert_eq!(page.said(), [" has a tangle"]);
    page.be_with(10, 102, mode(4), &[]);
    page.wrong(&[]);
    assert!(page.said().is_empty());
}

/// What the moods say of the page as it stands, polled first as the profile has it.
fn moods_said(page: &mut Open, moods: &mut Moods, running: Option<&str>) -> Vec<String> {
    page.poll(running);
    moods
        .poll(running, &mut page.keys)
        .unwrap()
        .into_iter()
        .map(|(_log, line, _category)| line.trim().to_string())
        .collect()
}

#[test]
fn test_a_pokemon_left_alone_falls_asleep_and_back_says_no_such_thing() {
    let mut page = Open::new();
    let mut moods = Moods::new(page.page.clone(), false);
    let mut said = |state: Option<(i64, i64)>| {
        if let Some((state, part)) = state {
            page.be(state, part);
        }
        moods_said(&mut page, &mut moods, state.map(|_| PROCESS))
    };

    said(Some((refresh::IDLE, 1)));
    assert_eq!(said(Some((refresh::IDLE, 3))), ["is watching your hand"]);
    assert!(said(Some((10, 1))).is_empty(), "Back");
    said(Some((refresh::IDLE, 1)));
    assert_eq!(said(Some((refresh::IDLE, 4))), ["is dozing off"]);
    assert_eq!(said(Some((10, 1))), ["is asleep"]);
    said(None);
    assert_eq!(
        said(Some((refresh::ARRIVING, refresh::NODDING_OFF))),
        ["is dozing off"]
    );
    assert_eq!(
        said(Some((refresh::ARRIVING, 13))),
        ["woke up", "comes up to you"]
    );
    assert_eq!(
        said(Some((refresh::ARRIVING, refresh::BACK_TURNED))),
        ["has its back turned"]
    );
}

/// Amie's messages call Pikachu Rock Star form 1, which in Alola is a cap.
///
/// Python's puts a male in place of `_record`; here one is in the memory it is read from.
#[test]
fn test_a_form_is_said_as_the_one_it_is_drawn_as() {
    let mut page = Open::new();
    page.memory.u32(OPENED + refresh::PARAM, &[RECORD]);
    page.memory
        .u32(RECORD, &[page.classes.add(pokemon::PARAM_CLASS)]);
    page.memory.u32(
        RECORD + pokemon::PARAM_RECORD,
        &[RECORD + pokemon::RECORD_IN_PARAM],
    );
    page.memory.write(
        RECORD + pokemon::RECORD_IN_PARAM,
        &record(0x101, 25, "Pikachu", false),
    );
    let mut forms: Vec<Option<String>> = Vec::new();
    for (species, form) in [
        (25, 1),
        (25, 7),
        (25, 0),
        (20, 1),
        (20, 2),
        (774, 3),
        (774, 9),
    ] {
        page.be_with(
            refresh::IDLE,
            1,
            Being::default(),
            &[(refresh::SPECIES, species), (refresh::FORM, form)],
        );
        page.poll(Some(PROCESS));
        forms.push(page.page.borrow().form().unwrap());
    }
    let forms: Vec<Option<&str>> = forms.iter().map(Option::as_deref).collect();
    assert_eq!(
        forms,
        [
            Some("cap"),
            Some("cap"),
            None,
            Some("1"),
            Some("1"),
            Some("3"),
            Some("7"),
        ]
    );
}

#[test]
fn test_a_hand_held_up_is_said_and_a_high_five_as_the_hand_is_touched() {
    let mut page = Open::new();
    let mut moods = Moods::new(page.page.clone(), false);
    let mut said = |step: i64, brain: &[(i64, i64)]| {
        let being = Being {
            step,
            ..Being::default()
        };
        page.be_with(refresh::PETTED, 1, being, brain);
        moods_said(&mut page, &mut moods, Some(PROCESS))
    };

    said(1, &[]);
    assert_eq!(said(101, &[]), ["is holding up its hand"]);
    assert_eq!(said(102, &[(refresh::FIVED, 1)]), ["High five!"]);
    let (affection, enjoyment) = (refresh::AFFECTION, refresh::ENJOYMENT);
    assert_eq!(said(1, &[(affection, 4), (enjoyment, 20)])[0], "4 hearts");
    assert_eq!(
        said(1, &[(affection, 4), (enjoyment, 40)]),
        ["didn't like that..."]
    );
}

/// Python's panes are a fake `Layouts`' by number; here they are `FakeLayouts`' own, under one
/// layout, in the same order.
#[test]
fn test_the_pokemon_chosen_has_its_meters_counted_and_the_sign_that_it_needs_care() {
    words::r#use(Some(sun_s_words()));
    let memory = FakeMemory::new();
    let fake = FakeLayouts::with_shape(&memory, &FakeClasses::new(memory.clone()), lyt::SHAPE);
    let (_work, root) = fake.screen_with(0x30020000, false, false);
    let pane = |number: i64| 0x30030000 + 0x400 * number;
    let name = |pane: i64, name: &str| {
        memory.write(pane + fake.shape.name, format!("{name}\0").as_bytes());
    };
    name(root, "RootPane");
    for (number, called) in [
        (1, "PokeName"),
        (2, "Param_00"),
        (3, "Param_01"),
        (4, "Param_02"),
        (5, "TextBox_00"),
        (10, "BGParam_00"),
        (11, "BGParam_01"),
        (12, "BGParam_02"),
        (20, "NakayoshiIcon_00"),
        (21, "NakayoshiIcon_01"),
        (22, "ManpukuIcon_00"),
        (30, "StainIcon"),
    ] {
        fake.pane(pane(number), root);
        name(pane(number), called);
    }
    fake.visible(pane(22), false);
    fake.track().unwrap();
    let words = [
        (1, "Rain"),
        (2, "Affection"),
        (3, "Fullness"),
        (4, "Enjoyment"),
        (5, "Switch Pokémon!"),
    ];
    let said = || -> Vec<String> {
        fake.layouts.refresh();
        let found = words
            .iter()
            .map(|&(number, text)| {
                let piece = ScreenText {
                    root,
                    ..ScreenText::new(pane(number), text, false)
                };
                (pane(number), piece)
            })
            .collect();
        refresh::choosing(&fake.layouts, found)
            .unwrap()
            .into_values()
            .map(|piece| piece.text)
            .collect()
    };

    assert_eq!(
        said(),
        [
            "Rain needs care",
            "Affection 2 of 5",
            "Fullness 0 of 5",
            "Enjoyment 0 of 5",
            "Switch Pokémon!",
        ]
    );
    for number in [10, 11, 12, 20, 21, 30] {
        fake.visible(pane(number), false); // an Egg, whose numbers the game leaves grey and empty
    }
    assert_eq!(said(), words.map(|(_, text)| text));
}
