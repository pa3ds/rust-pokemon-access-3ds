//! Screen announcing tests: what is said of screen text and cursors, and in what order.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use indexmap::{IndexMap, IndexSet};

use super::fake_speech::Recorder;
use crate::core::speech::{Category, Speech};
use crate::games::common::announce::{Announcements, FOCUS_HEARD_POLLS, Focus, SPEAKER_POLLS};
use crate::games::common::battle::Battler;
use crate::games::common::clocks::{CLOCK_POLLS, Clocked, Clocks};
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::dialogue::{PageShown, Shown};
use crate::games::common::screen::{ScreenPoll, ScreenText};
use crate::games::common::screen_announce::{
    ARRIVAL_MAX_POLLS, CURSOR_HEARD_POLLS, DETAIL_MAX_POLLS, DETAIL_POLLS, Heard, LABEL_POLLS,
    PLACE_POLLS, REPEAT_POLLS, ScreenAnnouncer,
};
use crate::py::{Log, Result};

const MENU: i64 = 0x08100000;
const PANEL: i64 = 0x08200000;
const OPTIONS: i64 = 0x08300000;
const SUMMARY: i64 = 0x08400000;

/// `[]`: what a poll said when it said nothing.
const NOTHING: [&str; 0] = [];

/// `piece`'s keyword arguments: `parent` (0 for the root), `with_layout` and `panel`.
#[derive(Clone, Copy)]
struct Kw {
    parent: i64,
    with_layout: bool,
    panel: i64,
}

const PLAIN: Kw = Kw {
    parent: 0,
    with_layout: true,
    panel: 0,
};

