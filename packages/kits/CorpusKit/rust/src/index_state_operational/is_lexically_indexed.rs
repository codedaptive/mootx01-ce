// is_lexically_indexed.rs: `is_lexically_indexed`, the lexically-indexed bit reader.

use super::{INDEX_BIT_LEXICALLY_INDEXED};

/// True when BM25 term frequencies and a checkpoint exist for this row.
#[inline]
pub fn is_lexically_indexed(bitmap: i64) -> bool {
    bitmap & INDEX_BIT_LEXICALLY_INDEXED != 0
}
