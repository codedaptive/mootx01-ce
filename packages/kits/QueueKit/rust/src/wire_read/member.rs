// Member: one step of a scanned text's coding path.

/// One step of a coding path from a scanned text's root: an object key (as
/// decoded) or an array index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Member {
    Key(String),
    Index(usize),
}
