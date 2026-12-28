//! Sun and Moon tests: the heaps pa3ds may sweep, and dialogue read and said with its speaker, in a
//! fake laid out as spike 111 read the game.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use super::fake_emulator::FakeEmulator;
use super::fake_layouts::FakeLayouts;
use super::fake_memory::{CODE, FakeClasses, FakeMemory};
use super::fake_speech::Recorder;
use super::test_sm_summary::Panes;
use crate::core::SyncRefCell;
use crate::core::config::Ui;
use crate::core::discovery::Found;
use crate::core::heaps::{AHEAD, Block};
use crate::core::memory::{Memory, RpcMemory};
use crate::core::rpc::{MAX_READ, Process, Rpc, UdpRpc};
use crate::core::rtti::ClassNames;
use crate::core::speech::Speech;
use crate::core::words::{self, ENGLISH, Words};
use crate::games::common::announce::{Focus, SPEAKER_POLLS};
use crate::games::common::credits::{self, Credits, Source};
use crate::games::common::cursors::shared::cursors_off;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::msgwin as common_msgwin;
use crate::games::common::screen::{ScreenPoll, ScreenText};
use crate::games::common::screen_order::{by_rows, columns, in_rows, join, panels_of};
use crate::games::common::session::Profile;
use crate::games::sm::field::reader as field;
use crate::games::sm::heaps::{self, Heaps};
use crate::games::sm::lyt::{self, words_apart};
use crate::games::sm::profile::{Options, SunProfile};
use crate::games::sm::rom::text::SunText;
use crate::games::sm::screens::battle::stat_rows;
use crate::games::sm::screens::langselect::{self, LangSelectReader, Shown};
use crate::games::sm::screens::lists::counted_rows;
use crate::games::sm::screens::moved::Word;
use crate::games::sm::screens::party::{PLATE_LEVEL, levels_after_names};
use crate::games::sm::screens::shop::{self, ShopReader};
use crate::games::sm::screens::summary::{
    chart_stats, labelled_rows, labelled_rows_among, types_after_moves,
};
use crate::games::sm::screens::{bag, chosen};
use crate::games::sm::talk::Speakers;
use crate::games::sm::{SUN_LAYOUT, ULTRA_LAYOUT, VersionLayout, apps, msgwin, talk};
use crate::py::Result;

const TABLE: i64 = 0x08000000;
const WINDOW: i64 = 0x30001000;
const RECORDS: i64 = 0x30002000;
const BOXES: [i64; 2] = [0x30003000, 0x30004000];
const TYPED: [i64; 2] = [0x30005000, 0x30005400];
const TALK: i64 = 0x30006000;
const UTIL: i64 = 0x30006800;
const WINDOW_BUFFER: i64 = 0x30007000;
const NAME_BUFFER: i64 = 0x30007200;
const WINDOW_TEXT: i64 = 0x30008000;
const NAME_TEXT: i64 = 0x30009000;
const SCROLL: &str = "\u{10}\u{1}븀";

type Span = (i64, i64);

/// A fake's pages as the fake emulator serves them, a read's worth each.
fn served(memory: &FakeMemory) -> HashMap<i64, Vec<u8>> {
    let mut pages = HashMap::new();
    for (base, page) in memory.pages() {
        for at in (0..page.len()).step_by(MAX_READ as usize) {
            let end = (at + MAX_READ as usize).min(page.len());
            pages.insert(base + at as i64, page[at..end].to_vec());
        }
    }
    pages
}

fn connect(emu: &FakeEmulator) -> Arc<dyn Rpc> {
    Arc::new(UdpRpc::connect(emu.port()).unwrap())
}

/// A `CTRExpHeap` at `at` with this id and first used block, and its entry in the table.
/// Returns its head.
fn heap(
    memory: &FakeMemory,
    vtable: i64,
    at: i64,
    ident: i64,
    used: i64,
    child: i64,
    sibling: i64,
) -> i64 {
    memory.u32(at, &[vtable]);
    memory.u32(at + heaps::ID, &[ident]);
    let head = at + heaps::HEAD;
    memory.write(head, heaps::EXPH);
    memory.u32(head + heaps::NEXT, &[sibling, child]);
    memory.u32(head + heaps::USED, &[used]);
    memory.u32(TABLE + ident * heaps::ENTRY, &[at]);
    head
}

/// A used block's header at `at`. Returns what it holds, as (start, end).
fn block(memory: &FakeMemory, at: i64, size: i64, following: i64) -> Span {
    memory.u16(at, heaps::USED_BLOCK);
    memory.u32(at + heaps::BLOCK_SIZE, &[size]);
    memory.u32(at + heaps::BLOCK_NEXT, &[following]);
    (at + heaps::BLOCK_HEADER, at + heaps::BLOCK_HEADER + size)
}

fn names(memory: &Arc<FakeMemory>) -> Arc<ClassNames> {
    Arc::new(ClassNames::new(memory.clone(), CODE))
}

#[test]
fn test_only_small_blocks_under_the_dialogue_heaps_are_swept() {
    // The GPU's buffers sit between Sun's heaps and inside them, as one of the field's 529 KB
    // blocks: reading them took the emulator down (spike 111).
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    let window = block(&memory, 0x30001000, 0x114, 0x30002000);
    block(&memory, 0x30002000, 0x81280, 0x30100000); // the GPU's
    block(&memory, 0x30100000, 0x200, 0); // holds the child heap below
    let talk_window = block(&memory, 0x30200000, 0xE4, 0);
    let elsewhere = block(&memory, 0x30300000, 0x40, 0);
    let sibling = heap(&memory, ctr, 0x302FFF00, 0x21, 0x30300000, 0, 0);
    let child = heap(&memory, ctr, 0x30100010, 0x30, 0x30200000, 0, 0);
    heap(&memory, ctr, 0x30000000, 5, 0x30001000, child, sibling);
    heap(&memory, ctr, 0x31000000, 7, 0x30300000, 0, 0);
    memory.u32(TABLE + 0x0B * heaps::ENTRY, &[0x31000000]); // its own id says 7
    let emu = FakeEmulator::new(served(&memory));
    let rpc = connect(&emu);
    let mut spans = Heaps::new(rpc, names(&memory)).spans().unwrap();
    spans.sort();
    assert_eq!(spans, [window, talk_window]);
    assert!(!spans.contains(&elsewhere));
}

/// An `Rpc` that keeps every read it is asked for.
struct Reads {
    rpc: Arc<dyn Rpc>,
    asked: SyncRefCell<Vec<Span>>,
}

impl Reads {
    fn new(rpc: Arc<dyn Rpc>) -> Arc<Reads> {
        Arc::new(Reads {
            rpc,
            asked: SyncRefCell::new(Vec::new()),
        })
    }
}

impl Rpc for Reads {
    fn read(&self, address: i64, size: i64) -> Result<Vec<u8>> {
        self.asked.borrow_mut().push((address, size));
        self.rpc.read(address, size)
    }

    fn read_each(&self, reads: &[(i64, i64)]) -> Result<IndexMap<i64, Vec<u8>>> {
        self.asked.borrow_mut().extend_from_slice(reads);
        self.rpc.read_each(reads)
    }

    fn reply_seconds(&self) -> f64 {
        self.rpc.reply_seconds()
    }

    fn unsure(&self) -> bool {
        self.rpc.unsure()
    }

    fn confirm(&self) -> Result<bool> {
        self.rpc.confirm()
    }

    fn attach(&self) -> Result<Process> {
        self.rpc.attach()
    }
}

/// A block a round took 7 s in the PC Box (spike 361). A walk goes on through what it read until
/// it leaves it, and keeps each small block's body, not a large one's.
#[test]
fn test_a_walk_reads_on_past_each_block_it_comes_to() {
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    let first = block(&memory, 0x30001000, 0x30, 0x30001040);
    let second = block(&memory, 0x30001040, 0x500, 0x30001550);
    block(&memory, 0x30001550, 0x81280, 0x300827F0);
    let last = block(&memory, 0x300827F0, 0x20, 0); // over the end of its page
    memory.write(first.0, b"first");
    memory.write(second.0 + 0x4F0, b"second's end");
    memory.write(last.0 + 4, b"last");
    heap(&memory, ctr, 0x30000000, 5, 0x30001000, 0, 0);
    let emu = FakeEmulator::new(served(&memory));
    let reads = Reads::new(connect(&emu));
    let walked = Heaps::new(reads.clone(), names(&memory))
        .walk(None, heaps::CHUNK)
        .unwrap();
    assert_eq!(walked.spans, [first, second, last]);
    assert!(walked.bodies[&first.0].starts_with(b"first"));
    assert_eq!(walked.bodies[&second.0][0x4F0..0x4FC], b"second's end"[..]);
    assert_eq!(walked.bodies[&last.0][4..8], b"last"[..]);
    let sizes: IndexMap<i64, usize> = walked
        .bodies
        .iter()
        .map(|(&start, body)| (start, body.len()))
        .collect();
    assert_eq!(
        sizes,
        IndexMap::from([(first.0, 0x30), (second.0, 0x500), (last.0, 0x20)])
    );
    let mut walk_reads: Vec<Span> = reads
        .asked
        .borrow()
        .iter()
        .copied()
        .filter(|read| read.0 >= 0x30001000)
        .collect();
    walk_reads.sort();
    let pages: Vec<Span> = [0x30001000, 0x30082400]
        .into_iter()
        .flat_map(|start| (0..AHEAD).map(move |page| (start + page * 0x400, 0x400)))
        .collect();
    assert_eq!(walk_reads, pages);
}

