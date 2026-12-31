//! A Pokémon petted on the bottom screen, as Pokémon-Amie and Pokémon Refresh both show one: the
//! stylus over it with its keys, its parts' names, and what it is seen doing.
//!
//! Both games keep a picture of the Pokémon a number a kind of part, the same numbers in both
//! (`stylus`), play the same animations of its model under the same names, and keep the same three
//! numbers of it, Affection, Fullness and Enjoyment, 0 to 255 each. So what is said of it is one set
//! of words, `amie-spot-*` and `amie-motion-*` by its national number, and `Petted` is all that a
//! game's own page must tell: gen 6's `amie.AmiePage`, and Sun's `refresh.Refresh`.
//!
//! What the Pokémon is doing is said by the number of Amie's **love command** (`MOODS`), which
//! Refresh's own states are turned into (`refresh.LOVES`).
//!
//! Bound by:
//! - ADR-0009: the stylus the arrows move, tapped, rubbed or dragged only by touch mode's keys (as
//!   amended 2026-11-05); a jump goes to a hand raised (2026-11-06), a touch to the part named
//!   wherever it has moved, and the Pokémon is brought between the screens by a target of its own
//!   (2026-11-06).
//! - ADR-0038: the moods are descriptions of the petting's own, in sentences, with no narrator (as
//!   amended 2026-11-06).

use std::cell::{Cell, RefCell};
use std::fmt::Display;
use std::ops::DerefMut;
use std::rc::{Rc, Weak};

use crate::core::speech::Category;
use crate::core::words::{Values, current, own};
use crate::games::common::field::keys::{STYLUS, STYLUS_JUMPS, STYLUS_MOVES, STYLUS_NUMBERS};
use crate::games::common::stylus::{HAND, HAND_RAISED, LOOK, OFF_PICTURE, Picture, SETTLE, Stylus};
use crate::games::common::touch::{self, After, Target, Touching};
use crate::py::{self, Error, Result};

