//! What Sun's bottom screen offers touch mode, from the buttons the game itself answers taps by.
//!
//! Every screen of Sun's is a view on the GameManager's list (`sm.anchors`), and a view with
//! buttons keeps an `app::tool::ButtonManager`, whose buttons each name their picture and their
//! touch area (spike 360, in both decompiles and live in Sun and Ultra Sun). So a button is known
//! by the game's own list, where gen 6's are found by the touch areas drawn
//! (`common.touch_targets`):
//!
//! ```text
//! view       +0x10 -> its ButtonManager, or 0    +0x2d u8 takes input    +0x40 -> the view it
//!            hangs from    +0x6c u8 visible    +0x6d u8 modal    +0x6e u8 input goes on past it
//! manager    +0x10 -> its buttons, a pointer each    +0x18 u32 how many
//!            +0x24 u8 locked    +0x25 u8 takes input
//! button     +0x08 -> its LytWk, whose +0x04 is its layout's work    +0x0c -> its picture
//!            +0x10 -> its touch area, an nw::lyt::Bounding    +0x39 u8 active, 0 where it is
//!            greyed    +0x61 u8 takes input
//! ```
//!
//! Input goes to the views hanging from a view and then to it, and past a modal one no further
//! (`UIView::Update`, `DoInputAction`): +0x6e is 0 both for a view it never reached and for the
//! modal one that kept it, as the Festival Plaza's player lists are.
//!
//! A tap reaches a button when every one of those says so and its touch area is drawn, its middle
//! on the screen: over the field, the Festival Plaza, Poké Pelago and Pokémon Refresh that left
//! exactly the buttons to be seen. One greyed is offered said so, "Confirm unavailable" for an isle
//! there are too few Pokémon to develop; the arrows to the isles either side, where there are none,
//! take no input either and draw nothing. Where two lie one over the other the smaller is tapped:
//! the Rotom Dex's map reaches under Rotom's face.
//!
//! A list in such a view is a view of its own hanging from it, and its rows are buttons of the
//! list's:
//!
//! ```text
//! list       (`screens.lists`)    +0x58 f32 its left, +0x5c right, +0x60 top, +0x64 bottom, from
//!            the screen's middle, y up    +0x68 f32 the most rows it scrolls    +0x78 -> its
//!            ButtonManager    +0xcd u8 takes input
//! ```
//!
//! The Berries to plant on Isle Aplenny are one, and no button of the game's walks it. A row is
//! offered while its middle is on the list, the help beside it named with it, and above and below
//! them a slide that turns the list most of a page, while there are more that way: five rows on
//! screen, three or four turned. It ends standing still, as the game lets a list run on that is let
//! go of moving.
//!
//! The X menu's icons change places as one is dragged onto another (`App::FieldMenu::MenuDraw`,
//! both decompiles; Ultra Sun live): pressed still for ten frames an icon lifts, and let go on
//! another the two swap, or anywhere else it goes back. While one is carried the manager takes no
//! input and the icons' words are hidden, so each is named by the game's text; a strip down the edge
//! of the screen turns the page, where the page's arrow takes a carried icon.
//!
//! ```text
//! view       +0xad u8 the icon carried    +0xcc u8 whether one is
//! ```
//!
//! A button is called by the words on it; or else by the game's own word for what it opens; or else
//! by pa3ds's own, of its view's class and its pane, `button-LowerUIDraw-PageCursor_L`, or of its
//! pane alone (`pictures.pane_words`).
//!
//! Bound by:
//! - ADR-0009: targets, and a drag, only on the screens that need one (`OFFERED`): the rest are
//!   worked with the game's buttons; and a button the game greys is offered, said unavailable.
//! - ADR-0035: every read is to the byte, and only where Sun keeps its objects.
//! - ADR-0036: a picture the game never names is said in a word of pa3ds's own, out of a data file.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u16, u32};
use crate::core::memory::Memory;
use crate::core::rtti::{ClassNames, demangle};
use crate::core::words::{current, own};
use crate::games::common::layout::Layouts;
use crate::games::common::pictures::{EMPTY, PANE, UNAVAILABLE, pane_words};
use crate::games::common::pokemon;
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::{distinct, in_rows, join};
use crate::games::common::touch::{HEIGHT, OnScreen, Target, WIDTH, in_order};
use crate::games::common::touch_targets::drawn_middle;
use crate::games::sm::pelago::Line;
use crate::games::sm::rotom::{self, RotomEyes};
use crate::games::sm::screens::lists::{LIST_HEIGHT, LIST_SCROLL, LIST_VIEW, VIEW_LIST};
use crate::games::sm::screens::ride::{self, Rides};
use crate::games::sm::screens::xmenu::MenuMarks;
use crate::games::sm::{SPECIES_MAX, pelago};
use crate::py::{self, Result};

