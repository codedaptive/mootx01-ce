// ExtractedFeature.swift
//
// Part of distillation scoring; the overview is in DistillationScorer.swift.

import Foundation

// MARK: - Types

/// A feature extracted from a cluster of memories, annotated with frequency
/// and structural metrics. The distillation pipeline operates on arrays of these.
public struct ExtractedFeature: Sendable, Equatable {
    /// Semantic type of the feature (entity, relation, temporal, numerical).
    public let type: DistillationFeatureType
    /// Canonical grouping key — the STEMMED feature value. Morphological variants
    /// (migrate / migrates / migration) share one stem, so they accumulate one df
    /// and one fingerprint bit. Vocabulary dedup, the incidence matrix, df/PMI,
    /// and the feature fingerprint all key off `value`.
    public let value: String
    /// Human-readable surface form rendered in the factoid prose (the original
    /// lowercased token, e.g. "migration" for the stem "migrat"). When several
    /// surface forms share a stem, the first-encountered surface is used. Defaults
    /// to `value` when no distinct surface is supplied.
    public let display: String
    /// Fraction of cluster memories that contain this feature: df(f) = (1/M) × Σ X_{ij}.
    public var docFrequency: Float32
    /// Temporally-weighted document frequency df_w, per §5. Equals docFrequency
    /// when memory timestamps are unavailable (uniform weighting).
    public var weightedDocFrequency: Float32
    /// Structural score σ(f) = df × (1 − H(df)), set by computeStructuralScores.
    /// Rewards features appearing often and consistently; near-zero for borderline features.
    public var structuralScore: Float32

    /// Initialize with a document frequency; weightedDocFrequency defaults to docFrequency
    /// and structuralScore defaults to 0 (populated by computeStructuralScores).
    /// `display` defaults to `value` when no distinct surface form is supplied.
    public init(
        type: DistillationFeatureType,
        value: String,
        docFrequency: Float32,
        display: String? = nil
    ) {
        self.type = type
        self.value = value
        self.display = display ?? value
        self.docFrequency = docFrequency
        self.weightedDocFrequency = docFrequency
        self.structuralScore = 0
    }
}
