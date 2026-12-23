//! The navigation keys: the modes, the actions, and which key does which in each mode, as the
//! keys file says (`<pa3ds>\user\keys.toml`, ADR-0022); and the keys of a context, which mean
//! something only while one screen runs (`DEFAULT_CONTEXTS`).
//!
//! Bound by:
//! - ADR-0009: touch mode's drag is a key like any other, Shift alone as it ships, and Shift drags
//!   nothing once it is bound elsewhere; Berry Picker's berries and Pokémon are a key each.
//! - ADR-0022: the navigation keys by mode, list, direction and touch, rebindable in `keys.toml`; a
//!   context's keys are taken only while its screen runs.

use std::collections::HashSet;
use std::sync::LazyLock;

use indexmap::IndexMap;

use crate::core::keys::SHIFT;
use crate::games::common::touch::{DRAG, ROW_NEXT, ROW_PREVIOUS, TAP};

pub const LIST: &str = "list";

pub const DIRECTION: &str = "direction";

/// Touch mode: the navigation keys walk the bottom screen's touch targets, and one taps the one
/// said (`games.common.touch`, ADR-0009).
pub const TOUCH: &str = "touch";

/// What the mode key steps through, in turn (2026-10-02: one key for all three).
pub const MODES: [&str; 3] = [LIST, DIRECTION, TOUCH];

pub const CATEGORY_PREVIOUS: &str = "category previous";

pub const CATEGORY_NEXT: &str = "category next";

pub const ITEM_PREVIOUS: &str = "item previous";

pub const ITEM_NEXT: &str = "item next";

pub const ITEM_READ: &str = "item read";

pub const NORTH: &str = "north";

pub const EAST: &str = "east";

pub const SOUTH: &str = "south";

pub const WEST: &str = "west";

pub const DIRECTIONS: [&str; 4] = [NORTH, EAST, SOUTH, WEST];

pub const MODE_TOGGLE: &str = "mode";

/// Name whatever is chosen. One key for both name spaces, because which one a thing belongs to is
/// the thing's business and not the player's (`Interactable.naming`).
pub const RENAME: &str = "rename";

/// Name whoever last spoke. pa3ds's own, not Pokemon Access's, because pa3ds knows who is
/// speaking and Pokemon Access does not — and because the moment a player knows who somebody is
/// is the moment they have just heard them, not the moment they find them in a list.
pub const RENAME_SPEAKER: &str = "rename speaker";

/// Find the way on foot to whatever is chosen, say it, and guide the player along it.
pub const PATHFIND: &str = "pathfind";

/// The same, over water and through bushes, rocks and boulders too, each leg on the water or
/// through one said with the move that crosses it: "Surf 12 south", "Cut 1 east", "Rock Smash 1
/// east", "Strength 2 west". P alone keeps to land and goes round a bush, a rock or a boulder,
/// since a way across water is no way to a player who cannot surf yet.
/// Up a sandy slope too, said with the bike that rides up it, "Mach Bike 6 north", where the
/// player is not riding it already; P goes up one only on the bike. Up a
/// bumpy slope as well, the Acro Bike's, said with it, "Acro Bike 2 north", by P too on the bike,
/// since the player's model is the same on either (spike 159). Up a waterfall, said with the move,
/// "Waterfall 2 north", and down one; P keeps off it either way (spike 170).
pub const PATHFIND_HM: &str = "pathfind with HMs";

/// Stop guiding: the way P or Shift and P found is dropped and nothing more of it is said, "path
/// off", or "no path" when there was none.
pub const PATHFIND_OFF: &str = "pathfind off";

/// Leave out of the list, in either mode, everything Shift and P finds no way to from where the
/// player stands, or put it back: "unreachable hidden", "unreachable shown". Off whenever pa3ds
/// starts, as the mode is list mode: sometimes the player wants to know what is
/// there and out of reach, and sometimes, in Team Magma's Hideout with every teleporter of the place
/// listed, not.
pub const HIDE_UNREACHABLE: &str = "hide unreachable";

pub const PATH_PREVIOUS: &str = "path previous";

/// Choose which way P goes to the chosen thing, where there is more than one: for a big boulder,
/// the side it is pushed from, among the ways it can be pushed, "push east, 2 of 2"; P then says
/// "to push east: 3 west, 2 north". With none chosen P takes the nearest. Comma and period in every
/// mode: direction mode has the compass where list mode has I and O, and the
/// brackets stay the category everywhere.
pub const PATH_NEXT: &str = "path next";

