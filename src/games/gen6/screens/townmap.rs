//! The town map, ORAS's AreaNav and X's Town Map: the place under its map's cursor (spike 309).
//!
//! The place under the map's cursor is the town map's cursor source (`Places`, spike 309): the Fly
//! map's, the Town Map's, and the place a View Details pages to. Its `MapView` keeps the touch
//! area the top screen tells of, and the module's code sets it before writing the place's words:
//!
//! ```text
//! app::townmap::Proc         +0x24  -> app::townmap::MainSystem
//! app::townmap::MainSystem   +0x18  -> app::townmap::GraphicWork
//! app::townmap::GraphicWork  +0xA4  -> app::townmap::MapView
//!                            +0xCC  u8 the view drawn over the map: 0 none, 2 the Pokémon
//!                                   Distribution, 3 Trainer's Eye, 4 Secret Bases, 5 Berry Trees
//! app::townmap::MapView      +0xEC  u32 the touch area, its index among the map's panes'
//!                                   names (`GameText.map_pane_names`), 0xFFFFFFFF over none
//! ```
//!
//! It changes a screen poll before the top screen's words are read, and a place crossed in less
//! than a poll's rewrite, as the Fly map's cursor glides, was heard only inside the next one's
//! details, "Mauville City", then "Route 110, Cycling Road Trick House, …" (or_bag_and_battle_bag).
//!
//! ORAS's AreaNav draws views over its map, which X's Town Map has none of: Berry Trees', Trainer's
//! Eye's and Secret Bases' lists and the Pokémon Distribution. They are ORAS's own
//! (`oras.subscreen.areanav`), and what its lists make of the cursors comes in through its `Own`
//! (`AreaNav`, `OwnLists`, `gen6.own`). A view draws the layouts of Game Freak's layout helper,
//! `app::util::G2DUtil`, as the Move Reminder's pages do (`gen6.g2d`).
//!
//! The navigation keys walk the map's places by category while the map is up, each from the map's
//! cursor (`MapList`), as they walk the sky's while soaring.
//!
//! Bound by:
//! - ADR-0043: the place under the map's cursor is said as it changes, the area over a list
//!   only as it changes.

use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u32};
use crate::core::memory::Memory;
use crate::games::common::cursors::shared::CursorPoll;
use crate::games::common::field::ground::NO_ZONE;
use crate::games::common::field::things::{APP_SOURCE, Field, Interactable, Steer, place_source};
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::games::common::touch::Target;
use crate::games::common::touch_targets::pixel;
use crate::games::gen6::anchors::Kept;
use crate::py::Result;

/// The AreaNav as an app of its own, opened from the PokéNav's window or the Bag's Town Map.
pub const APP: &str = "N3app7townmap4ProcE";
pub const MAP_VIEW_CLASS: &str = "N3app7townmap7MapViewE";

pub const TOWNS: &str = "towns";
pub const ROUTES: &str = "routes";
/// What a map's places are listed in, as the games' own tables group them: Omega Ruby's by the
/// sky's map of the same places (`oras.field.sky`), X's by its town list (`xy.own`). Nothing on the
/// field is in them.
pub const LANDMARKS: &str = "landmarks";
/// The map's squares, in the bottom screen's pixels: every place of Omega Ruby's map is one to six
/// of them each way, and X's towns and roads are drawn about as big.
// ponytail: a square's size with the map not zoomed in; divide by the map's scale if a player
// finds the counts of a zoomed map misleading.
pub const SQUARE: i64 = 11;
/// Squares across the map and more: direction mode looks over all of it.
pub const WHOLE_MAP: i64 = 30;

/// Where a game's town map keeps the place under its cursor (module docstring).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// The process -> `MainSystem` -> `GraphicWork` -> `MapView`.
    pub view: [i64; 3],
    /// `MapView` -> the touch area under the map's cursor, by its index among the map's panes.
    pub place: i64,
    /// The name of the pane the map's cursor hangs from, in the map's own layout: it goes where
    /// the Circle Pad takes it, and rests in the middle of the place let go over.
    pub cursor: &'static str,
}

pub const ORAS: Shape = Shape {
    view: [0x24, 0x18, 0xA4],
    place: 0xEC,
    cursor: "g",
};
/// X's: `GraphicWork` at `MainSystem` +0x14, `MapView` at its +0x90, the place 4 bytes on (spike
/// 298 on x_townmap).
pub const XY: Shape = Shape {
    view: [0x24, 0x14, 0x90],
    place: 0xF0,
    cursor: "7",
};
pub const NO_PLACE: i64 = 0xFFFFFFFF;

