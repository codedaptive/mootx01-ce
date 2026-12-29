// soft_removed_bitmap.rs: `soft_removed_bitmap`, the bitmap of a soft-removed content row.

use super::{INDEX_BIT_REMOVED, INDEX_BIT_SHARED_ROWS_RETAINED};

/// Build the `operational_bitmap` for a soft-removed content row.
/// Sets `removed=1`, and also `shared_rows_retained=1` when the removal left
/// vector rows in a family another consumer claims; clears every other bit.
#[inline]
pub fn soft_removed_bitmap(shared_rows_retained: bool) -> i64 {
    if shared_rows_retained {
        INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED
    } else {
        INDEX_BIT_REMOVED
    }
}