pub const VIEW_MANAGER: i64 = 0x10;
pub const VIEW_INPUT: i64 = 0x2D;
pub const VIEW_PARENT: i64 = 0x40;
pub const VIEW_VISIBLE: i64 = 0x6C;
pub const VIEW_MODAL: i64 = 0x6D;
pub const VIEW_PASSES: i64 = 0x6E;
pub const MANAGER_BUTTONS: i64 = 0x10;
pub const MANAGER_COUNT: i64 = 0x18;
pub const MANAGER_LOCKED: i64 = 0x24;
pub const MANAGER_INPUT: i64 = 0x25;
pub const BUTTON_LYTWK: i64 = 0x08;
pub const BUTTON_PICTURE: i64 = 0x0C;
pub const BUTTON_AREA: i64 = 0x10;
pub const BUTTON_ACTIVE: i64 = 0x39;
pub const BUTTON_INPUT: i64 = 0x61;
pub const LYTWK_WORK: i64 = 0x04;
pub const LIST_LEFT: i64 = 0x58;
pub const LIST_RIGHT: i64 = 0x5C;
pub const LIST_UPPER: i64 = 0x60;
pub const LIST_LOWER: i64 = 0x64;
pub const LIST_MOST: i64 = 0x68;
pub const LIST_MANAGER: i64 = 0x78;
pub const LIST_INPUT: i64 = 0xCD;
/// More buttons than one view has: a count past it is not a count.
pub const MOST_BUTTONS: i64 = 64;

