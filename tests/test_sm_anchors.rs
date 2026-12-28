//! Sun's objects followed from its GameManager (`sm.anchors`, spike 325).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use crate::core::rtti::ClassNames;
use crate::games::common::layout::Layouts;
use crate::games::common::lyt;
use crate::games::sm::anchors::{self as sm_anchors, SunAnchors};
use crate::games::sm::field::reader as field;
use crate::games::sm::lyt as sm_lyt;
use crate::games::sm::screens::{battle, r#box, chosen, langselect, lists, shop};
use crate::games::sm::{
    SUN_LAYOUT, ULTRA_LAYOUT, VersionLayout, apps, finder, msgwin, savedata, talk,
};

const INSTANCE: i64 = 0x0067206C;
const MANAGER: i64 = 0x34000000;
const VIEWS: i64 = 0x34001000;
const VIEW: i64 = 0x34002000;
const UTIL: i64 = 0x34003000;
const WINDOW: i64 = 0x34004000;
const TABLE: i64 = 0x34005000;
const LYTWK: i64 = 0x34006000;
const WORK: i64 = 0x34007000;
const DRAWN: i64 = 0x34008000;
const DRAWN_ARRAY: i64 = 0x34009000;
const EVENTS: i64 = 0x3400A000;
const EVENT: i64 = 0x3400B000;
const PROCESSES: i64 = 0x3400C000;
const RECORD: i64 = 0x3400D000;
const DATA: i64 = 0x3400E000;
const MODELS: i64 = 0x3400F000;
const RESIDENT: i64 = 0x34010000;
const PLACEMENT: i64 = 0x34011000;
const ACTOR: i64 = 0x34012000;
/// The field, up: its actors are read only while it is.
const FIELDMAP: i64 = 0x34013000;
/// The X menu's `MenuCursor`, and its own layout.
const CURSOR: i64 = 0x34014000;
const CURSOR_LYTWK: i64 = 0x34015000;
const CURSOR_WORK: i64 = 0x34016000;

fn names(memory: &Arc<FakeMemory>) -> Arc<ClassNames> {
    Arc::new(ClassNames::new(memory.clone(), CODE))
}

/// A GameManager on the field with the X menu's view up: its util, the util's window and one
/// layout, the same layout drawn, a talk running, the process manager, the models and a ball's
/// actor.
fn game(layout: VersionLayout) -> (Arc<FakeMemory>, HashMap<&'static str, i64>) {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let vtables: HashMap<&'static str, i64> = [
        "N3App9FieldMenu8MenuDrawE",
        talk::UTIL_CLASS,
        msgwin::CLASSES[0],
        lyt::DRAWINFO_CLASS,
        talk::EVENT,
        apps::MANAGER_CLASS,
        field::MANAGER,
        field::ITEM,
        chosen::CURSOR_CLASS,
    ]
    .into_iter()
    .map(|name| (name, classes.add(name)))
    .collect();
    memory.u32(INSTANCE, &[MANAGER]);
    for (at, value) in [
        (sm_anchors::VIEWS, VIEWS),
        (sm_anchors::EVENTS, EVENTS),
        (sm_anchors::PROCESSES, PROCESSES),
        (savedata::GAME_DATA, DATA),
        (sm_anchors::RESIDENT, RESIDENT),
        (layout.drawn, DRAWN),
        (sm_anchors::FIELDMAP, FIELDMAP),
    ] {
        memory.u32(MANAGER + at, &[value]);
    }
    memory.u32(VIEWS + 4, &[VIEW]);
    memory.u32(VIEW, &[vtables["N3App9FieldMenu8MenuDrawE"]]);
    memory.u32(VIEW + talk::UTIL, &[UTIL]);
    memory.u32(VIEW + 0xF0, &[CURSOR]);
    memory.u32(CURSOR, &[vtables[chosen::CURSOR_CLASS]]);
    memory.u32(CURSOR + chosen::CURSOR_LYTWK, &[CURSOR_LYTWK]);
    memory.u32(CURSOR_LYTWK + chosen::LYTWK_WORK, &[CURSOR_WORK]);
    memory.u32(
        CURSOR_WORK + lyt::WORK_DRAWINFO,
        &[vtables[lyt::DRAWINFO_CLASS]],
    );
    memory.u32(UTIL, &[vtables[talk::UTIL_CLASS]]);
    memory.u32(UTIL + sm_anchors::UTIL_WORKS, &[TABLE, 1]);
    memory.u32(UTIL + talk::UTIL_WINDOW, &[WINDOW]);
    memory.u32(WINDOW, &[vtables[msgwin::CLASSES[0]]]);
    memory.u32(TABLE, &[LYTWK, 0x0101]);
    memory.u32(LYTWK + chosen::LYTWK_WORK, &[WORK]);
    memory.u32(WORK + lyt::WORK_DRAWINFO, &[vtables[lyt::DRAWINFO_CLASS]]);
    // Filling list 0 now, so list 1 is the last frame drawn whole.
    memory.u32(DRAWN + 8, &[0, 0, 1, 0, DRAWN_ARRAY]);
    memory.u32(DRAWN_ARRAY, &[LYTWK]);
    memory.u32(EVENTS, &[EVENT]);
    memory.u32(EVENT, &[vtables[talk::EVENT]]);
    memory.u32(PROCESSES, &[vtables[apps::MANAGER_CLASS]]);
    memory.u32(PROCESSES + apps::RUNNING, &[RECORD]);
    memory.u32(DATA + sm_anchors::DATA_MODELS, &[MODELS]);
    memory.u32(MODELS, &[vtables[field::MANAGER]]);
    memory.u32(RESIDENT + sm_anchors::RESIDENT_PLACEMENT, &[PLACEMENT]);
    memory.u32(PLACEMENT + layout.actor_lists[0].0, &[ACTOR]);
    memory.u32(ACTOR, &[vtables[field::ITEM]]);
    (memory, vtables)
}

/// ADR-0034: the X menu's util, its window and its layout, there from the field's first second
/// and found by no sweep until the next whole one, are handed over as the chains reach them, each
/// checked by its class (sun_getting_starter, spike 325).
#[test]
fn test_the_game_manager_leads_to_what_the_readers_read() {
    for layout in [SUN_LAYOUT, ULTRA_LAYOUT] {
        let (memory, _vtables) = game(layout);
        let mut anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, layout);
        let found = anchors.poll().unwrap().expect("the chains lead somewhere");
        assert!(found.partial);
        let expected: HashMap<i64, String> = [
            (UTIL, talk::UTIL_CLASS),
            (WINDOW, msgwin::CLASSES[0]),
            (WORK + lyt::WORK_DRAWINFO, lyt::DRAWINFO_CLASS),
            (CURSOR_WORK + lyt::WORK_DRAWINFO, lyt::DRAWINFO_CLASS),
            (EVENT, talk::EVENT),
            (PROCESSES, apps::MANAGER_CLASS),
            (MODELS, field::MANAGER),
            (ACTOR, field::ITEM),
        ]
        .into_iter()
        .map(|(at, name)| (at, name.to_string()))
        .collect();
        let heap: HashMap<i64, String> = found.heap.into_iter().collect();
        assert_eq!(heap, expected, "{layout:?}");
        assert!(anchors.poll().unwrap().is_none());
    }
}

