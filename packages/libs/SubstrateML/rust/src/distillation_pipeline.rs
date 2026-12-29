// distillation_pipeline.rs
//
// Full five-stage cold-path distillation algorithm.
//
// Per SUBSTRATEML_SPEC § 5.24.4.
//
// Stage 1: Build feature incidence matrix from extract_features.
// Stage 2: Apply typed decay weighting (if timestamps), compute SNR gate
//          (skipped under intra_item), apply structural (recurrence) threshold.
// Stage 2.5: DeltaFeatureExtractor pass on failing features; rescue
//             CONVERGENT sequences.
// Stage 3: Build PMI coherence graph, select dominant component (F*).
// Stage 4: Compute structural scores on F*.
// Stage 5: Compute confidence, optionally render complete source-ordered text,
//          compute feature_fingerprint.
//
// Critical: f32::log2 is used in DistillationScorer (not f32::ln) to keep conformance bit-identical.
// Critical: FEATURE_SIM_HASH_SEED = 0x44495354494C4C41 — "DISTILLA" in ASCII.
//           Changing this invalidates all stored distillation fingerprints.
//
// This root is over 150 lines only because of its inline tests.

mod distillation_input;
mod distillation_input_impl;
mod distillation_output;
mod distillation_output_impl;
mod distillation_pipeline_default_extractor;
mod distillation_pipeline_feature_hash;
mod distillation_pipeline_impl;
mod feature_extractor;

pub use distillation_input::DistillationInput;
pub use distillation_output::DistillationOutput;
pub use feature_extractor::FeatureExtractor;

#[cfg(test)]
use context_distill_lib::complete_content::ReferenceExpansionLimits;
#[cfg(test)]
use substrate_types::fingerprint256::Fingerprint256;

#[cfg(test)]
use crate::delta_feature_extractor::DeltaType;
#[cfg(test)]
use crate::distillation_scorer::ExtractedFeature;
#[cfg(test)]
use crate::typed_decay_weighting::DistillationFeatureType;

// MARK: - DistillationPipeline