/// Where a drag carries a Poké Puff to on the Pokémon, its mouth: held there, Pikachu leaned in,
/// ate it in about 2.5 s and showed a heart; held at the screen's middle, over its eyes, it frowned
/// and turned away, and 17 above its mouth it ate nothing in 3.5 s (or_amie_dragging_puffs, spike
/// 257). Blaziken and Metagross ate there too, a little slower.
pub const MOUTH: (i64, i64) = (160, 157);
/// The pane the Pokémon stands in for in touch mode, which no pane is at.
pub const BECKON_TARGET: i64 = 1;
/// The Pokémon as touch mode offers it, "beckon Sceptile".
pub const BECKON_WORD: &str = "amie-beckon";
pub const BECKON: (i64, i64) = (160, 130);
/// Where a beckon presses, and for how long: Ralts, its back turned, turned round in 3.5 s to
/// presses of 0.4 s 0.4 s apart there, where taps of 0.1 s a second apart never turned it, nor one
/// press held (spike 276).
pub const BECKON_SECONDS: f64 = 0.4;
/// The pane the stylus stands in for in touch mode, which no pane is at either.
pub const STYLUS_TARGET: i64 = 2;
pub const STYLUS_WORD: &str = "amie-stylus";
/// The stylus as touch mode offers it, by the part it is on, "stylus, head", or alone where the
/// picture cannot be read.
pub const STYLUS_ON: &str = "amie-stylus-on";
/// A female, in what each game keeps of the Pokémon's sex.
pub const FEMALE: i64 = 1;
/// A female moving unlike her male in a message's key, `amie-motion-592-f-happyB`.
pub const FEMALE_FORM: &str = "f";
/// How long the picture is taken as read while a touch goes on, and as the arrows move the stylus,
/// which held repeat some thirty times a second; a whole picture is 20 ms to read (spike 287).
pub const FRESH: f64 = 0.1;
/// The pane the Pokémon brought between the screens stands in for in touch mode.
pub const VIEW_TARGET: i64 = 3;
pub const VIEW_TOP: (i64, i64) = (160, 2);
pub const VIEW_BOTTOM: (i64, i64) = (160, 237);
/// Where a press brings a Pokémon too big for the bottom screen down onto it, where it sends it
/// back to the top screen, and how long: Wailord, Snorlax and Lugia showed their eyes about 2 s into
/// a press held at the top edge, stayed there, and went back to one at the bottom edge (spike 287's
/// `watch`).
pub const VIEW_SECONDS: f64 = 3.0;
pub const VIEW_DOWN: &str = "amie-view-down";
pub const VIEW_UP: &str = "amie-view-up";
pub const VIEW_CAME_DOWN: &str = "amie-view-came-down";
/// The two as touch mode offers them, and what is said once each is done.
pub const VIEW_WENT_UP: &str = "amie-view-went-up";
/// What the log calls the line said as a Pokémon has moved between the screens.
pub const VIEW_LOG: &str = "amie view";
/// Said as the stylus leaves the Pokémon, or comes onto grey 0, which the script takes for off
/// it.
pub const OFF: &str = "amie-part-off";
/// Each grey by the kind of part it is, a message each (spike 287), where the Pokémon has no name of
/// pa3ds's own for it in `amie.ftl` ("our own name a Pokémon", then "cheeks for
/// Pikachu, tail for the Charmander line"). 2 and 3 are the ears, the Pokémon's own right and left,
/// as 4 and 6 are its eyes; 10, where it high-fives, a hand or paw on most, a mouth on a few
/// (spike 287's census). 25 to 28, the danger zone and the sweet spot, are said as the head and the
/// body, the side of the pair each is: the game's own sound tells them apart, its pitch down on a
/// danger zone and up on a sweet spot (`SEQ_SE_KW_STROKE` at 108 and 148 against 128). Any other
/// grey is said as a part, `amie-part`: 1 among them, seen only as specks at Victini's ears and
/// under Manaphy's head.
pub const PARTS: [(i64, &str); 26] = [
    (2, "amie-part-right-ear"),
    (3, "amie-part-left-ear"),
    (4, "amie-part-right-eye"),
    (5, "amie-part-eye"),
    (6, "amie-part-left-eye"),
    (8, "amie-part-head"),
    (9, "amie-part-body"),
    (10, "amie-part-hand"),
    (11, "amie-part-spikes"),
    (12, "amie-part-spikes"),
    (13, "amie-part-ghostly"),
    (14, "amie-part-ghostly"),
    (15, "amie-part-flame"),
    (16, "amie-part-flame"),
    (17, "amie-part-sparks"),
    (18, "amie-part-sparks"),
    (19, "amie-part-slime"),
    (20, "amie-part-slime"),
    (21, "amie-part-sludge"),
    (22, "amie-part-sludge"),
    (23, "amie-part-ice"),
    (24, "amie-part-ice"),
    (25, "amie-part-head"),
    (26, "amie-part-body"),
    (27, "amie-part-head"),
    (28, "amie-part-body"),
];
pub const PART: &str = "amie-part";
pub const DOZING: i64 = 8;
pub const ASLEEP: i64 = 9;
pub const NEXT_BITE: i64 = 15;
/// `LoveFoodIdle`: a puff held out, and where eating goes to when more of it is left; and the last
/// of `LoveFoodEat`'s.
pub const LAST_BITE: i64 = 19;
/// What the Pokémon is seen doing as a love command starts, a message each ("describe the other
/// moods too, even if nothing reaches them yet"). Which class each number builds
/// is the module's own table, read from the module loaded (spike 287), each started at will on the
/// research rig and pictured (`look --loves`): 1 to 7 `LoveAppear`; 8 and 9 `LoveMotionRepeat`, a
/// sleepy nod and lying asleep; 14 `LoveHate`, which the script sets only for a puff held out to a
/// Pokémon whose fullness, cell 64, is 255; 15 and 16 `LoveFoodIdle`, 16 after waiting, its head
/// tilted and a paw coming up, read as reaching for the puff; 17 to 19 `LoveFoodEat`; 20
/// `LoveFoodFall`, set as a puff is let go or swiped away, which draws nothing without one; 21
/// `LovePicky`, frowning with its head turned; 22 `LoveLook`, 23 `LoveLookAround`, 24
/// `LoveLookTouch`; 27 `LoveCamera`, leaning in with its eyes shut, set as the camera sees a face,
/// which Azahar has none of. Left unsaid: 0 `LoveMotion`, idle, 13 `LoveTouch`, a pet, the player's
/// own doing, and 18 and 19, the rest of eating. 10, 11, 12, 25 and 26 build nothing.
pub const MOODS: [(i64, &str); 19] = [
    (1, "amie-mood-coming"),
    (2, "amie-mood-coming"),
    (3, "amie-mood-coming"),
    (4, "amie-mood-coming"),
    (5, "amie-mood-coming"),
    (6, "amie-mood-coming"),
    (7, "amie-mood-back-turned"),
    (8, "amie-mood-dozing"),
    (9, "amie-mood-asleep"),
    (14, "amie-mood-too-full"),
    (NEXT_BITE, "amie-mood-puff-seen"),
    (16, "amie-mood-reaching"),
    (17, "amie-mood-eating"),
    (20, "amie-mood-puff-fell"),
    (21, "amie-mood-picky"),
    (22, "amie-mood-watching"),
    (23, "amie-mood-looking-around"),
    (HAND_RAISED, "amie-mood-hand-raised"),
    (27, "amie-mood-your-face"),
];
/// What is seen as a love command ends: turned round, awake, and at the end of eating a puff,
/// where `NEXT_BITE` does not follow.
pub const MOODS_OVER: [(i64, &str); 4] = [
    (7, "amie-mood-turned-round"),
    (8, "amie-mood-awake"),
    (9, "amie-mood-awake"),
    (LAST_BITE, "amie-mood-eaten"),
];
/// The moods saying the puff by its kind, as the game's text has no one word for a puff in every
/// language: its label is the plural in English and German. Left unsaid where nothing says which puff
/// it is, one not picked up by touch mode (2026-11-06: "use words from the ROM"). A
/// `frozenset` in Python, only ever tested for membership.
pub const OF_THE_PUFF: [&str; 4] = [
    "amie-mood-puff-seen",
    "amie-mood-reaching",
    "amie-mood-eaten",
    "amie-mood-puff-fell",
];
/// What the log calls a line of `Moods`.
pub const MOOD_LOG: &str = "amie mood";
/// The animations a sentence describes, by `amie.PlayerFields.playing`, 2 more than the
/// animation's number in the model's list: the models' `kw10_respond` to
/// `kw60_touch`, the three of eating, the three of nodding off and the two of sleep one action each.
/// A Pokémon's sentence is `amie-motion-<number>-<this>` in `amie-motions-*.ftl`, one a form moving
/// unlike its species adding its form (`Petted.form`), `amie-motion-25-1-happyB`, as `amie.ftl`'s
/// names do.
pub const MOTIONS: [(i64, &str); 25] = [
    (3, "respond"),
    (4, "turnA"),
    (5, "turnB"),
    (6, "drowse"),
    (7, "drowse"),
    (8, "drowse"),
    (9, "sleep"),
    (10, "sleep"),
    (11, "hate"),
    (12, "question"),
    (13, "happyA"),
    (14, "happyB"),
    (15, "happyC"),
    (16, "moveA"),
    (17, "moveB"),
    (18, "moveC"),
    (19, "moveD"),
    (20, "lonely"),
    (21, "playA"),
    (22, "playB"),
    (23, "mad"),
    (24, "eat"),
    (25, "eat"),
    (26, "eat"),
    (27, "touch"),
];
/// The animations a Pokémon plays by itself every few seconds, said only where the player asks
/// (`[pa3ds.amie] fidgets`): all but the reactions run under love command 0 (`moods --words`), so they
/// are told by name. A `frozenset` in Python, only ever tested for membership.
pub const FIDGETS: [&str; 7] = [
    "question", "moveA", "moveB", "moveC", "moveD", "turnA", "turnB",
];
/// The moods left unsaid where the Pokémon has a sentence for the animation under them, which says
/// more (2026-11-07: "just have the animations instead"). A hand held up has a cry of its own
/// as well, and a press held is what brought it.
pub const SHOWN_BY: [(&str, &str); 4] = [
    ("amie-mood-eating", "eat"),
    ("amie-mood-dozing", "drowse"),
    ("amie-mood-asleep", "sleep"),
    ("amie-mood-hand-raised", "touch"),
];
pub const AFFECTION: usize = 0;
pub const FULLNESS: usize = 1;
/// The order of the three numbers, as the games show them.
pub const ENJOYMENT: usize = 2;
/// The one number that fills a row's fifth icon.
pub const METER_FULL: i64 = 255;
/// The least number filling each of a row's five icons (`meter`).
pub const METER_STEPS: [i64; 5] = [1, 50, 100, 150, METER_FULL];
/// One of the numbers said as its row of icons, by the game's word for it: "Affection 2 of 5".
pub const METER: &str = "amie-meter";
pub const HIGH_FIVE: i64 = 10;
/// What a high five adds to Enjoyment, and how long after the hand was up it lands: the script
/// adds the same for other things (spike 287), and on or_amie_interactions 2 s after 24 ended.
pub const HIGH_FIVE_SECONDS: f64 = 4.0;

