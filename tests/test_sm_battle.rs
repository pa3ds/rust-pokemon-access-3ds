//! Sun's battle HP reader, against what sun_9.ctm showed (spike 124): Hau's Popplio against
//! Rowlet, the HP box one layout with a panel a side, names and numbers as TextBoxes, and a
//! `btl::BtlvGaugeBase` a panel.

use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_battle::{Made, record_formed, record_of, record_with};
use crate::core::rtti::ClassNames;
use crate::games::common::battle::{GAUGE_RECORD, MAX_ASKS, RECORD_PARAM};
use crate::games::common::screen::ScreenText;
use crate::games::common::{lyt, pokemon};
use crate::games::sm::lyt::SHAPE;
use crate::games::sm::screens::battle as hp;
use crate::games::sm::screens::battle::{SunBattleReader, SunOpponentsParty};

const BOX: i64 = 0x30330000;
const MINE: i64 = BOX + 0x1000;
const THEIRS: i64 = BOX + 0x2000;
const GAUGES: i64 = 0x30680000;
const RECORDS: i64 = 0x30002000;
const PARAMS: i64 = 0x3002E000;
/// The TextBoxes of a panel, as `screen` numbers them.
const NAME: i64 = 1;
const LEVEL: i64 = 2;
const CURRENT: i64 = 3;
const SLASH: i64 = 4;
const MAXIMUM: i64 = 5;
/// The maximum HP as the box draws it, in fullwidth digits.
const FULLWIDTH_22: &str = "\u{ff12}\u{ff12}";

struct Battle {
    memory: Arc<FakeMemory>,
    gauge_class: i64,
    param_class: i64,
    fake: FakeLayouts,
    root: i64,
    reader: SunBattleReader,
    mine: i64,
    theirs: i64,
}

impl Battle {
    fn new() -> Battle {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let gauge_class = classes.add(hp::GAUGE_CLASS);
        let param_class = classes.add(pokemon::PARAM_CLASS);
        let fake = FakeLayouts::with_shape(&memory, &classes, SHAPE);
        let (work, root) = fake.screen_with(BOX, true, false);
        fake.project(work, 400.0);
        for panel in [MINE, THEIRS] {
            fake.pane(panel, root);
        }
        fake.track().unwrap();
        let names = Arc::new(ClassNames::new(memory.clone(), CODE));
        let reader = SunBattleReader::new(
            memory.clone(),
            names,
            fake.layouts.clone(),
            IndexMap::new(),
            " ",
        );
        let mut battle = Battle {
            memory,
            gauge_class,
            param_class,
            fake,
            root,
            reader,
            mine: 0,
            theirs: 0,
        };
        let rowlet = battle.pokemon(0, "Rowlet", pokemon::FEMALE, 22);
        battle.mine = battle.gauge(0, MINE, rowlet, 22);
        let popplio = battle.pokemon(1, "Popplio", pokemon::MALE, 20);
        battle.theirs = battle.gauge(1, THEIRS, popplio, 20);
        battle
            .reader
            .track([battle.mine, battle.theirs], false)
            .unwrap();
        battle
    }

    /// A battle record holding a PokemonParam and its maximum HP. Returns the record.
    fn pokemon(&self, index: i64, nickname: &str, gender: i64, maximum: i64) -> i64 {
        let (param, battle_record) = (PARAMS + index * 0x200, RECORDS + index * 0x320);
        self.memory
            .u32(param, &[self.param_class, param + pokemon::RECORD_IN_PARAM]);
        self.memory.write(
            param + pokemon::RECORD_IN_PARAM,
            &record_of(nickname, gender, 722),
        );
        self.memory.u32(battle_record + RECORD_PARAM, &[param]);
        self.memory.write(
            battle_record + hp::RECORD_MAX_HP,
            &(maximum as u16).to_le_bytes(),
        );
        battle_record
    }

    fn gauge(&self, index: i64, panel: i64, battle_record: i64, shown: i64) -> i64 {
        let gauge = GAUGES + index * 0x100;
        self.memory.u32(gauge, &[self.gauge_class]);
        self.memory.u32(gauge + GAUGE_RECORD, &[battle_record]);
        self.memory.u32(gauge + hp::GAUGE_PANEL, &[panel, index]);
        self.counting(gauge, shown, shown);
        gauge
    }

