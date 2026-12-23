//! The Roller of the Ultra games' Sophocles's trial (spike 366), over the works its scripts keep.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::folders::data_path;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::field::keys::{DEFAULT_CONTEXTS, ROLLER, ROLLER_BOARD};
use crate::games::sm::roller::{
    Board, FACINGS, LATER, PANELS, Placed, ROUND, Roller, STORY, presses,
};

const ZONE: i64 = 0xF5;
const WEST: i64 = 6;
const NORTH_EAST: i64 = 1;
const EAST: i64 = 2;

/// Python's autouse fixture: Sun's words, put in place by each test that says any.
fn sun_words() {
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&data_path().unwrap().join("sm")),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
}

/// The trial's works, and the Roller over them.
struct Trial {
    works: Rc<RefCell<IndexMap<i64, i64>>>,
    asked: Rc<Cell<i64>>,
    roller: Roller,
}

impl Trial {
    fn new(aid: bool) -> Self {
        sun_words();
        let works: Rc<RefCell<IndexMap<i64, i64>>> = Rc::default();
        let asked: Rc<Cell<i64>> = Rc::default();
        let work = {
            let (works, asked) = (works.clone(), asked.clone());
            Rc::new(move |number: i64| {
                asked.set(asked.get() + 1);
                Ok(works.borrow().get(&number).copied())
            })
        };
        Trial {
            works,
            asked,
            roller: Roller::new(Some(ZONE), Some(work), Some("Charjabug".to_string()), aid),
        }
    }

    fn set(&self, story: i64, number: i64, placed: &[Placed]) {
        let mut works = IndexMap::from([(STORY, story), (ROUND, number)]);
        works.extend((0..9).map(|panel| (PANELS + panel, 100)));
        for (which, &(column, row, facing)) in (0..).zip(placed) {
            works.insert(PANELS + 3 * column + row, which);
            works.insert(FACINGS + which, facing);
        }
        *self.works.borrow_mut() = works;
    }

    fn poll(&mut self, zone: Option<i64>) -> Option<String> {
        self.roller.poll(zone).unwrap()
    }
}

#[test]
fn test_a_round_is_said_whole_and_a_turn_by_where_the_charjabug_are() {
    let mut trial = Trial::new(false);
    trial.set(8, 1, &[(0, 1, WEST), (1, 2, WEST), (2, 1, WEST)]);
    let whole = "Charjabug west, east and south facing west. \
                 Orange panels southwest, south and southeast. \
                 Each button turns the four panels at its corner counterclockwise";
    assert_eq!(trial.poll(Some(ZONE)).as_deref(), Some(whole));
    assert_eq!(trial.poll(Some(ZONE)), None);
    trial.set(8, 1, &[(1, 1, WEST), (1, 2, WEST), (2, 1, WEST)]);
    assert_eq!(
        trial.poll(Some(ZONE)).as_deref(),
        Some("Charjabug middle, east and south")
    );
    assert_eq!(
        trial.roller.whole(),
        Some(whole.replace(
            "west, east and south facing",
            "middle, east and south facing"
        ))
    );
}

/// Nothing marks its line on the screen, so pa3ds says what is there: the way they face.
#[test]
fn test_the_last_round_has_no_orange_panels_and_says_so() {
    let mut trial = Trial::new(false);
    trial.set(
        9,
        2,
        &[(0, 0, NORTH_EAST), (0, 1, NORTH_EAST), (2, 1, NORTH_EAST)],
    );
    let said = trial.poll(Some(ZONE)).unwrap();
    assert!(
        said.starts_with("Charjabug northwest, west and east facing northeast. No orange panels."),
        "{said}"
    );
}

#[test]
fn test_the_later_game_says_the_way_each_faces() {
    let mut trial = Trial::new(false);
    trial.set(LATER, 3, &[(0, 0, 6), (2, 0, 6), (1, 1, 4)]);
    let said = trial.poll(Some(ZONE)).unwrap();
    assert!(
        said.starts_with(
            "Charjabug northwest facing west, northeast facing west and middle facing south. \
             Orange panels northwest facing west, northeast facing east and south facing south."
        ),
        "{said}"
    );
    trial.set(LATER, 3, &[(0, 1, 4), (2, 0, 6), (1, 1, 4)]);
    assert_eq!(
        trial.poll(Some(ZONE)).as_deref(),
        Some("Charjabug northeast facing west, west facing south and middle facing south")
    );
}

