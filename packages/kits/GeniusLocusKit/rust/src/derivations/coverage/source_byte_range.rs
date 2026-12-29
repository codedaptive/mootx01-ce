// source_byte_range.rs: a byte range of a source's UTF-8 text.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SourceByteRange {
    pub start: i64,
    pub end: i64,
}

impl SourceByteRange {
    pub fn new(start: i64, end: i64) -> Self { Self { start, end } }
}
