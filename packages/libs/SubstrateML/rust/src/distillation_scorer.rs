// distillation_scorer.rs
//
// Core distillation scoring: SNR gate, structural (recurrence) threshold, PMI graph,
// dominant component selection, confidence score.
//
// Per SUBSTRATEML_SPEC § 5.24.3.
//
// Critical: binary_entropy and PMI both use f32::log2, NOT f32::ln.
// Must match the reference log2 bit-for-bit on the conformance vectors.
// f32::log2 is NOT guaranteed bit-identical across platforms: Rust delegates
// it to the platform libm, and IEEE 754 does not require log2 to be correctly
// rounded, so two libms may differ in the last bit for the same input.
// Cross-platform agreement rests on the platform-libm dependency recorded in
// src/sampling.rs (CONFORMANCE note, lines 21-30), where the FFT output is
// pinned by the harness-side CRC gate (0xeae5c063).
//
// This root is over 150 lines only because of its inline tests.

mod distillation_scorer_impl;
mod distillation_scorer_pmi_graph;
mod distillation_snr;
mod extracted_feature;
mod extracted_feature_impl;
mod feature_graph;

pub use distillation_snr::DistillationSNR;
pub use extracted_feature::ExtractedFeature;
pub use feature_graph::FeatureGraph;

// MARK: - Scorer

