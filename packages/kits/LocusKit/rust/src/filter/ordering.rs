/// Result ordering for recall. Per spec § 7.8.3.
///
/// Relevance ordering (`ByRelevanceDesc`) is not present on this enum.
/// Relevance requires the vector index from SynapseKit; LocusKit is a
/// bitmap-filter engine with no scoring signal. Callers that need
/// relevance-ranked results go through GLK RecallDirector's scored
/// lane (NeuronKit/HybridRecall), which composes SynapseKit on top of
/// LocusKit. A relevance case would have to be implemented against the
/// vector index: input order is never reported as relevance order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ordering {
    /// Newest event first (event time, never saved time).
    ByEventTimeDesc,
    /// Oldest event first.
    ByEventTimeAsc,
    /// Lexicographic ascending by `room`.
    ByRoomAsc,
}
