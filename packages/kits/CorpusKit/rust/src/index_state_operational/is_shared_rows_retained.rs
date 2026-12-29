// is_shared_rows_retained.rs: `is_shared_rows_retained`, the shared-rows-retained bit reader.

use super::{INDEX_BIT_SHARED_ROWS_RETAINED};

/// True when a tombstone's vector rows were left in a shared family and the
/// release sweep still owes their delete (bit 16).
#[inline]
pub fn is_shared_rows_retained(bitmap: i64) -> bool {
    bitmap & INDEX_BIT_SHARED_ROWS_RETAINED != 0
}
