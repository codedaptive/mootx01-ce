// fresh_checkpoint_bitmap.rs: `fresh_checkpoint_bitmap`, the bitmap of a fresh active-content checkpoint.

use super::{INDEX_BIT_LEXICALLY_INDEXED};

/// Build the `operational_bitmap` for a fresh active-content checkpoint.
/// Sets `lexically_indexed=1`; all other bits start at 0.
#[inline]
pub fn fresh_checkpoint_bitmap() -> i64 {
    INDEX_BIT_LEXICALLY_INDEXED
}
