//! The menu cursors' reader: say the item under each cursor on screen, as the menu opens and
//! as the cursor moves, whatever kind of cursor a screen draws (`games.common.cursors`).

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::cursors::choice::ChoiceFrames;
use crate::games::common::cursors::frame::MovedFrames;
use crate::games::common::cursors::key::KeyCursors;
use crate::games::common::cursors::menu::{Blank, MenuCursors};
use crate::games::common::cursors::named::ListCursors;
use crate::games::common::cursors::pane::CursorPanes;
use crate::games::common::cursors::picture::PictureCursors;
use crate::games::common::cursors::plate::plates;
use crate::games::common::cursors::pointer::Pointers;
use crate::games::common::cursors::shared::{Buttons, CursorItem, CursorPoll, Panes, Said, Slot};
use crate::games::common::layout::Layouts;
use crate::games::common::layout_file::LayoutFiles;
use crate::games::common::screen::{Pictures, ScreenText};
use crate::games::common::slots::Occupant;
use crate::py::{PySet, Result};

/// Tracks menu cursors and reports the screen text under each.
///
/// Python's kinds of cursor keep the kinds they consult (`MovedFrames`, `ChoiceFrames` and
/// `ListCursors` the menu cursors, `CursorPanes` the picture cursors); here the reader holds
/// them all and hands those to each `poll`.
pub struct CursorReader {
    panes: Rc<Panes>,
    said: Rc<Said>,
    buttons: Rc<dyn Fn() -> Result<Buttons>>,
    keyboard: Rc<dyn Fn() -> Result<bool>>,
    menus: MenuCursors,
    pictures: PictureCursors,
    cursor_panes: CursorPanes,
    keys: KeyCursors,
    frames: MovedFrames,
    choices: ChoiceFrames,
    lists: ListCursors,
    pointers: Pointers,
}

impl CursorReader {
    /// `CursorReader(layouts, names)`: no layout files, no cursor panes, no picture names.
    pub fn new(layouts: Rc<Layouts>, names: Arc<ClassNames>) -> Self {
        CursorReader::with(layouts, names, None, false, None)
    }

    /// `CursorReader(layouts, names, files)`.
    pub fn with_files(
        layouts: Rc<Layouts>,
        names: Arc<ClassNames>,
        files: Rc<LayoutFiles>,
    ) -> Self {
        CursorReader::with(layouts, names, Some(files), false, None)
    }

    /// `CursorReader(layouts, names, files, cursor_panes, pictures)`.
    pub fn with(
        layouts: Rc<Layouts>,
        names: Arc<ClassNames>,
        files: Option<Rc<LayoutFiles>>,
        cursor_panes: bool,
        pictures: Option<Pictures>,
    ) -> Self {
        CursorReader::with_occupant(
            layouts,
            names,
            files,
            cursor_panes,
            pictures,
            None,
            None,
            None,
            Rc::new(|| false),
        )
    }

    /// `CursorReader(..., occupant, slot, blank, named)`: `buttons` left to its default, none, and
    /// `keyboard` to its own, True.
    #[allow(clippy::too_many_arguments)]
    pub fn with_occupant(
        layouts: Rc<Layouts>,
        names: Arc<ClassNames>,
        files: Option<Rc<LayoutFiles>>,
        cursor_panes: bool,
        pictures: Option<Pictures>,
        occupant: Option<Occupant>,
        slot: Option<Slot>,
        blank: Option<Blank>,
        named: Rc<dyn Fn() -> bool>,
    ) -> Self {
        CursorReader::with_buttons(
            layouts,
            names,
            files,
            cursor_panes,
            pictures,
            occupant,
            slot,
            blank,
            named,
            Rc::new(|| Ok(Buttons::new())),
            Rc::new(|| Ok(true)),
        )
    }

    /// `cursor_panes` reads Sun's cursor pane and its boxes' pointers, which ORAS and X have
    /// none of. `pictures` says what the game calls what a picture draws now, by its image
    /// (`gen6.rom.textures`), or None. What pa3ds calls a picture the game never names, the
    /// passport's photos and Omega Ruby's boy and girl, is its own (`pictures`). `occupant`
    /// names who is in a PC Box's slot while a Pokémon is carried (`slots`), and `slot` the
    /// slot its pointer is going to, as the game counts them (`slots.nth`). `blank` says what
    /// a menu cursor framing nothing is on, where its screen names it (`menu.Blank`). `named`
    /// says whether the screen shows no summary of the slot under its pointer, each slot then
    /// said with who is in it. `buttons` reads the button each cursor's own screen says it is on
    /// (`Buttons`), of those that say. `keyboard` is whether a keyboard may be on screen, for
    /// a game that says: looking for its cursor reads every picture there is.
    #[allow(clippy::too_many_arguments)]
    pub fn with_buttons(
        layouts: Rc<Layouts>,
        names: Arc<ClassNames>,
        files: Option<Rc<LayoutFiles>>,
        cursor_panes: bool,
        pictures: Option<Pictures>,
        occupant: Option<Occupant>,
        slot: Option<Slot>,
        blank: Option<Blank>,
        named: Rc<dyn Fn() -> bool>,
        buttons: Rc<dyn Fn() -> Result<Buttons>>,
        keyboard: Rc<dyn Fn() -> Result<bool>>,
    ) -> Self {
        let panes = Rc::new(Panes::new(
            layouts,
            files,
            pictures,
            cursor_panes,
            occupant,
            slot,
            named,
        ));
        let said = Rc::new(Said::new(cursor_panes));
        CursorReader {
            menus: MenuCursors::new(panes.clone(), said.clone(), names, blank),
            pictures: PictureCursors::new(panes.clone(), said.clone()),
            cursor_panes: CursorPanes::new(panes.clone(), said.clone()),
            keys: KeyCursors::new(panes.clone(), said.clone()),
            frames: MovedFrames::new(panes.clone(), said.clone()),
            choices: ChoiceFrames::new(panes.clone(), said.clone()),
            lists: ListCursors::new(panes.clone(), said.clone()),
            pointers: Pointers::new(panes.clone(), said.clone()),
            panes,
            said,
            buttons,
            keyboard,
        }
    }

