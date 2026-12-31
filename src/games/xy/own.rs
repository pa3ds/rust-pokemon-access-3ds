//! What X and Y have alone, as the gen 6 profile asks it (`gen6.own.Own`): the choices their
//! opening draws without a layout, the boy or the girl and their three looks (`xy.intro`), the
//! natural object behind a battle (`xy.natural`), its
//! Pokédex's counts, the screen's own words (`gen6.screens.titles`), and which of its Town Map's
//! places are towns, routes and landmarks (`map_kinds`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::core::binary::u16;
use crate::core::memory::{Cache, phase};
use crate::games::common::announce::Focus;
use crate::games::common::garc::garc_files;
use crate::games::common::layout::Layouts;
use crate::games::common::layout_file::FilesOnScreen;
use crate::games::common::screen::ScreenText;
use crate::games::gen6::apps::RunningApp;
use crate::games::gen6::own::{Kit, Own};
use crate::games::gen6::screens::sources::OwnSources;
use crate::games::gen6::screens::titles::titled;
use crate::games::gen6::screens::townmap::{LANDMARKS, OwnLists, ROUTES, TOWNS};
use crate::games::gen6::screens::{pokedex, summary};
use crate::games::xy::intro::{APP, IntroReader};
use crate::games::xy::natural::NaturalObject;
use crate::py::{Kind, Result};

/// The Town Map's list of places, the one file of its archive: `ROW` bytes a place, its zone
/// first.
pub const TOWN_LIST: &str = "a/0/6/8";
pub const ROW: i64 = 0x40;
pub const KIND: i64 = 0x14;
/// What a row's u16 at `KIND` calls its place, by number: 0 the towns, cities and the Pokémon
/// League, 1 the routes and Azure Bay, 2 the caves, forests and buildings.
pub const KINDS: [&str; 3] = [TOWNS, ROUTES, LANDMARKS];

/// A place of the Town Map, by its name -> what it is listed in; none from a file that is
/// not the list.
pub fn map_kinds(
    packed: &[u8],
    place: &dyn Fn(i64) -> Option<String>,
) -> Result<IndexMap<String, &'static str>> {
    let files = match garc_files(packed) {
        Ok(files) => files,
        Err(error) if error.is(Kind::RomError) || error.is(Kind::IndexError) => Vec::new(),
        Err(error) => return Err(error),
    };
    let mut kinds: IndexMap<String, &'static str> = IndexMap::new();
    let Some(nav) = files.first() else {
        return Ok(kinds);
    };
    for row in (0..nav.len() as i64 - ROW + 1).step_by(ROW as usize) {
        if let Some(&kind) = KINDS.get(u16(nav, row + KIND)? as usize)
            && let Some(name) = place(u16(nav, row)?)
        {
            kinds.insert(name, kind);
        }
    }
    Ok(kinds)
}

/// X's and Y's own reader, asked where the gen 6 profile asks a game's own.
pub struct Xy {
    apps: Rc<RefCell<RunningApp>>,
    phase: Arc<dyn Cache>,
    intro: RefCell<IntroReader>,
    natural: RefCell<NaturalObject>,
    layouts: Rc<Layouts>,
    on_screen: RefCell<FilesOnScreen>,
    map_kinds: IndexMap<String, &'static str>,
}

impl Xy {
    pub fn new(kit: &Kit) -> Self {
        Xy {
            apps: kit.apps.clone(),
            phase: kit.phase.clone(),
            intro: RefCell::new(IntroReader::new(kit.memory.clone())),
            natural: RefCell::new(NaturalObject::new(
                kit.memory.clone(),
                kit.apps.clone(),
                kit.gauges.clone(),
            )),
            layouts: kit.layouts.clone(),
            on_screen: RefCell::new(FilesOnScreen::new(kit.layouts.clone(), kit.files.clone())),
            // Python raises out of the profile's making, which ends the runtime.
            map_kinds: map_kinds(
                kit.text.files.get(TOWN_LIST).map_or(&[][..], Vec::as_slice),
                &|zone| kit.text.map_place(zone),
            )
            .unwrap_or_else(|error| panic!("{error}")),
        }
    }

    /// `Xy`, as `Game.own` builds it.
    pub fn of(kit: &Kit) -> Rc<dyn Own> {
        Rc::new(Xy::new(kit))
    }
}

impl OwnLists for Xy {}

impl OwnSources for Xy {}

impl Own for Xy {
    fn map_kinds(&self) -> IndexMap<String, &'static str> {
        self.map_kinds.clone()
    }

    fn reworded(&self, found: IndexMap<i64, ScreenText>) -> Result<IndexMap<i64, ScreenText>> {
        let mut on_screen = self.on_screen.borrow_mut();
        let files = on_screen.poll(found.values().map(|piece| piece.root));
        let found = titled(found, files, &*self.layouts, pokedex::XY_TITLES)?;
        summary::under_ribbon(found, files, &*self.layouts)
    }

    fn after(&self, _on_screen: &[ScreenText]) -> Result<Vec<(String, String)>> {
        let said = self.natural.borrow_mut().poll()?;
        Ok(said
            .into_iter()
            .map(|said| ("natural object".to_string(), said))
            .collect())
    }

    fn behind(&self) -> Result<Option<String>> {
        self.natural.borrow().shown()
    }

    fn focus(&self) -> Result<Option<Focus>> {
        // The opening draws its boy or girl and their looks as models, with no word (spike 216).
        let (running, process) = {
            let apps = self.apps.borrow();
            (apps.running.clone(), apps.process)
        };
        let Some(process) = process else {
            return Ok(None);
        };
        if running.as_deref() != Some(APP) {
            return Ok(None);
        }
        phase(&*self.phase, "opening", || {
            self.intro.borrow_mut().poll(process)
        })
    }
}