/// The place under the AreaNav's map cursor, read every tick from its `MapView` (module
/// docstring), said by the ROM's name for it as it changes: the screen's same words are then
/// a title already said, and its facilities and description that place's (`ScreenAnnouncer`'s
/// `title`).
///
/// A place is said each time the cursor comes onto it, back from no place too, with its words:
/// a player moving off a place and back onto it hears it again, unless it was off for a poll
/// alone, a flicker on its edge. A list drawn over the map,
/// Trainer's Eye, Berry Trees or Secret Bases, moves the map to its row's place: that place is
/// said first, as the area switched to, and only as it changes, and its rows say it no more
/// (`current`): Berry Trees said "Roseli Berry: Route 123", then "Lum Berry: Route 123".
pub struct Places {
    memory: Arc<dyn Memory>,
    shape: Shape,
    running: Rc<dyn Fn() -> Option<String>>,
    name: Rc<dyn Fn(i64) -> Option<String>>,
    /// Its `MapView`, once found and checked by its class.
    kept: Kept,
    /// The touch area at the last screen poll, None before the map's first.
    last: Option<i64>,
    /// The last place the cursor was on, said or the one the map opened on: not
    /// `NO_PLACE`.
    place: Option<i64>,
    polls: i64,
    /// The screen poll the cursor went onto no place.
    off: i64,
}

impl Places {
    /// `name` is what the game calls the place of a touch area, by its index, or None;
    /// `shape` where the game keeps it (Python's default `ORAS`).
    pub fn new(
        memory: Arc<dyn Memory>,
        running: Rc<dyn Fn() -> Option<String>>,
        process: Rc<dyn Fn() -> Option<i64>>,
        name: Rc<dyn Fn(i64) -> Option<String>>,
        shape: Shape,
    ) -> Self {
        Places {
            kept: Kept::new(memory.clone(), process, running.clone()),
            memory,
            shape,
            running,
            name,
            last: None,
            place: None,
            polls: 0,
            off: -2,
        }
    }

    /// Has the cursor come onto another place since the last screen poll? Asked every tick,
    /// one read, so that a screen poll comes as it does.
    pub fn turned(&mut self) -> Result<bool> {
        let place = self.read()?;
        Ok(place.is_some_and(|place| Some(place) != self.last && place != NO_PLACE))
    }

    /// The name of the place the cursor has just come onto, the map's first as it opens, or
    /// None: nothing over no place, where the game writes nothing, nor, while a list is drawn
    /// over the map (`listing`), the area it was already in. X writes a place's description
    /// before its name, and said as they came the Town Map opened on "A rural town where
    /// Pokémon and windmills…", then "Dendemille Town" (x_townmap).
    pub fn poll(&mut self, listing: bool) -> Result<Option<String>> {
        self.polls += 1;
        let Some(place) = self.read()? else {
            (self.last, self.place) = (None, None);
            return Ok(None);
        };
        if Some(place) == self.last {
            return Ok(None);
        }
        self.last = Some(place);
        if place == NO_PLACE {
            self.off = self.polls;
            return Ok(None);
        }
        if Some(place) == self.place && (listing || self.polls - self.off <= 1) {
            // Off it for a poll and back, a flicker on its edge: the cursor said Route 116 three
            // times in a second, its description once (or_bag_and_battle_bag).
            return Ok(None);
        }
        self.place = Some(place);
        Ok((self.name)(place))
    }

    /// The name of the place the cursor is on or last was, as of the last screen poll.
    pub fn current(&self) -> Option<String> {
        self.place.and_then(|place| (self.name)(place))
    }

    /// The touch area under the cursor, while the AreaNav runs and its `MapView` is built.
    fn read(&mut self) -> Result<Option<i64>> {
        if (self.running)().as_deref() != Some(APP) {
            self.kept.forget();
            return Ok(None);
        }
        let view = self
            .kept
            .find(&self.shape.view, Some(MAP_VIEW_CLASS), &[])?;
        match view {
            None => Ok(None),
            Some(view) => Ok(Some(u32(
                &self.memory.read(view + self.shape.place, 4)?,
                0,
            )?)),
        }
    }
}

/// The map's places for the navigation keys while the town map is up: the places touch mode
/// offers there, by category, each in the map's squares from its cursor to the nearest of it.
pub struct MapList {
    targets: Rc<dyn Fn() -> Result<Vec<Target>>>,
    layouts: Rc<Layouts>,
    places: IndexMap<String, String>,
    kinds: IndexMap<String, &'static str>,
    cursor: &'static str,
    pub categories: Vec<&'static str>,
}