pub const OUR_SIDE: &str = "our side";

/// Say a side of the battle again, as it was last said: "Blaze♂ L10 20/30", "Zigzagoon♂ L2 50%".
/// For when the line was missed, and while the HP box is off the screen, in the move list or the
/// Bag (ADR-0015). "no battle" outside one.
pub const ENEMY_SIDE: &str = "enemy side";

/// Say the cell the player stands in, "x 381, z 117", as the zone's cells count it: for finding a
/// place again, and for telling a spike where something is.
pub const COORDINATES: &str = "coordinates";

/// Say the cells of the thing the navigation keys are on, as `COORDINATES` says the player's,
/// "x 62, z 29", and an axis a thing spans by its first and last, "x 80 to 119, z 159": for
/// picturing the map. `[pa3ds.navigation] show_y` adds how high, to both.
pub const ITEM_COORDINATES: &str = "item coordinates";

/// Say again the line pa3ds spoke last, whatever said it: for a line missed or cut off.
pub const REPEAT: &str = "repeat";

/// What the keys file says above an action's key, where its name does not say it all. The
/// horde's order was heard by fainting the bottom left Zigzagoon and the fifth going to 0%
/// (movie16, 2026-10-01): the enemy side is said by battle position (`gen6.screens.battle`).
/// Berry Picker's berries, a key each, in the game's own order of their pictures
/// (`berry_picker.BERRIES`), left to right on the tree on every difficulty: picked up, for a
/// Pokémon's key to give.
pub const BERRIES: [&str; 7] = [
    "first berry",
    "second berry",
    "third berry",
    "fourth berry",
    "fifth berry",
    "sixth berry",
    "seventh berry",
];
/// Berry Picker's three Pokémon, a key each, in the game's own order of them, in which each keeps
/// its place all round wherever it pops up (spike 262): given the berry picked up.
pub const POKEMON: [&str; 3] = ["first pokemon", "second pokemon", "third pokemon"];
/// Head It's three Pokémon, a key each, by where each stands all round: tapped, to head the ball
/// falling at it (`head_it.HeadItKeys`).
pub const HEADERS: [&str; 3] = ["left pokemon", "middle pokemon", "right pokemon"];
/// Say Head It's score, its combo and Unlimited's chances left, which are left unsaid as they come
/// unless the player asks (`head_it.HeadIt.score`).
pub const SCORE_KEY: &str = "score";
/// Say the clock the screen shows, as it shows it: an Amie game's, a round of Super Training's,
/// the team choice's before a battle in the PSS. R says what is the player's, Shift and R the other
/// side's, and C the clock, on every screen that has one.
pub const TIME: &str = "time";
/// Says Amie's Pokémon's three numbers, as the Switch screen shows them.
pub const STYLUS_NUMBERS: &str = "stylus numbers";
/// Says what Super Training's page draws as a chart and an icon: each stat's points, the total and
/// the kind of shot (`super_training.TrainingKeys`).
pub const BASE_STATS: &str = "base stats";
/// Says a Super Training round's score and energy.
pub const ROUND_NUMBERS: &str = "round numbers";
/// Says where a Super Training round's Pokémon stands, in steps up and across from where it
/// started, as the map's list says a thing's bearing (`super_training.Round`). It was "round place"
/// on C, and is named afresh on Shift and C, so a keys file's C for it goes and C becomes the clock.
pub const ROUND_PLACE: &str = "round where";
pub const YOUR_OFFER: &str = "your offer";
/// Say a trade's offers, the player's and the other player's, as its top screen writes them
/// (`pss_keys.PssKeys`).
pub const THEIR_OFFER: &str = "their offer";
/// Say the team the other player chose for a battle chosen in the PSS, as the team choice's top
/// screen draws it (`pss_keys.PssKeys`).
pub const THEIR_TEAM: &str = "their team";
pub const COMMAND_TIME: &str = "command time";
/// Say a battle's Command Time and Battle Time, as its top screen shows them
/// (`pss_battle.BattleTimers`).
pub const BATTLE_TIME: &str = "battle time";
pub const FINDER_PREVIOUS: &str = "finder previous";
pub const FINDER_NEXT: &str = "finder next";
pub const FINDER_AGAIN: &str = "finder again";
pub const FINDER_AIM: &str = "finder aim";
pub const FINDER_AIM_OFF: &str = "finder aim off";
/// The Poké Finder's keys, as the map's list's: choose a Pokémon of the two a photo spot has, say
/// it again in degrees from the crosshair, beep it from there and stop, and say which way the camera
/// looks (`sm.finder.FinderReader.press`).
pub const FINDER_FACING: &str = "finder facing";
pub const PELAGO_BEANS: &str = "pelago beans";
/// Poké Pelago's keys: say the beans the player has, and what the top screen says of the isle with
/// the beans in its crate (`sm.screens.beans.yours`, `isle`).
pub const PELAGO_ISLE: &str = "pelago isle";
pub const SURF_PREVIOUS: &str = "surf previous";
pub const SURF_NEXT: &str = "surf next";
pub const SURF_PLACE: &str = "surf place";
pub const SURF_WAVE: &str = "surf wave";
pub const SURF_MOVES: &str = "surf moves";
pub const SURF_SCORE: &str = "surf score";
/// Mantine Surf's keys: what is in the water ahead, one by one, where Mantine is and how fast, how
/// high the wave is, the bold moves on the bottom screen, the score, and how much of the ride is
/// done (`sm.surf.SurfReader.press`).
pub const SURF_PROGRESS: &str = "surf progress";
/// The Roller's key in Sophocles's trial: say where its Charjabug are, its orange panels and
/// what a button does (`sm.roller.Roller.asked`).
pub const ROLLER_BOARD: &str = "roller board";
/// Amie's stylus moved a step over the Pokémon, which way across and down the screen each goes
/// (`petting.StylusKeys`).
pub const STYLUS_MOVES: [(&str, (i64, i64)); 4] = [
    ("stylus up", (0, -1)),
    ("stylus down", (0, 1)),
    ("stylus left", (-1, 0)),
    ("stylus right", (1, 0)),
];
/// Amie's stylus jumped to the next part that way, past the one it is on and any gap: a hand or fur
/// could not be found a step at a time (2026-11-05).
pub const STYLUS_JUMPS: [(&str, (i64, i64)); 4] = [
    ("stylus jump up", (0, -1)),
    ("stylus jump down", (0, 1)),
    ("stylus jump left", (-1, 0)),
    ("stylus jump right", (1, 0)),
];

