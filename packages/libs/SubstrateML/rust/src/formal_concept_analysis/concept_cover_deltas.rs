//! `ConceptCoverDeltas`: the cover-delta set over an emitted concept set.

use super::CoverDelta;

/// The cover-delta set over an emitted concept set — a structural
/// lens over the concept order. Produced by
/// `ConceptCoverDeltas::covering`; every delta in `cover_deltas` is a
/// direct cover in the concept's intent order (no intermediate concept
/// exists between `lower_intent` and `lower_intent ∪ added_attributes`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptCoverDeltas {
    /// Cover deltas, sorted by `lower_intent` size ascending,
    /// then lexicographic on `lower_intent`, then lexicographic on
    /// `added_attributes`.
    pub cover_deltas: Vec<CoverDelta>,
}