impl MapList {
    /// `targets` are touch mode's (`TouchTargets.targets`), `places` the map's touch areas'
    /// names by their panes' (`GameText.map_places`), `kinds` a place's name -> its category
    /// (`gen6.own.Own.map_kinds`), and `cursor` the cursor's pane (`Shape.cursor`).
    pub fn new(
        targets: Rc<dyn Fn() -> Result<Vec<Target>>>,
        layouts: Rc<Layouts>,
        places: IndexMap<String, String>,
        kinds: IndexMap<String, &'static str>,
        cursor: &'static str,
    ) -> Self {
        let mut categories = vec![TOWNS, ROUTES, LANDMARKS];
        for &kind in kinds.values() {
            if !categories.contains(&kind) {
                categories.push(kind);
            }
        }
        MapList {
            targets,
            layouts,
            places,
            kinds,
            cursor,
            categories,
        }
    }

    /// What the keys walk, or None while the map offers no place: under a list drawn over
    /// it, or a question.
    pub fn listed(&self) -> Result<Option<Field>> {
        let (layouts, shape) = (&self.layouts, &self.layouts.shape);
        let mut areas: Vec<Target> = Vec::new();
        for target in (self.targets)()? {
            if self.places.get(&layouts.pane_name(target.pane)?) == Some(&target.name) {
                areas.push(target);
            }
        }
        let Some(root) = areas.first().map(|area| area.root) else {
            return Ok(None);
        };
        let mut cursor = None;
        for &pane in layouts.tree(root).keys() {
            if layouts.pane_name(pane)? == self.cursor {
                cursor = Some(pane);
                break;
            }
        }
        let Some(cursor) = cursor else {
            return Ok(None);
        };
        let top = layouts.pane(root)?;
        let (x, y) = pixel(
            &layouts.pane(cursor)?,
            shape,
            f32(&top, shape.x)?,
            f32(&top, shape.y)?,
        )?;
        let mut items: Vec<Interactable> = Vec::new();
        for (number, area) in areas.iter().enumerate() {
            let cell = (
                squares(
                    (area.x - x) as f64,
                    f32(&layouts.pane(area.pane)?, shape.width)?,
                ),
                squares((area.y - y) as f64, area.height),
            );
            items.push(Interactable {
                source: place_source(APP_SOURCE, number as i64)?,
                ..Interactable::new(
                    self.kinds.get(&area.name).copied().unwrap_or(LANDMARKS),
                    &area.name,
                    cell,
                )
            });
        }
        Ok(Some(Field {
            interactables: items,
            reach: Some(WHOLE_MAP),
            steer: Some(Steer(Arc::new(|item: &Interactable| {
                item.bearing((0, 0), None)
            }))),
            ..Field::new(NO_ZONE, (0, 0))
        }))
    }
}

/// How many squares the cursor moves one way to come onto a place whose middle is `away`
/// pixels from it and which is `size` long that way: 0 while it is level with it.
fn squares(away: f64, size: f64) -> i64 {
    ((away.abs() - size / 2.0).max(0.0) / SQUARE as f64)
        .ceil()
        .copysign(away) as i64
}

/// What the AreaNav asks of the lists a game draws over its map (`gen6.own.Own`): ORAS's
/// Berry Trees, Trainer's Eye and Secret Bases; none in X's Town Map.
pub trait OwnLists {
    /// Whether it drew a list over the town map at the last `put_away`.
    fn listing(&self) -> bool {
        false
    }

    /// The cursors as the lists it draws over the town map have them, the map on `area`.
    fn lists(
        &self,
        cursors: CursorPoll,
        _area: Option<&str>,
        _on_screen: &[ScreenText],
    ) -> CursorPoll {
        cursors
    }
}

/// What the AreaNav makes of a screen poll: the place under its map's cursor said as a title
/// (`Places`), and what a game's own lists drawn over the map make of the cursors, the area the
/// map is on given (`OwnLists`). `places` is None in a game whose `MapView` is not measured: the
/// place is then the screen's alone.
pub struct AreaNav {
    lists: Rc<dyn OwnLists>,
    places: Option<Places>,
}

impl AreaNav {
    pub fn new(lists: Rc<dyn OwnLists>, places: Option<Places>) -> Self {
        AreaNav { lists, places }
    }

    /// Every tick: has the map's cursor come onto another place (`Places.turned`)?
    pub fn turned(&mut self) -> Result<bool> {
        match &mut self.places {
            None => Ok(false),
            Some(places) => places.turned(),
        }
    }

    /// Every screen poll, before the cursors: the place the cursor has just come onto.
    pub fn title(&mut self) -> Result<Option<String>> {
        match &mut self.places {
            None => Ok(None),
            Some(places) => places.poll(self.lists.listing()),
        }
    }

    /// The cursors, a list over the map read row by row, each row without its area.
    pub fn cursors(&mut self, cursors: CursorPoll, on_screen: &[ScreenText]) -> CursorPoll {
        self.lists.lists(cursors, self.area().as_deref(), on_screen)
    }

    /// The place the map's cursor is on or last was, as of the last screen poll.
    pub fn area(&self) -> Option<String> {
        self.places.as_ref().and_then(|places| places.current())
    }
}