/// `piece(box, text, x, y, root, parent, with_layout, panel)`.
fn piece_kw(r#box: i64, text: &str, x: f64, y: f64, root: i64, kw: Kw) -> ScreenText {
    ScreenText {
        left: x,
        right: x + (text.chars().count() * 6) as f64,
        row: y,
        glyph: 12.5,
        root,
        parent: if kw.parent != 0 { kw.parent } else { root },
        with_layout: kw.with_layout,
        panel: kw.panel,
        ..ScreenText::new(r#box, text, false)
    }
}

pub(crate) fn piece(r#box: i64, text: &str, x: f64, y: f64, root: i64) -> ScreenText {
    piece_kw(r#box, text, x, y, root, PLAIN)
}

/// The poll's words, all of them screen text's: `heard(poll, labels, reread, rewritten, turns)`.
fn heard_with(
    poll: &ScreenPoll,
    labels: &HashSet<String>,
    reread: &HashSet<i64>,
    rewritten: &HashSet<i64>,
    turns: bool,
) -> Heard {
    Heard {
        labels: labels.clone(),
        reread: reread.clone(),
        rewritten: rewritten.clone(),
        turns,
        ..Heard::new(poll.texts.clone(), poll.on_screen.clone())
    }
}

/// `heard(poll)`.
fn heard(poll: &ScreenPoll) -> Heard {
    heard_with(
        poll,
        &HashSet::new(),
        &HashSet::new(),
        &HashSet::new(),
        false,
    )
}

/// `replace(p, changed=True)`.
fn changed(p: &ScreenText) -> ScreenText {
    ScreenText {
        changed: true,
        ..p.clone()
    }
}

/// `replace(p, text=text, changed=True)`.
fn rewritten(p: &ScreenText, text: &str) -> ScreenText {
    ScreenText {
        text: text.to_string(),
        changed: true,
        ..p.clone()
    }
}

/// `{a, b}` of ints.
fn set(items: &[i64]) -> IndexSet<i64> {
    items.iter().copied().collect()
}

/// `say`'s arguments, each Python's default unless a test gives it.
#[derive(Default)]
pub(crate) struct Args {
    texts: Vec<ScreenText>,
    items: Vec<CursorItem>,
    on_screen: Vec<ScreenText>,
    labels: HashSet<String>,
    roots: Option<IndexSet<i64>>,
    settling: IndexSet<i64>,
    left: Vec<ScreenText>,
    moving: HashSet<i64>,
    rows: HashSet<i64>,
    subject: Option<Box<dyn Fn() -> Result<Option<String>>>>,
    chosen: Option<IndexMap<i64, String>>,
    title: Option<String>,
    written: Option<String>,
    lead: HashSet<i64>,
    reread: HashSet<i64>,
    rewritten: HashSet<i64>,
    chased: bool,
    turns: bool,
}

pub(crate) fn args(texts: &[ScreenText], items: Vec<CursorItem>, on_screen: &[ScreenText]) -> Args {
    Args {
        texts: texts.to_vec(),
        items,
        on_screen: on_screen.to_vec(),
        ..Args::default()
    }
}

fn labelled(words: &[&str]) -> HashSet<String> {
    words.iter().map(|word| word.to_string()).collect()
}

pub(crate) struct Screen {
    backend: Rc<Recorder>,
    announcer: ScreenAnnouncer,
}

impl Screen {
    pub(crate) fn new() -> Self {
        Screen::with(false)
    }

    fn with(pauses: bool) -> Self {
        Screen::with_clocks(pauses, None)
    }

    /// `Screen(pauses, clocks)`.
    fn with_clocks(pauses: bool, clocks: Option<Box<dyn Clocked>>) -> Self {
        let backend = Recorder::new();
        let announcer = ScreenAnnouncer::with_clocks(
            Rc::new(Speech::plain(backend.clone())),
            Rc::new(|_line: &str| {}),
            pauses,
            clocks,
            false,
        );
        Screen { backend, announcer }
    }

    pub(crate) fn say(&mut self, given: Args) -> Vec<String> {
        let before = self.backend.spoken().len();
        let under: Vec<Vec<ScreenText>> =
            given.items.iter().map(|item| item.pieces.clone()).collect();
        let poll = ScreenPoll {
            texts: given.texts.clone(),
            on_screen: given.on_screen.clone(),
            left: given.left.clone(),
            settling: given.settling.clone(),
            message_lines: IndexSet::new(),
        };
        let words = Heard {
            lead: given.lead.clone(),
            ..heard_with(
                &poll,
                &given.labels,
                &given.reread,
                &given.rewritten,
                given.turns,
            )
        };
        self.announcer
            .say(
                &poll,
                &CursorPoll {
                    items: given.items.clone(),
                    under,
                    lists: IndexMap::new(),
                    moving: given.moving.clone(),
                    rows: given.rows.clone(),
                    chased: given.chased,
                },
                &words,
                given.roots.as_ref(),
                given.subject.as_deref(),
                given.chosen.as_ref(),
                given.title.as_deref(),
                given.written.as_deref(),
            )
            .unwrap();
        self.backend.spoken()[before..].to_vec()
    }

    /// A poll with nothing in it.
    fn quiet(&mut self) -> Vec<String> {
        self.say(Args::default())
    }

    /// A poll with only what is on screen.
    fn on(&mut self, on_screen: &[ScreenText]) -> Vec<String> {
        self.say(Args {
            on_screen: on_screen.to_vec(),
            ..Args::default()
        })
    }

    /// A poll with only what is on screen and what is being written.
    fn on_settling(&mut self, on_screen: &[ScreenText], settling: &[i64]) -> Vec<String> {
        self.say(Args {
            on_screen: on_screen.to_vec(),
            settling: set(settling),
            ..Args::default()
        })
    }
}

#[test]
fn test_a_question_written_in_a_menu_while_no_cursor_moves_is_said() {
    // The Pokéblock Case asks "Give the Pokéblock to Pikachu?" in the words that asked which
    // Pokémon, under its list, as the player chooses one, on the row of its tabs (movie33). A
    // row's word that changes is not news so: going back to the case rewrote its counts.
    let mut screen = Screen::new();
    let pikachu = piece_kw(1, "Pikachu", -115.0, -15.0, MENU, Kw { parent: 4, ..PLAIN });
    let asked = piece_kw(
        2,
        "Which Pokémon would you like to give it to?",
        -155.0,
        105.0,
        MENU,
        Kw { parent: 5, ..PLAIN },
    );
    let tab = piece_kw(3, "Make", 62.0, 105.0, MENU, Kw { parent: 6, ..PLAIN });
    let count = piece_kw(4, "5", 66.0, 18.0, MENU, Kw { parent: 7, ..PLAIN });
    let everything = vec![pikachu.clone(), asked.clone(), tab.clone(), count.clone()];
    let rows = HashSet::from([pikachu.r#box]);
    screen.say(Args {
        rows: rows.clone(),
        ..args(
            &everything,
            vec![CursorItem::new(0x0C, vec![pikachu.clone()], true)],
            &everything,
        )
    });
    let give = ScreenText {
        text: "Give the Pokéblock to Pikachu?".to_string(),
        changed: true,
        with_layout: false,
        ..asked.clone()
    };
    let four = ScreenText {
        text: "4".to_string(),
        changed: true,
        with_layout: false,
        ..count.clone()
    };
    assert_eq!(
        screen.say(Args {
            rows,
            ..args(
                &[give.clone(), four.clone()],
                vec![],
                &[pikachu.clone(), give.clone(), tab.clone(), four.clone()]
            )
        }),
        [give.text.as_str()]
    );
}

/// Releasing Seedot, the Box wrote "Seedot was released." where "Release this Pokémon?" had
/// just left, then "Bye-bye, Seedot!", its cursor hidden, and both went unsaid: three words and
/// two were no sentence, and a sentence was news only beside the menu's rows
/// (or_releasing_pokemon).
#[test]
fn test_short_sentences_in_a_menu_with_its_cursor_hidden_are_said() {
    let mut screen = Screen::new();
    let release = piece_kw(1, "RELEASE", 60.0, -40.0, MENU, Kw { parent: 7, ..PLAIN });
    let asked = piece_kw(
        2,
        "Seedot is selected.",
        -150.0,
        -100.0,
        MENU,
        Kw { parent: 8, ..PLAIN },
    );
    screen.say(args(
        &[release.clone(), asked.clone()],
        vec![CursorItem::new(0x0C, vec![release.clone()], true)],
        &[release.clone(), asked.clone()],
    ));
    let question = ScreenText {
        text: "Release this Pokémon?".to_string(),
        changed: true,
        with_layout: false,
        ..asked.clone()
    };
    let mut said = screen.say(args(
        &one(&question),
        vec![],
        &[release.clone(), question.clone()],
    ));
    said.extend(screen.say(Args {
        left: one(&question),
        on_screen: one(&release),
        ..Args::default()
    }));
    let gone = ScreenText {
        text: "Seedot was released.".to_string(),
        changed: false,
        ..question.clone()
    };
    said.extend(screen.say(args(&one(&gone), vec![], &one(&gone))));
    let bye = ScreenText {
        text: "Bye-bye, Seedot!".to_string(),
        changed: true,
        ..gone.clone()
    };
    said.extend(screen.say(args(&one(&bye), vec![], &one(&bye))));
    assert_eq!(
        said,
        [
            "Release this Pokémon?",
            "Seedot was released.",
            "Bye-bye, Seedot!"
        ]
    );
}

#[test]
fn test_a_nameless_item_is_said_by_its_details() {
    // A contest's portraits draw no words, and the screen names the entrant elsewhere as the
    // cursor lands, "Pokémon: Bolt, Trainer: Camden" (movie33).
    let mut screen = Screen::new();
    let portrait = vec![ScreenText {
        root: MENU,
        parent: MENU,
        ..ScreenText::new(1, "", false)
    }];
    let names = vec![
        piece_kw(
            2,
            "Pokémon: Bolt",
            -140.0,
            -70.0,
            PANEL,
            Kw { parent: 9, ..PLAIN },
        ),
        piece_kw(
            3,
            "Trainer: Camden",
            40.0,
            -70.0,
            PANEL,
            Kw { parent: 9, ..PLAIN },
        ),
    ];
    let changes: Vec<ScreenText> = names.iter().map(changed).collect();
    let mut said = screen.say(args(
        &changes,
        vec![CursorItem::new(0x0C, portrait, false)],
        &names,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&names));
    }
    assert_eq!(said, ["Pokémon: Bolt Trainer: Camden"]);
}

fn x_menu() -> Vec<ScreenText> {
    vec![
        piece(1, "POKÉMON", -70.0, 60.0, MENU),
        piece(2, "BAG", 90.0, 60.0, MENU),
        piece(3, "SAVE", 90.0, 0.0, MENU),
    ]
}

/// `[p]`.
fn one(p: &ScreenText) -> Vec<ScreenText> {
    vec![p.clone()]
}

/// `[*a, *b]`.
fn cat(parts: &[&[ScreenText]]) -> Vec<ScreenText> {
    parts.concat()
}

#[test]
fn test_a_menu_opening_says_only_the_item_under_its_cursor() {
    let mut screen = Screen::new();
    let menu = x_menu();
    let item = CursorItem::new(0x0C, vec![menu[1].clone()], true);
    assert_eq!(screen.say(args(&menu, vec![item], &menu)), ["BAG"]);
}

#[test]
fn test_a_menu_coming_back_without_its_cursor_says_nothing() {
    // Backing out of a menu read "POKÉMON BAG wee SAVE OPTIONS".
    let mut screen = Screen::new();
    let menu = x_menu();
    screen.say(args(
        &menu,
        vec![CursorItem::new(0x0C, vec![menu[1].clone()], true)],
        &menu,
    ));
    assert_eq!(screen.say(args(&menu, vec![], &menu)), NOTHING);
}

#[test]
fn test_a_menu_whose_layout_is_gone_is_forgotten() {
    let mut screen = Screen::new();
    let menu = x_menu();
    screen.say(args(
        &menu,
        vec![CursorItem::new(0x0C, vec![menu[1].clone()], true)],
        &menu,
    ));
    screen.say(Args {
        roots: Some(set(&[])),
        ..Args::default()
    });
    assert_eq!(screen.say(args(&menu, vec![], &menu)), ["POKÉMON BAG SAVE"]);
}

#[test]
fn test_words_that_come_later_in_a_menu_already_up_are_said() {
    // "Would you like to make these changes?" went unsaid once menus stayed menus (2026-09-14).
    let mut screen = Screen::new();
    let rows = vec![
        piece(1, "TEXT SPEED", -85.0, 60.0, OPTIONS),
        piece(2, "SLOW", 60.0, 60.0, OPTIONS),
    ];
    screen.say(args(
        &rows,
        vec![CursorItem::new(0x0C, rows.clone(), true)],
        &rows,
    ));
    let question = piece_kw(
        3,
        "Would you like to make these changes?",
        0.0,
        100.0,
        OPTIONS,
        Kw {
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(args(
            &one(&question),
            vec![],
            &cat(&[&rows, &one(&question)])
        )),
        [question.text.as_str()]
    );
}

/// Z-Power turned a battle's moves into Z-Moves: the cursor came on screen saying "Breakneck
/// Blitz Normal", and the screen "Z-Growl Normal Breakneck Blitz Normal" after it
/// (sun_battle_and_z_moves). Words coming to another panel are said, and a sentence to its
/// own.
#[test]
fn test_words_coming_into_a_cursors_panel_as_it_comes_on_screen_are_its_lists() {
    let mut screen = Screen::new();
    let panelled = |r#box, text: &str, x, y, parent, panel| {
        let kw = Kw {
            parent,
            with_layout: false,
            panel,
        };
        piece_kw(r#box, text, x, y, MENU, kw)
    };
    let boxed = |p: &ScreenText, r#box: i64| ScreenText { r#box, ..p.clone() };
    let opened = |p: &ScreenText| vec![CursorItem::new(0x0C, one(p), true)];
    let moves: Vec<ScreenText> = [(1, "Scratch", 81.0), (2, "Growl", 30.0)]
        .into_iter()
        .map(|(r#box, text, y)| {
            let kw = Kw { panel: 7, ..PLAIN };
            piece_kw(r#box, text, -84.0, y, MENU, kw)
        })
        .collect();
    screen.say(args(&moves, opened(&moves[0]), &moves));
    let zs = vec![
        panelled(3, "Breakneck Blitz", -84.0, 81.0, 4, 7),
        panelled(5, "Z-Growl", -84.0, 30.0, 6, 7),
    ];
    assert_eq!(
        screen.say(args(&zs, opened(&zs[0]), &zs)),
        ["Breakneck Blitz"]
    );
    let beside = panelled(8, "Z-Power", 100.0, -90.0, 9, 10);
    let asked = panelled(11, "Use which Z-Move?", 0.0, 100.0, 12, 7);
    let all = vec![boxed(&zs[0], 13), boxed(&zs[1], 14), beside, asked];
    assert_eq!(
        screen.say(args(&all, opened(&all[0]), &all)),
        ["Breakneck Blitz", "Z-Power", "Use which Z-Move?"]
    );
    // The other button's words came 0.21 s after the cursor in Aether's battle
    // (sun_aether_foundation_nihilego_encounter); words come long after are said.
    let later = one(&boxed(&zs[0], 15));
    assert_eq!(
        screen.say(args(&later, opened(&later[0]), &later)),
        ["Breakneck Blitz"]
    );
    let other = one(&boxed(&zs[1], 16));
    let both = cat(&[&later, &other]);
    assert_eq!(screen.say(args(&other, vec![], &both)), NOTHING);
    for _ in 0..REPEAT_POLLS {
        screen.say(args(&[], vec![], &both));
    }
    let gone = one(&ScreenText {
        text: "Hydro Vortex".to_string(),
        ..boxed(&zs[1], 17)
    });
    assert_eq!(
        screen.say(args(&gone, vec![], &cat(&[&both, &gone]))),
        ["Hydro Vortex"]
    );
}

/// The Pokéblock Kit's party list came on screen, and 0.21 s later the chosen block beside it,
/// "1 Green Pokéblock +", with the question (or_pokeblock_kit).
#[test]
fn test_words_coming_beside_a_cursors_list_a_poll_after_it_are_said() {
    let mut screen = Screen::new();
    let words = |r#box, text: &str, x, y, parent| {
        let kw = Kw {
            parent,
            with_layout: false,
            panel: 7,
        };
        piece_kw(r#box, text, x, y, MENU, kw)
    };
    let metagross = one(&words(1, "Metagross", -115.0, 75.0, 2));
    let blaze = words(3, "Blaze", -115.0, 45.0, 4);
    assert_eq!(
        screen.say(args(
            &metagross,
            vec![CursorItem::new(0x0C, metagross.clone(), true)],
            &metagross
        )),
        ["Metagross"]
    );
    let block = vec![
        blaze,
        words(5, "1", 66.0, 18.0, 6),
        words(8, "Green Pokéblock +", 15.0, 2.0, 9),
    ];
    assert_eq!(
        screen.say(args(&block, vec![], &cat(&[&metagross, &block]))),
        ["1 Green Pokéblock +"]
    );
}

#[test]
fn test_a_screen_with_no_cursor_is_said_at_once() {
    let mut screen = Screen::new();
    let card = vec![
        piece(1, "Name:", -150.0, 80.0, PANEL),
        piece(2, "wee", -60.0, 80.0, PANEL),
    ];
    assert_eq!(screen.say(args(&card, vec![], &card)), ["Name: wee"]);
}

#[test]
fn test_a_panel_revealed_over_several_polls_is_said_whole_once_its_words_stop_arriving() {
    // The level up reveals its rows over half a second and writes each value a poll after its
    // label, and was heard as "HP", "+ 2 ATTACK + 0 DEFENSE SP. ATK SP. DEF", "+ 1 + 1 SPEED + 1"
    // (battles2.ctm). Each row is a group of label and value (spike 68).
    let mut screen = Screen::new();
    let (hp, hp_value) = (
        piece(1, "HP", 59.0, 1074.0, PANEL),
        piece(2, "+ 2", 160.0, 1074.0, PANEL),
    );
    let (attack, attack_value) = (
        piece(3, "ATTACK", 59.0, 1054.0, PANEL),
        piece(4, "+ 2", 160.0, 1054.0, PANEL),
    );
    assert_eq!(
        screen.say(Args {
            settling: set(&[PANEL]),
            ..args(&one(&hp), vec![], &[hp.clone(), hp_value.clone()])
        }),
        NOTHING
    );
    let all = vec![
        hp.clone(),
        hp_value.clone(),
        attack.clone(),
        attack_value.clone(),
    ];
    assert_eq!(
        screen.say(Args {
            settling: set(&[PANEL]),
            ..args(&[hp_value.clone(), attack.clone()], vec![], &all)
        }),
        NOTHING
    );
    assert_eq!(
        screen.say(args(&one(&attack_value), vec![], &all)),
        ["HP + 2 ATTACK + 2"]
    );
}

/// The Pokédex's registration after a catch, where or_groudon_master_ball's tape has it: the
/// number, the name and the labels, then two seconds later the values, in three groups of one
/// panel, the labels the game's text names (`oras.ZUKAN_LABELS`).
fn registration() -> (Vec<ScreenText>, Vec<ScreenText>) {
    let (name_row, values, rows) = (0x10, 0x20, 0x30);
    /// `at(box, text, left, right, row, parent, glyph, label, picture)`.
    #[allow(clippy::too_many_arguments)]
    fn at(
        r#box: i64,
        text: &str,
        left: f64,
        right: f64,
        row: f64,
        parent: i64,
        glyph: f64,
        label: bool,
        picture: bool,
    ) -> ScreenText {
        ScreenText {
            root: PANEL,
            parent,
            panel: 1,
            with_layout: true,
            label,
            picture,
            ..ScreenText::placed(r#box, text, false, left, right, row, glyph)
        }
    }
    let first = vec![
        at(1, "TYPE", -29.5, -4.5, 30.0, values, 12.5, true, false),
        at(2, "HEIGHT", -29.5, 8.0, 10.0, values, 12.5, true, false),
        at(3, "WEIGHT", -29.5, 8.0, -10.0, values, 12.5, true, false),
        at(
            4,
            "Times encountered:",
            -72.5,
            40.0,
            -35.0,
            rows,
            12.5,
            true,
            false,
        ),
        at(5, "208", 2.0, 23.0, 100.0, name_row, 14.0, false, false),
        at(
            6, "Groudon", 36.0, 79.8, 100.0, name_row, 12.5, false, false,
        ),
    ];
    let later = [
        at(
            7,
            "Continent Pokémon",
            -30.0,
            76.2,
            70.0,
            rows,
            12.5,
            false,
            false,
        ),
        at(8, "Groudon", -30.0, 13.8, 50.0, rows, 12.5, false, false),
        at(9, "Ground", 35.0, 85.0, 30.0, values, 20.0, false, true),
        at(10, "11'06\"", 74.0, 116.0, 10.0, values, 14.0, false, false),
        at(
            11,
            "2094.4 lbs.",
            39.0,
            116.0,
            -10.0,
            values,
            14.0,
            false,
            false,
        ),
        at(12, "1", 73.0, 80.0, -35.0, rows, 14.0, false, false),
    ]
    .into_iter()
    .map(|piece| ScreenText {
        with_layout: false,
        ..piece
    })
    .collect();
    (first, later)
}

/// The registration after a catch was heard as a chart, "208 Groudon TYPE HEIGHT WEIGHT Times
/// encountered:", and two seconds later "Continent Pokémon Groudon Ground HEIGHT 11'06" WEIGHT
/// 2094.4 lbs. Times encountered: 1", TYPE left off (a player's report).
#[test]
fn test_labels_drawn_before_their_values_are_said_with_them() {
    let mut screen = Screen::new();
    let (first, later) = registration();
    assert_eq!(screen.say(args(&first, vec![], &first)), ["208 Groudon"]);
    for _ in 0..10 {
        assert_eq!(screen.on(&first), NOTHING);
    }
    // The values are on screen a poll before they hold still and are said.
    let both = cat(&[&first, &later]);
    assert_eq!(screen.on(&both), NOTHING);
    assert_eq!(
        screen.say(args(&later, vec![], &both)),
        [
            "Continent Pokémon Groudon TYPE Ground HEIGHT 11'06\" WEIGHT 2094.4 lbs. \
          Times encountered: 1"
        ]
    );
}

#[test]
fn test_labels_whose_values_never_come_are_said_alone_in_the_end() {
    let mut screen = Screen::new();
    let (first, _later) = registration();
    let mut said: Vec<String> = Vec::new();
    for poll in 0..LABEL_POLLS + 1 {
        let texts = if poll != 0 { Vec::new() } else { first.clone() };
        said.extend(screen.say(args(&texts, vec![], &first)));
    }
    assert_eq!(
        said,
        ["208 Groudon", "TYPE HEIGHT WEIGHT Times encountered:"]
    );
}

#[test]
fn test_what_arrived_is_said_as_it_came_before_the_change_that_moves_it_on() {
    // Blaze's gains were on screen for under a second before its totals replaced them, and were
    // lost when what arrived waited for the panel to settle (battles2.ctm replay, 2026-09-17).
    let mut screen = Screen::new();
    let (hp, hp_value) = (
        piece(1, "HP", 59.0, 1074.0, PANEL),
        piece(2, "+ 2", 160.0, 1074.0, PANEL),
    );
    let speed = piece(3, "SPEED", 83.0, 977.0, PANEL);
    assert_eq!(
        screen.say(Args {
            settling: set(&[PANEL]),
            ..args(
                &[hp.clone(), hp_value.clone()],
                vec![],
                &[hp.clone(), hp_value.clone(), speed.clone()]
            )
        }),
        NOTHING
    );
    let total = rewritten(&hp_value, "23");
    assert_eq!(
        screen.say(Args {
            settling: set(&[PANEL]),
            ..args(
                &one(&total),
                vec![],
                &[hp.clone(), total.clone(), speed.clone()]
            )
        }),
        ["HP + 2", "HP 23"]
    );
}

#[test]
fn test_a_letter_deleted_from_a_name_says_the_letters_left() {
    // opening.ctm: deleting the q from "Raiq" said nothing at all.
    let mut screen = Screen::new();
    let name = 0x30;
    let letters: Vec<ScreenText> = "Raiq"
        .chars()
        .enumerate()
        .map(|(index, letter)| {
            piece_kw(
                index as i64,
                &letter.to_string(),
                -90.0 + 18.0 * index as f64,
                100.0,
                PANEL,
                Kw {
                    parent: name,
                    ..PLAIN
                },
            )
        })
        .collect();
    screen.say(args(&letters, vec![], &letters));
    assert_eq!(
        screen.say(Args {
            on_screen: letters[..3].to_vec(),
            left: vec![letters[3].clone()],
            ..Args::default()
        }),
        ["R a i"]
    );
}

#[test]
fn test_a_word_leaving_a_screen_that_is_not_a_name_says_nothing() {
    let mut screen = Screen::new();
    let kw = Kw {
        parent: 0x30,
        ..PLAIN
    };
    let row = vec![
        piece_kw(1, "TEXT SPEED", -85.0, 60.0, OPTIONS, kw),
        piece_kw(2, "SLOW", 60.0, 60.0, OPTIONS, kw),
    ];
    screen.say(args(&row, vec![], &row));
    assert_eq!(
        screen.say(Args {
            on_screen: row[..1].to_vec(),
            left: vec![row[1].clone()],
            ..Args::default()
        }),
        NOTHING
    );
}

#[test]
fn test_a_value_arriving_beside_its_label_already_said_is_said_with_it() {
    let mut screen = Screen::new();
    let label = piece_kw(
        1,
        "SP. DEF",
        59.0,
        997.0,
        PANEL,
        Kw {
            parent: 0x10,
            ..PLAIN
        },
    );
    screen.say(args(&one(&label), vec![], &one(&label)));
    let value = piece_kw(
        2,
        "12",
        168.0,
        997.0,
        PANEL,
        Kw {
            parent: 0x10,
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(args(&one(&value), vec![], &[label.clone(), value.clone()])),
        ["SP. DEF 12"]
    );
}

/// Sun's Mart, the cursor leaving Quit: "In Bag:" had stayed, its count coming back in a group
/// of its own, and "11" was said (us_pokemart). An item's name beside the fitting room's "Back"
/// in X is no value of it (x_dendemille_fitting_room).
#[test]
fn test_a_value_and_its_label_each_alone_in_a_group_are_said_together() {
    for (beside, arrives, said) in [
        ("In Bag:", "11", "In Bag: 11"),
        ("Back", "Logo T-Shirt", "Logo T-Shirt"),
    ] {
        let mut screen = Screen::new();
        let label = piece_kw(
            1,
            beside,
            59.0,
            997.0,
            PANEL,
            Kw {
                parent: 0x10,
                ..PLAIN
            },
        );
        screen.say(args(&one(&label), vec![], &one(&label)));
        let value = piece_kw(
            2,
            arrives,
            168.0,
            997.0,
            PANEL,
            Kw {
                parent: 0x20,
                with_layout: false,
                ..PLAIN
            },
        );
        assert_eq!(
            screen.say(args(&one(&value), vec![], &[label.clone(), value.clone()])),
            [said]
        );
    }
}

#[test]
fn test_a_letter_typed_into_a_name_is_said_alone() {
    // opening.ctm: typing "raiden" said "R a", "R a i", "R a i d", the name so far each time.
    let mut screen = Screen::new();
    let name = 0x30;
    let mut typed = vec![piece_kw(
        1,
        "R",
        -90.0,
        100.0,
        PANEL,
        Kw {
            parent: name,
            ..PLAIN
        },
    )];
    screen.say(args(&typed, vec![], &typed));
    for (index, letter) in "ai".chars().enumerate().map(|(i, c)| (i as i64 + 2, c)) {
        let new = piece_kw(
            index,
            &letter.to_string(),
            -90.0 + 18.0 * (index - 1) as f64,
            100.0,
            PANEL,
            Kw {
                parent: name,
                with_layout: false,
                ..PLAIN
            },
        );
        typed.push(new.clone());
        assert_eq!(
            screen.say(args(&[new], vec![], &typed)),
            [letter.to_string().as_str()]
        );
    }
}

#[test]
fn test_a_letter_typed_from_a_keyboard_is_said_though_its_key_was_just_said() {
    // X's name entry: the keyboard's cursor says each key, and the letter it types was left out
    // as words the cursor had just said, alone, "R", and in the name read with the next move,
    // "R a" for "R a i" (x_movie1_opening, #12).
    let mut screen = Screen::new();
    let name = 0x30;
    let key = |letter: &str| vec![piece(10, letter, 0.0, -60.0, MENU)];
    let moved = |letter: &str| vec![CursorItem::new(0x0C, key(letter), false)];
    assert_eq!(screen.say(args(&[], moved("R"), &key("R"))), ["R"]);
    let mut typed = vec![piece_kw(
        1,
        "R",
        -90.0,
        100.0,
        PANEL,
        Kw {
            parent: name,
            ..PLAIN
        },
    )];
    assert_eq!(
        screen.say(args(&typed, moved("r"), &cat(&[&key("r"), &typed]))),
        ["r", "R"]
    );
    for (index, letter) in ["a", "i"].into_iter().enumerate() {
        let index = index as i64 + 2;
        let mut heard = screen.say(args(&[], moved(letter), &cat(&[&key(letter), &typed])));
        let new = piece_kw(
            index,
            letter,
            -90.0 + 18.0 * (index - 1) as f64,
            100.0,
            PANEL,
            Kw {
                parent: name,
                with_layout: false,
                ..PLAIN
            },
        );
        typed.push(new.clone());
        heard.extend(screen.say(args(&[new], vec![], &cat(&[&key(letter), &typed]))));
        for _ in 0..DETAIL_POLLS {
            heard.extend(screen.on(&cat(&[&key(letter), &typed])));
        }
        let name: Vec<&str> = typed.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(heard, [letter.to_string(), name.join(" ")], "{letter}");
    }
}

#[test]
fn test_words_arriving_in_a_screen_up_a_while_are_not_held() {
    // movie3.ctm's name entry said "w e e" for two quick letters, held while the name box, up for
    // seconds, still had words being written.
    let mut screen = Screen::new();
    let title = piece(1, "Your name?", 0.0, 100.0, PANEL);
    for _ in 0..ARRIVAL_MAX_POLLS {
        screen.say(args(&one(&title), vec![], &one(&title)));
    }
    let letter = piece_kw(
        2,
        "w",
        -90.0,
        60.0,
        PANEL,
        Kw {
            parent: 0x30,
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(Args {
            settling: set(&[PANEL]),
            ..args(&one(&letter), vec![], &[title.clone(), letter.clone()])
        }),
        ["w"]
    );
}

#[test]
fn test_words_arriving_with_a_change_follow_it() {
    let mut screen = Screen::new();
    let (hp, hp_value) = (
        piece_kw(
            1,
            "HP",
            59.0,
            1074.0,
            PANEL,
            Kw {
                parent: 0x10,
                ..PLAIN
            },
        ),
        piece_kw(
            2,
            "+ 2",
            160.0,
            1074.0,
            PANEL,
            Kw {
                parent: 0x10,
                ..PLAIN
            },
        ),
    );
    let speed = piece_kw(
        3,
        "SPEED",
        59.0,
        977.0,
        PANEL,
        Kw {
            parent: 0x20,
            ..PLAIN
        },
    );
    let first = vec![hp.clone(), hp_value.clone(), speed.clone()];
    screen.say(Args {
        settling: set(&[PANEL]),
        ..args(&first, vec![], &first)
    });
    let total = rewritten(&hp_value, "23");
    let speed_value = piece_kw(
        4,
        "12",
        168.0,
        977.0,
        PANEL,
        Kw {
            parent: 0x20,
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(args(
            &[total.clone(), speed_value.clone()],
            vec![],
            &[
                hp.clone(),
                total.clone(),
                speed.clone(),
                speed_value.clone()
            ]
        )),
        ["HP + 2 SPEED", "HP 23", "SPEED 12"]
    );
}

#[test]
fn test_words_still_arriving_are_waited_for_no_longer_than_their_most_polls() {
    let mut screen = Screen::new();
    let clock = piece(1, "Time: 0:30", 0.0, 0.0, PANEL);
    let mut said: Vec<String> = Vec::new();
    for _ in 0..ARRIVAL_MAX_POLLS {
        let texts = if said.is_empty() {
            vec![clock.clone()]
        } else {
            vec![]
        };
        said.extend(screen.say(Args {
            settling: set(&[PANEL]),
            ..args(&texts, vec![], &one(&clock))
        }));
    }
    assert_eq!(said, ["Time: 0:30"]);
}

#[test]
fn test_what_comes_on_screen_is_read_in_place_a_panel_at_a_time() {
    // The battle's move list was read "Scratch PP 3535 /" in build order (spike 46).
    //
    // Two layouts are two things to say. Joining every layout that arrived in one poll into a
    // single run is what put a move list and a level in one breath.
    let mut screen = Screen::new();
    let moves = vec![
        piece(1, "Scratch", 50.0, 100.0, PANEL),
        piece(2, "PP", 40.0, 80.0, PANEL),
        piece(3, "/", 99.0, 80.0, PANEL),
        piece(4, "35", 80.0, 80.0, PANEL),
        piece(5, "35", 108.0, 80.0, PANEL),
    ];
    let level = vec![piece(6, "5", -150.0, 100.0, OPTIONS)];
    let all = cat(&[&moves, &level]);
    assert_eq!(
        screen.say(args(&all, vec![], &all)),
        ["Scratch PP 35/35", "5"]
    );
}

#[test]
fn test_two_panels_of_one_layout_are_two_things_to_say() {
    // The battle draws both Pokemon's HP boxes in one layout, one pane under the root each
    // (spike 53). Read as a layout it said "6 22/ 22 2": Torchic at level 6 with 22/22 HP, and the
    // wild Pokemon's level 2 on the end as though it were part of the same row.
    let mut screen = Screen::new();
    let panelled = |panel| Kw { panel, ..PLAIN };
    let mine = vec![
        piece_kw(1, "6", -76.0, 906.0, PANEL, panelled(0x100)),
        piece_kw(2, "22/ 22", -84.0, 888.0, PANEL, panelled(0x100)),
    ];
    let theirs = vec![piece_kw(3, "2", 174.0, 1108.0, PANEL, panelled(0x200))];
    let all = cat(&[&mine, &theirs]);
    assert_eq!(screen.say(args(&all, vec![], &all)), ["6 22/ 22", "2"]);
}

#[test]
fn test_a_label_and_its_value_stay_together_across_panels() {
    // A panel boundary only breaks an utterance where a row boundary does too. Splitting on the
    // panel alone read the level up's "ATTACK" and "13" as two things, and a move's "PP 25/" and
    // "25" likewise: a screen can draw a label and its number in different panels and still put
    // them side by side on one row.
    let mut screen = Screen::new();
    let row = vec![
        piece_kw(
            1,
            "ATTACK",
            -150.0,
            60.0,
            PANEL,
            Kw {
                panel: 0x100,
                ..PLAIN
            },
        ),
        piece_kw(
            2,
            "13",
            -40.0,
            60.0,
            PANEL,
            Kw {
                panel: 0x200,
                ..PLAIN
            },
        ),
    ];
    assert_eq!(screen.say(args(&row, vec![], &row)), ["ATTACK 13"]);
}

#[test]
fn test_two_columns_built_one_after_the_other_are_not_interleaved() {
    // Reading the summary row by row read "Dex No. 004 HP 19 19 Name Torchic Attack 11" (spike
    // 47).
    let mut screen = Screen::new();
    let right = vec![
        piece(1, "HP", 50.0, 85.0, SUMMARY),
        piece(2, "19", 110.0, 85.0, SUMMARY),
        piece(3, "Attack", 55.0, 50.0, SUMMARY),
        piece(4, "11", 130.0, 50.0, SUMMARY),
    ];
    let left = vec![
        piece(5, "Name", -165.0, 60.0, SUMMARY),
        piece(6, "Torchic", -80.0, 60.0, SUMMARY),
        piece(7, "Dex No.", -155.0, 80.0, SUMMARY),
        piece(8, "004", -45.0, 80.0, SUMMARY),
    ];
    let all = cat(&[&right, &left]);
    let said = screen.say(args(&all, vec![], &all));
    assert_eq!(said, ["HP 19 Attack 11 Name Torchic Dex No. 004"]);
}

#[test]
fn test_a_row_of_pieces_each_a_panel_of_its_own_is_read_across() {
    // The summary hangs every piece from its root, each a panel of its own, and builds HP's "/"
    // before its two numbers: read a panel at a time, as columns, it was "HP / 30 30" (movie7,
    // 2026-09-30). Places are spike 148's.
    let pieces: Vec<ScreenText> = [
        ("HP", 30.0, 42.0, 12.5),
        ("/", 126.0, 134.0, 14.0),
        ("30", 103.0, 117.0, 14.0),
        ("30", 143.0, 157.0, 14.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (text, left, right, glyph))| {
        let r#box = index as i64 + 1;
        ScreenText {
            right,
            glyph,
            ..piece_kw(
                r#box,
                text,
                left,
                85.0,
                SUMMARY,
                Kw {
                    panel: r#box,
                    ..PLAIN
                },
            )
        }
    })
    .collect();
    assert_eq!(
        Screen::new().say(args(&pieces, vec![], &pieces)),
        ["HP 30/30"]
    );
}

#[test]
fn test_part_of_a_screen_coming_back_brings_back_the_rest_of_it() {
    // Returning from the move list read only "OT wee ID No. …" of the summary, whose stats stay on
    // screen beside the move panel (spike 48).
    let mut screen = Screen::new();
    let stats = vec![
        piece(1, "HP", 50.0, 85.0, SUMMARY),
        piece(2, "20", 110.0, 85.0, SUMMARY),
    ];
    let alone = Kw {
        with_layout: false,
        ..PLAIN
    };
    let back = vec![
        ScreenText {
            returned: true,
            ..piece_kw(3, "OT", -150.0, -40.0, SUMMARY, alone)
        },
        ScreenText {
            returned: true,
            ..piece_kw(4, "wee", -60.0, -40.0, SUMMARY, alone)
        },
    ];
    assert_eq!(
        screen.say(args(&back, vec![], &cat(&[&stats, &back]))),
        ["HP 20 OT wee"]
    );
}

/// ADR-0043: a summary page turned to is said as it opened, its words as they stand though
/// none was written again (`reread`); a page changed with the Pokémon is said as a switch, its
/// words as changed (`rewritten`).
#[test]
fn test_a_layout_reread_is_heard_whole_and_one_rewritten_as_changed() {
    let (hp, value) = (
        piece(1, "HP", 50.0, 85.0, SUMMARY),
        piece(2, "20", 110.0, 85.0, SUMMARY),
    );
    let mut screen = Screen::new();
    let shown = [hp.clone(), value.clone()];
    screen.say(args(&[], vec![], &shown));
    assert_eq!(screen.backend.spoken(), NOTHING);
    screen.say(Args {
        reread: HashSet::from([SUMMARY]),
        ..args(&[], vec![], &shown)
    });
    assert_eq!(screen.backend.spoken(), ["HP 20"]);
    // A switch: the first row said at once, the rest gathered, where words new to a screen up
    // are said together.
    let name = piece(3, "Mario", -150.0, -40.0, SUMMARY);
    let switched = [
        piece(2, "21", 110.0, 85.0, SUMMARY),
        piece(3, "Luigi", -150.0, -40.0, SUMMARY),
    ];
    let mut said: Vec<String> = Vec::new();
    for hint in [HashSet::new(), HashSet::from([SUMMARY])] {
        let mut screen = Screen::new();
        let first = [hp.clone(), value.clone(), name.clone()];
        screen.say(args(&first, vec![], &first));
        screen.say(Args {
            rewritten: hint,
            ..args(
                &switched,
                vec![],
                &cat(&[std::slice::from_ref(&hp), &switched]),
            )
        });
        said.push(screen.backend.spoken()[1].clone());
    }
    assert_eq!(said, ["HP 21 Luigi", "HP 21"]);
}

#[test]
fn test_words_coming_back_where_words_are_leaving_come_alone() {
    // Each of Tile Puzzle's difficulty buttons, slid or swapped in for the last, came back to
    // its screen, and read "Select a difficulty level." again over it (or_amie_tile_puzzle_play_
    // again).
    let title = piece(1, "Select a difficulty level.", -80.0, 105.0, PANEL);
    let easy = ScreenText {
        returned: true,
        ..piece_kw(
            2,
            "Easy",
            -12.0,
            -29.0,
            PANEL,
            Kw {
                with_layout: false,
                ..PLAIN
            },
        )
    };
    let normal = piece(3, "Normal", -19.0, -29.0, PANEL);
    assert_eq!(
        Screen::new().say(Args {
            left: vec![normal],
            ..args(&one(&easy), vec![], &[title, easy.clone()])
        }),
        ["Easy"]
    );
}

#[test]
fn test_words_coming_back_where_another_panels_words_leave_bring_the_rest() {
    // The summary's "OT" panel comes back where the move list leaves, and read the stats and
    // name again as it opened them (or_menus).
    let stats = vec![
        piece(1, "HP", 50.0, 85.0, SUMMARY),
        piece(2, "20", 110.0, 85.0, SUMMARY),
    ];
    let back = ScreenText {
        returned: true,
        ..piece_kw(
            3,
            "OT",
            -150.0,
            -40.0,
            SUMMARY,
            Kw {
                with_layout: false,
                panel: 8,
                ..PLAIN
            },
        )
    };
    let moves = piece_kw(
        4,
        "Scratch",
        -150.0,
        -40.0,
        SUMMARY,
        Kw { panel: 9, ..PLAIN },
    );
    assert_eq!(
        Screen::new().say(Args {
            left: vec![moves],
            ..args(
                &one(&back),
                vec![],
                &cat(&[&stats, std::slice::from_ref(&back)])
            )
        }),
        ["HP 20", "OT"]
    );
}

#[test]
fn test_words_new_to_a_screen_already_up_come_alone() {
    let mut screen = Screen::new();
    let stats = vec![
        piece(1, "HP", 50.0, 85.0, SUMMARY),
        piece(2, "20", 110.0, 85.0, SUMMARY),
    ];
    let new = piece_kw(
        3,
        "Hard claws.",
        -150.0,
        -40.0,
        SUMMARY,
        Kw {
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(args(&one(&new), vec![], &cat(&[&stats, &one(&new)]))),
        ["Hard claws."]
    );
}

#[test]
fn test_words_coming_back_to_a_menu_come_alone() {
    let mut screen = Screen::new();
    let rows = vec![
        piece(1, "TEXT SPEED", -85.0, 60.0, OPTIONS),
        piece(2, "SLOW", 60.0, 60.0, OPTIONS),
    ];
    screen.say(args(
        &rows,
        vec![CursorItem::new(0x0C, rows.clone(), true)],
        &rows,
    ));
    let question = ScreenText {
        returned: true,
        ..piece_kw(
            3,
            "Would you like to make these changes?",
            0.0,
            100.0,
            OPTIONS,
            Kw {
                with_layout: false,
                ..PLAIN
            },
        )
    };
    assert_eq!(
        screen.say(args(
            &one(&question),
            vec![],
            &cat(&[&rows, &one(&question)])
        )),
        [question.text.as_str()]
    );
}

#[test]
fn test_words_coming_to_a_menu_in_place_of_words_just_gone_are_its_own() {
    // The Bag's party draws "ABLE!" or "UNABLE!" for a TM or a stone in place of each level,
    // and the levels again as the cursor moves on, and both were read at every pocket (movie31).
    // A question in their place is said.
    let mut screen = Screen::new();
    let stone = vec![piece(1, "Sun Stone", 77.0, 0.0, MENU)];
    let level = piece_kw(3, "L45", -91.0, 68.0, MENU, Kw { parent: 5, ..PLAIN });
    screen.say(args(
        &cat(&[&stone, &one(&level)]),
        vec![CursorItem::new(0x0C, stone.clone(), true)],
        &cat(&[&stone, &one(&level)]),
    ));
    let unable = piece_kw(
        2,
        "UNABLE!",
        -91.0,
        68.0,
        MENU,
        Kw {
            parent: 5,
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(Args {
            left: vec![level.clone()],
            ..args(&one(&unable), vec![], &cat(&[&stone, &one(&unable)]))
        }),
        NOTHING
    );
    let back = ScreenText {
        with_layout: false,
        ..level.clone()
    };
    assert_eq!(
        screen.say(Args {
            left: vec![unable.clone()],
            ..args(&one(&back), vec![], &cat(&[&stone, &one(&back)]))
        }),
        NOTHING
    );
    // A paralysed Pokémon's slot shows no level, and its "UNABLE!" comes as another's leaves.
    let paralysed = piece_kw(
        5,
        "UNABLE!",
        -91.0,
        35.0,
        MENU,
        Kw {
            parent: 6,
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(Args {
            left: vec![back.clone()],
            ..args(
                &[unable.clone(), paralysed.clone()],
                vec![],
                &cat(&[&stone, &[unable.clone(), paralysed.clone()]])
            )
        }),
        NOTHING
    );
    let asked = piece_kw(
        4,
        "Use it on which Pokémon now?",
        -91.0,
        68.0,
        MENU,
        Kw {
            parent: 5,
            with_layout: false,
            ..PLAIN
        },
    );
    assert_eq!(
        screen.say(Args {
            left: vec![unable.clone()],
            ..args(&one(&asked), vec![], &cat(&[&stone, &one(&asked)]))
        }),
        [asked.text.as_str()]
    );
}

/// X's language select draws its question in a panel of its own where its list was,
/// "English" where the list's "English" was, and the language went unsaid as the menu's own
/// words come back: "Play Pokémon X in" (x_movie1_opening).
#[test]
fn test_words_coming_to_a_panel_no_words_left_are_said() {
    let mut screen = Screen::new();
    let rows: Vec<ScreenText> = ["English", "Spanish", "French"]
        .iter()
        .enumerate()
        .map(|(at, language)| {
            let at = at as i64;
            piece_kw(
                10 + at,
                language,
                -145.0,
                (-10 - 30 * at) as f64,
                MENU,
                Kw {
                    parent: 0x20 + at,
                    panel: 0x10,
                    ..PLAIN
                },
            )
        })
        .collect();
    screen.say(args(
        &rows,
        vec![CursorItem::new(0x0C, vec![rows[0].clone()], true)],
        &rows,
    ));
    let alone = |r#box: i64, text: &str, y: f64, parent: i64| {
        piece_kw(
            r#box,
            text,
            -145.0,
            y,
            MENU,
            Kw {
                parent,
                with_layout: false,
                panel: 0x40,
            },
        )
    };
    let question = alone(1, "Play Pokémon X in", 15.0, 0x30);
    let language = alone(2, "English", -10.0, 0x40);
    let begin = vec![alone(3, "Begin game", -55.0, 0x32)];
    let shown = cat(&[&[question.clone(), language.clone()], &begin]);
    assert_eq!(
        screen.say(Args {
            left: rows.clone(),
            ..args(
                &shown,
                vec![CursorItem::new(0x0C, begin.clone(), false)],
                &shown
            )
        }),
        ["Begin game", "Play Pokémon X in English"]
    );
}

#[test]
fn test_a_place_revealed_after_its_entrant_is_said_with_it() {
    // The contest's results reveal each place a while after the entrants' names, and said alone
    // it was "third place", nobody's (movie30).
    let mut screen = Screen::new();
    let names = piece_kw(
        1,
        "Brendan & Metagross",
        -75.0,
        -45.0,
        PANEL,
        Kw { parent: 7, ..PLAIN },
    );
    screen.say(args(&one(&names), vec![], &one(&names)));
    for _ in 0..ARRIVAL_MAX_POLLS {
        screen.on(&one(&names));
    }
    let place = ScreenText {
        root: PANEL,
        parent: 7,
        picture: true,
        ..ScreenText::placed(
            2,
            "third place",
            false,
            names.right + 2.5 * 12.5,
            names.right + 3.5 * 12.5,
            -45.0,
            12.5,
        )
    };
    let said = screen.say(args(
        &one(&place),
        vec![],
        &cat(&[&one(&names), &one(&place)]),
    ));
    assert_eq!(said, ["Brendan & Metagross third place"]);
}

#[test]
fn test_a_changed_value_is_said_with_its_row() {
    let mut screen = Screen::new();
    let parent = |parent| Kw { parent, ..PLAIN };
    let rows = [
        piece_kw(1, "TEXT SPEED", -85.0, 60.0, OPTIONS, parent(7)),
        piece_kw(2, "SLOW", 60.0, 60.0, OPTIONS, parent(7)),
        piece_kw(3, "BATTLE EFFECTS", -85.0, 30.0, OPTIONS, parent(8)),
    ];
    let fast = rewritten(&rows[1], "FAST");
    let on_screen = vec![rows[0].clone(), fast.clone(), rows[2].clone()];
    assert_eq!(
        screen.say(args(&one(&fast), vec![], &on_screen)),
        ["TEXT SPEED FAST"]
    );
}

#[test]
fn test_a_changed_value_takes_its_row_from_its_own_group() {
    // Scratch's power was read "Power 40 Sp. Def 11", a stat from the page behind it.
    let mut screen = Screen::new();
    let power = vec![
        piece_kw(
            1,
            "Power",
            -200.0,
            -10.0,
            SUMMARY,
            Kw { parent: 5, ..PLAIN },
        ),
        changed(&piece_kw(
            2,
            "40",
            -120.0,
            -10.0,
            SUMMARY,
            Kw { parent: 5, ..PLAIN },
        )),
    ];
    let stat = vec![
        piece(3, "Sp. Def", 40.0, -10.0, SUMMARY),
        piece(4, "11", 125.0, -10.0, SUMMARY),
    ];
    assert_eq!(
        screen.say(args(&one(&power[1]), vec![], &cat(&[&power, &stat]))),
        ["Power 40"]
    );
}

#[test]
fn test_a_changed_value_alone_in_its_group_takes_its_whole_row() {
    let mut screen = Screen::new();
    let label = piece_kw(
        1,
        "Play time:",
        -150.0,
        0.0,
        PANEL,
        Kw { parent: 5, ..PLAIN },
    );
    let minutes = changed(&piece_kw(
        2,
        "14",
        -40.0,
        0.0,
        PANEL,
        Kw { parent: 6, ..PLAIN },
    ));
    assert_eq!(
        screen.say(args(
            &one(&minutes),
            vec![],
            &[label.clone(), minutes.clone()]
        )),
        ["Play time: 14"]
    );
}

/// What the clocks were asked a poll: the words heard, the words that came or changed, the poll
/// each layout's words came at, and whether the screen turns its rows.
type Ask = (Vec<String>, Vec<String>, IndexMap<i64, i64>, bool);

/// Clocks leaving the boxes given unsaid, keeping what they are asked: Python's `Asked`
/// subclasses `Clocks`, whose `timed` it keeps, a game timing nothing.
struct Asked {
    left: Rc<RefCell<HashSet<i64>>>,
    asked: Rc<RefCell<Vec<Ask>>>,
}

impl Clocked for Asked {
    fn timed(&self) -> bool {
        false
    }

    fn unsaid(
        &mut self,
        heard: &[ScreenText],
        texts: &[ScreenText],
        opened_at: &IndexMap<i64, i64>,
        turns: bool,
        _own: bool,
    ) -> Result<HashSet<i64>> {
        self.asked.borrow_mut().push((
            heard.iter().map(|p| p.text.clone()).collect(),
            texts.iter().map(|p| p.text.clone()).collect(),
            opened_at.clone(),
            turns,
        ));
        Ok(self.left.borrow().clone())
    }
}

fn words(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

/// ADR-0013: what ticks, turns or scores is the clocks' (`common.clocks`), asked once a poll of
/// the words screen text would say, a cursor's item and the list readers' labels left out, with
/// every word that came or changed, the poll each layout's words came at and whether the screen
/// turns its rows. What they leave unsaid is neither a change nor words come on screen: a clock's
/// tick and a score changing in one poll are no rewrite of two rows.
#[test]
fn test_the_clocks_are_asked_once_a_poll_of_what_screen_text_would_say() {
    let left: Rc<RefCell<HashSet<i64>>> = Rc::new(RefCell::new(HashSet::new()));
    let asked: Rc<RefCell<Vec<Ask>>> = Rc::new(RefCell::new(Vec::new()));
    let mut screen = Screen::with_clocks(
        false,
        Some(Box::new(Asked {
            left: left.clone(),
            asked: asked.clone(),
        })),
    );
    let item = piece(1, "Bag", -100.0, 100.0, MENU);
    let label = piece(2, "Potion", 0.0, 100.0, MENU);
    let row = Kw { parent: 5, ..PLAIN };
    let time = [
        piece_kw(3, "Time Left:", -100.0, 0.0, PANEL, row),
        piece_kw(4, "60", 0.0, 0.0, PANEL, row),
    ];
    let score = piece_kw(
        5,
        "SCORE 7",
        -100.0,
        -40.0,
        PANEL,
        Kw { parent: 6, ..PLAIN },
    );
    let everything = vec![
        item.clone(),
        label.clone(),
        time[0].clone(),
        time[1].clone(),
        score.clone(),
    ];
    *left.borrow_mut() = HashSet::from([5]);
    assert_eq!(
        screen.say(Args {
            texts: everything.clone(),
            items: vec![CursorItem::new(0x0C, vec![item.clone()], true)],
            on_screen: everything,
            labels: labelled(&["Potion"]),
            turns: true,
            ..Args::default()
        }),
        ["Bag", "Time Left: 60"]
    );
    assert_eq!(
        *asked.borrow(),
        vec![(
            words(&["Time Left:", "60", "SCORE 7"]),
            words(&["Bag", "Potion", "Time Left:", "60", "SCORE 7"]),
            IndexMap::new(),
            true
        )]
    );
    *left.borrow_mut() = HashSet::from([4]);
    let ticked = ScreenText {
        text: "59".to_string(),
        changed: true,
        with_layout: false,
        ..time[1].clone()
    };
    let scored = ScreenText {
        text: "SCORE 8".to_string(),
        changed: true,
        with_layout: false,
        ..score.clone()
    };
    let now = vec![item, label, time[0].clone(), ticked.clone(), scored.clone()];
    let mut said = screen.say(Args {
        texts: vec![ticked, scored],
        on_screen: now.clone(),
        labels: labelled(&["Potion"]),
        ..Args::default()
    });
    for _ in 0..DETAIL_MAX_POLLS {
        said.extend(screen.say(Args {
            on_screen: now.clone(),
            labels: labelled(&["Potion"]),
            ..Args::default()
        }));
    }
    assert_eq!(said, ["SCORE 8"]);
    assert_eq!(
        asked.borrow()[1],
        (
            words(&["59", "SCORE 8"]),
            words(&["59", "SCORE 8"]),
            IndexMap::from([(MENU, 1), (PANEL, 1)]),
            false
        )
    );
    assert_eq!(asked.borrow().len() as i64, 2 + DETAIL_MAX_POLLS);
}

#[test]
fn test_words_coming_back_while_a_game_times_the_player_come_alone() {
    // Unlimited pops "+28 Seconds" up again as a puzzle is solved, and it brought the
    // instructions and the clock with it (or_amie_tile_puzzle_unlimited).
    let rules = [
        piece(1, "How to Play", -100.0, 100.0, PANEL),
        piece(2, "Time: 00:47", -100.0, 60.0, PANEL),
    ];
    let gain = ScreenText {
        returned: true,
        ..piece_kw(
            3,
            "+28 Seconds",
            50.0,
            0.0,
            PANEL,
            Kw {
                with_layout: false,
                ..PLAIN
            },
        )
    };
    let on_screen = cat(&[&rules, std::slice::from_ref(&gain)]);
    let timed = Clocks::with(
        Rc::new(|_line: &str| {}),
        None,
        Some(Rc::new(|| true)),
        None,
        None,
        false,
    );
    assert_eq!(
        Screen::with_clocks(false, Some(Box::new(timed))).say(args(
            &one(&gain),
            vec![],
            &on_screen
        )),
        ["+28 Seconds"]
    );
    assert_eq!(
        Screen::new().say(args(&one(&gain), vec![], &on_screen)),
        ["How to Play Time: 00:47 +28 Seconds"]
    );
}

/// A move's detail panel: labels and values under one pane, as the summary builds it.
fn move_panel(power: &str) -> Vec<ScreenText> {
    let under = Kw { parent: 5, ..PLAIN };
    vec![
        piece_kw(10, "Category", -210.0, 13.0, SUMMARY, under),
        piece_kw(11, "Power", -210.0, -10.0, SUMMARY, under),
        piece_kw(12, "Accuracy", -210.0, -33.0, SUMMARY, under),
        piece_kw(13, power, -120.0, -10.0, SUMMARY, under),
        piece_kw(14, "100", -120.0, -33.0, SUMMARY, under),
        piece(15, "Sp. Def", 40.0, -10.0, SUMMARY),
    ]
}

#[test]
fn test_details_that_change_with_the_cursor_are_said_whole_once_settled() {
    // Arrowing between moves read only "Power 40": the three moves share an accuracy of 100, so it
    // never changed, and it was heard sometimes and not others.
    let mut screen = Screen::new();
    let growl = vec![
        piece(1, "Growl", -120.0, 70.0, MENU),
        piece(2, "PP", -130.0, 50.0, MENU),
    ];
    let panel = move_panel("40");
    let power = changed(&panel[3]);
    let everything = cat(&[&growl, &panel]);
    let said = screen.say(args(
        &[power],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &everything,
    ));
    assert_eq!(said, ["Growl PP"]);
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), ["Category Power 40 Accuracy 100"]);
}

/// Ultra Sun hangs a move's description from its panel's pane, under the labels and values
/// and back at their left: the values were read after every label, "Category Power Accuracy 40
/// 100" (us_party).
#[test]
fn test_a_panel_whose_description_hangs_under_its_values_reads_each_label_with_its_value() {
    let mut screen = Screen::new();
    let tackle = vec![piece(1, "Tackle", -120.0, 70.0, MENU)];
    let under = Kw { parent: 5, ..PLAIN };
    let panel = vec![
        piece_kw(10, "Category", -194.0, 2.0, SUMMARY, under),
        piece_kw(11, "Power", -194.0, -18.0, SUMMARY, under),
        piece_kw(12, "Accuracy", -194.0, -38.0, SUMMARY, under),
        piece_kw(13, "40", -104.0, -18.0, SUMMARY, under),
        piece_kw(14, "100", -104.0, -38.0, SUMMARY, under),
        piece_kw(15, "A physical attack.", -194.0, -83.0, SUMMARY, under),
    ];
    let everything = cat(&[&tackle, &panel]);
    screen.say(args(
        &[changed(&panel[3])],
        vec![CursorItem::new(0x0C, tackle.clone(), false)],
        &everything,
    ));
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(
        screen.on(&everything),
        ["Category Power 40 Accuracy 100 A physical attack."]
    );
}

/// Ultra Sun's options say each row's description as their details, and turning Battle
/// Style's value, which leaves the description as it was, said it again at each turn (us_options,
/// 55 s); Omega Ruby's turn says the value alone. Another row, its description unchanged, still
/// hears it.
#[test]
fn test_a_value_turned_where_its_row_stands_brings_no_details_again() {
    let mut screen = Screen::new();
    let effects = vec![
        piece(1, "Battle Effects", -120.0, 70.0, MENU),
        piece(2, "On", 0.0, 70.0, MENU),
    ];
    let style = vec![
        piece(3, "Battle Style", -120.0, 50.0, MENU),
        piece(4, "Switch", 0.0, 50.0, MENU),
    ];
    let words = piece(
        9,
        "You can choose whether to be asked.",
        -150.0,
        -90.0,
        PANEL,
    );
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, effects.clone(), true)],
        &cat(&[&effects, &style]),
    ));
    let shown = cat(&[&effects, &style, std::slice::from_ref(&words)]);
    screen.say(args(
        &[changed(&words)],
        vec![CursorItem::new(0x0C, style.clone(), false)],
        &shown,
    ));
    for _ in 0..DETAIL_POLLS {
        screen.on(&shown);
    }
    let turned = vec![
        style[0].clone(),
        ScreenText {
            text: "Set".to_string(),
            ..changed(&style[1])
        },
    ];
    let shown = cat(&[&effects, &turned, std::slice::from_ref(&words)]);
    let mut said = screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, turned.clone(), false)],
        &shown,
    ));
    for _ in 0..DETAIL_MAX_POLLS {
        said.extend(screen.on(&shown));
    }
    assert_eq!(said, ["Battle Style Set"]);
    let mut said = screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, effects.clone(), false)],
        &shown,
    ));
    for _ in 0..DETAIL_MAX_POLLS {
        said.extend(screen.on(&shown));
    }
    assert_eq!(
        said,
        ["Battle Effects On", "You can choose whether to be asked."]
    );
}

