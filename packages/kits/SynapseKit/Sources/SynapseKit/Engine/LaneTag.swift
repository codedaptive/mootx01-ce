import Foundation

// MARK: - LaneTag

/// Identifies which retrieval lane produced a score. Used in fusion
/// and late-interaction paths. Future lanes extend this enum via a spec
/// update.
public enum LaneTag: String, Sendable, Equatable, Hashable, CaseIterable {
    /// Binary dense lane (Hamming, Jaccard; SynapseKit binary engine).
    case binaryDense = "binary_dense"
    /// Float dense lane (cosine, L2, dot; SynapseKit float engine).
    case floatDense  = "float_dense"
    /// Sparse impact-weighted inverted index (BM25, SPLADE; CorpusKit).
    case sparse      = "sparse"
    /// ColBERT MaxSim late interaction (binary tokens; SynapseKit).
    case lateInteraction = "late_interaction"
}