    fn counting(&self, gauge: i64, shown: i64, target: i64) {
        self.memory
            .u32(gauge + hp::GAUGE_SHOWN_HP, &[shown, target]);
    }

    fn heard(&mut self, pieces: &[ScreenText]) -> Vec<String> {
        self.fake.layouts.refresh();
        self.reader
            .poll(pieces)
            .unwrap()
            .into_iter()
            .map(|side| side.text)
            .collect()
    }
}

const TRAYS: i64 = 0x30700000;

/// Hau's tray in Iki Town queued two balls and revealed them one at a time, and two polls
/// before the second said "1" (sun_iki_town_festival_2): the queue tells both at once, in the
/// order the tray shuffled them. The player's tray is not counted, nor a tray not shown.
#[test]
fn test_a_trainer_s_party_is_the_balls_its_tray_queues_once_they_hold() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let ball_class = classes.add(hp::BALL_CLASS);
    let fake = FakeLayouts::with_shape(&memory, &classes, SHAPE);
    let (work, root) = fake.screen_with(BOX, true, false);
    fake.project(work, 400.0);
    let mut reader = SunOpponentsParty::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        fake.layouts.clone(),
    );
    let queues: [[i64; 6]; 2] = [[4, 1, 0, -1, -1, -1], [3, 0, -1, -1, -1, -1]];
    for (side, (tray, queue)) in [BOX + 0x1000, BOX + 0x2000]
        .into_iter()
        .zip(queues)
        .enumerate()
    {
        let side = side as i64;
        fake.pane(tray, root);
        memory.u32(TRAYS + side * 0x80, &[ball_class]);
        memory.u32(TRAYS + side * 0x80 + hp::BALL_TRAY, &[tray]);
        memory.u32(TRAYS + side * 0x80 + hp::BALL_SIDE, &[side]);
        for (i, ball) in queue.into_iter().enumerate() {
            memory.u32(
                TRAYS + side * 0x80 + hp::BALL_QUEUE + 4 * i as i64,
                &[ball & 0xFFFFFFFF],
            );
        }
    }
    fake.track().unwrap();
    reader.track([TRAYS, TRAYS + 0x80], false).unwrap();
    assert_eq!(reader.count().unwrap(), Some(2));
    assert_eq!(reader.poll().unwrap(), None);
    reader.begin();
    reader.paged();
    let polled: Vec<Option<i64>> = (0..3).map(|_| reader.poll().unwrap()).collect();
    assert_eq!(polled, [None, Some(2), None]);
    fake.visible(BOX + 0x2000, false);
    fake.layouts.refresh();
    assert_eq!(reader.count().unwrap(), None);
}

fn piece(r#box: i64, text: &str, panel: i64, row: f64, left: f64, root: i64) -> ScreenText {
    ScreenText {
        left,
        right: left + 20.0,
        row,
        glyph: 12.0,
        top: true,
        root,
        panel,
        parent: panel,
        ..ScreenText::new(r#box, text, false)
    }
}

/// `screen(battle)`: the player's 22 of 22 at level 5 and the enemy's level 5.
fn screen(battle: &Battle) -> Vec<ScreenText> {
    screen_with(battle, "22", FULLWIDTH_22, "5", "5")
}

/// `screen(battle, theirs=theirs)`.
fn screen_of(battle: &Battle, theirs: &str) -> Vec<ScreenText> {
    let mut pieces = screen(battle);
    for piece in &mut pieces {
        if piece.r#box == 10 + NAME {
            piece.text = theirs.to_string();
        }
    }
    pieces
}

