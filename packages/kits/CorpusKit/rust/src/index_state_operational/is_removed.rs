// is_removed.rs: `is_removed`, the soft-deleted bit reader.

use super::{INDEX_BIT_REMOVED};

/// True when the row represents soft-deleted content.
#[inline]
pub fn is_removed(bitmap: i64) -> bool {
    bitmap & INDEX_BIT_REMOVED != 0
}
