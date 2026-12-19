//! Slots: the places a named cursor rests on where no words are, said by where they are.
//!
//! The PC Box's pointer, `cursol01.bclim`, walks its grid of Pokémon and its party as it walks its
//! menus, but a slot holds an icon and no words (spike 129). Each slot is an `nw::lyt::Bounding`
//! touch area, and the pointer comes to rest exactly on the touch area's place:
//!
//! - **A grid**, the box: touch areas of one size under the layout's root, thirty of them in six
//!   columns and five rows, 30 units apart. A slot is said by the words just above the grid, the
//!   box's name, and its row and column: "BOX 1, row 2, column 3".
//! - **A list**, the party: the touch areas a panel holds, six in two columns, the second column 20
//!   units lower than the first, numbered in reading order: "Party 2". The Battle Box's six lie so
//!   under the root, beside the box's thirty still shown behind its picture, and are said by the
//!   words above them: "BATTLE BOX 2" (or_battle_box).
//! - **A mark**, of the six a Pokémon can be given: a touch area beside a picture textured
//!   `box_mark_01` to `box_mark_06`, said by the sign the picture shows and whether it is set: a
//!   mark set is drawn solid, one not set half-transparent (or/movie11_pokedex_and_box, where
//!   setting ▲ took its picture from alpha 127 to 255, and the save holds it set).
//!
//! A slot holding a Pokémon has its icon (`poke_icon.bclim`) exactly on its place; the one the
//! player carries rides 10 units above it, so an empty slot is one no icon sits exactly on. The
//! top screen's summary of what is under the pointer changes as it moves, and is read after the
//! slot as its details (2026-09-27: where, then the summary, where, then "empty").
//! While a Pokémon is carried the summary is the carried one's, whatever slot the pointer is on,
//! so a slot is said alone, with the name of the Pokémon in it where the game's own reader knows
//! it: "BOX 1, row 1, column 2, erza" (or_organize_boxes). So is every slot of a screen that shows
//! no summary of the slot under its pointer (`named`): a trade's party and boxes, whose Pokémon
//! went unsaid until opened (the PSS's multiplayer).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::core::binary::{f32, u32};
use crate::core::words::own;
use crate::games::common::layout::Layouts;
use crate::games::common::layout_file::{LayoutFile, LayoutFiles};
use crate::games::common::lyt;
use crate::games::common::pictures::{OFF, ON, TEXTURE, mark, words};
use crate::games::common::screen::ScreenText;
use crate::py::{self, Error, PySet, Result, sorted_by_lt};

