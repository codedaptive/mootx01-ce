// distillation_pipeline/distillation_pipeline_impl.rs
//
// Inherent impl of `DistillationPipeline`: the five-stage run. This file is over
// 150 lines because `run_with_rendering` is one 288-line function whose five
// stages share the incidence matrix and vocabulary, mirroring the Swift `run`.

use context_distill_lib::complete_content::{CompleteContentReducer, ReferenceExpansionLimits};
use substrate_types::fingerprint256::Fingerprint256;

use crate::delta_feature_extractor::{DeltaFeatureExtractor, DeltaType};
use crate::distillation_scorer::{DistillationScorer, ExtractedFeature};
use crate::typed_decay_weighting::{DistillationFeatureType, TypedDecayWeighting};

use super::{DistillationInput, DistillationOutput, DistillationPipeline, FeatureExtractor};

impl DistillationPipeline {
    // MARK: - run()

    /// Execute the five-stage distillation pipeline on a memory cluster.
    ///
    /// This function is intentionally long: the five stages share `per_memory_features`,
    /// `incidence`, and `vocab_*` state that cannot be extracted into helpers without
    /// expensive cloning. Each stage is clearly marked with a "── Stage N:" banner.
    ///
    /// - `input`: the reduction units (one item's sentences for intra-item
    ///   distillation), optional timestamps, source id, source IDs.
    /// - `extract_features`: feature extraction function (injected by caller).
    /// - `intra_item`: distill a SINGLE item from its own units (sentences) rather
    ///   than a cross-memory cluster. This turns off the pipeline's cross-memory
    ///   consensus machinery, which otherwise discards a single item's signal:
    ///   • SNR hold — a single item never grows, so the "wait for the cluster
    ///   to accumulate more members" hold does not apply; the item is reduced
    ///   now from whatever recurring structure it carries (confidence
    ///   annotates quality / injection depth rather than blocking).
    ///   • PMI dominant-component pruning — a single document is ONE coherent
    ///   thing, so EVERY recurring feature is its content. "Pick the single
    ///   shared theme across memories" splits the item and drops real content
    ///   (the Falcon doc lost database/tables/shadow to a non-dominant
    ///   component). Intra-item keeps all structural features.
    ///   Default false (caller passes `false`) preserves the cross-memory cluster
    ///   behaviour; Rust has no default params, so every call site passes the flag.
    ///
    /// Returns DistillationOutput with distilled_text, confidence, feature_fingerprint.
    pub fn run(
        input: &DistillationInput,
        extract_features: FeatureExtractor,
        intra_item: bool,
        render_limits: ReferenceExpansionLimits,
    ) -> DistillationOutput {
        Self::run_with_rendering(input, extract_features, intra_item, Some(render_limits))
    }

