//! Poké Pelago's numbers, each said with what the picture beside it counts, and its screens that
//! change under a tap said as one thing.
//!
//! The Pelago draws a bean of each kind, or a Poké Ball, beside a number and names neither: "133,
//! 0, 0" was all that was said over an isle, and again at every bean picked up, "Raft Hut, 40, 149,
//! 2, 0" in the raft hut, and "You need, 15, 30" of an isle (sun_poke_pilago_tutorial). What each
//! counts is Sun's own code's: the raft hut's 40 is the Pokémon in the Boxes and at the Pelago
//! (`Resort` +0x1db74), and an isle's two are the Pokémon and the Plain Beans it takes
//! (`Resort` +0xf4dc).
//!
//! ```text
//! MameNumb_00 to _02  the beans the player has, over the isles and where beans are chosen
//! ItemNumb_00 to _02  the same in the raft hut, and `ItemNumb_03` the Pokémon
//! Ikada_00            an isle's needs: `TextNum_01` the Pokémon, `TextNum_00` the Plain Beans
//! Dial_01 to _03      where beans are chosen, how many of each: a `TextCounter_` a digit.
//!                     `TextBox_01` is how many in all, after `TextBox_12`, and `TextBox_15` how
//!                     long they last
//! TextBoxL3           a page of isles to develop, paths to explore or drinks to choose, under
//!                     its title `Headder_L3`
//! Fureai, Kinomi,     an isle's own panel on the top screen, the same in Sun and Ultra Sun:
//! Tanken, Undou,      Abeens, Aplenny, Aphun, Evelup and Avue. Aphun's path is `Text_F0` under
//! Onsen               `Text_H2_T`, and a wild Pokémon on Abeens has its name and its nature in
//!                     a `FureaiTeam_` of its own, and its gender, a picture `Icon_Gender` that
//!                     draws one image or the other, hidden for one with none. Two times stand
//!                     side by side, each under what it is of: `_L_` and `TextArart_..._00`
//!                     left, `_R_` and `_01` right
//! Text_H2_K_00 to _02 Aplenny's fields, _U_ Evelup's groups and _O_ Avue's, each over six
//!                     pictures nothing names
//! Text999_00 to _35   the level of each Pokémon in a group, right of its `TextLv_`: Avue's 18,
//!                     then Evelup's
//! ```
//!
//! Bound by:
//! - ADR-0036: what the game draws and never names is said in pa3ds's own words, out of a data
//!   file.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::LazyLock;

use indexmap::{IndexMap, IndexSet};
use regex::Regex;

use crate::core::words::own;
use crate::games::common::battle::{FEMALE, MALE};
use crate::games::common::clocks::SETTLE_POLLS;
use crate::games::common::layout::Layouts;
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_announce::one_line;
use crate::games::common::screen_order::{join, panels_of};
use crate::games::sm::pelago::KINDS_OF;
use crate::py::{self, Result};

/// A pattern as `fullmatch` matches it, the whole name.
fn whole(pattern: &str) -> Regex {
    Regex::new(&format!("^(?:{pattern})$")).expect("a fixed pattern")
}

