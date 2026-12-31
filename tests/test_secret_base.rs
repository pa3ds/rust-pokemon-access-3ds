//! The Secret Base PC's greyed categories are said empty, and what its screens say of themselves is
//! told from what they say of a row (`oras.screens.secret_base`, spike 308).

use indexmap::IndexMap;

use crate::games::common::layout::TrackedLayouts;
use crate::games::common::screen::ScreenText;
use crate::games::gen6::screens::titles::titled;
use crate::games::oras::screens::secret_base;
use crate::py::Result;

const LIST: i64 = 0x08600000;
const OTHER: i64 = 0x08700000;
const DECORATE: i64 = 0x08800000;

/// `FILES`.
fn files() -> IndexMap<i64, String> {
    IndexMap::from([
        (LIST, secret_base::LIST.to_string()),
        (OTHER, "bag_lower.bclyt".to_string()),
        (DECORATE, secret_base::DECORATE.to_string()),
    ])
}

struct FakeLayouts;

impl TrackedLayouts for FakeLayouts {
    fn works(&self) -> IndexMap<i64, i64> {
        panic!("SimpleNamespace has no attribute 'works'")
    }

    fn pane_names(&self, _root: i64) -> Vec<String> {
        panic!("SimpleNamespace has no attribute 'pane_names'")
    }

    fn pane_name(&self, pane: i64) -> Result<String> {
        let names = ["1u", "1z", "1u", "p", "5", "a"];
        Ok(names[pane as usize - 1].to_string())
    }
}

fn piece(r#box: i64, text: &str, root: i64, faded: bool) -> (i64, ScreenText) {
    let piece = ScreenText {
        root,
        faded,
        ..ScreenText::new(r#box, text, false)
    };
    (r#box, piece)
}

#[test]
fn test_a_greyed_category_is_said_empty_and_nothing_else() {
    let found = IndexMap::from([
        piece(1, "Desks", LIST, true),
        piece(2, "Plants", LIST, false),
        piece(3, "Potion", OTHER, true),
    ]);
    let said = secret_base::emptied(found, &files());
    let texts: Vec<String> = said.into_values().map(|piece| piece.text).collect();
    assert_eq!(texts, ["Desks, empty", "Plants", "Potion"]);
}

#[test]
fn test_the_pcs_title_is_its_own_by_its_pane_and_only_in_its_layout() {
    let found = IndexMap::from([
        piece(1, "Mats", LIST, false),
        piece(2, "Power off", LIST, false),
        piece(3, "Potion", OTHER, false),
    ]);
    let said = titled(found, &files(), &FakeLayouts, secret_base::TITLES).unwrap();
    let plain: Vec<bool> = said.values().map(|piece| piece.plain).collect();
    assert_eq!(plain, [true, false, false]);
}

#[test]
fn test_decorating_says_once_each_name_and_how_to_decorate_but_what_each_is_every_time() {
    let mut over = IndexMap::from([
        piece(4, "Standing Stone", DECORATE, false),
        piece(5, "A piece of a pillar.", DECORATE, false),
        piece(6, "Select item", DECORATE, false),
    ]);
    let once = |found: &IndexMap<i64, ScreenText>| -> Vec<bool> {
        secret_base::decorating(found.clone(), &files(), &FakeLayouts)
            .unwrap()
            .values()
            .map(|piece| piece.once)
            .collect()
    };
    assert_eq!(once(&over), [true, false, false]);
    over.shift_remove(&4);
    assert_eq!(once(&over), [true, false]);
}
