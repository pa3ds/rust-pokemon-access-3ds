//! The Roller of Sophocles's trial in the Ultra games: nine panels, three by three, with a rotate
//! button at each corner, which carry three Charjabug the player brings into a line (spike 366,
//! from the scripts of Ultra Sun's zone 0xf5 and us_sophocles's_trial).
//!
//! The scripts keep it all in the save's works:
//!
//! ```text
//! 0x41db  how far the trial is: 7, 8 and 9 while its three rounds are played, 16 while the game
//!         Sophocles offers afterwards is
//! 0x4326  the round, 0 to 2 the trial's and 3 to 6 the later game's
//! 0x4327  nine panels, down each column from the west one: the Charjabug on it, or 100
//! 0x433a  the way each Charjabug faces, an eighth clockwise from north
//! ```
//!
//! A button turns the four panels at its corner a quarter counterclockwise, the arrows the game
//! draws on them as they turn. The panels to fill glow orange, but for the trial's last round,
//! where none does and all the player has to go by is which way the Charjabug face: pa3ds says
//! there are none, as the screen shows it, and not where the line goes. A line made leaves the
//! panels for the cable at the board's side, so no later turn breaks it.
//!
//! In the trial a Charjabug keeps the way it faces as it is turned, and any way will do. In the
//! later game it turns with its panel and has to face as its orange panel's outline does.
//!
//! Bound by:
//! - ADR-0017: the buttons that solve a round are an Extra, `[pa3ds.extras] puzzle_aid`, and only
//!   its key says them.
//! - ADR-0022: its key is taken only while a round is played.
//! - ADR-0036: what is drawn and never named is said in a word of pa3ds's own, out of a data file.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use crate::core::pathfind::EIGHTHS;
use crate::core::words::{listed, own};
use crate::games::sm::field::reader::Works;
use crate::py::{self, Result};

pub const STORY: i64 = 0x41DB;
pub const ROUND: i64 = 0x4326;
pub const PANELS: i64 = 0x4327;
pub const FACINGS: i64 = 0x433A;
pub const LATER: i64 = 16;
/// What the story's work holds while a round is on: the later game's, and the trial's three. A
/// `frozenset` in Python, only ever tested for membership.
pub const PLAYED: [i64; 4] = [7, 8, 9, LATER];
pub const CHARJABUG: i64 = 737;
/// How many Charjabug every round has. A read amid a turn finds one twice or one missing.
pub const COUNT: usize = 3;

/// A panel's column from the west and row from the north, and the way faced on it.
pub type Placed = (i64, i64, i64);
/// The panels each round's script draws orange, and the way the outline on each faces. The trial's
/// last round, 2, draws none.
pub const ORANGE: [(i64, [Placed; 3]); 6] = [
    (0, [(0, 0, 6), (1, 0, 6), (2, 0, 6)]),
    (1, [(0, 2, 6), (1, 2, 6), (2, 2, 6)]),
    (3, [(0, 0, 6), (2, 0, 2), (1, 2, 4)]),
    (4, [(0, 1, 6), (1, 1, 6), (2, 1, 6)]),
    (5, [(1, 1, 4), (0, 2, 4), (2, 2, 4)]),
    (6, [(1, 0, 3), (1, 1, 5), (1, 2, 3)]),
];
/// The line of the round that draws none, southwest to northeast, by its script.
pub const UNDRAWN: [(i64, [Placed; 3]); 1] = [(2, [(0, 2, 1), (1, 1, 1), (2, 0, 1)])];
/// Where a button takes each of its four panels, by its place among them: counterclockwise.
pub const TURN: [((i64, i64), (i64, i64)); 4] = [
    ((0, 0), (0, 1)),
    ((0, 1), (1, 1)),
    ((1, 1), (1, 0)),
    ((1, 0), (0, 0)),
];
/// Each button by the northwest one of its four panels.
pub const CORNERS: [((i64, i64), &str); 4] = [
    ((0, 0), "way-north-west"),
    ((1, 0), "way-north-east"),
    ((0, 1), "way-south-west"),
    ((1, 1), "way-south-east"),
];
/// What each panel is said as, a row at a time from the north.
pub const NAMES: [[&str; 3]; 3] = [
    ["way-north-west", "way-north", "way-north-east"],
    ["way-west", "roller-middle", "way-east"],
    ["way-south-west", "way-south", "way-south-east"],
];

