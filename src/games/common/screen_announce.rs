//! What to say of a screen: the item under its cursor, what changed, and what came on screen.
//!
//! The screen text reader reports pieces and the cursor reader reports the pieces under each
//! cursor. This decides what is said of them, and in what order, by these rules:
//!
//! - **A menu is heard one item at a time, under its cursor.** A layout a cursor has been over is
//!   a menu: what comes on screen with it, as it opens or comes back, and its rows as a list
//!   scrolls, whether the list writes new words into them or moves them into view, are left to the
//!   cursor; so are the words coming into a cursor's own panel as the cursor comes on screen, a
//!   battle's Z-Moves in place of its moves. Words that come later in a menu already up, such as
//!   the options screen's "Would you like to make these changes?", are said.
//! - **Details follow the cursor, whole and in one order.** What changes after a cursor moves is
//!   gathered until it has settled, then every panel that cursor's moves have changed is read, row
//!   by row, in the order the screen built them: "The user growls… Category Power — Accuracy 100".
//!   Saying each change as a poll caught it put a move's description before its panel or after it,
//!   and left the panel out when two moves shared their power and accuracy.
//!   A value that changes with no move is said with its row in its own group: "Play time: 0:14".
//!   Words coming on screen while the details gather are part of them: the Mart's count and
//!   description coming back as the cursor leaves Quit, a contest's move panel shown afresh for
//!   each move.
//! - **A screen rewritten is said as an item and its details**. Several rows
//!   changing at once with no cursor moving, as the summary turns to another Pokémon or the
//!   Pokédex to another entry, are a rewrite: its first row is said at once, the one naming what
//!   the screen shows where that is known (`subject`), and the rest is gathered as details are
//!   and said whole as one line once settled: "Umbra", then "Lv.5, HP 19/19, Attack 9...". A row
//!   a line, they were heard in pieces, some mixed with their neighbours', and under `interrupt`
//!   each cut off the one before.
//! - **A screen coming back is read like a screen opening**: in full,
//!   unless it is a menu. Words coming back to a layout that kept its other words on screen bring
//!   those with them.
//! - **A letter deleted from a name is heard as the name that is left**.
//!   Each letter typed is a TextBox of its own, so deleting one takes a word off the screen and
//!   says nothing at all; what remains is said instead, "R a i" for a name that read "Raiq".
//! - **A screen revealed over several polls is said once it has arrived**, whole: what comes on
//!   screen in a layout's first second waits while more of its words are still being written, up
//!   to a second, and is said as it came the moment any of it changes or leaves, ahead of the
//!   change.
//! - **What ticks, turns or scores is the clocks'** (`common.clocks`): a timed game's clock is said
//!   at its marks, a clock alone as its layout comes, a row a screen turns by itself once each way,
//!   and a game's score where the player asks for it. What they leave unsaid is neither a change
//!   nor words come on screen.
//! - **Words coming back where words of their panel are leaving come alone**, and so does every
//!   word coming back while a game that times the player runs: neither is a screen coming back
//!   (2026-10-28).
//! - The item under a cursor comes first, then its details, then what changed, then what came on
//!   screen. Nothing interrupts unless the speech policy says so, and `interrupt` makes only a
//!   menu's words do so: a change on a screen no cursor has been over queues, as a battle's ability
//!   popup turning "Ralts's Trace!" into "Ralts's Pickup!" cut the first off (or_ralts_trace).
//!
//! List and choice box labels belong to their own readers and are left out everywhere.
//!
//! Bound by:
//! - ADR-0010: a cursor's details are one line, after its item, and never interrupt.
//! - ADR-0013: each clause of screen text is from live play: replay the tapes before and after
//!   changing one.
//! - ADR-0042: a part of a place in parts is said where the game's sign says its place, which is
//!   left unsaid after it (`place`'s `shown`).

use std::collections::HashSet;
use std::rc::Rc;

use indexmap::{IndexMap, IndexSet};

use crate::core::speech::{Category, Speech};
use crate::games::common::clocks::{Clocked, Clocks};
use crate::games::common::cursors::shared::CursorPoll;
use crate::games::common::screen::{ScreenPoll, ScreenText, reading_order};
use crate::games::common::screen_order::{
    by_rows, columns, distinct, in_rows, join, labels_value, panels_of, row_count, rows_of,
    sentence, side_by_side, under_their_labels, with_row_mates,
};
use crate::py::{self, Log, Result};

/// Polls after a cursor moves before its details are said, when none of them is still being
/// written. The move panel changed one poll after its cursor in a player's log.
pub const DETAIL_POLLS: i64 = 2;

/// The most polls details wait for words still being written, so that a value that never holds
/// still cannot keep them unsaid.
pub const DETAIL_MAX_POLLS: i64 = 8;

/// The most polls words that came on screen wait for the rest of their layout's words to arrive,
/// so that a value that never holds still cannot keep them unsaid.
pub const ARRIVAL_MAX_POLLS: i64 = 5;

/// The most polls a label the game's text names waits for a value in its group, said alone after:
/// the Pokédex's registration draws its values 2.2 s after its labels (or_groudon_master_ball).
pub const LABEL_POLLS: i64 = 15;

/// Polls within which the same words from another layout are the same news: the location sign
/// came up 0.23 s after AreaNav's words changed.
pub const REPEAT_POLLS: i64 = 5;

/// The root a place's name said from RAM counts as coming from. No layout's root is 0.
pub const FIELD_ROOT: i64 = 0;

/// Polls within which a place's name on screen is the one the field has just said. AreaNav's words
/// changed 0.6 to 0.8 s after the zone did and the location sign came 0.23 s after them (spike
/// 87), which is five polls at the edge of `REPEAT_POLLS`; two seconds leaves room for a slow
/// poll.
pub const PLACE_POLLS: i64 = 10;

/// Polls within which words a cursor said are old news to a choice box opening on them. The Poké
/// Mart's Buy, Sell and No thanks are read by the cursor beside them the poll their box is shown,
/// and by the choice reader once a sweep has found the box, as much as a second later (spike 98);
/// two seconds leaves room for a slow one.
pub const CURSOR_HEARD_POLLS: i64 = 10;

/// The fewest rows changing in one poll, with no cursor moving, that are a screen rewritten: the
/// summary turning to another Pokémon changed 17. One row alone, a play time or a question, is
/// said at once.
pub const REWRITE_ROWS: i64 = 2;

/// A layout root and the pane a group of pieces hangs from, or the frame drawn round words hanging
/// from the root itself (`ScreenText.group`).
pub type Panel = (i64, i64);

/// A screen poll's words as the readers that say some of them leave them to screen text, and
/// how it is to hear them (`ScreenAnnouncer.say`; gen 6 decides it in `gen6.screens.claims`).
///
/// Python's `Heard(texts, heard)` is `Heard::new`, the rest none and False: set what differs
/// with `..Heard::new(texts, heard)`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Heard {
    /// What came on screen or changed, less what another says.
    pub texts: Vec<ScreenText>,
    /// Every word on screen screen text hears beside them, the words a reader of their own says
    /// among them: the battle's HP boxes, beside which its other panels are read.
    pub heard: Vec<ScreenText>,
    /// The list readers' labels, and words a cursor source has said: left out everywhere.
    pub labels: HashSet<String>,
    /// The boxes whose words another says, as touch mode says a button's as its target
    /// (ADR-0013): never brought back with a screen coming back to their layout. The PSS's
    /// profile, back from its messages, read its Message and its card again with its History.
    pub quiet: HashSet<i64>,
    /// The roots of layouts a screen has just turned to, whose words come on screen as a screen
    /// opening's do: the first of them said is said as a cursor's move is, cutting off what the
    /// screen said before, and the rest queued behind it. A summary page turned to was queued
    /// behind the last page's rest, and turning on through the pages heard each page whole
    /// (`summary.Pages`).
    pub lead: HashSet<i64>,
    /// The roots of layouts whose words are heard as a screen coming back is, whole and as they
    /// stand, written again or not: a summary page turned to, and the button under it a poll
    /// later.
    pub reread: HashSet<i64>,
    /// The roots whose words are heard as changed, a rewrite: a summary page changed with the
    /// Pokémon, an Egg's memo or the stats after it.
    pub rewritten: HashSet<i64>,
    /// The screen may turn rows back and forth by itself: a row back to the words it had before
    /// its last change, about as long after it as that change came after the one before, is left
    /// unsaid. The PSS's profile turns "Total number of people met: 4" and "Number of people met
    /// today: 0" every 3.4 s, and each turn was read (or_pss_singleplayer_2). Not everywhere: the
    /// summary turned back to a Pokémon at a player's steady pace would go unsaid.
    pub turns: bool,
    /// The screen's reader leaves out its clocks' ticks itself, so a clock alone coming in its
    /// layout's first second is news: Poké Pelago writes "None" and then how long the beans last,
    /// and said "Poké Bean Effects Last For:" with no time (us_isle_evelup).
    pub own_clocks: bool,
}

impl Heard {
    pub fn new(texts: Vec<ScreenText>, heard: Vec<ScreenText>) -> Self {
        Heard {
            texts,
            heard,
            ..Heard::default()
        }
    }
}