static COUNT: LazyLock<Regex> = LazyLock::new(|| whole(r"(?:Mame|Item)Numb_0([0-2])"));
pub const POKEMON: [&str; 2] = ["ItemNumb_03", "TextNum_01"];
pub const NEEDED: &str = "TextNum_00";
/// The counts of what the player has, the last digit each one's kind.
static HELD: LazyLock<Regex> = LazyLock::new(|| whole(r"MameNumb_0[0-2]|ItemNumb_0[0-3]"));
/// What such a count hangs from where beans are chosen.
pub const CHOSEN: [&str; 2] = ["Null_NormalBeans", "Null_SPBeans"];
static DIAL: LazyLock<Regex> = LazyLock::new(|| whole(r"Dial_0([1-3])"));
pub const TOTAL_LABEL: &str = "TextBox_12";
pub const TOTAL: &str = "TextBox_01";
pub const LASTING: &str = "TextBox_15";
/// A page's panes, in the order they are said.
pub const PAGE: [&str; 5] = [
    "Headder_L3",
    "TextBoxL3",
    "TextBox_04",
    "TextNum_01",
    NEEDED,
];
pub const PAGE_WORDS: &str = "TextBoxL3";
/// The plate over what Mohn says, on the top screen as the isle is.
pub const SPEAKER: &str = "Text_Name";
static CLOCK: LazyLock<Regex> = LazyLock::new(|| whole(r"\d+:\d\d"));
/// The top screen's "None", where the time a crate's beans last is while there are some.
pub const NONE: &str = "TextArart_F";
pub const PATH_LABEL: &str = "Text_H2_T";
pub const PATH: &str = "Text_F0";
static VISITOR: LazyLock<Regex> = LazyLock::new(|| whole(r"TextPokeName_0[0-2]"));
static NATURE: LazyLock<Regex> = LazyLock::new(|| whole(r"TextPokeType_0[0-2]"));
pub const GENDER: &str = "Icon_Gender";
pub const GENDERS: [(&str, &str); 2] = [
    ("Icon_Gender_M.bflim", MALE),
    ("Icon_Gender_F.bflim", FEMALE),
];
static RIGHT: LazyLock<Regex> = LazyLock::new(|| whole(r"Text_F\d_R_[KTU]|TextArart_[KTU]_01"));
static GROUP: LazyLock<Regex> = LazyLock::new(|| whole(r"Text_H2_[KOU]_0([0-2])"));
static STAYING: LazyLock<Regex> = LazyLock::new(|| whole(r"Text(?:Lv|999)_(\d\d)"));
/// How many Pokémon an isle's groups hold in all.
pub const STAY: i64 = 18;
/// How far down an isle's right-hand time is put, past all of the left: the two rows read across
/// were "Explorers Return In: Poké Bean Effects Last For: 17:51, 00:16".
pub const BELOW: f64 = 100.0;
/// How far down each count is put under the one before, so that each is a row of its own and one
/// that changes is said alone.
pub const APART: f64 = 10.0;

/// What `Beans.reworded` asks of `sm.images.Images`, which Python's tests stand in for.
pub trait ImageNames {
    /// Forget the archives of every layout but these: another may be loaded where one was.
    fn keep(&self, roots: &IndexSet<i64>);
    /// The file name of the image a picture draws now, `Battle_Kouka_03.bflim`, or None where its
    /// layout's archives have none there.
    fn name(&self, picture: i64) -> Result<Option<String>>;
}

/// What the Pelago's screens say at one poll.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// The counts that have changed: the beans the player has, or those chosen, with how many in
    /// all and how long they last.
    pub changed: Option<String>,
    /// The TextBoxes said so, or not at all, left out of the screen's own words.
    pub unsaid: HashSet<i64>,
    /// The isle, path or drink turned to, said after the screen's words.
    pub page: Vec<ScreenText>,
}

/// What R says: the Pokémon the raft hut counts, while it does, and the player's `beans`.
pub fn yours(
    layouts: &Layouts,
    on_screen: &[ScreenText],
    beans: &[String],
    pauses: bool,
) -> Result<String> {
    let mut pokemon = Vec::new();
    for piece in on_screen {
        if layouts.pane_name(piece.r#box)? == "ItemNumb_03" {
            pokemon.push(piece.text.clone());
        }
    }
    pokemon.truncate(1);
    pokemon.extend(beans.iter().cloned());
    Ok(pokemon.join(if pauses { ", " } else { " " }))
}