/// The Rotom Dex under the field.
pub const MENU: &str = "App::FieldMenu::MenuBase";
/// The X menu.
pub const MENU_ICONS: &str = "App::FieldMenu::MenuDraw";
/// The views touch mode offers the buttons of, by how their class starts: the Rotom Dex under the
/// field, the X menu, whose icons are dragged, the Ride Pager's list (`screens.ride`), the Festival
/// Plaza's bottom screen with its lists and profiles, Poké Pelago, Pokémon Refresh with its choice
/// of Pokémon, and the bottom screen of a battle won, whose one button, Care, opens Refresh after
/// it. But for the X menu and the Ride Pager none has a cursor, and most of their buttons no key: B
/// leaves neither Poké Pelago nor that choice.
pub const OFFERED: [&str; 10] = [
    MENU,
    MENU_ICONS,
    ride::VIEW,
    "NetApp::JoinFestaSubScreen::",
    "NetAppLib::JoinFestaUI::",
    "NetApp::JoinFestaProfile::",
    "App::Resort::",
    "App::Kawaigari::",
    "App::PokeParure::",
    "btl::app::BattleUIBGLowerDraw",
];
/// The window over one of those that tells of it a page at a time, its first time or from its
/// help: the buttons close it and turn its pages, as B, L and R do.
pub const TOLD: &str = "app::tool::InfoWindowBookType";
/// Its like with one page and no button, a Berry's description in Poké Pelago: modal while it is
/// open, and closed by a tap anywhere, A or B.
pub const SHEET: &str = "app::tool::InfoWindowSheetType";
/// The game's own word for what a button that is a picture opens, a file and line of its system
/// text, by its view's class, or any's, and its picture's pane.
pub const WORDS: [((&str, &str), (i64, i64)); 9] = [
    (("MenuBase", "Bound_00"), (36, 442)), // Town Map
    (("MenuBase", "Bound_07"), (24, 3)),   // POKÉDEX
    (("JoinFestaSubScreenMainLowerView", "ModeTub_02"), (24, 2)), // POKÉMON
    (("JoinFestaSubScreenMainLowerView", "ModeTub_03"), (24, 4)), // BAG
    (("LowerUIDraw", "HomeButton"), (76, 35)), // Raft Hut
    (
        ("JoinFestaPlayerListSelectLowerViewBase", "Parts_00"),
        (43, 143),
    ), // Back
    (("JoinFestaProfileLowerView", "Parts_00"), (43, 143)), // Back
    (("KawaigariUIManager", "CareButton"), (12, 90)), // Care
    (("", "BackButton"), (43, 143)),       // Back
];
/// Rotom's face, which says where to go next when tapped.
pub const ROTOM: (&str, &str) = ("MenuBase", "Bound_08");
/// Rotom's eyes and the edges of its face, which only make it wince but where its eyes ask for a
/// touch (`rotom`), the Festival Plaza's news, where a tap does nothing, and the X menu's marks of
/// its pages, which its arrows turn.
pub const LEFT_OUT: [(&str, &str); 9] = [
    ("MenuBase", "Bound_01"),
    ("MenuBase", "Bound_02"),
    ("MenuBase", "Bound_03"),
    ("MenuBase", "Bound_04"),
    ("MenuBase", "Bound_05"),
    ("MenuBase", "Bound_06"),
    ("JoinFestaSubScreenMainLowerView", "TextBox_00"),
    ("MenuDraw", "PageButton_00"),
    ("MenuDraw", "PageButton_01"),
];
// The X menu's icons' panes, by the icon's number, and the file of Sun's system text naming them.
pub const ICON: &str = "CustomButton_";
pub const ICON_TEXT: i64 = 24;
pub const CARRIED: i64 = 0xAD;
pub const CARRYING: i64 = 0xCC;
/// How long an icon is pressed before it is carried off: ten of the menu's frames, a third of a
/// second, and a margin.
pub const ICON_REST: f64 = 0.5;
/// Where a carried icon turns the page, by the arrow that turns it otherwise: the strips `Wipe_L`
/// and `Wipe_R`, 20 pixels wide.
pub const EDGES: [(&str, (i64, i64)); 2] = [
    ("Cursor_L", (10, HEIGHT / 2)),
    ("Cursor_R", (WIDTH - 10, HEIGHT / 2)),
];
// The view choosing which Pokémon to care for, and its buttons' pictures, a member of the party
// each.
pub const CHOICE: &str = "ParurePokeListDraw";
pub const MEMBER: &str = "PokeBGButton_";
/// In that view, its `pml::PokeParty`, which starts with its members, a PokemonParam each (both
/// decompiles).
pub const PARTY: i64 = 0x98;
/// The picture of the button that tells of something; one beside a list's row is named with it.
pub const HELP: &str = "InfoButton";
/// How long a slide that turns a list takes, half of it standing still at its end.
pub const SLIDE_SECONDS: f64 = 0.6;
// The view choosing Berries to plant, and its six places' pictures, each tapped to take its Berry
// back out.
pub const PLANTING: &str = "LowerFarmListDraw";
pub const PLACE: &str = "OffButton_";
/// In that view, each place's item, a u16 each, 0 for none (both decompiles).
pub const PLACED: i64 = 0x1F8;
// The view putting beans in a crate, and where its arrows start among its buttons: four a kind of
// bean, plain, patterned and rainbow, whose panes are named alike. Those of a kind the player has
// none of are greyed, and not drawn.
pub const CRATE: &str = "LowerBeansSelectDraw";
pub const ARROWS: i64 = 2;
/// The file of Sun's system text the items' names are in.
pub const ITEMS_FILE: i64 = 36;
/// Where on a touch area a tap may go, from its middle, in shares of its size: the first no
/// smaller button lies over.
pub const POINTS: [(f64, f64); 5] = [
    (0.0, 0.0),
    (-0.375, 0.0),
    (0.375, 0.0),
    (0.0, -0.375),
    (0.0, 0.375),
];