    /// Read the cursors among these windows from now on, as well as every one found before.
    ///
    /// Most windows are not cursors, so only those shaped as one when found are kept. A cursor
    /// once found is read on every poll after: menus are rebuilt where they were, and a sweep
    /// takes seconds to find a new one. Cursor pictures are found in the layouts themselves.
    pub fn track(&mut self, windows: impl IntoIterator<Item = i64>) -> Result<()> {
        self.menus.track(windows)
    }

    /// The TextBoxes on screen in the rows drawn like those a cursor is over (`inside`): its
    /// list's, as `CursorPoll.rows` holds an app menu's (`Panes.rows_of`).
    pub fn rows_like(
        &self,
        inside: &[ScreenText],
        on_screen: &[ScreenText],
    ) -> Result<HashSet<i64>> {
        Ok(Panes::row_boxes(&self.panes.rows_of(inside)?, on_screen))
    }

    /// The app menus' cursors on screen, as of the last poll (`MenuCursors.shown`).
    pub fn windows(&self) -> Vec<i64> {
        self.menus.shown.clone()
    }

    /// The cursors drawn as a picture alone on screen, as of the last poll, a battle's
    /// (`PictureCursors`).
    pub fn pictures(&self) -> Vec<i64> {
        self.pictures.shown()
    }

    /// Sun's cursor panes on screen, as of the last poll (`CursorPanes`).
    pub fn cursor_panes(&self) -> Vec<i64> {
        self.cursor_panes.shown()
    }

    /// Is there a named cursor on screen whose place each tick should sample?
    pub fn sampling(&self) -> bool {
        self.lists.sampling()
    }

    /// Note where each named cursor stands now (`ListCursors.sample`).
    pub fn sample(&mut self, memory: &dyn Memory) -> Result<()> {
        self.lists.sample(memory)
    }

    /// What each cursor on screen is over, whenever that changed, and the rest of what this
    /// poll found (`CursorPoll`).
    ///
    /// `on_screen` is every piece of screen text on screen, from a screen text poll in the same
    /// pass: this reads panes through the same `Layouts`, so the two agree on the frame. Each
    /// kind is read in turn, and a picture or a layout one kind claims is not another's.
    pub fn poll(&mut self, on_screen: &[ScreenText]) -> Result<CursorPoll> {
        let mut items: Vec<CursorItem> = Vec::new();
        let buttons = (self.buttons)()?;
        self.menus.poll(on_screen, &mut items)?;
        let markers = self.pictures.poll(on_screen, &mut items)?;
        self.cursor_panes
            .poll(on_screen, &mut items, &buttons, &self.pictures)?;
        let keyed = if (self.keyboard)()? { on_screen } else { &[] };
        let keys = self.keys.poll(keyed, &mut items)?;
        self.frames.poll(on_screen, &mut items, &self.menus)?;
        let choices = self.choices.poll(on_screen, &mut items, &self.menus)?;
        // A picture another kind already reads is that kind's: the name entry's key cursor is
        // textured as a cursor too, and read twice it was said again every poll (opening.ctm).
        // So is a keyboard's whole layout: its second cursor picture said "“" as it opened.
        let plates = plates(&self.panes, &self.menus, on_screen, &choices)?;
        let taken: HashSet<i64> = markers.keys().chain(keys.keys()).copied().collect();
        let keyboards = PySet::of(keys.values().map(|&(root, _key)| root));
        self.lists.poll(
            on_screen,
            &mut items,
            plates,
            &taken,
            &keyboards,
            &self.menus,
        )?;
        self.pointers.poll(on_screen, &mut items)?;
        Ok(CursorPoll {
            items,
            under: self.said.under_each(),
            lists: self.lists.lists(),
            moving: self.lists.moving(),
            rows: self.menus.rows.clone(),
            chased: false,
        })
    }
}
