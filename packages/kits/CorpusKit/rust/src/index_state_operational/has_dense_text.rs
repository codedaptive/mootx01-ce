// has_dense_text.rs: `has_dense_text`, the dense-text bit reader.

use super::{INDEX_BIT_HAS_DENSE_TEXT};

/// True when the associated dense_text column is non-NULL.
#[inline]
pub fn has_dense_text(bitmap: i64) -> bool {
    bitmap & INDEX_BIT_HAS_DENSE_TEXT != 0
}
