//! The natural object in the background of a battle of X's and Y's, a Berry tree, a rock, a pile of
//! snow or a tuft of grass, which some moves break for the item in it.
//!
//! The game draws one behind the battle now and then, never names it, and has it break as a move that
//! breaks it lands; it says the item itself once the battle is won, "found a Hard Stone in the
//! aftermath!" (text 124:219). pa3ds says what stands there once it has said both sides' HP, and that
//! it broke, by words of its own (`natural-object-1`), as a sighted player sees both; and says it
//! again after the enemy's side while it stands and is drawn. Which moves break it is not shown and
//! not said.
//!
//! ```text
//! btl::BattleViewSystem   +0x0c  -> the battle's main module, whose
//!                         +0x10  -> what the battle was set up with, whose
//!                                   +0x0d u8 is the object's kind, 0 for none
//!                         +0x128 -> xy_system::bg::System, the background, whose
//!                                   +0x6c is the object's model, 0 for none, and
//!                                   +0xd6 u8 is 1 once the object has broken
//!                         +0x1ac u8 is 1 while a terrain is drawn over the background,
//!                                   which is not drawn then, nor the object
//! ```
//!
//! The kinds are the rows of `DllBackGround`'s table at +0x6b04, each a model of archive a/1/4/6
//! (`btl_V_tree1` to 6, `btl_V_iwa1` to 4, `btl_V_ice`, `btl_V_snow`, `btl_V_sand`, `btl_V_grass`,
//! `btl_V_koke`), the group of moves that break it, and the items it may hold.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use crate::core::binary::u32;
use crate::core::memory::Memory;
use crate::core::words::own;
use crate::games::gen6::anchors::Kept;
use crate::games::gen6::apps::{BATTLE, RunningApp};
use crate::games::gen6::screens::battle_bag::{view_of, within};
use crate::py::{Error, Result};

pub const MAIN: i64 = 0x0C;
pub const SETUP: i64 = 0x10;
pub const SCENE: i64 = 0x128;
pub const KIND: i64 = 0x0D;
pub const MODEL: i64 = 0x6C;
pub const BROKEN: i64 = 0xD6;
pub const TERRAIN: i64 = 0x1AC;
pub const KINDS: Range<i64> = 1..16;

/// Says what stands in a battle's background to be broken, once, and that it broke.
pub struct NaturalObject {
    memory: Arc<dyn Memory>,
    apps: Rc<RefCell<RunningApp>>,
    gauges: Rc<dyn Fn() -> Vec<i64>>,
    /// The battle's classes, named afresh for each battle.
    kept: Kept,
    /// This battle's, 0 for none or once broken; None until its HP is said.
    kind: Option<i64>,
    view: i64,
    setup: i64,
    scene: i64,
    /// Whether the HP was said by the last poll, whose lines come before it.
    due: bool,
}

impl NaturalObject {
    /// `gauges` are the battle's once its player's side has been said (`own.Kit`).
    pub fn new(
        memory: Arc<dyn Memory>,
        apps: Rc<RefCell<RunningApp>>,
        gauges: Rc<dyn Fn() -> Vec<i64>>,
    ) -> Self {
        NaturalObject {
            kept: Kept::of(memory.clone(), {
                let apps = apps.clone();
                Rc::new(move || apps.borrow().process)
            }),
            memory,
            apps,
            gauges,
            kind: None,
            view: 0,
            setup: 0,
            scene: 0,
            due: false,
        }
    }

    fn battling(&self) -> bool {
        self.apps.borrow().running.as_deref() == Some(BATTLE)
    }

    pub fn poll(&mut self) -> Result<Option<String>> {
        if !self.battling() {
            (self.kind, self.due) = (None, false);
            return Ok(None);
        }
        let Some(kind) = self.kind else {
            let gauges = (self.gauges)();
            let due = std::mem::replace(&mut self.due, !gauges.is_empty());
            let view = if due {
                view_of(&*self.memory, &self.kept.names(), &gauges)?
            } else {
                None
            };
            let Some(view) = view else {
                return Ok(None);
            };
            self.view = view;
            self.setup = self.to(self.to(view + MAIN)? + SETUP)?;
            self.scene = self.to(view + SCENE)?;
            let drawn = self.setup != 0 && self.to(self.scene + MODEL)? != 0;
            let kind = if drawn {
                self.read(self.setup + KIND)?
            } else {
                0
            };
            let kind = if KINDS.contains(&kind) { kind } else { 0 };
            self.kind = Some(kind);
            return Ok((kind != 0).then(|| said(kind)));
        };
        if kind == 0 {
            return Ok(None);
        }
        if self.read(self.setup + KIND)? != kind {
            // The battle is over and its memory another's, a moment before its app is
            // (x_route_6_objects).
            self.kind = Some(0);
        } else if self.read(self.scene + BROKEN)? == 1 {
            self.kind = Some(0);
            return Ok(Some(own(
                "natural-object-broke",
                &[("object", &name(kind))],
            )));
        }
        Ok(None)
    }

    /// What stands behind the battle now, as `poll` said it; None once it has broken, while a
    /// terrain hides it, or for none.
    pub fn shown(&self) -> Result<Option<String>> {
        let Some(kind) = self.kind.filter(|&kind| kind != 0 && self.battling()) else {
            return Ok(None);
        };
        if self.read(self.setup + KIND)? != kind
            || self.read(self.scene + BROKEN)? == 1
            || self.read(self.view + TERRAIN)? == 1
        {
            return Ok(None);
        }
        Ok(Some(said(kind)))
    }

    fn read(&self, address: i64) -> Result<i64> {
        self.memory
            .read(address, 1)?
            .first()
            .map(|&byte| i64::from(byte))
            .ok_or_else(|| Error::index("index out of range"))
    }

    /// Where the pointer at `address` leads, 0 for none of the battle's objects.
    fn to(&self, address: i64) -> Result<i64> {
        let there = if within(address) {
            u32(&self.memory.read(address, 4)?, 0)?
        } else {
            0
        };
        Ok(if within(there) { there } else { 0 })
    }
}

fn said(kind: i64) -> String {
    own("natural-object", &[("object", &name(kind))])
}

fn name(kind: i64) -> String {
    own(&format!("natural-object-{kind}"), &[])
}
