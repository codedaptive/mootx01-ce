//! A multi-part JSON seed import across many wings splits every part at the
//! import window: no write transaction carries more drawer rows than
//! `import_policy::BULK_WINDOW`, on a real SQLite file.

use vault_kit::import_policy::BULK_WINDOW;

use crate::import_hold_probe::import_two_parts_over_the_window;

/// The most drawer rows one transaction may carry: exactly the production window.
/// Bound to the constant the importer windows by, so the test follows the window if
/// it changes. A part is one row larger than this, so a part written in one
/// transaction fails the bound.
const MAX_ROWS_PER_TRANSACTION: usize = BULK_WINDOW;

#[test]
fn multi_part_import_over_many_wings_splits_every_part_at_the_window() {
    let holds = import_two_parts_over_the_window();
    let most = *holds.most_rows.lock().unwrap();
    assert!(most > 0, "the timing storage saw the drawer inserts");
    assert!(most <= MAX_ROWS_PER_TRANSACTION, "one transaction carried {most} drawer rows, bound {MAX_ROWS_PER_TRANSACTION}");
}