/// How many of its row's five icons one of Amie's numbers fills: 1 to 49 one, 50 to 99 two,
/// 100 to 149 three, 150 to 254 four, and only 255 five (spike 287's `--meters`, the record
/// rewritten and the Switch screen read, alike for all three).
pub fn meter(number: i64) -> i64 {
    // `bisect.bisect_right`: past every step at most the number.
    METER_STEPS.partition_point(|&step| step <= number) as i64
}

/// The three numbers as R says them, each by the game's word for it and how many of its row's
/// icons are filled.
pub fn meters(labels: &[String], icons: &[i64]) -> Result<String> {
    // Python's `zip(..., strict=True)`.
    if labels.len() != icons.len() {
        return Err(Error::value(format!(
            "zip() argument 2 is {} than argument 1",
            if labels.len() < icons.len() {
                "longer"
            } else {
                "shorter"
            }
        )));
    }
    Ok(labels
        .iter()
        .zip(icons)
        .map(|(label, count)| own(METER, &[("label", label), ("count", count)]))
        .collect::<Vec<_>>()
        .join(", "))
}

/// What `Petted.__init__` gives a page of either game, which the page keeps as a field and lends as
/// its base (`DerefMut`), where Python's page inherits it.
pub struct Pet {
    /// The stylus over the still picture (`StylusKeys`).
    pub stylus: Stylus,
    /// The Pokémon's national number: in a cell, as a page asked through a shared borrow looks up
    /// who it is as well.
    pub(crate) number: Cell<i64>,
    /// When the Pokémon will have moved between the screens, and what is said then
    /// (`view_said`).
    moving: Option<(f64, String)>,
    /// Whether a Pokémon too big for the bottom screen has been brought down (`view`).
    pub(crate) down: bool,
    /// When the picture was last read, and the picture as it was: in a cell, as `picture` is
    /// asked through a shared page as well (`with_stylus`).
    pub(crate) whole: RefCell<(f64, Option<Rc<Picture>>)>,
    /// `motion_line` as a test replaces it, where Python's test sets the method on the page.
    pub(crate) motion_line_of: Option<fn(&str) -> Option<String>>,
    /// The page itself, as it is shared (`shared`), for a target's `after` to reach it, where
    /// Python's closes over `self`; nothing where it is not shared.
    this: Option<Weak<RefCell<dyn Petted>>>,
}