/// Through us_meeting_hau (spike 325): none from the wild battle's end to Hau, and his scene's
/// `Field::EventScriptCall` from the moment he ran up.
#[test]
fn test_an_event_holds_the_player_while_the_game_manager_s_stack_has_one_on_top() {
    let (memory, _vtables) = game(SUN_LAYOUT);
    let anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, SUN_LAYOUT);
    assert!(anchors.held().unwrap());
    memory.u32(EVENTS, &[0]);
    assert!(!anchors.held().unwrap());
}

/// Ultra Sun's action menu keeps its cursor hidden: the chains find the menu on the view list,
/// and its choice at +0x278 is read, the Parts pane of that button from where its version keeps
/// them, and only while the menu takes input (`battle.BattleMenus`).
///
/// Python casts None in for the menus' layouts, which this never reads: here layouts of the
/// same memory.
#[test]
fn test_the_action_menu_s_own_choice_is_its_chosen_button_while_it_takes_input() {
    let (act, pane) = (0x34017000, 0x34018000);
    for layout in [SUN_LAYOUT, ULTRA_LAYOUT] {
        let (memory, _vtables) = game(layout);
        let classes = FakeClasses::new(memory.clone());
        memory.u32(act, &[classes.add(battle::ACT_SELECT)]);
        memory.u32(VIEWS + 8, &[act]);
        memory.u32(act + battle::ACT_CHOSEN, &[2]);
        memory.u32(act + battle::ACT_STATE, &[battle::ACT_INPUT]);
        memory.u32(act + layout.act_buttons + 8, &[pane]);
        let names = names(&memory);
        let mut anchors = SunAnchors::with(memory.clone(), names.clone(), INSTANCE, layout);
        anchors.poll().unwrap();
        assert_eq!(anchors.act_view.get(), act, "{layout:?}");
        let layouts = Rc::new(Layouts::new(memory.clone(), names.clone(), sm_lyt::SHAPE));
        let menus = battle::BattleMenus::new(memory.clone(), names, layouts, layout.act_buttons);
        assert_eq!(menus.chosen(act).unwrap(), Some((act, pane)), "{layout:?}");
        memory.u32(act + battle::ACT_STATE, &[4]);
        assert_eq!(menus.chosen(act).unwrap(), None);
    }
}