/// The details of the item a cursor has just moved to, gathered until they settle.
struct Gathering {
    cursor: i64,
    polls: i64,
    /// The panels of the pieces that changed, in the order they changed.
    panels: IndexSet<Panel>,
    /// The panels of the pieces that came on screen meanwhile: said with the details, and not
    /// kept for the moves after, as the panels of a change are. The PC Box's "Potion selected.",
    /// kept, was said after every move of its menu (movie11).
    joined: IndexSet<Panel>,
    /// TextBoxes said meanwhile as they came on screen, left out of the details.
    said: HashSet<i64>,
    /// The item has no details to say: what changes is taken in unsaid (`CursorItem.quiet`).
    quiet: bool,
    /// The item is a count alone, said after the first row of its details, which name what it
    /// counts (`ScreenAnnouncer._say_details`).
    count: String,
    /// The item was not said as the cursor moved: a count, or nameless, said by its details.
    held: bool,
    /// For a screen rewritten, the layout its first row was said from, whose rest comes first,
    /// and that row's words, said once.
    lead: (i64, String),
    /// What the cursor said of the item, left out of its details.
    item: String,
    /// The words written outside the item's own layout since the cursor moved: where a cursor
    /// source says what the item is, its details are those of the item they name, or, none
    /// written, the item the screen still names (`_settled`).
    written: HashSet<String>,
    /// The root of the layout the item is in.
    menu: i64,
    /// The list of rows the item is one of, where its cursor knows it (`CursorItem.rows`): the
    /// list its details are of. The fitting room's Change and Back are a list beside its tabs, and
    /// each move between them read again the card the tabs had changed
    /// (x_cyllage_boutique_fitting_room).
    rows: i64,
    /// The item is the cursor's last, its words written again where they stood: a value turned on
    /// its row. With nothing else changed, its details are those already heard: Ultra Sun's options
    /// said Battle Style's description again at each turn of its value (us_options).
    turned: bool,
}

impl Gathering {
    /// What the panels its moves change are kept under (`ScreenAnnouncer.detail_panels`).
    fn kept(&self) -> (i64, i64, i64) {
        (self.cursor, self.menu, self.rows)
    }

    /// `_Gathering(cursor, quiet=quiet, count=count, held=held)`: `polls` at 0 and no panels or
    /// words said yet.
    fn new(cursor: i64, quiet: bool, count: String, held: bool) -> Self {
        Gathering {
            cursor,
            polls: 0,
            panels: IndexSet::new(),
            joined: IndexSet::new(),
            said: HashSet::new(),
            quiet,
            count,
            held,
            lead: (0, String::new()),
            item: String::new(),
            written: HashSet::new(),
            menu: 0,
            rows: 0,
            turned: false,
        }
    }
}

/// `Callable[[], str | None]`: the name of what a screen shows, asked as it is rewritten. It reads
/// the game, so it can raise.
pub type Subject<'a> = &'a dyn Fn() -> Result<Option<String>>;
/// Says a screen's text and its cursors' items, one poll at a time.
pub struct ScreenAnnouncer {
    speech: Rc<Speech>,
    log: Log,
    pauses: bool,
    top_down: bool,
    clocks: Box<dyn Clocked>,
    /// Roots of the layouts a cursor has been over, for as long as those layouts live.
    menus: HashSet<i64>,
    gathering: Option<Gathering>,
    /// This poll's cursor sources: cursor -> the item its screen's own objects say it is on
    /// (`say`).
    chosen: IndexMap<i64, String>,
    /// A screen rewritten with no cursor moving, gathered until it settles.
    rewrite: Option<Gathering>,
    /// The panels changed, and come on screen, while a cursor was on its way to an item it had
    /// not said yet: that item's details, once it is said.
    held: (IndexSet<Panel>, IndexSet<Panel>),
    /// Cursor -> the words it opened on and the poll it did, for one that only slides into
    /// place the poll after: the Bag's said "Pokéblock Kit" as it opened and again 0.2 s later
    /// (movie30).
    opened: IndexMap<i64, (String, i64)>,
    /// The cursor and the words of each TextBox of the item it last said
    /// (`_Gathering.turned`).
    item_words: (i64, IndexMap<i64, String>),
    /// (cursor, layout of its item, its list) -> every panel its moves along that list have
    /// changed. Ember to Scratch changes only the description, and the move's power and accuracy
    /// went unsaid. Kept a layout at a time: the battle's move to forget, changed as the cursor
    /// went onto FORGET, was read again for "return" in the move list beside it
    /// (or_move-learning, 2026-10-18); and a list at a time (`_Gathering.rows`).
    detail_panels: IndexMap<(i64, i64, i64), IndexSet<Panel>>,
    polls: i64,
    /// Words a cursor said lately -> the poll it said them at and the cursor
    /// (`said_by_cursor`).
    cursor_said: IndexMap<String, (i64, i64)>,
    /// Words said lately -> (the poll they were said at, the root of the layout they came from).
    recent: IndexMap<String, (i64, i64)>,
    /// Layout root -> the poll its words came on screen at, for layouts with words on screen:
    /// the clocks' polls too, each `say` asking them once.
    on_screen_since: IndexMap<i64, i64>,
    /// Layout root -> the words that came on screen while more of the layout's words were still
    /// being written, each with the poll it came at.
    arriving: IndexMap<i64, Vec<(i64, ScreenText)>>,
    /// TextBox -> the poll a label came at with no value in its group, and the label
    /// (`_with_values`).
    unvalued: IndexMap<i64, (i64, ScreenText)>,
    /// (Layout root, panel) -> the poll words last left it at, for `REPEAT_POLLS`.
    left: IndexMap<(i64, i64), i64>,
    /// (Layout root, panel) -> the poll a cursor last came on screen in it at and its pieces
    /// there, for `REPEAT_POLLS`: words coming there lined up under them are its list's.
    brought: IndexMap<(i64, i64), (i64, Vec<ScreenText>)>,
    /// The place's name the field said last, and the poll it was said at.
    placed: Option<(String, i64)>,
    /// The title said last from a screen's own objects, as the screen writes it, and the poll it
    /// was said at (`say`).
    title: Option<(String, i64)>,
    /// How many of the game's lines had been said by the last poll, and the poll the last of
    /// them came by: a screen rewritten as it is said waits for it (`start_rewrite`).
    talked: (i64, i64),
    /// The roots of a screen just turned to, until the first of their words is said (`say`).
    lead: HashSet<i64>,
    /// TextBox -> its layout's root and the words last said of it, as screen text or details,
    /// until they change: a title still saying them, the Bag's pocket, is no detail
    /// (`heading`).
    words_said: IndexMap<i64, (i64, String)>,
    /// A layout's root and the words said of it that are said once while it is up
    /// (`ScreenText.once`).
    told: HashSet<(i64, String)>,
}

impl ScreenAnnouncer {
    /// `ScreenAnnouncer(speech, log)`: no pauses.
    pub fn new(speech: Rc<Speech>, log: Log) -> Self {
        ScreenAnnouncer::with(speech, log, false)
    }

    /// `ScreenAnnouncer(speech, log, pauses)`: clocks of no game's.
    pub fn with(speech: Rc<Speech>, log: Log, pauses: bool) -> Self {
        ScreenAnnouncer::with_clocks(speech, log, pauses, None, false)
    }

    /// `clocks` leave unsaid what ticks, turns or scores, asked once a poll; where no game
    /// times anything, clocks of no game's, which leave clocks alone and rows turned unsaid
    /// all the same. `top_down` reads a layout's table row by row, not in the order it was
    /// built (`panels_of`): Sun's and the Ultra games'.
    pub fn with_clocks(
        speech: Rc<Speech>,
        log: Log,
        pauses: bool,
        clocks: Option<Box<dyn Clocked>>,
        top_down: bool,
    ) -> Self {
        let clocks = clocks.unwrap_or_else(|| Box::new(Clocks::new(log.clone())));
        ScreenAnnouncer {
            speech,
            log,
            pauses,
            top_down,
            clocks,
            menus: HashSet::new(),
            gathering: None,
            chosen: IndexMap::new(),
            rewrite: None,
            held: (IndexSet::new(), IndexSet::new()),
            opened: IndexMap::new(),
            item_words: (0, IndexMap::new()),
            detail_panels: IndexMap::new(),
            polls: 0,
            cursor_said: IndexMap::new(),
            recent: IndexMap::new(),
            on_screen_since: IndexMap::new(),
            arriving: IndexMap::new(),
            unvalued: IndexMap::new(),
            left: IndexMap::new(),
            brought: IndexMap::new(),
            placed: None,
            title: None,
            talked: (0, -REPEAT_POLLS - 1),
            lead: HashSet::new(),
            words_said: IndexMap::new(),
            told: HashSet::new(),
        }
    }

    /// Whether the details of the item a cursor has moved to are still to be said.
    pub fn gathering(&self) -> bool {
        self.gathering.is_some()
    }

    /// Did a cursor say these words a moment ago? A choice box or a list opening on them then
    /// has no news: the Mart's boxes are read by the cursor beside their words before the choice
    /// reader has found them, and "Buy" was heard from both (spike 98), as the save's YES was from
    /// its cursor and then its list (movie1, 2026-09-26).
    pub fn said_by_cursor(&mut self, text: &str) -> bool {
        self.cursor_said = self
            .cursor_said
            .iter()
            .filter(|&(_words, &said)| self.polls - said.0 <= CURSOR_HEARD_POLLS)
            .map(|(words, &said)| (words.clone(), said))
            .collect();
        self.cursor_said.contains_key(text)
    }

    /// Say the name of the place the player has just arrived in.
    ///
    /// It comes from RAM and the ROM (`Gen6Profile.poll_field`), 0.6 to 0.8 s before AreaNav's
    /// words and the location sign say the same (spike 87), so those are left unsaid when they
    /// follow it — and it is left unsaid when they came first, as they do before the field has
    /// found the zone table.
    ///
    /// `shown` is what the game's sign says where pa3ds says more, a part of a place in parts,
    /// "Southern Route 119" for the sign's "Route 119" (ADR-0042): the sign is left unsaid after
    /// it, and it is said after the sign, which says less.
    pub fn place(&mut self, name: &str, shown: Option<&str>) {
        let sign = shown.unwrap_or(name);
        if !self.fresh(sign, FIELD_ROOT) && sign == name {
            (self.log)(&format!("field place, just said elsewhere: {name}"));
            return;
        }
        self.placed = Some((sign.to_string(), self.polls));
        (self.log)(&format!("field place: {name}"));
        self.speech.say(name, Category::Screen);
    }