/// The five-stage cold-path distillation pipeline.
///
/// Pure function — no I/O, no state. Feature extraction is injected via
/// FeatureExtractor so callers supply the LatticeLib HMM tagger (NeuronKit
/// `hmm_feature_extractor`) or a test stub (`DistillationPipeline::default_extractor`).
pub struct DistillationPipeline;

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    // MARK: - FEATURE_SIM_HASH_SEED

    #[test]
    fn feature_sim_hash_seed_is_distilla_ascii() {
        // "DISTILLA" big-endian ASCII → 0x44495354494C4C41
        assert_eq!(DistillationPipeline::FEATURE_SIM_HASH_SEED, 0x44495354494C4C41u64);
    }

    // MARK: - feature_hash

    #[test]
    fn feature_hash_empty_string_is_deterministic() {
        let a = DistillationPipeline::feature_hash("");
        let b = DistillationPipeline::feature_hash("");
        assert_eq!(a, b);
    }

    #[test]
    fn feature_hash_distinct_inputs_produce_distinct_fingerprints() {
        let h1 = DistillationPipeline::feature_hash("Alice");
        let h2 = DistillationPipeline::feature_hash("Bob");
        assert_ne!(h1, h2);
    }

    #[test]
    fn feature_hash_same_input_returns_same_fingerprint() {
        let a = DistillationPipeline::feature_hash("Marie Curie");
        let b = DistillationPipeline::feature_hash("Marie Curie");
        assert_eq!(a, b);
    }

    #[test]
    fn feature_hash_provenance_is_deterministic() {
        // Conformance gate: featureHash("provenance") must be deterministic
        let a = DistillationPipeline::feature_hash("provenance");
        let b = DistillationPipeline::feature_hash("provenance");
        assert_eq!(a, b);
        // Non-zero
        assert_ne!(a, Fingerprint256::ZERO);
    }

    // MARK: - query_fingerprint

    #[test]
    fn query_fingerprint_is_deterministic_for_content_with_entities() {
        let query = "Research by Alice at CERN on particle physics";
        let fp1 = DistillationPipeline::query_fingerprint(query, DistillationPipeline::default_extractor);
        let fp2 = DistillationPipeline::query_fingerprint(query, DistillationPipeline::default_extractor);
        assert_eq!(fp1, fp2);
        assert_ne!(fp1, Fingerprint256::ZERO);
    }

    #[test]
    fn query_fingerprint_deterministic_on_identical_text() {
        let query = "Marie Curie discovered Radium in Paris";
        let fp1 = DistillationPipeline::query_fingerprint(query, DistillationPipeline::default_extractor);
        let fp2 = DistillationPipeline::query_fingerprint(query, DistillationPipeline::default_extractor);
        assert_eq!(fp1, fp2);
    }

    /// The bounds the product's default settings give; the engine takes the
    /// caller's limits, so tests state them.
    fn test_limits() -> ReferenceExpansionLimits {
        ReferenceExpansionLimits::new(8_388_608, 64)
    }

    // MARK: - Full pipeline run

    // Five-memory cluster: Alice+CERN in 4/5 memories (df=0.8 > τ=2/5), M4 has no features.
    // No sub-threshold features → episodic_noise=0 → SNR=∞. structural_signal and
    // episodic_noise use raw df (compute_snr).
    fn five_memory_cluster() -> DistillationInput {
        DistillationInput::new(
            vec![
                "Research by Alice at CERN on particle physics".to_string(),
                "The lab where Alice works is CERN facility".to_string(),
                "Studies conducted by Alice show CERN advances science".to_string(),
                "Data from CERN shows Alice leading breakthrough research".to_string(),
                "Maintenance was completed on schedule today".to_string(),
            ],
            None,
            "test-cluster-01",
            (0..5).map(|i| format!("src-{i}")).collect(),
        )
    }

    #[test]
    fn full_pipeline_on_five_memory_cluster_succeeds_with_conf_gt_0_6() {
        let input = five_memory_cluster();
        let output = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        assert!(output.succeeded, "pipeline should succeed; failure_reason={:?}", output.failure_reason);
        assert!(output.confidence > 0.6, "confidence should exceed 0.6, got {}", output.confidence);
        assert_ne!(output.feature_fingerprint, Fingerprint256::ZERO);
    }

    #[test]
    fn rendering_has_no_inline_metadata() {
        // SUBSTRATEML_SPEC § 5.24.4: no inline [DIST|...] header; every byte
        // of the rendering is payload.
        let input = five_memory_cluster();
        let output = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        assert!(output.succeeded, "pipeline should succeed; failure_reason={:?}", output.failure_reason);
        assert!(!output.distilled_text.starts_with("[DIST|"));
        assert!(!output.distilled_text.contains("conf="));
        assert!(!output.distilled_text.contains("snr="));
        assert!(output.distilled_text.contains("Alice"));
        assert!(output.distilled_text.contains("CERN"));
        assert!(!output.distilled_text.contains("  "));
        // Quality metadata still rides the generation-time fields (§5.2).
        assert!(output.confidence > 0.0);
        assert!(output.snr > 0.0);
    }

    #[test]
    fn rendering_preserves_source_order() {
        let mut input = five_memory_cluster();
        input.memory_contents.rotate_right(1);
        let output = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        assert!(output.succeeded);
        let text = &output.distilled_text;
        let core_idx = text.find("Alice").expect("core sentence must render");
        let tail_idx = text
            .find("Maintenance")
            .expect("tail sentence must render (rule 1: it compresses, it does not vanish)");
        assert!(tail_idx < core_idx, "source order must survive: {text}");
        assert_eq!(text, &input.memory_contents.join("\n"));
    }

    #[test]
    fn fingerprint_only_skips_rendering_without_changing_structural_results() {
        let input = five_memory_cluster();
        let rendered = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        let analysis = DistillationPipeline::run_with_rendering(&input, DistillationPipeline::default_extractor, false, None);
        assert!(!rendered.distilled_text.is_empty());
        assert!(analysis.distilled_text.is_empty());
        assert_eq!(analysis.feature_fingerprint, rendered.feature_fingerprint);
        assert_eq!(analysis.confidence, rendered.confidence);
        assert_eq!(analysis.snr, rendered.snr);
        assert_eq!(analysis.delta_type, rendered.delta_type);
        assert_eq!(analysis.uncertain, rendered.uncertain);
        assert_eq!(analysis.succeeded, rendered.succeeded);
        assert_eq!(analysis.failure_reason, rendered.failure_reason);
    }

    #[test]
    fn snr_gate_fails_for_disjoint_cluster() {
        let disjoint = DistillationInput::new(
            vec![
                "UniqueEntityAlpha was spotted near the mountains".to_string(),
                "UniqueEntityBeta appeared at the coastline".to_string(),
                "UniqueEntityGamma visited the valley".to_string(),
            ],
            None,
            "test-cluster-snr",
            vec!["s0".into(), "s1".into(), "s2".into()],
        );
        let output = DistillationPipeline::run(&disjoint, DistillationPipeline::default_extractor, false, test_limits());
        assert!(!output.succeeded, "disjoint cluster should fail SNR gate");
    }

    #[test]
    fn delta_pre_pass_rescues_convergent_feature() {
        // Design (M=10, τ_struct = 2/10 = 0.2):
        //   Structural (df=9/10=0.9 ≥ τ): cern, physics, research, lab, data, particle,
        //     matter, experiment (8 features). sigma per = 0.478, structural = 3.824.
        //   Failing (df < τ): status:pending(1/10=0.1), status:approved(1/10=0.1).
        //     Both are one-off under the structural (recurrence) threshold.
        //   Episodic noise = (1-0.1)+(1-0.1) = 1.8. SNR = 3.824/1.8 = 2.12 > 2.0 ✓
        //
        //   status key CONVERGENT trajectory [pending(M1)→approved(M2)]:
        //     terminal="status:approved", m=2, k=1, C=1/2=0.5 ≥ 0.5 → CONVERGENT.
        //     status:approved (df=0.1, one-off) is promoted to the passing set by
        //     the delta pre-pass. The terminal must be below τ_struct to need the
        //     rescue — at exactly one occurrence it is episodic by recurrence but
        //     structural by convergence.
        //
        // Note: the SNR gate sums raw df on both terms (see compute_snr).
        //
        // Pipe-delimited controlled extractor to keep feature sets precise.
        fn pipe_extractor(text: &str, feature_type: DistillationFeatureType) -> Vec<ExtractedFeature> {
            match feature_type {
                DistillationFeatureType::Entity => {
                    text.split('|')
                        .filter(|s| s.starts_with("E:"))
                        .map(|s| ExtractedFeature::new(DistillationFeatureType::Entity, s[2..].trim(), 0.0))
                        .collect()
                }
                DistillationFeatureType::Relation => {
                    text.split('|')
                        .filter(|s| s.starts_with("R:"))
                        .map(|s| ExtractedFeature::new(DistillationFeatureType::Relation, s[2..].trim(), 0.0))
                        .collect()
                }
                _ => vec![],
            }
        }

        // 8 structural ENT features in M0-M8 (9/10), status:pending in M1 only,
        // status:approved in M2 only (each one-off, df=0.1). M9 has no features.
        let ent = "E:cern|E:physics|E:research|E:lab|E:data|E:particle|E:matter|E:experiment";
        let memories = vec![
            ent.to_string(),
            format!("{ent}|R:status:pending"),
            format!("{ent}|R:status:approved"),
            ent.to_string(),
            ent.to_string(),
            ent.to_string(),
            ent.to_string(),
            ent.to_string(),
            ent.to_string(),
            "no features here".to_string(),
        ];

        let input = DistillationInput::new(
            memories,
            None,
            "test-cluster-delta",
            (0..10).map(|i| format!("src-{i}")).collect(),
        );
        let output = DistillationPipeline::run(&input, pipe_extractor, false, test_limits());
        assert!(output.succeeded, "delta pre-pass should rescue CONVERGENT feature; failure={:?}", output.failure_reason);
        assert_eq!(output.delta_type, Some(DeltaType::Convergent));
        assert_ne!(output.feature_fingerprint, Fingerprint256::ZERO);
    }

    #[test]
    fn failure_output_has_empty_distilled_text() {
        let input = DistillationInput::new(
            vec!["Hello".into(), "World".into(), "Foo".into()],
            None,
            "test-cluster-fail",
            vec!["s1".into(), "s2".into(), "s3".into()],
        );
        let output = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        assert!(!output.succeeded, "single-word memories should extract no features");
        assert!(output.distilled_text.is_empty());
        assert!(output.failure_reason.is_some());
        assert_eq!(output.confidence, 0.0);
    }

    #[test]
    fn empty_cluster_returns_failure() {
        let input = DistillationInput::new(vec![], None, "test-cluster-empty", vec![]);
        let output = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        assert!(!output.succeeded);
        assert!(output.failure_reason.is_some());
    }

    #[test]
    fn single_memory_cluster_does_not_panic() {
        let input = DistillationInput::new(
            vec!["Alice visited Paris last summer".into()],
            None,
            "test-cluster-single",
            vec!["s1".into()],
        );
        let output = DistillationPipeline::run(&input, DistillationPipeline::default_extractor, false, test_limits());
        if output.succeeded {
            assert!(output.confidence >= 0.4);
            assert!(!output.distilled_text.is_empty());
        } else {
            assert_eq!(output.confidence, 0.0);
        }
    }

    // MARK: - Intra-item distillation

    /// Controlled extractor: every word starting with "E:" is an ENT feature
    /// with value = stem-stand-in (the text after "E:") and display = the same.
    /// Words without the prefix are ignored. Lets a test place exact features in
    /// exact units so the intra-item selection is deterministic.
    fn marked_ent_extractor(text: &str, feature_type: DistillationFeatureType) -> Vec<ExtractedFeature> {
        if feature_type != DistillationFeatureType::Entity {
            return vec![];
        }
        text.split_whitespace()
            .filter(|w| w.starts_with("E:"))
            .map(|w| {
                let body = &w[2..];
                // value = stem-stand-in (before '/' if present), display = after '/'.
                if let Some(slash) = body.find('/') {
                    ExtractedFeature::new_with_display(
                        DistillationFeatureType::Entity,
                        &body[..slash],
                        0.0,
                        &body[slash + 1..],
                    )
                } else {
                    ExtractedFeature::new(DistillationFeatureType::Entity, body, 0.0)
                }
            })
            .collect()
    }

    // intra_item keeps ALL structural (recurring) features, not just the PMI
    // dominant component. The Falcon-style document: a spine entity recurs across
    // a minority of sentences alongside several co-recurring entities; the PMI
    // pruner would split them, intra-item keeps every recurring one.
    #[test]
    fn intra_item_keeps_all_passing_features() {
        // 4 sentences. database+tables recur (2/4 each), shadow recurs (2/4),
        // and migration recurs (2/4) — all ≥ τ_struct(4)=0.5. Each pair co-occurs
        // in different sentences, so PMI would fragment them into small
        // components; intra-item keeps them all.
        let input = DistillationInput::new(
            vec![
                "E:databas/database E:tabl/tables".to_string(),
                "E:databas/database E:shadow/shadow".to_string(),
                "E:tabl/tables E:migrat/migration".to_string(),
                "E:shadow/shadow E:migrat/migration".to_string(),
            ],
            None,
            "item-falcon",
            vec!["item-falcon".to_string()],
        );
        let output = DistillationPipeline::run(&input, marked_ent_extractor, true, test_limits());
        assert!(output.succeeded, "intra-item must succeed; failure={:?}", output.failure_reason);
        // All four recurring stems must appear in the prose as their display forms.
        for surface in ["database", "tables", "shadow", "migration"] {
            assert!(
                output.distilled_text.contains(surface),
                "prose must contain '{surface}'; got {}",
                output.distilled_text
            );
        }
    }

    // intra_item NEVER SNR-holds: a single sparse item whose SNR would fail the
    // cross-memory gate still distills under intra_item.
    #[test]
    fn intra_item_does_not_snr_hold() {
        // 3 sentences, each a distinct entity recurring only once (df=1/3 each)
        // plus one shared entity in 2 of 3 (df=2/3). Under cross-memory rules the
        // episodic tail would hold this; intra_item reduces it now.
        let input = DistillationInput::new(
            vec![
                "E:spine E:one".to_string(),
                "E:spine E:two".to_string(),
                "E:three E:four".to_string(),
            ],
            None,
            "item-sparse",
            vec!["item-sparse".to_string()],
        );
        let cross = DistillationPipeline::run(&input, marked_ent_extractor, false, test_limits());
        let intra = DistillationPipeline::run(&input, marked_ent_extractor, true, test_limits());
        // The cross-memory path may hold (SNR gate); the intra-item path must not
        // fail for SNR reasons — it produces from the recurring 'spine'.
        assert!(intra.succeeded, "intra-item must not SNR-hold; failure={:?}", intra.failure_reason);
        assert!(intra.distilled_text.contains("spine"));
        // Document the cross-memory behaviour for traceability: it does not crash
        // and is a well-formed output regardless of succeeded.
        let _ = cross.succeeded;
    }

    // Ubiquity re-add (cross-memory path): a feature present in ALL members has
    // PMI = 0 with every other feature and is dropped by the dominant-component
    // selector — the re-add restores it when df ≥ (M-1)/M.
    #[test]
    fn cross_memory_ubiquity_readd_restores_spine() {
        // M=4, no episodic tail (every feature recurs ≥ τ_struct=0.5 → SNR ready).
        // 'spine' in all 4 (df=1.0 ≥ (4-1)/4=0.75) but co-occurs with EVERYTHING,
        // so PMI(spine,*) = log₂(1) = 0 → no positive edges → isolated singleton
        // (component weight = its wdf = 1.0). alpha+beta co-occur in 3 of 4
        // (df=0.75 each → component weight 1.5 > 1.0) and are the DOMINANT
        // component; gamma+delta co-occur in 2 of 4 (weight 1.0). spine, dropped
        // by dominant-component selection, is restored by the ubiquity re-add.
        let input = DistillationInput::new(
            vec![
                "E:spine E:alpha E:beta E:gamma E:delta".to_string(),
                "E:spine E:alpha E:beta E:gamma E:delta".to_string(),
                "E:spine E:alpha E:beta".to_string(),
                "E:spine".to_string(),
            ],
            None,
            "cluster-ubiquity",
            (0..4).map(|i| format!("src-{i}")).collect(),
        );
        let output = DistillationPipeline::run(&input, marked_ent_extractor, false, test_limits());
        assert!(output.succeeded, "ubiquity cluster must succeed; failure={:?}", output.failure_reason);
        assert!(
            output.distilled_text.contains("spine"),
            "ubiquity re-add must restore the spine feature; got {}",
            output.distilled_text
        );
    }

    // Prose renders the display surface form, not the stemmed grouping value.
    /// The rendering is built from the item's SOURCE sentences (compacted),
    /// never from the feature bag — SUBSTRATEML_SPEC § 5.24.4.
    /// Features never render; sentences do, so surface forms survive by construction.
    #[test]
    fn rendering_is_source_derived_not_feature_bag() {
        let input = DistillationInput::new(
            vec![
                "E:migrat/migration".to_string(),
                "E:migrat/migrations".to_string(),
                "E:migrat/migrating".to_string(),
            ],
            None,
            "item-stem",
            vec!["item-stem".to_string()],
        );
        let output = DistillationPipeline::run(&input, marked_ent_extractor, true, test_limits());
        assert!(output.succeeded, "failure={:?}", output.failure_reason);
        // Each unit sentence survives verbatim-compacted into the rendering.
        assert!(
            output.distilled_text.contains("E:migrat/migration"),
            "rendering must carry the source unit; got {}",
            output.distilled_text
        );
    }
}