/// `Callable[[], Iterable[tuple[int, str]]]`: the GameManager's views now, with their classes. It
/// reads memory.
pub type Views = Rc<dyn Fn() -> Result<Vec<(i64, String)>>>;
/// `Callable[[Callable[[int, int], bool]], Sequence[Target]]`: what a tap reaches that is no
/// button, told which pixels no button lies over. It reads memory.
pub type Models = Rc<dyn Fn(&dyn Fn(i64, i64) -> bool) -> Result<Vec<Target>>>;

/// A button a tap reaches, and how wide it is.
type Button = (Target, f64);

/// What `_buttons` is given to name a button with: its place among its manager's, its picture and
/// whether it is active; None for one left out.
type Named<'a> = &'a dyn Fn(i64, i64, bool) -> Result<Option<String>>;

/// The buttons on the bottom screen a tap reaches, each by name, in reading order.
pub struct SunTouchTargets {
    memory: Arc<dyn Memory>,
    names: Arc<ClassNames>,
    layouts: Rc<Layouts>,
    views: Views,
    on_screen: OnScreen,
    line: Line,
    rotom: Option<String>,
    eyes: Option<Rc<RotomEyes>>,
    models: Models,
    gap: String,
    /// The lines naming the X menu's icons (`VersionLayout.menu_icons`); Python's `icons`, given
    /// by the profile alone, as are the two after it.
    pub icons: Vec<i64>,
    /// The Ride Pager's list, whose buttons it calls by name (`screens.ride.Rides.button`).
    pub rides: Option<Rc<Rides>>,
    /// What the X menu draws on its icons and its pages.
    pub marks: Option<Rc<MenuMarks>>,
    /// The X menu's buttons by their panes, as they were before an icon was carried off.
    resting: RefCell<IndexMap<String, Button>>,
}

impl SunTouchTargets {
    /// `SunTouchTargets(memory, names, layouts, views, on_screen, line, rotom)`: no eyes, no
    /// models, and a space for the gap.
    pub fn new(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        views: Views,
        on_screen: OnScreen,
        line: Line,
        rotom: Option<String>,
    ) -> Self {
        SunTouchTargets::with(
            memory,
            names,
            layouts,
            views,
            on_screen,
            line,
            rotom,
            None,
            Rc::new(|_free| Ok(Vec::new())),
            " ",
        )
    }

    /// `views` are the GameManager's views now, with their classes (`SunAnchors.views`),
    /// `on_screen` the words on screen at the last poll, `line` a line of Sun's system text,
    /// `rotom` Rotom's name, `eyes` its eyes where a touch on them does something, and `models`
    /// what a touch reaches that is no button, Poké Pelago's beans and Pokémon (`pelago`) and
    /// Pokémon Refresh's stylus, beans and tools (`refresh`), told which pixels no button lies
    /// over. `gap` is what stands between a button's name and "unavailable" (`[pa3ds.ui] pauses`).
    #[allow(clippy::too_many_arguments)]
    pub fn with(
        memory: Arc<dyn Memory>,
        names: Arc<ClassNames>,
        layouts: Rc<Layouts>,
        views: Views,
        on_screen: OnScreen,
        line: Line,
        rotom: Option<String>,
        eyes: Option<Rc<RotomEyes>>,
        models: Models,
        gap: &str,
    ) -> Self {
        SunTouchTargets {
            memory,
            names,
            layouts,
            views,
            on_screen,
            line,
            rotom,
            eyes,
            models,
            gap: gap.to_string(),
            icons: Vec::new(),
            rides: None,
            marks: None,
            resting: RefCell::default(),
        }
    }