/// The box as sun_9 drew it: the name and level on one row, the HP on another with the
/// layout file's "/", the maximum in fullwidth digits; the enemy's panel with the name and level
/// alone.
fn screen_with(
    battle: &Battle,
    mine: &str,
    maximum: &str,
    my_level: &str,
    their_level: &str,
) -> Vec<ScreenText> {
    let root = battle.root;
    vec![
        piece(NAME, "Rowlet", MINE, -85.0, -157.0, root),
        piece(LEVEL, my_level, MINE, -86.0, -93.0, root),
        piece(CURRENT, mine, MINE, -105.0, -168.0, root),
        piece(SLASH, "/", MINE, -105.0, -164.0, root),
        piece(MAXIMUM, maximum, MINE, -105.0, -160.0, root),
        piece(10 + NAME, "Popplio", THEIRS, 108.0, 106.0, root),
        piece(10 + LEVEL, their_level, THEIRS, 107.0, 170.0, root),
    ]
}

fn settle(battle: &mut Battle, pieces: &[ScreenText]) -> Vec<String> {
    battle.heard(pieces);
    battle.heard(pieces)
}

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

/// The player's numbers, the enemy's share of its HP, and the gender from the record, since
/// the game draws it as a picture.
#[test]
fn test_each_side_is_said_from_its_panel_with_the_sign_of_the_pokemon_its_gauge_shows() {
    let mut battle = Battle::new();
    let pieces = screen(&battle);
    assert_eq!(
        settle(&mut battle, &pieces),
        strings(&["Rowlet♀ L5 22/22", "Popplio♂ L5 100%"])
    );
}

/// R and Shift+R say the form the battle draws and never names, by the game's own name for it,
/// a name that holds the side's whole in its place; the side said as it changes says none.
#[test]
fn test_the_keys_say_a_side_with_the_form_the_game_draws_it_in() {
    let mut battle = Battle::new();
    battle.reader = SunBattleReader::new(
        battle.memory.clone(),
        Arc::new(ClassNames::new(battle.memory.clone(), CODE)),
        battle.fake.layouts.clone(),
        IndexMap::from([
            ((722, 1), "Alola Form".to_string()),
            ((722, 2), "Mega Popplio".to_string()),
        ]),
        " ",
    );
    battle
        .reader
        .track([battle.mine, battle.theirs], false)
        .unwrap();
    battle.memory.write(
        PARAMS + pokemon::RECORD_IN_PARAM,
        &record_formed("Rowlet", pokemon::FEMALE, 722, 1),
    );
    battle.memory.write(
        PARAMS + 0x200 + pokemon::RECORD_IN_PARAM,
        &record_formed("Popplio", pokemon::MALE, 722, 2),
    );
    let pieces = screen(&battle);
    battle.fake.layouts.refresh();
    battle.reader.poll(&pieces).unwrap();
    let sides = battle.reader.poll(&pieces).unwrap();
    assert_eq!(
        sides.iter().map(|side| &side.text).collect::<Vec<_>>(),
        ["Rowlet♀ L5 22/22", "Popplio♂ L5 100%"]
    );
    assert_eq!(
        sides
            .iter()
            .map(|side| side.asked.as_deref())
            .collect::<Vec<_>>(),
        [
            Some("Alola Form Rowlet♀ L5 22/22"),
            Some("Mega Popplio♂ L5 100%")
        ]
    );
}

/// Necrozma was still "Dusk Mane Necrozma" on R after its Ultra Burst, its record read once a battle
/// (us_ultra_burst), and a shiny one is said so.
#[test]
fn test_a_form_changed_in_battle_reaches_the_keys_at_once_and_is_said_by_nothing() {
    let mut battle = Battle::new();
    battle.reader = SunBattleReader::new(
        battle.memory.clone(),
        Arc::new(ClassNames::new(battle.memory.clone(), CODE)),
        battle.fake.layouts.clone(),
        IndexMap::from([
            ((800, 1), "Dusk Mane".to_string()),
            ((800, 3), "Ultra Popplio".to_string()),
        ]),
        " ",
    );
    battle
        .reader
        .track([battle.mine, battle.theirs], false)
        .unwrap();
    let at = PARAMS + 0x200 + pokemon::RECORD_IN_PARAM;
    let shiny = |form| {
        let made = Made {
            species: 800,
            form,
            shiny: true,
            ..Made::default()
        };
        record_with("Popplio", 2, made)
    };
    battle.memory.write(at, &shiny(1));
    battle.fake.layouts.refresh();
    battle.reader.poll(&screen(&battle)).unwrap();
    let sides = battle.reader.poll(&screen(&battle)).unwrap();
    assert_eq!(
        sides
            .iter()
            .map(|side| side.asked.as_deref())
            .collect::<Vec<_>>(),
        [None, Some("Shiny Dusk Mane Popplio L5 100%")]
    );
    battle.memory.write(at, &shiny(3));
    battle.fake.layouts.refresh();
    let sides = battle.reader.poll(&screen(&battle)).unwrap();
    assert_eq!(
        sides
            .iter()
            .map(|side| (side.text.as_str(), side.asked.as_deref(), side.quiet))
            .collect::<Vec<_>>(),
        [("Popplio L5 100%", Some("Shiny Ultra Popplio L5 100%"), true)]
    );
    assert_eq!(battle.reader.poll(&screen(&battle)).unwrap(), []);
}