/// The party list, a Pokémon's Switch and Restore, the Bag, its list built a follow before
/// it, and the item's confirmation (us_battle_bag): known while on the view list, and not once
/// gone.
#[test]
fn test_the_screens_a_battle_s_action_menu_stays_under_are_known_by_their_views() {
    let (memory, _vtables) = game(ULTRA_LAYOUT);
    // Past the classes `game` added, which a second allocator from its start would write over.
    let classes = FakeClasses::starting(memory.clone(), CODE.0 + 0x8000);
    let mut anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, ULTRA_LAYOUT);
    let mut views = sm_anchors::under_action();
    assert!(views.contains(&"N3app4tool12PaneListViewE".to_string()));
    views.sort();
    for (i, name) in views.into_iter().enumerate() {
        let view = 0x34019000 + 0x1000 * i as i64;
        memory.u32(view, &[classes.add(&name)]);
        memory.u32(VIEWS + 8, &[view]);
        anchors.poll().unwrap();
        assert!(anchors.over_action.get());
        memory.u32(VIEWS + 8, &[0]);
        anchors.poll().unwrap();
        assert!(!anchors.over_action.get());
    }
}

/// The Ultra games' festival's staff roll, over the field (us_champion's_chamber).
#[test]
fn test_the_staff_roll_is_known_while_on_the_view_list() {
    let (memory, _vtables) = game(ULTRA_LAYOUT);
    let classes = FakeClasses::starting(memory.clone(), CODE.0 + 0x8000);
    let mut anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, ULTRA_LAYOUT);
    memory.u32(0x34019000, &[classes.add(apps::STAFF_VIEW)]);
    memory.u32(VIEWS + 8, &[0x34019000]);
    anchors.poll().unwrap();
    assert_eq!(anchors.staff_view.get(), 0x34019000);
    memory.u32(VIEWS + 8, &[0]);
    anchors.poll().unwrap();
    assert_eq!(anchors.staff_view.get(), 0);
}

/// A list's view and a battle's move list, each while on the list (us_bag, us_battle_bag).
#[test]
fn test_the_views_that_say_their_button_are_those_on_the_view_list() {
    let (memory, _vtables) = game(ULTRA_LAYOUT);
    let classes = FakeClasses::starting(memory.clone(), CODE.0 + 0x8000);
    let mut anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, ULTRA_LAYOUT);
    anchors.poll().unwrap();
    assert!(anchors.choosing.borrow().is_empty());
    memory.u32(0x34019000, &[classes.add(lists::LIST_VIEW)]);
    memory.u32(0x3401A000, &[classes.add(&chosen::battle_moves())]);
    memory.u32(VIEWS + 8, &[0x34019000, 0x3401A000]);
    anchors.poll().unwrap();
    assert_eq!(
        *anchors.choosing.borrow(),
        [
            (0x34019000, lists::LIST_VIEW.to_string()),
            (0x3401A000, chosen::battle_moves())
        ]
    );
    memory.u32(VIEWS + 8, &[0, 0]);
    anchors.poll().unwrap();
    assert!(anchors.choosing.borrow().is_empty());
}