impl Default for Pet {
    fn default() -> Self {
        Pet {
            stylus: Stylus::new(),
            number: Cell::new(0),
            moving: None,
            down: false,
            whole: RefCell::new((f64::NEG_INFINITY, None)),
            motion_line_of: None,
            this: None,
        }
    }
}

/// The Pokémon petted, as its game's page reads it: what it is called, what it does and the
/// picture of its parts are the game's own, and the rest is said of it alike.
pub trait Petted: DerefMut<Target = Pet> {
    /// The app it is petted in.
    fn app(&self) -> &'static str;

    /// The Pokémon by the nickname its player gave it, or else its species.
    fn called(&mut self) -> Result<String>;

    /// How the messages name the form it is drawn in (`form_word`).
    fn form(&self) -> Result<Option<String>>;

    /// What it is doing, by the number of Amie's love command (`MOODS`), or None.
    fn mood(&self) -> Result<Option<i64>>;

    /// The animation its model plays, by `MOTIONS`' word; None while it stands.
    fn motion(&self) -> Result<Option<&'static str>>;

    /// Its affection, fullness and enjoyment as they stand, or None.
    fn numbers(&self) -> Result<Option<(i64, i64, i64)>>;

    /// Them as the screen before the app had them, for R as the app opens, or None.
    fn numbers_before(&self) -> Result<Option<(i64, i64, i64)>> {
        Ok(None)
    }

    /// The picture of its parts read now, or None where it cannot be.
    fn draw(&self) -> Result<Option<Rc<Picture>>>;

    /// The page shared, as what reads it keeps it, its targets' `after` able to reach it.
    fn shared(self) -> Rc<RefCell<Self>>
    where
        Self: Sized + 'static,
    {
        let page = Rc::new(RefCell::new(self));
        let shared: Rc<RefCell<dyn Petted>> = page.clone();
        page.borrow_mut().this = Some(Rc::downgrade(&shared));
        page
    }

    /// What the moods call what it is fed, by the name of the target picked up, or "" for
    /// none.
    fn treat(&self, picked: &str) -> Result<String> {
        Ok(picked.to_string())
    }