/// The reader reads the Ultra games' battles too, and a record of Poipole's species, 803, was
/// no Pokémon to it while Sun's last, 802, bounded the record: its side went unsaid.
#[test]
fn test_an_ultra_games_species_past_suns_last_is_read() {
    let mut battle = Battle::new();
    battle.memory.write(
        PARAMS + 0x200 + pokemon::RECORD_IN_PARAM,
        &record_of("Popplio", pokemon::MALE, 803),
    );
    let pieces = screen(&battle);
    assert_eq!(
        settle(&mut battle, &pieces),
        strings(&["Rowlet♀ L5 22/22", "Popplio♂ L5 100%"])
    );
}

/// Dart's record failed its checksum on the poll its box was first drawn, and was never read
/// again: the player's side went unsaid the whole battle (us_iki_town_and_mahalo_trail).
#[test]
fn test_a_record_read_torn_is_read_again() {
    let mut battle = Battle::new();
    let whole = record_of("Rowlet", pokemon::FEMALE, 722);
    let at = PARAMS + pokemon::RECORD_IN_PARAM;
    let mut torn = whole[..8].to_vec();
    torn.resize(whole.len(), 0);
    battle.memory.write(at, &torn);
    let pieces = screen(&battle);
    assert_eq!(settle(&mut battle, &pieces), strings(&["Popplio♂ L5 100%"]));
    battle.memory.write(at, &whole);
    let pieces = screen(&battle);
    assert_eq!(settle(&mut battle, &pieces), strings(&["Rowlet♀ L5 22/22"]));
}

/// The story names Nihilego "???" in the Aether Foundation's battle, its panel's name with no
/// letter or digit in it, and its side went unsaid: the HP key said "no battle", where the bar
/// was drawn (sun_aether_foundation_nihilego_encounter).
#[test]
fn test_a_name_with_no_letter_in_it_is_a_side_s_name() {
    let mut battle = Battle::new();
    battle.memory.write(
        PARAMS + 0x200 + pokemon::RECORD_IN_PARAM,
        &record_of("???", 2, 793),
    );
    let pieces = screen_of(&battle, "???");
    assert_eq!(
        settle(&mut battle, &pieces),
        strings(&["Rowlet♀ L5 22/22", "??? L5 100%"])
    );
}

/// A gauge's +0x24 is its position, 0 to 3, the enemy's side odd: a wild battle builds one at 3
/// for the ally an SOS call brings, which was taken for the player's (spike 325).
#[test]
fn test_a_gauge_at_an_odd_position_is_the_enemy_s() {
    let mut battle = Battle::new();
    battle.memory.u32(battle.theirs + hp::GAUGE_POSITION, &[3]);
    let pieces = screen(&battle);
    assert_eq!(
        settle(&mut battle, &pieces),
        strings(&["Rowlet♀ L5 22/22", "Popplio♂ L5 100%"])
    );
}

