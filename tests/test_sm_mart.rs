//! A Poké Mart's counts and sell prices, and a boutique's categories, in Sun and Ultra Sun
//! (`sm.screens.counts`, `sm.screens.bag.SellPrices`, `sm.screens.boutique`).

use std::collections::HashSet;
use std::sync::Arc;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::test_sm_summary::Panes;
use super::test_sm_touch::sun_s_words;
use crate::core::rtti::ClassNames;
use crate::core::words;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::join;
use crate::games::sm::screens::bag::{PRICE, PRICES, SellPrices};
use crate::games::sm::screens::boutique;
use crate::games::sm::screens::counts::Counts;

const ROOT: i64 = 0x40;
const SIGN: i64 = 0x10;
const WORTH: i64 = 0x20;
const BUTTON: i64 = 0x30;
const PRICED: i64 = 0x38;
const PRICE_BOX: i64 = 9;
const LIST: i64 = 0x30243DC0;
const CURSOR: i64 = 0x30017D60;

/// The Bag's count and price panes, the number under the sign's.
fn layouts() -> Panes {
    Panes::new(&[
        (ROOT, (0, "RootPane")),
        (SIGN, (ROOT, "TextCounter_00")),
        (WORTH, (ROOT, "TextCounter_02")),
        (BUTTON, (ROOT, "Btn_Sell")),
        (PRICED, (ROOT, PRICES)),
        (PRICE_BOX, (PRICED, PRICE)),
        (1, (SIGN, "")),
        (2, (SIGN, "")),
        (3, (WORTH, "")),
        (4, (BUTTON, "")),
    ])
}

