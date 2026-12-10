//! The emulator's own window, and the game name read out of its title.
//!
//! The windows themselves cannot be made in a test, so what is tested is the parsing: which of
//! Azahar's several windows is the one carrying a game name, and what happens to every title that is
//! not one. Whether the format is still the one Azahar writes is a thing to check against a running
//! emulator, not here.

use crate::core::window;

/// `UpdateWindowTitle` in the fork writes `Azahar <build> | <game>`, where the game came from
/// `loader->ReadTitle()` — the ROM's own SMDH.
#[test]
fn test_the_main_windows_title_carries_the_game() {
    assert_eq!(
        window::game_of("Azahar 2116 | Pokémon Omega Ruby"),
        "Pokémon Omega Ruby"
    );
}

/// The render windows carry a third part. Their game name is the same, so nothing is lost by
/// passing them over, and taking exactly two parts is what tells them apart.
#[test]
fn test_a_render_window_is_not_mistaken_for_the_main_one() {
    assert_eq!(
        window::game_of("Azahar 2116 | Pokémon Omega Ruby | Primary Window"),
        ""
    );
    assert_eq!(
        window::game_of("Azahar 2116 | Pokémon Omega Ruby | Secondary Window"),
        ""
    );
}

#[test]
fn test_the_emulator_with_no_game_in_it_names_nothing() {
    assert_eq!(window::game_of("Azahar 2116"), "");
    assert_eq!(window::game_of(""), "");
}

/// Azahar joins on " | " with spaces, and a game may hold a bare pipe of its own: the SMDH
/// this machine's save carries reads "Pokemon OR / AS", so a slash or a pipe is not far off.
#[test]
fn test_a_game_whose_name_holds_a_pipe_is_left_alone() {
    assert_eq!(
        window::game_of("Azahar 2116 | Pokemon OR|AS"),
        "Pokemon OR|AS"
    );
}

/// ADR-0045: pa3ds is made for Azahar 2127.0 and later, and a release's window says its
/// number; the rig's fork, built from a commit, is titled by it and never too old.
#[test]
fn test_adr_0045_a_release_before_2127_is_too_old_and_a_build_of_no_release_never() {
    assert_eq!(window::build_of("Azahar 2126.2 | Pokémon Sun"), "2126.2");
    assert_eq!(
        window::build_of("Azahar 2127.0.1 | Pokémon Sun | Primary Window"),
        "2127.0.1"
    );
    assert_eq!(window::build_of("Configure"), "");
    for build in ["2126.2", "2116", "2126.1.2", "2126.2-rc1"] {
        assert!(window::older(build), "{build}");
    }
    for build in [
        "2127",
        "2127.0",
        "2127.0.1",
        "2127.1-rc1",
        "2200",
        "c02d430",
        "HEAD-c02d430",
        "",
    ] {
        assert!(!window::older(build), "{build}");
    }
    let titles = [
        "Configure",
        "Azahar 2126.2 | Pokémon Sun | Primary Window",
        "Azahar 2126.2 | Pokémon Sun",
    ];
    assert_eq!(
        window::emulator_build_from(window::EMULATOR, |_emulator| Ok(titles
            .iter()
            .map(|title| title.to_string())
            .collect())),
        "2126.2"
    );
}

/// `game_title` with a stand-in for the window list, which a test cannot make.
fn found(titles: &[&str]) -> impl Fn() -> String {
    let titles: Vec<String> = titles.iter().map(|title| title.to_string()).collect();
    move || window::game_title_from(window::EMULATOR, |_emulator| Ok(titles.clone()))
}

#[test]
fn test_the_first_window_that_names_a_game_is_the_one_taken() {
    let title = found(&[
        "Azahar 2116",
        "Azahar 2116 | Pokémon Omega Ruby | Primary Window",
        "Azahar 2116 | Pokémon Omega Ruby",
    ]);
    assert_eq!(title(), "Pokémon Omega Ruby");
}

/// A names file opened with the game closed still has to be written, and pa3ds holds no table
/// of game names to fall back on: the ROM names itself instead (`pa3ds.core.names`).
#[test]
fn test_no_emulator_window_at_all_is_no_title_and_no_trouble() {
    assert_eq!(found(&[])(), "");
}

/// Whatever is on this desktop, listing it must not throw: the answer is only ever a comment
/// at the top of a file, and nothing is allowed to stop a rename being saved over it.
#[test]
fn test_the_windows_of_this_machine_can_be_asked_without_raising() {
    let _title: String = window::game_title(window::EMULATOR);
}

/// Azahar's settings were typed into with pa3ds running, and I and O never reached them:
/// any window of the emulator's counted as the game's.
#[test]
fn test_keys_are_taken_in_the_game_windows_and_not_in_the_emulators_dialogs() {
    assert!(window::shows_game("Azahar 2116 | Pokémon Omega Ruby"));
    assert!(window::shows_game(
        "Azahar 2116 | Pokémon Omega Ruby | Primary Window"
    ));
    assert!(window::shows_game(
        "Azahar 2116 | Pokémon Omega Ruby | Secondary Window"
    ));
    assert!(!window::shows_game("Configure"));
    assert!(!window::shows_game("Azahar 2116"));
}

/// ADR-0039: pa3ds's emulator is the one on its RPC port. With two open, one per player of
/// the PSS on one machine, each pa3ds took keys in front of both. This test's own socket stands
/// in for Azahar's RPC server.
#[test]
fn test_the_emulator_on_the_rpc_port_is_the_one_with_its_socket() {
    let pid = i64::from(std::process::id());
    {
        let server = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        assert_eq!(window::listening(port), pid);
        window::follow(port);
        // try/finally: followed no further whatever the assertion found.
        let own = window::own();
        window::follow(0);
        assert_eq!(own, pid);
    }
    assert_eq!(window::own(), 0);
}