/// Leafage took Popplio from 20 HP to 12 a point or two a poll (spike 124). Its fill drew
/// 65.2 of 104.8, which is 62%: the fill keeps a sliver at 0 HP, so the HP is what is said.
#[test]
fn test_the_enemy_is_said_as_a_percentage_once_its_gauge_has_counted_down() {
    let mut battle = Battle::new();
    let pieces = screen(&battle);
    settle(&mut battle, &pieces);
    battle.counting(battle.theirs, 16, 12);
    assert_eq!(settle(&mut battle, &pieces), strings(&[]));
    battle.counting(battle.theirs, 12, 12);
    assert_eq!(settle(&mut battle, &pieces), strings(&["Popplio♂ L5 60%"]));
    battle.counting(battle.theirs, 0, 0);
    assert_eq!(settle(&mut battle, &pieces), strings(&["Popplio♂ L5 0%"]));
}

/// The whole gauge hides through each attack and comes back; a side is said again only when
/// its reading has changed.
#[test]
fn test_a_side_is_not_said_again_when_its_gauge_comes_back_from_an_attacks_animation() {
    let mut battle = Battle::new();
    let pieces = screen(&battle);
    settle(&mut battle, &pieces);
    assert_eq!(battle.heard(&[]), strings(&[]));
    assert_eq!(settle(&mut battle, &pieces), strings(&[]));
    battle.reader.track([], false).unwrap();
    battle.heard(&[]);
    battle
        .reader
        .track([battle.mine, battle.theirs], false)
        .unwrap();
    assert_eq!(
        settle(&mut battle, &pieces),
        strings(&["Rowlet♀ L5 22/22", "Popplio♂ L5 100%"])
    );
}

#[test]
fn test_the_players_hp_is_said_once_the_count_has_held_for_a_poll() {
    let mut battle = Battle::new();
    let pieces = screen(&battle);
    settle(&mut battle, &pieces);
    battle.counting(battle.mine, 18, 18);
    let hurt = screen_with(&battle, "18", FULLWIDTH_22, "5", "5");
    assert_eq!(battle.heard(&hurt), strings(&[]));
    assert_eq!(battle.heard(&hurt), strings(&["Rowlet♀ L5 18/22"]));
}

/// A Z-Move took the box a fifth of a second after Venoshock's count ended, and Neptune's HP
/// was said after the Z-Move or not at all (sun_aether_foundation_nihilego_encounter).
#[test]
fn test_a_reading_held_a_poll_short_is_said_as_the_box_goes() {
    let mut battle = Battle::new();
    let full = screen(&battle);
    settle(&mut battle, &full);
    battle.counting(battle.mine, 18, 18);
    let hurt = screen_with(&battle, "18", FULLWIDTH_22, "5", "5");
    assert_eq!(battle.heard(&hurt), strings(&[]));
    assert_eq!(battle.heard(&[]), strings(&["Rowlet♀ L5 18/22"]));
    assert_eq!(settle(&mut battle, &hurt), strings(&[]));
}

/// The box's digits are read before the gauge: Rain's still read 83 as its gauge came to 65,
/// and a Z-Move took the box before another poll (us_episode_rr_vs_giovani).
#[test]
fn test_a_count_that_ends_as_the_box_is_read_is_said_where_it_ended() {
    let mut battle = Battle::new();
    let full = screen(&battle);
    settle(&mut battle, &full);
    battle.counting(battle.mine, 18, 18);
    let late = screen_with(&battle, "19", FULLWIDTH_22, "5", "5");
    assert_eq!(battle.heard(&late), strings(&[]));
    assert_eq!(battle.heard(&[]), strings(&["Rowlet♀ L5 18/22"]));
}

/// Screen text said "Rowlet 5 22 22" and each step of the count.
#[test]
fn test_the_box_is_the_battle_readers_while_a_gauge_shows_its_panel() {
    let mut battle = Battle::new();
    let pieces = screen(&battle);
    assert!(!battle.reader.owns(&pieces[0]));
    battle.heard(&pieces);
    assert!(pieces.iter().all(|p| battle.reader.owns(p)));
    let other = piece(20, "HP", BOX + 0x3000, 50.0, 0.0, battle.root);
    assert!(!battle.reader.owns(&other));
}