#[test]
fn test_a_block_that_runs_past_what_was_read_is_read_from_its_start() {
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    let ahead = AHEAD * 0x400;
    let first = block(&memory, 0x30001000, 0x20, 0x30001000 + ahead - 0x20);
    let second = block(&memory, 0x30001000 + ahead - 0x20, 0x1000, 0);
    memory.write(second.1 - 4, b"end!");
    heap(&memory, ctr, 0x30000000, 5, 0x30001000, 0, 0);
    let emu = FakeEmulator::new(served(&memory));
    let walked = Heaps::new(connect(&emu), names(&memory))
        .walk(None, heaps::CHUNK)
        .unwrap();
    assert_eq!(walked.spans, [first, second]);
    assert!(walked.bodies[&second.0].ends_with(b"end!"));
}

#[test]
fn test_the_field_s_own_blocks_are_not_walked_but_the_heaps_inside_it_are() {
    // Heap 0x21's own blocks are the rendering engine's, four of every five round trips of a walk
    // on Route 1, and its actors are in 0x45 inside it (sun_4.ctm, 2026-09-26).
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    block(&memory, 0x30101000, 0x40, 0x30101050);
    block(&memory, 0x30101050, 0x200, 0x30102000); // holds the actors' heap
    let actor = block(&memory, 0x30200000, 0x24, 0);
    let actors = heap(&memory, ctr, 0x30101060, 0x45, 0x30200000, 0, 0);
    let field = heap(&memory, ctr, 0x30100000, 0x21, 0x30101000, actors, 0);
    heap(&memory, ctr, 0x30000000, 5, 0, field, 0);
    let emu = FakeEmulator::new(served(&memory));
    let reads = Reads::new(connect(&emu));
    let spans = Heaps::new(reads.clone(), names(&memory)).spans().unwrap();
    assert_eq!(spans, [actor]);
    let asked: Vec<i64> = reads.asked.borrow().iter().map(|read| read.0).collect();
    assert!(!asked.contains(&0x30101000) && !asked.contains(&0x30101050));
}

#[test]
fn test_a_walk_polls_as_it_goes() {
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    for at in (0x30001000..0x30101000).step_by(0x10000) {
        let following = if at != 0x300F1000 { at + 0x10000 } else { 0 };
        block(&memory, at, 0x30, following);
    }
    heap(&memory, ctr, 0x30000000, 5, 0x30001000, 0, 0);
    let polls = RefCell::new(Vec::new());
    let emu = FakeEmulator::new(served(&memory));
    let rpc = connect(&emu);
    let walked = Heaps::new(rpc, names(&memory))
        .walk(Some(&|| polls.borrow_mut().push(1)), 4 * AHEAD)
        .unwrap();
    assert_eq!(walked.spans.len(), 16);
    assert_eq!(polls.borrow().len(), 3);
}

/// Naming Rowlet, a walk met a block freed after the one before it was read, and lost the X
/// menu's `G2DUtil` further down the list until the next whole sweep, 30 s on
/// (sun_getting_starter): the heap is walked again, and each block is kept once.
#[test]
fn test_a_heap_whose_block_is_freed_mid_walk_is_walked_again_from_its_head() {
    let memory = FakeMemory::new();
    let ctr = FakeClasses::new(memory.clone()).add(heaps::CLASS);
    let first = block(&memory, 0x30001000, 0x30, 0x30001040);
    let second = block(&memory, 0x30001040, 0x30, 0x30001080);
    let menu = block(&memory, 0x30001080, 0x30, 0);
    heap(&memory, ctr, 0x30000000, 5, 0x30001000, 0, 0);
    let taken_again = served(&memory);
    memory.u16(0x30001040, 0x4652); // 'RF', a free block's mark
    let rounds = RefCell::new(Vec::new());
    let emu = FakeEmulator::new(served(&memory));
    let rpc = connect(&emu);
    let between = || {
        rounds.borrow_mut().push(1);
        if rounds.borrow().len() == 2 {
            emu.clear_pages();
            for (at, data) in &taken_again {
                emu.set_page(*at, data.clone());
            }
        }
    };
    let walked = Heaps::new(rpc, names(&memory))
        .walk(Some(&between), 1)
        .unwrap();
    assert_eq!(walked.spans, [first, second, menu]);
}

fn buffer(memory: &FakeMemory, buffer: i64, text_at: i64, text: &str) -> i64 {
    let raw: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    memory.write(text_at, &[raw.clone(), vec![0, 0]].concat());
    memory.u32(buffer + 4, &[text_at]);
    memory.u16(buffer + 0x0A, raw.len() as i64 / 2);
    buffer
}

/// Sun's field box: a two-line message window, and the talk window with the speaker's plate.
struct Scene {
    memory: Arc<FakeMemory>,
    recorder: Rc<Recorder>,
}