pub const EXPLAINED: [(&str, &str); 32] = [
    (
        ENEMY_SIDE,
        "The enemy's Pokémon are said in the order the battle places them. In a horde of five that \
         is round a half circle from the bottom right: bottom right, top right, top middle, top \
         left, bottom left.",
    ),
    (
        MODE_TOGGLE,
        "Steps through list mode, direction mode and touch mode, which walks the buttons of the \
         bottom screen, the PokéNav's among them, and taps the one said.",
    ),
    (
        TAP,
        "Touches the button touch mode last said, and nothing else.",
    ),
    (
        DRAG,
        "In Pokémon-Amie and Pokémon Refresh, picks up the button touch mode last said to drag it, \
         held or pressed twice as the drag setting says. \"shift\" is Shift alone; bound to another \
         key, Shift drags nothing.",
    ),
    (
        BERRIES[0],
        "In Berry Picker, picks up a berry on the tree, the first, second and on in the game's own \
         order, left to right; a Pokémon's key then gives it, and another berry's key picks that \
         one up instead.",
    ),
    (
        POKEMON[0],
        "In Berry Picker, gives the berry picked up to one of the round's three Pokémon, in the \
         game's own order of them; with none picked up, says what it wants.",
    ),
    (
        HEADERS[0],
        "In Head It, taps the Pokémon standing on the left, in the middle or on the right, to head \
         the ball falling at it.",
    ),
    (
        SCORE_KEY,
        "In Head It, says the score, the combo and, in Unlimited, the chances left; in Berry \
         Picker's Unlimited, the chances left.",
    ),
    (
        TIME,
        "Says the time the screen's clock shows: an Amie game's, a Super Training round's, or the \
         time to choose your team before a battle with another player.",
    ),
    (
        BASE_STATS,
        "On Super Training's page, says how much of each base stat your Pokémon has trained, the \
         total, and the kind of shot it fires.",
    ),
    (
        ROUND_NUMBERS,
        "In a round of Super Training, says the score and the energy meter.",
    ),
    (
        ROUND_PLACE,
        "In a round of Super Training, says how far up and across the Circle Pad has moved your \
         Pokémon from where it started; up is nearer the Balloon Bot.",
    ),
    (
        "stylus up",
        "In Pokémon-Amie and Pokémon Refresh, moves the stylus over your Pokémon, saying the part \
         it comes onto; touch mode's tap or drag key on the stylus pets there.",
    ),
    (
        "stylus jump up",
        "In Pokémon-Amie and Pokémon Refresh, jumps the stylus to the next part of your Pokémon \
         that way.",
    ),
    (REPEAT, "Says again the last thing pa3ds said."),
    (
        STYLUS_NUMBERS,
        "In Pokémon-Amie and Pokémon Refresh, says your Pokémon's Affection, Fullness and \
         Enjoyment, as the screen to choose another Pokémon shows them.",
    ),
    (
        YOUR_OFFER,
        "In a trade, says the Pokémon you have offered, as the top screen shows it.",
    ),
    (
        THEIR_OFFER,
        "In a trade, says the Pokémon the other player has offered, as the top screen shows it.",
    ),
    (
        THEIR_TEAM,
        "Choosing your team for a battle with another player, says the team they chose, as the \
         top screen shows it.",
    ),
    (
        COMMAND_TIME,
        "In a battle, says the seconds you have left to choose, where it has a time limit, as the \
         top screen shows them.",
    ),
    (
        BATTLE_TIME,
        "In a battle, says the time the battle has left, where it has a time limit, as the top \
         screen shows it.",
    ),
    (
        FINDER_AGAIN,
        "In the Poké Finder, says the chosen Pokémon's degrees left or right and up or down from \
         the crosshair.",
    ),
    (
        FINDER_AIM,
        "In the Poké Finder, beeps where the chosen Pokémon is from the crosshair, faster on it, \
         until the Finder closes or the key to stop.",
    ),
    (
        FINDER_FACING,
        "In the Poké Finder, says the camera's compass bearing in degrees, and how far it looks \
         up or down.",
    ),
    (
        SURF_NEXT,
        "In Mantine Surf, says the next thing in the water ahead, how many seconds away it is and \
         where on the wave.",
    ),
    (
        SURF_PLACE,
        "In Mantine Surf, says where on the wave Mantine is, whether it climbs or goes down, and \
         its speed, 0 to 100.",
    ),
    (
        SURF_WAVE,
        "In Mantine Surf, says how high the waves are, or which way they are going.",
    ),
    (
        SURF_MOVES,
        "In Mantine Surf, says the bold moves and which way to push the Circle Pad for each.",
    ),
    (
        SURF_PROGRESS,
        "In Mantine Surf, says how much of the ride is done.",
    ),
    (
        ROLLER_BOARD,
        "In Sophocles's trial in the Ultra games, says which of the Roller's panels the Charjabug \
         are on and which are orange.",
    ),
    (
        PELAGO_BEANS,
        "In Poké Pelago, says the beans you have of each kind, and in the raft hut your Pokémon \
         too.",
    ),
    (
        PELAGO_ISLE,
        "In Poké Pelago, says what the top screen says of the isle, the time its beans have left \
         among it, and how many beans were put in its crate.",
    ),
];