/// ADR-0022: the Roller's key is its own only while a round is played.
#[test]
fn test_nothing_is_said_between_rounds_or_amid_a_turn_or_read_elsewhere() {
    let mut trial = Trial::new(false);
    let three = [(0, 1, WEST), (1, 2, WEST), (2, 1, WEST)];
    trial.set(10, 1, &three);
    assert!(trial.poll(Some(ZONE)).is_none() && !trial.roller.open());
    trial.set(8, 1, &three[..2]);
    assert!(trial.poll(Some(ZONE)).is_none() && !trial.roller.open());
    trial.set(8, 1, &three);
    trial.works.borrow_mut().insert(PANELS, 0);
    assert!(trial.poll(Some(ZONE)).is_none() && trial.roller.whole().is_none());
    trial.set(8, 1, &three);
    assert!(trial.poll(Some(ZONE)).is_some() && trial.roller.open());
    // A battle, off the field, and back: the round was already said.
    assert!(trial.poll(None).is_none() && !trial.roller.open());
    trial.asked.set(0);
    assert!(trial.poll(Some(ZONE + 1)).is_none() && trial.asked.get() == 0);
    assert_eq!(
        DEFAULT_CONTEXTS[ROLLER],
        IndexMap::from([("r".to_string(), ROLLER_BOARD.to_string())])
    );
}

/// ADR-0017. The board is us_sophocles's_trial's last save, solved live by these presses.
#[test]
fn test_the_buttons_left_are_the_key_s_alone_and_only_with_help_for_puzzles_on() {
    let saved = [(0, 0, WEST), (1, 0, WEST), (2, 1, WEST)];
    let (mut plain, mut aided) = (Trial::new(false), Trial::new(true));
    for trial in [&mut plain, &mut aided] {
        trial.set(8, 1, &saved);
        let said = trial.poll(Some(ZONE)).unwrap();
        assert!(!said.contains("Press"));
        assert_eq!(trial.roller.whole(), Some(said));
    }
    assert_eq!(plain.roller.asked(), plain.roller.whole());
    assert_eq!(
        aided.roller.asked(),
        Some(format!(
            "{}. Press northwest, northwest, southwest, northwest, southeast and southeast",
            aided.roller.whole().unwrap()
        ))
    );
}

#[test]
fn test_every_board_of_the_trial_can_be_solved_and_how_far_the_worst_is() {
    let board = |round: i64, at: [(i64, i64); 3]| Board {
        round,
        later: false,
        placed: at.map(|(x, y)| (x, y, WEST)).to_vec(),
    };
    let cells: Vec<(i64, i64)> = (0..3).flat_map(|x| (0..3).map(move |y| (x, y))).collect();
    let worst = [0, 1, 2].map(|round| {
        let mut worst = 0;
        for a in 0..9 {
            for b in a + 1..9 {
                for c in b + 1..9 {
                    let at = [cells[a], cells[b], cells[c]];
                    worst = worst.max(presses(&board(round, at)).len());
                }
            }
        }
        worst
    });
    assert_eq!(worst, [7, 7, 6]);
    assert!(presses(&board(1, [(0, 2), (1, 2), (2, 2)])).is_empty());
}

/// Each has to face its outline's way, west along the middle row in the second of its rounds:
/// two a quarter clockwise of it, on the panels the northwest button brings there.
#[test]
fn test_the_later_game_s_charjabug_turn_with_their_panels() {
    let north = 0;
    let board = |placed: [Placed; 3]| Board {
        round: 4,
        later: true,
        placed: placed.to_vec(),
    };
    assert_eq!(
        presses(&board([(0, 0, north), (0, 1, north), (2, 1, WEST)])),
        ["way-north-west"]
    );
    // In their places and facing the wrong way is not solved.
    assert!(!presses(&board([(0, 1, WEST), (1, 1, EAST), (2, 1, WEST)])).is_empty());
}
