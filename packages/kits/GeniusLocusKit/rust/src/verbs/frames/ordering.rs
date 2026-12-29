// ordering.rs: the result ordering of a recall.

/// Result ordering for recall.
///
/// `ByRelevanceDesc` is not present on this enum — LocusKit is a bitmap
/// filter engine with no scoring signal. Relevance ranking is provided by
/// the GLK RecallDirector's scoring mode (UnionBest + query_text), not by
/// the LocusKit page order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ordering {
    ByEventTimeDesc,
    ByEventTimeAsc,
    ByRoomAsc,
}