/// With menus set to interrupt, a move's power cut off the move it belonged to, and the Mart's
/// description its count in the bag: the item interrupts, its details queue.
#[test]
fn test_details_are_one_line_that_never_cuts_off_the_item() {
    let mut screen = Screen::new();
    screen.announcer = ScreenAnnouncer::new(
        Rc::new(Speech::new(
            screen.backend.clone(),
            HashSet::from([Category::Key, Category::Menu]),
            None,
        )),
        Rc::new(|_line: &str| {}),
    );
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    let panel = move_panel("40");
    let words = description("The user growls.");
    let everything = cat(&[&growl, &one(&words), &panel]);
    screen.say(args(
        &[changed(&words), changed(&panel[3])],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        screen.on(&everything);
    }
    assert_eq!(
        screen.backend.spoken(),
        ["Growl", "The user growls. Category Power 40 Accuracy 100"]
    );
    assert_eq!(screen.backend.interrupting(), ["Growl"]);
}

/// A battle's ability popup said "Ralts's Trace!", then the game wrote "Ralts's Pickup!"
/// into it 1.4 s later, and under `interrupt` the second cut the first off (or_ralts_trace).
#[test]
fn test_a_change_where_no_cursor_has_been_never_cuts_off_what_came_before() {
    let mut screen = Screen::new();
    screen.announcer = ScreenAnnouncer::new(
        Rc::new(Speech::new(
            screen.backend.clone(),
            HashSet::from([Category::Key, Category::Menu]),
            None,
        )),
        Rc::new(|_line: &str| {}),
    );
    let trace = piece(1, "Ralts's Trace!", -60.0, 40.0, PANEL);
    screen.say(args(&one(&trace), vec![], &one(&trace)));
    let pickup = ScreenText {
        text: "Ralts's Pickup!".to_string(),
        changed: true,
        with_layout: false,
        ..trace.clone()
    };
    screen.say(args(&one(&pickup), vec![], &one(&pickup)));
    assert_eq!(
        screen.backend.spoken(),
        [trace.text.as_str(), pickup.text.as_str()]
    );
    assert_eq!(screen.backend.interrupting(), NOTHING);
}

#[test]
fn test_a_count_alone_under_a_cursor_is_said_after_what_names_it() {
    // The Berry Blender's cursor sits on a berry's picture and its count, and the top screen
    // names the berry: "16", then "Cheri Berry Red" and its description, was all numbers and
    // colours (movie30).
    let mut screen = Screen::new();
    let grouped = Kw {
        parent: 0x200,
        ..PLAIN
    };
    let count = vec![piece(1, "16", -118.0, 45.0, MENU)];
    let name = vec![
        piece_kw(2, "Cheri Berry", -190.0, -35.0, PANEL, grouped),
        piece_kw(3, "Red", -14.0, -35.0, PANEL, grouped),
    ];
    let words = piece_kw(
        4,
        "A Berry to be consumed by Pokémon.",
        -180.0,
        -83.0,
        PANEL,
        grouped,
    );
    let everything = cat(&[&count, &name, &one(&words)]);
    let mut said = screen.say(args(
        &[changed(&name[0])],
        vec![CursorItem::new(0x0C, count.clone(), false)],
        &everything,
    ));
    assert_eq!(said, NOTHING);
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(
        said,
        ["Cheri Berry Red 16, A Berry to be consumed by Pokémon."]
    );
}

/// The Berry Blender writes the berry's name as its cursor moves, read the poll after, and the
/// count waited a poll more; L and R turn the Pokéblock Kit between the Case and the Blender, and
/// the count it was left on came back alone, "15" (or_pokeblock_kit).
#[test]
fn test_a_count_is_said_once_its_panel_names_it_and_with_it_as_it_comes_back() {
    let mut screen = Screen::new();
    let grouped = Kw {
        parent: 0x200,
        ..PLAIN
    };
    let cheri = vec![piece(1, "15", -118.0, 45.0, MENU)];
    let name = piece_kw(2, "Cheri Berry", -190.0, -35.0, PANEL, grouped);
    let words = piece_kw(
        4,
        "A Berry to be consumed by Pokémon.",
        -180.0,
        -83.0,
        PANEL,
        grouped,
    );
    let mut said = screen.say(args(
        &[changed(&name)],
        vec![CursorItem::new(0x0C, cheri.clone(), false)],
        &cat(&[&cheri, &[name.clone(), words.clone()]]),
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&cat(&[&cheri, &[name.clone(), words.clone()]])));
    }
    assert_eq!(said, ["Cheri Berry 15, A Berry to be consumed by Pokémon."]);
    // The next berry's name is read the poll after the move, and said with it.
    let figy = vec![piece(5, "15", -90.0, 45.0, MENU)];
    let figy_name = ScreenText {
        text: "Figy Berry".to_string(),
        changed: true,
        ..name.clone()
    };
    let mut said = screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, figy.clone(), false)],
        &cat(&[&figy, &[name.clone(), words.clone()]]),
    ));
    said.extend(screen.say(args(
        std::slice::from_ref(&figy_name),
        vec![],
        &cat(&[&figy, &[figy_name.clone(), words.clone()]]),
    )));
    assert_eq!(said, ["Figy Berry 15, A Berry to be consumed by Pokémon."]);
    // Turned away and back, its cursor opens on the berry it was left on, its panel unchanged.
    let mut said = screen.on(&[figy_name.clone(), words.clone()]);
    said.extend(screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, figy.clone(), true)],
        &cat(&[&figy, &[figy_name.clone(), words.clone()]]),
    )));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&cat(&[&figy, &[figy_name.clone(), words.clone()]])));
    }
    assert_eq!(said, ["Figy Berry 15, A Berry to be consumed by Pokémon."]);
}

