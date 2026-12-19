//! The credits' names and song, each left unsaid as the player chooses (`common.credits`), over a
//! ROM of made-up words.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use indexmap::IndexMap;

use super::fake_rom::{TmpDir, garc, message_file, rom_image};
use crate::core::config::Ui;
use crate::core::rom::Rom;
use crate::games::common::credits::{Credits, Read, Source};
use crate::games::common::screen::{ScreenPoll, ScreenText};

const APP: &str = "N3app9staffroll4ProcE";
const TITLE: i64 = 0x0004000000055E00;
const NAMES: [&str; 3] = ["DIRECTOR", "Ann Example", ""];
const SONGS: [(&str, &str, [&str; 2]); 4] = [
    ("en", "a/0/0/0", ["One bird\nsings", "Song"]),
    ("fr", "a/0/0/1", ["Un oiseau\nchante", "Song"]),
    ("ja", "a/0/0/2", ["とりが うたう", "Song"]),
    ("ja-kanji", "a/0/0/3", ["鳥が 歌う", "Song"]),
];
const SHOWN: [&str; 6] = [
    "Ann Example",
    "One bird sings",
    "Un oiseau chante",
    "とりが うたう",
    "Song",
    "PRESENTED BY",
];

/// `SOURCE`.
fn source() -> Source {
    Source {
        app: APP,
        archives: SONGS
            .iter()
            .map(|&(language, archive, _)| (language, archive))
            .collect::<IndexMap<_, _>>(),
        names: 0,
        song: Some(1),
    }
}

fn player(
    tmp_path: &Path,
    ui: &Ui,
    language: &'static str,
) -> (Credits, PathBuf, Rc<RefCell<Vec<String>>>) {
    let image = tmp_path.join("game.3ds");
    let archives: Vec<(&str, Vec<u8>)> = SONGS
        .iter()
        .map(|(_, archive, song)| {
            (
                *archive,
                garc(&[
                    message_file(&NAMES.map(Into::into)).into(),
                    message_file(&song.map(Into::into)).into(),
                ]),
            )
        })
        .collect();
    let files: Vec<(&str, &[u8])> = archives
        .iter()
        .map(|(archive, file)| (*archive, file.as_slice()))
        .collect();
    fs::write(&image, rom_image(&files, TITLE)).unwrap();
    let asked: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let kept = asked.clone();
    let load = move |read: Read, missing: &str| {
        kept.borrow_mut().push(missing.to_string());
        read(&Rom::new(&image)?, language).map(Some)
    };
    let file = tmp_path.join("user").join("credits").join("X and Y.txt");
    (
        Credits::new(
            source(),
            ui,
            Rc::new(load),
            Some(file.clone()),
            Rc::new(|_: &str| {}),
        ),
        file,
        asked,
    )
}

fn heard(credits: &Credits, shown: &[&str]) -> Vec<String> {
    let pieces: Vec<ScreenText> = shown
        .iter()
        .enumerate()
        .map(|(r#box, text)| ScreenText::new(r#box as i64, *text, false))
        .collect();
    let poll = credits.heard(ScreenPoll {
        texts: pieces.clone(),
        on_screen: pieces,
        ..ScreenPoll::default()
    });
    assert_eq!(poll.texts, poll.on_screen);
    poll.texts.into_iter().map(|piece| piece.text).collect()
}

/// What neither the names nor the song has is always said, the title is the player's own song's
/// too, and the file has everything, the song a language at a time.
#[test]
fn test_the_credits_leave_out_what_the_player_chose() {
    for (ui, left) in [
        (Ui::default(), vec!["Un oiseau chante", "とりが うたう"]),
        (
            Ui {
                credits_song: "off".to_string(),
                ..Ui::default()
            },
            vec![
                "One bird sings",
                "Un oiseau chante",
                "とりが うたう",
                "Song",
            ],
        ),
        (
            Ui {
                credits_names: false,
                credits_song: "all".to_string(),
                ..Ui::default()
            },
            vec!["Ann Example"],
        ),
    ] {
        let tmp_path = TmpDir::new();
        let (mut credits, file, _) = player(tmp_path.path(), &ui, "en");
        assert_eq!(
            heard(&credits, &SHOWN),
            SHOWN,
            "another app's words are its own"
        );
        credits.started(Some(APP)).unwrap();
        let kept: Vec<&str> = SHOWN
            .into_iter()
            .filter(|text| !left.contains(text))
            .collect();
        assert_eq!(heard(&credits, &SHOWN), kept);
        let written = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
        assert!(
            written
                .starts_with("DIRECTOR\nAnn Example\n\nSong (en)\nOne bird sings\n\nSong (fr)\n")
        );
        credits.started(Some("N5field12FieldmapProcE")).unwrap();
        assert_eq!(heard(&credits, &SHOWN), SHOWN);
    }
}

#[test]
fn test_japanese_is_the_players_own_in_kana_and_in_kanji() {
    let tmp_path = TmpDir::new();
    let (mut credits, _, _) = player(tmp_path.path(), &Ui::default(), "ja");
    credits.started(Some(APP)).unwrap();
    assert_eq!(
        heard(&credits, &["とりが うたう", "鳥が 歌う", "One bird sings"]),
        ["とりが うたう", "鳥が 歌う"]
    );
}

/// `Ui(credits_song="all")`.
fn whole() -> Ui {
    Ui {
        credits_song: "all".to_string(),
        ..Ui::default()
    }
}

/// Each "LEAD" of a team had the names still showing said again (y_credits).
#[test]
fn test_a_name_in_a_pane_used_before_is_no_screen_coming_back() {
    let tmp_path = TmpDir::new();
    let (mut credits, _, _) = player(tmp_path.path(), &whole(), "en");
    let lead = ScreenText {
        returned: true,
        ..ScreenText::new(0, "LEAD", false)
    };
    let poll = ScreenPoll {
        texts: vec![lead.clone()],
        on_screen: vec![lead],
        ..ScreenPoll::default()
    };
    assert_eq!(credits.heard(poll.clone()), poll);
    credits.started(Some(APP)).unwrap();
    assert!(!credits.heard(poll).texts[0].returned);
}

#[test]
fn test_credits_said_whole_read_no_rom_and_write_no_file() {
    let tmp_path = TmpDir::new();
    let (mut credits, file, asked) = player(tmp_path.path(), &whole(), "en");
    credits.started(Some(APP)).unwrap();
    assert_eq!(heard(&credits, &SHOWN), SHOWN);
    assert!(asked.borrow().is_empty());
    assert!(!file.exists());
}