/// The summary's stats page, which its memo is drawn over, is its own view's layouts
/// (us_pc): their works while it is on the view list, and none once gone.
#[test]
fn test_the_summary_s_stats_page_is_known_by_its_view_s_layouts() {
    let (memory, _vtables) = game(ULTRA_LAYOUT);
    let classes = FakeClasses::new(memory.clone());
    let mut anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, ULTRA_LAYOUT);
    anchors.poll().unwrap();
    assert!(anchors.stats_works.borrow().is_empty());
    memory.u32(VIEW, &[classes.add(&sm_anchors::stats_page())]);
    anchors.poll().unwrap();
    assert_eq!(*anchors.stats_works.borrow(), HashSet::from([WORK]));
    memory.u32(VIEWS + 4, &[0]);
    anchors.poll().unwrap();
    assert!(anchors.stats_works.borrow().is_empty());
}

/// The hero select pushes the keyboard's frame on its own frame manager, no process of its own
/// (sun_opening, spike 325): its MainSystem is handed over as the chain reaches it.
#[test]
fn test_the_name_entry_is_reached_through_its_caller_s_frame_manager() {
    let (process, frames, record, frame, system) =
        (0x34019000, 0x3401A000, 0x3401B000, 0x3401C000, 0x3401D000);
    let (memory, _vtables) = game(SUN_LAYOUT);
    memory.u32(RECORD + apps::RECORD_PROCESS, &[process]);
    memory.u32(process + 0x28, &[frames]);
    memory.u32(frames + 0x10, &[record]);
    memory.u32(record + 0x10, &[frame]);
    memory.u32(frame + 0x1C, &[system]);
    memory.u32(
        system,
        &[FakeClasses::new(memory.clone()).add(sm_anchors::NAME_ENTRY)],
    );
    let found = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, SUN_LAYOUT)
        .poll_running(Some(&sm_anchors::hero_select()))
        .unwrap();
    assert!(found.as_ref().is_some_and(
        |found| found.heap.get(&system).map(String::as_str) == Some(sm_anchors::NAME_ENTRY)
    ));
}

/// A process's fields hold what its block held until it sets them: a language choice's draw
/// left where the PC Box's process keeps its own is not the language choice up.
#[test]
fn test_a_screen_s_chain_is_followed_only_while_its_own_process_runs() {
    let (process, frame, draw) = (0x34019000, 0x3401A000, 0x3401B000);
    let (memory, _vtables) = game(SUN_LAYOUT);
    memory.u32(RECORD + apps::RECORD_PROCESS, &[process]);
    memory.u32(process + 0x34, &[frame]);
    memory.u32(frame + 0x54, &[draw]);
    memory.u32(
        draw,
        &[FakeClasses::new(memory.clone()).add(langselect::CLASS)],
    );
    let mut anchors = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, SUN_LAYOUT);
    let found = anchors.poll_running(Some(r#box::PROCESS)).unwrap();
    assert!(
        found
            .as_ref()
            .is_none_or(|found| !found.heap.contains_key(&draw))
    );
    let found = anchors.poll_running(Some(langselect::PROCESS)).unwrap();
    assert!(
        found.as_ref().is_some_and(
            |found| found.heap.get(&draw).map(String::as_str) == Some(langselect::CLASS)
        )
    );
}

/// The Mart is an event whose +0x80 is its `ShopFrame`, the frame's +0x5c its `ShopDraw`: the
/// frame's row and the draw's item are read (us_pokemart).
#[test]
fn test_a_mart_s_frame_and_draw_are_reached_through_its_event() {
    let (frame, draw) = (0x3401E000, 0x3401F000);
    let (memory, _vtables) = game(SUN_LAYOUT);
    let classes = FakeClasses::new(memory.clone());
    memory.u32(EVENT + sm_anchors::SHOP_FRAME, &[frame]);
    memory.u32(frame, &[classes.add(shop::FRAME)]);
    memory.u32(frame + sm_anchors::FRAME_DRAW, &[draw]);
    memory.u32(draw, &[classes.add(shop::CLASS)]);
    let found = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, SUN_LAYOUT)
        .poll()
        .unwrap()
        .expect("found");
    assert_eq!(found.of(&[shop::FRAME, shop::CLASS]), vec![frame, draw]);
}