/// Sun's Bag came back from giving the last Awakening on Lumiose Galette, one of each, and
/// the count went unsaid: an item coming on screen brings up no details (sun_bag at 130.42 s).
#[test]
fn test_an_item_opened_with_details_brings_them_up_as_a_move_does() {
    let mut screen = Screen::new();
    let grouped = Kw {
        parent: 0x200,
        ..PLAIN
    };
    let galette = vec![piece(1, "Lumiose Galette", -118.0, 45.0, MENU)];
    let count = piece_kw(2, "\u{d7}1", -190.0, -35.0, PANEL, grouped);
    let words = piece_kw(4, "A popular treat.", -180.0, -83.0, PANEL, grouped);
    let everything = cat(&[&galette, &[count, words.clone()]]);
    let mut said = screen.say(args(
        &[changed(&words)],
        vec![CursorItem {
            details: true,
            ..CursorItem::new(0x0C, galette.clone(), true)
        }],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["Lumiose Galette", "\u{d7}1 A popular treat."]);
}

#[test]
fn test_a_cursor_on_its_way_elsewhere_drops_its_details_unsaid() {
    // The Box's pointer is held two polls on each slot before it is said, and Party 1's details
    // were read once the summary showed Party 2's Pokémon, the pointer already there (spike 129).
    let mut screen = Screen::new();
    let slot = vec![piece(1, "Party 1", -120.0, 70.0, MENU)];
    let panel = move_panel("40");
    let power = changed(&panel[3]);
    let everything = cat(&[&slot, &panel]);
    screen.say(args(
        &[power],
        vec![CursorItem::new(0x0C, slot.clone(), false)],
        &everything,
    ));
    assert_eq!(
        screen.say(Args {
            moving: HashSet::from([0x0C]),
            ..args(&[], vec![], &everything)
        }),
        NOTHING
    );
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), NOTHING);
}

/// Polled every tick as the PC Box's pointer set off, the summary turned to the slot's Pokémon a
/// poll before the slot was said, and was read first: "Windsong", then "Party 4" (heard in play,
/// 2026-11-17).
#[test]
fn test_what_changes_while_a_cursor_is_on_its_way_is_said_after_its_item() {
    let mut screen = Screen::new();
    let slot = vec![piece(1, "Party 4", -120.0, 70.0, MENU)];
    let in_panel = Kw {
        parent: 0x200,
        ..PLAIN
    };
    let name = piece_kw(2, "Windsong", -190.0, -35.0, PANEL, in_panel);
    let level = piece_kw(3, "Lv.30", -100.0, -35.0, PANEL, in_panel);
    let everything = cat(&[&slot, &[name.clone(), level.clone()]]);
    let mut said = screen.say(Args {
        moving: HashSet::from([0x0C]),
        ..args(&[changed(&name), changed(&level)], vec![], &everything)
    });
    assert_eq!(said, NOTHING);
    said.extend(screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, slot.clone(), false)],
        &everything,
    )));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["Party 4", "Windsong Lv.30"]);
}

/// The Battle Box turned its summary to bubbles as its byte moved, the pointer not yet off the
/// slot before, and "bubbles" was said before "BATTLE BOX 2", then again as its details
/// (or_battle_box): the last slot's details are no longer its either.
#[test]
fn test_what_changes_as_a_cursors_source_moves_is_said_after_its_item() {
    let mut screen = Screen::new();
    let before = vec![piece(1, "BATTLE BOX 4, empty", -120.0, 70.0, MENU)];
    let slot = vec![piece(1, "BATTLE BOX 2", -120.0, 70.0, MENU)];
    let in_panel = Kw {
        parent: 0x200,
        ..PLAIN
    };
    let name = piece_kw(2, "bubbles", -190.0, -35.0, PANEL, in_panel);
    let level = piece_kw(3, "Lv.33", -100.0, -35.0, PANEL, in_panel);
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, before.clone(), false)],
        &before,
    ));
    let everything = cat(&[&slot, &[name.clone(), level.clone()]]);
    let mut said = screen.say(Args {
        chased: true,
        ..args(&[name.clone(), level.clone()], vec![], &everything)
    });
    assert_eq!(said, NOTHING);
    said.extend(screen.say(Args {
        chased: true,
        ..args(
            &[],
            vec![CursorItem::new(0x0C, slot.clone(), false)],
            &everything,
        )
    }));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["BATTLE BOX 2", "bubbles Lv.33"]);
}

#[test]
fn test_a_quiet_items_details_are_taken_in_unsaid() {
    // An empty slot of the PC Box, over which the summary keeps showing the Pokémon carried:
    // "where, then empty".
    let mut screen = Screen::new();
    let slot = vec![piece(1, "Party 3, empty", -120.0, 70.0, MENU)];
    let panel = move_panel("40");
    let power = changed(&panel[3]);
    let everything = cat(&[&slot, &panel]);
    let said = screen.say(args(
        &[power],
        vec![CursorItem {
            quiet: true,
            ..CursorItem::new(0x0C, slot.clone(), false)
        }],
        &everything,
    ));
    assert_eq!(said, ["Party 3, empty"]);
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), NOTHING);
}

#[test]
fn test_details_that_change_a_poll_after_the_cursor_still_follow_it() {
    let mut screen = Screen::new();
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &growl,
    ));
    let panel = move_panel("—");
    let power = changed(&panel[3]);
    assert_eq!(screen.say(args(&[power], vec![], &panel)), NOTHING);
    assert_eq!(screen.on(&panel), ["Category Power — Accuracy 100"]);
}

/// A move's description, built before its panel and hanging from a pane of its own.
fn description(text: &str) -> ScreenText {
    piece_kw(9, text, -150.0, 45.0, SUMMARY, Kw { parent: 6, ..PLAIN })
}

#[test]
fn test_details_are_said_in_the_order_the_screen_built_them_however_they_changed() {
    // The description came a poll after the panel, and was read after it where every other move
    // read it first.
    let mut screen = Screen::new();
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    let panel = move_panel("—");
    let words = description("The user growls.");
    let everything = cat(&[&growl, &one(&words), &panel]);
    screen.say(args(
        &[changed(&panel[3])],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &everything,
    ));
    assert_eq!(screen.on_settling(&everything, &[SUMMARY]), NOTHING);
    assert_eq!(screen.on_settling(&everything, &[SUMMARY]), NOTHING);
    assert_eq!(
        screen.say(args(&[changed(&words)], vec![], &everything)),
        ["The user growls. Category Power — Accuracy 100"]
    );
}

#[test]
fn test_a_moves_details_read_every_panel_its_moves_have_changed() {
    // Ember to Scratch changes only the description, and power and accuracy went unsaid.
    let mut screen = Screen::new();
    let first = vec![piece(1, "Ember", -120.0, 70.0, MENU)];
    let panel = move_panel("40");
    let words = description("Small flames.");
    let with_words = cat(&[&first, &one(&words), &panel]);
    screen.say(args(
        &[changed(&words), changed(&panel[3])],
        vec![CursorItem::new(0x0C, first.clone(), false)],
        &with_words,
    ));
    for _ in 0..DETAIL_POLLS {
        screen.on(&with_words);
    }
    let second = vec![piece(1, "Scratch", -120.0, 70.0, MENU)];
    let claws = description("Sharp claws.");
    let with_claws = cat(&[&second, &one(&claws), &panel]);
    screen.say(args(
        &[changed(&claws)],
        vec![CursorItem::new(0x0C, second.clone(), false)],
        &with_claws,
    ));
    screen.on(&with_claws);
    assert_eq!(
        screen.on(&with_claws),
        ["Sharp claws. Category Power 40 Accuracy 100"]
    );
}

/// The Bag's panel: its pocket's name, the item's and its description, each a panel of its own.
fn bag_panel(pocket: &str, name: &str, words: &str) -> Vec<ScreenText> {
    vec![
        ScreenText {
            plain: true,
            ..piece_kw(20, pocket, -20.0, 110.0, PANEL, Kw { panel: 20, ..PLAIN })
        },
        piece_kw(21, name, -28.0, 75.0, PANEL, Kw { panel: 21, ..PLAIN }),
        piece_kw(22, words, -150.0, -15.0, PANEL, Kw { panel: 22, ..PLAIN }),
    ]
}

/// The Bag's cursor moving to `item`, with `changed` rewritten, and what is said until the
/// details settle.
fn bag_move(
    screen: &mut Screen,
    item: &str,
    now: &[ScreenText],
    changed: &[ScreenText],
) -> Vec<String> {
    let cursor = vec![piece(1, item, 8.0, 90.0, MENU)];
    let texts: Vec<ScreenText> = changed
        .iter()
        .map(|p| ScreenText {
            changed: true,
            with_layout: false,
            ..p.clone()
        })
        .collect();
    let on_screen = cat(&[&cursor, now]);
    let mut said = screen.say(args(
        &texts,
        vec![CursorItem::new(0x0C, cursor.clone(), false)],
        &on_screen,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&on_screen));
    }
    said
}

#[test]
fn test_an_items_details_leave_out_the_item_and_a_title_said_already() {
    // The Bag hangs its pocket's name, the item's and its description from one root, and every
    // item's details began with both, "MEDICINE Full Heal" (or_tm-hm). The
    // pocket is said again where the move changes it.
    let mut screen = Screen::new();
    let potion = vec![piece(1, "Potion", 8.0, 90.0, MENU)];
    let shown = bag_panel("MEDICINE", "Potion", "A spray for wounds.");
    assert_eq!(
        screen.say(args(
            &cat(&[&potion, &shown]),
            vec![CursorItem::new(0x0C, potion.clone(), true)],
            &cat(&[&potion, &shown]),
        )),
        ["Potion", "MEDICINE", "A spray for wounds."]
    );
    let heal = bag_panel("MEDICINE", "Full Heal", "Heals all status conditions.");
    assert_eq!(
        bag_move(&mut screen, "Full Heal", &heal, &heal[1..]),
        ["Full Heal", "Heals all status conditions."]
    );
    let coin = bag_panel("ITEMS", "Amulet Coin", "Doubles prize money.");
    assert_eq!(
        bag_move(&mut screen, "Amulet Coin", &coin, &coin),
        ["Amulet Coin", "ITEMS Doubles prize money."]
    );
    let tm = bag_panel("TMs & HMs", "TM04 Calm Mind", "Calms its spirit.");
    assert_eq!(
        bag_move(&mut screen, "Calm Mind", &tm, &tm),
        ["Calm Mind", "TMs & HMs TM04 Calms its spirit."]
    );
}

/// The Secret Base's PC said "Delete favorites, Please select the player…" after every player, and
/// its title again where the list, scrolled, stood a row level with it.
#[test]
fn test_the_screens_own_title_and_line_are_in_no_rows_details_while_they_stay() {
    let mut screen = Screen::new();
    let drawn = |title: &str, line: &str, rows: [&str; 2]| -> Vec<ScreenText> {
        let mut out = vec![
            ScreenText {
                plain: true,
                frame: 20,
                ..piece(20, title, -195.0, 105.0, PANEL)
            },
            ScreenText {
                plain: true,
                frame: 21,
                ..piece(21, line, -190.0, -95.0, PANEL)
            },
        ];
        out.extend(rows.iter().enumerate().map(|(i, row)| {
            piece_kw(
                i as i64,
                row,
                -100.0,
                100.0 - 20.0 * i as f64,
                PANEL,
                Kw {
                    parent: 22,
                    ..PLAIN
                },
            )
        }));
        out
    };
    let chosen_at = |now: &[ScreenText], row: usize, opened: bool| {
        vec![CursorItem::new(0x0C, vec![now[2 + row].clone()], opened)]
    };
    let turned = |screen: &mut Screen, row: usize, now: &[ScreenText], changed: &[i64]| {
        let written: Vec<ScreenText> = now
            .iter()
            .filter(|p| changed.contains(&p.r#box))
            .map(|p| ScreenText {
                changed: true,
                with_layout: false,
                ..p.clone()
            })
            .collect();
        let mut said = screen.say(args(&written, chosen_at(now, row, false), now));
        for _ in 0..DETAIL_POLLS {
            said.extend(screen.on(now));
        }
        said
    };
    let menu = drawn(
        "Secret Base",
        "Turn off the PC.",
        ["Delete favorites", "Power off"],
    );
    assert_eq!(
        screen.say(args(&menu, chosen_at(&menu, 1, true), &menu)),
        ["Power off", "Secret Base Turn off the PC."]
    );
    let remove = drawn(
        "Secret Base",
        "Remove bases.",
        ["Delete favorites", "Power off"],
    );
    assert_eq!(
        turned(&mut screen, 0, &remove, &[21]),
        ["Delete favorites", "Remove bases."]
    );
    assert_eq!(
        turned(&mut screen, 1, &menu, &[21]),
        ["Power off", "Turn off the PC."]
    );
    let chosen = drawn("Delete favorites", "Select the player.", ["Fox", "Crimz"]);
    assert_eq!(
        turned(&mut screen, 0, &chosen, &[20, 21]),
        ["Fox", "Delete favorites, Select the player."]
    );
    assert_eq!(turned(&mut screen, 1, &chosen, &[]), ["Crimz"]);
    let scrolled = drawn(
        "Delete favorites",
        "Select the player.",
        ["Crimz", "Lauren"],
    );
    assert_eq!(turned(&mut screen, 1, &scrolled, &[0, 1]), ["Lauren"]);
}

/// Decorating a Secret Base writes a decoration's name and what it is as the cursor comes to it,
/// and how to decorate as it leaves, each time with the keys' captions.
#[test]
fn test_what_is_for_the_whole_screen_is_said_once_in_its_rewrites() {
    let mut screen = Screen::new();
    let (how, stone) = ("Place Decorations.", "A piece of a pillar.");
    let at = |parent: i64| Kw {
        parent,
        panel: parent,
        ..PLAIN
    };
    let drawn = |about: &str, key: &str, name: Option<&str>| -> Vec<ScreenText> {
        let mut out = Vec::new();
        if let Some(name) = name {
            out.push(ScreenText {
                once: true,
                ..piece_kw(4, name, -160.0, 100.0, PANEL, at(2))
            });
        }
        out.push(ScreenText {
            once: name.is_none(),
            ..piece_kw(5, about, -160.0, 70.0, PANEL, at(2))
        });
        for (r#box, text, y) in [(8, "Move cursor", 21.0), (9, key, 1.0)] {
            out.push(ScreenText {
                plain: true,
                ..piece_kw(r#box, text, -70.0, y, PANEL, at(7))
            });
        }
        out
    };
    let turned = |screen: &mut Screen, now: &[ScreenText]| {
        let texts: Vec<ScreenText> = now
            .iter()
            .filter(|p| p.r#box != 8)
            .map(|p| ScreenText {
                changed: p.r#box != 4,
                with_layout: false,
                ..p.clone()
            })
            .collect();
        let mut said = screen.say(args(&texts, vec![], now));
        for _ in 0..DETAIL_POLLS {
            said.extend(screen.on(now));
        }
        said
    };
    let blank = drawn(how, "Select location", None);
    assert_eq!(
        screen.say(args(&blank, vec![], &blank)),
        [how, "Move cursor Select location"]
    );
    let on_stone = drawn(stone, "Select item", Some("Stone"));
    assert_eq!(
        turned(&mut screen, &on_stone),
        ["Select item".to_string(), format!("Stone {stone}")]
    );
    assert_eq!(turned(&mut screen, &blank), ["Select location"]);
    assert_eq!(turned(&mut screen, &on_stone), ["Select item", stone]);
}

/// Changing pockets said "Potion", then "MEDICINE" with the count and description, and an
/// empty pocket's name came 0.27 to 0.41 s after it changed (spike 297). The Bag's pocket, from
/// its own objects (`gen6.screens.bag`), is said first, the item queued behind it with menus
/// set to interrupt, and the top screen's title, written after, is not said again.
#[test]
fn test_a_title_from_the_screens_objects_comes_before_its_item_and_is_said_once() {
    let mut screen = Screen::new();
    screen.announcer = ScreenAnnouncer::new(
        Rc::new(Speech::new(
            screen.backend.clone(),
            HashSet::from([Category::Key, Category::Menu]),
            None,
        )),
        Rc::new(|_line: &str| {}),
    );
    let potion = vec![piece(1, "Potion", 8.0, 90.0, MENU)];
    assert_eq!(
        screen.say(Args {
            title: Some("MEDICINE".to_string()),
            ..args(
                &[],
                vec![CursorItem::new(0x0C, potion.clone(), false)],
                &potion
            )
        }),
        ["MEDICINE", "Potion"]
    );
    let in_panel = |panel: i64| Kw {
        with_layout: false,
        panel,
        ..PLAIN
    };
    let top = vec![
        ScreenText {
            plain: true,
            changed: true,
            ..piece_kw(20, "MEDICINE", -20.0, 110.0, PANEL, in_panel(20))
        },
        ScreenText {
            changed: true,
            ..piece_kw(
                22,
                "A spray for wounds.",
                -150.0,
                -15.0,
                PANEL,
                in_panel(22),
            )
        },
    ];
    let everything = cat(&[&potion, &top]);
    let mut said = screen.say(args(&top, vec![], &everything));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["A spray for wounds."]);
    assert_eq!(screen.backend.interrupting(), ["MEDICINE"]);
    let tms = ScreenText {
        text: "TMs & HMs".to_string(),
        ..top[0].clone()
    };
    assert_eq!(
        screen.say(Args {
            title: Some("TMs & HMs".to_string()),
            ..Args::default()
        }),
        ["TMs & HMs"]
    );
    assert_eq!(
        screen.say(args(&one(&tms), vec![], &one(&tms))),
        NOTHING,
        "an empty pocket's title, on screen"
    );
}

/// TM29 Psychic's type is "Psychic", the cursor's item, and its details said "TYPE POWER 90"
/// (or_movie54, #13). A value beside its label is never the item's name.
#[test]
fn test_a_labels_value_in_the_items_words_is_said() {
    let mut screen = Screen::new();
    let first = vec![piece(1, "Flamethrower", 8.0, 90.0, MENU)];
    screen.say(args(
        &first,
        vec![CursorItem::new(0x0C, first.clone(), true)],
        &first,
    ));
    let cursor = vec![piece(1, "Psychic", 8.0, 90.0, MENU)];
    let in_panel = |parent: i64, panel: i64| Kw {
        parent,
        panel,
        ..PLAIN
    };
    let now = vec![
        piece_kw(21, "TM29 Psychic", -28.0, 75.0, PANEL, in_panel(0, 21)),
        ScreenText {
            label: true,
            ..piece_kw(30, "TYPE", -144.0, -70.0, PANEL, in_panel(5, 5))
        },
        piece_kw(35, "Psychic", -54.0, -70.0, PANEL, in_panel(5, 5)),
    ];
    let texts: Vec<ScreenText> = now
        .iter()
        .map(|p| ScreenText {
            changed: true,
            with_layout: false,
            ..p.clone()
        })
        .collect();
    let on_screen = cat(&[&cursor, &now]);
    let mut said = screen.say(args(
        &texts,
        vec![CursorItem::new(0x0C, cursor.clone(), false)],
        &on_screen,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&on_screen));
    }
    assert_eq!(said, ["Psychic", "TM29, TYPE Psychic"]);
}

#[test]
fn test_a_value_hung_under_its_label_is_read_with_it_when_it_has_not_changed() {
    // The Bag's TM pocket hangs each number under its label, and moving from Calm Mind to Bulk
    // Up read "TYPE Fighting POWER CATEGORY STATUS ACCURACY PP" (or_tm-hm, 2026-10-18).
    let mut screen = Screen::new();
    let under = |r#box: i64, text: &str, x: f64, y: f64, parent: i64| {
        piece_kw(r#box, text, x, y, PANEL, Kw { parent, ..PLAIN })
    };
    let labels = vec![
        under(30, "TYPE", -144.0, -70.0, 5),
        under(31, "POWER", 18.0, -70.0, 5),
        under(32, "ACCURACY", 18.0, -90.0, 5),
    ];
    let values = vec![
        under(33, "—", 141.0, -70.0, 31),
        under(34, "—", 141.0, -90.0, 32),
    ];
    let kind = |word: &str| ScreenText {
        picture: true,
        ..under(35, word, -54.0, -70.0, 5)
    };
    // The panel comes on screen as the cursor moves into the pocket, and only the type changes.
    let shown: Vec<ScreenText> = cat(&[&labels, &values])
        .into_iter()
        .map(|p| ScreenText {
            with_layout: false,
            ..p
        })
        .collect();
    let mut said = Vec::new();
    for (item, word, came) in [
        ("Calm Mind", "Psychic", shown),
        ("Bulk Up", "Fighting", vec![]),
    ] {
        let cursor = vec![piece(1, item, 8.0, 90.0, MENU)];
        let now = cat(&[&labels, &values, &one(&kind(word))]);
        let on_screen = cat(&[&cursor, &now]);
        let texts = cat(&[
            &came,
            &one(&ScreenText {
                changed: true,
                with_layout: false,
                ..kind(word)
            }),
        ]);
        said = screen.say(args(
            &texts,
            vec![CursorItem::new(0x0C, cursor.clone(), false)],
            &on_screen,
        ));
        for _ in 0..DETAIL_POLLS {
            said.extend(screen.on(&on_screen));
        }
    }
    assert_eq!(said, ["Bulk Up", "TYPE Fighting POWER — ACCURACY —"]);
}

#[test]
fn test_details_of_words_hanging_from_the_root_are_the_frames_their_changes_are_in() {
    // The move-forget screen hangs every word from its root, and each move read the Pokémon's
    // number, name and six stats before its power (omega_ruby_hm-tm.ctm, spike 139). Its frames
    // are the only groups it draws.
    let mut screen = Screen::new();
    let stat = vec![
        piece(20, "ATTACK", 55.0, 50.0, SUMMARY),
        piece(21, "15", 130.0, 50.0, SUMMARY),
    ];
    let moves: Vec<ScreenText> = move_panel("40")[..5]
        .iter()
        .map(|p| ScreenText {
            parent: SUMMARY,
            frame: 0x70,
            ..p.clone()
        })
        .collect();
    let everything = cat(&[&stat, &moves]);
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    let all = cat(&[&growl, &everything]);
    screen.say(args(
        &[changed(&moves[3])],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &all,
    ));
    for _ in 0..DETAIL_POLLS - 1 {
        screen.on(&all);
    }
    assert_eq!(screen.on(&all), ["Category Power 40 Accuracy 100"]);
}

/// The battle's move info, framed beside the buttons its cursor walks, in their layout: a
/// category written under its label, the power beside its own (or_move-learning).
fn battle_move_panel(r#move: &str, category: &str, power: &str, words: &str) -> Vec<ScreenText> {
    [
        piece(40, r#move, -108.0, 70.0, MENU),
        piece(41, "CATEGORY", -150.0, 40.0, MENU),
        piece(42, category, -100.0, 20.0, MENU),
        piece(43, "POWER", 15.0, 40.0, MENU),
        piece(44, power, 131.0, 40.0, MENU),
        piece(45, "ACCURACY", 15.0, 20.0, MENU),
        piece(46, "100", 124.0, 20.0, MENU),
        piece(47, words, -157.0, -30.0, MENU),
    ]
    .into_iter()
    .map(|p| ScreenText {
        frame: 0x70,
        panel: p.r#box,
        ..p
    })
    .collect()
}

#[test]
fn test_a_panel_framed_beside_a_menus_buttons_is_the_screens_and_its_items_details() {
    // The battle's move info and its move to forget each frame a move's panel in the layout of
    // the buttons the cursor walks, and as the menu's own it was never heard. The move info's
    // panel changes only as A chooses the move a button stands for (or_move-learning,
    // 2026-10-18).
    let mut screen = Screen::new();
    let under = |r#box: i64, text: &str| {
        piece_kw(r#box, text, 0.0, -100.0, MENU, Kw { parent: 9, ..PLAIN })
    };
    let first = vec![under(1, "move 1")];
    let shown = battle_move_panel("Waterfall", "PHYSICAL", "80", "Charges at the target.");
    let said = screen.say(args(
        &shown,
        vec![CursorItem::new(0x0C, first.clone(), true)],
        &cat(&[&first, &shown]),
    ));
    assert!(
        said[0] == "move 1"
            && said
                .iter()
                .any(|line| line.contains("Charges at the target.")),
        "{said:?}"
    );
    let second = vec![under(1, "move 2")];
    let mut heard = screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, second.clone(), false)],
        &cat(&[&second, &shown]),
    ));
    for _ in 0..DETAIL_POLLS + 1 {
        heard.extend(screen.on(&cat(&[&second, &shown])));
    }
    let picked = battle_move_panel("Dragon Pulse", "SPECIAL", "85", "A shock wave.");
    let rewritten: Vec<ScreenText> = picked
        .iter()
        .map(|p| ScreenText {
            changed: true,
            with_layout: false,
            ..p.clone()
        })
        .collect();
    heard.extend(screen.say(args(&rewritten, vec![], &cat(&[&second, &picked]))));
    for _ in 0..DETAIL_POLLS {
        heard.extend(screen.on(&cat(&[&second, &picked])));
    }
    assert_eq!(
        heard,
        [
            "move 2",
            "Dragon Pulse",
            "CATEGORY, SPECIAL, POWER 85, ACCURACY 100, A shock wave."
        ]
    );
}