pub const PARTY: &str = "slot-party";
pub const GRID: &str = "slot-grid";
pub const TITLED_GRID: &str = "slot-titled-grid";
pub const TITLED_LIST: &str = "slot-titled-list";
pub const EMPTY_SLOT: &str = "slot-empty";
/// pa3ds's own words for a slot, "Party 2", "BOX 1, row 2, column 3", "BATTLE BOX 2", one
/// holding no Pokémon, and one with who is in it: the game names neither the party's slots nor a
/// box's rows.
pub const HELD_SLOT: &str = "slot-held";
/// Which slot: its words' kind (`PARTY`, `GRID`, `TITLED_GRID`, `TITLED_LIST`), the title above
/// its group, and its place in the group from 0 in reading order.
pub type Held = (&'static str, Option<String>, i64);
/// The name of the Pokémon in a slot (`Held`), or None.
pub type Occupant = Rc<dyn Fn(&str, Option<&str>, i64) -> Result<Option<String>>>;
/// The PC Box's modes as gen 6's tabs draw them (`pictures.TEXTURE`): normal, swap and
/// multi-select. Sun's three buttons do the same, with no words on them either.
pub const MODE_WORDS: [&str; 3] = ["mode01", "mode02", "mode03"];
/// The alpha from which a mark's picture is drawn as set: 255 set, 127 not (spike 129).
pub const SET_ALPHA: i64 = 192;
/// The texture a slot's Pokémon is drawn with.
pub const ICON: &str = "poke_icon";
/// Units within which a pointer rests on a touch area, and an icon sits on a slot: both exact.
pub const SAME_SPOT: f64 = 1.0;
/// How far above the pointer the icon of the Pokémon carried rides, at rest on a slot (spike 129)
/// and gliding between two (or_organize_boxes).
pub const CARRIED: f64 = 10.0;
pub const BOX_SLOTS: i64 = 30;
/// The slots of a box and of the party, as the Box's grid cursor counts them (`nth`).
pub const PARTY_SLOTS: i64 = 6;
pub const NAME_BAR: Range<i64> = 36..42;
/// The Box's grid cursor's numbers past the party, one for each column it left the grid from:
/// the box's name bar, and the bottom bar's "change box" (`bar`). The cursor's table in the Box's
/// module gives each of the 48 a button and its four neighbours, the same in Omega Ruby and X
/// (spike 298).
pub const BOTTOM_BAR: Range<i64> = 42..48;
/// The texture of the bottom bar's button the Box's grid cursor goes to (spike 143).
pub const CHANGE_BOX: &str = "change_box";

/// `list.index(item)`, raising `ValueError` where the item is not in the list.
#[track_caller]
fn index_of(items: &[i64], item: i64) -> Result<usize> {
    items
        .iter()
        .position(|&each| each == item)
        .ok_or_else(|| Error::value(format!("{item} is not in list")))
}

/// The touch area a cursor resting at (x, y) is on, what to say of it, and whether it is said
/// alone, the summary left unsaid: an empty slot, or any while a Pokémon is carried or on a
/// screen with no summary (`named`), said with who is in it by `occupant`. None where it rests
/// on no slot, as on a lone button's touch area; no words for a slot behind the Battle Box's,
/// which nothing reaches.
///
/// Where the game says which slot the cursor is going to, `target`, its touch area (`nth`), that
/// slot, the cursor at rest on it or still gliding there at (x, y): the Pokémon carried rides
/// above the cursor all the way (or_organize_boxes).
#[allow(clippy::too_many_arguments)]
pub fn slot(
    layouts: &Layouts,
    file: Option<&LayoutFile>,
    root: i64,
    x: f64,
    y: f64,
    on_screen: &[ScreenText],
    occupant: Option<&Occupant>,
    target: Option<i64>,
    named: bool,
) -> Result<Option<(i64, String, bool)>> {
    let tree = layouts.tree(root);
    let mut touch: Option<i64> = target;
    if touch.is_none() {
        for (pane, kind) in &tree {
            if kind == lyt::BOUNDING_CLASS
                && on(place(layouts, *pane)?, (x, y))
                && shown(layouts, *pane)?
            {
                touch = Some(*pane);
                break;
            }
        }
    }
    let Some(touch) = touch else {
        return Ok(None);
    };
    let parent = u32(&layouts.pane(touch)?, lyt::PARENT)?;
    if let Some(file) = file {
        let sign = mark_of(layouts, file, root, parent, touch)?;
        if let Some(sign) = sign {
            return Ok(Some((touch, sign, false)));
        }
    }
    let size = size(layouts, touch)?;
    let mut group: Vec<i64> = Vec::new();
    for pane in layouts.children(root, parent) {
        if tree.get(&pane).map(String::as_str) == Some(lyt::BOUNDING_CLASS)
            && shown(layouts, pane)?
            && on(self::size(layouts, pane)?, size)
        {
            group.push(pane);
        }
    }
    let mut places: IndexMap<i64, (f64, f64)> = IndexMap::new();
    for &pane in &group {
        places.insert(pane, place(layouts, pane)?);
    }
    let grids = grids(&places)?;
    let icons = match file {
        None => Vec::new(),
        Some(file) => icons(layouts, file, root)?,
    };
    let grid_of = |pane: i64| -> Result<Option<Rc<PySet>>> {
        grids
            .get(&pane)
            .cloned()
            .ok_or_else(|| Error::key(pane.to_string()))
    };
    let mut found: Option<(String, Held)> = None;
    let mut listed: Vec<i64> = group.clone();
    if parent != root {
        found = in_grid(
            layouts,
            touch,
            grid_of(touch)?.as_deref(),
            &places,
            root,
            on_screen,
        )?;
    } else {
        // The Battle Box's six lie under the root beside the box's thirty, and both stay shown
        // whichever is drawn, overlapping: a tap on one was taken for the other (or_battle_box).
        // The one whose slots hold the icons is on screen. ponytail: an empty Battle Box on
        // screen reads as the box behind it; the wallpaper drawn, `box_wp_battle_box`, would tell.
        let mut loose: Vec<i64> = Vec::new();
        for &pane in &group {
            if grid_of(pane)?.is_none() {
                loose.push(pane);
            }
        }
        let battle = loose.iter().any(|pane| holds_icon(&icons, places[pane]));
        if !loose.contains(&touch) {
            if battle {
                return Ok(Some((touch, String::new(), true)));
            }
            found = in_grid(
                layouts,
                touch,
                grid_of(touch)?.as_deref(),
                &places,
                root,
                on_screen,
            )?;
        }
        listed = if battle { loose } else { Vec::new() };
    }
    if found.is_none() && listed.len() > 1 && listed.contains(&touch) {
        // The key is `(-y, x)`: a tuple is smaller by its first element that differs.
        let order = sorted_by_lt(listed.clone(), |a, b| {
            if -places[a].1 != -places[b].1 {
                return -places[a].1 < -places[b].1;
            }
            places[a].0 < places[b].0
        });
        let number = index_of(&order, touch)? + 1;
        let title = if parent != root {
            None
        } else {
            let at: Vec<(f64, f64)> = listed.iter().map(|pane| places[pane]).collect();
            title(&at, self::size(layouts, touch)?.0 / 2.0, root, on_screen)
        };
        let index = number as i64 - 1;
        found = if parent != root {
            Some((own(PARTY, &[("number", &number)]), (PARTY, None, index)))
        } else {
            title.filter(|title| !title.is_empty()).map(|title| {
                (
                    own(TITLED_LIST, &[("title", &title), ("number", &number)]),
                    (TITLED_LIST, Some(title), index),
                )
            })
        };
    }
    let Some((r#where, held)) = found else {
        return Ok(None);
    };
    let place = place(layouts, touch)?;
    if !holds_icon(&icons, place) {
        return Ok(Some((touch, own(EMPTY_SLOT, &[("slot", &r#where)]), true)));
    }
    if !named && !holds_icon(&icons, (x, y + CARRIED)) {
        return Ok(Some((touch, r#where, false)));
    }
    // The summary is the carried one's, so the Pokémon in the slot is named from the save.
    let name = match occupant {
        None => None,
        Some(occupant) => occupant(held.0, held.1.as_deref(), held.2)?,
    };
    Ok(Some((
        touch,
        match name.filter(|name| !name.is_empty()) {
            Some(name) => own(HELD_SLOT, &[("slot", &r#where), ("name", &name)]),
            None => r#where,
        },
        true,
    )))
}

/// A lone button of another layout on the cursor's screen whose touch area the cursor rests
/// on the middle of, what to say of it, and that it is said alone: the words of the picture
/// beside its touch area. The Box's pointer, down from its grid, rests on the bottom bar's
/// `change_box.bclim`, in `touch_bar_lower`, a layout many screens share, where the Box's own
/// leaves an empty pane (spike 143, movie12). A lone button of the cursor's own layout stays
/// unsaid: the Box's modes are pictures named `mode01` to `mode03`, and the pointer never went to
/// them.
pub fn button(
    layouts: &Layouts,
    files: &LayoutFiles,
    root: i64,
    x: f64,
    y: f64,
    top: bool,
) -> Result<Option<(i64, String, bool)>> {
    for other in layouts.roots_set().difference(&PySet::of([root])).iter() {
        for (touch, kind) in layouts.tree(other) {
            if kind != lyt::BOUNDING_CLASS
                || !on(place(layouts, touch)?, (x, y))
                || !shown_on(layouts, touch, top)?
            {
                continue;
            }
            let file = files.matching(&layouts.pane_names(other));
            let texture = match file {
                None => None,
                Some(file) => beside(layouts, &file, other, touch)?,
            };
            if let Some(texture) = texture {
                return Ok(Some((touch, words(&texture), true)));
            }
        }
    }
    Ok(None)
}

/// The texture of the first picture shown beside a touch area, under its parent.
fn beside(layouts: &Layouts, file: &LayoutFile, root: i64, touch: i64) -> Result<Option<String>> {
    let tree = layouts.tree(root);
    for pane in layouts.children(root, u32(&layouts.pane(touch)?, lyt::PARENT)?) {
        if tree.get(&pane).map(String::as_str) != Some(lyt::PICTURE_CLASS) || !shown(layouts, pane)?
        {
            continue;
        }
        if let Some(textures) = file.textures.get(&layouts.pane_name(pane)?)
            && !textures.is_empty()
        {
            return Ok(Some(textures[0].clone()));
        }
    }
    Ok(None)
}

/// The slot's row and column, in its grid (`grids`), after the words just above the grid, and
/// which slot it is; None outside one.
fn in_grid(
    layouts: &Layouts,
    touch: i64,
    grid: Option<&PySet>,
    places: &IndexMap<i64, (f64, f64)>,
    root: i64,
    on_screen: &[ScreenText],
) -> Result<Option<(String, Held)>> {
    let Some(grid) = grid else {
        return Ok(None);
    };
    let mut xs: BTreeSet<i64> = BTreeSet::new();
    for pane in grid.iter() {
        xs.insert(py::round(places[&pane].0)?);
    }
    let mut ys: BTreeSet<i64> = BTreeSet::new();
    for pane in grid.iter() {
        ys.insert(py::round(places[&pane].1)?);
    }
    let xs: Vec<i64> = xs.into_iter().collect();
    let ys: Vec<i64> = ys.into_iter().rev().collect();
    let (x, y) = places[&touch];
    let row = index_of(&ys, py::round(y)?)? + 1;
    let column = index_of(&xs, py::round(x)?)? + 1;
    let at: Vec<(f64, f64)> = grid.iter().map(|pane| places[&pane]).collect();
    let title = title(&at, size(layouts, touch)?.0 / 2.0, root, on_screen);
    let titled = title.as_deref().is_some_and(|text| !text.is_empty());
    let held: Held = (
        if titled { TITLED_GRID } else { GRID },
        title.clone(),
        (row as i64 - 1) * xs.len() as i64 + column as i64 - 1,
    );
    Ok(Some(match title.filter(|text| !text.is_empty()) {
        Some(title) => (
            own(
                TITLED_GRID,
                &[("title", &title), ("row", &row), ("column", &column)],
            ),
            held,
        ),
        None => (own(GRID, &[("row", &row), ("column", &column)]), held),
    }))
}

/// The touch area of a slot as the game counts its Box's grid cursor's: 0 to 29 the box's thirty
/// under the layout's root, row by row, and 30 to 35 the party's six, under a panel, in reading
/// order (spike 298 on or_organize_boxes and x_pc_boxes). None for any after them, the name
/// bar's and the bottom bar's (`bar`), or where no such slots are shown.
pub fn nth(layouts: &Layouts, root: i64, index: i64) -> Result<Option<i64>> {
    let r#box = index < BOX_SLOTS;
    let found = slots(layouts, root, r#box)?;
    let at = if r#box { index } else { index - BOX_SLOTS };
    let Some(found) = found.filter(|found| at < found.len() as i64) else {
        return Ok(None);
    };
    // `found[at]`: Python's negative index counts from the end.
    let from = if at < 0 { at + found.len() as i64 } else { at };
    if from < 0 {
        return Err(Error::index("list index out of range"));
    }
    Ok(Some(found[from as usize]))
}

/// The box's thirty touch areas under the layout's root, row by row, or (not `box`) the
/// party's six under a panel, in reading order; None where they are not shown.
fn slots(layouts: &Layouts, root: i64, r#box: bool) -> Result<Option<Vec<i64>>> {
    let mut groups: IndexMap<(i64, (i64, i64)), Vec<i64>> = IndexMap::new();
    for (pane, kind) in &layouts.tree(root) {
        if kind == lyt::BOUNDING_CLASS && shown(layouts, *pane)? {
            let (width, height) = size(layouts, *pane)?;
            let parent = u32(&layouts.pane(*pane)?, lyt::PARENT)?;
            groups
                .entry((parent, (py::round(width)?, py::round(height)?)))
                .or_default()
                .push(*pane);
        }
    }
    for ((parent, _), group) in &groups {
        let mut places: IndexMap<i64, (f64, f64)> = IndexMap::new();
        for &pane in group {
            places.insert(pane, place(layouts, pane)?);
        }
        let grids = grids(&places)?;
        let found: Option<Rc<PySet>> = if r#box && *parent == root {
            // `grids.values()` in the order Python's dict holds them: each grid first met at
            // its first member in `places`' order.
            places
                .keys()
                .filter_map(|pane| grids[pane].clone())
                .find(|grid| grid.len() as i64 == BOX_SLOTS)
        } else if !r#box && *parent != root {
            // Two columns, the second lower: no grid. A Pokémon's six marks fill one, and a
            // menu's buttons stand on one place, laid out as each opens.
            let mut spots: HashSet<(i64, i64)> = HashSet::new();
            for &(x, y) in places.values() {
                spots.insert((py::round(x)?, py::round(y)?));
            }
            let spread = spots.len() as i64 == PARTY_SLOTS;
            let whole = group.len() as i64 == PARTY_SLOTS
                && spread
                && !grids
                    .values()
                    .any(|grid| grid.as_ref().is_some_and(|grid| !grid.is_empty()));
            whole.then(|| Rc::new(PySet::of(group.iter().copied())))
        } else {
            None
        };
        if let Some(found) = found.filter(|found| !found.is_empty()) {
            let mut keyed: Vec<(i64, (i64, i64))> = Vec::new();
            for pane in found.iter() {
                keyed.push((
                    pane,
                    (-py::round(places[&pane].1)?, py::round(places[&pane].0)?),
                ));
            }
            // The key is `(-y, x)`: a tuple is smaller by its first element that differs.
            let order = sorted_by_lt(keyed, |a, b| a.1 < b.1);
            return Ok(Some(order.into_iter().map(|(pane, _key)| pane).collect()));
        }
    }
    Ok(None)
}

/// The button the Box's grid cursor goes to past its slots, what to say of it, and that it
/// is said alone: from 36 the touch area the box's name lies in, said by the name, and from 42
/// the bottom bar's "change box", by its picture (`button`). Said as soon as the game names it,
/// as a slot is: waiting for the pointer to rest, holding Up passed "change box" in 0.13 s
/// unsaid (or_pc_organize). None for any other number, or where neither is shown.
pub fn bar(
    layouts: &Layouts,
    files: &LayoutFiles,
    root: i64,
    index: i64,
    on_screen: &[ScreenText],
    top: bool,
) -> Result<Option<(i64, String, bool)>> {
    if BOTTOM_BAR.contains(&index) {
        for other in layouts.roots_set().difference(&PySet::of([root])).iter() {
            let Some(file) = files.matching(&layouts.pane_names(other)) else {
                continue;
            };
            for (touch, kind) in layouts.tree(other) {
                if kind == lyt::BOUNDING_CLASS && shown_on(layouts, touch, top)? {
                    let texture = beside(layouts, &file, other, touch)?;
                    if let Some(texture) = texture.filter(|texture| texture.starts_with(CHANGE_BOX))
                    {
                        return Ok(Some((touch, words(&texture), true)));
                    }
                }
            }
        }
        return Ok(None);
    }
    let r#box = if NAME_BAR.contains(&index) {
        slots(layouts, root, true)?
    } else {
        None
    };
    let Some(r#box) = r#box else {
        return Ok(None);
    };
    let width = size(layouts, r#box[0])?.0 / 2.0;
    let mut at: Vec<(f64, f64)> = Vec::new();
    for &pane in &r#box {
        at.push(place(layouts, pane)?);
    }
    let Some(name) = above(&at, width, root, on_screen) else {
        return Ok(None);
    };
    let middle = ((name.left + name.right) / 2.0, name.row);
    for (pane, kind) in layouts.tree(root) {
        if kind == lyt::BOUNDING_CLASS
            && shown(layouts, pane)?
            && u32(&layouts.pane(pane)?, lyt::PARENT)? == root
            && within(layouts, pane, middle)?
        {
            return Ok(Some((pane, name.text.clone(), true)));
        }
    }
    Ok(None)
}

/// Each touch area -> the touch areas sharing rows and columns with it, where they fill a grid
/// two by two or more, or None where they do not. Each grid is walked once for all its members:
/// walked again for each of the Box's 36 under its root, as each of its slots was named, it made
/// touch mode's every key there wait a quarter of a second (or_drag_attempts).
///
/// Only looked up, never iterated, so a `HashMap`; each grid is one `Rc` its members share, as
/// Python's dict holds one set for them all.
fn grids(places: &IndexMap<i64, (f64, f64)>) -> Result<HashMap<i64, Option<Rc<PySet>>>> {
    let mut grids: HashMap<i64, Option<Rc<PySet>>> = HashMap::new();
    for &touch in places.keys() {
        if grids.contains_key(&touch) {
            continue;
        }
        // `grid` is a set of ints iterated by its callers, so it is kept as the order its members
        // were added in and laid out as Python lays it out.
        let mut grid: Vec<i64> = vec![touch];
        let mut frontier: Vec<i64> = vec![touch];
        while let Some(next) = frontier.pop() {
            let here = *places
                .get(&next)
                .ok_or_else(|| Error::key(next.to_string()))?;
            for (&pane, place) in places {
                if !grid.contains(&pane)
                    && ((place.0 - here.0).abs() <= SAME_SPOT
                        || (place.1 - here.1).abs() <= SAME_SPOT)
                {
                    grid.push(pane);
                    frontier.push(pane);
                }
            }
        }
        let members = Rc::new(PySet::of(grid.iter().copied()));
        let mut xs: HashSet<i64> = HashSet::new();
        let mut ys: HashSet<i64> = HashSet::new();
        for pane in members.iter() {
            xs.insert(py::round(places[&pane].0)?);
        }
        for pane in members.iter() {
            ys.insert(py::round(places[&pane].1)?);
        }
        let filled = xs.len() >= 2 && ys.len() >= 2 && xs.len() * ys.len() == grid.len();
        for pane in members.iter() {
            grids.insert(pane, filled.then(|| members.clone()));
        }
    }
    Ok(grids)
}

/// The words just above these slots, between their first and last column: the box's name.
fn title(places: &[(f64, f64)], width: f64, root: i64, on_screen: &[ScreenText]) -> Option<String> {
    above(places, width, root, on_screen).map(|piece| piece.text.clone())
}

/// The piece of words `_title` says.
fn above<'a>(
    places: &[(f64, f64)],
    width: f64,
    root: i64,
    on_screen: &'a [ScreenText],
) -> Option<&'a ScreenText> {
    // Python's `min` and `max`: the first unless a later one is strictly less, or greater.
    let mut left = places[0].0;
    let mut right = places[0].0;
    let mut top = places[0].1;
    for &(x, y) in &places[1..] {
        if x < left {
            left = x;
        }
        if x > right {
            right = x;
        }
        if y > top {
            top = y;
        }
    }
    let (left, right) = (left - width, right + width);
    let mut above: Option<&ScreenText> = None;
    for piece in on_screen {
        if piece.root == root
            && piece.glyph > 0.0
            && piece.row > top
            && left <= (piece.left + piece.right) / 2.0
            && (piece.left + piece.right) / 2.0 <= right
            && above.is_none_or(|first| piece.row < first.row)
        {
            above = Some(piece);
        }
    }
    above
}

/// The sign of the mark whose picture lies within this touch area, if one does: beside it in the
/// Box, and in the summary the picture it hangs from (movie22).
fn mark_of(
    layouts: &Layouts,
    file: &LayoutFile,
    root: i64,
    parent: i64,
    touch: i64,
) -> Result<Option<String>> {
    let (x, y) = place(layouts, touch)?;
    let (width, height) = size(layouts, touch)?;
    for pane in std::iter::once(parent).chain(layouts.children(root, parent)) {
        if layouts.tree(root).get(&pane).map(String::as_str) != Some(lyt::PICTURE_CLASS) {
            continue;
        }
        let (px, py) = place(layouts, pane)?;
        if (px - x).abs() > width / 2.0 || (py - y).abs() > height / 2.0 {
            continue;
        }
        let Some(textures) = file.textures.get(&layouts.pane_name(pane)?) else {
            continue;
        };
        for texture in textures {
            if let Some(sign) = mark(texture) {
                let alpha = *layouts
                    .pane(pane)?
                    .get(layouts.shape.alpha as usize)
                    .ok_or_else(|| Error::index("index out of range"))?;
                return Ok(Some(own(
                    if i64::from(alpha) >= SET_ALPHA {
                        ON
                    } else {
                        OFF
                    },
                    &[("mark", &sign)],
                )));
            }
        }
    }
    Ok(None)
}

/// Where the layout draws a Pokémon's icon, looked for once a slot.
fn icons(layouts: &Layouts, file: &LayoutFile, root: i64) -> Result<Vec<(f64, f64)>> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (pane, kind) in &layouts.tree(root) {
        let pane = *pane;
        if kind != lyt::PICTURE_CLASS {
            continue;
        }
        let name = layouts.pane_name(pane)?;
        if !file
            .textures
            .get(&name)
            .is_some_and(|textures| textures.iter().any(|texture| texture.starts_with(ICON)))
        {
            continue;
        }
        if shown(layouts, pane)? {
            out.push(place(layouts, pane)?);
        }
    }
    Ok(out)
}

/// Does a Pokémon's icon sit exactly on this place?
fn holds_icon(icons: &[(f64, f64)], at: (f64, f64)) -> bool {
    icons.iter().any(|&icon| on(icon, at))
}

fn shown(layouts: &Layouts, pane: i64) -> Result<bool> {
    Ok(layouts
        .placement(pane)?
        .is_some_and(|placement| placement.shown))
}

/// Shown on this screen, the top one or the bottom.
fn shown_on(layouts: &Layouts, pane: i64, top: bool) -> Result<bool> {
    Ok(layouts
        .placement(pane)?
        .is_some_and(|placement| placement.shown && placement.top == top))
}

/// Does this point lie inside the pane's rectangle?
fn within(layouts: &Layouts, pane: i64, point: (f64, f64)) -> Result<bool> {
    let ((x, y), (width, height)) = (place(layouts, pane)?, size(layouts, pane)?);
    Ok((point.0 - x).abs() <= width / 2.0 && (point.1 - y).abs() <= height / 2.0)
}

fn place(layouts: &Layouts, pane: i64) -> Result<(f64, f64)> {
    let head = layouts.pane(pane)?;
    Ok((f32(&head, layouts.shape.x)?, f32(&head, layouts.shape.y)?))
}

fn size(layouts: &Layouts, pane: i64) -> Result<(f64, f64)> {
    let head = layouts.pane(pane)?;
    Ok((
        f32(&head, layouts.shape.width)?,
        f32(&head, layouts.shape.height)?,
    ))
}

fn on(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= SAME_SPOT && (a.1 - b.1).abs() <= SAME_SPOT
}

/// `Callable[[], int | None]`: the mode by its place in a `Mode`'s words, None out of the Box. It
/// reads the game, so it can raise.
pub type ModeShown = Rc<dyn Fn() -> Result<Option<i64>>>;

/// Says the PC Box's mode as Start and Select change it, and on opening where it is not
/// normal: gen 6's three tabs only pulse as one is chosen and draw nothing to tell them apart
/// (or_pc_mode_buttons, spike 288), and Sun's light up. And which of Sun's tabs is on, as X turns
/// them (`sm.screens.box.TAB_WORDS`).
pub struct Mode {
    shown: ModeShown,
    words: Vec<String>,
    last: Option<i64>,
    held: Option<i64>,
}

impl Mode {
    /// `Mode(shown)`: `words` left to their default, `MODE_WORDS` as a texture's.
    pub fn new(shown: ModeShown) -> Self {
        let words = MODE_WORDS.map(|word| format!("{TEXTURE}{word}"));
        Mode::with_words(shown, words.to_vec())
    }

    /// `shown` is the mode by its place in `words`, pa3ds's own, None out of the Box.
    pub fn with_words(shown: ModeShown, words: Vec<String>) -> Self {
        Mode {
            shown,
            words,
            last: None,
            held: None,
        }
    }

    /// Whether `mode` is not the one last polled, its words still to be said.
    pub fn turned(&self, mode: Option<i64>) -> bool {
        self.last.is_some() && self.last != mode
    }

    /// The mode in words, once a change has held for a poll: the Box zeroes it as it closes,
    /// a poll before its process goes, and "normal mode" was said on leaving it in swap mode
    /// (or_touch_pc_party_summary).
    pub fn poll(&mut self) -> Result<Option<String>> {
        let Some(mode) = (self.shown)()? else {
            self.last = None;
            self.held = None;
            return Ok(None);
        };
        if Some(mode) == self.last || mode >= self.words.len() as i64 {
            self.held = None;
            return Ok(None);
        }
        if Some(mode) != self.held {
            self.held = Some(mode);
            return Ok(None);
        }
        let first = self.last.is_none();
        self.last = Some(mode);
        self.held = None;
        Ok(if first && mode == 0 {
            None
        } else {
            Some(own(&self.words[mode as usize], &[]))
        })
    }
}