/// Deterministic distillation scoring over extracted feature clusters.
/// All methods are pure functions — no I/O, no state, no randomness.
/// Per SUBSTRATEML_SPEC § 5.24.3.
pub struct DistillationScorer;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_decay_weighting::DistillationFeatureType;

    // MARK: - binary_entropy

    #[test]
    fn binary_entropy_zero_returns_zero() {
        assert_eq!(DistillationScorer::binary_entropy(0.0), 0.0);
    }

    #[test]
    fn binary_entropy_one_returns_zero() {
        assert_eq!(DistillationScorer::binary_entropy(1.0), 0.0);
    }

    #[test]
    fn binary_entropy_half_returns_one() {
        // H(0.5) = -(0.5 · log₂(0.5)) × 2 = 1.0
        let h = DistillationScorer::binary_entropy(0.5);
        assert!((h - 1.0).abs() < 1e-5, "got {h}");
    }

    // MARK: - structural_threshold (τ_struct = 2 / M)

    #[test]
    fn structural_threshold_m3() {
        // 2/3 ≈ 0.667 — a feature recurring in ≥2 of 3 units passes.
        let tau = DistillationScorer::structural_threshold(3);
        let expected = 2.0_f32 / 3.0_f32;
        assert!((tau - expected).abs() < 1e-5, "got {tau}");
    }

    #[test]
    fn structural_threshold_m4() {
        // 2/4 = 0.5 — recurs in ≥2 of 4 units.
        let tau = DistillationScorer::structural_threshold(4);
        assert!((tau - 0.5_f32).abs() < 1e-5, "got {tau}");
    }

    #[test]
    fn structural_threshold_m5() {
        // 2/5 = 0.4 — recurs in ≥2 of 5 units.
        let tau = DistillationScorer::structural_threshold(5);
        assert!((tau - 0.4_f32).abs() < 1e-5, "got {tau}");
    }

    #[test]
    fn structural_threshold_m1_is_two() {
        // M=1 → τ=2.0: nothing recurs, a single un-chunked unit is not distillable.
        let tau = DistillationScorer::structural_threshold(1);
        assert!((tau - 2.0_f32).abs() < 1e-5, "got {tau}");
    }

    // MARK: - apply_structural_threshold

    #[test]
    fn apply_structural_threshold_splits_correctly() {
        let m = 5;
        let tau = DistillationScorer::structural_threshold(m); // 0.4
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity,   "A", 0.8), // passes
            ExtractedFeature::new(DistillationFeatureType::Relation, "B", 0.2), // fails (1 of 5)
            ExtractedFeature::new(DistillationFeatureType::Temporal, "C", 0.4), // passes (== τ, 2 of 5)
        ];
        let (passing, failing) = DistillationScorer::apply_structural_threshold(&features, m);
        assert_eq!(passing.len(), 2);
        assert_eq!(failing.len(), 1);
        assert!(passing.iter().all(|f| f.doc_frequency >= tau));
        assert!(failing.iter().all(|f| f.doc_frequency < tau));
    }

    // MARK: - compute_snr

    #[test]
    fn compute_snr_pure_structural_cluster_ready_to_distill() {
        // M=3, all 3 features appear in all 3 memories (df=1.0).
        // structuralSignal = Σ df = 3.0 (raw df, spec §1); episodicNoise = 0.
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity,   "A", 1.0),
            ExtractedFeature::new(DistillationFeatureType::Entity,   "B", 1.0),
            ExtractedFeature::new(DistillationFeatureType::Relation, "C", 1.0),
        ];
        let snr = DistillationScorer::compute_snr(&features, 3);
        assert!(snr.ready_to_distill);
        assert!(snr.snr >= 2.0);
        assert!(snr.structural_signal > 0.0);
        assert_eq!(snr.episodic_noise, 0.0);
    }

    #[test]
    fn compute_snr_all_noise_cluster_not_ready_to_distill() {
        // M=5, τ_struct = 2/5 = 0.4; all features at df=0.2 (each in 1 of 5
        // memories), below threshold → no structural signal, all episodic.
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity,    "A", 0.2),
            ExtractedFeature::new(DistillationFeatureType::Temporal,  "B", 0.2),
            ExtractedFeature::new(DistillationFeatureType::Numerical, "C", 0.2),
        ];
        let snr = DistillationScorer::compute_snr(&features, 5);
        assert!(!snr.ready_to_distill);
        assert!(snr.snr < 2.0);
        assert_eq!(snr.structural_signal, 0.0);
        assert!(snr.episodic_noise > 0.0);
    }

    #[test]
    fn compute_snr_raw_df_value_conformance() {
        // Pins SNR to RAW df on BOTH terms (spec §1).
        // M=4 → τ_struct = 2/4 = 0.5. Structural {1.0, 0.75, 0.5} → Σ = 2.25;
        // episodic {0.25, 0.25} → Σ = 0.5; snr = 2.25 / 0.5 = 4.5.
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "a", 1.0),
            ExtractedFeature::new(DistillationFeatureType::Entity, "b", 0.75),
            ExtractedFeature::new(DistillationFeatureType::Entity, "c", 0.5),
            ExtractedFeature::new(DistillationFeatureType::Entity, "d", 0.25),
            ExtractedFeature::new(DistillationFeatureType::Entity, "e", 0.25),
        ];
        let snr = DistillationScorer::compute_snr(&features, 4);
        assert_eq!(snr.structural_signal, 2.25);
        assert_eq!(snr.episodic_noise, 0.5);
        assert_eq!(snr.snr, 4.5);
        assert!(snr.ready_to_distill);
    }

    // MARK: - compute_structural_scores

    #[test]
    fn compute_structural_scores_sets_score_on_features() {
        // σ(1.0) = 1.0 × (1 − H(1.0)) = 1.0 × 1.0 = 1.0
        let mut features = vec![ExtractedFeature::new(DistillationFeatureType::Entity, "A", 1.0)];
        DistillationScorer::compute_structural_scores(&mut features);
        assert!((features[0].structural_score - 1.0).abs() < 1e-5, "got {}", features[0].structural_score);
    }

    #[test]
    fn compute_structural_scores_half_df_low_score() {
        // σ(0.5) = 0.5 × (1 − H(0.5)) = 0.5 × (1 − 1.0) = 0.0
        let mut features = vec![ExtractedFeature::new(DistillationFeatureType::Entity, "A", 0.5)];
        DistillationScorer::compute_structural_scores(&mut features);
        assert!((features[0].structural_score - 0.0).abs() < 1e-5, "got {}", features[0].structural_score);
    }

    // MARK: - build_pmi_graph

    #[test]
    fn build_pmi_graph_edge_exists_when_co_occurrence_above_chance() {
        // M=4; features A and B both appear in memories {0,1,2}
        // p(A) = p(B) = 3/4, p(A∧B) = 3/4
        // PMI = log₂(0.75 / (0.75 × 0.75)) = log₂(4/3) > 0 → edge exists
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "A", 0.75),
            ExtractedFeature::new(DistillationFeatureType::Entity, "B", 0.75),
        ];
        let incidence: Vec<Vec<bool>> = vec![
            vec![true,  true ],
            vec![true,  true ],
            vec![true,  true ],
            vec![false, false],
        ];
        let graph = DistillationScorer::build_pmi_graph(&features, &incidence, 4);
        assert!(graph.pmi_matrix[0][1] > 0.0, "expected positive PMI, got {}", graph.pmi_matrix[0][1]);
        assert_eq!(graph.components.len(), 1);
    }

    #[test]
    fn build_pmi_graph_no_edge_when_independent() {
        // M=4; feature A in memories {0,1}, feature B in memories {2,3}
        // p(A∧B) = 0 → PMI = -infinity → no edge
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "A", 0.5),
            ExtractedFeature::new(DistillationFeatureType::Entity, "B", 0.5),
        ];
        let incidence: Vec<Vec<bool>> = vec![
            vec![true,  false],
            vec![true,  false],
            vec![false, true ],
            vec![false, true ],
        ];
        let graph = DistillationScorer::build_pmi_graph(&features, &incidence, 4);
        assert!(graph.pmi_matrix[0][1] <= 0.0, "expected non-positive PMI, got {}", graph.pmi_matrix[0][1]);
        assert_eq!(graph.components.len(), 2);
    }

    // MARK: - select_dominant_component

    #[test]
    fn select_dominant_component_returns_highest_weight_component() {
        // Two components: {0} weight=0.25, {1,2} weight=1.5 (dominant)
        // Feature 0 never co-occurs with 1 or 2; features 1 and 2 always co-occur.
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "low",   0.25),
            ExtractedFeature::new(DistillationFeatureType::Entity, "highA", 0.75),
            ExtractedFeature::new(DistillationFeatureType::Entity, "highB", 0.75),
        ];
        let incidence: Vec<Vec<bool>> = vec![
            vec![false, true,  true ],
            vec![false, true,  true ],
            vec![false, true,  true ],
            vec![true,  false, false],
        ];
        let graph = DistillationScorer::build_pmi_graph(&features, &incidence, 4);
        let dominant = DistillationScorer::select_dominant_component(&graph);
        assert_eq!(dominant.len(), 2);
        assert!(dominant.iter().all(|f| (f.doc_frequency - 0.75).abs() < 1e-5));
    }

    // MARK: - compute_confidence

    #[test]
    fn compute_confidence_full_coherence_returns_one() {
        // All threshold features are selected: mean_df=1.0, coherence_ratio=1.0 → conf=1.0
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "A", 1.0),
            ExtractedFeature::new(DistillationFeatureType::Entity, "B", 1.0),
        ];
        let confidence = DistillationScorer::compute_confidence(&features, &features);
        assert!((confidence - 1.0).abs() < 1e-5, "got {confidence}");
    }

    #[test]
    fn compute_confidence_partial_coherence_penalized_by_ratio() {
        // 2 selected out of 4 threshold features; mean_df=0.8
        // conf = 0.8 × (2/4) = 0.4
        let all_threshold: Vec<ExtractedFeature> = (0..4)
            .map(|i| ExtractedFeature::new(DistillationFeatureType::Entity, format!("{i}"), 0.8))
            .collect();
        let selected: Vec<ExtractedFeature> = all_threshold.iter().take(2).cloned().collect();
        let confidence = DistillationScorer::compute_confidence(&selected, &all_threshold);
        assert!((confidence - 0.4).abs() < 1e-5, "got {confidence}");
    }

    #[test]
    fn compute_confidence_empty_selected_returns_zero() {
        let all_threshold = vec![ExtractedFeature::new(DistillationFeatureType::Entity, "A", 1.0)];
        let confidence = DistillationScorer::compute_confidence(&[], &all_threshold);
        assert_eq!(confidence, 0.0);
    }

    // MARK: - build_pmi_graph dimension guard

    #[test]
    fn build_pmi_graph_malformed_matrix_too_few_rows_returns_empty() {
        // Caller claims m=3 but supplies only 1 row — the guard must catch this
        // and return an empty FeatureGraph rather than panic on out-of-bounds
        // indexing. Covers inconsistently-shaped input from future callers.
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "A", 1.0),
            ExtractedFeature::new(DistillationFeatureType::Entity, "B", 1.0),
        ];
        // Supply only 1 row but claim m=3.
        let incidence = vec![vec![true, false]]; // 1 row × 2 cols
        let graph = DistillationScorer::build_pmi_graph(&features, &incidence, 3);
        assert!(graph.nodes.len() == features.len(),
            "nodes should equal threshold_features even on malformed input");
        assert!(graph.pmi_matrix.is_empty(), "pmi_matrix must be empty for malformed input");
        assert!(graph.components.is_empty(), "components must be empty for malformed input");
    }

    #[test]
    fn build_pmi_graph_malformed_matrix_row_too_short_returns_empty() {
        // Caller claims n=2 features but one row has only 1 column — the guard
        // must catch this and return an empty FeatureGraph.
        let features = vec![
            ExtractedFeature::new(DistillationFeatureType::Entity, "A", 1.0),
            ExtractedFeature::new(DistillationFeatureType::Entity, "B", 1.0),
        ];
        let incidence = vec![
            vec![true, false], // row 0: 2 cols — ok
            vec![true],        // row 1: 1 col — short!
        ];
        let graph = DistillationScorer::build_pmi_graph(&features, &incidence, 2);
        assert!(graph.pmi_matrix.is_empty(), "pmi_matrix must be empty for short-row input");
    }
}