    /// Every model a tap reaches now, and then every button, in reading order.
    pub fn targets(&self) -> Result<Vec<Target>> {
        let views = (self.views)()?;
        let named: IndexMap<i64, String> = views
            .iter()
            .map(|(view, mangled)| (*view, demangle(mangled)))
            .collect();
        let offers = |name: &str| OFFERED.iter().any(|start| name.starts_with(start));
        if !named.values().any(|name| offers(name)) {
            return Ok(Vec::new());
        }
        let offered: IndexMap<i64, &str> = named
            .iter()
            .filter(|(_, name)| offers(name) || *name == TOLD)
            .map(|(&view, name)| (view, name.rsplit("::").next().unwrap_or(name)))
            .collect();
        let mut heads: IndexMap<i64, Vec<u8>> = IndexMap::new();
        for (view, _) in &views {
            heads.insert(*view, self.memory.read(*view, VIEW_PASSES + 1)?);
        }
        // ponytail: of two modal views hanging from one, the one under takes input here too;
        // the order they hang in says which, if such a pair is ever met.
        let mut stopped: HashSet<i64> = HashSet::new();
        for head in heads.values() {
            if head[VIEW_PASSES as usize] == 0 {
                stopped.insert(u32(head, VIEW_PARENT)?);
            }
        }
        let taking: HashSet<i64> = heads
            .iter()
            .filter(|(view, head)| {
                head[VIEW_INPUT as usize] != 0
                    && head[VIEW_VISIBLE as usize] != 0
                    && (head[VIEW_PASSES as usize] != 0
                        || (head[VIEW_MODAL as usize] != 0 && !stopped.contains(*view)))
            })
            .map(|(&view, _)| view)
            .collect();
        for (view, name) in &named {
            if taking.contains(view)
                && ((name == SHEET && heads[view][VIEW_MODAL as usize] != 0)
                    || (name == MENU
                        && match &self.eyes {
                            Some(eyes) => eyes.playing(*view)?,
                            None => false,
                        }))
            {
                return Ok(vec![Target::new(
                    *view,
                    &own("touch-continue", &[]),
                    WIDTH / 2,
                    HEIGHT / 2,
                    0.0,
                    HEIGHT as f64,
                )]);
            }
        }
        let mut found: Vec<Button> = Vec::new();
        for (&view, of) in &offered {
            if !taking.contains(&view) {
                continue;
            }
            let icons = named[&view] == MENU_ICONS;
            let carrying = icons && self.memory.read(view + CARRYING, 1)?[0] != 0;
            let buttons = self.buttons(
                u32(&heads[&view], VIEW_MANAGER)?,
                &|at, picture, active| self.name(view, of, at, picture, active),
                carrying,
            )?;
            found.extend(if icons {
                self.icon_drags(view, buttons, carrying)?
            } else {
                buttons
            });
        }
        for (view, mangled) in &views {
            if mangled == LIST_VIEW
                && taking.contains(view)
                && offered.contains_key(&u32(&heads[view], VIEW_PARENT)?)
            {
                found = self.with_list(*view, found)?;
            }
        }
        // Under a window that tells of the screen a page at a time, only its own buttons answer.
        // It stays, no longer modal, once it is closed.
        let told = taking
            .iter()
            .any(|view| named[view] == TOLD && heads[view][VIEW_MODAL as usize] != 0);
        let mut out = if told {
            Vec::new()
        } else {
            (self.models)(&|x, y| !found.iter().any(|button| over(x, y, button)))?
        };
        let mut cleared = Vec::new();
        for (target, width) in &found {
            cleared.push(clear(target, *width, &found)?);
        }
        out.extend(in_order(&cleared));
        Ok(out)
    }

