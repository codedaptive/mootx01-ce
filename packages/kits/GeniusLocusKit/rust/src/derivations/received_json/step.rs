//! `Step`: one step of a position path.

/// One step of a path from a document's root: an object key (unescaped) or an
/// array index. In a position, `AnyKey` matches every key of a map and
/// `AnyIndex` every element of an array, so a position can name a field of
/// every fact or a map inside another one's values.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Step {
    Key(&'static str),
    Index(usize),
    AnyKey,
    AnyIndex,
}