impl Scene {
    fn new() -> Scene {
        let memory = FakeMemory::new();
        let classes = FakeClasses::new(memory.clone());
        let textbox = classes.add("N2nw3lyt7TextBoxE");
        let window_class = classes.add(msgwin::CLASSES[0]);
        let talk_class = classes.add(talk::CLASS);
        let util_class = classes.add(talk::UTIL_CLASS);
        memory.u32(WINDOW, &[window_class]);
        memory.u32(WINDOW + common_msgwin::LINES, &[RECORDS]);
        memory.u32(WINDOW + common_msgwin::MESSAGE, &[WINDOW_BUFFER]);
        memory.write(WINDOW + common_msgwin::LINE_COUNT, &[2, 1]);
        for (i, r#box) in BOXES.into_iter().enumerate() {
            memory.u32(RECORDS + i as i64 * common_msgwin::LINE_RECORD, &[r#box]);
            memory.u32(r#box, &[textbox]);
            memory.u32(r#box + msgwin::TEXT, &[TYPED[i]]);
            memory.u32(
                r#box + msgwin::TAG_PROCESSOR,
                &[WINDOW + common_msgwin::TAG_PROCESSOR],
            );
            memory.u16(r#box + msgwin::CAPACITY, 55);
        }
        memory.u32(TALK, &[talk_class]);
        memory.u32(TALK + talk::UTIL, &[UTIL]);
        memory.u32(TALK + talk::SPEAKER, &[NAME_BUFFER]);
        memory.u32(UTIL, &[util_class]);
        memory.u32(UTIL + talk::UTIL_WINDOW, &[WINDOW]);
        Scene {
            memory,
            recorder: Recorder::new(),
        }
    }

    fn message(&self, text: &str, speaker: &str) {
        buffer(&self.memory, WINDOW_BUFFER, WINDOW_TEXT, text);
        buffer(&self.memory, NAME_BUFFER, NAME_TEXT, speaker);
    }

    fn r#type(&self, line: usize, text: &str) {
        let raw: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        self.memory
            .write(TYPED[line], &[raw.clone(), vec![0, 0]].concat());
        self.memory
            .u16(BOXES[line] + msgwin::LENGTH, raw.len() as i64 / 2);
    }

    /// Type these lines, then poll a profile reading the scene from its first frame, whose
    /// sweep found `swept`, and a sweep of the blocks just allocated `then`.
    fn said(&self, typing: &[(usize, &str)], swept: &[i64], then: &[i64]) -> Vec<String> {
        for &(line, text) in typing {
            self.r#type(line, text);
        }
        let classes = HashMap::from([
            (WINDOW, msgwin::CLASSES[0]),
            (TALK, talk::CLASS),
            (UTIL, talk::UTIL_CLASS),
        ]);
        let found = |at: &[i64], partial: bool| Found {
            heap: at.iter().map(|at| (*at, classes[at].to_string())).collect(),
            partial,
            ..Found::default()
        };
        let emu = FakeEmulator::new(served(&self.memory));
        let rpc = connect(&emu);
        let memory: Arc<dyn Memory> = Arc::new(RpcMemory::new(rpc));
        let names = Arc::new(ClassNames::new(memory.clone(), CODE));
        let profile = SunProfile::new(
            memory,
            names,
            Rc::new(Speech::plain(self.recorder.clone())),
            Rc::new(|_line: &str| {}),
        );
        profile.track(&found(swept, false)).unwrap();
        if !then.is_empty() {
            profile.track(&found(then, true)).unwrap();
        }
        // A first page with no name waits `SPEAKER_POLLS` for one: polled through them.
        for _ in 0..SPEAKER_POLLS + 1 {
            profile.poll_dialogue().unwrap();
        }
        self.recorder.spoken()
    }
}

#[test]
fn test_a_page_is_said_with_the_name_on_its_plate() {
    let scene = Scene::new();
    scene.message(
        &format!("Ahhh! Can't you just feel that warmth?{SCROLL}\nIt's so warm and bright here!"),
        "Mom",
    );
    assert_eq!(
        scene.said(&[(0, "Ahhh!")], &[WINDOW, TALK], &[]),
        ["Mom: Ahhh! Can't you just feel that warmth?"]
    );
}

/// A scrolled page leaves the line before it in the other box: "The first day spent under
/// Alola's sun!" stayed while "It's so warm and bright here!" was typed (spike 111). A window up
/// before reading starts is joined at the page on screen.
#[test]
fn test_the_page_on_screen_is_the_one_its_typed_line_begins() {
    let scene = Scene::new();
    scene.message(
        &format!(
            "Ahhh! Can't you just feel that warmth?\nThe first day spent!{SCROLL}\nIt's so warm and bright here!"
        ),
        "",
    );
    assert_eq!(
        scene.said(
            &[(0, "It's so"), (1, "The first day spent!")],
            &[WINDOW, TALK],
            &[]
        ),
        ["It's so warm and bright here!"]
    );
}

#[test]
fn test_a_talk_window_showing_another_window_names_nobody() {
    let scene = Scene::new();
    scene.message("Hang on, now. Gimme just a sec...", "Mom");
    scene
        .memory
        .u32(UTIL + talk::UTIL_WINDOW, &[WINDOW + 0x1000]);
    assert_eq!(
        scene.said(&[(0, "Hang")], &[WINDOW, TALK], &[]),
        ["Hang on, now. Gimme just a sec..."]
    );
}

/// The field's util outlives each conversation, and points at the window the moment it is
/// built; the sweeps reached Mom's first window six seconds after its first page (spike 111).
#[test]
fn test_a_window_its_util_holds_is_read_before_any_sweep_finds_it() {
    let scene = Scene::new();
    scene.message("Ahhh! Can't you just feel that warmth?", "Mom");
    assert_eq!(
        scene.said(&[(0, "Ahhh!")], &[TALK, UTIL], &[]),
        ["Mom: Ahhh! Can't you just feel that warmth?"]
    );
}

/// The Bag's list was known a follow of the chains before the layout its cursor is in, and was
/// read whole as it opened, every item with its level.
///
/// Python stands in for the chains and counts their follows; here a GameManager drew the two
/// works, and the one not built is built later, which only another follow would find.
#[test]
fn test_a_layout_the_bag_draws_and_not_known_is_looked_for_at_once() {
    let memory = FakeMemory::new();
    let fake = FakeLayouts::with_shape(&memory, &FakeClasses::new(memory.clone()), lyt::SHAPE);
    let (work, _group) = fake.screen(0x30010000);
    let unbuilt = 0x30020000;
    let (instance, manager, drawn, list) = (0x0067206C, 0x34000000, 0x34008000, 0x34009000);
    let lytwks = [0x34006000, 0x34007000];
    memory.u32(instance, &[manager]);
    memory.u32(manager + SUN_LAYOUT.drawn, &[drawn]);
    memory.u32(drawn + 8, &[0, 0, 1, 0, list]);
    memory.u32(list, &lytwks);
    for (lytwk, work) in lytwks.into_iter().zip([work, unbuilt]) {
        memory.u32(lytwk + chosen::LYTWK_WORK, &[work]);
    }
    let reads: Arc<dyn Memory> = memory.clone();
    let profile = SunProfile::with(
        reads.clone(),
        Arc::new(ClassNames::new(reads, CODE)),
        Rc::new(Speech::plain(Recorder::new())),
        Rc::new(|_line: &str| {}),
        Options {
            game_manager: Some(instance),
            ..Options::default()
        },
    );
    // No other screen's is: each has its words come in an order of its own.
    profile.poll_screen().unwrap();
    assert!(!profile.layouts.works().contains_key(&work));
    *profile.app.borrow_mut() = Some(bag::PROCESS.to_string());
    profile.poll_screen().unwrap();
    assert!(profile.layouts.works().contains_key(&work));
    // One still not known is not looked for again at every poll.
    fake.screen(unbuilt);
    profile.poll_screen().unwrap();
    assert!(!profile.layouts.works().contains_key(&unbuilt));
    // It is once it has gone and come back.
    memory.u32(list, &[lytwks[0], 0]);
    profile.poll_screen().unwrap();
    memory.u32(list, &lytwks);
    profile.poll_screen().unwrap();
    assert!(profile.layouts.works().contains_key(&unbuilt));
}

/// The Ultra games' festival has the staff's names over the field, whose app goes on running: the
/// credits are told their own runs while that view is on the list, and the field once it is not
/// (us_champion's_chamber).
///
/// The Python stands in for the credits and the anchors; here they are the real ones, the game with
/// no GameManager to follow. The credits ask for their words once as their own runs, and leave a
/// name out of the screen until another does.
#[test]
fn test_the_festival_s_staff_roll_is_the_credits_while_it_is_up() {
    let memory: Arc<dyn Memory> = FakeMemory::new();
    let asked = Rc::new(Cell::new(0));
    let load = {
        let asked = asked.clone();
        move |_read: credits::Read, _missing: &str| {
            asked.set(asked.get() + 1);
            Ok(Some(credits::Words {
                own: "en".to_string(),
                names: vec!["Ann Example".to_string()],
                songs: IndexMap::new(),
            }))
        }
    };
    let source = Source {
        app: apps::CREDITS,
        archives: IndexMap::new(),
        names: 0,
        song: None,
    };
    let ui = Ui {
        credits_names: false,
        ..Ui::default()
    };
    let profile = SunProfile::with(
        memory.clone(),
        Arc::new(ClassNames::new(memory, CODE)),
        Rc::new(Speech::plain(Recorder::new())),
        Rc::new(|_line: &str| {}),
        Options {
            game_manager: Some(0x0067206C),
            credits: Some(Credits::new(
                source,
                &ui,
                Rc::new(load),
                None,
                Rc::new(|_line: &str| {}),
            )),
            ..Options::default()
        },
    );
    let rolling = |view: i64| {
        let anchors = profile.anchors.as_ref().unwrap().borrow();
        anchors.staff_view.set(view);
    };
    let said = || {
        let shown = ScreenPoll {
            texts: vec![ScreenText::new(1, "Ann Example", false)],
            ..ScreenPoll::default()
        };
        let credits = profile.credits.as_ref().unwrap().borrow();
        credits.heard(shown).texts.len()
    };
    profile.poll_app().unwrap();
    assert_eq!((asked.get(), said()), (0, 1));
    rolling(0x30010000);
    profile.poll_app().unwrap();
    assert_eq!((asked.get(), said()), (1, 0));
    profile.poll_app().unwrap();
    assert_eq!((asked.get(), said()), (1, 0));
    rolling(0);
    profile.poll_app().unwrap();
    assert_eq!((asked.get(), said()), (1, 1));
}

/// A script event, its block's header `OBJECT` and a header before it.
const EVENT: i64 = 0x3000A030;
const SPOKEN_TO: i64 = 0x3000B000;

/// Iki Town's people have no plate: the script talking to one runs points at their move
/// model, and a scene's at nobody (spike 320).
#[test]
fn test_a_page_with_no_plate_names_whoever_was_spoken_to_with_a() {
    let scene = Scene::new();
    scene.message("My Rockruff is the best bodyguard ever!", "");
    let event_class = FakeClasses::starting(scene.memory.clone(), CODE.0 + 0x8000).add(talk::EVENT);
    scene.memory.u16(
        EVENT - field::OBJECT - heaps::BLOCK_HEADER,
        heaps::USED_BLOCK,
    );
    scene.memory.u32(EVENT, &[event_class]);
    scene.memory.u32(EVENT + talk::EVENT_MODEL, &[SPOKEN_TO]);
    let memory: Arc<dyn Memory> = scene.memory.clone();
    let names = Arc::new(ClassNames::new(memory.clone(), CODE));
    let speakers = Speakers::with(
        memory,
        names,
        Rc::new(|model| Ok((model == SPOKEN_TO).then(|| "Little boy".to_string()))),
        None,
    );
    speakers.track([TALK], false, [EVENT], None);
    assert_eq!(
        speakers.name_for(WINDOW).unwrap().as_deref(),
        Some("Little boy")
    );
    // A scene's script was spoken to for nobody.
    scene.memory.u32(EVENT + talk::EVENT_MODEL, &[0]);
    assert_eq!(speakers.name_for(WINDOW).unwrap(), None);
    // Nor is a script whose block has been freed, though its bytes still say who it was.
    scene.memory.u32(EVENT + talk::EVENT_MODEL, &[SPOKEN_TO]);
    let header = EVENT - field::OBJECT - heaps::BLOCK_HEADER;
    scene.memory.u16(header, 0x4652); // 'RF', a free block's
    assert_eq!(speakers.name_for(WINDOW).unwrap(), None);
    scene.memory.u16(header, heaps::USED_BLOCK);
    // The plate's name comes first, and once one has shown under a script, its pages with none
    // are not its person's: Nebby's "Pew!" in the scene Hau ran up to start (sun_meeting_hau).
    buffer(&scene.memory, NAME_BUFFER, NAME_TEXT, "Hala");
    assert_eq!(speakers.name_for(WINDOW).unwrap().as_deref(), Some("Hala"));
    buffer(&scene.memory, NAME_BUFFER, NAME_TEXT, "");
    assert_eq!(speakers.name_for(WINDOW).unwrap(), None);
}

/// The Rotom Dex speaks in the field menu's own message window, which no talk window points
/// at: the window its util's +0x34 points at (spike 324, sun_kukui_research_lab_2). Found from the
/// blocks a sweep read, so a page there costs no read.
#[test]
fn test_a_line_in_the_field_menus_window_is_rotoms() {
    let (menu, util): (i64, i64) = (0x31802600, 0x3181A33C);
    let (mut menu_body, mut util_body) = (vec![0u8; 0xDC], vec![0u8; 0x64]);
    let (at, window_at) = (
        (field::OBJECT + talk::MENU_UTIL) as usize,
        (field::OBJECT + talk::UTIL_WINDOW) as usize,
    );
    menu_body[at..at + 4].copy_from_slice(&(util as u32).to_le_bytes());
    util_body[window_at..window_at + 4].copy_from_slice(&(WINDOW as u32).to_le_bytes());
    let pages: IndexMap<i64, Vec<u8>> = IndexMap::from([
        (menu - field::OBJECT, menu_body),
        (util - field::OBJECT, util_body),
    ]);
    let found = Found {
        pages: pages.clone(),
        heap: IndexMap::from([
            (menu, talk::MENU_CLASS.to_string()),
            (util, talk::UTIL_CLASS.to_string()),
        ]),
        partial: false,
    };
    assert_eq!(talk::menu_window(&found).unwrap(), Some(WINDOW));
    let unread = Found {
        pages,
        heap: IndexMap::from([(menu, talk::MENU_CLASS.to_string())]),
        partial: false,
    };
    assert_eq!(talk::menu_window(&unread).unwrap(), None);
    let memory = FakeMemory::new();
    let memory: Arc<dyn Memory> = memory;
    let speakers = Speakers::with(
        memory.clone(),
        Arc::new(ClassNames::new(memory, CODE)),
        Rc::new(|_model| Ok(None)),
        Some("Rotom".to_string()),
    );
    speakers.track([], false, [], talk::menu_window(&found).unwrap());
    assert_eq!(speakers.name_for(WINDOW).unwrap().as_deref(), Some("Rotom"));
    assert_eq!(speakers.name_for(WINDOW + 0x100).unwrap(), None);
    // A sweep of new blocks that finds no menu keeps it; a whole sweep with none forgets it.
    speakers.track([], true, [], None);
    assert_eq!(speakers.name_for(WINDOW).unwrap().as_deref(), Some("Rotom"));
    speakers.track([], false, [], None);
    assert_eq!(speakers.name_for(WINDOW).unwrap(), None);
}

const FILE_51: [&str; 19] = [
    "",
    "Use the +Control Pad to select a language.",
    "",
    "Would you like to start the game?",
    "Play the game in",
    "Selected language",
    "",
    "",
    "English",
    "Spanish",
    "French",
    "German",
    "Italian",
    "Japanese",
    "Korean",
    "Simplified Chinese Characters",
    "Traditional Chinese Characters",
    "Begin game",
    "Select language",
];
const DRAW: i64 = 0x302EF5B0;

/// The language choice's upper screen, and a reader of it with file 51's words.
struct Choosing {
    memory: Arc<FakeMemory>,
    language: i64,
    reader: LangSelectReader,
}

impl Choosing {
    fn new() -> Choosing {
        Choosing::laid_out(SUN_LAYOUT)
    }

    /// `Choosing(layout)`.
    fn laid_out(layout: VersionLayout) -> Choosing {
        let memory = FakeMemory::new();
        let draw_class = FakeClasses::new(memory.clone()).add(langselect::CLASS);
        memory.u32(DRAW, &[draw_class]);
        let text = SunText::new(IndexMap::from([(
            langselect::TEXT_FILE,
            FILE_51.iter().map(|line| line.to_string()).collect(),
        )]));
        let mut reader = LangSelectReader::new(
            memory.clone(),
            Arc::new(ClassNames::new(memory.clone(), CODE)),
            Some(Rc::new(text)),
            layout,
        );
        reader.track([DRAW], false);
        Choosing {
            memory,
            language: layout.chosen_language,
            reader,
        }
    }

    fn show(&mut self, screen: i64, language: i64, choice: i64) -> Option<Shown> {
        self.memory
            .write(DRAW + langselect::SCREEN, &[screen as u8]);
        self.memory
            .write(DRAW + self.language, &[language as u8, choice as u8]);
        self.reader.poll().unwrap()
    }
}

fn focus(label: &str, index: i64, count: i64, opened: bool) -> Focus {
    Focus {
        source: DRAW,
        label: label.to_string(),
        index,
        count,
        opened,
    }
}

#[test]
fn test_the_language_list_says_its_title_the_language_under_its_cursor_and_its_help() {
    let mut choosing = Choosing::new();
    let shown = choosing.show(langselect::LIST, 2, 0);
    assert_eq!(
        shown,
        Some(Shown {
            title: Some("Play the game in".to_string()),
            focus: focus("French", 2, 9, true),
            help: Some("Use the +Control Pad to select a language.".to_string()),
        })
    );
    assert_eq!(choosing.show(langselect::LIST, 2, 0), None);
    assert_eq!(
        choosing.show(langselect::LIST, 8, 0),
        Some(Shown {
            title: None,
            focus: focus("Traditional Chinese Characters", 8, 9, false),
            help: None,
        })
    );
}

/// A cursor over the upper screen's `Button_00` was said "button" the poll before (us_opening).
#[test]
fn test_the_language_choice_is_this_reader_s_screen_before_it_shows_which_screen_it_is() {
    let mut choosing = Choosing::new();
    assert!(choosing.reader.showing(), "handed over, before any poll");
    assert_eq!(choosing.show(0xFF, 0, 0), None);
    assert!(choosing.reader.showing());
    choosing.reader.track([], false);
    choosing.reader.poll().unwrap();
    assert!(!choosing.reader.showing());
}

/// Compared file by file: 43 holds "Back", the step is between 52 and 53, and 76 names the
/// Pelago's Raft Hut.
#[test]
fn test_ultra_sun_s_text_files_are_four_on_and_from_53_five() {
    let found = [25, 26, 43, 52, 53, 76, 121].map(|file| ULTRA_LAYOUT.system(file));
    assert_eq!(found, [25, 30, 47, 56, 58, 81, 126]);
}

#[test]
fn test_ultra_sun_s_language_choice_keeps_its_language_four_bytes_on() {
    let mut choosing = Choosing::laid_out(ULTRA_LAYOUT);
    let shown = choosing.show(langselect::LIST, 2, 0);
    assert!(shown.is_some_and(|shown| shown.focus.label == "French"));
}

#[test]
fn test_the_confirmation_says_the_language_chosen_and_then_each_choice_moved_to() {
    let mut choosing = Choosing::new();
    choosing.show(langselect::LIST, 0, 0);
    let shown = choosing.show(langselect::CONFIRM, 0, 0);
    assert_eq!(
        shown,
        Some(Shown {
            title: Some("Selected language: English".to_string()),
            focus: focus("Begin game", 0, 2, true),
            help: Some("Would you like to start the game?".to_string()),
        })
    );
    assert_eq!(
        choosing.show(langselect::CONFIRM, 0, 1),
        Some(Shown {
            title: None,
            focus: focus("Select language", 1, 2, false),
            help: None,
        })
    );
}

#[test]
fn test_nothing_is_said_once_the_choice_is_gone() {
    let mut choosing = Choosing::new();
    choosing.show(langselect::LIST, 0, 0);
    choosing.memory.u32(DRAW, &[0]);
    assert_eq!(choosing.show(langselect::LIST, 1, 0), None);
}

/// Ultra Sun's `ShopDraw` keeps the item at +0xc4 (spike 317); moving says the next one.
#[test]
fn test_a_mart_s_list_says_the_item_under_its_cursor_by_its_number() {
    let memory = FakeMemory::new();
    memory.u32(DRAW, &[FakeClasses::new(memory.clone()).add(shop::CLASS)]);
    let mut items = vec![String::new(); 4];
    items.push("Poké Ball".to_string());
    items.extend(vec![String::new(); 12]);
    items.extend(["Potion".to_string(), "Antidote".to_string()]);
    let mut reader = ShopReader::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Some(Rc::new(SunText::new(IndexMap::from([(
            shop::ITEM_NAMES,
            items,
        )])))),
        ULTRA_LAYOUT.shop_item,
    );
    reader.track([DRAW], false);
    let item = DRAW + 0xC4;
    let focus = |label: &str, opened: bool| Focus {
        source: DRAW,
        label: label.to_string(),
        index: 0,
        count: 0,
        opened,
    };
    memory.write(item, &4u16.to_le_bytes());
    assert_eq!(
        reader.poll(|_| Ok(String::new())).unwrap(),
        Some(focus("Poké Ball", true))
    );
    assert_eq!(reader.poll(|_| Ok(String::new())).unwrap(), None);
    memory.write(item, &18u16.to_le_bytes());
    assert_eq!(
        reader.poll(|_| Ok(String::new())).unwrap(),
        Some(focus("Antidote", false))
    );
    memory.u32(DRAW, &[0]);
    assert_eq!(reader.poll(|_| Ok(String::new())).unwrap(), None);
}

/// Past the last item `ShopDraw` keeps that item (us_pokemart); `ShopFrame`'s row and the rows
/// scrolled past add up to the items there, and that row's word is said.
#[test]
fn test_a_mart_s_quit_is_said_by_the_word_on_its_row() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let frame = DRAW + 0x400;
    memory.u32(DRAW, &[classes.add(shop::CLASS)]);
    memory.u32(frame, &[classes.add(shop::FRAME)]);
    let mut items = vec![String::new(); 4];
    items.push("Poké Ball".to_string());
    let mut reader = ShopReader::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Some(Rc::new(SunText::new(IndexMap::from([(
            shop::ITEM_NAMES,
            items,
        )])))),
        ULTRA_LAYOUT.shop_item,
    );
    reader.track([DRAW, frame], false);
    memory.write(DRAW + 0xC4, &4u16.to_le_bytes());
    memory.u32(frame + shop::FRAME_COUNT, &[1]);
    let rows = |row: i64| Ok(["Poké Ball", "Quit"][row as usize].to_string());
    let focus = |label: &str, opened: bool| Focus {
        source: DRAW,
        label: label.to_string(),
        index: 0,
        count: 0,
        opened,
    };
    assert_eq!(reader.poll(rows).unwrap(), Some(focus("Poké Ball", true)));
    memory.write(frame + shop::FRAME_ROW, &1u16.to_le_bytes());
    assert_eq!(reader.poll(rows).unwrap(), Some(focus("Quit", false)));
    memory.write(frame + shop::FRAME_ROW, &0u16.to_le_bytes());
    assert_eq!(reader.poll(rows).unwrap(), Some(focus("Poké Ball", false)));
}

/// A list cursor stood over the HP box as the battle opened, "Rockruff7" said before "A wild
/// Pikipek appeared!" (Kukui's tutorial); the box is the battle reader's.
#[test]
fn test_no_cursor_is_said_over_words_another_reader_says() {
    let name = ScreenText {
        panel: 9,
        ..ScreenText::new(1, "Rockruff", false)
    };
    let level = ScreenText {
        panel: 9,
        ..ScreenText::new(2, "7", false)
    };
    let fight = ScreenText::new(3, "Fight", false);
    let polled = CursorPoll {
        items: vec![
            CursorItem::new(0x10, vec![name.clone(), level.clone()], true),
            CursorItem::new(0x20, vec![fight.clone()], true),
        ],
        under: vec![vec![name, level], vec![fight.clone()]],
        ..CursorPoll::default()
    };
    let off = cursors_off(polled, |piece| piece.panel == 9);
    let pieces: Vec<Vec<ScreenText>> = off.items.iter().map(|item| item.pieces.clone()).collect();
    assert_eq!(pieces, [vec![fight.clone()]]);
    assert_eq!(off.under, [vec![fight]]);
}

/// A Mart's `ShopDraw` and `ShopFrame` over a table of these items, each its number and price,
/// the cursor on the first, and a reader of the item names that has found them.
fn mart(items: &[i64], first: i64, names: &[&str]) -> (Arc<FakeMemory>, i64, ShopReader) {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let (frame, table) = (DRAW + 0x400, DRAW + 0x800);
    memory.u32(DRAW, &[classes.add(shop::CLASS)]);
    memory.u32(frame, &[classes.add(shop::FRAME)]);
    memory.u32(
        frame + shop::FRAME_ITEMS,
        &[table, (items.len() as i64 + 1) / 3],
    );
    memory.u32(table, items);
    memory.u16(DRAW + 0xC4, first);
    let text = SunText::new(IndexMap::from([(
        shop::ITEM_NAMES,
        names.iter().map(|name| name.to_string()).collect(),
    )]));
    let mut reader = ShopReader::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory.clone(), CODE)),
        Some(Rc::new(text)),
        ULTRA_LAYOUT.shop_item,
    );
    reader.track([DRAW, frame], false);
    (memory, frame, reader)
}

