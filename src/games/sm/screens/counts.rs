//! The count chosen at a Poké Mart in Sun and the Ultra games, to buy or to sell, said whole each
//! time it changes, as gen 6's is (`gen6.screens.counts`, us_pokemart).
//!
//! The count to sell is drawn in the Bag's own layout, beside the list, which is a menu's: "001 $100"
//! was said as it came, and none of the counts after it. The count to buy is in the Mart's list. Each
//! is a times sign, a number and a price, under panes of one name in both games:
//!
//! ```text
//! the Bag, `All_Counter`    `TextCounter_00` the sign, the number under it; `TextCounter_02` the
//!                           price; a Sell button beside them, the screen's own to say
//! the Mart, `Plt_Counter`   the three under one pane
//! ```
//!
//! The game writes the number and the price one after the other, and a poll between them read one of
//! each, "2 $200" (us_pokemart at 139.55 s): the count said twice. Both change at every count, so
//! where one has changed alone the count waits a poll.

use std::collections::HashSet;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::games::common::layout::{Layouts, MAX_DEPTH};
use crate::games::common::screen::ScreenText;
use crate::games::common::screen_order::join;
use crate::py::Result;

/// The panes a count's words are, or hang from. A `frozenset` only looked in.
pub const PANES: [&str; 3] = ["Plt_Counter", "TextCounter_00", "TextCounter_02"];

/// The words of a Poké Mart's count, each time they change.
pub struct Counts {
    layouts: Rc<Layouts>,
    pauses: bool,
    /// The count's TextBoxes -> their words, as last said, while one is on screen.
    said: IndexMap<i64, String>,
    /// The words of which one alone had changed at the last poll.
    torn: Option<IndexMap<i64, String>>,
}

impl Counts {
    pub fn new(layouts: Rc<Layouts>, pauses: bool) -> Self {
        Counts {
            layouts,
            pauses,
            said: IndexMap::new(),
            torn: None,
        }
    }

    /// The count's words where they have changed since they were last said, or None, and the
    /// TextBoxes that are the count's, which the screen's own reading leaves unsaid.
    pub fn poll(&mut self, on_screen: &[ScreenText]) -> Result<(Option<String>, HashSet<i64>)> {
        let mut drawn: HashSet<i64> = on_screen.iter().map(|piece| piece.root).collect();
        drawn.retain(|&root| {
            self.layouts
                .pane_names(root)
                .iter()
                .any(|name| PANES.contains(&name.as_str()))
        });
        let mut pieces: Vec<ScreenText> = Vec::new();
        for piece in on_screen {
            if !drawn.contains(&piece.root) {
                continue;
            }
            // Python unpacks the parents whole before a name is read.
            let mut chain = vec![piece.r#box];
            for at in self.layouts.parents(piece.r#box, MAX_DEPTH) {
                chain.push(at?);
            }
            for at in chain {
                if PANES.contains(&self.layouts.pane_name(at)?.as_str()) {
                    pieces.push(piece.clone());
                    break;
                }
            }
        }
        let words: IndexMap<i64, String> = pieces
            .iter()
            .map(|piece| (piece.r#box, piece.text.clone()))
            .collect();
        let boxes: HashSet<i64> = words.keys().copied().collect();
        let torn = self.torn.take();
        if words == self.said {
            return Ok((None, boxes));
        }
        if words.len() == self.said.len()
            && words.keys().all(|r#box| self.said.contains_key(r#box))
            && Some(&words) != torn.as_ref()
            && words
                .iter()
                .filter(|&(r#box, word)| *word != self.said[r#box])
                .count()
                == 1
        {
            self.torn = Some(words);
            return Ok((None, boxes));
        }
        self.said = words;
        let line = join(&pieces, self.pauses);
        Ok(((!line.is_empty()).then_some(line), boxes))
    }
}