/// The AreaNav's tabs are pictures in its bar's layout, and the bar's View Details, coming
/// back with it, went unheard once the tabs' cursor had been over them (or_area_nav).
#[test]
fn test_a_cursor_over_pictures_alone_leaves_the_rest_of_their_layout_to_the_screen() {
    let mut screen = Screen::new();
    let tab = ScreenText {
        picture: true,
        glyph: 0.0,
        ..piece_kw(
            1,
            "Trainers",
            -60.0,
            -110.0,
            MENU,
            Kw { parent: 9, ..PLAIN },
        )
    };
    screen.say(args(&[], vec![CursorItem::new(0x0C, vec![tab], true)], &[]));
    let details = [piece_kw(
        2,
        "View Details",
        80.0,
        -110.0,
        MENU,
        Kw { parent: 8, ..PLAIN },
    )];
    assert_eq!(
        screen.say(args(&details, vec![], &details)),
        ["View Details"]
    );
}

#[test]
fn test_a_panel_one_layouts_moves_changed_is_not_read_for_another_layouts_items() {
    // The battle's move to forget stays on screen as the cursor goes back to "return" in the
    // move list beside it, and was read again there (or_move-learning, 2026-10-18).
    let mut screen = Screen::new();
    let forget = vec![piece_kw(
        1,
        "FORGET",
        0.0,
        -90.0,
        PANEL,
        Kw { parent: 9, ..PLAIN },
    )];
    let words = description("Doubles damage on a switch.");
    let back = vec![piece_kw(
        2,
        "return",
        120.0,
        -100.0,
        MENU,
        Kw { parent: 8, ..PLAIN },
    )];
    screen.say(args(
        &[changed(&words)],
        vec![CursorItem::new(0x0C, forget.clone(), false)],
        &cat(&[&forget, &one(&words)]),
    ));
    for _ in 0..DETAIL_POLLS {
        screen.on(&cat(&[&forget, &one(&words)]));
    }
    let everything = cat(&[&forget, &back, &one(&words)]);
    let mut said = screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, back.clone(), false)],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["return"]);
}

#[test]
fn test_details_are_read_only_from_the_layouts_this_move_changed() {
    // A summary keeps its other page's panel on screen as that page last showed it, and
    // Zen Headbutt's details on the contest page were read with Iron Defense's (movie32).
    let mut screen = Screen::new();
    let battle = description("The user hardens its body.");
    let contest = piece_kw(
        30,
        "Quite an appealing move.",
        -150.0,
        45.0,
        PANEL,
        Kw { parent: 8, ..PLAIN },
    );
    let headbutt = vec![piece(1, "Zen Headbutt", -120.0, 70.0, MENU)];
    let everything = cat(&[&headbutt, &one(&battle), &one(&contest)]);
    screen.say(args(
        &[changed(&battle)],
        vec![CursorItem::new(0x0C, headbutt.clone(), false)],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        screen.on(&everything);
    }
    let mut said = screen.say(args(
        &[changed(&contest)],
        vec![CursorItem::new(0x0C, headbutt.clone(), false)],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["Zen Headbutt", "Quite an appealing move."]);
}

#[test]
fn test_moving_on_drops_the_last_items_details_unsaid() {
    let mut screen = Screen::new();
    let panel = move_panel("40");
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    screen.say(args(
        &[changed(&panel[3])],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &cat(&[&growl, &panel]),
    ));
    let ember = vec![piece(1, "Ember", -120.0, 70.0, MENU)];
    let everything = cat(&[&ember, &panel]);
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0C, ember.clone(), false)],
            &everything
        )),
        ["Ember"]
    );
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), ["Category Power 40 Accuracy 100"]);
}

/// The fitting room's tabs change the card beside them, and each move between Change and Back,
/// a list of their own, read the card again (x_cyllage_boutique_fitting_room).
#[test]
fn test_an_item_of_another_list_keeps_no_details_from_this_ones_moves() {
    let mut screen = Screen::new();
    let panel = move_panel("40");
    let tab = vec![piece(1, "bag", -120.0, 70.0, MENU)];
    let everything = cat(&[&tab, &panel]);
    screen.say(args(
        &[changed(&panel[3])],
        vec![CursorItem::new(0x0C, tab.clone(), false)],
        &everything,
    ));
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), ["Category Power 40 Accuracy 100"]);
    for word in ["Change", "Back"] {
        let moved = vec![piece(2, word, -120.0, 70.0, MENU)];
        let everything = cat(&[&moved, &panel]);
        assert_eq!(
            screen.say(args(
                &[],
                vec![CursorItem {
                    rows: 0x40,
                    ..CursorItem::new(0x0C, moved.clone(), false)
                }],
                &everything
            )),
            [word]
        );
        let heard: Vec<Vec<String>> = (0..3).map(|_| screen.on(&everything)).collect();
        assert_eq!(heard, vec![Vec::<String>::new(); 3], "{word}");
    }
}

/// The Bag's top screen: the item's name and count in one group, its description below.
fn bag_top(name: &str, count: &str, about: &str, changed: bool) -> Vec<ScreenText> {
    let at = |r#box, text, x, y, parent| ScreenText {
        changed,
        ..piece_kw(r#box, text, x, y, PANEL, Kw { parent, ..PLAIN })
    };
    vec![
        at(30, name, -150.0, 60.0, 20),
        at(31, count, 60.0, 60.0, 20),
        at(32, about, -150.0, 20.0, 21),
    ]
}

/// `{0x0C: name}`: the list's cursor's cursor source.
fn chosen_0c(name: &str) -> Option<IndexMap<i64, String>> {
    Some(IndexMap::from([(0x0C, name.to_string())]))
}

/// The Bag says which item it has chosen (`gen6.screens.bag`): once its top screen names it,
/// nothing is waited for but words still being written.
#[test]
fn test_a_cursor_sources_details_come_the_poll_after_the_screen_names_its_item() {
    let mut screen = Screen::new();
    let rows = [
        piece(1, "Poké Ball", -120.0, 70.0, MENU),
        piece(2, "Potion", -120.0, 50.0, MENU),
    ];
    let potion = vec![rows[1].clone()];
    let top = bag_top("Potion", "12", "A spray-type medicine.", true);
    let everything = cat(&[&rows, &top]);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(
                &top,
                vec![CursorItem::new(0x0C, potion, false)],
                &everything
            )
        }),
        ["Potion"]
    );
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(&[], vec![], &everything)
        }),
        ["12, A spray-type medicine."]
    );
}

/// Changing pockets quickly, the top screen was written for the pocket's first item before
/// the one the cursor came to: its count and description were said as that one's (spike 197).
#[test]
fn test_a_cursor_sources_details_wait_while_the_screen_names_another_item() {
    let mut screen = Screen::new();
    let rows = [
        piece(1, "Poké Ball", -120.0, 70.0, MENU),
        piece(2, "Potion", -120.0, 50.0, MENU),
    ];
    let potion = vec![rows[1].clone()];
    let stale = bag_top(
        "Poké Ball",
        "7",
        "A device for catching wild Pokémon.",
        true,
    );
    let everything = cat(&[&rows, &stale]);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(
                &stale,
                vec![CursorItem::new(0x0C, potion, false)],
                &everything
            )
        }),
        ["Potion"]
    );
    let heard: Vec<Vec<String>> = (0..3)
        .map(|_| {
            screen.say(Args {
                chosen: chosen_0c("Potion"),
                ..args(&[], vec![], &everything)
            })
        })
        .collect();
    assert_eq!(heard, vec![Vec::<String>::new(); 3]);
    let top = bag_top("Potion", "12", "A spray-type medicine.", true);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(&top, vec![], &cat(&[&rows, &top]))
        }),
        ["12, A spray-type medicine."]
    );
}

/// The TM pocket's top screen writes "TM39 Rock Tomb" where the item is "TM39": its details
/// waited their most polls and were lost when the cursor moved sooner
/// (or_tm_steel_wing_wingull).
#[test]
fn test_a_cursor_sources_item_is_named_among_the_words_written() {
    let mut screen = Screen::new();
    let rows = [
        piece(1, "Rock Tomb", -120.0, 70.0, MENU),
        piece(2, "Cut", -120.0, 50.0, MENU),
    ];
    let tomb = vec![rows[0].clone()];
    let under = |r#box, text, y, parent| {
        changed(&piece_kw(
            r#box,
            text,
            -150.0,
            y,
            PANEL,
            Kw { parent, ..PLAIN },
        ))
    };
    let top = [
        under(30, "TM39 Rock Tomb", 60.0, 20),
        under(32, "Boulders are hurled.", 20.0, 21),
    ];
    let everything = cat(&[&rows, &top]);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("TM39"),
            ..args(&top, vec![CursorItem::new(0x0C, tomb, false)], &everything)
        }),
        ["Rock Tomb"]
    );
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("TM39"),
            ..args(&[], vec![], &everything)
        }),
        ["TM39, Boulders are hurled."]
    );
}

/// Moving up from Max Revive onto Revive as Max Revive's details are still being written, the
/// top screen names Max Revive, whose words end with "Revive": its count and description would
/// be said as Revive's.
#[test]
fn test_a_cursor_sources_item_is_not_named_by_a_longer_name_ending_in_it() {
    let mut screen = Screen::new();
    let rows = [
        piece(1, "Revive", -120.0, 70.0, MENU),
        piece(2, "Max Revive", -120.0, 50.0, MENU),
    ];
    let stale = bag_top(
        "Max Revive",
        "2",
        "Revives a fainted Pokémon and restores all its HP.",
        true,
    );
    let everything = cat(&[&rows, &stale]);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Revive"),
            ..args(
                &stale,
                vec![CursorItem::new(0x0C, vec![rows[0].clone()], false)],
                &everything
            )
        }),
        ["Revive"]
    );
    let heard: Vec<Vec<String>> = (0..3)
        .map(|_| {
            screen.say(Args {
                chosen: chosen_0c("Revive"),
                ..args(&[], vec![], &everything)
            })
        })
        .collect();
    assert_eq!(heard, vec![Vec::<String>::new(); 3]);
    let top = bag_top(
        "Revive",
        "6",
        "Revives a fainted Pokémon and restores half its HP.",
        true,
    );
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Revive"),
            ..args(&top, vec![], &cat(&[&rows, &top]))
        }),
        ["6, Revives a fainted Pokémon and restores half its HP."]
    );
}

/// An item taken up with Y moves its cursor onto the same item, and the top screen, which
/// names it already, is not written again: its details waited their most polls
/// (or_bag_manual_sorting).
#[test]
fn test_a_cursor_sources_item_chosen_again_is_named_by_the_screen_as_it_stands() {
    let mut screen = Screen::new();
    let rows = [
        piece(1, "Poké Ball", -120.0, 70.0, MENU),
        piece(2, "Potion", -120.0, 50.0, MENU),
    ];
    let top = bag_top("Potion", "12", "A spray-type medicine.", true);
    let everything = cat(&[&rows, &top]);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(
                &top,
                vec![CursorItem::new(0x0C, vec![rows[1].clone()], false)],
                &everything
            )
        }),
        ["Potion"]
    );
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(&[], vec![], &everything)
        }),
        ["12, A spray-type medicine."]
    );
    let standing = bag_top("Potion", "12", "A spray-type medicine.", false);
    let carried = [piece(3, "Potion", -120.0, 30.0, MENU)];
    let everything = cat(&[&rows[..1], &carried, &standing]);
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(
                &[],
                vec![CursorItem::new(0x0C, carried.to_vec(), false)],
                &everything
            )
        }),
        ["Potion"]
    );
    assert_eq!(
        screen.say(Args {
            chosen: chosen_0c("Potion"),
            ..args(&[], vec![], &everything)
        }),
        ["12, A spray-type medicine."]
    );
}

#[test]
fn test_details_wait_for_words_being_written_no_longer_than_their_most_polls() {
    let mut screen = Screen::new();
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    let panel = move_panel("40");
    let everything = cat(&[&growl, &panel]);
    screen.say(args(
        &[changed(&panel[3])],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &everything,
    ));
    let heard: Vec<Vec<String>> = (0..DETAIL_MAX_POLLS)
        .map(|_| screen.on_settling(&everything, &[SUMMARY]))
        .collect();
    let silent: Vec<Vec<String>> = vec![vec![]; (DETAIL_MAX_POLLS - 1) as usize];
    assert_eq!(heard[..heard.len() - 1], silent[..]);
    assert_eq!(heard[heard.len() - 1], ["Category Power 40 Accuracy 100"]);
}

#[test]
fn test_a_value_that_changes_long_after_the_cursor_is_said_with_its_row() {
    let mut screen = Screen::new();
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &growl,
    ));
    for _ in 0..DETAIL_POLLS {
        screen.on(&growl);
    }
    let panel = move_panel("40");
    let power = changed(&panel[3]);
    assert_eq!(screen.say(args(&[power], vec![], &panel)), ["Power 40"]);
}

#[test]
fn test_what_changes_as_a_cursor_comes_on_screen_is_not_its_details() {
    // Changing pocket brought the bag's cursor back with the pocket name, and "MEDICINE" was read
    // with the item panel beside it (menus.ctm replay, 2026-09-14).
    let mut screen = Screen::new();
    let potion = vec![piece(1, "Potion", 80.0, 90.0, MENU)];
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, potion.clone(), true)],
        &potion,
    ));
    let under = Kw { parent: 5, ..PLAIN };
    let pocket = changed(&piece_kw(2, "MEDICINE", -100.0, 110.0, PANEL, under));
    let count = piece_kw(3, "x1", -40.0, 80.0, PANEL, under);
    assert_eq!(
        screen.say(args(
            &one(&pocket),
            vec![],
            &cat(&[&potion, &[pocket.clone(), count.clone()]])
        )),
        ["MEDICINE"]
    );
}

#[test]
fn test_words_coming_on_screen_as_details_gather_are_part_of_them() {
    // The Mart's count and description came back as its cursor left Quit and were said as two
    // lines, and a contest's move panel, shown afresh for each move, half written (the audit,
    // 2026-10-10).
    let mut screen = Screen::new();
    let growl = vec![piece(1, "Growl", -120.0, 70.0, MENU)];
    let power = changed(&move_panel("40")[3]);
    let old: Vec<ScreenText> = move_panel("40")
        .into_iter()
        .filter(|p| p.r#box == 10 || p.r#box == 11)
        .collect();
    let new = piece_kw(
        16,
        "Hard claws.",
        -210.0,
        40.0,
        SUMMARY,
        Kw {
            parent: 5,
            with_layout: false,
            ..PLAIN
        },
    );
    let everything = cat(&[&growl, &old, &one(&power), &one(&new)]);
    let said = screen.say(args(
        &[power.clone(), new.clone()],
        vec![CursorItem::new(0x0C, growl.clone(), false)],
        &everything,
    ));
    assert_eq!(said, ["Growl"]);
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), ["Hard claws. Category Power 40"]);
}