    /// The X menu's buttons as a drag takes them: each icon pressed still before it is carried,
    /// and each arrow at the edge that turns the page: last while one is, so that the next key
    /// after the page turns goes to its first icon, not back over the other edge. An icon being
    /// carried is where it was picked up, to be put back there, or on the menu's other page
    /// nowhere.
    fn icon_drags(&self, view: i64, buttons: Vec<Button>, carrying: bool) -> Result<Vec<Button>> {
        let mut found: IndexMap<String, Button> = IndexMap::new();
        for (target, width) in buttons {
            let pane = self.layouts.pane_name(self.layouts.parent(target.pane)?)?;
            let edge = EDGES.iter().find(|(arrow, _)| *arrow == pane);
            let target = Target {
                rest: if pane.starts_with(ICON) {
                    ICON_REST
                } else {
                    0.0
                },
                drop: edge.map(|&(_, at)| at),
                ..target
            };
            found.insert(pane, (target, width));
        }
        let mut resting = self.resting.borrow_mut();
        if !carrying {
            if !found.is_empty() {
                resting.clone_from(&found);
            }
            return Ok(found.into_values().collect());
        }
        let carried = format!("{ICON}{:02}", self.memory.read(view + CARRIED, 1)?[0]);
        found.shift_remove(&carried);
        if let Some(rested) = resting.get(&carried)
            && found.keys().all(|pane| resting.contains_key(pane))
        {
            found.insert(carried, rested.clone());
        }
        Ok(found
            .into_values()
            .map(|(target, width)| {
                let row = if target.drop.is_some() {
                    -HEIGHT as f64
                } else {
                    target.row
                };
                (Target { row, ..target }, width)
            })
            .collect())
    }

    /// `found` with the rows of a list a tap reaches, the help beside each row named with it, and
    /// the slides that turn the list.
    fn with_list(&self, view: i64, found: Vec<Button>) -> Result<Vec<Button>> {
        let listed = u32(&self.memory.read(view + VIEW_LIST, 4)?, 0)?;
        if listed == 0 {
            return Ok(found);
        }
        let body = self.memory.read(listed, LIST_INPUT + 1)?;
        if body[LIST_INPUT as usize] == 0 {
            return Ok(found);
        }
        // A count touches the name after it: "2 Pecha Berry" was "2Pecha Berry".
        let named: Named = &|_at, picture, _on| {
            let words: Vec<String> = self
                .words(picture)?
                .into_iter()
                .map(|piece| piece.text)
                .collect();
            Ok(Some(words.join(" ")))
        };
        let rows = self.buttons(u32(&body, LIST_MANAGER)?, named, false)?;
        let middle = HEIGHT as f64 / 2.0;
        let top = middle - f32(&body, LIST_UPPER)?;
        let bottom = middle - f32(&body, LIST_LOWER)?;
        let within = |row: &Target| top < row.y as f64 && (row.y as f64) < bottom;
        let told = pane_words(HELP);
        let mut out: Vec<Button> = rows
            .iter()
            .filter(|(row, _)| within(row))
            .cloned()
            .collect();
        for (target, width) in found {
            let beside = rows.iter().map(|(row, _)| row).find(|row| {
                told.as_ref() == Some(&target.name)
                    && (((row.y - target.y).abs() * 2) as f64) < row.height
            });
            match beside {
                None => out.push((target, width)),
                Some(beside) if within(beside) => out.push((
                    Target {
                        name: format!("{}{}{}", target.name, self.gap, beside.name),
                        row: beside.row,
                        ..target
                    },
                    width,
                )),
                Some(_) => {}
            }
        }
        let (height, scroll) = (f32(&body, LIST_HEIGHT)?, f32(&body, LIST_SCROLL)?);
        let x = py::round((WIDTH as f64 + f32(&body, LIST_LEFT)? + f32(&body, LIST_RIGHT)?) / 2.0)?;
        let first = py::round(top + height / 2.0)?;
        let last = py::round(bottom - height / 2.0)?;
        // Each in a row of its own: the first row's middle is half a row under the top.
        for (key, name, more, y, (a, b)) in [
            (
                1,
                "touch-list-up",
                scroll > 0.0,
                top - height / 2.0,
                (first, last),
            ),
            (
                2,
                "touch-list-down",
                scroll < f32(&body, LIST_MOST)?,
                bottom,
                (last, first),
            ),
        ] {
            if more {
                out.push((
                    Target {
                        path: vec![(x, a), (x, b), (x, b)],
                        seconds: SLIDE_SECONDS,
                        ..Target::new(listed + key, &own(name, &[]), x, py::round(y)?, -y, height)
                    },
                    0.0,
                ));
            }
        }
        Ok(out)
    }