    /// Say one poll's worth: what the `screen` text reader and the `cursors` reader found, its
    /// words as the readers that say some of them leave them (`words`, whose texts and heard are
    /// said of the screen in place of its own), the `roots` of every layout still alive, so a
    /// menu whose layout is gone is forgotten, and the `subject`, asked only as a screen is
    /// rewritten, for the name of what it shows where that is known: the summary's Pokémon's.
    ///
    /// `chosen` gives a cursor's **cursor source**: the name of the item its screen's own
    /// objects say it is on, as the Bag's do (`gen6.screens.bag`). Its details are said the poll
    /// after it moved where the words written outside its layout since then name that item, or,
    /// none written, the words standing there do, and none is still being written, and not
    /// before, however long they wait short of their most polls: the Bag's top screen, rewritten
    /// for each item, said the last item's count and description with the next one's name when
    /// the pockets changed quickly (spike 197).
    ///
    /// `title` is the screen's title from its own objects, where it has just changed: said
    /// first, as a cursor's move is, with an item said this poll or the next queued behind it,
    /// and the screen's same words left unsaid when they come. The Bag's pocket, said from its
    /// top screen, came after the pocket's first item, "Potion", then "MEDICINE" with the count
    /// and description, and an empty pocket's 0.27 to 0.41 s after it changed (spike 297).
    /// `title_written` is what the screen writes for it where pa3ds says more, "Lumiose City" for
    /// the Town Map's "Lumiose City South Boulevard": those words are then the ones left unsaid.
    ///
    /// A cursor that knows its list owns the list and no more of its layout. The Poké Mart draws
    /// its list, the money, the count in the bag and the chosen item's description in one
    /// layout, and left to the cursor as a menu's layout is, the description was never heard as
    /// the Mart opened, nor the count as it changed (shop.ctm, 2026-09-24). A cursor over
    /// pictures alone owns those pictures: the AreaNav's tabs are drawn in its bar's layout, and
    /// left to them its View Details was never heard (or_area_nav).
    ///
    /// How the words are heard, a screen turned to, coming back or rewritten, the boxes another
    /// says and a screen turning its rows by itself, is `Heard`'s.
    ///
    /// Python's `roots`, `subject`, `chosen`, `title` and `title_written` default to None.
    #[allow(clippy::too_many_arguments)]
    pub fn say(
        &mut self,
        screen: &ScreenPoll,
        cursors: &CursorPoll,
        words: &Heard,
        roots: Option<&IndexSet<i64>>,
        subject: Option<Subject>,
        chosen: Option<&IndexMap<i64, String>>,
        title: Option<&str>,
        title_written: Option<&str>,
    ) -> Result<()> {
        self.polls += 1;
        let lines = self.speech.spoken(Category::Dialogue);
        if lines != self.talked.0 {
            self.talked = (lines, self.polls);
        }
        let (labels, quiet) = (&words.labels, &words.quiet);
        self.lead = words.lead.clone();
        self.chosen = chosen.cloned().unwrap_or_default();
        let (on_screen, settling, left) = (&words.heard, &screen.settling, &screen.left);
        let texts = &hinted(&words.texts, on_screen, &words.reread, &words.rewritten);
        for piece in texts.iter().chain(left.iter()) {
            self.words_said.shift_remove(&piece.r#box);
        }
        if let Some(title) = title {
            let written = title_written
                .filter(|written| !written.is_empty())
                .unwrap_or(title);
            self.title = Some((written.to_string(), self.polls));
            (self.log)(&format!("title: {title}"));
            self.speech.say(title, Category::Menu);
            if let Some(rewrite) = self.rewrite.take() {
                // A title turned before the rest of a rewrite is said drops it, as a cursor's
                // move does: the Fly map's cursor glided on through a place and said the next
                // one's words as the rest, "Mauville City", then "Route 110, Cycling Road…"
                // (or_bag_and_battle_bag).
                self.detail_panels
                    .entry((0, 0, 0))
                    .or_default()
                    .extend(rewrite.panels.iter().copied());
                (self.log)("screen rewritten, rest unsaid: the title turned");
            }
        }
        if let Some((title, at)) = &self.title
            && self.polls - at <= REPEAT_POLLS
        {
            // Its words written on screen are a title already said, in the details too.
            for p in texts {
                if p.plain && &p.text == title {
                    self.words_said.insert(p.r#box, (p.root, p.text.clone()));
                }
            }
        }
        let (items, under, listed, moving, rows) = (
            &cursors.items,
            &cursors.under,
            &cursors.lists,
            &cursors.moving,
            &cursors.rows,
        );
        // A cursor whose source has moved, its item not yet said, is on its way all the same.
        let chased = cursors.chased && items.is_empty();
        let mut cursored: HashSet<i64> = rows.clone();
        for pieces in under {
            if !pieces.iter().any(|p| labels.contains(&p.text)) {
                self.menus
                    .extend(pieces.iter().filter(|p| !p.picture).map(|p| p.root));
                cursored.extend(pieces.iter().map(|p| p.r#box));
            }
        }
        for boxes in listed.values() {
            cursored.extend(boxes);
        }
        if let Some(roots) = roots {
            self.menus.retain(|root| roots.contains(root));
            self.detail_panels.retain(|_cursor, panels| {
                panels.retain(|panel| roots.contains(&panel.0));
                !panels.is_empty()
            });
            self.words_said.retain(|_box, said| roots.contains(&said.0));
            self.told.retain(|told| roots.contains(&told.0));
        }

        let mut spoken: HashSet<String> = HashSet::new();
        let polls = self.polls;
        self.opened.retain(|_cursor, seen| polls - seen.1 <= 1);
        for item in items {
            // A list window draws the same kind of cursor. Over its labels, the cursor is the
            // list's, and what shows through behind the list is not its item: the options
            // confirmation's cursor held "SLOW ON" from the rows under Yes and No.
            if item.pieces.is_empty() || item.pieces.iter().any(|p| labels.contains(&p.text)) {
                continue;
            }
            let text = join(&item.pieces, self.pauses);
            // A count alone names nothing: the Pokéblock Kit's cursor sits on a picture of a
            // berry or a block and its count, and the screen writes what it is elsewhere, "16"
            // then "Cheri Berry Red" (movie30, spike 196). It is said after that, with it.
            // A nameless item, a button of no words, is said by its details alone. Not a key: the
            // name entry's number row was said late, a digit at a time, as counts naming nothing.
            // A count coming back on screen is said with what names it too, where its moves
            // have shown which panel does: L and R turn the Pokéblock Kit between the Case and
            // the Blender, each with the item it was left on, and "15" was all that was said
            // (or_pokeblock_kit).
            let counted = self::count(&text)
                && !item.key
                && self
                    .detail_panels
                    .contains_key(&(item.cursor, item.pieces[0].root, item.rows));
            let held = ((((self::count(&text) && !item.key) || text.is_empty()) && !item.opened)
                || (item.opened && counted))
                && !item.quiet;
            if text.is_empty() && item.opened {
                continue;
            }
            if item.opened {
                self.opened.insert(item.cursor, (text.clone(), self.polls));
            } else if self.opened.shift_remove(&item.cursor) == Some((text.clone(), self.polls - 1))
            {
                // The same words the poll after it opened: it has slid into place, not moved.
                (self.log)(&format!(
                    "cursor {:#010x} settled where it opened: {text}",
                    item.cursor
                ));
                cursored.extend(item.pieces.iter().map(|p| p.r#box));
                continue;
            }
            if let Some(rewrite) = self.rewrite.take() {
                // A cursor moving, or coming on screen with a screen of its own, drops the rest of
                // a screen being rewritten unsaid, as a move drops an item's details: said as it
                // stood, the Bag's panel, half written for the next item, read the next item's
                // name with the last one's count (movie33). Its panels are kept.
                self.detail_panels
                    .entry((0, 0, 0))
                    .or_default()
                    .extend(rewrite.panels.iter().copied());
                (self.log)(&format!(
                    "screen rewritten, rest unsaid: a cursor {:#010x} moved",
                    item.cursor
                ));
            }
            let count = if held { text.clone() } else { String::new() };
            // Or a poll apart, where one holds an item still being laid out (`MenuCursors`): the
            // summary's battle page drew Hold Back a poll before its contest page
            // (or_summary_moves).
            let by = self.cursor_said.get(&text).copied();
            let again = spoken.contains(&text)
                || by.is_some_and(|by| by.1 != item.cursor && self.polls - by.0 <= 1);
            (self.log)(&format!(
                "cursor {:#010x} {}: {text}{}{}  [layout {:#x}]",
                item.cursor,
                if item.opened { "opened" } else { "moved" },
                if held { " (said with its details)" } else { "" },
                if again {
                    " (just said by another cursor)"
                } else {
                    ""
                },
                item.pieces[0].root
            ));
            if !held && !again {
                // Two cursors over one item say it once: a summary's battle page and contest
                // page each keep one, and both said the move (movie32, the audit, 2026-10-10).
                // Behind a title just said, which a menu's under `interrupt` would cut off.
                let titled = self
                    .title
                    .as_ref()
                    .is_some_and(|title| self.polls - title.1 <= 1);
                self.speech.say(
                    &text,
                    if item.opened || titled {
                        Category::Prompt
                    } else {
                        Category::Menu
                    },
                );
                spoken.insert(text.clone());
            }
            self.cursor_said
                .insert(text.clone(), (self.polls, item.cursor));
            cursored.extend(item.pieces.iter().map(|p| p.r#box));
            // Only a move brings up details. A cursor coming on screen comes with whatever else
            // the key changed: the bag's cursor came back with the pocket name, and "MEDICINE"
            // was read as the details of the Potion under it. A move drops the details of the
            // item before it unsaid, as the player has moved on, but not the panels they were in.
            // A turn keeps some of the row's words, its label, as a list scrolled under a cursor
            // standing still does not, and is a move, not a cursor opening.
            let row: IndexMap<i64, String> = item
                .pieces
                .iter()
                .map(|p| (p.r#box, p.text.clone()))
                .collect();
            let (cursor, before) = &self.item_words;
            let turned = *cursor == item.cursor
                && row.len() == before.len()
                && row.keys().all(|r#box| before.contains_key(r#box))
                && row != *before
                && row
                    .iter()
                    .any(|(r#box, written)| before.get(r#box) == Some(written))
                && !item.opened
                && !held;
            self.item_words = (item.cursor, row);
            if !item.opened || held || item.details {
                if let Some(gathering) = &self.gathering {
                    self.detail_panels
                        .entry(gathering.kept())
                        .or_default()
                        .extend(gathering.panels.iter().copied());
                }
                self.gathering = Some(Gathering {
                    item: text.clone(),
                    menu: item.pieces[0].root,
                    rows: item.rows,
                    turned,
                    ..Gathering::new(item.cursor, item.quiet, count, held)
                });
            }
        }

        // What a cursor is over is its own, said or not this poll: the bag's list label "Potion"
        // settled a poll after its cursor said it and was heard again. Where the item is a count
        // alone, what changes beside a menu's rows names it: the Pokéblock Case writes the chosen
        // block's name under its grid (movie30, spike 196). Not otherwise: the PC Box rewrites its
        // box's name as its menu's cursor moves, "BOX 1" each time (movie9).
        // Words coming to a panel of the menu's layout that words have just left are its own too:
        // the Bag's party draws "ABLE!" or "UNABLE!" for a TM or a stone in place of each level,
        // and the levels again after it, and both were read at every pocket (movie31);
        // a paralysed Pokémon shows no level, and its "UNABLE!" came alone
        // (hm_tm). A question is said. Not a panel no words left: X's language select draws its
        // question in a panel of its own where its list was, "English" in the place of the
        // list's own, and the language went unsaid, "Play Pokémon X in" (x_movie1_opening). The
        // PC's rows, a panel each, are its cursor's (`MenuCursors.rows`).
        let polls = self.polls;
        self.left
            .retain(|_panel, &mut poll| polls - poll <= REPEAT_POLLS);
        for p in left {
            self.left.insert((p.root, p.panel), self.polls);
        }
        let counting = self
            .gathering
            .as_ref()
            .is_some_and(|gathering| !gathering.count.is_empty());
        // Nor a sentence while no cursor has just moved: the Pokéblock Case asks "Give the
        // Pokéblock to Pikachu?" in the words it asked which Pokémon with, under its list, where
        // going back to it rewrote "1", "Gyarados" and the counts beside it (movie33). Its rows
        // on screen or not: the Box says "Bye-bye, Seedot!" with its cursor hidden
        // (or_releasing_pokemon).
        let rowed: HashSet<i64> = if counting {
            on_screen
                .iter()
                .filter(|p| rows.contains(&p.r#box))
                .map(|p| p.root)
                .collect()
        } else {
            HashSet::new()
        };
        let asking = self.gathering.is_none();
        let news = |piece: &ScreenText| rowed.contains(&piece.root) || (asking && sentence(piece));
        // A panel framed in a menu's layout, holding none of what a cursor is over, is the
        // screen's: the battle's move info and the move to forget, each drawn beside the buttons
        // its cursor walks, were never heard (or_move-learning, 2026-10-18).
        let over: HashSet<Panel> = under.iter().flatten().map(ScreenText::group).collect();
        // `self._menus` as it stands from here on: nothing below changes it.
        let menu_roots = self.menus.clone();
        let menus = |piece: &ScreenText| {
            menu_roots.contains(&piece.root)
                && !listed.contains_key(&piece.root)
                && !(piece.frame != 0 && !over.contains(&piece.group()))
        };
        // Words coming into a cursor's own panel as it comes on screen are its list's, as words
        // coming with its layout are: Z-Power turned a battle's moves into Z-Moves, the cursor
        // said "Breakneck Blitz Normal", and the screen "Z-Growl Normal Breakneck Blitz Normal"
        // after it (sun_battle_and_z_moves). Words coming a few polls later are its list's only
        // lined up under its piece: the other button's "Hydro Vortex" came 0.21 s after the
        // cursor, starting where "Z-Aqua Ring" starts (sun_aether_foundation_nihilego_encounter),
        // and "1 Green Pokéblock +" 0.21 s after the party list's, beside it (or_pokeblock_kit).
        let polls = self.polls;
        self.brought
            .retain(|_panel, came| polls - came.0 <= REPEAT_POLLS);
        let opened: Vec<&ScreenText> = items
            .iter()
            .filter(|item| item.opened)
            .flat_map(|item| &item.pieces)
            .collect();
        let panels: IndexSet<(i64, i64)> = opened.iter().map(|p| (p.root, p.panel)).collect();
        for panel in panels {
            let there = opened
                .iter()
                .filter(|p| (p.root, p.panel) == panel)
                .map(|p| (*p).clone())
                .collect();
            self.brought.insert(panel, (polls, there));
        }
        let brought = |piece: &ScreenText| {
            self.brought
                .get(&(piece.root, piece.panel))
                .is_some_and(|(came, pieces)| {
                    *came == polls
                        || pieces.iter().any(|under| {
                            let glyph = if under.glyph > piece.glyph {
                                under.glyph
                            } else {
                                piece.glyph
                            };
                            (piece.left - under.left).abs() < glyph
                        })
                })
        };
        // Said already of a screen that says it once, however often it writes it.
        let told: HashSet<i64> = on_screen
            .iter()
            .filter(|p| p.once && self.told.contains(&(p.root, p.text.clone())))
            .map(|p| p.r#box)
            .collect();
        let heard: Vec<ScreenText> = texts
            .iter()
            .filter(|p| {
                !labels.contains(&p.text)
                    && !cursored.contains(&p.r#box)
                    && !told.contains(&p.r#box)
                    && !(menus(p)
                        && ((p.changed && !news(p))
                            || p.with_layout
                            || p.scrolled
                            || (!p.changed
                                && !sentence(p)
                                && (self.left.contains_key(&(p.root, p.panel)) || brought(p)))))
            })
            .cloned()
            .collect();
        // What ticks, turns or scores is the clocks' (`common.clocks`), neither a change nor
        // words come on screen, and taken as said.
        let unsaid = self.clocks.unsaid(
            &heard,
            texts,
            &self.on_screen_since,
            words.turns,
            words.own_clocks,
        )?;
        let mut changed: Vec<ScreenText> = heard
            .iter()
            .filter(|p| p.changed && !unsaid.contains(&p.r#box))
            .cloned()
            .collect();
        let mut shown: Vec<ScreenText> = heard
            .iter()
            .filter(|p| !p.changed && !unsaid.contains(&p.r#box))
            .cloned()
            .collect();
        let mut said: HashSet<i64> = cursored.union(&unsaid).copied().collect();
        said.extend(told);
        said.extend(quiet.iter().copied());
        let mut gathering = self.gathering.take();
        if gathering
            .as_ref()
            .is_some_and(|g| moving.contains(&g.cursor) || chased)
        {
            // The cursor is on its way elsewhere before its details settled: they are no longer
            // what it is over. The PC Box's pointer, held two polls on each slot, read Party 1's
            // summary once it showed Party 2's Pokémon (spike 129).
            if let Some(moved) = gathering.take() {
                self.detail_panels
                    .entry(moved.kept())
                    .or_default()
                    .extend(moved.panels.iter().copied());
            }
        }
        if let Some(gathering) = &mut gathering {
            let (held_changed, held_shown) = std::mem::take(&mut self.held);
            gathering.panels.extend(held_changed);
            gathering.joined.extend(held_shown);
        } else if (!moving.is_empty() || chased) && self.rewrite.is_none() {
            // What changes or comes on screen while a cursor is on its way to an item it has not
            // said yet is that item's, said as its details once it is. Polled every tick as the
            // PC Box's pointer set off, the summary turned to the slot's Pokémon a poll before
            // the slot was said, and was read first: "Windsong", then "Party 4" (heard in play,
            // 2026-11-17); and in the Battle Box, "bubbles", then "BATTLE BOX 2", the summary
            // turned before the pointer had left the slot before (or_battle_box).
            self.held.0.extend(changed.iter().map(ScreenText::group));
            self.held.1.extend(shown.iter().map(ScreenText::group));
            if !changed.is_empty() || !shown.is_empty() {
                (self.log)(&format!(
                    "screen held for a cursor on its way: {}",
                    changed
                        .iter()
                        .chain(&shown)
                        .map(|p| p.text.as_str())
                        .collect::<Vec<&str>>()
                        .join(", ")
                ));
            }
            said.extend(changed.iter().chain(&shown).map(|p| p.r#box));
            changed = Vec::new();
            shown = Vec::new();
        } else if !self.held.0.is_empty() || !self.held.1.is_empty() {
            self.held = (IndexSet::new(), IndexSet::new());
        }
        if gathering.is_none() && self.rewrite.is_none() {
            let changed_rows = rows_of(&changed, on_screen, labels);
            if changed_rows.len() as i64 >= REWRITE_ROWS {
                said.extend(self.start_rewrite(&changed_rows, on_screen, subject)?);
            }
        } else if let Some(rewrite) = &mut self.rewrite {
            // A first row written again before the rest is said is said again with it: the Sell
            // screen's count went on to 3 after 2 was said.
            for p in &changed {
                rewrite.said.remove(&p.r#box);
            }
            if rewrite.lead.1.is_empty() {
                // Among all it has written, and not this poll's alone: the summary's name can be
                // written a poll before its record is (us_pc).
                let groups: HashSet<Panel> = rewrite
                    .panels
                    .iter()
                    .copied()
                    .chain(changed.iter().map(ScreenText::group))
                    .collect();
                let written: Vec<ScreenText> = on_screen
                    .iter()
                    .filter(|p| groups.contains(&p.group()))
                    .cloned()
                    .collect();
                let rows = rows_of(&written, on_screen, labels);
                let name = match subject {
                    Some(subject) => subject()?,
                    None => None,
                };
                if let Some(first) = naming(&rows, name.as_deref()) {
                    said.extend(self.lead_rewrite(&first));
                }
            }
        }
        let ours: IndexSet<Panel> = match &gathering {
            Some(gathering) if !gathering.count.is_empty() => self
                .detail_panels
                .get(&gathering.kept())
                .cloned()
                .unwrap_or_default(),
            _ => IndexSet::new(),
        };
        // `gathered = gathering or self._rewrite`, taken out of its place while it is worked on
        // and put back where it was if it has not settled.
        let is_gathering = gathering.is_some();
        let gathered = if is_gathering {
            gathering
        } else {
            self.rewrite.take()
        };
        if let Some(mut gathered) = gathered {
            // Words coming on screen meanwhile are part of it: the Mart's count and description
            // coming back as its cursor leaves Quit were two lines, and a contest's move panel,
            // shown afresh for each move, half of one (the audit, 2026-10-10). Not a layout
            // opening, which is a screen of its own, nor words new to a menu, as a question is;
            // but a panel the cursor's moves have shown names a count held for it, coming back
            // with its screen: L and R turn the Pokéblock Kit to the Blender, and its berry was
            // said apart from the count it named, "Cheri Berry Red, A Berry…", "Berry Blender",
            // "15" (or_pokeblock_kit). A cursor saying a name of its own does not wait for it:
            // the Box's summary came half a second after "BOX 1, row 1, column 1"
            // (or_organize_boxes).
            let joining: Vec<ScreenText> = shown
                .iter()
                .filter(|p| (!p.with_layout && !menus(p)) || ours.contains(&p.group()))
                .cloned()
                .collect();
            gathered
                .panels
                .extend(changed.iter().map(ScreenText::group));
            gathered
                .joined
                .extend(joining.iter().map(ScreenText::group));
            let menu = gathered.menu;
            gathered.written.extend(
                texts
                    .iter()
                    .filter(|p| p.root != menu)
                    .map(|p| p.text.clone()),
            );
            let joined: HashSet<i64> = joining.iter().map(|p| p.r#box).collect();
            shown.retain(|p| !joined.contains(&p.r#box));
            // Nor taken back in as what stayed beside the rest: the Blender's title came with its
            // berry and brought it back, said twice.
            said.extend(joined.iter().copied());
            gathered.said.extend(shown.iter().map(|p| p.r#box));
            changed = Vec::new();
            if !self.settled(&gathered, settling, on_screen) {
                gathered.polls += 1;
                if is_gathering {
                    self.gathering = Some(gathered);
                } else {
                    self.rewrite = Some(gathered);
                }
            } else if is_gathering {
                said.extend(self.say_details(&gathered, on_screen, labels, &cursored));
            } else {
                said.extend(self.say_rewrite(&gathered, on_screen, labels, &cursored));
            }
        }

        // What arrived before a change is said before it: the level up's gains, then its totals.
        let changed_roots: HashSet<i64> =
            texts.iter().filter(|p| p.changed).map(|p| p.root).collect();
        let (moved_on, ready) = self.arrived(&shown, on_screen, settling, &changed_roots);
        // A layout that came with words a poll before a cursor showed on it is a menu all the
        // same: the Bag coming back after a move was learned read its list a row at a time. A
        // sentence is still said: a Secret Base's "You cannot set it there!".
        let [moved_on, ready] = [moved_on, ready].map(|pieces| {
            pieces
                .into_iter()
                .filter(|p| !(p.with_layout && menus(p) && !sentence(p)))
                .collect::<Vec<ScreenText>>()
        });
        // Words arriving now are said with the rest of this poll, not taken for what moved on.
        let coming: HashSet<i64> = ready.iter().map(|p| p.r#box).collect();
        let kept: HashSet<i64> = cursored.union(&coming).copied().collect();
        self.say_shown(&moved_on, on_screen, &mut said, labels, &kept, left);

        // A changed value's row is what was already there: what comes on screen with it is said
        // after, and was said twice when a panel took it in.
        let arriving: HashSet<i64> = shown.iter().map(|p| p.r#box).collect();
        let around: Vec<ScreenText> = on_screen
            .iter()
            .filter(|p| !arriving.contains(&p.r#box))
            .cloned()
            .collect();
        for group in rows_of(&changed, &around, labels) {
            let text = join(&group, self.pauses);
            said.extend(group.iter().map(|p| p.r#box));
            if !self.fresh(&text, group[0].root) {
                (self.log)(&format!(
                    "screen changed, just said elsewhere: {text}  [layout {:#x}]",
                    group[0].root
                ));
                continue;
            }
            (self.log)(&format!(
                "screen changed: {text}  [layout {:#x}]",
                group[0].root
            ));
            // A menu's under `interrupt`, a screen's elsewhere: a battle's ability popup turned
            // "Ralts's Trace!" into "Ralts's Pickup!" 1.4 s later, and cut it off (or_ralts_trace).
            self.speech.say(
                &text,
                if self.menus.contains(&group[0].root) {
                    Category::Menu
                } else {
                    Category::Screen
                },
            );
        }

        self.say_shown(&ready, on_screen, &mut said, labels, &cursored, left);
        self.say_what_is_left(left, on_screen, &mut said)
    }

    /// Say the letters left in a name a letter has just been deleted from.
    ///
    /// A name is typed a letter to a TextBox, so deleting one only takes words off the screen,
    /// which says nothing at all. What is left is said instead. A group of
    /// one-character words on one row is a name being spelled out; words leaving anywhere else are
    /// not news of their own.
    fn say_what_is_left(
        &mut self,
        left: &[ScreenText],
        on_screen: &[ScreenText],
        said: &mut HashSet<i64>,
    ) -> Result<()> {
        let groups: IndexSet<(i64, i64)> = left
            .iter()
            .map(|piece| (piece.root, piece.parent))
            .collect();
        for group in groups {
            let rest: Vec<ScreenText> = on_screen
                .iter()
                .filter(|piece| (piece.root, piece.parent) == group && !said.contains(&piece.r#box))
                .cloned()
                .collect();
            if rest.len() < 2 || rest.iter().any(|piece| piece.text.chars().count() != 1) {
                continue;
            }
            let mut rows_of: HashSet<i64> = HashSet::new();
            for piece in &rest {
                rows_of.insert(py::round(piece.row)?);
            }
            if rows_of.len() > 1 {
                continue;
            }
            let text = join(&distinct(in_rows(rest.clone())), self.pauses);
            said.extend(rest.iter().map(|piece| piece.r#box));
            (self.log)(&format!("screen left: {text}  [layout {:#x}]", group.0));
            self.speech.say(&text, Category::Screen);
        }
        Ok(())
    }

    /// Say what came on screen: one utterance per panel, queued in build order, rather than one
    /// run for the whole poll. Two panels are two things, and the battle's HP box proved it: the
    /// player's level and HP and the wild Pokemon's level ran together as "6 22/ 22 2". `left`
    /// is what left the screen this poll (`_with_what_stayed`).
    fn say_shown(
        &mut self,
        shown: &[ScreenText],
        on_screen: &[ScreenText],
        said: &mut HashSet<i64>,
        labels: &HashSet<String>,
        kept: &HashSet<i64>,
        left: &[ScreenText],
    ) {
        if shown.is_empty() {
            return;
        }
        let shown = with_row_mates(shown, on_screen, kept, labels);
        let stayed = self.with_what_stayed(&shown, on_screen, said, labels, left);
        for pieces in panels_of(&stayed, on_screen, self.top_down) {
            if pieces.is_empty() {
                continue;
            }
            let text = join(&pieces, self.pauses);
            let root = pieces[0].root;
            said.extend(pieces.iter().map(|p| p.r#box));
            self.remember(&pieces);
            // Nor the item a cursor has just said: the Bag's panel names it as it opens. A letter
            // typed is said, though its key was (`letter`).
            if !self.fresh(&text, root)
                || (self.said_by_cursor(&text) && !pieces.iter().all(letter))
            {
                (self.log)(&format!(
                    "screen shown, just said elsewhere: {text}  [layout {root:#x}]"
                ));
                continue;
            }
            (self.log)(&format!("screen shown: {text}  [layout {root:#x}]"));
            let leading = self.lead.contains(&root);
            if leading {
                self.lead = HashSet::new();
            }
            self.speech.say(
                &text,
                if leading {
                    Category::Menu
                } else {
                    Category::Screen
                },
            );
        }
    }

    /// What came on screen and is ready to say, as (what its layout has moved on from, the
    /// rest): the words of layouts no longer being written, with what came before them, or that
    /// have waited their most polls.
    ///
    /// The level up reveals its rows over half a second and writes each value a poll after its
    /// label, and said a row and a half, then a label and values out of step, then the rest: "HP",
    /// "+ 2 ATTACK + 0 DEFENSE SP. ATK SP. DEF", "+ 1 + 1 SPEED + 1" (battles2.ctm).
    /// A layout whose words change or leave has moved on, and what arrived is said
    /// at once, as it was: the gains were on screen for under a second before the totals replaced
    /// them, and waiting on, then dropping what had changed, lost them all. `changed` is the roots
    /// of the layouts with words changed this poll.
    fn arrived(
        &mut self,
        shown: &[ScreenText],
        on_screen: &[ScreenText],
        settling: &IndexSet<i64>,
        changed: &HashSet<i64>,
    ) -> (Vec<ScreenText>, Vec<ScreenText>) {
        let mut since: IndexMap<i64, i64> = IndexMap::new();
        for piece in on_screen {
            let at = self
                .on_screen_since
                .get(&piece.root)
                .copied()
                .unwrap_or(self.polls);
            since.insert(piece.root, at);
        }
        self.on_screen_since = since;
        let mut now: IndexMap<i64, &str> = IndexMap::new();
        for piece in on_screen {
            now.insert(piece.r#box, piece.text.as_str());
        }
        let mut moved_on: Vec<ScreenText> = Vec::new();
        let mut ready: Vec<ScreenText> = Vec::new();
        for piece in shown {
            let opening = self.polls
                - self
                    .on_screen_since
                    .get(&piece.root)
                    .copied()
                    .unwrap_or(self.polls);
            if self.arriving.contains_key(&piece.root) || opening < ARRIVAL_MAX_POLLS {
                self.arriving
                    .entry(piece.root)
                    .or_default()
                    .push((self.polls, piece.clone()));
            } else {
                // A screen already up for a while is not being revealed: a letter typed into a
                // name is said as it is typed, where holding it said "w e e" for two quick
                // letters.
                ready.push(piece.clone());
            }
        }
        let roots: Vec<i64> = self.arriving.keys().copied().collect();
        for root in roots {
            let waiting = &self.arriving[&root];
            let since = waiting[0].0;
            let gone = changed.contains(&root)
                || waiting
                    .iter()
                    .any(|(_poll, p)| now.get(&p.r#box).copied() != Some(p.text.as_str()));
            if !gone && settling.contains(&root) && self.polls - since < ARRIVAL_MAX_POLLS - 1 {
                continue;
            }
            let waiting = self.arriving.shift_remove(&root).unwrap_or_default();
            for (poll, piece) in waiting {
                // Words arriving with the change are part of what it brought, and follow it.
                if gone && poll < self.polls {
                    moved_on.push(piece);
                } else {
                    ready.push(piece);
                }
            }
        }
        let (moved_on, ready) = self.with_values(moved_on, ready, on_screen);
        (
            py::sorted_by_lt(moved_on, |a, b| reading_order(a) < reading_order(b)),
            py::sorted_by_lt(ready, |a, b| reading_order(a) < reading_order(b)),
        )
    }

    /// What arrived less the labels the game's text names that have no value in their group
    /// yet, which wait for one and come with it: the Pokédex's registration after a catch draws
    /// TYPE, HEIGHT, WEIGHT and "Times encountered:" 2.2 s before their values, and was heard as a
    /// chart, "208 Groudon TYPE HEIGHT WEIGHT Times encountered:", then the values with only some
    /// of their labels again (or_groudon_master_ball, a player's report). A label comes with a
    /// value said, not one on screen: values are on screen a poll before they hold still, and
    /// the labels came alone with them, then again with the values. It waits at most
    /// `LABEL_POLLS`, and one gone or rewritten meanwhile is not said.
    fn with_values(
        &mut self,
        moved_on: Vec<ScreenText>,
        mut ready: Vec<ScreenText>,
        on_screen: &[ScreenText],
    ) -> (Vec<ScreenText>, Vec<ScreenText>) {
        let valued: HashSet<(i64, i64)> = on_screen
            .iter()
            .filter(|p| !p.label && !p.plain)
            .map(ScreenText::group)
            .collect();
        let arrived: HashSet<(i64, i64)> = moved_on
            .iter()
            .chain(&ready)
            .filter(|p| !p.label && !p.plain)
            .map(ScreenText::group)
            .collect();
        let held: Vec<&ScreenText> = moved_on
            .iter()
            .chain(&ready)
            .filter(|p| p.label && !valued.contains(&p.group()))
            .collect();
        for piece in &held {
            self.unvalued
                .entry(piece.r#box)
                .or_insert_with(|| (self.polls, (*piece).clone()));
        }
        let kept: HashSet<i64> = held.iter().map(|p| p.r#box).collect();
        let moved_on: Vec<ScreenText> = moved_on
            .into_iter()
            .filter(|p| !kept.contains(&p.r#box))
            .collect();
        ready.retain(|p| !kept.contains(&p.r#box));
        let mut now: IndexMap<i64, &ScreenText> = IndexMap::new();
        for p in on_screen {
            now.insert(p.r#box, p);
        }
        let boxes: Vec<i64> = self.unvalued.keys().copied().collect();
        for r#box in boxes {
            let (since, piece) = &self.unvalued[&r#box];
            let (since, group) = (*since, piece.group());
            let current = now.get(&r#box).filter(|current| current.text == piece.text);
            match current {
                None => {
                    self.unvalued.shift_remove(&r#box);
                }
                Some(current) => {
                    if arrived.contains(&group) || self.polls - since >= LABEL_POLLS {
                        self.unvalued.shift_remove(&r#box);
                        ready.push((*current).clone());
                    }
                }
            }
        }
        (moved_on, ready)
    }

    /// Is this not what another layout said a moment ago? Remembers it when it is not.
    ///
    /// Walking onto Route 101 said it twice: AreaNav's words changed on the bottom screen, and the
    /// location sign came up on the top with the same words a poll later.
    /// The same layout saying the same words again, as a description does when the cursor comes
    /// back to a move, is heard again.
    fn fresh(&mut self, text: &str, root: i64) -> bool {
        if let Some((placed, at)) = &self.placed
            && root != FIELD_ROOT
            && text == placed
            && self.polls - at <= PLACE_POLLS
        {
            return false;
        }
        if let Some((title, at)) = &self.title
            && text == title
            && self.polls - at <= REPEAT_POLLS
        {
            return false;
        }
        if let Some(&(poll, where_)) = self.recent.get(text)
            && where_ != root
            && self.polls - poll <= REPEAT_POLLS
        {
            return false;
        }
        self.recent = self
            .recent
            .iter()
            .filter(|&(_words, &(poll, _where))| self.polls - poll <= REPEAT_POLLS)
            .map(|(words, &seen)| (words.clone(), seen))
            .collect();
        self.recent.insert(text.to_string(), (self.polls, root));
        true
    }

    /// Have the details settled: waited their polls, with nothing in them still being written?
    ///
    /// A move's description was written a poll after its panel, and was read after the panel
    /// where it was read before it every other time. Before any panel is known, any words still
    /// being written anywhere may be the details, so they are waited for too.
    fn settled(
        &self,
        gathering: &Gathering,
        settling: &IndexSet<i64>,
        on_screen: &[ScreenText],
    ) -> bool {
        if gathering.polls >= DETAIL_MAX_POLLS {
            return true;
        }
        if let Some(named) = self.chosen.get(&gathering.cursor) {
            // The item's own source says when they are its: once the screen names it (`say`).
            // Nothing written since the move, the screen still stands for the item it named: an
            // item taken up with Y is chosen again, and the top screen is not written again.
            let standing: HashSet<String>;
            let words = if gathering.written.is_empty() {
                standing = on_screen
                    .iter()
                    .filter(|p| p.root != gathering.menu)
                    .map(|p| p.text.clone())
                    .collect();
                &standing
            } else {
                &gathering.written
            };
            if gathering.polls < 1 || !words.iter().any(|text| names(text, named)) {
                return false;
            }
        } else if gathering.polls < DETAIL_POLLS
            && !(!gathering.count.is_empty()
                && gathering.polls >= 1
                && self
                    .detail_panels
                    .get(&gathering.kept())
                    .is_some_and(|known| gathering.panels.iter().any(|p| known.contains(p))))
        {
            // A count waits only for the panel its moves have shown names it: the Pokéblock
            // Case writes the block's name as its cursor moves, read the poll after, and the
            // count was said a poll later still (or_pokeblock_kit).
            return false;
        }
        let mut panels: IndexSet<Panel> = IndexSet::new();
        if let Some(known) = self.detail_panels.get(&gathering.kept()) {
            panels.extend(known.iter().copied());
        }
        panels.extend(gathering.panels.iter().copied());
        panels.extend(gathering.joined.iter().copied());
        let roots: HashSet<i64> = panels.iter().map(|&(root, _parent)| root).collect();
        if roots.is_empty() {
            settling.is_empty()
        } else {
            !roots.iter().any(|root| settling.contains(root))
        }
    }

    /// Say every panel the cursor's moves have changed, in the order the screen built them,
    /// each row by row, as one line that never interrupts. Returns the TextBoxes said.
    ///
    /// A line a panel, said as menus are, cut off the item they belong to under `interrupt`, and
    /// each other; the next item still cuts them off.
    fn say_details(
        &mut self,
        gathering: &Gathering,
        on_screen: &[ScreenText],
        labels: &HashSet<String>,
        cursored: &HashSet<i64>,
    ) -> HashSet<i64> {
        self.gathering = None;
        let kept = self.detail_panels.entry(gathering.kept()).or_default();
        kept.extend(gathering.panels.iter().copied());
        if gathering.turned && gathering.panels.is_empty() && gathering.joined.is_empty() {
            return HashSet::new();
        }
        let mut panels = kept.clone();
        panels.extend(gathering.joined.iter().copied());
        // Words hung under a label are of the label's panel: the Bag's TM pocket hangs each number
        // under its own, and a number this move left as it was went unsaid, "TYPE Fighting POWER
        // CATEGORY STATUS ACCURACY PP" (or_tm-hm, 2026-10-18).
        let hung: Vec<Panel> = on_screen
            .iter()
            .filter(|p| panels.contains(&p.group()))
            .map(|p| (p.root, p.r#box))
            .collect();
        panels.extend(hung);
        // Only the layouts this move changed: a summary keeps its other page's panel on screen,
        // left as that page last showed it, and Zen Headbutt's details on the contest page were
        // read with Iron Defense's from the battle page (movie32).
        let changed: HashSet<i64> = gathering
            .panels
            .iter()
            .chain(gathering.joined.iter())
            .map(|&(root, _group)| root)
            .collect();
        let mut said: HashSet<i64> = HashSet::new();
        let mut texts: Vec<String> = Vec::new();
        let mut roots: Vec<i64> = Vec::new();
        // A group drawn wholly beside a column of two rows or more is read with it as one table,
        // row by row: the Bag's TM pocket hangs each of a move's numbers from a pane of its own,
        // and they were said after their labels, "TYPE Normal POWER CATEGORY SPECIAL ACCURACY
        // PP, 15, 100, 40" (movie30). Not beside a lone row: the PC Box's name and level, read as
        // one, put the level first, drawn a little higher (movie6). Nor a group of its own rows:
        // a summary's move panel, one row of it beside the contest page's labels, was read in
        // among them (movie7).
        let mut tables: Vec<Vec<ScreenText>> = Vec::new();
        let built: IndexSet<Panel> = on_screen.iter().map(ScreenText::group).collect();
        for panel in built {
            if !panels.contains(&panel) || (!changed.is_empty() && !changed.contains(&panel.0)) {
                continue;
            }
            // Nor the item the cursor said, nor a title still saying what was last said of it:
            // the Bag's pocket and item were the first words of every item's details,
            // "MEDICINE Full Heal", then the count and the description. A
            // name's letter is never the item, though its key was the cursor's (`letter`), nor
            // a label's value (`valued`).
            let pieces: Vec<ScreenText> = on_screen
                .iter()
                .filter(|p| {
                    p.group() == panel
                        && !labels.contains(&p.text)
                        && !gathering.said.contains(&p.r#box)
                        && !cursored.contains(&p.r#box)
                        && (p.text != gathering.item || letter(p) || valued(p, on_screen))
                        && !self.heading(p, on_screen)
                })
                .map(|p| without(p, &gathering.item))
                .collect();
            let beside = tables.iter_mut().find(|table| {
                !table.is_empty()
                    && !pieces.is_empty()
                    && table[0].root == pieces[0].root
                    && row_count(table) >= 2
                    && pieces
                        .iter()
                        .filter(|b| b.glyph > 0.0)
                        .all(|b| table.iter().any(|a| side_by_side(a, b)))
            });
            match beside {
                Some(table) => table.extend(pieces),
                None => tables.push(pieces),
            }
        }
        for table in tables {
            let groups: IndexSet<(i64, i64)> = table.iter().map(|p| p.group()).collect();
            let ordered = if groups.len() > 1 {
                by_rows(table)
            } else {
                columns(&table)
            };
            let group = under_their_labels(distinct(ordered));
            if !group.is_empty() {
                let mut text = join(&group, self.pauses);
                if gathering.held && !gathering.count.is_empty() && texts.is_empty() {
                    let first: Vec<ScreenText> = group
                        .iter()
                        .filter(|p| (p.row - group[0].row).abs() < group[0].glyph / 2.0)
                        .cloned()
                        .collect();
                    let rest = py::slice_from(&group, first.len() as i64).to_vec();
                    text = format!("{} {}", join(&first, self.pauses), gathering.count);
                    if !rest.is_empty() {
                        text = one_line(&[text, join(&rest, self.pauses)]);
                    }
                }
                if gathering.quiet {
                    (self.log)(&format!(
                        "details, unsaid: {text}  [layout {:#x}]",
                        group[0].root
                    ));
                } else {
                    texts.push(text);
                    roots.push(group[0].root);
                    self.remember(&group);
                }
                said.extend(group.iter().map(|p| p.r#box));
            }
        }
        if texts.is_empty() && !gathering.count.is_empty() {
            // Nothing names it: the count is said alone, late rather than never.
            (texts, roots) = (vec![gathering.count.clone()], vec![0]);
        }
        if !texts.is_empty() {
            let line = one_line(&texts);
            let r#where = roots
                .iter()
                .collect::<IndexSet<_>>()
                .iter()
                .map(|root| format!("{root:#x}"))
                .collect::<Vec<_>>()
                .join(", ");
            (self.log)(&format!("details: {line}  [layout {where}]"));
            self.speech.say(&line, Category::Screen);
        }
        said
    }

    /// These have been said.
    fn remember(&mut self, pieces: &[ScreenText]) {
        for piece in pieces {
            self.words_said
                .insert(piece.r#box, (piece.root, piece.text.clone()));
            if piece.once {
                self.told.insert((piece.root, piece.text.clone()));
            }
        }
    }

    /// Is this the screen's own and no item's, a title or a count of the whole of it, whose words
    /// were said and have not changed since, nor any beside it on its row? A label alone on its
    /// row, a move's "Category" beside no icon, is still said, and a title beside a value of its
    /// panel is with it: not beside a row of a list, scrolled level with it. Or said already of a
    /// screen that says it once (`ScreenText.once`)?
    fn heading(&self, piece: &ScreenText, on_screen: &[ScreenText]) -> bool {
        let stale = |p: &ScreenText| {
            p.plain && self.words_said.get(&p.r#box) == Some(&(p.root, p.text.clone()))
        };
        if piece.once {
            return self.told.contains(&(piece.root, piece.text.clone()));
        }
        stale(piece)
            && on_screen
                .iter()
                .filter(|other| {
                    other.r#box != piece.r#box
                        && other.group() == piece.group()
                        && side_by_side(other, piece)
                })
                .all(stale)
    }

    /// Say the first row of a screen rewritten at once, as a cursor's item is, and gather the
    /// rest as its details. Returns the TextBoxes said.
    ///
    /// The first row is the one naming the `subject` (`naming`), or else the first in reading
    /// order that is no sentence: the summary's stats are on the top screen and built first, its
    /// Pokémon's name on the bottom, and the Pokédex's other languages put the entry's
    /// description before its number and name (movie7). A name not on screen yet is waited for
    /// while the rest settles: read half written, Sun's summary was led by its To Next Lv.,
    /// "91" (us_pc).
    fn start_rewrite(
        &mut self,
        rows: &[Vec<ScreenText>],
        on_screen: &[ScreenText],
        subject: Option<Subject>,
    ) -> Result<HashSet<i64>> {
        self.rewrite = Some(Gathering::new(0, false, String::new(), false));
        let name = match subject {
            Some(subject) => subject()?,
            None => None,
        };
        let first = match naming(rows, name.as_deref()) {
            Some(first) => first,
            None => {
                if let Some(name) = name.filter(|name| !name.is_empty())
                    && on_screen.iter().all(|p| py::strip(&p.text) != name)
                {
                    return Ok(HashSet::new());
                }
                rows.iter()
                    .find(|row| !row.iter().any(sentence))
                    .unwrap_or(&rows[0])
                    .clone()
            }
        };
        Ok(self.lead_rewrite(&first))
    }

    /// Say the first row of a screen rewritten, the one gathered (`rewrite`). Returns the
    /// TextBoxes said.
    fn lead_rewrite(&mut self, first: &[ScreenText]) -> HashSet<i64> {
        let text = join(first, self.pauses);
        let root = first[0].root;
        if let Some(rewrite) = &mut self.rewrite {
            rewrite.lead = (root, text.clone());
            rewrite.said.extend(first.iter().map(|p| p.r#box));
        }
        self.remember(first);
        if self.fresh(&text, root) {
            (self.log)(&format!("screen rewritten: {text}  [layout {root:#x}]"));
            // Behind a title just said, as a cursor's item is: Trainer's Eye's card, rewritten
            // as the area turned, cut off the area's name, "Route 114", then "Kindler Bernie"
            // (or_areanav_trainers_bug, heard in play). And behind a line the game has just said: a
            // Mart writes the count after a purchase under "Here you go. Thank you." (sun_pokemart).
            let queued = self
                .title
                .as_ref()
                .is_some_and(|(_, at)| self.polls - at <= 1)
                || self.polls - self.talked.1 <= REPEAT_POLLS;
            self.speech.say(
                &text,
                if queued {
                    Category::Prompt
                } else {
                    Category::Menu
                },
            );
        } else {
            (self.log)(&format!(
                "screen rewritten, just said elsewhere: {text}  [layout {root:#x}]"
            ));
        }
        first.iter().map(|p| p.r#box).collect()
    }

    /// Say the rest of a screen rewritten once it has settled, as a cursor's details are: every
    /// panel its rewrites have changed in the layouts this one changed, whole, as a screen
    /// opening is read, with the words beside them on their rows that stayed as they were
    /// (`_row_mates`), as one line that never interrupts, its first row's layout first. Returns
    /// the TextBoxes said.
    ///
    /// Words two layouts draw alike are said once: the summary keeps its other pages on screen,
    /// "Name Poochyena" on two of them.
    fn say_rewrite(
        &mut self,
        rewrite: &Gathering,
        on_screen: &[ScreenText],
        labels: &HashSet<String>,
        cursored: &HashSet<i64>,
    ) -> HashSet<i64> {
        self.rewrite = None;
        let kept = self.detail_panels.entry((0, 0, 0)).or_default();
        kept.extend(rewrite.panels.iter().copied());
        let mut panels = kept.clone();
        panels.extend(rewrite.joined.iter().copied());
        let roots: HashSet<i64> = rewrite
            .panels
            .iter()
            .chain(rewrite.joined.iter())
            .map(|&(root, _group)| root)
            .collect();
        let pieces: Vec<ScreenText> = on_screen
            .iter()
            .filter(|p| {
                panels.contains(&p.group())
                    && roots.contains(&p.root)
                    && !labels.contains(&p.text)
                    && !cursored.contains(&p.r#box)
                    && !rewrite.said.contains(&p.r#box)
                    && !self.heading(p, on_screen)
            })
            .cloned()
            .collect();
        let kept: HashSet<i64> = cursored.union(&rewrite.said).copied().collect();
        let pieces = row_mates(&pieces, on_screen, labels, &kept, &rewrite.said);
        let (lead, first) = &rewrite.lead;
        let mut parts: IndexMap<String, i64> = IndexMap::new();
        for group in panels_of(&pieces, on_screen, self.top_down) {
            let text = join(&group, self.pauses);
            // Nor what a cursor has just said: the Bag's, back on Exp. Share as the pocket
            // changed, and the panel's own "Exp. Share" after it (movie30).
            if text != *first && !self.said_by_cursor(&text) {
                parts.entry(text).or_insert(group[0].root);
            }
        }
        // `sorted(parts, key=lambda text: parts[text] != lead)`: the lead's first, each side in
        // the order it came, as Python's sort is stable.
        let texts: Vec<String> = parts
            .iter()
            .filter(|&(_text, root)| root == lead)
            .chain(parts.iter().filter(|&(_text, root)| root != lead))
            .map(|(text, _root)| text.clone())
            .collect();
        if !texts.is_empty() {
            let line = one_line(&texts);
            let r#where = parts
                .values()
                .collect::<IndexSet<_>>()
                .iter()
                .map(|root| format!("{root:#x}"))
                .collect::<Vec<_>>()
                .join(", ");
            (self.log)(&format!("screen rewritten, then: {line}  [layout {where}]"));
            self.speech.say(
                &line,
                if first.is_empty() {
                    Category::Menu
                } else {
                    Category::Screen
                },
            );
            self.remember(&pieces);
        }
        pieces.iter().map(|p| p.r#box).collect()
    }

    /// What came on screen, with the rest of each layout that some of it came back to.
    ///
    /// Returning from the move list brought back only the summary's panel that had faded, "OT wee
    /// ID No. …", where opening the summary read its stats and name as well: the move list keeps
    /// those on screen. A screen coming back is read as it opened, so words
    /// coming back to a layout bring what stayed in it. A menu's layout is left to its cursor, and
    /// words new to a layout come alone, as a question does. So do words that came back where
    /// words of their panel were leaving, `left`, and what comes with them: the screen changed
    /// what it shows there, and did not come back. Each of Tile Puzzle's difficulty buttons, one
    /// panel slid or swapped in for the last, read "Select a difficulty level." over it twice
    /// (or_amie_tile_puzzle_play_again). Not words of another panel: the summary's "OT" panel
    /// comes back where the move list leaves, and brings its stats and name (or_menus). A screen
    /// coming back by sliding in is still one coming
    /// back: the decorate screen's counts slide back up as it returns, and bring its wallpaper's
    /// name and "Interior Items Poké Puffs" (or_amie_interior_items). And while a game that times
    /// the player runs every word comes alone, as its pop-ups come back where they were:
    /// Unlimited's "+2 Points", popped up at each piece put home, read its instructions and its
    /// clock again each time (or_amie_tile_puzzle_unlimited).
    fn with_what_stayed(
        &self,
        shown: &[ScreenText],
        on_screen: &[ScreenText],
        said: &HashSet<i64>,
        labels: &HashSet<String>,
        left: &[ScreenText],
    ) -> Vec<ScreenText> {
        if self.clocks.timed() {
            return shown.to_vec();
        }
        let swapped: HashSet<i64> = shown
            .iter()
            .filter(|p| left.iter().any(|gone| p.over(gone)))
            .map(|p| p.root)
            .collect();
        let back: HashSet<i64> = shown
            .iter()
            .filter(|p| p.returned && !self.menus.contains(&p.root) && !swapped.contains(&p.root))
            .map(|p| p.root)
            .collect();
        if back.is_empty() {
            return shown.to_vec();
        }
        let boxes: HashSet<i64> = shown.iter().map(|p| p.r#box).collect();
        let stayed = on_screen.iter().filter(|p| {
            back.contains(&p.root)
                && !boxes.contains(&p.r#box)
                && !said.contains(&p.r#box)
                && !labels.contains(&p.text)
        });
        let all: Vec<ScreenText> = shown.iter().chain(stayed).cloned().collect();
        py::sorted_by_lt(all, |a, b| (!a.top, a.r#box) < (!b.top, b.r#box))
    }
}

/// A screen rewritten, with the words beside its own on their rows that stayed as they were:
/// each next to one of its words, or to one so taken, in a group it left alone. The summary
/// turned to another Pokémon said "OT" without its name, the same Trainer's, a move without its
/// type where the last Pokémon's move there had the same, and the level bare (us_party). Not
/// words of a group the rewrite changed, which are its own, nor `kept`; and only in a panel it
/// changed on more than one row, its `lead` row said first among them, a page rewritten: the
/// AreaNav's bar, "View Details" written again as the area turned, took the tab beside it,
/// "Secret Bases" (or_areanav_bases). Nor a word after a number.
fn row_mates(
    pieces: &[ScreenText],
    on_screen: &[ScreenText],
    labels: &HashSet<String>,
    kept: &HashSet<i64>,
    lead: &HashSet<i64>,
) -> Vec<ScreenText> {
    let mut said: HashSet<i64> = pieces.iter().map(|p| p.r#box).collect();
    let changed: HashSet<(i64, i64)> = pieces.iter().map(|p| p.group()).collect();
    let written: Vec<&ScreenText> = pieces
        .iter()
        .chain(on_screen.iter().filter(|p| lead.contains(&p.r#box)))
        .collect();
    let pages: HashSet<(i64, i64)> = written
        .iter()
        .filter(|p| {
            written.iter().any(|o| {
                o.root == p.root && o.panel == p.panel && o.glyph > 0.0 && !side_by_side(o, p)
            })
        })
        .map(|p| (p.root, p.panel))
        .collect();
    let rest: Vec<&ScreenText> = on_screen
        .iter()
        .filter(|q| {
            !said.contains(&q.r#box)
                && !kept.contains(&q.r#box)
                && !changed.contains(&q.group())
                && pages.contains(&(q.root, q.panel))
                && !labels.contains(&q.text)
                && q.glyph > 0.0
        })
        .collect();
    let mut grew = true;
    while grew {
        grew = false;
        for q in &rest {
            if said.contains(&q.r#box) {
                continue;
            }
            let row: Vec<&ScreenText> = on_screen
                .iter()
                .filter(|r| r.r#box != q.r#box && r.root == q.root && side_by_side(r, q))
                .collect();
            let middle = (q.left + q.right) / 2.0;
            // `max(left, key=right)` and `min(right, key=left)`: the first of the most.
            let mut before: Option<&ScreenText> = None;
            let mut after: Option<&ScreenText> = None;
            for &r in &row {
                let centre = (r.left + r.right) / 2.0;
                if centre < middle && before.is_none_or(|b| r.right > b.right) {
                    before = Some(r);
                }
                if centre > middle && after.is_none_or(|a| r.left < a.left) {
                    after = Some(r);
                }
            }
            // A word after a number is no part of it but a button or the next column's: the Bag
            // took its sort button, "MONEY $36,312 SORT" (us_pokemart).
            if after.is_some_and(|after| said.contains(&after.r#box))
                || before.is_some_and(|before| {
                    said.contains(&before.r#box) && (q.picture || !numbered(before) || numbered(q))
                })
            {
                said.insert(q.r#box);
                grew = true;
            }
        }
    }
    on_screen
        .iter()
        .filter(|p| said.contains(&p.r#box))
        .cloned()
        .collect()
}

/// The row that says `name`, the highest where two do, and only the name's own group: Sun's
/// summary draws a move level with it, "Grim Dark PP 15/15" (us_pc).
fn naming(rows: &[Vec<ScreenText>], name: Option<&str>) -> Option<Vec<ScreenText>> {
    let name = name.filter(|name| !name.is_empty())?;
    // `max(named, key=row)`: the first of equals, and a NaN never larger.
    let mut highest: Option<(f64, Vec<ScreenText>)> = None;
    for row in rows {
        for p in row {
            if py::strip(&p.text) == name && highest.as_ref().is_none_or(|(at, _)| p.row > *at) {
                let own = row.iter().filter(|q| q.group() == p.group());
                highest = Some((p.row, own.cloned().collect()));
            }
        }
    }
    highest.map(|(_at, row)| row)
}

fn numbered(piece: &ScreenText) -> bool {
    piece.text.chars().any(py::is_digit)
}

/// The poll's words with the layouts `reread` heard as a screen coming back, every word on
/// screen in them whether written again or not, and those `rewritten` as changed (`say`).
fn hinted(
    texts: &[ScreenText],
    on_screen: &[ScreenText],
    reread: &HashSet<i64>,
    rewritten: &HashSet<i64>,
) -> Vec<ScreenText> {
    let mut out = texts.to_vec();
    if !reread.is_empty() {
        let written: HashSet<i64> = out.iter().map(|text| text.r#box).collect();
        out = out
            .into_iter()
            .map(|text| {
                if reread.contains(&text.root) {
                    ScreenText {
                        changed: false,
                        returned: true,
                        ..text
                    }
                } else {
                    text
                }
            })
            .collect();
        out.extend(
            on_screen
                .iter()
                .filter(|piece| reread.contains(&piece.root) && !written.contains(&piece.r#box))
                .map(|piece| ScreenText {
                    changed: false,
                    returned: true,
                    ..piece.clone()
                }),
        );
    }
    if !rewritten.is_empty() {
        out = out
            .into_iter()
            .map(|text| {
                if rewritten.contains(&text.root) {
                    ScreenText {
                        changed: true,
                        ..text
                    }
                } else {
                    text
                }
            })
            .collect();
    }
    out
}

/// Panels said as one line, a comma between two where the first ends no sentence, for the pause
/// a line of its own had: "In Bag: 9, A spray-type medicine for treating wounds.".
pub fn one_line(parts: &[String]) -> String {
    let mut out = String::new();
    for part in parts {
        if let Some(last) = out.chars().last() {
            out += if ".!?…".contains(last) { " " } else { ", " };
        }
        out += part;
    }
    out
}

/// Do the words name the item, starting with its name as whole words? The TM pocket's top
/// screen writes its number with its move, "TM39 Rock Tomb", where the item is "TM39". Its
/// name anywhere in them was not enough: "Max Revive" ends with "Revive", and moving up onto
/// Revive said Max Revive's details as its.
fn names(text: &str, name: &str) -> bool {
    let (words, named) = (py::split(text).join(" "), py::split(name).join(" "));
    words == named || words.starts_with(&format!("{named} "))
}

/// The piece less the item its cursor has just said, where its words end with it: the TM
/// pocket names "TM04 Calm Mind" under the cursor's "Calm Mind".
fn without(piece: &ScreenText, item: &str) -> ScreenText {
    let suffix = format!(" {item}");
    match piece.text.strip_suffix(&suffix) {
        Some(text) if !item.is_empty() => ScreenText {
            text: text.to_string(),
            ..piece.clone()
        },
        _ => piece.clone(),
    }
}

/// Is this a label's value, written after the label on its row? Never the cursor's item,
/// whatever its words: TM29 Psychic's type is "Psychic", and its details said "TYPE POWER 90"
/// (or_movie54, #13).
fn valued(piece: &ScreenText, on_screen: &[ScreenText]) -> bool {
    on_screen.iter().any(|other| {
        other.root == piece.root
            && other.r#box != piece.r#box
            && other.left < piece.left
            && side_by_side(other, piece)
            && (other.label || labels_value(other, piece))
    })
}

/// Is this one letter of words being spelled, as a name is typed a letter a TextBox
/// (`say_what_is_left`)? Never words a cursor said again: the keyboard's cursor says the key a
/// letter is typed with, and the letter went unsaid, alone and in the name (#12).
fn letter(piece: &ScreenText) -> bool {
    piece.text.chars().count() == 1
}

/// Is this a count, a number alone? Not one with a leading zero: X's Pokédex list numbers its
/// rows "002", and taken for a count it was said after the entry's first row, "SEEN 2 OBTAINED 1
/// 002" (x/movie2, the audit, 2026-10-10).
fn count(text: &str) -> bool {
    py::isdigit(text) && (text.chars().count() == 1 || !text.starts_with('0'))
}