/// `lines.get(round)`, of `ORANGE` or `UNDRAWN`.
fn line_of(lines: &'static [(i64, [Placed; 3])], round: i64) -> Option<&'static [Placed]> {
    lines
        .iter()
        .find(|(each, _)| *each == round)
        .map(|(_, line)| line.as_slice())
}

/// The panels as a poll finds them.
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    pub round: i64,
    pub later: bool,
    /// Where the Charjabug are, along each row from the northwest.
    pub placed: Vec<Placed>,
}

/// The Roller while a round is played: its board said as a round starts and after each turn,
/// and whole on its key (`keys.ROLLER`).
pub struct Roller {
    zone: Option<i64>,
    works: Option<Works>,
    charjabug: Option<String>,
    aid: bool,
    board: Option<Board>,
    /// The round last said whole.
    round: Option<i64>,
}

impl Roller {
    /// `zone` is the trial's (`VersionLayout.roller`), None in Sun and Moon, whose trial has
    /// no Roller; `works` the save's works, `charjabug` what the game calls one, and `aid`
    /// `[pa3ds.extras] puzzle_aid`, which Python defaults to False.
    pub fn new(
        zone: Option<i64>,
        works: Option<Works>,
        charjabug: Option<String>,
        aid: bool,
    ) -> Self {
        Roller {
            zone,
            works,
            charjabug,
            aid,
            board: None,
            round: None,
        }
    }

    /// Whether a round is played, and its key is the Roller's.
    pub fn open(&self) -> bool {
        self.board.is_some()
    }

    /// What to say of the board as it is now, or None: whole as a round starts, and where the
    /// Charjabug are after a turn. `zone` is the player's, None off the field; nothing is read
    /// anywhere but in the trial's.
    pub fn poll(&mut self, zone: Option<i64>) -> Result<Option<String>> {
        if zone.is_none() {
            self.board = None;
            return Ok(None);
        }
        let Some(works) = self
            .works
            .as_ref()
            .filter(|_| zone == self.zone && self.charjabug.is_some())
        else {
            self.board = None;
            self.round = None;
            return Ok(None);
        };
        let board = read(works)?;
        let was = std::mem::replace(&mut self.board, board);
        let Some(board) = self
            .board
            .as_ref()
            .filter(|board| Some(*board) != was.as_ref())
        else {
            return Ok(None);
        };
        if Some(board.round) != self.round {
            self.round = Some(board.round);
            return Ok(self.whole());
        }
        Ok(Some(self.charjabug_on(board, board.later)))
    }

    /// What its key says: the board whole, and with `aid` the buttons left to press.
    pub fn asked(&self) -> Option<String> {
        let whole = self.whole();
        let left = match &self.board {
            Some(board) if self.aid => presses(board),
            _ => Vec::new(),
        };
        let Some(whole) = whole.as_ref().filter(|_| !left.is_empty()) else {
            return whole;
        };
        let buttons: Vec<String> = left.into_iter().map(|button| own(button, &[])).collect();
        let buttons = listed(buttons.iter().map(String::as_str));
        let press = own("roller-press", &[("buttons", &buttons)]);
        Some(format!("{whole}. {press}"))
    }

    /// Where the Charjabug are and which way they face, the orange panels, and what a button
    /// does.
    pub fn whole(&self) -> Option<String> {
        let board = self.board.as_ref()?;
        Some(
            [
                self.charjabug_on(board, true),
                match line_of(&ORANGE, board.round) {
                    None => own("roller-no-orange", &[]),
                    Some(orange) => {
                        own("roller-orange", &[("panels", &panels(orange, board.later))])
                    }
                },
                own("roller-buttons", &[]),
            ]
            .join(". "),
        )
    }