    /// The buttons of a manager a tap reaches now, or while one is dragged (`carrying`) what it
    /// may be let go on, with how wide each is, by the name `named` gives its place among them,
    /// its picture and whether it is active; None for one left out.
    fn buttons(&self, manager: i64, named: Named, carrying: bool) -> Result<Vec<Button>> {
        let mut out = Vec::new();
        if manager == 0 {
            return Ok(out);
        }
        let read = |address: i64, size: i64| self.memory.read(address, size);
        let body = read(manager, MANAGER_INPUT + 1)?;
        let count = u32(&body, MANAGER_COUNT)?;
        if body[MANAGER_LOCKED as usize] != 0
            || !(body[MANAGER_INPUT as usize] != 0 || carrying)
            || !(0 < count && count <= MOST_BUTTONS)
        {
            return Ok(out);
        }
        let (roots, shape) = (self.layouts.works(), self.layouts.shape);
        let table = read(u32(&body, MANAGER_BUTTONS)?, 4 * count)?;
        for at in 0..count {
            let button = read(u32(&table, 4 * at)?, BUTTON_INPUT + 1)?;
            let (picture, area) = (u32(&button, BUTTON_PICTURE)?, u32(&button, BUTTON_AREA)?);
            if button[BUTTON_INPUT as usize] == 0 || area == 0 {
                continue;
            }
            let work = u32(&read(u32(&button, BUTTON_LYTWK)? + LYTWK_WORK, 4)?, 0)?;
            let placed = self.layouts.placement(area)?;
            let Some(&root) = roots.get(&work) else {
                continue;
            };
            if !placed.is_some_and(|placed| placed.shown) {
                continue;
            }
            let (pane, base) = (self.layouts.pane(area)?, self.layouts.pane(root)?);
            let (x, y) = drawn_middle(&pane, &shape, f32(&base, shape.x)?, f32(&base, shape.y)?)?;
            let active = button[BUTTON_ACTIVE as usize] != 0;
            if !(0..WIDTH).contains(&x) || !(0..HEIGHT).contains(&y) {
                continue;
            }
            let Some(mut name) = named(at, picture, active)?.filter(|name| !name.is_empty()) else {
                continue;
            };
            if !active && name != own(EMPTY, &[]) {
                name = format!("{name}{}{}", self.gap, own(UNAVAILABLE, &[]));
            }
            out.push((
                Target {
                    root,
                    ..Target::new(area, &name, x, y, -y as f64, f32(&pane, shape.height)?)
                },
                f32(&pane, shape.width)?,
            ));
        }
        Ok(out)
    }

    /// A name of the X menu's with the mark drawn on it.
    fn marked(&self, name: Option<String>, mark: Option<String>) -> Option<String> {
        let mark = mark.filter(|mark| !mark.is_empty());
        name.map(|name| match mark {
            Some(mark) if !name.is_empty() => format!("{name}{}{mark}", self.gap),
            _ => name,
        })
    }

    /// The words on a button, in reading order.
    fn words(&self, picture: i64) -> Result<Vec<ScreenText>> {
        let mut on_it = Vec::new();
        for piece in (self.on_screen)() {
            if self.layouts.hangs_from(piece.r#box, picture)? {
                on_it.push(piece);
            }
        }
        Ok(distinct(in_rows(on_it)))
    }