    /// What Affection rising by `gained` and Enjoyment by `enjoyed` shows, `raised` where its
    /// hand was up a moment before. A pet takes from Enjoyment and gives the hearts seen to
    /// Affection, and one it dislikes takes and gives none, Pikachu's ears 20 on
    /// or_amie_interactions, where a puff eaten gave Affection 2, took nothing, and brought no
    /// hearts on either screen, its dance said by `Moods`. At full Affection a pet looks like a
    /// dislike, so says nothing.
    fn showed(&mut self, gained: i64, enjoyed: i64, raised: bool) -> Result<Option<String>> {
        let numbers = self.numbers()?;
        if enjoyed < 0 && gained > 0 {
            return Ok(Some(own("amie-hearts", &[("count", &gained)])));
        }
        if enjoyed < 0 && numbers.is_some_and(|(affection, _, _)| affection < METER_FULL) {
            return Ok(Some(own(
                "amie-mood-disliked",
                &[("pokemon", &self.called()?)],
            )));
        }
        Ok((enjoyed == HIGH_FIVE && raised).then(|| own("amie-high-five", &[])))
    }

    /// The picture of parts as drawn, read again once `fresh` has gone by; None where it
    /// cannot be. Python's `fresh` defaults to `LOOK`.
    fn picture(&self, fresh: f64) -> Result<Option<Rc<Picture>>> {
        let now = py::time::monotonic();
        if let (when, Some(whole)) = &*self.whole.borrow()
            && now - when < fresh
        {
            return Ok(Some(whole.clone()));
        }
        let whole = self.draw()?;
        *self.whole.borrow_mut() = (now, whole.clone());
        Ok(whole)
    }

    /// A grey's part, or the part the stylus is on, in pa3ds's words: the Pokémon's own name
    /// for it, its form's first (`amie.ftl`, `form`), else the kind of part (`PARTS`); "off" the
    /// Pokémon where it is off it, or None where the picture cannot be read.
    fn part(&mut self, grey: Option<i64>) -> Result<Option<String>> {
        let grey = match grey {
            None => self.stylus.grey(),
            grey => grey,
        };
        let Some(grey) = grey else {
            return Ok(None);
        };
        if grey == 0 || grey == OFF_PICTURE {
            return Ok(Some(own(OFF, &[("pokemon", &self.called()?)])));
        }
        Ok(Some(
            self.word("spot", &grey, &[])?
                .filter(|named| !named.is_empty())
                .unwrap_or_else(|| {
                    own(
                        PARTS
                            .iter()
                            .find(|(kind, _)| *kind == grey)
                            .map_or(PART, |(_, word)| word),
                        &[],
                    )
                }),
        ))
    }

    /// This Pokémon's own message of a kind, `amie-<kind>-<number>-<what>`, its form's
    /// first (`form`), or None where it has none.
    fn word(&self, kind: &str, what: &dyn Display, values: Values<'_>) -> Result<Option<String>> {
        let (words, form) = (current(), self.form()?);
        let number = self.number.get();
        let named =
            form.and_then(|form| words.get(&format!("amie-{kind}-{number}-{form}-{what}"), values));
        Ok(named
            .filter(|named| !named.is_empty())
            .or_else(|| words.get(&format!("amie-{kind}-{number}-{what}"), values)))
    }

    /// The sentence for an animation of this Pokémon, its form's first, or None.
    fn motion_line(&mut self, motion: &str) -> Result<Option<String>> {
        if let Some(replaced) = self.motion_line_of {
            return Ok(replaced(motion));
        }
        let name = self.called()?;
        self.word("motion", &motion, &[("pokemon", &name)])
    }

    /// Take the still picture as the stylus wants it (`Stylus.settle`), from what the Pokémon
    /// is doing and the picture as drawn now.
    fn settle(&mut self) -> Result<()> {
        let now = py::time::monotonic();
        with_stylus(self, |stylus, page| {
            let page = &*page;
            stylus.settle(now, || page.mood(), || page.picture(LOOK))
        })
    }

    /// Leave what is known of the Pokémon behind as its app closes.
    fn forget(&mut self) {
        self.stylus.forget();
        (self.moving, self.down) = (None, false);
    }

    /// The Pokémon as touch mode offers it to call over, by a press of `seconds`, and where a
    /// drag carries a puff; the still picture is taken anew once it has come. Python's `seconds`
    /// defaults to `BECKON_SECONDS`.
    fn beckon(&mut self, seconds: f64) -> Result<Target> {
        let name = own(BECKON_WORD, &[("pokemon", &self.called()?)]);
        let this = self.this.clone();
        let after = move || {
            if let Some(page) = this.as_ref().and_then(Weak::upgrade) {
                let mut page = page.borrow_mut();
                page.stylus.look_again(py::time::monotonic(), seconds);
            }
        };
        Ok(Target {
            path: vec![BECKON],
            seconds,
            drop: Some(MOUTH),
            after: After(Some(Rc::new(after))),
            ..Target::new(BECKON_TARGET, &name, 160, 120, 0.0, touch::HEIGHT as f64)
        })
    }