    /// Run structural analysis with optional complete-content rendering.
    /// `render_limits` is the caller's reference-expansion bounds: `Some` renders
    /// under those limits, `None` skips rendering and leaves all structural
    /// results unchanged. The engine holds no settings, so the caller supplies
    /// the limits (ContextDistillLib 3.0.0 reads none of its own).
    pub fn run_with_rendering(
        input: &DistillationInput,
        extract_features: FeatureExtractor,
        intra_item: bool,
        render_limits: Option<ReferenceExpansionLimits>,
    ) -> DistillationOutput {
        let m = input.m();
        if m == 0 {
            return DistillationOutput::failure(0.0, "Empty cluster");
        }

        // ── Stage 1: Feature extraction and incidence matrix ──────────────────

        // Collect extracted features per memory (all four feature types)
        const ALL_TYPES: [DistillationFeatureType; 4] = [
            DistillationFeatureType::Entity,
            DistillationFeatureType::Relation,
            DistillationFeatureType::Temporal,
            DistillationFeatureType::Numerical,
        ];
        let per_memory_features: Vec<Vec<ExtractedFeature>> = input.memory_contents.iter().map(|memory| {
            let mut features: Vec<ExtractedFeature> = Vec::new();
            for ft in ALL_TYPES {
                features.extend(extract_features(memory, ft));
            }
            features
        }).collect();

        // Build vocabulary in encounter order. The key is the stemmed `value`;
        // the first surface form seen for each stem is kept as the display form
        // for the factoid prose. Track type and display per entry.
        let mut vocab_order: Vec<String> = Vec::new();
        let mut vocab_index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut vocab_types: Vec<DistillationFeatureType> = Vec::new();
        let mut vocab_display: Vec<String> = Vec::new();

        for features in &per_memory_features {
            for feature in features {
                if !vocab_index.contains_key(&feature.value) {
                    let idx = vocab_order.len();
                    vocab_index.insert(feature.value.clone(), idx);
                    vocab_order.push(feature.value.clone());
                    vocab_types.push(feature.feature_type);
                    vocab_display.push(feature.display.clone());
                }
            }
        }

        let v = vocab_order.len();
        if v == 0 {
            return DistillationOutput::failure(0.0, "No features extracted from memories");
        }

        // Build incidence matrix: incidence[i][j] = true iff feature j appears in memory i
        let incidence: Vec<Vec<bool>> = (0..m).map(|i| {
            let present: std::collections::HashSet<&str> =
                per_memory_features[i].iter().map(|f| f.value.as_str()).collect();
            vocab_order.iter().map(|v| present.contains(v.as_str())).collect()
        }).collect();

        // ── Stage 2: Frequency scoring, SNR gate, structural (recurrence) threshold ──────────

        // Carry the display surface form so the factoid prose renders readable
        // words, not stems.
        let mut all_features: Vec<ExtractedFeature> = vocab_order.iter().enumerate().map(|(j, value)| {
            ExtractedFeature::new_with_display(
                vocab_types[j],
                value.as_str(),
                0.0,
                vocab_display[j].as_str(),
            )
        }).collect();

        if let Some(ref ts) = input.memory_timestamps {
            if ts.len() == m {
                // Weighted: type-specific decay
                let ref_time = ts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                for j in 0..v {
                    let presence_timestamps: Vec<f64> = (0..m)
                        .filter(|&i| incidence[i][j])
                        .map(|i| ts[i])
                        .collect();
                    let df = presence_timestamps.len() as f32 / m as f32;
                    let wdf = TypedDecayWeighting::weighted_doc_frequency(
                        vocab_types[j],
                        &presence_timestamps,
                        ts.as_slice(),
                        ref_time,
                        86_400.0,
                    );
                    all_features[j].doc_frequency = df;
                    all_features[j].weighted_doc_frequency = wdf;
                }
            } else {
                // Timestamp count mismatch — fall back to uniform
                Self::compute_uniform_frequencies(&mut all_features, &incidence, m, v);
            }
        } else {
            Self::compute_uniform_frequencies(&mut all_features, &incidence, m, v);
        }

        // SNR gate: check cluster quality before running full distillation.
        // Intra-item distillation never SNR-holds — a single item never grows,
        // so the "wait for the cluster to accumulate more members" hold does not
        // apply; the item is reduced now from whatever recurring structure it
        // carries (confidence annotates quality, it does not block).
        let snr_result = DistillationScorer::compute_snr(&all_features, m);
        if !intra_item && !snr_result.ready_to_distill {
            return DistillationOutput::failure(
                snr_result.snr,
                format!("SNR {:.4} < 2.0: cluster is episodically dense, not ready", snr_result.snr),
            );
        }

        // Apply the structural (recurrence) threshold: keep features that recur
        // across ≥2 of the item's units; the one-off tail is episodic.
        let (mut passing, failing) = DistillationScorer::apply_structural_threshold(&all_features, m);

        // ── Stage 2.5: Delta pre-pass ─────────────────────────────────────────
        //
        // For failing features, group by predicate key (part before ":" in value).
        // Analyze each key's value sequence across memories for convergence.
        // Promote CONVERGENT terminal values to the passing set.

        let mut delta_type_for_factoid: Option<DeltaType> = None;

        if !failing.is_empty() {
            // Build key → list of (memory_index, full_feature_value)
            let mut key_to_occurrences: std::collections::HashMap<String, Vec<(usize, String)>> =
                std::collections::HashMap::new();

            for (i, features) in per_memory_features.iter().enumerate() {
                for feature in features {
                    let key: String = if let Some(colon_pos) = feature.value.find(':') {
                        feature.value[..colon_pos].to_string()
                    } else {
                        feature.value.clone()
                    };
                    key_to_occurrences
                        .entry(key)
                        .or_default()
                        .push((i, feature.value.clone()));
                }
            }

            let failing_values: std::collections::HashSet<&str> =
                failing.iter().map(|f| f.value.as_str()).collect();

            for occurrences in key_to_occurrences.values() {
                // Skip keys with no failing features
                let has_failing = occurrences.iter().any(|(_, v)| failing_values.contains(v.as_str()));
                if !has_failing {
                    continue;
                }

                // Sort by memory index (chronological)
                let mut sorted = occurrences.clone();
                sorted.sort_by_key(|(idx, _)| *idx);

                // Build categorical sequence with timestamps or index proxies
                let cat_seq: Vec<(String, f64)> = if let Some(ref ts) = input.memory_timestamps {
                    if ts.len() == m {
                        sorted.iter().map(|(idx, val)| (val.clone(), ts[*idx])).collect()
                    } else {
                        sorted.iter().enumerate().map(|(pos, (_, val))| (val.clone(), pos as f64)).collect()
                    }
                } else {
                    // No timestamps: the occurrence rank within this key's sequence is the ordering proxy, standing in for seconds from epoch.
                    sorted.iter().enumerate().map(|(pos, (_, val))| (val.clone(), pos as f64)).collect()
                };

                // decay_lambda = 0.5: categorical default (REL/ENT) per SUBSTRATEML_SPEC § 5.24.2.
                let analysis = DeltaFeatureExtractor::analyze_categorical(&cat_seq, 0.5);

                if analysis.delta_type == DeltaType::Convergent {
                    let terminal = &analysis.terminal_value;
                    if failing_values.contains(terminal.as_str()) {
                        // Find the failing feature with this terminal value and promote it
                        if let Some(fail_idx) = failing.iter().position(|f| &f.value == terminal) {
                            let mut promoted = failing[fail_idx].clone();
                            promoted.weighted_doc_frequency = analysis.confidence;
                            if passing.is_empty() {
                                promoted.doc_frequency = 0.5;
                            }
                            passing.push(promoted);
                            if delta_type_for_factoid.is_none() {
                                delta_type_for_factoid = Some(analysis.delta_type.clone());
                            }
                        }
                    }
                }
            }
        }

        if passing.is_empty() {
            return DistillationOutput::failure(
                snr_result.snr,
                "No features survived threshold or delta pre-pass",
            );
        }

        // ── Stage 3: PMI coherence graph and dominant component ───────────────

        // Build incidence matrix restricted to passing features
        let passing_values: std::collections::HashSet<&str> =
            passing.iter().map(|f| f.value.as_str()).collect();
        let passing_indices: Vec<usize> = vocab_order.iter().enumerate()
            .filter_map(|(j, v)| if passing_values.contains(v.as_str()) { Some(j) } else { None })
            .collect();

        let restricted_incidence: Vec<Vec<bool>> = (0..m).map(|i| {
            passing_indices.iter().map(|&j| incidence[i][j]).collect()
        }).collect();

        let graph = DistillationScorer::build_pmi_graph(&passing, &restricted_incidence, m);
        let mut selected: Vec<ExtractedFeature> = if intra_item {
            // Intra-item: the item is ONE coherent thing — every recurring,
            // non-stopword feature is its content. Keep them all (the PMI graph
            // is the cross-memory "single shared theme" pruner and would split
            // the document and drop real content).
            passing.clone()
        } else {
            let mut sel = DistillationScorer::select_dominant_component(&graph);
            // Ubiquity inclusion: a feature present in (near) ALL members is the
            // spine — yet PMI isolates it. A feature in every member has
            // p(f∧x) = p(x), so PMI(f,x) = log₂(1) = 0 with EVERY other feature,
            // giving it no positive edges, so select_dominant_component drops it,
            // silently discarding the most central feature. Re-add any passing
            // feature in ≥ M-1 of the M members not already selected: core by
            // ubiquity, not frequent-but-independent noise.
            let ubiquity_threshold = (m - 1) as f32 / m as f32;
            let selected_values: std::collections::HashSet<&str> =
                sel.iter().map(|f| f.value.as_str()).collect();
            let mut to_add: Vec<ExtractedFeature> = passing.iter()
                .filter(|f| f.doc_frequency >= ubiquity_threshold
                    && !selected_values.contains(f.value.as_str()))
                .cloned()
                .collect();
            sel.append(&mut to_add);
            sel
        };

        if selected.is_empty() {
            return DistillationOutput::failure(
                snr_result.snr,
                "PMI graph produced no dominant component",
            );
        }

        // ── Stage 4: Structural scores ────────────────────────────────────────
        DistillationScorer::compute_structural_scores(&mut selected);

        // ── Stage 5: Confidence, content, fingerprint ─────────────────────────

        let confidence = DistillationScorer::compute_confidence(&selected, &passing);
        let uncertain = (0.4..0.7).contains(&confidence);

        // Preserve source order and unit boundaries independently of structural
        // selection. Invalid/reserved input fails unchanged, never to a skim.
        let distilled_text = if let Some(limits) = render_limits {
            let source = input.memory_contents.join("\n");
            CompleteContentReducer::distill(
                &source, limits, context_distill_lib::digest::estimate_tokens,
            ).map(|result| result.text).unwrap_or(source)
        } else {
            String::new()
        };

        // Feature fingerprint: OR-reduce of feature_hash for each selected feature
        let fingerprint = selected.iter().fold(Fingerprint256::ZERO, |acc, feature| {
            acc.zip4(&Self::feature_hash(&feature.value), |a, b| a | b)
        });

        DistillationOutput {
            distilled_text,
            confidence,
            uncertain,
            snr: snr_result.snr,
            delta_type: delta_type_for_factoid,
            succeeded: confidence >= 0.4,
            failure_reason: if confidence < 0.4 {
                Some(format!("Confidence {confidence:.4} below 0.4 threshold"))
            } else {
                None
            },
            feature_fingerprint: fingerprint,
        }
    }

    // MARK: - Private helpers

    /// Compute uniform (non-weighted) document frequencies for all features.
    fn compute_uniform_frequencies(
        all_features: &mut [ExtractedFeature],
        incidence: &[Vec<bool>],
        m: usize,
        v: usize,
    ) {
        for j in 0..v {
            let count = (0..m).filter(|&i| incidence[i][j]).count() as f32;
            let df = count / m as f32;
            all_features[j].doc_frequency = df;
            all_features[j].weighted_doc_frequency = df;
        }
    }
}
