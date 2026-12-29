//! substrate-ml — Layer 3 of the substrate package layout.
//!
//! ML-flavored math primitives — learning, graph algorithms,
//! feature extraction. Consumed by several kits, not only reasoning-layer
//! code: NeuronKit, GeniusLocusKit, CognitionKit, and the CorpusKit
//! rust-providers crate each depend on it.

#![allow(clippy::needless_return)]
#![allow(clippy::too_many_arguments)]

pub mod anomaly;
pub mod cohesion_roster;
pub mod content_fingerprint;
pub mod apriori_mining;
pub mod association_rule_mining;
pub mod formal_concept_analysis;
pub mod concept_implications;
pub mod bradley_terry;
pub mod calibration;
pub mod community_detection;
pub mod composite_distance;
pub mod conflict_cue;
pub mod conflict_projection;
pub mod meeting_decision_extractor;
pub mod eigenvalue_centrality;
pub mod feature_extractors;
pub mod fft;
pub mod float_simhash;
pub mod info_theory;
pub mod lattice_distance;
pub mod moment_summary;
pub mod nmf;
pub mod ppmi;
// NMFDoubleFrobeniusSquared — the experimental f64/Frobenius² NMF variant
// (SUBSTRATEML_SPEC § 5.4b).
// PRODUCTION GATE: NOT for production use. Must pass substrate_math_performance
// benchmarking before any consumer wires to this. See the module header for the
// full gate contract and the motivation.
pub mod nmf_double_frobenius_squared;
pub mod random_walks;
pub mod sampling;
pub mod shingle_similarity;
pub mod temporal_compression;

// Cold-path, federation, and dreaming algorithms live in this crate.
pub mod action_outcome;
pub mod audit_log_fold;
pub mod decay;
pub mod dp_or_reduce;
pub mod pairing;
pub mod partial_state_recall;
pub mod row_attribute_view;
pub mod tier_contribution;
pub mod tier_query;
pub mod temporal_causality_fold;

// VizGraph telemetry constants — metric names for the five graph-analytic algorithms.
pub mod viz_graph_signals;

// deterministic one-sided Jacobi SVD.
// General math primitive for SubstrateML; consumed by CorpusKit's
// LsaProvider for LSA distributional embeddings. No platform SVD.
pub mod svd;

// Delta feature extraction per SUBSTRATEML_SPEC § 5.24.2.
pub mod delta_feature_extractor;

// Type-specific exponential decay weighting per SUBSTRATEML_SPEC § 5.24.1.
pub mod typed_decay_weighting;

// Core distillation scoring per SUBSTRATEML_SPEC § 5.24.3.
pub mod distillation_scorer;

// Five-stage cold-path distillation algorithm per SUBSTRATEML_SPEC § 5.24.4.
pub mod distillation_pipeline;

// The token-compaction transform and token-count estimator
// (SUBSTRATEML_SPEC § 5.30). Bit-identical output is required
// (token_compaction_conformance.rs).
pub mod token_compaction;

pub const VERSION: &str = "1.0.0-skeleton";