/// Acerola's trial's camera is an event over the script that fired it up (spike 347).
#[test]
fn test_the_poke_finder_is_reached_among_the_events() {
    let finder_event = 0x3401E000;
    let (memory, _vtables) = game(SUN_LAYOUT);
    memory.u32(EVENTS, &[finder_event]);
    let classes = FakeClasses::starting(memory.clone(), CODE.0 + 0x8000);
    memory.u32(finder_event, &[classes.add(finder::EVENT)]);
    memory.u32(finder_event + sm_anchors::EVENT_UNDER, &[EVENT]);
    let found = SunAnchors::with(memory.clone(), names(&memory), INSTANCE, SUN_LAYOUT)
        .poll()
        .unwrap()
        .expect("found");
    assert_eq!(found.of(&[finder::EVENT]), vec![finder_event]);
    assert_eq!(found.of(&[talk::EVENT]), vec![EVENT]);
}

/// A talk ended and another begun is news, the views' with it unchanged are not; and after
/// another app starts, everything is new again.
#[test]
fn test_a_group_whose_objects_changed_is_handed_over_whole() {
    let (memory, vtables) = game(SUN_LAYOUT);
    let mut anchors = SunAnchors::new(memory.clone(), names(&memory), INSTANCE);
    anchors.poll().unwrap();
    memory.u32(EVENTS, &[EVENT + 0x100]);
    memory.u32(EVENT + 0x100, &[vtables[talk::EVENT]]);
    let found = anchors.poll().unwrap().expect("a new talk");
    assert_eq!(
        found.heap,
        IndexMap::from([(EVENT + 0x100, talk::EVENT.to_string())])
    );
    anchors.started();
    let found = anchors.poll().unwrap().expect("everything new");
    assert!(found.heap.contains_key(&UTIL));
}

/// Before the game has built its GameManager, or with a view's util a pointer out of the heap
/// and the linear memory, nothing is handed over for it.
#[test]
fn test_nothing_is_read_through_a_pointer_out_of_sun_s_memory() {
    let memory = FakeMemory::new();
    let mut anchors = SunAnchors::new(memory.clone(), names(&memory), INSTANCE);
    assert!(anchors.poll().unwrap().is_none());
    let (memory, _vtables) = game(SUN_LAYOUT);
    memory.u32(VIEW + talk::UTIL, &[0x00001000]);
    let found = SunAnchors::new(memory.clone(), names(&memory), INSTANCE)
        .poll()
        .unwrap()
        .expect("the rest of the chains");
    assert!(!found.heap.contains_key(&UTIL) && !found.heap.contains_key(&WINDOW));
}

/// A work's byte saying it was drawn is never cleared, and the save question's Yes and No list
/// had its cursor said before the question it waited for (sun_title_options_save): the drawn
/// lists say what is drawn now. Both are read, every entry set: the one read whole is emptied
/// as the frame after next draws, and taken alone it dropped layouts (sun_meeting_hau).
#[test]
fn test_only_the_layouts_the_last_frames_drew_are_on_screen() {
    let (memory, _vtables) = game(SUN_LAYOUT);
    let anchors = SunAnchors::new(memory.clone(), names(&memory), INSTANCE);
    assert_eq!(anchors.drawn().unwrap(), Some(HashSet::from([WORK])));
    // Turned over between the head's read and the arrays': the whole list emptied, the other
    // filling again.
    let filling = 0x3400A800;
    memory.u32(DRAWN + 8, &[1, 0, 0, filling, DRAWN_ARRAY]);
    memory.u32(DRAWN_ARRAY, &[0]);
    memory.u32(filling, &[LYTWK]);
    assert_eq!(anchors.drawn().unwrap(), Some(HashSet::from([WORK])));
    memory.u32(filling, &[0]);
    assert_eq!(anchors.drawn().unwrap(), Some(HashSet::new()));
    assert_eq!(
        SunAnchors::new(FakeMemory::new(), names(&memory), INSTANCE)
            .drawn()
            .unwrap(),
        None
    );
}