    /// The stylus as touch mode offers it, by the part it is on, with where a rub on it
    /// goes (`Stylus.rub`).
    fn stylus_target(&mut self) -> Result<Target> {
        let (x, y) = self.stylus.at;
        let name = match self.part(None)?.as_deref() {
            Some(part) if !part.is_empty() => own(STYLUS_ON, &[("part", &part)]),
            _ => own(STYLUS_WORD, &[]),
        };
        Ok(Target {
            rub: Some(with_stylus(self, |stylus, page| {
                let page = &*page;
                stylus.rub(|| page.picture(FRESH))
            })?),
            ..Target::new(STYLUS_TARGET, &name, x, y, 0.0, touch::HEIGHT as f64)
        })
    }

    /// The Pokémon too big for the bottom screen, offered to bring down from the top screen by
    /// a press held at the touch screen's top edge, or, `_down`, to send back up by one at its
    /// bottom edge.
    fn view(&mut self) -> Result<Target> {
        let name = self.called()?;
        let (point, word, moved) = if self.down {
            (VIEW_BOTTOM, VIEW_UP, VIEW_WENT_UP)
        } else {
            (VIEW_TOP, VIEW_DOWN, VIEW_CAME_DOWN)
        };
        let (this, called) = (self.this.clone(), name.clone());
        let moving = move || {
            if let Some(page) = this.as_ref().and_then(Weak::upgrade) {
                let mut page = page.borrow_mut();
                page.down = !page.down;
                page.moving = Some((
                    py::time::monotonic() + VIEW_SECONDS + SETTLE,
                    own(moved, &[("pokemon", &called)]),
                ));
                page.stylus.look_again(py::time::monotonic(), VIEW_SECONDS);
            }
        };
        Ok(Target {
            path: vec![point],
            seconds: VIEW_SECONDS,
            after: After(Some(Rc::new(moving))),
            ..Target::new(
                VIEW_TARGET,
                &own(word, &[("pokemon", &name)]),
                point.0,
                point.1,
                0.0,
                touch::HEIGHT as f64,
            )
        })
    }

    /// What is said now the Pokémon has moved between the screens, once, or None.
    fn view_said(&mut self) -> Option<String> {
        let (when, _) = self.moving.as_ref()?;
        if py::time::monotonic() < *when || self.stylus.anew {
            return None;
        }
        self.moving.take().map(|(_, said)| said)
    }
}

/// `page.stylus.<call>(...)` handed calls of the page's own, Python's `self.mood` or
/// `self.picture`: the stylus is lent out of the page for the call, which the page's
/// borrow would otherwise hold, and put back.
fn with_stylus<P: Petted + ?Sized, T>(
    page: &mut P,
    call: impl FnOnce(&mut Stylus, &mut P) -> T,
) -> T {
    let mut stylus = std::mem::take(&mut page.stylus);
    let done = call(&mut stylus, page);
    page.stylus = stylus;
    done
}

/// How the messages name a form: its number, `"1"` for Pikachu Rock Star, `FEMALE_FORM` for a
/// first form's female, and None for a first form's male, which takes the species' own.
pub fn form_word(form: i64, sex: i64) -> Option<String> {
    if form != 0 {
        Some(form.to_string())
    } else if sex == FEMALE {
        Some(FEMALE_FORM.to_string())
    } else {
        None
    }
}

/// Says what Amie's Pokémon is seen doing as it starts and as it stops (`MOODS`,
/// `MOODS_OVER`), which a sighted player sees and the game's sounds tell only in part. A
/// description of Amie's own, where the player asks (`[pa3ds.amie] descriptions`, ADR-0038 as
/// amended 2026-11-06): a whole sentence, not Narration's, as it is said over play.
pub struct Moods {
    page: Rc<RefCell<dyn Petted>>,
    /// Whether `FIDGETS` are said.
    fidgets: bool,
    /// The animation at the last poll.
    playing: Option<&'static str>,
    /// The puff last carried to the Pokémon. Python's keeps touch mode, which says the puff
    /// carried by its kind; here touch mode is handed to `poll`.
    puff: String,
    /// The love command at the last poll.
    mood: Option<i64>,
    /// The Pokémon's numbers at the last poll.
    numbers: Option<(i64, i64, i64)>,
    /// When its hand was last seen up.
    raised: f64,
}

impl Moods {
    /// `Moods(page, touch, fidgets)`.
    pub fn new(page: Rc<RefCell<dyn Petted>>, fidgets: bool) -> Self {
        Moods {
            page,
            fidgets,
            playing: None,
            puff: String::new(),
            mood: None,
            numbers: None,
            raised: f64::NEG_INFINITY,
        }
    }