/// Mode -> key -> action. Keys are single characters, as `pa3ds.core.keys.key_name` gives them.
pub type Bindings = IndexMap<String, IndexMap<String, String>>;

fn keys(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs
        .iter()
        .map(|(key, action)| (key.to_string(), action.to_string()))
        .collect()
}

/// The keys chosen: I, O, J, L and K for the list (2026-09-21); O, semicolon, L and K
/// laid out as a compass for the directions; the brackets for the category, and the apostrophe for
/// the mode, beside the semicolon that is already east; P for the way there in both (2026-09-24),
/// Pokemon Access's mnemonic. The mode was M until 2026-09-22, when `pa3ds.core.keyfile` reported
/// what M costs: it is the emulator's Start button, and a key pa3ds takes is a button the player
/// has lost.
///
/// Shift and K renames what K reads, as Pokemon Access does it, and shift and J renames whoever
/// last spoke. Shift and P is the way there with HMs (2026-09-28). R says the player's side of a
/// battle again and shift and R the enemy's (2026-09-29). The apostrophe steps on to touch mode
/// after direction mode (it was shift and T for a day), where J and L walk the
/// bottom screen's buttons, I and O a row at a time, K says the one chosen again and U taps it.
/// Shift alone drags it, in Pokémon-Amie: Shift and U did from 2026-10-26 to 2026-10-29, when Shift
/// alone took its place (ADR-0009), and from 2026-11-01 Shift alone is drag's key as any
/// other key is an action's, so a player who binds drag elsewhere has Shift drag nothing
/// (players who never read of a key added beside it were left with Shift).
/// C says the player's cell and alt and P stops guiding (2026-10-10), and shift and C the cells of
/// the thing chosen. Y says the last line again. All of
/// these are the player's to change in `<pa3ds>\user\keys.toml`.
pub static DEFAULT_BINDINGS: LazyLock<Bindings> = LazyLock::new(|| {
    IndexMap::from([
        (
            LIST.to_string(),
            keys(&[
                ("i", CATEGORY_PREVIOUS),
                ("o", CATEGORY_NEXT),
                ("j", ITEM_PREVIOUS),
                ("l", ITEM_NEXT),
                ("k", ITEM_READ),
                ("[", CATEGORY_PREVIOUS),
                ("]", CATEGORY_NEXT),
                ("'", MODE_TOGGLE),
                ("shift+k", RENAME),
                ("shift+j", RENAME_SPEAKER),
                ("p", PATHFIND),
                ("shift+p", PATHFIND_HM),
                ("alt+p", PATHFIND_OFF),
                ("ctrl+p", HIDE_UNREACHABLE),
                (",", PATH_PREVIOUS),
                (".", PATH_NEXT),
                ("r", OUR_SIDE),
                ("shift+r", ENEMY_SIDE),
                ("c", COORDINATES),
                ("shift+c", ITEM_COORDINATES),
                ("y", REPEAT),
            ]),
        ),
        (
            DIRECTION.to_string(),
            keys(&[
                ("o", NORTH),
                (";", EAST),
                ("l", SOUTH),
                ("k", WEST),
                ("[", CATEGORY_PREVIOUS),
                ("]", CATEGORY_NEXT),
                ("'", MODE_TOGGLE),
                ("shift+k", RENAME),
                ("shift+j", RENAME_SPEAKER),
                ("p", PATHFIND),
                ("shift+p", PATHFIND_HM),
                ("alt+p", PATHFIND_OFF),
                ("ctrl+p", HIDE_UNREACHABLE),
                (",", PATH_PREVIOUS),
                (".", PATH_NEXT),
                ("r", OUR_SIDE),
                ("shift+r", ENEMY_SIDE),
                ("c", COORDINATES),
                ("shift+c", ITEM_COORDINATES),
                ("y", REPEAT),
            ]),
        ),
        (
            TOUCH.to_string(),
            keys(&[
                ("j", ITEM_PREVIOUS),
                ("l", ITEM_NEXT),
                ("i", ROW_PREVIOUS),
                ("o", ROW_NEXT),
                ("k", ITEM_READ),
                ("u", TAP),
                (SHIFT, DRAG),
                ("[", CATEGORY_PREVIOUS),
                ("]", CATEGORY_NEXT),
                ("'", MODE_TOGGLE),
                ("shift+k", RENAME),
                ("shift+j", RENAME_SPEAKER),
                ("p", PATHFIND),
                ("shift+p", PATHFIND_HM),
                ("alt+p", PATHFIND_OFF),
                ("ctrl+p", HIDE_UNREACHABLE),
                (",", PATH_PREVIOUS),
                (".", PATH_NEXT),
                ("r", OUR_SIDE),
                ("shift+r", ENEMY_SIDE),
                ("c", COORDINATES),
                ("shift+c", ITEM_COORDINATES),
                ("y", REPEAT),
            ]),
        ),
    ])
});

