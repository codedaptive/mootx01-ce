// RecallUnionProfile: diagnostic statistics over a multi-lane candidate buffer.
// Its constants and `compute` live in `recall_union_profile/compute.rs`.

mod compute;

/// Diagnostic statistics over a multi-lane candidate buffer after the
/// union pass completes.
///
/// Describes signal sharpness, lane agreement, redundancy, and matrix
/// coherence. Used by the adaptive weights computation to tune per-lane
/// weights toward the signals most informative for the current query.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecallUnionProfile {
    /// Population standard deviation of the locus score column.
    /// High sharpness → locus lane is confidently discriminating.
    pub locus_sharpness: f32,
    /// Population standard deviation of the BM25 score column.
    pub bm25_sharpness: f32,
    /// Population standard deviation of the vector score column.
    pub vector_sharpness: f32,
    /// Mean of popcount(source_mask[i]) / primary_source_count across
    /// all candidates. Near 1.0 → most candidates confirmed by every lane;
    /// near 0.0 → lanes found disjoint sets.
    pub signal_agreement: f32,
    /// Mean pairwise shingle similarity over the top-16 candidates.
    /// Values > 0.5 indicate near-duplicate content dominance.
    pub redundancy: f32,
    /// Mean co-occurrence score over the top-16 candidates by final score.
    /// Non-zero only when a MatrixTier is registered for the estate.
    pub matrix_coherence: f32,
}
