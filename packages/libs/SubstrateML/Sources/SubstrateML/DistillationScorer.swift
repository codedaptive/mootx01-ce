// DistillationScorer.swift
//
// Core distillation scoring: SNR gate, structural recurrence threshold,
// PMI graph, dominant component selection, confidence score.
// Per SUBSTRATEML_SPEC § 5.24.3.
//
// DistillationFeatureType is defined in TypedDecayWeighting.swift
// in this module.

import Foundation

// MARK: - Scorer

/// Deterministic distillation scoring over extracted feature clusters.
/// All methods are pure functions — no I/O, no state, no randomness.
/// Per SUBSTRATEML_SPEC § 5.24.3.
public enum DistillationScorer {

    // MARK: - Binary Entropy

    /// Binary entropy H(p) = −p·log₂(p) − (1−p)·log₂(1−p).
    /// Returns 0 at the boundaries p=0 and p=1 (entropy of certainty;
    /// convention: 0·log₂(0) = 0). Uses log2 throughout — NOT log or ln.
    static func binaryEntropy(_ p: Float32) -> Float32 {
        guard p > 0 && p < 1 else { return 0 }
        return -(p * log2(p)) - ((1 - p) * log2(1 - p))
    }

    // MARK: - Stage 2: Structural (recurrence) Threshold

    /// Structural threshold for INTRA-ITEM distillation: a feature is structural
    /// iff it RECURS — appears in at least 2 of the item's M units (sentences).
    /// τ_struct = 2 / M, i.e. `df ≥ 2/M` ⟺ count ≥ 2.
    ///
    /// Recurrence, not a cross-memory majority vote (⌈(M+1)/2⌉/M): the central
    /// entities of one item recur across a MINORITY of sentences but dominate the
    /// one-off tail. A majority threshold would discard that core and hold every
    /// prose item below the SNR gate. For one item, repetition is significance.
    /// Scale is handled upstream by the multi-level tree (bounded section units),
    /// so `count ≥ 2` never degrades to noise. (M=1 → τ=2.0, nothing recurs — an
    /// un-chunked single unit is correctly not distillable.)
    public static func structuralThreshold(M: Int) -> Float32 {
        Float32(2) / Float32(M)
    }

    /// Split features into structural (recurring) and episodic (one-off) sets.
    /// The structural set forms V_thresh — the input to the PMI coherence stage.
    public static func applyStructuralThreshold(
        features: [ExtractedFeature],
        M: Int
    ) -> (passing: [ExtractedFeature], failing: [ExtractedFeature]) {
        let τ = structuralThreshold(M: M)
        var passing: [ExtractedFeature] = []
        var failing: [ExtractedFeature] = []
        for f in features {
            if f.docFrequency >= τ { passing.append(f) } else { failing.append(f) }
        }
        return (passing, failing)
    }

    // MARK: - SNR Gate

    /// Compute cluster SNR to gate distillation readiness.
    ///
    /// structuralSignal = Σ df(f) for features with df ≥ τ_struct (recurring).
    /// episodicNoise    = Σ df(f) for features below threshold (one-off tail).
    /// snr              = structuralSignal / max(episodicNoise, 1e-6)
    /// readyToDistill   = snr ≥ 2.0
    ///
    /// Raw df accumulation is intentional: σ(f) is reserved for confidence weighting
    /// (computeStructuralScores / computeConfidence), not for the SNR gate.
    /// The 1e-6 floor prevents division by zero when all features are structural.
    public static func computeSNR(features: [ExtractedFeature], M: Int) -> DistillationSNR {
        let τ = structuralThreshold(M: M)
        var structuralSignal: Float32 = 0
        var episodicNoise: Float32 = 0

        for f in features {
            if f.docFrequency >= τ {
                // df — raw document frequency as structural weight
                structuralSignal += f.docFrequency
            } else {
                // df — sub-threshold feature frequency as noise contribution
                episodicNoise += f.docFrequency
            }
        }

        let snr = structuralSignal / max(episodicNoise, 1e-6)
        return DistillationSNR(
            snr: snr,
            structuralSignal: structuralSignal,
            episodicNoise: episodicNoise,
            readyToDistill: snr >= 2.0
        )
    }

    // MARK: - Stage 3: Structural Scores and PMI Graph

    /// Compute structural scores σ(f) = df × (1 − H(df)) for each feature in place.
    /// σ rewards features appearing often AND consistently — near 1.0 for universal features,
    /// near 0.0 for borderline-threshold features. Used for confidence weighting, not filtering.
    public static func computeStructuralScores(features: inout [ExtractedFeature]) {
        for i in features.indices {
            let df = features[i].docFrequency
            features[i].structuralScore = df * (1 - binaryEntropy(df))
        }
    }

    /// Return the features in the dominant (highest-weight) connected component (F* per §4.4).
    /// Isolated features — those with PMI ≤ 0 with all neighbors — form singleton components
    /// and are passed over when a larger coherent cluster exists.
    /// Returns an empty array when the graph has no components.
    public static func selectDominantComponent(graph: FeatureGraph) -> [ExtractedFeature] {
        guard let dominant = graph.components.first else { return [] }
        return dominant.map { graph.nodes[$0] }
    }

    // MARK: - Stage 5: Confidence

    /// Compute factoid confidence per §6.2.
    ///
    /// conf(F*) = mean_df(F*) × coherence_ratio(F*)
    ///
    /// mean_df(F*) = mean document frequency of selected features.
    /// coherence_ratio = |F*| / |V_thresh| — penalizes fragmented V_thresh.
    ///
    /// A cluster where all threshold-passing features cluster together scores conf = mean_df,
    /// while fragmented V_thresh (many isolated nodes) drives coherence_ratio toward 0.
    ///
    /// - Parameters:
    ///   - selected: F* — features from the dominant component.
    ///   - allThreshold: V_thresh — all features that passed the structural (recurrence) threshold.
    public static func computeConfidence(
        selected: [ExtractedFeature],
        allThreshold: [ExtractedFeature]
    ) -> Float32 {
        guard !selected.isEmpty, !allThreshold.isEmpty else { return 0 }
        let meanDf = selected.reduce(Float32(0)) { $0 + $1.docFrequency } / Float32(selected.count)
        let coherenceRatio = Float32(selected.count) / Float32(allThreshold.count)
        return meanDf * coherenceRatio
    }
}