/// What C says: the top screen's words as it was said opening, its clock where it stands now, and
/// the beans in the isle's `crate`. The raft hut's is of no isle, and its counts are R's. Each
/// field or group is said with what `groups` says of it, given the levels on the screen by their
/// places: "Group 1: Diglett Lv.21, Pikachu Lv.15", where the words alone were "Group 1, Lv.21,
/// Lv.15".
pub fn isle(
    layouts: &Layouts,
    on_screen: &[ScreenText],
    crate_: Option<String>,
    groups: &dyn Fn(&IndexMap<i64, String>) -> Result<Vec<String>>,
    pauses: bool,
) -> Result<String> {
    let mut top = Vec::new();
    for piece in on_screen {
        if piece.top && layouts.pane_name(piece.r#box)? != SPEAKER {
            top.push(piece);
        }
    }
    let mut words = Vec::new();
    for &piece in &top {
        if !HELD.is_match(&layouts.pane_name(piece.r#box)?) {
            words.push(piece.clone());
        }
    }
    let hut = words.len() != top.len();
    // The number a pattern's one group holds in a piece's pane's name, or None for another pane.
    let numbered = |pattern: &Regex, piece: &ScreenText| -> Result<Option<i64>> {
        let pane = layouts.pane_name(piece.r#box)?;
        pattern
            .captures(&pane)
            .map(|found| py::int_base10(&found[1]))
            .transpose()
    };
    let mut grouped = false;
    for piece in &words {
        if numbered(&GROUP, piece)?.is_some() {
            grouped = true;
            break;
        }
    }
    if grouped {
        let mut levels: IndexMap<i64, String> = IndexMap::new();
        let mut rest: Vec<ScreenText> = Vec::new();
        for piece in words {
            match numbered(&STAYING, &piece)? {
                None => rest.push(piece),
                Some(at) => levels.entry(at % STAY).or_default().push_str(&piece.text),
            }
        }
        let held = groups(&levels)?;
        for piece in &mut rest {
            if let Some(of) = numbered(&GROUP, piece)?
                && let Some(of) = held.get(of as usize).filter(|of| !of.is_empty())
            {
                piece.text = format!("{}: {of}", piece.text);
            }
        }
        words = rest;
    }
    let mut said: Vec<String> = panels_of(&words, &[], true)
        .iter()
        .map(|pieces| join(pieces, pauses))
        .collect();
    if let Some(crate_) = crate_
        && !hut
    {
        said.push(crate_);
    }
    Ok(one_line(&said))
}

fn beans(kind: usize) -> String {
    own(&format!("pelago-beans-{}", KINDS_OF[kind]), &[])
}

/// Each TextBox's pane's name, as one poll reads them.
type Panes = IndexMap<i64, String>;

/// The Pelago's numbers, named, and its choices.
pub struct Beans {
    layouts: Rc<Layouts>,
    /// Where beans are chosen, the TextBoxes a tap has changed since it opened.
    written: HashSet<i64>,
    /// The same screen's at the last poll, and as last said.
    seen: IndexMap<i64, String>,
    said: IndexMap<i64, String>,
    /// The page's words at the last poll, and as last said.
    page: Vec<String>,
    page_said: Vec<String>,
    /// The player's counts at the last poll, and each kind's as last said.
    counted: IndexMap<i64, String>,
    have: HashMap<char, String>,
    /// The counts that changed at the last poll, and that have since they came on screen.
    just: HashSet<i64>,
    moved: HashSet<i64>,
    /// The top screen's words at the last poll, and the polls each layout has said `NONE`.
    top: IndexMap<i64, String>,
    none: HashMap<i64, i64>,
    /// Its clocks that have counted down since their layout was last written.
    ticked: HashSet<i64>,
}

impl Beans {
    pub fn new(layouts: Rc<Layouts>) -> Self {
        Beans {
            layouts,
            written: HashSet::new(),
            seen: IndexMap::new(),
            said: IndexMap::new(),
            page: Vec::new(),
            page_said: Vec::new(),
            counted: IndexMap::new(),
            have: HashMap::new(),
            just: HashSet::new(),
            moved: HashSet::new(),
            top: IndexMap::new(),
            none: HashMap::new(),
            ticked: HashSet::new(),
        }
    }

    /// The words on screen, each number with what it counts, and each wild Pokémon with the gender
    /// its picture draws, by `images`.
    pub fn reworded(
        &self,
        found: IndexMap<i64, ScreenText>,
        images: Option<&dyn ImageNames>,
    ) -> Result<IndexMap<i64, ScreenText>> {
        let mut named: IndexMap<i64, ScreenText> = IndexMap::new();
        for (&r#box, piece) in &found {
            let pane = self.layouts.pane_name(r#box)?;
            if POKEMON.contains(&&*pane) {
                let text = own("pelago-pokemon", &[("count", &piece.text)]);
                named.insert(
                    r#box,
                    ScreenText {
                        text,
                        ..piece.clone()
                    },
                );
                continue;
            }
            let kind = if pane == NEEDED {
                Some(0)
            } else {
                // One digit of 0 to 2, as the pattern has it.
                COUNT
                    .captures(&pane)
                    .map(|m| usize::from(m[1].as_bytes()[0] - b'0'))
            };
            if let Some(kind) = kind {
                let down = if pane.starts_with("Mame") {
                    APART * kind as f64
                } else {
                    0.0
                };
                let text = own(
                    "pelago-beans",
                    &[("beans", &beans(kind)), ("count", &piece.text)],
                );
                named.insert(
                    r#box,
                    ScreenText {
                        row: piece.row - down,
                        text,
                        ..piece.clone()
                    },
                );
            } else if pane == PATH_LABEL {
                let mut label = false;
                for &other in found.keys() {
                    if self.layouts.pane_name(other)? == PATH {
                        label = true;
                        break;
                    }
                }
                named.insert(
                    r#box,
                    ScreenText {
                        label,
                        ..piece.clone()
                    },
                );
            } else if RIGHT.is_match(&pane) {
                named.insert(
                    r#box,
                    ScreenText {
                        row: piece.row - BELOW,
                        ..piece.clone()
                    },
                );
            }
        }
        let mut found = found;
        found.extend(named);
        self.visitors(found, images)
    }

    /// Each wild Pokémon with its nature, "Spearow ♀: Modest. Scyther ♀: Hardy", where the names
    /// were all read and then the natures: "Spearow, Scyther, Modest: Hardy".
    fn visitors(
        &self,
        found: IndexMap<i64, ScreenText>,
        images: Option<&dyn ImageNames>,
    ) -> Result<IndexMap<i64, ScreenText>> {
        let mut natures: HashMap<i64, i64> = HashMap::new();
        for (&r#box, piece) in &found {
            if NATURE.is_match(&self.layouts.pane_name(r#box)?) {
                natures.insert(piece.parent, r#box);
            }
        }
        let mut here: Vec<&ScreenText> = Vec::new();
        for piece in found.values() {
            if natures.contains_key(&piece.parent)
                && VISITOR.is_match(&self.layouts.pane_name(piece.r#box)?)
            {
                here.push(piece);
            }
        }
        let here = py::sorted_by_lt(here, |a, b| a.left < b.left);
        if here.is_empty() {
            return Ok(found);
        }
        // One line of them, as "Modest." alone ends no sentence a comma would not follow (`join`).
        let mut each = Vec::new();
        for piece in &here {
            each.push(format!(
                "{}{}: {}",
                piece.text,
                self.sign(piece, images)?,
                found[&natures[&piece.parent]].text
            ));
        }
        let first = ScreenText {
            plain: true,
            text: each.join(". "),
            ..here[0].clone()
        };
        let paired: HashSet<i64> = here
            .iter()
            .flat_map(|piece| [piece.r#box, natures[&piece.parent]])
            .collect();
        let mut out: IndexMap<i64, ScreenText> = found
            .into_iter()
            .filter(|(r#box, _)| !paired.contains(r#box))
            .collect();
        out.insert(first.r#box, first);
        Ok(out)
    }

    /// The gender sign drawn beside a wild Pokémon's name, after a space, or nothing.
    fn sign(&self, visitor: &ScreenText, images: Option<&dyn ImageNames>) -> Result<String> {
        let Some(images) = images else {
            return Ok(String::new());
        };
        images.keep(&self.layouts.roots());
        for (pane, name) in self.layouts.named(visitor.root) {
            if name == GENDER
                && self.layouts.hangs_from(pane, visitor.parent)?
                && self
                    .layouts
                    .placement(pane)?
                    .is_some_and(|place| place.shown)
            {
                let image = images.name(pane)?.unwrap_or_default();
                let sign = GENDERS.iter().find(|(drawn, _)| *drawn == image);
                return Ok(sign.map_or(String::new(), |(_, sign)| format!(" {sign}")));
            }
        }
        Ok(String::new())
    }

    /// What is chosen and what is turned to, each once its words read the same two polls running:
    /// the game writes an isle's title a poll before what it takes.
    pub fn poll(&mut self, on_screen: &[ScreenText]) -> Result<Read> {
        let mut panes = Panes::new();
        for piece in on_screen {
            panes.insert(piece.r#box, self.layouts.pane_name(piece.r#box)?);
        }
        let (chosen, mut unsaid) = self.choosing(on_screen, &panes)?;
        let pages: HashSet<i64> = on_screen
            .iter()
            .filter(|piece| panes[&piece.r#box] == PAGE_WORDS)
            .map(|piece| piece.root)
            .collect();
        let place = |piece: &ScreenText| PAGE.iter().position(|pane| *pane == panes[&piece.r#box]);
        let mut page: Vec<ScreenText> = on_screen
            .iter()
            .filter(|piece| pages.contains(&piece.root) && place(piece).is_some())
            .cloned()
            .collect();
        page.sort_by_key(place);
        let words: Vec<String> = page.iter().map(|piece| piece.text.clone()).collect();
        let settled = words == self.page;
        self.page = words.clone();
        let turned = settled && words != self.page_said;
        if turned || words.is_empty() {
            self.page_said = words;
        }
        let (changed, counted) = self.counts(on_screen, &panes)?;
        unsaid.extend(counted);
        unsaid.extend(self.ticking(on_screen, &panes));
        unsaid.extend(page.iter().map(|piece| piece.r#box));
        Ok(Read {
            changed: chosen.or(changed),
            unsaid,
            page: if turned { page } else { Vec::new() },
        })
    }

    /// The player's beans and Pokémon that have changed, each said once though the raft hut shows
    /// them over the isle's own, and the TextBoxes of those that have since they came up: three
    /// traded for another read all the raft hut again, "Raft Hut Pokémon 40 Patterned Beans 6
    /// Rainbow Beans 0".
    fn counts(
        &mut self,
        on_screen: &[ScreenText],
        panes: &Panes,
    ) -> Result<(Option<String>, HashSet<i64>)> {
        let mut kinds: HashMap<i64, char> = HashMap::new();
        for piece in on_screen {
            let pane = &panes[&piece.r#box];
            if HELD.is_match(pane)
                && !CHOSEN.contains(&&*self.layouts.pane_name(piece.parent)?)
                && let Some(kind) = pane.chars().last()
            {
                kinds.insert(piece.r#box, kind);
            }
        }
        let shown: IndexMap<i64, String> = on_screen
            .iter()
            .filter(|piece| kinds.contains_key(&piece.r#box))
            .map(|piece| (piece.r#box, piece.text.clone()))
            .collect();
        let before = std::mem::replace(&mut self.counted, shown.clone());
        let now: HashSet<i64> = shown
            .iter()
            .filter(|(r#box, text)| before.get(*r#box).is_some_and(|was| was != *text))
            .map(|(&r#box, _)| r#box)
            .collect();
        let just = std::mem::replace(&mut self.just, now);
        self.moved
            .retain(|r#box| before.contains_key(r#box) && shown.contains_key(r#box));
        self.moved.extend(&self.just);
        let mut said: Vec<String> = Vec::new();
        for (r#box, text) in &shown {
            let kind = kinds[r#box];
            match before.get(r#box) {
                None => {
                    self.have.insert(kind, text.clone());
                }
                Some(was) => {
                    if just.contains(r#box) && was == text && Some(text) != self.have.get(&kind) {
                        self.have.insert(kind, text.clone());
                        said.push(text.clone());
                    }
                }
            }
        }
        let said = said.join(" ");
        Ok(((!said.is_empty()).then_some(said), self.moved.clone()))
    }

    /// The beans chosen where a tap has changed them, and the TextBoxes of that screen that are no
    /// longer, or never, the screen's own to say.
    fn choosing(
        &mut self,
        on_screen: &[ScreenText],
        panes: &Panes,
    ) -> Result<(Option<String>, HashSet<i64>)> {
        let mut digits: IndexMap<usize, Vec<&ScreenText>> = IndexMap::new();
        for piece in on_screen {
            if let Some(dial) = DIAL.captures(&self.layouts.pane_name(piece.parent)?) {
                // One digit of 1 to 3, as the pattern has it.
                let kind = usize::from(dial[1].as_bytes()[0] - b'1');
                digits.entry(kind).or_default().push(piece);
            }
        }
        let roots: HashSet<i64> = digits.values().flatten().map(|piece| piece.root).collect();
        let shown: IndexMap<i64, String> = on_screen
            .iter()
            .filter(|piece| roots.contains(&piece.root))
            .map(|piece| (piece.r#box, piece.text.clone()))
            .collect();
        let settled = shown == self.seen;
        self.seen = shown.clone();
        if shown.is_empty() || self.said.is_empty() {
            self.said = shown.clone();
            self.written = HashSet::new();
        }
        let changed: HashSet<i64> = shown
            .iter()
            .filter(|(r#box, text)| self.said.get(*r#box) != Some(*text))
            .map(|(&r#box, _)| r#box)
            .collect();
        self.written.extend(&changed);
        let mut unsaid = self.written.clone();
        unsaid.extend(digits.values().flatten().map(|piece| piece.r#box));
        if !settled || shown == self.said {
            return Ok((None, unsaid));
        }
        self.said = shown.clone();
        digits.sort_keys();
        let mut parts: Vec<String> = Vec::new();
        for (&kind, dial) in &digits {
            if !dial.iter().any(|piece| changed.contains(&piece.r#box)) {
                continue;
            }
            let count: String = py::sorted_by_lt(dial.clone(), |a, b| a.left < b.left)
                .into_iter()
                .map(|piece| piece.text.as_str())
                .collect();
            let count = py::int_base10(&count)?;
            parts.push(own(
                "pelago-beans",
                &[("beans", &beans(kind)), ("count", &count)],
            ));
        }
        let texts: HashMap<&str, &str> = shown
            .iter()
            .map(|(r#box, text)| (panes[r#box].as_str(), text.as_str()))
            .collect();
        for pane in [TOTAL, LASTING] {
            if changed.iter().any(|r#box| panes[r#box] == pane) {
                let text = texts[pane];
                // How many of how many says what it is; how many are received does not.
                let label = if pane == TOTAL && !text.contains('/') {
                    texts.get(TOTAL_LABEL).copied().unwrap_or_default()
                } else {
                    ""
                };
                parts.push(py::strip(&format!("{label} {text}")).to_string());
            }
        }
        let parts = parts.join(" ");
        Ok(((!parts.is_empty()).then_some(parts), unsaid))
    }

    /// The top screen's clocks that count down, or come where "None" stood as the crate is filled,
    /// where nothing else of their layout has changed: "06:39" was said as each minute went, and
    /// "06:40" again after the beans chosen had said it. A "None" up for less than a second is the
    /// screen still being written, as it is on coming to the Pelago.
    fn ticking(&mut self, on_screen: &[ScreenText], panes: &Panes) -> HashSet<i64> {
        let top: IndexMap<i64, String> = on_screen
            .iter()
            .filter(|piece| piece.top)
            .map(|piece| (piece.r#box, piece.text.clone()))
            .collect();
        let before = std::mem::replace(&mut self.top, top);
        let now: HashSet<i64> = on_screen
            .iter()
            .filter(|piece| panes[&piece.r#box] == NONE)
            .map(|piece| piece.root)
            .collect();
        let now = now
            .into_iter()
            .map(|root| (root, self.none.get(&root).copied().unwrap_or(0) + 1))
            .collect();
        let none = std::mem::replace(&mut self.none, now);
        let clocks: HashSet<i64> = on_screen
            .iter()
            .filter(|piece| piece.top && CLOCK.is_match(&piece.text))
            .map(|piece| piece.r#box)
            .collect();
        let turned: HashSet<i64> = on_screen
            .iter()
            .filter(|piece| {
                piece.top
                    && !clocks.contains(&piece.r#box)
                    && before.get(&piece.r#box) != Some(&piece.text)
            })
            .map(|piece| piece.root)
            .collect();
        let ticked: HashSet<i64> = on_screen
            .iter()
            .filter(|piece| clocks.contains(&piece.r#box))
            .filter(|piece| match before.get(&piece.r#box) {
                Some(was) => *was != piece.text,
                None => none.get(&piece.root).copied().unwrap_or(0) >= SETTLE_POLLS.end,
            })
            .map(|piece| piece.r#box)
            .collect();
        self.ticked = on_screen
            .iter()
            .filter(|piece| {
                (self.ticked.contains(&piece.r#box) || ticked.contains(&piece.r#box))
                    && clocks.contains(&piece.r#box)
                    && !turned.contains(&piece.root)
            })
            .map(|piece| piece.r#box)
            .collect();
        self.ticked.clone()
    }
}