/// Kukui's catching tutorial: a list cursor stood over Rockruff's box before any sweep had
/// found its gauge, and "Rockruff7" was said. Outside a battle such a panel is not the
/// reader's: a menu's row can be laid out as one.
#[test]
fn test_the_box_is_the_battle_readers_in_a_battle_before_its_gauge_is_found() {
    let mut battle = Battle::new();
    battle.reader.track([], false).unwrap();
    let pieces = screen(&battle);
    battle.fake.layouts.refresh();
    battle.reader.poll(&pieces).unwrap();
    assert!(!battle.reader.owns(&pieces[0]));
    battle.reader.poll_battling(&pieces, true).unwrap();
    assert!(pieces.iter().all(|p| battle.reader.owns(p)));
}

/// Lass Madison's battle on Route 1: "hedwig/29, 829" was said as screen text as it opened,
/// the player's box out of its rows, three seconds before a sweep found the gauges
/// (sun_hidden_item_and_trainer_battle's recording). A panel of anything else is not taken.
#[test]
fn test_the_box_is_the_battle_readers_before_its_gauge_is_found_however_its_words_stand() {
    let mut battle = Battle::new();
    battle.reader.track([], false).unwrap();
    let root = battle.root;
    let maximum: String = [
        char::from_u32(0xFF12).unwrap(),
        char::from_u32(0xFF19).unwrap(),
    ]
    .into_iter()
    .collect();
    let jumbled = vec![
        piece(NAME, "hedwig", MINE, 0.0, 0.0, root),
        piece(LEVEL, "8", MINE, 0.0, 30.0, root),
        piece(CURRENT, "29", MINE, 0.0, 31.0, root),
        piece(SLASH, "/", MINE, 0.0, 20.0, root),
        piece(MAXIMUM, &maximum, MINE, 0.0, 25.0, root),
    ];
    let other = piece(20, "Wingull's Keen Eye", BOX + 0x3000, 50.0, 0.0, root);
    battle.fake.layouts.refresh();
    let mut on_screen = jumbled.clone();
    on_screen.push(other.clone());
    battle.reader.poll_battling(&on_screen, true).unwrap();
    assert!(jumbled.iter().all(|p| battle.reader.owns(p)));
    assert!(!battle.reader.owns(&other));
}

#[test]
fn test_a_sweep_is_asked_for_while_the_players_panel_has_no_gauge() {
    let mut battle = Battle::new();
    battle.reader.track([], false).unwrap();
    let pieces = screen(&battle);
    assert_eq!(battle.heard(&pieces), strings(&[]));
    assert!(battle.reader.sweep_wanted());
    assert!(!battle.reader.sweep_wanted());
    // Asked again every REASK polls, MAX_ASKS times, then no more: a gauge no sweep can find must
    // not cost a whole walk a second for the rest of the battle.
    let asks: i64 = (0..100)
        .map(|_| i64::from(battle.reader.sweep_wanted()))
        .sum();
    assert_eq!(asks, MAX_ASKS - 1);
    battle
        .reader
        .track([battle.mine, battle.theirs], false)
        .unwrap();
    assert_eq!(
        settle(&mut battle, &pieces),
        strings(&["Rowlet♀ L5 22/22", "Popplio♂ L5 100%"])
    );
    assert!(!battle.reader.sweep_wanted());
}

/// Through the intro the enemy's panel read as shown, its gauge full, while the screen showed
/// no box: its name carried `UNPLACED` until the box came on after Rowlet was sent out.
#[test]
fn test_a_side_is_not_said_before_its_box_is_first_drawn() {
    let mut battle = Battle::new();
    let name = 10 + NAME;
    battle
        .memory
        .write(name + SHAPE.flags, &[(hp::UNPLACED | lyt::VISIBLE) as u8]);
    let pieces = screen(&battle);
    assert_eq!(settle(&mut battle, &pieces), strings(&["Rowlet♀ L5 22/22"]));
    battle
        .memory
        .write(name + SHAPE.flags, &[lyt::VISIBLE as u8]);
    assert_eq!(settle(&mut battle, &pieces), strings(&["Popplio♂ L5 100%"]));
}