/// The list scrolling to Ice Heal, its name was drawn beside Escape Rope's price, and "Ice Heal
/// $1,000" was said (us_pokemart): the frame says the price, the rows its words. Quit has none.
#[test]
fn test_a_mart_s_item_waits_for_its_own_price_and_not_the_one_beside_it() {
    let (memory, frame, mut reader) = mart(
        &[4, 100, 0, 5, 1000],
        4,
        &["", "", "", "", "Ice Heal", "Escape Rope"],
    );
    let drawn = |reader: &mut ShopReader, words: &[&str]| {
        let pieces: Vec<ScreenText> = (0..)
            .zip(words)
            .map(|(at, word)| ScreenText::new(at, *word, false))
            .collect();
        reader
            .read_rows(&pieces, |r#box| {
                Ok(if words[r#box as usize].starts_with('$') {
                    shop::PRICE_PANE.to_vec()
                } else {
                    shop::LIST_PANE.to_vec()
                })
            })
            .unwrap();
    };
    let said = |reader: &mut ShopReader| {
        reader
            .said(|r#box| Ok(["Ice Heal", "Quit"][r#box as usize].to_string()))
            .unwrap()
    };
    let focus = |label: &str, opened: bool| {
        Some(Focus {
            source: DRAW,
            label: label.to_string(),
            index: 0,
            count: 0,
            opened,
        })
    };
    drawn(&mut reader, &["Ice Heal", "$1,000"]);
    assert_eq!(said(&mut reader), None);
    drawn(&mut reader, &["Ice Heal", "$100", "$1,000"]);
    assert_eq!(said(&mut reader), focus("Ice Heal $100", true));
    assert_eq!(said(&mut reader), None);
    drawn(&mut reader, &["Ice Heal", "$100"]);
    // A price that never comes holds its item no longer than a few reads.
    memory.u16(DRAW + 0xC4, 5);
    memory.u16(frame + shop::FRAME_ROW, 1);
    for _ in 0..shop::PRICE_READS {
        assert_eq!(said(&mut reader), None);
        drawn(&mut reader, &["Ice Heal", "$100"]);
    }
    assert_eq!(said(&mut reader), focus("Escape Rope", false));
}

