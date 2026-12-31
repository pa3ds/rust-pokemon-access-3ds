//! Pokémon Sun and Moon: another engine, gfl2, read by ORAS's dialogue reader where the two agree
//! and by readers of its own where they do not (spike 111).
//!
//! What agrees: the ROM's text files, a message window's fields, the string buffer's and the
//! control sequences that break a message into pages. What does not: the classes' names, a
//! TextBox's fields, where the heap is, and a speaker the game names itself. Ultra Sun is read as
//! Sun is, with offsets of its own where they differ (`VersionLayout`); Moon and Ultra Moon are the
//! pairs' other versions and are taken to be laid out in RAM as theirs are. Their ROMs are their
//! pairs' file for file, the text to the byte, but the event archive (`zones.events`) and a few
//! files pa3ds does not read.

use std::collections::HashSet;
use std::sync::OnceLock;

pub const SUN: i64 = 0x0004000000164800;
pub const MOON: i64 = 0x0004000000175E00;
pub const ULTRA_SUN: i64 = 0x00040000001B5000;
pub const ULTRA_MOON: i64 = 0x00040000001B5100;
/// What each game's own data calls its version: a warp placed in one alone says which.
///
/// A dict, only looked up.
pub const VERSIONS: [(i64, i64); 4] = [(SUN, 30), (MOON, 31), (ULTRA_SUN, 32), (ULTRA_MOON, 33)];