/// Every key bound in any mode: what the hook keeps from the emulator.
pub fn bound_keys(bindings: &Bindings) -> HashSet<String> {
    bindings
        .values()
        .flat_map(|keys| keys.keys().cloned())
        .collect()
}

/// The keys bound to drag in any mode: those whose release the hook says.
pub fn drag_keys(bindings: &Bindings) -> HashSet<String> {
    bindings
        .values()
        .flat_map(|keys| {
            keys.iter()
                .filter(|(_, action)| *action == DRAG)
                .map(|(key, _)| key.clone())
        })
        .collect()
}

/// Pokémon-Amie's Berry Picker while it runs: `[pa3ds.amie.berry_picker]` in the keys file.
pub const BERRY_PICKER: &str = "amie.berry_picker";
/// Pokémon-Amie's Head It while it runs: `[pa3ds.amie.head_it]` in the keys file.
pub const HEAD_IT: &str = "amie.head_it";
/// Pokémon-Amie itself while it runs: `[pa3ds.amie.stylus]` in the keys file.
pub const STYLUS: &str = "amie.stylus";
/// Super Training's page while it is drawn: `[pa3ds.training.page]` in the keys file.
pub const TRAINING_PAGE: &str = "training.page";
/// A round of Super Training while it runs: `[pa3ds.training.round]` in the keys file.
pub const TRAINING_ROUND: &str = "training.round";
/// A trade with another player while its lists are up: `[pa3ds.pss.trade]` in the keys file.
pub const PSS_TRADE: &str = "pss.trade";
/// The team choice before a battle chosen in the PSS: `[pa3ds.pss.colosseum]` in the keys
/// file.
pub const PSS_COLOSSEUM: &str = "pss.colosseum";
/// A battle, whose timers a battle with another player shows: `[pa3ds.pss.battle]` in the keys
/// file.
pub const PSS_BATTLE: &str = "pss.battle";
/// Pokémon-Amie's Tile Puzzle while it runs: `[pa3ds.amie.tile_puzzle]` in the keys file.
pub const TILE_PUZZLE: &str = "amie.tile_puzzle";
/// The Poké Finder while its camera is up, in Sun and Moon: `[pa3ds.finder]` in the keys file.
pub const FINDER: &str = "finder";
/// Poké Pelago while it runs: `[pa3ds.pelago]` in the keys file.
pub const PELAGO: &str = "pelago";
/// Mantine Surf while the ride is on, in the Ultra games: `[pa3ds.mantine_surf]` in the keys
/// file.
pub const MANTINE_SURF: &str = "mantine_surf";
/// The Roller of Sophocles's trial while a round is played, in the Ultra games:
/// `[pa3ds.roller]` in the keys file.
pub const ROLLER: &str = "roller";