    fn charjabug_on(&self, board: &Board, facing: bool) -> String {
        own(
            "roller-charjabug",
            &[
                ("charjabug", &self.charjabug.as_deref().unwrap_or_default()),
                ("panels", &panels(&board.placed, facing)),
            ],
        )
    }
}

/// The board, or None while no round is played or a turn is being written. A read a work,
/// 14 in all: 7 ms on a busy machine, at the screen's polls and in this one room.
fn read(works: &Works) -> Result<Option<Board>> {
    let Some(story) = works(STORY)?.filter(|story| PLAYED.contains(story)) else {
        return Ok(None);
    };
    let mut placed: Vec<Placed> = Vec::new();
    let mut found: HashSet<i64> = HashSet::new();
    for row in 0..3 {
        for column in 0..3 {
            let Some(held) = works(PANELS + 3 * column + row)?.filter(|held| (0..9).contains(held))
            else {
                continue;
            };
            found.insert(held);
            let way = works(FACINGS + held)?.unwrap_or(0);
            placed.push((column, row, py::modulo(way, EIGHTHS.len() as i64)));
        }
    }
    let number = works(ROUND)?;
    Ok(number
        .filter(|_| found.len() == COUNT && placed.len() == COUNT)
        .map(|round| Board {
            round,
            later: story == LATER,
            placed,
        }))
}

/// The fewest buttons that solve the round from `board`, in order, each by its message; none
/// where it is solved or its line is not known.
pub fn presses(board: &Board) -> Vec<&'static str> {
    let line = line_of(&ORANGE, board.round)
        .or_else(|| line_of(&UNDRAWN, board.round))
        .unwrap_or_default();

    // Python's `frozenset`, whose order never matters: each button turns the whole of it.
    fn seen_as(later: bool, placed: impl Iterator<Item = Placed>) -> BTreeSet<Placed> {
        // In the trial any way will do, so none is told apart.
        placed
            .map(|(x, y, way)| (x, y, if later { way } else { 0 }))
            .collect()
    }

    let start = seen_as(board.later, board.placed.iter().copied());
    let goal = seen_as(board.later, line.iter().copied());
    let mut ways: HashMap<BTreeSet<Placed>, Vec<&'static str>> =
        HashMap::from([(start.clone(), Vec::new())]);
    let mut left = VecDeque::from([start]);
    while let Some(at) = left.pop_front() {
        let way = ways[&at].clone();
        if at == goal {
            return way;
        }
        for (corner, button) in CORNERS {
            let turned = seen_as(board.later, at.iter().map(|&one| self::turned(one, corner)));
            if !ways.contains_key(&turned) {
                ways.insert(turned.clone(), [&way[..], &[button]].concat());
                left.push_back(turned);
            }
        }
    }
    Vec::new()
}

/// A Charjabug once the button at `corner` is pressed, carried with its panel or not.
fn turned(placed: Placed, corner: (i64, i64)) -> Placed {
    let (x, y, way) = placed;
    let from = (x - corner.0, y - corner.1);
    match TURN.iter().find(|(each, _)| *each == from) {
        None => placed,
        Some((_, to)) => (corner.0 + to.0, corner.1 + to.1, py::modulo(way - 2, 8)),
    }
}

/// The panels as a list, "west, east and south", and with `facing` which way each faces, once
/// where all face one way: "west, east and south facing west".
fn panels(placed: &[Placed], facing: bool) -> String {
    let named: Vec<(String, String)> = placed
        .iter()
        .map(|&(column, row, way)| {
            (
                own(NAMES[row as usize][column as usize], &[]),
                own(&format!("way-{}", EIGHTHS[way as usize]), &[]),
            )
        })
        .collect();
    let all = || listed(named.iter().map(|(panel, _way)| panel.as_str()));
    if !facing {
        return all();
    }
    if named
        .iter()
        .map(|(_panel, way)| way)
        .collect::<HashSet<_>>()
        .len()
        == 1
    {
        return own("roller-facing", &[("panels", &all()), ("way", &named[0].1)]);
    }
    let each: Vec<String> = named
        .iter()
        .map(|(panel, way)| own("roller-facing", &[("panels", panel), ("way", way)]))
        .collect();
    listed(each.iter().map(String::as_str))
}