/// Where a pair of versions keeps what Sun's readers read, where it is not where Sun keeps it.
/// The readers name text files by Sun's numbers and ask this for their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionLayout {
    /// Sun's file of system text -> this pair's, for those that moved. A `Mapping` only looked
    /// up.
    pub system_files: &'static [(i64, i64)],
    /// The story text file of the signs' words (`gametext`).
    pub sign_text: i64,
    /// The trainer table's archive, a file a trainer (`gametext`).
    pub trainers: &'static str,
    /// The trainer classes' archive, a file a class (`gametext`).
    pub classes: &'static str,
    /// A move model's flag, 1 while it is drawn (`field`).
    pub model_shown: i64,
    /// Where a move model stands now, x, y and z (`field`).
    pub model_place: i64,
    /// Where the area loaded keeps its number in the event archive (`field`).
    pub area_number: i64,
    /// The field's models' archive, model n file n (`gametext`).
    pub field_models: &'static str,
    /// The Town Map's archive, whose marks name doors (`gametext`).
    pub town_map: &'static str,
    /// The language choice's language under the cursor, the choice after it (`langselect`).
    pub chosen_language: i64,
    /// Where a Poké Mart list's `ShopDraw` keeps the item under the cursor (`shop`).
    pub shop_item: i64,
    /// Festival Plaza's zones, which the zone table gives the place of a Pokémon Center: named by
    /// the X menu's own line instead (`zones.PLAZA`). A `frozenset` only looked in.
    pub plaza: &'static [i64],
    /// A zone laid out as another is, with the other's things drawn in it still and no record of
    /// them: the other zone and those things' kinds (`field.reader.SunFieldReader._scenery`).
    pub scenery: &'static [(i64, (i64, &'static [i64]))],
    /// Where the save keeps its trainer record, `Savedata::MyStatus` (`savedata`): 0xea0 in Sun
    /// and 0xee8 in Ultra Sun, as 68 and 73 of their functions reach it.
    pub my_status: i64,
    /// Where the save keeps its event works, `Field::EventWork` (`savedata.Save`): 0x1590 in
    /// Sun and 0x15d8 in Ultra Sun, as each camera's code asks for a region's work.
    pub event_works: i64,
    /// The archive whose first file is the field's resident 'FR' pack, the zones' default cameras
    /// in it (`camera_regions.defaults`): Ultra Sun's one on, the only archive of its ROM's whose
    /// first file is one.
    pub resident: &'static str,
    /// Where the GameManager keeps its lists of the layouts drawn (`anchors`): Ultra Sun's fields
    /// from +0x54 on are 4 bytes on, a `RotomPowerManager` before them (spike 325).
    pub drawn: i64,
    /// The X menu's icons' names, each a line of system text 24 by the icon's number
    /// (`touch_targets`): Ultra Sun's has PHOTO ALBUM fourth, and SAVE a button of its own.
    pub menu_icons: [i64; 12],
    /// Where the save's `Savedata::FieldMenu` keeps the X menu's icons by their places and the
    /// word of what is new, and how far up that word's bits start (`screens.xmenu`), in each
    /// decompile.
    pub menu_save: (i64, i64, i64),
    /// Where the save's `Savedata::FieldMenu` keeps the ride on each arrow of the D-pad
    /// (`screens.ride`): Ultra Sun's +0x18, in each decompile.
    pub ride_arrows: i64,
    /// Where a battle's `BtlvUi` keeps its four HP gauges, a word a position (`anchors`).
    pub gauges: i64,
    /// Where it keeps its four trays of balls (`anchors`).
    pub balls: i64,
    /// Where the field's placement data keeps its warps', things', balls' and dropped items'
    /// actors, and how many slots each list has (`anchors`); the story's steps' (+0xb8, 32) are not
    /// read (`field`). An item a broken rock drops is an item's actor in the last list, four slots
    /// after the balls' sixteen (spike 348's sun_sharpedo_jet); Ultra Sun's 0x18 on, as its balls'
    /// are (the decompile, findings sun-objects), not seen live.
    pub actor_lists: &'static [(i64, i64)],
    /// Where the summary's `StatusFrame` keeps the Pokémon it shows (`summary`): Ultra Sun's frame
    /// has an object of 0x30 bytes before it (spike 325).
    pub status_pokemon: i64,
    /// Where the summary's `StatusFrame` keeps the page it shows (`summary`): Ultra Sun's +0xba, as
    /// each decompile's own page turns set it.
    pub status_page: i64,
    /// Where the Pokédex's first menu, `ZukanViewLaunch`, keeps its button's number, its buttons
    /// 0x4c before it (`chosen`): Ultra Sun's +0x134, as each decompile moves its cursor.
    pub dex_menu: i64,
    /// Where a battle's move list, `BattleUISkillSelectLowerDraw`, keeps its `MenuCursor`
    /// (`chosen`): 4 bytes on in Ultra Sun, as its own code updates it in each decompile.
    pub skill_cursor: i64,
    /// Bytes a Pokémon takes among the buttons of a battle's Pokémon list,
    /// `BattleUIPokeListLowerDraw` (`chosen`): Ultra Sun's 12, as each decompile steps through
    /// them.
    pub battle_plate: i64,
    /// Where a battle's action menu, `BattleUIActSelectLowerDraw`, keeps its buttons' Parts panes,
    /// a word each by the button's number, FIGHT first (`screens.battle.BattleMenus.chosen`): Ultra
    /// Sun's +0x458, as each decompile fills them from the menu's button table.
    pub act_buttons: i64,
    /// Where the Bag's process keeps its `BagFrame`, and where the frame keeps the item under the
    /// cursor and the pocket (`bag`). Sun's and Ultra Sun's alike, measured live over each
    /// (us_bag, sun_bag).
    pub bag_frame: (i64, i64, i64),
    /// The frame's number for its first pocket, Medicine, the rest in order after it: Sun's 0,
    /// Ultra Sun's 1 (sun_bag, us_bag).
    pub bag_medicine: i64,
    /// The static models (`zones.MODELS`) drawn as a spray of water in Lana's trial, where a
    /// Pokémon is: Sun's 0x87, two on Brooklet Hill's pond, and 0x8b, the totem's in its den,
    /// alone in the ROM (spike 342, sun_brooklet_hill_3). Ultra Sun's are 0x88 and 0x8c: every
    /// model of the trial's is Sun's plus one there, under the same numbers at the same places,
    /// and their files in four archives are Sun's to the byte; no movie has shown one. A
    /// `frozenset` only looked in.
    pub sprays: &'static [i64],
    /// The static models (`zones.MODELS`) drawn as what the player collects all over Alola, each
    /// under the number and flag of the thing that runs its case (`zones.COLLECTED`): in Sun
    /// Zygarde's, 0x22 its five Cores and 0x23 its 95 Cells. The field builds each one's actor
    /// with the area, its model out of the scene until the player has the Zygarde Cube and again
    /// once it is picked up (spike 342's `statics` over sun_pokefinder_tutorial and
    /// sun_zygarde_cube). Ultra Sun has Totem Stickers there instead, 0x27, and 0x10027 on four,
    /// and no Cell on the field. A `frozenset` only looked in.
    pub collected: &'static [i64],
    /// The static models (`zones.MODELS`) drawn as a sparkle on a thing of kind 3, at 13 places in
    /// Sun and 30 in Ultra Sun, Sun's at the same places: a thing that runs a case and has no name of
    /// its own is called one (`zones.Record.drawn`), and where its thing runs none (`zones.NO_CASE`),
    /// which leaves it unlisted, one is listed by itself while the game shows it, as the four in the
    /// corners of the Trainers' School's hallway in the Ultra games, each on a story step the bulletin
    /// board's mystery arms in turn (Ultra Sun's area 41, things 603 to 606;
    /// us_trainer_school_mystery). The word is the player's, of those four (2026-12-21); the others
    /// are this model's alone. A `frozenset` only looked in.
    pub sparkles: &'static [i64],
    /// The static models (`zones.MODELS`) drawn as a teleporter's panel, each with a story step on
    /// it that moves the player to another zone: Sun's 0xe7, two in the ROM and no more, at the
    /// north end of Lusamine's room in Aether Paradise, zone 0x117, and where it puts the player in
    /// her collection, zone 0x118, the other's step there putting them back. Of the models on a
    /// step nothing else is one: the rest are Lana's trial's sprays and one scene's ten models at
    /// one place (a census, sun_aether_paradise_story). Ultra Sun's 0xe9, at the same places, in
    /// its zone 0x13c and the room beyond, and once more in zone 0x153; no movie has shown one. A
    /// `frozenset` only looked in.
    pub panels: &'static [i64],
    /// The static models drawn as a spot a wild Pokémon leaps out at that stands still
    /// (`field.ambush`), each with its kind: Sun's 0x6f, in Lush Jungle, on Route 10, Poni Plains
    /// and in Vast Poni Canyon, and 0x70, on Poni Plains and in Vast Poni Canyon. Ultra Sun's are
    /// one on, at the same places.
    pub ambushes: &'static [(i64, &'static str)],
    /// Whether the Rotom Dex has the Roto Loto, which a touch on Rotom's eyes starts (`rotom`):
    /// Ultra Sun and Ultra Moon.
    pub roto_loto: bool,
    /// The zone of the Roller of Sophocles's trial (`sm.roller`): Ultra Sun's 0xf5. Sun's trial
    /// has none.
    pub roller: Option<i64>,
    /// The zone whose camera circles its middle as the player walks round it, and the pad with it
    /// (`camera_regions.circling`): Ultra Sun's Megalo Tower. Sun has none.
    pub circled: Option<i64>,
    /// Where a Festival Plaza guest, `NetApp::JoinFesta::JFModel`, keeps their move model, what
    /// they wear 0x38 on (`field.plaza`): 0x34 on in Ultra Sun, in each decompile.
    pub plaza_guest: i64,
    /// Where the Plaza's `JoinFestaFacilitiesSystem` keeps its facilities (`field.plaza`): Ultra
    /// Sun's +0x48, in each decompile.
    pub plaza_staff: i64,
    /// The number of the first facility's staff among the Plaza's models, the rest after it in order
    /// (`field.plaza`): Ultra Sun's 0x3c, in each decompile and seen live.
    pub plaza_model: i64,
}