    /// What a view's button is called, or None for one left out.
    fn name(
        &self,
        view: i64,
        of: &str,
        at: i64,
        picture: i64,
        active: bool,
    ) -> Result<Option<String>> {
        let said = |name: Option<String>| name.filter(|name| !name.is_empty());
        let pane = self.layouts.pane_name(picture)?;
        if (of, &*pane) == rotom::EYE
            && let Some(eyes) = &self.eyes
        {
            return eyes.name(view);
        }
        if LEFT_OUT.contains(&(of, &*pane)) {
            return Ok(None);
        }
        let kind = (of == CRATE).then(|| py::floordiv(at - ARROWS, 4));
        if let Some(name) = said(pelago::arrow(&pane, kind)?) {
            return Ok(active.then_some(name));
        }
        if of == PLANTING
            && let Some(place) = pane.strip_prefix(PLACE)
        {
            let place = view + PLACED + 2 * py::int_base10(place)?;
            let item = u16(&self.memory.read(place, 2)?, 0)?;
            let berry = if item != 0 {
                said((self.line)(ITEMS_FILE, item))
            } else {
                None
            };
            return Ok(berry.map(|berry| {
                if active {
                    own("pelago-take-out", &[("berry", &berry)])
                } else {
                    berry
                }
            }));
        }
        if of == CHOICE
            && let Some(number) = pane.strip_prefix(MEMBER)
        {
            let party = u32(&self.memory.read(view + PARTY, 4)?, 0)?;
            let member = party + 4 * py::int_base10(number)?;
            let param = u32(&self.memory.read(member, 4)?, 0)?;
            let held = pokemon::read(&*self.memory, &self.names, param, SPECIES_MAX)?;
            return Ok(held.map(|held| held.nickname));
        }
        if of == "RideDraw" && pane != "BackButton" {
            return match &self.rides {
                Some(rides) => rides.button(at),
                None => Ok(None),
            };
        }
        if of == "MenuDraw"
            && let Some(number) = pane.strip_prefix(ICON)
        {
            // One the story has not given yet draws no name, and another may be put there.
            if !active {
                return Ok(Some(own(EMPTY, &[])));
            }
            let icon = py::int_base10(number)?;
            let mark = match &self.marks {
                Some(marks) => marks.icon(icon)?,
                None => None,
            };
            return Ok(self.marked((self.line)(ICON_TEXT, self.icons[icon as usize]), mark));
        }
        if of == "MenuDraw" && EDGES.iter().any(|(arrow, _)| *arrow == pane) {
            let mark = match &self.marks {
                Some(marks) => marks.other_page()?,
                None => None,
            };
            return Ok(self.marked(Some(own(&format!("{PANE}{of}-{pane}"), &[])), mark));
        }
        let words = self.words(picture)?;
        if !words.is_empty() {
            return Ok(Some(join(&words, false)));
        }
        if (of, &*pane) == ROTOM
            && let Some(rotom) = said(self.rotom.clone())
        {
            return Ok(Some(rotom));
        }
        let of_game = |of: &str| {
            let found = WORDS.iter().find(|(whose, _)| *whose == (of, &*pane));
            found.map(|&(_, at)| at)
        };
        let line = of_game(of)
            .or_else(|| of_game(""))
            .and_then(|(file, line)| said((self.line)(file, line)));
        Ok(line
            .or_else(|| said(current().get(&format!("{PANE}{of}-{pane}"), &[])))
            .or_else(|| pane_words(&pane)))
    }
}

/// Whether a pixel is on a button.
fn over(x: i64, y: i64, (button, width): &Button) -> bool {
    (((x - button.x).abs() * 2) as f64) < *width
        && (((y - button.y).abs() * 2) as f64) < button.height
}

/// A button with its tap where no smaller button lies over it (`POINTS`).
fn clear(target: &Target, width: f64, found: &[Button]) -> Result<Target> {
    let smaller: Vec<&Button> = found
        .iter()
        .filter(|other| other.1 * other.0.height < width * target.height)
        .collect();
    for (across, down) in POINTS {
        let x = target.x + py::round(across * width)?;
        let y = target.y + py::round(down * target.height)?;
        if !smaller.iter().any(|other| over(x, y, other)) {
            return Ok(Target {
                x,
                y,
                ..target.clone()
            });
        }
    }
    Ok(target.clone())
}