/// `_piece(box, text, left, root=root, parent=parent)`.
fn piece(r#box: i64, text: &str, left: f64, root: i64, parent: i64) -> ScreenText {
    ScreenText {
        left,
        right: left + 10.0,
        root,
        parent,
        ..ScreenText::new(r#box, text, false)
    }
}

fn poll_of(items: Vec<CursorItem>) -> CursorPoll {
    CursorPoll {
        items,
        ..CursorPoll::default()
    }
}

/// us_pokemart: none of the counts was said, then "2 $200" twice as a poll read the number
/// before the price.
#[test]
fn test_a_count_to_sell_is_said_whole_at_every_change_and_one_half_written_waits() {
    let panes = layouts();
    let mut counts = Counts::new(panes.fake.layouts.clone(), false);
    let drawn = |number: &str, price: &str| -> Vec<ScreenText> {
        [
            (1, "\u{D7}", 0.0),
            (2, number, 10.0),
            (3, price, 60.0),
            (4, "Sell", 120.0),
        ]
        .map(|(r#box, text, left)| piece(panes.at[&r#box], text, left, panes.at[&ROOT], 0))
        .into()
    };
    let said = |words: &[ScreenText]| Some(join(&words[..3], false));

    let first = drawn("001", "$100");
    let boxes = HashSet::from([1, 2, 3].map(|r#box| panes.at[&r#box]));
    assert_eq!(counts.poll(&first).unwrap(), (said(&first), boxes));
    assert_eq!(counts.poll(&first).unwrap().0, None);
    assert_eq!(counts.poll(&drawn("002", "$100")).unwrap().0, None);
    let whole = drawn("002", "$200");
    assert_eq!(counts.poll(&whole).unwrap().0, said(&whole));
    // One word alone changed, and standing, is the count after all.
    let last = drawn("002", "$250");
    assert_eq!(counts.poll(&last).unwrap().0, None);
    assert_eq!(counts.poll(&last).unwrap().0, said(&last));
    assert_eq!(counts.poll(&[]).unwrap(), (None, HashSet::new()));
    assert_eq!(counts.poll(&first).unwrap().0, said(&first));
}

/// us_pokemart: Potion was read with Paralyze Heal's price in the poll its cursor moved.
#[test]
fn test_an_item_to_sell_is_said_with_the_price_read_a_poll_after_it() {
    let panes = layouts();
    let mut prices = SellPrices::new(panes.fake.layouts.clone());
    let mut poll = |name: Option<&str>, price: Option<&str>| -> Vec<Vec<String>> {
        let items = name
            .map(|name| CursorItem::new(CURSOR, vec![piece(20, name, 0.0, LIST, 0)], false))
            .into_iter()
            .collect();
        let screen: Vec<ScreenText> = price
            .map(|price| piece(panes.at[&PRICE_BOX], price, 0.0, LIST, panes.at[&PRICED]))
            .into_iter()
            .collect();
        prices
            .poll(poll_of(items), &screen, &HashSet::from([LIST]))
            .unwrap()
            .items
            .into_iter()
            .map(|item| item.pieces.into_iter().map(|piece| piece.text).collect())
            .collect()
    };
    let none: [Vec<String>; 0] = [];
    assert_eq!(poll(Some("Potion"), Some("$150")), none);
    assert_eq!(poll(None, Some("$100")), [["Potion", "$100"]]);
    assert_eq!(poll(None, Some("$100")), none);
    // Nothing is paid for it, and with no price drawn the Bag is not selling.
    assert_eq!(poll(Some("Z-Ring"), Some("---")), none);
    assert_eq!(poll(None, Some("---")), [["Z-Ring"]]);
    assert_eq!(poll(Some("Potion"), None), [["Potion"]]);
}

/// sun_boutique: a tab turned said only the clothes it came to, "Capri Pants".
#[test]
fn test_a_boutique_says_its_category_as_it_turns() {
    words::r#use(Some(sun_s_words()));
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let [process, work, builder, views, view, items] =
        [0, 1, 2, 3, 4, 5].map(|i| 0x30100000 + 0x10000 * i);
    let mut at = process;
    for (hop, to) in boutique::VIEW.into_iter().zip([work, builder, views, view]) {
        memory.u32(at + hop, &[to]);
        at = to;
    }
    memory.u32(view, &[classes.add(boutique::VIEW_CLASS)]);
    memory.u32(view + boutique::ITEMS, &[items]);
    let turn = |category: i64| memory.u32(items + boutique::CATEGORY, &[category]);
    turn(0);
    for category in [0, 1, 3] {
        let holds = if category == 3 { 0 } else { 7 };
        memory.u32(
            items + boutique::EACH * category + boutique::HOLDS,
            &[holds],
        );
    }
    let mut categories = boutique::Categories::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
    );
    let cursor = |row: Vec<ScreenText>| poll_of(vec![CursorItem::new(CURSOR, row, false)]);
    let mut poll = |at: Option<i64>, name: &str| -> (Option<String>, Vec<String>) {
        let cursors = if name.is_empty() {
            poll_of(Vec::new())
        } else {
            cursor(vec![piece(20, name, 0.0, ROOT, 0)])
        };
        let (title, out) = categories.poll(at, cursors, &[]).unwrap();
        let said = out
            .items
            .into_iter()
            .map(|item| item.pieces[0].text.clone())
            .collect();
        (title, said)
    };
    let heard = |title: Option<&str>, said: &[&str]| {
        (
            title.map(str::to_string),
            said.iter().map(|word| word.to_string()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(poll(Some(process), "Tank Top"), heard(Some("Tops"), &[]));
    assert_eq!(poll(Some(process), ""), heard(None, &["Tank Top"]));
    assert_eq!(poll(Some(process), ""), heard(None, &[]));
    // The cursor comes to the first item and opens on it again, said once.
    turn(1);
    assert_eq!(
        poll(Some(process), "Capri Pants"),
        heard(Some("Bottoms"), &[])
    );
    assert_eq!(
        poll(Some(process), "Capri Pants"),
        heard(None, &["Capri Pants"])
    );
    // The last category's row still stands in one with nothing in it.
    turn(3);
    assert_eq!(
        poll(Some(process), "Capri Pants"),
        heard(Some("Shoes"), &[])
    );
    assert_eq!(poll(Some(process), ""), heard(None, &[]));
    // Opened again, its category is said again.
    assert_eq!(poll(None, ""), heard(None, &[]));
    assert_eq!(poll(Some(process), ""), heard(Some("Shoes"), &[]));

    let mut worn = |row: Vec<ScreenText>| -> Vec<String> {
        let cursors = if row.is_empty() {
            poll_of(Vec::new())
        } else {
            cursor(row)
        };
        let shown = [
            piece(30, "Tank Top", 0.0, ROOT, 0),
            piece(31, "White", 10.0, ROOT, 0),
        ];
        categories.poll(Some(process), cursors, &shown).unwrap();
        categories
            .page
            .iter()
            .map(|piece| piece.text.clone())
            .collect()
    };
    // A fitting room's top screen names what is worn and not that it is: said as the category
    // turns, once, unless the row it comes to has the tick (sun_fitting_room).
    let none: [String; 0] = [];
    assert_eq!(worn(vec![]), ["Wearing Tank Top White"]);
    assert_eq!(worn(vec![]), none);
    turn(0);
    let tee = || vec![piece(20, "Tropical Tee", 0.0, ROOT, 0)];
    assert_eq!(worn(tee()), none);
    assert_eq!(worn(tee()), ["Wearing Tank Top White"]);
    turn(1);
    let ticked = || {
        vec![
            piece(20, "Capri Pants", 0.0, ROOT, 0),
            ScreenText {
                picture: true,
                ..piece(21, "Wearing", 20.0, ROOT, 0)
            },
        ]
    };
    assert_eq!(worn(ticked()), none);
    assert_eq!(worn(ticked()), none);
}