impl VersionLayout {
    /// This pair's file of system text that Sun numbers `number`.
    pub fn system(&self, number: i64) -> i64 {
        self.system_files
            .iter()
            .find(|&&(sun, _)| sun == number)
            .map_or(number, |&(_, own)| own)
    }
}

/// Sun or Moon, as the catalog tells it from the title running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SunMoon {
    /// What the log calls it.
    pub name: String,
    /// The title ids it runs as, one a version.
    pub titles: HashSet<i64>,
    pub layout: VersionLayout,
    /// The text file of the credits' names, its own number (`sm.session`).
    pub credits: i64,
}

pub const SUN_LAYOUT: VersionLayout = VersionLayout {
    system_files: &[],
    sign_text: 21,
    trainers: "a/1/0/5",
    classes: "a/1/0/4",
    model_shown: 0x308,
    model_place: 0x3A4,
    area_number: 0x00,
    field_models: "a/1/9/6",
    town_map: "a/2/4/1",
    chosen_language: 0x12C,
    shop_item: 0xC4,
    plaza: &[0x119, 0x11A],
    my_status: 0xEA0,
    event_works: 0x1590,
    resident: "a/1/1/4",
    drawn: 0xA8,
    menu_icons: [2, 3, 4, 6, 8, 9, 5, 12, 13, 11, 10, 7],
    menu_save: (0x08, 0x04, 1),
    ride_arrows: 0x16,
    gauges: 0x52C,
    balls: 0x544,
    actor_lists: &[(0x138, 24), (0x25C, 24), (0x424, 16), (0x464, 4)],
    status_pokemon: 0x70,
    status_page: 0xB5,
    dex_menu: 0x130,
    skill_cursor: 0x1C0,
    battle_plate: 8,
    act_buttons: 0x448,
    bag_frame: (0x54, 0x64, 0x6C),
    bag_medicine: 0,
    sprays: &[0x87, 0x8B],
    collected: &[0x22, 0x23],
    sparkles: &[0x20],
    panels: &[0xE7],
    ambushes: &[(0x6F, "shaking tree"), (0x70, "shaking bush")],
    scenery: &[],
    roto_loto: false,
    roller: None,
    circled: None,
    plaza_guest: 0x170,
    plaza_staff: 0x24,
    plaza_model: 0x32,
};
/// `{file: file + (4 if file < 53 else 5) for file in range(26, 122)}`.
const ULTRA_FILES: [(i64, i64); 96] = {
    let mut files = [(0, 0); 96];
    let mut n = 0;
    while n < 96 {
        let file = 26 + n as i64;
        files[n] = (file, file + if file < 53 { 4 } else { 5 });
        n += 1;
    }
    files
};
/// Ultra Sun's, read against Sun's in its ROM and its bedroom (spike 317, 2026-11-23): every class
/// the readers find has Sun's name, and every field of each is where Sun's is but a move model's,
/// eight bytes on from +0x2f4 and twelve by its place, and the area loaded's, its number at +0x04
/// with a pointer before it, and the language choice's, its language and choice four bytes on.
/// The archives are at Sun's paths but the trainers', one on, the field's models' at `a/2/0/0`
/// (whose 316 models with a name keep Sun's numbers) and the Town Map's at `a/2/4/5`, where Sun's
/// paths hold others. System text files from 36 on (the level's 21 is Sun's) are four or five on,
/// the item names' 36 at 40, the language choice's 51 at 55, the characters' 58 at 63, Sun's
/// lines with more in their gaps and after them, and the place names' 67 at 72; a Mart's list
/// keeps its item at `ShopDraw` +0xc4, as Sun's does. Its decompile against Sun's (spike 325,
/// 2026-11-29): the GameManager 4 bytes on from +0x54, a battle's gauges 0x1c on, and the
/// placement data's lists 8 on from the steps and 0x18 on from the props, its things' list 28
/// slots.
pub const ULTRA_LAYOUT: VersionLayout = VersionLayout {
    system_files: &ULTRA_FILES,
    sign_text: 23,
    trainers: "a/1/0/6",
    classes: "a/1/0/5",
    model_shown: 0x310,
    model_place: 0x3B0,
    area_number: 0x04,
    field_models: "a/2/0/0",
    town_map: "a/2/4/5",
    chosen_language: 0x130,
    shop_item: 0xC4,
    plaza: &[0x13E, 0x13F],
    my_status: 0xEE8,
    event_works: 0x15D8,
    resident: "a/1/1/5",
    drawn: 0xAC,
    menu_icons: [2, 3, 4, 16, 8, 9, 5, 12, 13, 11, 10, 7],
    menu_save: (0x0C, 0x30, 0),
    ride_arrows: 0x18,
    gauges: 0x548,
    balls: 0x560,
    actor_lists: &[(0x140, 24), (0x264, 28), (0x43C, 16), (0x47C, 4)],
    status_pokemon: 0x74,
    status_page: 0xBA,
    dex_menu: 0x134,
    skill_cursor: 0x1C4,
    battle_plate: 12,
    act_buttons: 0x458,
    bag_frame: (0x54, 0x64, 0x6C),
    bag_medicine: 1,
    sprays: &[0x88, 0x8C],
    collected: &[0x27, 0x10027],
    sparkles: &[0x20],
    panels: &[0xE9],
    ambushes: &[(0x70, "shaking tree"), (0x71, "shaking bush")],
    scenery: &[(0xDE, (0xDC, &[0x40, 0x2B, 0x29]))],
    roto_loto: true,
    roller: Some(0xF5),
    circled: Some(0x144),
    plaza_guest: 0x1A4,
    plaza_staff: 0x48,
    plaza_model: 0x3C,
};