#[test]
fn test_words_under_a_cursor_that_settle_after_it_spoke_are_not_said_again() {
    // The bag's "Potion" settled a poll after its cursor said it, and was heard twice.
    let mut screen = Screen::new();
    let nothing = piece(1, "Nothing", 80.0, 60.0, MENU);
    screen.say(args(
        &one(&nothing),
        vec![CursorItem::new(0x0C, vec![nothing.clone()], true)],
        &one(&nothing),
    ));
    let potion = piece_kw(
        2,
        "Potion",
        80.0,
        90.0,
        MENU,
        Kw {
            with_layout: false,
            ..PLAIN
        },
    );
    let items = vec![CursorItem::new(0x0C, vec![potion.clone()], false)];
    screen.say(args(&[], items, &one(&potion)));
    let under = vec![vec![potion.clone()]];
    let before = screen.backend.spoken().len();
    let poll = ScreenPoll {
        texts: one(&potion),
        on_screen: one(&potion),
        ..ScreenPoll::default()
    };
    screen
        .announcer
        .say(
            &poll,
            &CursorPoll {
                under,
                ..CursorPoll::default()
            },
            &heard(&poll),
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
    assert_eq!(screen.backend.spoken()[before..], NOTHING);
}

#[test]
fn test_the_cursor_item_comes_before_what_changed_with_it() {
    // Moving through the moves brings up each move's description as well as the move.
    let mut screen = Screen::new();
    let moved = vec![
        piece(1, "Growl", -120.0, 70.0, MENU),
        piece(2, "PP", -130.0, 50.0, MENU),
    ];
    let description = changed(&piece(
        9,
        "The user growls in an endearing way.",
        0.0,
        40.0,
        PANEL,
    ));
    let items = vec![CursorItem::new(0x0C, moved.clone(), false)];
    let everything = cat(&[&moved, &one(&description)]);
    let said = screen.say(args(&one(&description), items, &everything));
    assert_eq!(said, ["Growl PP"]);
    assert_eq!(screen.on(&everything), NOTHING);
    assert_eq!(screen.on(&everything), [description.text.as_str()]);
}

#[test]
fn test_rows_that_change_in_a_menu_are_left_to_its_cursor() {
    // A list scrolling rewrites every row it shows; only the one under the cursor is heard.
    let mut screen = Screen::new();
    let rows = [
        piece(1, "Potion", 80.0, 90.0, MENU),
        piece(2, "Antidote", 80.0, 60.0, MENU),
    ];
    let scrolled = vec![
        rewritten(&rows[0], "Antidote"),
        rewritten(&rows[1], "Burn Heal"),
    ];
    let items = vec![CursorItem::new(0x0C, vec![scrolled[0].clone()], false)];
    assert_eq!(screen.say(args(&scrolled, items, &scrolled)), ["Antidote"]);
}

#[test]
fn test_rows_that_scroll_into_view_in_a_menu_are_left_to_its_cursor() {
    // The language screen said "Spanish" and then "Japanese": its list moves its rows, and the row
    // moving up into view was taken for words new to the menu (opening.ctm, 2026-09-17).
    let mut screen = Screen::new();
    let rows = vec![
        piece(1, "English", -145.0, -10.0, MENU),
        piece(2, "Spanish", -145.0, -40.0, MENU),
    ];
    screen.say(args(
        &rows,
        vec![CursorItem::new(0x0C, vec![rows[0].clone()], true)],
        &rows,
    ));
    let moved = vec![
        ScreenText {
            row: 20.0,
            ..rows[0].clone()
        },
        ScreenText {
            row: -10.0,
            ..rows[1].clone()
        },
    ];
    let japanese = ScreenText {
        scrolled: true,
        ..piece_kw(
            3,
            "Japanese",
            -145.0,
            -100.0,
            MENU,
            Kw {
                with_layout: false,
                ..PLAIN
            },
        )
    };
    let items = vec![CursorItem::new(0x0C, vec![moved[1].clone()], false)];
    assert_eq!(
        screen.say(args(
            &one(&japanese),
            items,
            &cat(&[&moved, &one(&japanese)])
        )),
        ["Spanish"]
    );
}

#[test]
fn test_list_labels_are_left_to_the_list_readers() {
    let mut screen = Screen::new();
    let labels = vec![
        piece(1, "Yes", 100.0, 30.0, MENU),
        piece(2, "No", 100.0, 0.0, MENU),
    ];
    let items = vec![CursorItem::new(0x0C, vec![labels[0].clone()], true)];
    assert_eq!(
        screen.say(Args {
            labels: labelled(&["Yes", "No"]),
            ..args(&labels, items, &labels)
        }),
        NOTHING
    );
}

#[test]
fn test_a_cursor_over_a_lists_labels_is_the_lists_and_says_nothing() {
    // The options confirmation's cursor held the rows behind its Yes, and read "SLOW ON".
    let mut screen = Screen::new();
    let behind = vec![
        piece(1, "SLOW", 60.0, 60.0, OPTIONS),
        piece(2, "ON", 60.0, 30.0, OPTIONS),
    ];
    let yes = piece(3, "Yes", 60.0, 45.0, MENU);
    let items = vec![CursorItem::new(
        0x0C,
        vec![behind[0].clone(), yes.clone(), behind[1].clone()],
        true,
    )];
    assert_eq!(
        screen.say(Args {
            labels: labelled(&["Yes", "No"]),
            ..args(&[], items, &cat(&[&behind, &one(&yes)]))
        }),
        NOTHING
    );
}

#[test]
fn test_a_lists_cursor_does_not_make_what_is_behind_it_a_menu() {
    let mut screen = Screen::new();
    let behind = vec![piece(1, "SLOW", 60.0, 60.0, OPTIONS)];
    let yes = piece(3, "Yes", 60.0, 45.0, MENU);
    screen.say(Args {
        labels: labelled(&["Yes"]),
        ..args(
            &[],
            vec![CursorItem::new(
                0x0C,
                vec![behind[0].clone(), yes.clone()],
                true,
            )],
            &cat(&[&behind, &one(&yes)]),
        )
    });
    let question = piece(
        4,
        "Would you like to make these changes?",
        0.0,
        100.0,
        OPTIONS,
    );
    assert_eq!(
        screen.say(args(&one(&question), vec![], &one(&question))),
        [question.text.as_str()]
    );
}

const AREA_NAV: i64 = 0x15A5CCDC;
const SIGN: i64 = 0x082E57F4;

#[test]
fn test_words_another_layout_has_just_said_are_not_said_again() {
    // Walking onto Route 101 said it twice: AreaNav's words changed, and the location sign came up
    // with the same words a poll later.
    let mut screen = Screen::new();
    let area = changed(&piece(1, "Route 101", 0.0, 100.0, AREA_NAV));
    assert_eq!(
        screen.say(args(&one(&area), vec![], &one(&area))),
        ["Route 101"]
    );
    let sign = piece(2, "Route 101", -120.0, 100.0, SIGN);
    assert_eq!(
        screen.say(args(&one(&sign), vec![], &[area.clone(), sign.clone()])),
        NOTHING
    );
}

#[test]
fn test_words_another_layout_says_in_the_same_poll_are_said_once() {
    let mut screen = Screen::new();
    let area = changed(&piece(1, "Littleroot Town", 0.0, 100.0, AREA_NAV));
    let sign = piece(2, "Littleroot Town", -120.0, 100.0, SIGN);
    let both = vec![area.clone(), sign.clone()];
    assert_eq!(screen.say(args(&both, vec![], &both)), ["Littleroot Town"]);
}

#[test]
fn test_the_same_words_from_another_layout_a_while_later_are_said() {
    let mut screen = Screen::new();
    let area = changed(&piece(1, "Route 101", 0.0, 100.0, AREA_NAV));
    screen.say(args(&one(&area), vec![], &one(&area)));
    for _ in 0..REPEAT_POLLS {
        screen.on(&one(&area));
    }
    let sign = piece(2, "Route 101", -120.0, 100.0, SIGN);
    assert_eq!(
        screen.say(args(&one(&sign), vec![], &[area.clone(), sign.clone()])),
        ["Route 101"]
    );
}

#[test]
fn test_a_place_said_from_the_field_is_not_said_again_by_areanav_or_the_sign() {
    // The zone is in RAM 0.6 to 0.8 s before AreaNav's words change, and the sign comes 0.23 s
    // after those (spike 87): the name is said once, first, and the screen's copies are left.
    let mut screen = Screen::new();
    screen.quiet();
    screen.announcer.place("Route 101", None);
    assert_eq!(screen.backend.spoken(), ["Route 101"]);
    for _ in 0..3 {
        assert_eq!(screen.quiet(), NOTHING);
    }
    let area = changed(&piece(1, "Route 101", 0.0, 100.0, AREA_NAV));
    assert_eq!(screen.say(args(&one(&area), vec![], &one(&area))), NOTHING);
    assert_eq!(screen.on(&one(&area)), NOTHING);
    let sign = piece(2, "Route 101", -120.0, 100.0, SIGN);
    assert_eq!(
        screen.say(args(&one(&sign), vec![], &[area.clone(), sign.clone()])),
        NOTHING
    );
}

/// ADR-0042: walking off Route 118 into Southern Route 119, pa3ds says the part, and the
/// sign's "Route 119", which says less, is left; said after the sign, the part is still heard.
#[test]
fn test_a_part_of_a_place_is_said_and_the_signs_place_left_after_it() {
    let mut screen = Screen::new();
    screen.quiet();
    screen
        .announcer
        .place("Southern Route 119", Some("Route 119"));
    let area = changed(&piece(1, "Route 119", 0.0, 100.0, AREA_NAV));
    assert_eq!(screen.say(args(&one(&area), vec![], &one(&area))), NOTHING);
    let mut later = Screen::new();
    let first = changed(&piece(1, "Route 119", 0.0, 100.0, AREA_NAV));
    assert_eq!(
        later.say(args(&one(&first), vec![], &one(&first))),
        ["Route 119"]
    );
    later
        .announcer
        .place("Northern Route 119", Some("Route 119"));
    assert_eq!(later.backend.spoken(), ["Route 119", "Northern Route 119"]);
}

#[test]
fn test_a_place_the_screen_said_first_is_not_said_again_from_the_field() {
    // Before a sweep has found the zone table, AreaNav can be first.
    let mut screen = Screen::new();
    let area = changed(&piece(1, "Littleroot Town", 0.0, 100.0, AREA_NAV));
    assert_eq!(
        screen.say(args(&one(&area), vec![], &one(&area))),
        ["Littleroot Town"]
    );
    screen.announcer.place("Littleroot Town", None);
    assert_eq!(screen.backend.spoken(), ["Littleroot Town"]);
}

#[test]
fn test_the_same_place_on_screen_long_after_the_field_said_it_is_heard() {
    let mut screen = Screen::new();
    screen.announcer.place("Littleroot Town", None);
    for _ in 0..PLACE_POLLS + 1 {
        screen.quiet();
    }
    let area = changed(&piece(1, "Littleroot Town", 0.0, 100.0, AREA_NAV));
    assert_eq!(
        screen.say(args(&one(&area), vec![], &one(&area))),
        ["Littleroot Town"]
    );
}

#[test]
fn test_other_words_come_on_screen_beside_words_just_said_elsewhere() {
    let mut screen = Screen::new();
    let area = changed(&piece(1, "Route 101", 0.0, 100.0, AREA_NAV));
    screen.say(args(&one(&area), vec![], &one(&area)));
    let sign = piece(2, "Route 101", -120.0, 100.0, SIGN);
    let card = piece(3, "Name: wee", -150.0, 80.0, PANEL);
    assert_eq!(
        screen.say(args(
            &[sign.clone(), card.clone()],
            vec![],
            &[area.clone(), sign.clone(), card.clone()]
        )),
        ["Name: wee"]
    );
}

#[test]
fn test_pauses_go_between_pieces_said_together() {
    let mut screen = Screen::with(true);
    let card = vec![
        piece(1, "Name", -150.0, 80.0, PANEL),
        piece(2, "wee", -60.0, 80.0, PANEL),
        piece(3, "Level:", -150.0, 60.0, PANEL),
        piece(4, "5", -60.0, 60.0, PANEL),
    ];
    assert_eq!(
        screen.say(args(&card, vec![], &card)),
        ["Name: wee, Level: 5"]
    );
}

const MART: i64 = 0x08500000;

/// The Poké Mart as it opens, in one layout: its list, then the money, the count in the bag and
/// the chosen item's description, each hanging from a pane of its own (spike 95).
fn mart() -> (Vec<ScreenText>, Vec<ScreenText>) {
    let at = |r#box: i64, text: &str, x: f64, y: f64, panel: i64| {
        piece_kw(
            r#box,
            text,
            x,
            y,
            MART,
            Kw {
                parent: panel,
                panel,
                ..PLAIN
            },
        )
    };
    let rows = vec![
        at(1, "Poké Ball", -55.0, 90.0, 10),
        at(2, "$ 200", 137.0, 90.0, 10),
        at(3, "Potion", -55.0, 70.0, 10),
        at(4, "$ 300", 137.0, 70.0, 10),
    ];
    let rest = vec![
        at(5, "Money", -135.0, 104.0, 11),
        at(6, "$ 3,440", -131.0, 80.0, 11),
        at(7, "In Bag:", 55.0, 110.0, 12),
        at(8, "10", 140.0, 110.0, 12),
        at(9, "A device for catching wild Pokémon.", 15.0, -87.0, 13),
    ];
    (rows, rest)
}