    /// What the Pokémon is seen doing, where its love command or its animation changed since
    /// the last poll, and what a pet or a high five showed.
    pub fn poll(
        &mut self,
        running: Option<&str>,
        touch: &mut dyn Touching,
    ) -> Result<Vec<(String, String, Option<Category>)>> {
        let (app, before) = (self.page.borrow().app(), self.mood);
        self.mood = if running == Some(app) {
            self.page.borrow().mood()?
        } else {
            None
        };
        if running != Some(app) {
            (self.numbers, self.playing) = (None, None);
            return Ok(Vec::new());
        }
        if self.mood == Some(HAND_RAISED) {
            self.raised = py::time::monotonic();
        }
        if let Some(picked) = touch.picked().filter(|picked| !picked.is_empty()) {
            let treat = self.page.borrow().treat(&picked)?;
            if !treat.is_empty() {
                self.puff = treat;
            }
        }
        let mut moods: Vec<String> = Vec::new();
        if self.mood != before && !(before == Some(LAST_BITE) && self.mood == Some(NEXT_BITE)) {
            let word = |table: &[(i64, &'static str)], number: i64| {
                table
                    .iter()
                    .find(|(key, _)| *key == number)
                    .map(|(_, word)| *word)
            };
            let over = if (before, self.mood) == (Some(DOZING), Some(ASLEEP)) {
                None
            } else {
                word(&MOODS_OVER, before.unwrap_or(0))
            };
            for word in [over, word(&MOODS, self.mood.unwrap_or(0))]
                .into_iter()
                .flatten()
            {
                if self.puff.is_empty() && OF_THE_PUFF.contains(&word) {
                    continue;
                }
                if let Some((_, shown)) = SHOWN_BY.iter().find(|(mood, _)| *mood == word)
                    && self
                        .page
                        .borrow_mut()
                        .motion_line(shown)?
                        .is_some_and(|line| !line.is_empty())
                {
                    continue;
                }
                let called = self.page.borrow_mut().called()?;
                moods.push(own(word, &[("pokemon", &called), ("puff", &self.puff)]));
            }
        }
        moods.extend(self.moving()?);
        let mut said: Vec<(String, String, Option<Category>)> = moods
            .into_iter()
            .map(|line| (MOOD_LOG.to_string(), line, Some(Category::Screen)))
            .collect();
        said.extend(self.shown()?);
        Ok(said)
    }

    /// The sentence for the animation just begun, if any: seen after a puff, a pleased pet, a
    /// dislike and Affection rising, and every few seconds by itself (`FIDGETS`).
    fn moving(&mut self) -> Result<Vec<String>> {
        let before = self.playing;
        self.playing = self.page.borrow().motion()?;
        let Some(playing) = self.playing else {
            return Ok(Vec::new());
        };
        if Some(playing) == before || (FIDGETS.contains(&playing) && !self.fidgets) {
            return Ok(Vec::new());
        }
        let line = self.page.borrow_mut().motion_line(playing)?;
        Ok(line.filter(|line| !line.is_empty()).into_iter().collect())
    }

    /// What the Pokémon's numbers moving shows (`Petted.showed`); and Affection filling another
    /// of its row's icons brings an animation of its own and a fountain of hearts, and the last
    /// of them a longer one, the Pokémon tumbling round the screen for 8 s
    /// (or_amie_affection_increase, or_amie_affection_max).
    fn shown(&mut self) -> Result<Vec<(String, String, Option<Category>)>> {
        let before = self.numbers;
        self.numbers = self.page.borrow().numbers()?;
        let (Some(before), Some(numbers)) = (before, self.numbers) else {
            return Ok(Vec::new());
        };
        let gained = numbers.0 - before.0;
        let enjoyed = numbers.2 - before.2;
        let raised = py::time::monotonic() - self.raised < HIGH_FIVE_SECONDS;
        let showed = self.page.borrow_mut().showed(gained, enjoyed, raised)?;
        let mut lines: Vec<String> = showed
            .filter(|showed| !showed.is_empty())
            .into_iter()
            .collect();
        if meter(numbers.0) > meter(before.0) {
            let name = self.page.borrow_mut().called()?;
            lines.push(own(
                if numbers.0 >= METER_FULL {
                    "amie-mood-best-friends"
                } else {
                    "amie-mood-closer"
                },
                &[("pokemon", &name)],
            ));
        }
        Ok(lines
            .into_iter()
            .map(|line| (MOOD_LOG.to_string(), line, Some(Category::Screen)))
            .collect())
    }
}

/// Heard for an arrow that would take the stylus off the screen: the game's error sound, or the
/// words where that is off.
pub const EDGE: &str = "amie-stylus-edge";

/// Amie's own keys, the arrows: each moves the stylus `STEP` pixels over
/// its still picture (`Stylus`), saying the kind of part it comes onto (`Petted.part`), and
/// nothing more while it stays on that kind, touch mode's tone sounding where it is. Touch mode
/// chooses the stylus as it moves, so touch mode's tap rubs that part a second and its drag rubs
/// it until let go, wherever it has gone, carried on with each move (`Stylus.rub`,
/// `TouchMode.choose`).
///
/// `wrong` is what is heard for an arrow at the screen's edge: a sound, and "", or the words.
///
/// Python's holds touch mode, which is built after the subscreens, as it offers their targets;
/// here touch mode, which the navigator owns, is handed to `press` and `poll`.
pub struct StylusKeys {
    page: Rc<RefCell<dyn Petted>>,
    /// What the game calls Amie's three numbers, none where its text is not read.
    labels: Vec<String>,
    wrong: Rc<dyn Fn(&str) -> String>,
    /// The kind of part said last, which a move staying on it does not say again.
    said: Option<String>,
}

impl StylusKeys {
    pub fn new(
        page: Rc<RefCell<dyn Petted>>,
        wrong: Rc<dyn Fn(&str) -> String>,
        labels: Vec<String>,
    ) -> Self {
        StylusKeys {
            page,
            labels,
            wrong,
            said: None,
        }
    }

