// item_ordinal.rs: `ItemOrdinal`, the index's internal item numbering, shared by the build, the cursors and the heap; it re-exports `OrdinalPosting` from `ordinal_posting.rs`.

pub(super) use super::ordinal_posting::OrdinalPosting;

// MARK: — Item ordinals (internal)

/// Dense item ordinal: an index's items numbered 0..n in ascending order of
/// their item-id strings, assigned at build (`InvertedIndex::new`). Comparing
/// ordinals is comparing item ids, so every traversal, pivot, tie-break and
/// heap decision reads integers instead of UUID strings.
pub(super) type ItemOrdinal = u32;