/// What is said of a poll where the cursor reader knows the list its cursor walks.
fn listed(
    screen: &mut Screen,
    texts: &[ScreenText],
    items: &[CursorItem],
    on_screen: &[ScreenText],
    rows: &[ScreenText],
) -> Vec<String> {
    let before = screen.backend.spoken().len();
    let under: Vec<Vec<ScreenText>> = items.iter().map(|item| item.pieces.clone()).collect();
    let lists: IndexMap<i64, HashSet<i64>> =
        IndexMap::from([(MART, rows.iter().map(|p| p.r#box).collect())]);
    let poll = ScreenPoll {
        texts: texts.to_vec(),
        on_screen: on_screen.to_vec(),
        ..ScreenPoll::default()
    };
    screen
        .announcer
        .say(
            &poll,
            &CursorPoll {
                items: items.to_vec(),
                under,
                lists,
                ..CursorPoll::default()
            },
            &heard(&poll),
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
    screen.backend.spoken()[before..].to_vec()
}

#[test]
fn test_a_cursor_that_knows_its_list_leaves_the_rest_of_its_layout_to_be_heard() {
    // The Mart read its whole list as it opened, and never which item was chosen (shop.ctm, the
    // user, 2026-09-24). Its list is the cursor's; its money and description are the screen's.
    let mut screen = Screen::new();
    let (rows, rest) = mart();
    let item = CursorItem::new(0x0C, rows[..2].to_vec(), true);
    let all = cat(&[&rows, &rest]);
    let said = listed(&mut screen, &all, &[item], &all, &rows);
    assert_eq!(
        said,
        [
            "Poké Ball $ 200",
            "Money $ 3,440",
            "In Bag: 10",
            "A device for catching wild Pokémon."
        ]
    );
}

#[test]
fn test_what_changes_as_a_list_cursor_moves_is_said_as_its_details() {
    let mut screen = Screen::new();
    let (rows, rest) = mart();
    let all = cat(&[&rows, &rest]);
    listed(
        &mut screen,
        &all,
        &[CursorItem::new(0x0C, rows[..2].to_vec(), true)],
        &all,
        &rows,
    );
    let count = rewritten(&rest[3], "9");
    let words = rewritten(&rest[4], "A spray-type medicine for treating wounds.");
    let now = cat(&[&rows, &rest[..3], &[count.clone(), words.clone()]]);
    let moved = vec![CursorItem::new(0x0C, rows[2..].to_vec(), false)];
    assert_eq!(
        listed(&mut screen, &[count, words], &moved, &now, &rows),
        ["Potion $ 300"]
    );
    assert_eq!(listed(&mut screen, &[], &[], &now, &rows), NOTHING);
    assert_eq!(
        listed(&mut screen, &[], &[], &now, &rows),
        ["In Bag: 9, A spray-type medicine for treating wounds."]
    );
}

#[test]
fn test_a_row_of_a_cursors_list_coming_into_view_is_left_to_the_cursor() {
    // The Pokédex shows rows it had hidden as it scrolls away from the end of its list.
    let mut screen = Screen::new();
    let (rows, rest) = mart();
    let all = cat(&[&rows, &rest]);
    listed(
        &mut screen,
        &all,
        &[CursorItem::new(0x0C, rows[..2].to_vec(), true)],
        &all,
        &rows,
    );
    let antidote = piece_kw(
        20,
        "Antidote",
        -55.0,
        50.0,
        MART,
        Kw {
            parent: 10,
            with_layout: false,
            panel: 10,
        },
    );
    let on_screen = cat(&[&rows, &one(&antidote), &rest]);
    let with_antidote = cat(&[&rows, &one(&antidote)]);
    assert_eq!(
        listed(
            &mut screen,
            &one(&antidote),
            &[],
            &on_screen,
            &with_antidote
        ),
        NOTHING
    );
}

#[test]
fn test_words_coming_back_to_a_list_cursors_layout_come_alone() {
    // Up from the Mart's top item is Quit, which hides the count in the bag; coming back down
    // brought it back, and with it the whole screen, list and all, every time (shop.ctm).
    let mut screen = Screen::new();
    let (rows, rest) = mart();
    let all = cat(&[&rows, &rest]);
    listed(
        &mut screen,
        &all,
        &[CursorItem::new(0x0C, rows[..2].to_vec(), true)],
        &all,
        &rows,
    );
    let back: Vec<ScreenText> = rest[2..4]
        .iter()
        .map(|p| ScreenText {
            with_layout: false,
            returned: true,
            ..p.clone()
        })
        .collect();
    assert_eq!(listed(&mut screen, &back, &[], &all, &rows), ["In Bag: 10"]);
}

/// The Pokédex entry's layout: one panel under its root, `1y` (pokedex2.ctm, spike 96).
const ENTRY: i64 = 0x08600000;

/// The entry in the order the game builds it: species and gender, then the table of TYPE, HEIGHT
/// and WEIGHT as a column of labels and a column of values, the times encountered, and the number
/// and name at the top built last.
fn entry(species: &str, height: &str, name: (&str, &str)) -> Vec<ScreenText> {
    let at = |r#box: i64, text: &str, x: f64, y: f64, parent: i64| {
        piece_kw(
            r#box,
            text,
            x,
            y,
            ENTRY,
            Kw {
                parent,
                panel: 10,
                ..PLAIN
            },
        )
    };
    vec![
        at(1, species, 5.0, 70.0, 2),
        at(2, "Female", 5.0, 50.0, 2),
        at(3, "TYPE", -25.0, 30.0, 15),
        at(4, "HEIGHT", -25.0, 10.0, 15),
        at(5, "WEIGHT", -25.0, -10.0, 15),
        at(6, height, 26.0, 10.0, 15),
        at(7, "5.5 lbs.", 26.0, -10.0, 15),
        at(8, "Times encountered:", -90.0, -35.0, 2),
        at(9, "1", 40.0, -35.0, 2),
        at(10, name.0, 5.0, 100.0, 20),
        at(11, name.1, 40.0, 100.0, 20),
    ]
}

/// `entry()`: every argument at its default.
fn torchic_entry() -> Vec<ScreenText> {
    entry("Chick Pokémon", "1'04\"", ("004", "Torchic"))
}

#[test]
fn test_an_entry_of_one_column_is_read_top_to_bottom() {
    // It read "Chick Pokémon Female TYPE HEIGHT WEIGHT 1'04" 5.5 lbs. Times encountered: 1 004
    // Torchic" (pokedex2.ctm).
    let mut screen = Screen::new();
    let shown = torchic_entry();
    assert_eq!(
        screen.say(args(&shown, vec![], &shown)),
        [concat!(
            "004 Torchic Chick Pokémon Female TYPE HEIGHT 1'04\" WEIGHT 5.5 lbs. ",
            "Times encountered: 1"
        )]
    );
}

/// Head It's results draw "TOTAL:" and the total right of the score and bonuses, all in one
/// group, and read down as one column the total came between "SCORE:" and its points
/// (or_amie_head_it_hard): build order, which puts the total first, is kept.
#[test]
fn test_a_word_standing_apart_from_its_panel_is_a_column_of_its_own() {
    let mut screen = Screen::new();
    let at = |r#box: i64, text: &str, x: f64, y: f64| {
        piece_kw(
            r#box,
            text,
            x,
            y,
            ENTRY,
            Kw {
                parent: 7,
                panel: 10,
                ..PLAIN
            },
        )
    };
    let shown = vec![
        at(1, "TOTAL: 112", 110.0, 40.0),
        at(2, "SCORE:", -175.0, 50.0),
        at(3, "Heading Points", -164.0, 30.0),
        at(4, "053", 16.0, 30.0),
        at(5, "BONUS:", -175.0, 4.0),
        at(6, "Big Yarn Bonus", -164.0, -37.0),
        at(7, "050", 16.0, -37.0),
    ];
    assert_eq!(
        screen.say(args(&shown, vec![], &shown)),
        ["TOTAL: 112 SCORE: Heading Points 053 BONUS: Big Yarn Bonus 050"]
    );
}

#[test]
fn test_an_entry_rewritten_says_its_first_row_then_the_rest_as_one_line() {
    // Up and down in the Pokédex said the entry a row a line, "007 Mudkip", "????? Pokémon",
    // each cutting off the one before under `interrupt` (the audit, 2026-10-10).
    let mut screen = Screen::new();
    let shown = torchic_entry();
    screen.say(args(&shown, vec![], &shown));
    let now = entry("????? Pokémon", "???'??\"", ("007", "Mudkip"));
    let altered = altered_from(&shown, &now);
    assert_eq!(screen.say(args(&altered, vec![], &now)), ["007 Mudkip"]);
    assert_eq!(screen.on(&now), NOTHING);
    assert_eq!(
        screen.on(&now),
        ["????? Pokémon Female TYPE HEIGHT ???'??\" WEIGHT 5.5 lbs. Times encountered: 1"]
    );
}

/// `[replace(p, changed=True) for p in now if p.text != shown[p.box - 1].text]`.
fn altered_from(shown: &[ScreenText], now: &[ScreenText]) -> Vec<ScreenText> {
    now.iter()
        .filter(|p| p.text != shown[(p.r#box - 1) as usize].text)
        .map(changed)
        .collect()
}

/// `piece(box, text, x, y, root, parent=parent, with_layout=False)`.
fn later(r#box: i64, text: &str, x: f64, y: f64, root: i64, parent: i64) -> ScreenText {
    piece_kw(
        r#box,
        text,
        x,
        y,
        root,
        Kw {
            parent,
            with_layout: false,
            ..PLAIN
        },
    )
}

/// One cursor move to `item` with `texts` changed, then `DETAIL_POLLS` polls of `everything`:
/// what was said.
fn moved_and_settled(
    screen: &mut Screen,
    texts: &[ScreenText],
    item: &[ScreenText],
    everything: &[ScreenText],
) -> Vec<String> {
    let mut said = screen.say(args(
        texts,
        vec![CursorItem::new(0x0C, item.to_vec(), false)],
        everything,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(everything));
    }
    said
}

#[test]
fn test_details_drawn_side_by_side_in_two_groups_are_read_as_one_table() {
    // The Bag's TM pocket hangs a move's numbers apart from their labels, and they were said
    // after them, "TYPE Normal POWER CATEGORY SPECIAL ACCURACY PP, 15, 100, 40" (movie30).
    let mut screen = Screen::new();
    let tm = vec![piece(1, "Echoed Voice", 80.0, 90.0, MENU)];
    let names = vec![
        later(10, "POWER", 20.0, 40.0, PANEL, 5),
        later(11, "PP", 20.0, 20.0, PANEL, 5),
    ];
    let values = vec![
        later(12, "40", 120.0, 40.0, PANEL, 6),
        later(13, "15", 120.0, 20.0, PANEL, 7),
    ];
    let everything = cat(&[&tm, &names, &values]);
    let said = moved_and_settled(&mut screen, &cat(&[&names, &values]), &tm, &everything);
    assert_eq!(said, ["Echoed Voice", "POWER 40 PP 15"]);
}

#[test]
fn test_a_group_of_its_own_rows_is_not_read_into_a_table_beside_one_of_them() {
    // A summary's move panel, one row of it beside the contest page's labels, was read in among
    // them, "Type Dark Effect Appeal 4 hearts Jamming Cleverness Cuteness" (movie7).
    let mut screen = Screen::new();
    let r#move = vec![piece(1, "Ember", 80.0, 90.0, MENU)];
    let page = vec![
        later(10, "Type", -195.0, 40.0, PANEL, 5),
        later(11, "Cuteness", 142.0, -34.0, PANEL, 5),
    ];
    let panel = vec![
        later(12, "Effect", -195.0, 13.0, PANEL, 6),
        later(13, "Jamming", -195.0, -33.0, PANEL, 6),
    ];
    let everything = cat(&[&r#move, &page, &panel]);
    let said = moved_and_settled(&mut screen, &cat(&[&page, &panel]), &r#move, &everything);
    assert_eq!(said, ["Ember", "Type Cuteness, Effect Jamming"]);
}

#[test]
fn test_details_of_a_screen_of_two_columns_are_read_as_it_was_shown() {
    // The PC Box's summary is one group of two columns, the stats and the moves, and its details
    // were read across both, "SP. ATK: 68, MOVES LEARNED, SP. DEF: 58, Bubble Beam", and
    // "Intimidate: Sweet Scent, ABILITY", where opening it read each column down
    // (or_organize_boxes). Places are the summary's.
    let mut screen = Screen::with(true);
    let slot = vec![piece(1, "BATTLE BOX 1", 80.0, 90.0, MENU)];
    let kw = |parent: i64| Kw {
        parent,
        with_layout: false,
        ..PLAIN
    };
    let mut summary = vec![piece_kw(10, "bubbles", -170.0, 110.0, PANEL, kw(6))];
    for (r#box, (text, x, y)) in [
        ("♀", -70.0, 110.0),
        ("Lv.33", -34.0, 120.0),
        ("SP. ATK", -190.0, -10.0),
        ("68", -74.0, -10.0),
        ("SP. DEF", -190.0, -30.0),
        ("58", -74.0, -30.0),
        ("ABILITY", -190.0, -90.0),
        ("Intimidate", -110.0, -80.0),
        ("MOVES LEARNED", 40.0, -20.0),
        ("Bubble Beam", 50.0, -40.0),
        ("Sweet Scent", 50.0, -80.0),
    ]
    .into_iter()
    .enumerate()
    {
        summary.push(piece_kw(r#box as i64 + 11, text, x, y, PANEL, kw(5)));
    }
    let everything = cat(&[&slot, &summary]);
    let texts: Vec<ScreenText> = summary.iter().map(changed).collect();
    let mut said = screen.say(args(
        &texts,
        vec![CursorItem::new(0x0C, slot.clone(), false)],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(
        said,
        [
            "BATTLE BOX 1",
            "bubbles, ♀, Lv.33, SP. ATK: 68, SP. DEF: 58, ABILITY: Intimidate, MOVES LEARNED, \
             Bubble Beam, Sweet Scent"
        ]
    );
}

#[test]
fn test_two_groups_beside_each_other_on_one_row_are_read_apart() {
    // The PC Box's summary draws a Pokémon's name and its level, a little higher, side by side,
    // and read as one table it put the level first, "Lv.5 Umbra" (movie6).
    let mut screen = Screen::new();
    let slot = vec![piece(1, "Party 2", 80.0, 90.0, MENU)];
    let name = later(10, "Umbra", -150.0, 100.0, PANEL, 5);
    let level = later(11, "Lv.5", -60.0, 104.0, PANEL, 6);
    let everything = cat(&[&slot, &one(&name), &one(&level)]);
    let said = moved_and_settled(&mut screen, &[name, level], &slot, &everything);
    assert_eq!(said, ["Party 2", "Umbra, Lv.5"]);
}

#[test]
fn test_a_rewrite_leaves_out_what_a_cursor_has_just_said() {
    // Changing pocket brought the Bag's cursor back on Exp. Share, and the panel's rewrite said
    // it again (movie30).
    let mut screen = Screen::new();
    let at = |r#box: i64, text: &str, y: f64, parent: i64| {
        piece_kw(
            r#box,
            text,
            0.0,
            y,
            PANEL,
            Kw {
                parent,
                panel: parent,
                ..PLAIN
            },
        )
    };
    let shown = vec![
        at(1, "BERRIES", 110.0, 2),
        at(3, "Pecha Berry", 75.0, 4),
        at(5, "A Berry.", -15.0, 6),
    ];
    screen.say(args(&shown, vec![], &shown));
    let item = vec![piece(9, "Exp. Share", 80.0, 90.0, MENU)];
    let now = vec![
        rewritten(&shown[0], "KEY ITEMS"),
        rewritten(&shown[1], "Exp. Share"),
        rewritten(&shown[2], "A device."),
    ];
    let unchanged: Vec<ScreenText> = now
        .iter()
        .map(|p| ScreenText {
            changed: false,
            ..p.clone()
        })
        .collect();
    let everything = cat(&[&item, &unchanged]);
    let mut said = screen.say(args(
        &now,
        vec![CursorItem::new(0x0C, item.clone(), true)],
        &everything,
    ));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&everything));
    }
    assert_eq!(said, ["Exp. Share", "KEY ITEMS", "A device."]);
}

#[test]
fn test_words_that_came_on_screen_are_details_of_that_move_alone() {
    // The PC Box's "Potion selected." came back as its menu's cursor moved, joined the move's
    // details, and was said again after every move of the menu (movie11).
    let mut screen = Screen::new();
    let r#move = vec![piece(1, "MOVE", 100.0, 50.0, MENU)];
    let bag = vec![piece(2, "BAG", 100.0, 20.0, MENU)];
    let words = later(3, "Potion selected.", -100.0, -100.0, PANEL, 0);
    let everything = cat(&[&r#move, &bag, &one(&words)]);
    let mut said = moved_and_settled(&mut screen, &one(&words), &r#move, &everything);
    said.extend(moved_and_settled(&mut screen, &[], &bag, &everything));
    assert_eq!(said, ["MOVE", "Potion selected.", "BAG"]);
}

#[test]
fn test_a_rewrite_s_first_row_written_again_is_said_with_the_rest() {
    // The Sell screen's count and price change together; a second press before the price was
    // said would have left the new count out.
    let times = "\u{00d7}";
    let mut screen = Screen::new();
    let shown = vec![
        piece_kw(
            1,
            &format!("{times}1"),
            -50.0,
            0.0,
            PANEL,
            Kw { parent: 2, ..PLAIN },
        ),
        piece_kw(3, "$150", 50.0, -20.0, PANEL, Kw { parent: 4, ..PLAIN }),
    ];
    screen.say(args(&shown, vec![], &shown));
    let two = vec![
        rewritten(&shown[0], &format!("{times}2")),
        rewritten(&shown[1], "$300"),
    ];
    let mut said = screen.say(args(&two, vec![], &two));
    let three = vec![
        rewritten(&shown[0], &format!("{times}3")),
        rewritten(&shown[1], "$450"),
    ];
    said.extend(screen.say(args(&three, vec![], &three)));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&three));
    }
    assert_eq!(said, [format!("{times}2"), format!("{times}3 $450")]);
}

#[test]
fn test_a_cursor_moving_drops_the_rest_of_a_rewrite_unsaid() {
    // The Bag's cursor moved on while its panel was rewritten, and the rest, said as it stood,
    // read the next item's name with the last one's count (movie33).
    let mut screen = Screen::new();
    let shown = torchic_entry();
    screen.say(args(&shown, vec![], &shown));
    let now = entry("????? Pokémon", "1'04\"", ("007", "Mudkip"));
    let altered = altered_from(&shown, &now);
    let mut said = screen.say(args(&altered, vec![], &now));
    let row = vec![piece(30, "Ether", 80.0, 90.0, MENU)];
    let everything = cat(&[&now, &row]);
    said.extend(moved_and_settled(&mut screen, &[], &row, &everything));
    assert_eq!(said, ["007 Mudkip", "Ether"]);
}

#[test]
fn test_a_sentence_never_leads_a_rewrite() {
    // The Pokédex's other languages put the entry's description first, and the rewrite led with
    // it rather than the Pokémon's number and name (movie7).
    let mut screen = Screen::new();
    let words = piece(30, "Torchic sticks with its Trainer.", 0.0, 100.0, MENU);
    let shown = cat(&[&one(&words), &torchic_entry()]);
    screen.say(args(&shown, vec![], &shown));
    let now = cat(&[
        &one(&ScreenText {
            text: "At first sight, Poochyena takes a bite.".to_string(),
            ..words.clone()
        }),
        &entry("Bite Pokémon", "1'04\"", ("010", "Poochyena")),
    ]);
    let before: std::collections::HashMap<i64, String> =
        shown.iter().map(|p| (p.r#box, p.text.clone())).collect();
    let altered: Vec<ScreenText> = now
        .iter()
        .filter(|p| p.text != before[&p.r#box])
        .map(changed)
        .collect();
    assert_eq!(screen.say(args(&altered, vec![], &now)), ["010 Poochyena"]);
}

#[test]
fn test_the_rest_of_a_rewrite_never_cuts_off_its_first_row() {
    let mut screen = Screen::new();
    screen.announcer = ScreenAnnouncer::new(
        Rc::new(Speech::new(
            screen.backend.clone(),
            HashSet::from([Category::Key, Category::Menu]),
            None,
        )),
        Rc::new(|_line: &str| {}),
    );
    let shown = torchic_entry();
    screen.say(args(&shown, vec![], &shown));
    let now = entry("????? Pokémon", "1'04\"", ("007", "Mudkip"));
    let altered = altered_from(&shown, &now);
    screen.say(args(&altered, vec![], &now));
    for _ in 0..DETAIL_POLLS {
        screen.on(&now);
    }
    assert_eq!(screen.backend.interrupting(), ["007 Mudkip"]);
}

/// `subject=lambda: name`.
fn subject_of(name: &'static str) -> Option<Box<dyn Fn() -> Result<Option<String>>>> {
    Some(Box::new(move || Ok(Some(name.to_string()))))
}

#[test]
fn test_a_screen_rewritten_is_led_by_what_names_it() {
    // The summary's stats are on the top screen and built first, its Pokémon's name and level on
    // the bottom: the name leads.
    let mut screen = Screen::new();
    let stats = vec![
        piece(1, "HP", -100.0, 85.0, SUMMARY),
        piece(2, "19/19", 0.0, 85.0, SUMMARY),
    ];
    let name = vec![
        piece(3, "Umbra", -150.0, 110.0, MENU),
        piece(4, "Lv.5", -150.0, 90.0, MENU),
    ];
    let unchanged = |p: &ScreenText, text: &str| ScreenText {
        text: text.to_string(),
        ..p.clone()
    };
    let old = vec![
        stats[0].clone(),
        unchanged(&stats[1], "30/30"),
        unchanged(&name[0], "Blaze"),
        unchanged(&name[1], "Lv.10"),
    ];
    screen.say(args(&old, vec![], &old));
    let altered: Vec<ScreenText> = [&stats[1], &name[0], &name[1]]
        .into_iter()
        .map(changed)
        .collect();
    let everything = cat(&[&stats, &name]);
    let mut said = screen.say(Args {
        subject: subject_of("Umbra"),
        ..args(&altered, vec![], &everything)
    });
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.say(Args {
            on_screen: everything.clone(),
            subject: subject_of("Umbra"),
            ..Args::default()
        }));
    }
    assert_eq!(said, ["Umbra", "Lv.5, HP 19/19"]);
}

/// `replace(p, text=text)`.
fn with_text(p: &ScreenText, text: &str) -> ScreenText {
    ScreenText {
        text: text.to_string(),
        ..p.clone()
    }
}

/// Sun's summary draws its first move beside the name, in a group of its own (us_pc).
#[test]
fn test_the_name_leading_a_rewrite_leaves_out_a_move_drawn_level_with_it() {
    let mut screen = Screen::new();
    let stat = piece(1, "Attack 13", -100.0, 85.0, SUMMARY);
    let name = piece(2, "Grim", -150.0, 110.0, MENU);
    let r#move = piece_kw(3, "PP 15/15", 0.0, 110.0, MENU, Kw { parent: 9, ..PLAIN });
    let old = [
        with_text(&stat, "Attack 7"),
        with_text(&name, "Spark"),
        with_text(&r#move, "PP 30/30"),
    ];
    screen.say(args(&old, vec![], &old));
    let now = [stat, name, r#move];
    let rewritten: Vec<ScreenText> = now.iter().map(changed).collect();
    let mut said = screen.say(Args {
        subject: subject_of("Grim"),
        ..args(&rewritten, vec![], &now)
    });
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.say(Args {
            subject: subject_of("Grim"),
            ..args(&[], vec![], &now)
        }));
    }
    assert_eq!(said, ["Grim", "PP 15/15, Attack 13"]);
}

/// Sun's summary, read half written, was led by a number of its stats, "91" (us_pc).
#[test]
fn test_a_name_not_yet_written_is_waited_for_to_lead_a_rewrite() {
    let mut screen = Screen::new();
    let stats = [
        piece(1, "91", -100.0, 85.0, SUMMARY),
        piece(2, "Attack 7", -100.0, 65.0, SUMMARY),
    ];
    let name = piece(3, "Spark", -150.0, 110.0, MENU);
    let old = [
        with_text(&stats[0], "217"),
        with_text(&stats[1], "Attack 12"),
        with_text(&name, "Nyah"),
    ];
    screen.say(args(&old, vec![], &old));
    let rewritten: Vec<ScreenText> = stats.iter().map(changed).collect();
    let said = screen.say(Args {
        subject: subject_of("Spark"),
        ..args(&rewritten, vec![], &cat(&[&stats, &old[2..]]))
    });
    assert_eq!(said, NOTHING);
    let now = cat(&[&stats, std::slice::from_ref(&name)]);
    let mut said = screen.say(Args {
        subject: subject_of("Spark"),
        ..args(&[changed(&name)], vec![], &now)
    });
    assert_eq!(said, ["Spark"]);
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.say(Args {
            subject: subject_of("Spark"),
            ..args(&[], vec![], &now)
        }));
    }
    assert_eq!(said, ["Spark", "91 Attack 7"]);
}

/// Sun's summary wrote "Spark" a poll before the record told it was Spark's (us_pc).
#[test]
fn test_a_name_written_before_its_record_still_leads_a_rewrite() {
    let mut screen = Screen::new();
    let old = [
        piece(1, "Attack 12", -100.0, 65.0, SUMMARY),
        piece(2, "Nyah", -150.0, 110.0, MENU),
    ];
    screen.say(args(&old, vec![], &old));
    let now = [with_text(&old[0], "Attack 7"), with_text(&old[1], "Spark")];
    let rewritten: Vec<ScreenText> = now.iter().map(changed).collect();
    let mut said = screen.say(Args {
        subject: subject_of("Nyah"),
        ..args(&rewritten, vec![], &now)
    });
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.say(Args {
            subject: subject_of("Spark"),
            ..args(&[], vec![], &now)
        }));
    }
    assert_eq!(said, ["Spark", "Attack 7"]);
}

#[test]
fn test_a_screen_rewritten_says_words_two_layouts_draw_alike_once() {
    // The summary keeps its other pages on screen, and both said "Name Poochyena".
    let mut screen = Screen::new();
    let one_page = vec![
        piece(1, "Name", -195.0, 60.0, SUMMARY),
        piece(2, "Torchic", -86.0, 60.0, SUMMARY),
    ];
    let two_page = vec![
        piece(3, "Name", -195.0, 60.0, PANEL),
        piece(4, "Torchic", -86.0, 60.0, PANEL),
    ];
    let both = cat(&[&one_page, &two_page]);
    screen.say(args(&both, vec![], &both));
    let now = vec![
        one_page[0].clone(),
        ScreenText {
            text: "Poochyena".to_string(),
            ..one_page[1].clone()
        },
        two_page[0].clone(),
        ScreenText {
            text: "Poochyena".to_string(),
            ..two_page[1].clone()
        },
    ];
    let mut said = screen.say(args(&[changed(&now[1]), changed(&now[3])], vec![], &now));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&now));
    }
    assert_eq!(said, ["Name Poochyena"]);
}

#[test]
fn test_one_row_changing_alone_is_said_at_once() {
    let mut screen = Screen::new();
    let time = vec![
        piece(1, "Play time:", -100.0, 0.0, OPTIONS),
        piece(2, "0:13", 50.0, 0.0, OPTIONS),
    ];
    screen.say(args(&time, vec![], &time));
    // A minute on, long past a clock's second.
    for _ in 0..2 * CLOCK_POLLS.end {
        screen.on(&time);
    }
    let now = vec![time[0].clone(), rewritten(&time[1], "0:14")];
    assert_eq!(
        screen.say(args(&one(&now[1]), vec![], &now)),
        ["Play time: 0:14"]
    );
}

#[test]
fn test_a_rewrite_takes_in_words_coming_on_screen_a_poll_later() {
    // The Pokédex wrote its entry and then its description, said apart a poll later.
    let mut screen = Screen::new();
    let shown = torchic_entry();
    screen.say(args(&shown, vec![], &shown));
    let now = entry("Mud Fish Pokémon", "1'04\"", ("258", "Mudkip"));
    let altered = altered_from(&shown, &now);
    let words = later(30, "Mudkip's fin.", 0.0, -80.0, PANEL, 0);
    let mut said = screen.say(Args {
        settling: set(&[PANEL]),
        ..args(&altered, vec![], &now)
    });
    let everything = cat(&[&now, &one(&words)]);
    said.extend(screen.say(args(&one(&words), vec![], &everything)));
    said.extend(screen.on(&everything));
    said.extend(screen.on(&everything));
    assert_eq!(
        said,
        [
            "258 Mudkip",
            "Mud Fish Pokémon Female Times encountered: 1, Mudkip's fin."
        ]
    );
}

#[test]
fn test_a_rewrite_reads_every_panel_its_rewrites_have_changed() {
    // Two Pokémon of one height and weight leave the entry's table as it was, and it went
    // unsaid, as a move's power did between two moves of one power (2026-09-14).
    let mut screen = Screen::new();
    let mut shown = torchic_entry();
    screen.say(args(&shown, vec![], &shown));
    let mut said: Vec<String> = Vec::new();
    for now in [
        entry("Mud Fish Pokémon", "1'08\"", ("258", "Mudkip")),
        entry("Chick Pokémon", "1'08\"", ("255", "Torchic")),
    ] {
        let altered = altered_from(&shown, &now);
        said = screen.say(args(&altered, vec![], &now));
        for _ in 0..DETAIL_POLLS {
            said.extend(screen.on(&now));
        }
        shown = now;
    }
    assert_eq!(
        said,
        [
            "255 Torchic",
            "Chick Pokémon Female TYPE HEIGHT 1'08\" WEIGHT 5.5 lbs. Times encountered: 1"
        ]
    );
}

/// The summary turned to another Pokémon of the same Trainer said "OT" without its name, which
/// stayed as it was (us_party); a bar's button written again alone took no tab beside it
/// (or_areanav_bases), and the money no button after it (us_pokemart).
#[test]
fn test_a_page_rewritten_says_the_words_beside_its_own_that_stayed() {
    let at = |r#box: i64, text: &str, x: f64, y: f64, parent: i64, panel: i64| {
        piece_kw(
            r#box,
            text,
            x,
            y,
            SUMMARY,
            Kw {
                parent,
                panel,
                ..PLAIN
            },
        )
    };
    let page = |name: &str| {
        vec![
            at(1, "Name", 20.0, 100.0, 1, 9),
            at(2, name, 120.0, 100.0, 2, 9),
            at(3, "OT", 20.0, 80.0, 3, 9),
            at(4, "Brendan", 120.0, 80.0, 4, 9),
            at(7, "$3,000", 20.0, 60.0, 7, 9),
            at(8, "SORT", 120.0, 60.0, 8, 9),
            at(5, "View Details", 20.0, 20.0, 5, 8),
            at(6, "Secret Bases", 120.0, 20.0, 6, 8),
        ]
    };
    let mut screen = Screen::new();
    let shown = page("Zorua");
    screen.say(args(&shown, vec![], &shown));
    let now = page("Grim");
    let texts: Vec<ScreenText> = [1, 2, 4, 6]
        .iter()
        .map(|&i| ScreenText {
            changed: true,
            ..now[i].clone()
        })
        .collect();
    let mut said = screen.say(args(&texts, vec![], &now));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&now));
    }
    assert_eq!(said, ["Name Grim", "OT Brendan $3,000, View Details"]);
}