/// Context -> key -> action: keys that mean something only while one screen runs, in every mode,
/// and are taken from the emulator only then, so a key that is a button of Azahar's elsewhere stays
/// one there.
pub type Contexts = IndexMap<String, IndexMap<String, String>>;

/// The number row in Berry Picker: 1 to 7 the berries, which no difficulty has more of, and 8, 9
/// and 0 the Pokémon, for a player who would rather not walk to each with touch
/// mode's keys, which still drag there as ever. In Head It 8, 9 and 0 the Pokémon too, left to
/// right, none of them a button of Azahar's as it ships; and R the score,
/// pa3ds's key everywhere else, a battle's side: S and T, offered beside it,
/// are one player's B and D-pad's up, which the list after a round may want. In Amie itself the
/// arrows move the stylus over the Pokémon: they are the circle pad as a player may bind it,
/// and Amie's script reads no stick, only that some button is pressed.
///
/// One rule runs through the screens' own keys, which had grown screen by screen: **R says what
/// is the player's**, their side, their offer, their score and numbers,
/// Super Training's chart on its page; **Shift and R the other side's**, the enemy's, the other
/// player's offer and team; and **C the clock**, wherever the screen has one, Shift and C a second:
/// an Amie game's, a Super Training round's, the team choice's, a link battle's Command Time and
/// Battle Time. On the map C and Shift and C keep its squares, and in a round, which has a clock,
/// Shift and C says where its Pokémon stands, the map's other "where". The Poké Finder has no
/// clock, and C there says which way its camera looks, the map's "where" too; J, K and L are the
/// list's, over its Pokémon, and P and Alt and P the guide's, its beeps leading to the one chosen. In
/// Poké Pelago R says the player's beans, and C the isle's clock, the time its beans have left, with
/// the rest of what the top screen says of it. In Mantine Surf J and L are the list's, over what is
/// in the water ahead, K says where Mantine is, R the score and C how much of the ride is done.
pub static DEFAULT_CONTEXTS: LazyLock<Contexts> = LazyLock::new(|| {
    let mut keys: IndexMap<String, String> = BERRIES
        .iter()
        .enumerate()
        .map(|(i, berry)| ((i + 1).to_string(), berry.to_string()))
        .collect();
    keys.insert("8".to_string(), POKEMON[0].to_string());
    keys.insert("9".to_string(), POKEMON[1].to_string());
    keys.insert("0".to_string(), POKEMON[2].to_string());
    keys.insert("r".to_string(), SCORE_KEY.to_string());
    keys.insert("c".to_string(), TIME.to_string());
    IndexMap::from([
        (BERRY_PICKER.to_string(), keys),
        (
            HEAD_IT.to_string(),
            IndexMap::from([
                ("8".to_string(), HEADERS[0].to_string()),
                ("9".to_string(), HEADERS[1].to_string()),
                ("0".to_string(), HEADERS[2].to_string()),
                ("r".to_string(), SCORE_KEY.to_string()),
                ("c".to_string(), TIME.to_string()),
            ]),
        ),
        (
            TILE_PUZZLE.to_string(),
            IndexMap::from([("c".to_string(), TIME.to_string())]),
        ),
        (
            STYLUS.to_string(),
            IndexMap::from([
                ("up".to_string(), "stylus up".to_string()),
                ("down".to_string(), "stylus down".to_string()),
                ("left".to_string(), "stylus left".to_string()),
                ("right".to_string(), "stylus right".to_string()),
                ("ctrl+up".to_string(), "stylus jump up".to_string()),
                ("ctrl+down".to_string(), "stylus jump down".to_string()),
                ("ctrl+left".to_string(), "stylus jump left".to_string()),
                ("ctrl+right".to_string(), "stylus jump right".to_string()),
                ("r".to_string(), STYLUS_NUMBERS.to_string()),
            ]),
        ),
        (
            TRAINING_PAGE.to_string(),
            IndexMap::from([("r".to_string(), BASE_STATS.to_string())]),
        ),
        (
            TRAINING_ROUND.to_string(),
            IndexMap::from([
                ("r".to_string(), ROUND_NUMBERS.to_string()),
                ("c".to_string(), TIME.to_string()),
                ("shift+c".to_string(), ROUND_PLACE.to_string()),
            ]),
        ),
        (
            PSS_TRADE.to_string(),
            IndexMap::from([
                ("r".to_string(), YOUR_OFFER.to_string()),
                ("shift+r".to_string(), THEIR_OFFER.to_string()),
            ]),
        ),
        (
            PSS_COLOSSEUM.to_string(),
            IndexMap::from([
                ("shift+r".to_string(), THEIR_TEAM.to_string()),
                ("c".to_string(), TIME.to_string()),
            ]),
        ),
        (
            PSS_BATTLE.to_string(),
            IndexMap::from([
                ("c".to_string(), COMMAND_TIME.to_string()),
                ("shift+c".to_string(), BATTLE_TIME.to_string()),
            ]),
        ),
        (
            FINDER.to_string(),
            IndexMap::from([
                ("j".to_string(), FINDER_PREVIOUS.to_string()),
                ("l".to_string(), FINDER_NEXT.to_string()),
                ("k".to_string(), FINDER_AGAIN.to_string()),
                ("p".to_string(), FINDER_AIM.to_string()),
                ("alt+p".to_string(), FINDER_AIM_OFF.to_string()),
                ("c".to_string(), FINDER_FACING.to_string()),
            ]),
        ),
        (
            PELAGO.to_string(),
            IndexMap::from([
                ("r".to_string(), PELAGO_BEANS.to_string()),
                ("c".to_string(), PELAGO_ISLE.to_string()),
            ]),
        ),
        (
            MANTINE_SURF.to_string(),
            IndexMap::from([
                ("j".to_string(), SURF_PREVIOUS.to_string()),
                ("l".to_string(), SURF_NEXT.to_string()),
                ("k".to_string(), SURF_PLACE.to_string()),
                ("i".to_string(), SURF_MOVES.to_string()),
                ("o".to_string(), SURF_WAVE.to_string()),
                ("r".to_string(), SURF_SCORE.to_string()),
                ("c".to_string(), SURF_PROGRESS.to_string()),
            ]),
        ),
        (
            ROLLER.to_string(),
            IndexMap::from([("r".to_string(), ROLLER_BOARD.to_string())]),
        ),
    ])
});

/// The keys a context binds: those the hook takes while its screen runs.
pub fn context_keys(contexts: &Contexts, context: Option<&str>) -> HashSet<String> {
    match context {
        None => HashSet::new(),
        Some(context) => contexts
            .get(context)
            .map(|keys| keys.keys().cloned().collect())
            .unwrap_or_default(),
    }
}
