//! `IndexCollation`: the closed set of index key orders.

/// The order an index keeps its text keys in. Byte order compares text by
/// its UTF-8 bytes; PostgreSQL renders it `COLLATE "C"`. The set is closed
/// so no free text reaches index DDL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexCollation {
    ByteOrder,
}

impl IndexCollation {
    /// The token the layout signature writes for this collation (the Swift
    /// port's raw value).
    pub fn signature_name(self) -> &'static str {
        match self {
            IndexCollation::ByteOrder => "byteOrder",
        }
    }
}