/// `GAME`: a function, since a `String` and a `HashSet` cannot be built in a constant.
pub fn game() -> &'static SunMoon {
    static GAME: OnceLock<SunMoon> = OnceLock::new();
    GAME.get_or_init(|| SunMoon {
        name: "Sun and Moon".into(),
        titles: HashSet::from([SUN, MOON]),
        layout: SUN_LAYOUT,
        credits: 91,
    })
}

/// Read as Sun, the same engine a year on, through its own `VersionLayout`. Ultra Moon is taken
/// to be laid out as Ultra Sun, as Moon is as Sun: neither's RAM has been measured.
///
/// `ULTRA`: a function for the same reason as [`game`].
pub fn ultra() -> &'static SunMoon {
    static ULTRA: OnceLock<SunMoon> = OnceLock::new();
    ULTRA.get_or_init(|| SunMoon {
        name: "Ultra Sun and Ultra Moon".into(),
        titles: HashSet::from([ULTRA_SUN, ULTRA_MOON]),
        layout: ULTRA_LAYOUT,
        credits: 96,
    })
}

/// The last species a Pokémon record of either pair may hold, the Ultra games' (`pokemon.parse`):
/// Sun's ends at 802, and a battle's reader bounded by it read Poipole as no Pokémon.
pub const SPECIES_MAX: i64 = 809;

/// The layout of the versions a ROM or a process of `title` is: Sun's for any not Ultra.
pub fn layout_of(title: i64) -> VersionLayout {
    if ultra().titles.contains(&title) {
        ULTRA_LAYOUT
    } else {
        SUN_LAYOUT
    }
}

pub mod apps;
pub mod field;
pub mod finder;
pub mod heaps;
pub mod lyt;
pub mod msgwin;
pub mod profile;
pub mod rom;
pub mod screens;
pub mod session;
pub mod talk;

pub mod savedata;

pub mod anchors;
pub mod images;
pub mod pelago;
pub mod touch_targets;

pub mod refresh;
pub mod roller;
pub mod rotom;
pub mod surf;