#[test]
fn test_two_cursors_over_one_item_say_it_once() {
    // A summary's battle page and contest page each keep a cursor, and both said the move
    // (movie32, the audit, 2026-10-10).
    let mut screen = Screen::new();
    let r#move = vec![piece(1, "Hold Back", -1.0, 100.0, MENU)];
    let said = screen.say(args(
        &[],
        vec![
            CursorItem::new(0x0C, r#move.clone(), false),
            CursorItem::new(0x0D, r#move.clone(), true),
        ],
        &r#move,
    ));
    assert_eq!(said, ["Hold Back"]);
}

/// A menu cursor holds an item still being laid out a poll, and the summary's battle page
/// said Hold Back a poll after its contest page had (or_summary_moves).
#[test]
fn test_two_cursors_over_one_item_a_poll_apart_say_it_once() {
    let mut screen = Screen::new();
    let r#move = vec![piece(1, "Hold Back", -1.0, 100.0, MENU)];
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0D, r#move.clone(), true)],
            &r#move
        )),
        ["Hold Back"]
    );
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0C, r#move.clone(), false)],
            &r#move
        )),
        Vec::<String>::new()
    );
}

#[test]
fn test_a_cursor_sliding_into_place_as_it_opens_is_said_once() {
    // The Bag's said "Pokéblock Kit" as it opened, and again 0.2 s later (movie30).
    let mut screen = Screen::new();
    let kit = vec![piece(1, "Pokéblock Kit", 80.0, 90.0, MENU)];
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0C, kit.clone(), true)],
            &kit
        )),
        ["Pokéblock Kit"]
    );
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0C, kit.clone(), false)],
            &kit
        )),
        NOTHING
    );
    let moved = vec![ScreenText {
        text: "Contest Costume".to_string(),
        ..kit[0].clone()
    }];
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0C, moved.clone(), false)],
            &moved
        )),
        ["Contest Costume"]
    );
}

/// The name entry's number row was said late, each digit held as a count naming nothing, in
/// Omega Ruby and X alike (heard in play, 2026-11-17).
#[test]
fn test_a_keys_digit_is_said_as_the_cursor_moves_onto_it() {
    let mut screen = Screen::new();
    let five = vec![piece(1, "5", -40.0, 80.0, MENU)];
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem {
                key: true,
                ..CursorItem::new(0x0C, five.clone(), false)
            }],
            &five
        )),
        ["5"]
    );
}

#[test]
fn test_a_number_with_a_leading_zero_is_no_count() {
    // X's Pokédex numbers its rows "002", and taken for a count it was said after the entry's
    // first row, "SEEN 2 OBTAINED 1 002" (x/movie2, the audit, 2026-10-10).
    let mut screen = Screen::new();
    let row = vec![piece(1, "002", 80.0, 90.0, MENU)];
    assert_eq!(
        screen.say(args(
            &[],
            vec![CursorItem::new(0x0C, row.clone(), false)],
            &row
        )),
        ["002"]
    );
}

#[test]
fn test_what_a_cursor_said_a_moment_ago_is_known_to_have_been_said() {
    // The Mart's Buy, Sell and No thanks are read by the cursor beside them the poll the box is
    // shown, and by the choice reader only once a sweep has found its box: "Buy" was heard from
    // both (movie5, spike 98).
    let mut screen = Screen::new();
    let buy = piece(1, "Buy", 130.0, 10.0, MENU);
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, vec![buy.clone()], true)],
        &one(&buy),
    ));
    assert!(screen.announcer.said_by_cursor("Buy"));
    assert!(!screen.announcer.said_by_cursor("Sell"));
}

#[test]
fn test_what_a_cursor_said_a_while_ago_is_news_again() {
    let mut screen = Screen::new();
    let buy = piece(1, "Buy", 130.0, 10.0, MENU);
    screen.say(args(
        &[],
        vec![CursorItem::new(0x0C, vec![buy.clone()], true)],
        &one(&buy),
    ));
    for _ in 0..CURSOR_HEARD_POLLS + 1 {
        screen.on(&one(&buy));
    }
    assert!(!screen.announcer.said_by_cursor("Buy"));
}

/// A log that keeps its lines.
fn logging() -> (Log, Rc<RefCell<Vec<String>>>) {
    let logged: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let kept = logged.clone();
    let log: Log = Rc::new(move |line: &str| kept.borrow_mut().push(line.to_string()));
    (log, logged)
}

fn silent() -> Log {
    Rc::new(|_line: &str| {})
}

#[test]
fn test_an_option_opening_that_was_just_heard_is_logged_and_not_said() {
    let backend = Recorder::new();
    let (log, logged) = logging();
    let mut announcements = Announcements::new(Rc::new(Speech::plain(backend.clone())), log);
    announcements.focus(
        &Focus {
            source: 0x08803C84,
            label: "Buy".to_string(),
            index: 0,
            count: 3,
            opened: true,
        },
        "choice",
        true,
    );
    announcements.focus(
        &Focus {
            source: 0x08803C84,
            label: "Sell".to_string(),
            index: 1,
            count: 3,
            opened: false,
        },
        "choice",
        false,
    );
    assert_eq!(backend.spoken(), ["Sell"]);
    assert_eq!(
        *logged.borrow(),
        [
            "choice 0x08803c84 opened, just said by a cursor: Buy (1 of 3)",
            "choice 0x08803c84 moved: Sell (2 of 3)"
        ]
    );
}

#[test]
fn test_a_list_s_place_is_logged_and_never_said() {
    // No setting says a list's place any more.
    let backend = Recorder::new();
    let (log, logged) = logging();
    let mut announcements = Announcements::new(Rc::new(Speech::plain(backend.clone())), log);
    announcements.focus(
        &Focus {
            source: 0x08804680,
            label: "YES".to_string(),
            index: 0,
            count: 2,
            opened: true,
        },
        "list",
        false,
    );
    announcements.focus(
        &Focus {
            source: 0x08804680,
            label: "NO".to_string(),
            index: 1,
            count: 2,
            opened: false,
        },
        "list",
        false,
    );
    assert_eq!(backend.spoken(), ["YES", "NO"]);
    assert_eq!(
        *logged.borrow(),
        [
            "list 0x08804680 opened: YES (1 of 2)",
            "list 0x08804680 moved: NO (2 of 2)"
        ]
    );
}

#[test]
fn test_what_a_choice_box_said_is_its_own_for_a_moment_after() {
    // The cursor beside a choice box's words opened on "Yes" once the box had been answered and
    // its labels were gone, while its layout was still on screen (movie1, spike 99).
    let mut announcements = Announcements::new(Rc::new(Speech::plain(Recorder::new())), silent());
    announcements.focus(
        &Focus {
            source: 0x08804680,
            label: "Yes".to_string(),
            index: 0,
            count: 2,
            opened: true,
        },
        "choice",
        false,
    );
    assert_eq!(announcements.recent_labels(), labelled(&["Yes"]));
    for _ in 0..FOCUS_HEARD_POLLS + 1 {
        announcements.screen_polled();
    }
    assert_eq!(announcements.recent_labels(), HashSet::new());
}

#[test]
fn test_a_first_page_waits_a_moment_for_the_name_on_its_plate() {
    // Sun builds the talk window after its first page has begun, so the name came a moment after
    // the page (issue 4): the page is held until the name comes, or its window moves on, or
    // `SPEAKER_POLLS` have passed; a page after the first is not held.
    let names: Rc<RefCell<HashMap<i64, String>>> = Rc::new(RefCell::new(HashMap::new()));
    let backend = Recorder::new();
    let known = names.clone();
    let mut told = Announcements::with(
        Rc::new(Speech::plain(backend.clone())),
        silent(),
        Some(Rc::new(move |window| {
            Ok(known.borrow().get(&window).cloned())
        })),
        true,
        None,
        None,
        false,
        None,
    );
    let page = |window, index, text: &str| Shown::Page(PageShown::new(window, index, text));
    assert!(!told.pages(&[page(1, 0, "Hello")]).unwrap());
    assert_eq!(backend.spoken(), NOTHING);
    names.borrow_mut().insert(1, "Mom".to_string());
    assert!(told.pages(&[]).unwrap());
    assert_eq!(backend.spoken(), ["Mom: Hello"]);
    assert!(told.pages(&[page(1, 1, "Dear")]).unwrap());
    assert_eq!(backend.spoken(), ["Mom: Hello", "Dear"]);
    told.pages(&[page(2, 0, "Ring ring")]).unwrap();
    for _ in 0..SPEAKER_POLLS - 1 {
        assert!(!told.pages(&[]).unwrap());
    }
    assert!(told.pages(&[]).unwrap());
    assert_eq!(backend.spoken().last().unwrap(), "Ring ring");
    told.pages(&[page(3, 0, "One")]).unwrap();
    assert!(told.pages(&[page(3, 1, "Two")]).unwrap());
    let spoken = backend.spoken();
    assert_eq!(spoken[spoken.len() - 2..], ["One", "Two"]);
}

/// The save's question has no plate, and its "Yes" opened in the polls the question waited
/// for one (sun_bag and nearly every save). A battle's page waits for its gauge all the same.
#[test]
fn test_a_page_waiting_for_its_name_is_said_before_the_list_that_answers_it() {
    let backend = Recorder::new();
    let battling = Rc::new(Cell::new(false));
    let mut told = Announcements::with(
        Rc::new(Speech::plain(backend.clone())),
        silent(),
        Some(Rc::new(|_window| Ok(None))),
        true,
        Some({
            let battling = battling.clone();
            Rc::new(move || battling.get())
        }),
        Some(Rc::new(|| true)),
        false,
        None,
    );
    let page = |window, index, text: &str| Shown::Page(PageShown::new(window, index, text));
    told.pages(&[page(1, 0, "Would you like to save?")])
        .unwrap();
    assert!(told.release().unwrap());
    assert_eq!(backend.spoken(), ["Would you like to save?"]);
    let said: Vec<&str> = told.said.iter().map(|page| page.text.as_str()).collect();
    assert_eq!(said, ["Would you like to save?"]);
    assert!(!told.release().unwrap());
    assert!(!told.pages(&[]).unwrap());
    battling.set(true);
    told.pages(&[page(2, 0, "The wild Yungoos used Leer!")])
        .unwrap();
    assert!(!told.release().unwrap());
    assert_eq!(backend.spoken().len(), 1);
}

/// A battle's polls come a third as often as the field's, and twelve of them held its
/// question 0.6 s, said after the menu under it (us_battling_hau): where no name can come, a
/// first page is said as it comes.
#[test]
fn test_a_first_page_waits_for_no_name_in_a_battle() {
    let backend = Recorder::new();
    let battling = Rc::new(Cell::new(true));
    let mut told = Announcements::with(
        Rc::new(Speech::plain(backend.clone())),
        silent(),
        Some(Rc::new(|_window| Ok(None))),
        true,
        Some({
            let battling = battling.clone();
            Rc::new(move || battling.get())
        }),
        None,
        false,
        None,
    );
    let page = |window, index, text: &str| Shown::Page(PageShown::new(window, index, text));
    assert!(told.pages(&[page(1, 0, "What will Dart do?")]).unwrap());
    assert_eq!(backend.spoken(), ["What will Dart do?"]);
    battling.set(false);
    assert!(!told.pages(&[page(2, 0, "Hello")]).unwrap());
}

/// The game puts its next message up as a gauge's count ends, and it was said before the HP
/// it follows, "The wild Yungoos used Leer!" before "Yungoos♀ L3 44%" (us_meeting_hau).
#[test]
fn test_a_battle_s_page_waits_for_the_hp_a_gauge_is_counting_to() {
    let backend = Recorder::new();
    let settling = Rc::new(Cell::new(true));
    let mut told = Announcements::with(
        Rc::new(Speech::plain(backend.clone())),
        silent(),
        Some(Rc::new(|_window| Ok(None))),
        true,
        Some(Rc::new(|| true)),
        Some({
            let settling = settling.clone();
            Rc::new(move || settling.get())
        }),
        false,
        None,
    );
    let page = |window, index, text: &str| Shown::Page(PageShown::new(window, index, text));
    assert!(
        !told
            .pages(&[page(1, 0, "The wild Yungoos used Leer!")])
            .unwrap()
    );
    assert!(!told.pages(&[]).unwrap());
    settling.set(false);
    assert!(told.pages(&[]).unwrap());
    assert_eq!(backend.spoken(), ["The wild Yungoos used Leer!"]);
}

/// Sun keeps a plate naming them out of the screen's words by it (sun_kukui_catching_tutorial).
#[test]
fn test_the_speaker_is_who_the_last_page_was_said_as() {
    let names: HashMap<i64, String> = HashMap::from([(1, "Kukui".to_string())]);
    let mut told = Announcements::with(
        Rc::new(Speech::plain(Recorder::new())),
        silent(),
        Some(Rc::new(move |window| Ok(names.get(&window).cloned()))),
        false,
        None,
        None,
        false,
        None,
    );
    let page = |window, index, text: &str| Shown::Page(PageShown::new(window, index, text));
    told.pages(&[page(1, 0, "Yeah, over here!")]).unwrap();
    assert_eq!(told.speaker().as_deref(), Some("Kukui"));
    told.pages(&[page(2, 0, "A wild Pikipek appeared!")])
        .unwrap();
    assert_eq!(told.speaker(), None);
}

#[test]
fn test_each_side_is_kept_as_last_said_until_another_app_starts() {
    // R and shift and R say a side again (ADR-0015): what was last said for each panel, the
    // player's Pokémon together, and nothing once the battle is over.
    let backend = Recorder::new();
    let mut announcements = Announcements::new(Rc::new(Speech::plain(backend.clone())), silent());
    let side = |panel, text: &str, player| Battler {
        panel,
        text: text.to_string(),
        player,
        asked: None,
        quiet: false,
    };
    assert_eq!(announcements.sides(true), None);
    announcements.battlers(&[
        side(1, "Blaze♂ L10 20/30", true),
        side(2, "Zigzagoon♂ L2 100%", false),
    ]);
    announcements.battlers(&[side(2, "Zigzagoon♂ L2 50%", false)]);
    assert_eq!(
        announcements.sides(true),
        Some("Blaze♂ L10 20/30".to_string())
    );
    assert_eq!(
        announcements.sides(false),
        Some("Zigzagoon♂ L2 50%".to_string())
    );
    announcements.battlers(&[side(3, "Umbra♂ L5 19/19", true)]);
    assert_eq!(
        announcements.sides(true),
        Some("Blaze♂ L10 20/30, Umbra♂ L5 19/19".to_string())
    );
    announcements.forget_sides();
    assert_eq!(announcements.sides(true), None);
    assert_eq!(announcements.sides(false), None);
}

#[test]
fn test_a_form_a_battle_changes_reaches_the_keys_and_is_said_by_nothing() {
    let backend = Recorder::new();
    let mut announcements = Announcements::new(Rc::new(Speech::plain(backend.clone())), silent());
    let side = |asked: Option<&str>, quiet| Battler {
        panel: 2,
        text: "Metagross L59 100%".to_string(),
        player: false,
        asked: asked.map(str::to_string),
        quiet,
    };
    announcements.battlers(&[side(None, false)]);
    announcements.battlers(&[side(Some("Mega Metagross L59 100%"), true)]);
    assert_eq!(
        announcements.sides(false),
        Some("Mega Metagross L59 100%".to_string())
    );
    assert_eq!(backend.spoken(), ["Metagross L59 100%"]);
}

/// A Mart writes the count in the bag and the money under "Here you go. Thank you.", and under
/// `interrupt` the count cut the clerk off (sun_pokemart).
#[test]
fn test_a_rewrite_just_after_the_game_s_line_waits_behind_it() {
    let mut screen = Screen::new();
    let speech = Rc::new(Speech::new(
        screen.backend.clone(),
        HashSet::from([Category::Key, Category::Menu]),
        None,
    ));
    screen.announcer = ScreenAnnouncer::new(speech.clone(), Rc::new(|_line: &str| {}));
    let counts = [
        piece(1, "In Bag: 3", -100.0, 100.0, PANEL),
        piece(2, "$32,366", -100.0, 70.0, PANEL),
        piece(3, "x3", -100.0, 40.0, PANEL),
    ];
    screen.on(&counts);
    let rewritten: Vec<ScreenText> = counts
        .iter()
        .map(|p| ScreenText {
            changed: true,
            with_layout: false,
            ..p.clone()
        })
        .collect();
    speech.say("Here you go. Thank you.", Category::Dialogue);
    assert_eq!(
        screen.say(args(&rewritten, vec![], &counts))[..1],
        ["In Bag: 3"]
    );
    assert_eq!(screen.backend.interrupting(), NOTHING);
}

/// Trainer's Eye's card, rewritten as the area turned, cut off the area's name under
/// `interrupt`, "Route 114", then "Kindler Bernie" (or_areanav_trainers_bug, heard in play).
#[test]
fn test_a_rewrite_just_after_a_title_waits_behind_it() {
    let mut screen = Screen::new();
    screen.announcer = ScreenAnnouncer::new(
        Rc::new(Speech::new(
            screen.backend.clone(),
            HashSet::from([Category::Key, Category::Menu]),
            None,
        )),
        Rc::new(|_line: &str| {}),
    );
    let card = [
        piece(1, "Kindler Bernie", -100.0, 100.0, PANEL),
        piece(2, "Strategy", -100.0, 70.0, PANEL),
        piece(3, "Burn it all down!", -100.0, 40.0, PANEL),
    ];
    screen.on(&card);
    let rewritten: Vec<ScreenText> = card
        .iter()
        .map(|p| ScreenText {
            changed: true,
            with_layout: false,
            ..p.clone()
        })
        .collect();
    let said = screen.say(Args {
        title: Some("Route 114".to_string()),
        ..args(&rewritten, vec![], &card)
    });
    assert_eq!(said[..2], ["Route 114", "Kindler Bernie"]);
    assert_eq!(screen.backend.interrupting(), ["Route 114"]);
}

/// The Town Map writes "Lumiose City" for three places (spike 378): said by its street, the
/// screen's own words for it add nothing, and its description after them is said.
#[test]
fn test_a_title_pa3ds_says_more_of_is_not_said_again_as_the_screen_writes_it() {
    let mut screen = Screen::new();
    let written = |r#box: i64, text: &str, x: f64, y: f64| ScreenText {
        changed: true,
        ..piece_kw(
            r#box,
            text,
            x,
            y,
            PANEL,
            Kw {
                with_layout: false,
                panel: r#box,
                ..PLAIN
            },
        )
    };
    let top = [
        ScreenText {
            plain: true,
            ..written(20, "Lumiose City", -20.0, 110.0)
        },
        written(22, "A shining city.", -150.0, -15.0),
    ];
    let mut said = screen.say(Args {
        title: Some("Lumiose City Centrico Plaza".to_string()),
        written: Some("Lumiose City".to_string()),
        ..args(&[], vec![], &[])
    });
    said.extend(screen.say(args(&top, vec![], &top)));
    for _ in 0..DETAIL_POLLS {
        said.extend(screen.on(&top));
    }
    assert_eq!(said, ["Lumiose City Centrico Plaza", "A shining city."]);
}

/// The summary switched to another Pokémon on its memo, then Check Ribbons walked its ribbons: each
/// was said with the whole memo (`summary.under_ribbon`).
#[test]
fn test_a_title_a_switch_wrote_is_not_said_with_what_is_written_under_it_since() {
    let mut screen = Screen::new();
    let first = [
        piece(1, "Nature: Bold", -135.0, 90.0, SUMMARY),
        piece(2, "Pinch", -150.0, 0.0, PANEL),
    ];
    screen.say(args(&first, vec![], &first));
    let switched = [
        rewritten(&first[0], "Nature: Modest"),
        rewritten(&first[1], "Yuna"),
    ];
    screen.say(args(&switched, vec![], &switched));
    for _ in 0..DETAIL_POLLS {
        screen.on(&switched);
    }
    let spoken = screen.backend.spoken();
    assert_eq!(spoken[spoken.len() - 2..], ["Nature: Modest", "Yuna"]);
    for (name, about) in [
        ("Effort Ribbon", "Awarded for hard work."),
        ("Shock Ribbon", "A thrill."),
    ] {
        let on = Kw { panel: 4, ..PLAIN };
        let ribbon: Vec<ScreenText> = [(3, name, -20.0), (4, about, -50.0)]
            .into_iter()
            .map(|(r#box, text, y)| ScreenText {
                changed: name == "Shock Ribbon",
                ..piece_kw(r#box, text, -185.0, y, SUMMARY, on)
            })
            .collect();
        let memo = ScreenText {
            plain: true,
            changed: false,
            ..switched[0].clone()
        };
        let everything = cat(&[&[memo], &ribbon]);
        screen.say(args(&ribbon, vec![], &everything));
        for _ in 0..DETAIL_POLLS {
            screen.on(&everything);
        }
    }
    let spoken = screen.backend.spoken();
    assert_eq!(spoken[spoken.len() - 2..], ["Shock Ribbon", "A thrill."]);
}