/// Said as screen text, "In Bag: 9" cut "Potion $200" off under `interrupt`; as the item's
/// details it lost its label, hung from a pane of its own (us_pokemart).
#[test]
fn test_a_mart_s_item_is_a_cursor_s_and_its_count_is_said_with_its_label() {
    let (_memory, frame, mut reader) = mart(&[1, 200], 1, &["", "Potion"]);
    let panes = Panes::new(&[
        (9, (0, "RootPane")),
        (8, (9, "")),
        (1, (8, "Text_ItemName")),
        (2, (8, "Text_ItemPrice")),
        (30, (9, "")),
        (31, (30, "TextAlpha_00")),
        (41, (30, "TextAlpha_01")),
        (3, (31, "")),
        (4, (41, "")),
    ]);
    let mut found: IndexMap<i64, ScreenText> = [
        (1, "Potion", false, 8),
        (2, "$200", false, 8),
        (3, "In Bag:", false, 31),
        (4, "9", true, 41),
    ]
    .into_iter()
    .map(|(r#box, text, changed, parent)| {
        let piece = ScreenText {
            changed,
            root: panes.at[&9],
            ..panes.piece(r#box, text, parent, false)
        };
        (piece.r#box, piece)
    })
    .collect();
    let layouts = &panes.fake.layouts;
    let on_screen: Vec<ScreenText> = found.values().cloned().collect();
    reader
        .read_rows(&on_screen, |r#box| layouts.name(r#box))
        .unwrap();
    let item = reader.item(|_box| Ok(String::new())).unwrap().unwrap();
    let said: Vec<&str> = item.pieces.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(said, ["Potion $200"]);
    assert_eq!(
        reader.words().unwrap(),
        IndexMap::from([(frame, Word::Mart(0, 0))])
    );
    let grouped = shop::in_bag(layouts, found.clone()).unwrap();
    for r#box in [3, 4] {
        let piece = &grouped[&panes.at[&r#box]];
        assert_eq!(piece.group(), (panes.at[&9], panes.at[&30]));
    }
    // On Quit the number goes, and the label alone is no detail of it.
    found.shift_remove(&panes.at[&4]);
    assert_eq!(shop::in_bag(layouts, found.clone()).unwrap(), found);
}

fn drawn(r#box: i64, text: &str, left: f64, row: f64, parent: i64) -> ScreenText {
    ScreenText {
        left,
        right: left + 6.0 * text.chars().count() as f64,
        row,
        glyph: 12.0,
        root: 0x31900000,
        parent,
        ..ScreenText::new(r#box, text, false)
    }
}

/// Rowlet's Pokédex entry, its rows closer than a glyph (spike 318).
#[test]
fn test_a_word_and_a_number_drawn_touching_are_said_apart_and_a_level_mark_is_not() {
    let (height, value) = (
        drawn(1, "Height", 0.0, 50.0, 1),
        drawn(2, "1'00\"", 37.0, 50.0, 1),
    );
    let (weight, mass) = (
        drawn(3, "Weight", 0.0, 42.0, 1),
        drawn(4, "3.3 lbs.", 38.0, 42.0, 1),
    );
    let (number, name) = (
        drawn(5, "001", 100.0, 80.0, 1),
        drawn(6, "Rowlet", 118.0, 80.0, 1),
    );
    let (mark, level) = (drawn(7, "L", 200.0, 80.0, 1), drawn(8, "5", 206.0, 80.0, 1));
    let pieces = [height, value, weight, mass, number, name, mark, level];
    let apart = words_apart(
        pieces
            .iter()
            .map(|piece| (piece.r#box, piece.clone()))
            .collect(),
    )
    .unwrap();
    let joined: Vec<String> = [(1, 2), (3, 4), (5, 6), (7, 8)]
        .iter()
        .map(|(a, b)| join(&[apart[a].clone(), apart[b].clone()], false))
        .collect();
    assert_eq!(
        joined,
        ["Height 1'00\"", "Weight 3.3 lbs.", "001 Rowlet", "L5"]
    );
}

/// Rowlet to Lv. 11 on Route 1 (spike 318): six rows, a group each, the gains and then the
/// totals; while the rows slid in, only "HP" was said.
#[test]
fn test_a_level_up_s_stats_are_read_whole_once_they_have_slid_in() {
    let names = ["HP", "Attack", "Defense", "Sp. Atk", "Sp. Def", "Speed"];
    let at = |r#box: i64, text: &str, left: f64, right: f64, row: f64, parent: i64| ScreenText {
        left,
        right,
        row,
        glyph: 12.0,
        root: 0x303394E8,
        parent,
        ..ScreenText::new(r#box, text, false)
    };
    let panel = |values: &[&str], gains: &[&str], lefts: &[f64]| -> Vec<ScreenText> {
        let mut out: Vec<ScreenText> = Vec::new();
        for (i, ((name, value), &left)) in names.iter().zip(values).zip(lefts).enumerate() {
            let i = i as i64;
            let (row, parent) = (67.0 - 21.0 * i as f64, 0x303950CC + 0x2250 * i);
            out.push(at(10 * i + 1, name, left, left + 30.0, row, parent));
            out.push(at(10 * i + 2, value, left + 70.0, left + 85.0, row, parent));
            if !gains.is_empty() {
                out.push(at(
                    10 * i + 3,
                    gains[i as usize],
                    left + 68.0,
                    left + 85.0,
                    row,
                    parent,
                ));
            }
        }
        out
    };

    let mut gained = panel(
        &["35", "14", "16", "17", "16", "16"],
        &["+ 3", "+ 1", "+ 1", "+ 1", "+ 1", "+ 1"],
        &[89.0; 6],
    );
    // The party slot's name and level share the panel's layout.
    gained.push(at(90, "Rowlet", -197.0, -160.0, -85.0, 0x303475D8));
    gained.push(at(91, "10", -93.0, -80.0, -86.0, 0x303475D8));
    let found = stat_rows(&gained).expect("the panel");
    assert_eq!(
        found.0,
        "HP 35 + 3, Attack 14 + 1, Defense 16 + 1, Sp. Atk 17 + 1, Sp. Def 16 + 1, Speed 16 + 1"
    );
    let totals = stat_rows(&panel(
        &["38", "15", "17", "18", "17", "17"],
        &[],
        &[92.0; 6],
    ))
    .expect("the totals");
    assert_eq!(
        totals.0,
        "HP 38, Attack 15, Defense 17, Sp. Atk 18, Sp. Def 17, Speed 17"
    );
    assert!(
        stat_rows(&panel(
            &["35"; 6],
            &[],
            &[60.0, 50.0, 116.0, 148.0, 55.0, 83.0]
        ))
        .is_none()
    );
    // A party's slots, a name and a level each, in two columns, are no stats.
    let party = panel(
        &["10", "8", "7", "9", "6", "5"],
        &[],
        &[89.0, 200.0, 89.0, 200.0, 89.0, 200.0],
    );
    assert!(stat_rows(&party).is_none());
    // The Bag's party plates in a battle, "Lv." and a level each, in one column (us_battle_bag).
    let plates: Vec<ScreenText> = panel(&["5", "8", "5", "5", "10", "5"], &[], &[89.0; 6])
        .into_iter()
        .map(|piece| ScreenText {
            text: if piece.r#box % 10 == 1 {
                "Lv.".to_string()
            } else {
                piece.text.clone()
            },
            ..piece
        })
        .collect();
    assert!(stat_rows(&plates).is_none());
}

/// Ultra Sun's summary of Rowlet (spike 318): the names are pictures, two side by side read as
/// one, each a row off its number; the numbers were said bare, "9/24 13 13 12 10 11".
#[test]
fn test_the_summary_s_stats_round_their_chart_are_read_by_name_in_the_game_s_order() {
    let root = 0x3035EFD4;
    let names: Vec<String> = ["HP", "Attack", "Defense", "Sp. Atk", "Sp. Def", "Speed"]
        .iter()
        .map(|name| name.to_string())
        .collect();
    let at = |r#box: i64, text: &str, left: f64, right: f64, row: f64, picture: bool| ScreenText {
        left,
        right,
        row,
        glyph: 14.0,
        root,
        parent: 0x3035F0A8,
        picture,
        ..ScreenText::new(r#box, text, false)
    };
    let texts = vec![
        at(1, "Exp. Points", -198.0, -116.0, -20.0, false),
        at(2, "223", -30.0, -8.0, -40.0, false),
        at(3, "9", 86.0, 93.0, 62.0, false),
        at(4, "/", 94.0, 102.0, 62.0, false),
        at(5, "24", 103.0, 118.0, 62.0, false),
        at(6, "13", 134.0, 149.0, 22.0, false),
        at(7, "10", 134.0, 149.0, -12.0, false),
        at(8, "13", 47.0, 62.0, 22.0, false),
        at(9, "12", 47.0, 62.0, -12.0, false),
        at(10, "11", 90.0, 106.0, -52.0, false),
        at(11, "HP", 66.0, 130.0, 82.0, true),
        at(12, "Sp. Atk/Attack", 30.0, 166.0, 42.0, true),
        at(13, "Sp. Def/Defense", 30.0, 166.0, -32.0, true),
        at(14, "Speed", 66.0, 130.0, -72.0, true),
    ];
    let read: Vec<String> = labelled_rows(&chart_stats(&texts, &names, None))
        .into_iter()
        .map(|piece| piece.text)
        .collect();
    assert!(
        read.contains(
            &"HP 9/24, Attack 13, Defense 10, Sp. Atk 13, Sp. Def 12, Speed 11".to_string()
        )
    );
    assert!(
        join(
            &in_rows(labelled_rows(&chart_stats(&texts, &names, None))),
            false
        )
        .starts_with("Exp. Points 223")
    );
    assert_eq!(chart_stats(&texts[..5], &names, None), texts[..5]);
}

/// The PC Box's summary as Route 1's Center drew it (spike 318): labels built first, values
/// after, two stat columns on one set of rows, HP's 15/33 a group of its own, the moves a group
/// each beside the values of Nature and Ability.
#[test]
fn test_the_pc_box_summary_reads_each_value_after_its_label() {
    let (stats, hp, moves) = (0x1338, 0xE530, 0x1B510);
    let pieces: [(&str, i64, f64, f64); 14] = [
        ("Name", stats, -198.0, 64.0),
        ("HP", stats, -198.0, -1.0),
        ("Attack", stats, -198.0, -21.0),
        ("Sp. Atk", stats, -77.0, -1.0),
        ("Nature", stats, -198.0, -66.0),
        ("/", stats, -128.0, -1.0),
        ("15", hp, -143.0, -1.0),
        ("33", hp, -107.0, -1.0),
        ("13", stats, -107.0, -21.0),
        ("16", stats, 3.0, -1.0),
        ("Rowlet", stats, -27.0, 64.0),
        ("Timid", stats, -20.0, -66.0),
        ("Moves Learned", stats, 54.0, -25.0),
        ("Leafage", moves, 146.0, -66.0),
    ];
    let texts: Vec<ScreenText> = pieces
        .iter()
        .enumerate()
        .map(|(n, &(text, parent, left, row))| ScreenText {
            left,
            right: left + 7.5 * text.chars().count() as f64,
            row,
            glyph: 12.0,
            root: 0x30AECA7C,
            parent,
            ..ScreenText::new(n as i64 + 1, text, false)
        })
        .collect();
    assert_eq!(
        join(&in_rows(labelled_rows(&texts)), false),
        "Name Rowlet HP 15/33 Attack 13 Sp. Atk 16 Nature Timid Moves Learned Leafage"
    );
}

/// Sun's summary as sun_summary_screen_glitch drew Tapu Lele's: the labels built first and, as
/// the screen opened, written a poll ahead of the values; Exp. Points' and To Next Lv.'s each a
/// row under its label, a row of no label's. It read every label and then every value.
#[test]
fn test_sun_s_summary_reads_each_value_after_its_label() {
    let (root, page) = (0x3037ED1C, 0x3037EDF0);
    let at = |r#box: i64, text: &str, left: f64, right: f64, row: f64, parent: i64, picture| {
        ScreenText {
            left,
            right,
            row,
            glyph: if picture { 20.0 } else { 15.0 },
            root,
            parent,
            panel: page,
            picture,
            ..ScreenText::new(r#box, text, false)
        }
    };
    let labels: Vec<ScreenText> = [
        ("Pokédex No.", -113.5, 98.0),
        ("Name", -166.0, 77.0),
        ("Type", -166.0, 56.0),
        ("OT", -181.0, 29.0),
        ("ID No.", -151.0, 8.0),
        ("Exp. Points", -113.5, -19.0),
        ("To Next Lv.", -113.5, -59.0),
    ]
    .into_iter()
    .zip(1..)
    .map(|((text, right, row), r#box)| at(r#box, text, -196.0, right, row, page, false))
    .collect();
    let mut values: Vec<ScreenText> = [
        ("286", -28.5, 98.0),
        ("Tapu Lele", -73.5, 77.0),
        ("Brendan", -51.0, 29.0),
        ("016285", -51.0, 8.0),
        ("322,990", -58.5, -40.0),
        ("4,690", -43.5, -80.0),
    ]
    .into_iter()
    .zip(11..)
    .map(|((text, left, row), r#box)| at(r#box, text, left, -6.0, row, page, false))
    .collect();
    values.extend([
        at(
            21,
            "HP 196/196, Attack 100",
            70.5,
            93.0,
            63.0,
            0x3038FF64,
            false,
        ),
        at(22, "Psychic", -105.0, -53.0, 55.0, 0x30398B94, true),
        at(23, "Fairy", -33.0, 17.0, 55.0, 0x30398F7C, true),
    ]);
    let shown = [labels.clone(), values.clone()].concat();
    let want = "Pokédex No. 286 Name Tapu Lele Type Psychic Fairy OT Brendan ID No. 016285 \
                Exp. Points 322,990 To Next Lv. 4,690 HP 196/196, Attack 100";
    assert_eq!(join(&columns(&labelled_rows(&shown)), false), want);
    let late = [labels, labelled_rows_among(&values, Some(&shown))].concat();
    let read: Vec<String> = panels_of(&late, &shown, true)
        .iter()
        .map(|panel| join(panel, false))
        .collect();
    assert_eq!(read, [want]);
}

/// The summary's moves page as us_party drew it: Tackle's type icon is drawn under Tackle, on
/// the row of Dart's name across the page, and was read after Dart, "Dart Normal L9".
#[test]
fn test_a_move_s_type_is_read_after_the_move_not_beside_the_pokemon_s_name() {
    let (root, name, level, row, icon) = (0x3040EBA0, 0x10, 0x20, 0x30, 0x40);
    let pieces: [(i64, &str, i64, f64, f64, bool); 9] = [
        (1, "Dart", name, -114.0, 79.0, false),
        (2, "L", level, -108.0, 58.0, false),
        (3, "9", level, -100.0, 57.0, false),
        (4, "Tackle", row, 22.0, 106.0, false),
        (5, "PP", row, 81.0, 86.0, false),
        (6, "35", row, 98.0, 86.0, false),
        (7, "/", row, 107.0, 86.0, false),
        (8, "35", row, 118.0, 86.0, false),
        (9, "Normal", icon, 14.0, 86.0, true),
    ];
    let texts: Vec<ScreenText> = pieces
        .iter()
        .map(|&(r#box, text, parent, left, at, picture)| ScreenText {
            left,
            right: left + 7.5 * text.chars().count() as f64,
            row: at,
            glyph: 16.0,
            root,
            parent,
            panel: root + 0xD4,
            picture,
            ..ScreenText::new(r#box, text, false)
        })
        .collect();
    let moved = types_after_moves(&texts, |r#box| Ok((r#box == 9).then_some(4))).unwrap();
    let read = join(&in_rows(labelled_rows(&moved)), false);
    assert!(!read.contains("Dart Normal"), "{read}");
    assert!(read.contains("Tackle Normal"), "{read}");
}

/// Sun's plate draws "Lv. 9" above the name, and read from the top it was "Lv.9 hedwig 31/31"
/// (sun_bag, the question drawn on the plate's rows too); Ultra Sun's draws it under the name,
/// its number a hair lower than its "Lv.", and says the name first already (us_party).
#[test]
fn test_a_party_plate_s_level_is_read_after_the_name_it_is_drawn_above() {
    let (root, main, level, hp) = (0x30404348, 0x30406370, 0x304081E0, 0x30408D7C);
    let named: IndexMap<i64, String> = IndexMap::from([
        (main, "Main".to_string()),
        (level, PLATE_LEVEL.to_string()),
        (hp, "TextBox_01".to_string()),
    ]);
    let plate = |pieces: &[(i64, &str, i64, f64, f64)]| -> String {
        let on_screen: Vec<ScreenText> = pieces
            .iter()
            .map(|&(r#box, text, parent, left, row)| ScreenText {
                left,
                right: left + 7.0 * text.chars().count() as f64,
                row,
                glyph: 16.0,
                root,
                parent,
                ..ScreenText::new(r#box, text, false)
            })
            .collect();
        let poll = levels_after_names(
            ScreenPoll {
                texts: on_screen.clone(),
                on_screen,
                left: Vec::new(),
                settling: IndexSet::new(),
                message_lines: IndexSet::new(),
            },
            &|_root| named.clone(),
        );
        join(
            &by_rows(
                poll.on_screen
                    .into_iter()
                    .filter(|p| !p.text.starts_with("What")),
            ),
            false,
        )
    };

    assert_eq!(
        plate(&[
            (1, "hedwig", main, -105.0, 84.0),
            (2, "Lv.", level, -101.0, 98.0),
            (3, "9", level, -94.0, 98.0),
            (4, "31", hp, -93.0, 62.0),
            (5, "/", hp, -78.0, 62.0),
            (6, "31", hp, -69.0, 62.0),
            (
                7,
                "What would you like to do with hedwig?",
                0x304690F8,
                -154.0,
                96.0
            ),
        ]),
        "hedwig Lv.9 31/31"
    );
    assert_eq!(
        plate(&[
            (1, "Spark", main, 61.0, 74.0),
            (2, "Lv.", level, 24.0, 50.0),
            (3, "9", 2, 33.0, 49.3),
        ]),
        "Spark Lv.9"
    );
}

#[test]
fn test_the_pokedex_menu_s_counts_are_said_caught_and_seen_as_it_opens() {
    words::r#use(Some(Rc::new(
        Words::new(
            ENGLISH,
            Some(&field::names()),
            IndexMap::new(),
            Rc::new(|_line: &str| {}),
        )
        .unwrap(),
    )));
    let rows = [
        drawn(1, "Alola Pokédex", 0.0, 90.0, 1),
        drawn(2, "1", 120.0, 90.0, 1),
        drawn(3, "10", 150.0, 90.0, 1),
        drawn(4, "Pokédex Evaluation", 0.0, 20.0, 2),
    ];
    let texts: Vec<String> = counted_rows(&rows)
        .unwrap()
        .into_iter()
        .map(|piece| piece.text)
        .collect();
    assert_eq!(
        texts,
        ["Alola Pokédex", "1 caught", "10 seen", "Pokédex Evaluation"]
    );
}

/// A sweep of the blocks just allocated says what is new and nothing of what is gone: taken as
/// everything, it would forget the talk window, and the page its speaker (spike 123).
#[test]
fn test_a_window_the_heaps_just_allocated_is_read_beside_the_talk_window_a_sweep_found() {
    let scene = Scene::new();
    scene.message("Ahhh! Can't you just feel that warmth?", "Mom");
    assert_eq!(
        scene.said(&[(0, "Ahhh!")], &[TALK], &[WINDOW]),
        ["Mom: Ahhh! Can't you just feel that warmth?"]
    );
}

/// A small block freed and its memory taken again as part of a large one, which may be the
/// GPU's, is read no more from the look the watch sees it (spike 123).
#[test]
fn test_a_small_block_is_out_of_bounds_once_a_larger_one_is_taken_over_it() {
    let live = heaps::SmallBlocks::new();
    live.walked(&[(0x30000010, 0x30000110), (0x30000130, 0x30000230)]);
    let taken = Block {
        heap: 0,
        address: 0x30000120,
        size: 0x40000,
    };
    let fresh = Block {
        heap: 0,
        address: 0x30100000,
        size: 0x80,
    };
    assert_eq!(live.allocated(&[taken, fresh]), [0x30000120]);
    assert_eq!(
        *live.spans(),
        [(0x30000010, 0x30000110), (0x30100010, 0x30100090)]
    );
    assert!(!live.holds((0x30000130, 0x30000230)));
    assert_eq!(heaps::to_sweep(taken), None);
}

/// A block freed and taken again as it was is new to the watch only if it was forgotten
/// (sun_3.ctm, 2026-09-27).
#[test]
fn test_a_walk_names_the_blocks_it_no_longer_found_for_the_watch_to_forget() {
    let live = heaps::SmallBlocks::new();
    live.walked(&[(0x30000010, 0x30000110), (0x30000130, 0x30000230)]);
    assert_eq!(live.walked(&[(0x30000130, 0x30000230)]), [0x30000000]);
    assert_eq!(*live.spans(), [(0x30000130, 0x30000230)]);
}

/// GameSys::GameProcManager's +0x10 is zero between two apps, and elsewhere once the next has
/// started: the title, the intro and the field over sun_4.ctm (spike 123).
#[test]
fn test_another_app_is_said_to_start_when_the_manager_points_somewhere_new() {
    let memory = FakeMemory::new();
    let manager_class = FakeClasses::new(memory.clone()).add(apps::MANAGER_CLASS);
    let manager = 0x30010000;
    memory.u32(manager, &[manager_class]);
    let mut running = apps::RunningApp::new(memory.clone(), names(&memory));
    running.track([manager]).unwrap();
    memory.u32(manager + apps::RUNNING, &[0x3417E7A4]);
    assert_eq!(running.poll().unwrap(), Some((0x3417E7A4, None)));
    assert_eq!(running.poll().unwrap(), None);
    memory.u32(manager + apps::RUNNING, &[0]);
    assert_eq!(running.poll().unwrap(), None);
    memory.u32(manager + apps::RUNNING, &[0x3417E790]);
    assert_eq!(running.poll().unwrap(), Some((0x3417E790, None)));
}

/// Two demos in a row after the battle in Ultra Space, 26 and 21, and the second went unseen:
/// the manager pointed at 0x3417e798, at nothing for 0.14 s, and at 0x3417e798 again
/// (sun_nebby_story_finale_2).
#[test]
fn test_a_demo_made_where_the_one_before_it_was_has_started() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let (manager, process, record) = (0x30010000, 0x3417E714, 0x3417E798);
    memory.u32(manager, &[classes.add(apps::MANAGER_CLASS)]);
    memory.u32(process, &[classes.add(apps::FIELD_DEMO)]);
    memory.u32(record + apps::RECORD_PROCESS, &[process]);
    let mut running = apps::RunningApp::new(memory.clone(), names(&memory));
    running.track([manager]).unwrap();
    let mut seen: Vec<Option<i64>> = Vec::new();
    for number in [26, 21] {
        memory.u32(manager + apps::RUNNING, &[0]);
        assert_eq!(running.poll().unwrap(), None);
        memory.u32(process + apps::FIELD_DEMO_NUMBER, &[number]);
        memory.u32(manager + apps::RUNNING, &[record]);
        assert_eq!(
            running.poll().unwrap(),
            Some((record, Some(apps::FIELD_DEMO.to_string())))
        );
        assert_eq!(running.poll().unwrap(), None);
        seen.push(running.demo_at(apps::FIELD_DEMO_NUMBER).unwrap());
    }
    assert_eq!(seen, [Some(26), Some(21)]);
}

/// The manager points at a record in heap 6, whose +0x0c is the process, whose vtable names it;
/// a pointer out of Sun's memory names nothing.
#[test]
fn test_the_app_started_is_named_through_the_record_the_manager_points_at() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let manager_class = classes.add(apps::MANAGER_CLASS);
    let proc_class = classes.add("N5Field9FieldProcE");
    let (manager, process, record) = (0x30010000, 0x3417E714, 0x3417E790);
    memory.u32(manager, &[manager_class]);
    memory.u32(process, &[proc_class]);
    memory.u32(record, &[2]);
    memory.u32(record + apps::RECORD_PROCESS, &[process]);
    let mut running = apps::RunningApp::new(memory.clone(), names(&memory));
    running.track([manager]).unwrap();
    memory.u32(manager + apps::RUNNING, &[record]);
    assert_eq!(
        running.poll().unwrap(),
        Some((record, Some("N5Field9FieldProcE".to_string())))
    );
    // The record set before its process: named the poll the process is.
    memory.u32(record + apps::RECORD_PROCESS, &[0]);
    let mut late = apps::RunningApp::new(memory.clone(), names(&memory));
    late.track([manager]).unwrap();
    assert_eq!(late.poll().unwrap(), Some((record, None)));
    assert_eq!(late.late_name().unwrap(), None);
    memory.u32(record + apps::RECORD_PROCESS, &[process]);
    assert_eq!(
        late.late_name().unwrap(),
        Some("N5Field9FieldProcE".to_string())
    );
    assert_eq!(late.late_name().unwrap(), None);
    memory.u32(manager + apps::RUNNING, &[0x33000000]);
    assert_eq!(running.poll().unwrap(), Some((0x33000000, None)));
}

/// Every cutscene is an `AppDemoProc`, and its +0x24 says which: 6 the chase after Kukui's call
/// (sun_1.ctm). None before it is named, or once another app runs.
#[test]
fn test_a_demo_says_which_it_plays_once_it_is_named() {
    let memory = FakeMemory::new();
    let classes = FakeClasses::new(memory.clone());
    let manager = 0x30010000;
    memory.u32(manager, &[classes.add(apps::MANAGER_CLASS)]);
    let (process, record) = (0x3417E714, 0x3417E790);
    memory.u32(process, &[classes.add(apps::DEMO)]);
    memory.u32(process + apps::DEMO_NUMBER, &[6]);
    let mut running = apps::RunningApp::new(memory.clone(), names(&memory));
    running.track([manager]).unwrap();
    memory.u32(manager + apps::RUNNING, &[record]);
    assert_eq!(running.poll().unwrap(), Some((record, None)));
    assert_eq!(running.demo().unwrap(), None);
    memory.u32(record + apps::RECORD_PROCESS, &[process]);
    assert_eq!(running.late_name().unwrap(), Some(apps::DEMO.to_string()));
    assert_eq!(running.demo().unwrap(), Some(6));
    memory.u32(manager + apps::RUNNING, &[0x33000000]);
    running.poll().unwrap();
    assert_eq!(running.demo().unwrap(), None);
}
