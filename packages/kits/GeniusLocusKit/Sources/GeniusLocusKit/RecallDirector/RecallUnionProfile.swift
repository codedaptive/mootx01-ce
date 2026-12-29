import Foundation

/// Diagnostic statistics computed over a `RecallCandidateBuffer` after the
/// multi-lane union pass completes.
///
/// The profile describes how concentrated vs. dispersed each signal column
/// is (sharpness), how consistently candidates were confirmed by multiple
/// lanes (signalAgreement), how redundant the top candidates are via pairwise
/// Jaccard over `sourceMask` bits as a pre-hydration proxy (redundancy), and
/// the mean co-occurrence score over the top-16 candidates computed from the
/// matrix scoring pass (matrixCoherence, live when a MatrixTier is registered).
///
/// Used by `RecallWeights.adaptive` to tune per-lane weights toward the
/// signals that are most informative for the current query.
public struct RecallUnionProfile: Sendable {
    /// Standard deviation of the locus score column across candidates.
    /// High sharpness means the locus lane is confidently discriminating.
    public let locusSharpness: Float
    /// Standard deviation of the BM25 score column across candidates.
    public let bm25Sharpness: Float
    /// Standard deviation of the vector score column across candidates.
    public let vectorSharpness: Float
    /// Mean of (popcount(sourceMask[i]) / primarySourceCount) across all
    /// candidates, where primarySourceCount is the number of lanes that
    /// contributed at least one hit. Values near 1.0 mean most candidates
    /// were confirmed by every active lane; near 0.0 means each lane
    /// found disjoint sets.
    public let signalAgreement: Float
    /// Mean pairwise Jaccard similarity over `sourceMask` bits for the
    /// top-16 candidates (by final score) — a pre-hydration proxy for
    /// content redundancy. Values > 0.5 indicate the buffer is dominated
    /// by candidates confirmed by overlapping lane sets; the diversity
    /// weight should be raised. Post-hydration shingle similarity is not
    /// computed at this stage.
    public let redundancy: Float
    /// Mean co-occurrence score over the top-16 candidates by final score.
    ///
    /// Non-zero only when a MatrixTier is registered for the estate and the
    /// matrix scoring pass has populated `buffer.coOccurrence`. Values near
    /// 1.0 indicate the top candidates share strong co-occurrence priors with
    /// the reference candidate (query point), suggesting a tight semantic
    /// cluster. Values near 0.0 indicate no matrix priors are present or the
    /// top candidates are drawn from unrelated co-occurrence neighborhoods.
    public let matrixCoherence: Float
}
