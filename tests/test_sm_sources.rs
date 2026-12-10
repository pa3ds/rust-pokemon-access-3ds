//! Sun's lists' cursor source (`sm.screens.lists`), asked as the screen poll asks it.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use indexmap::IndexMap;

use super::fake_memory::{CODE, FakeMemory};
use crate::core::memory::Memory;
use crate::core::rtti::ClassNames;
use crate::games::common::cursors::shared::{CursorItem, CursorPoll};
use crate::games::common::layout::Layouts;
use crate::games::sm::lyt;
use crate::games::sm::screens::lists::{RowCursors, RowLists};
use crate::py::Result;

/// A list on screen whose table has a row pane and none under the cursor.
struct Lists;

impl RowLists for Lists {
    fn row_pane(
        &mut self,
        _view: i64,
        _row: i64,
        _y_of: &dyn Fn(i64) -> Result<Option<f64>>,
    ) -> Result<Option<i64>> {
        Ok(None)
    }

    fn panes(&self, _view: i64) -> Vec<i64> {
        vec![0x3000_1000]
    }
}

/// The first of two lists took every piece of an item's, and the second failed on it as a
/// condition's choices opened (us_pc).
///
/// Python casts None in for the layouts, which nothing here reads: here layouts of an empty
/// memory.
#[test]
fn test_box_search_s_rows_pass_over_an_item_with_no_pieces_left() {
    let memory: Arc<dyn Memory> = FakeMemory::new();
    let layouts = Layouts::new(
        memory.clone(),
        Arc::new(ClassNames::new(memory, CODE)),
        lyt::SHAPE,
    );
    let mut rows = RowCursors::new(Rc::new(layouts), Rc::new(RefCell::new(Lists)));
    let stripped = CursorItem::new(0x3000_4E5C, Vec::new(), false);
    let cursors = CursorPoll {
        items: vec![stripped.clone()],
        ..CursorPoll::default()
    };
    let rowed = rows
        .rowed(cursors, &IndexMap::from([(0x10, (6, 4.0))]), &[])
        .unwrap();
    assert_eq!(rowed.items, [stripped]);
}