    /// The keys' table in the keys file while Amie runs, `[pa3ds.amie.stylus]`, else None.
    pub fn context(&self, running: Option<&str>) -> Option<&'static str> {
        (running == Some(self.page.borrow().app())).then_some(STYLUS)
    }

    /// Move the stylus a step, or jump it to the next part, with the line to say; or say the
    /// Pokémon's three numbers, as the Switch screen would show them now.
    pub fn press(
        &mut self,
        action: &str,
        _running: Option<&str>, // only ever asked while Amie runs (`context`)
        touch: &mut dyn Touching,
    ) -> Result<String> {
        let page = self.page.clone();
        if action == STYLUS_NUMBERS {
            let page = page.borrow();
            let numbers = match page.numbers()? {
                Some(numbers) => Some(numbers),
                None => page.numbers_before()?,
            };
            let Some((affection, fullness, enjoyment)) =
                numbers.filter(|_| !self.labels.is_empty())
            else {
                return Ok((self.wrong)(&own(EDGE, &[])));
            };
            return meters(&self.labels, &[affection, fullness, enjoyment].map(meter));
        }
        page.borrow_mut().settle()?;
        let mut grey = None;
        if let Some(&(_, (across, down))) = STYLUS_JUMPS.iter().find(|(name, _)| *name == action) {
            let landed = with_stylus(&mut *page.borrow_mut(), |stylus, page| -> Result<bool> {
                let shared = &*page;
                if stylus.to_hand(|| shared.mood(), || shared.picture(0.0))? {
                    grey = Some(HAND); // what it lands on, gone from the still picture as likely as not
                    return Ok(true);
                }
                stylus.jump(across, down, &mut |grey| page.part(grey))
            })?;
            if !landed {
                return Ok((self.wrong)(&own(EDGE, &[])));
            }
            self.said = None; // a jump always says where it lands
        } else {
            let (_, (across, down)) = *STYLUS_MOVES
                .iter()
                .find(|(name, _)| *name == action)
                .ok_or_else(|| Error::key(py::repr(action)))?;
            if !page.borrow_mut().stylus.step(across, down) {
                return Ok((self.wrong)(&own(EDGE, &[])));
            }
        }
        touch.choose(STYLUS_TARGET)?;
        let part = page.borrow_mut().part(grey)?;
        if part == self.said {
            return Ok(String::new());
        }
        self.said = part.clone();
        Ok(part.unwrap_or_default())
    }

    /// Take the still picture, and carry a rub on to its part as that moves, choosing nothing
    /// in touch mode; and says a Pokémon too big for the bottom screen has moved between the
    /// screens.
    pub fn poll(
        &self,
        running: Option<&str>,
        touch: &mut dyn Touching,
    ) -> Result<Vec<(String, String, Option<Category>)>> {
        if running != Some(self.page.borrow().app()) {
            self.page.borrow_mut().forget();
            return Ok(Vec::new());
        }
        self.page.borrow_mut().settle()?;
        touch.carry(STYLUS_TARGET)?;
        let said = self.page.borrow_mut().view_said();
        Ok(match said {
            None => Vec::new(),
            Some(said) => vec![(VIEW_LOG.to_string(), said, Some(Category::Screen))],
        })
    }
}
