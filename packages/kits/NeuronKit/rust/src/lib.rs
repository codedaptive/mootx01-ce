//! NeuronKit, the algorithms layer of the MOOTx01 substrate.
//!
//! Hosts the autonomic governor and dreaming/maintenance daemons,
//! reasoning functions (hybrid recall, MMR diversification,
//! ContextSynthesizer, branch benchmarking, Bradley-Terry tournament
//! scoring, SolverBandit, reduction), and reasoning lenses (MomentSignature,
//! Rhythm, Precedence, Complexity, Calibration, Distillation) that
//! surface gated SubstrateML and GeniusLocusKit primitives per
//! SPEC § 7.5, § 7.6, § 8. Per NEURONKIT_SPEC.md.
//!
//! `autonomic_governor` drives `dreaming_cycle` and `maintenance_cycle`,
//! with estate adapters binding their read/write seams. `hybrid_recall`,
//! `mmr_rank`, and `context_synthesizer` shape recall results;
//! `branch_ops` forwards COW branch verbs to GeniusLocusKit;
//! `benchmark_live` and `tournament_live` evaluate COW branches, while
//! `tournament` fits Bradley-Terry strengths. `solver_bandit`,
//! `reduction_signals`, and `reduction_composition` provide solver selection
//! and reduction. Lattice-anchor inference composes EideticLib's `lookup`;
//! the lens modules shape the gated math primitives into reasoning results.
//!
//! Association-rule mining and bounded formal concept analysis live
//! in SubstrateML, not this crate. Use
//! `substrate_ml::association_rule_mining` and
//! `substrate_ml::formal_concept_analysis` for those types.
//!
//! Per DESIGN_CONSTRAINTS.md C-1, this crate takes NO external
//! ML runtime dependencies. Pure Rust source plus the eidetic-lib
//! dependency, whose CC-BY-SA reference data stays on the
//! outside of the substrate's compliance boundary by the
//! mere-aggregation doctrine.
//
// Over 150 lines: crate docs, the module list and re-exports, and the inline tests,
// which stay here so their test IDs hold.

pub mod anomaly_scan;
pub mod anticipation;
pub mod autonomic_governor;
pub mod diffusion;
pub mod composition_grid;
pub mod query_date_window;
pub mod benchmark_live;
pub mod benchmark_scoring;
pub mod bias;
pub mod branch_ops;
pub mod calibration_lens;
pub mod complexity;
pub mod constellation;
pub mod context_synthesizer;
pub mod dreaming_cycle;
pub mod dreaming_decision;
pub mod dreaming_state_save_gate;
pub mod hnsw_graph_maintenance;
pub mod rem_cycle_table;
pub mod estate_dreaming_reader;
pub mod estate_dreaming_sink;
pub mod estate_maintenance_reader;
pub mod estate_maintenance_sink;
pub mod estate_manifest_policy_store;
pub mod estate_performance_health_duty;
pub mod distillation;
pub mod hmm_feature_extractor;
pub mod drift;
pub mod governor_topology_sink;
pub mod graph_centrality;
pub mod hybrid_recall;
pub mod keystones;
pub mod latent_themes;
pub mod lattice_anchor;
pub mod maintenance_cycle;
pub mod maintenance_decision;
pub mod mind_overlap;
pub mod mmr_rank;
pub mod moment_signature;
pub mod partial_recall;
pub mod preference_cap_records;
pub mod preference_fitter_records;
pub mod preference_producer;
pub mod precedence;
pub mod query_precision;
pub mod reduction_composition;
pub mod reduction_signals;
pub mod rhythm;
pub mod scenario_profile;
pub mod solver_bandit;
pub mod spreading_activation;
pub mod structure_graph;
pub mod theme_weather;
pub mod timing_derivation;
pub mod topology_analysis;
mod topology_projection;
pub mod tournament;
pub mod tournament_live;
mod infer_lattice_anchor;
mod infer_lattice_anchor_with_lookup;
mod linguistic_pipeline_mode;
mod recall_window_bound;
mod version;

pub use anomaly_scan::{anomalies, Anomaly};
pub use anticipation::{anticipate, ActionObservation, ActionPrediction};
pub use calibration_lens::{calibrate, CalibratedValue};
pub use complexity::{complexity, ComplexityResult};
pub use distillation::{distill_cluster, DistillationLensResult, InjectionDepth};
pub use hmm_feature_extractor::hmm_feature_extractor;
pub use benchmark_live::{benchmark as benchmark_branch, BenchmarkReport};
pub use benchmark_scoring::{score as benchmark_score, BenchmarkScore};
pub use bias::{learned_preference, representation_bias, CategoryBias, PreferenceStrength};
pub use constellation::{constellations, Constellation};
pub use context_synthesizer::{synthesize, ContextDocument, DrawerRowMeta};
pub use dreaming_cycle::{
    tunnel_key, DreamTunnelPair, DreamingCycleReport, DreamingDaemon, DreamingPolicy,
    DreamingPolicyStore, DreamingProposalSink, DreamingSubstrateReader, ExplicitDiaryRewardSource,
    InMemoryDreamingPolicyStore, ProposeFrameOut, RecallTraceItem, RecallTraceRewardSource,
    rem_alpha_reward_window_since, rem_alpha_reward_window_since_epoch_ms,
    rem_alpha_reward_window_since_ms, RewardSource, RewardSourceKind, TunnelLink,
};
pub use dreaming_state_save_gate::DreamingStateSaveGate;
pub use hnsw_graph_maintenance::{HNSWGraphMaintenance, InMemoryHNSWGraphMaintenance};
pub use dreaming_decision::{
    candidate_key, contrastive_confidence, decide as dreaming_decide, EmittedCandidate,
    Observation, Outcome as DreamingOutcome,
};
/// Production adapter that binds `DreamingSubstrateReader` to a live
/// `EstateCoordinator`.
pub use estate_dreaming_reader::EstateDreamingReader;
/// Production adapter that binds `DreamingProposalSink` to a live
/// `EstateCoordinator`.
pub use estate_dreaming_sink::EstateDreamingSink;
/// Production adapter that binds `MaintenanceSubstrateReader` to a live
/// `EstateCoordinator`.
pub use estate_maintenance_reader::EstateMaintenanceReader;
/// Production adapter that binds `MaintenanceProposalSink` to a live `EstateCoordinator`.
pub use estate_maintenance_sink::EstateMaintenanceSink;
/// Production adapter that binds `PerformanceHealthDuty` to a live `EstateCoordinator`
/// and emits the `neuronkit.perf_health.*` metrics.
pub use estate_performance_health_duty::EstatePerformanceHealthDuty;
pub use drift::{drift, DriftScore};
pub use hybrid_recall::{
    hybrid_recall, page_recall, rerank, shingle_similarity, shingles, DrawerRow, RecallFrameTuning,
    RecallPage,
};
pub use keystones::{keystones, Keystone};
pub use latent_themes::{latent_themes, LatentThemes, ThemeLoading};
pub use lattice_anchor::{
    AnchorConfidence, EnrichmentStatus, LatticeAnchorInference, LinguisticPipelineMode,
};
pub use maintenance_cycle::{
    InMemoryMaintenancePolicyStore, MaintenanceCycleReport, MaintenanceDaemon,
    MaintenanceDiaryEntry, MaintenancePolicy, MaintenancePolicyStore, MaintenanceProposalSink,
    MaintenanceScan, MaintenanceSubstrateReader, NodeInvariantRow,
    ProposeFrameOut as MaintenanceProposeFrameOut,
};
pub use maintenance_decision::{
    broken_tag, decide as maintenance_decide, AgedRow, AuditVerdict,
    Category as MaintenanceCategory, Decision as MaintenanceDecision, DriftRow,
    Inputs as MaintenanceInputs, Outcome as MaintenanceOutcome,
};
pub use mind_overlap::{dp_summary, summary_overlap};
pub use mmr_rank::{mmr_rank, mmr_select};
// The precise-reduction composition surface (Reduction + CompositionGrid).
// CognitionKit's PreciseRecall recipe and the ARIA moot_recall_precise dispatch consume these.
pub use composition_grid as composition_grid_mod;
pub use composition_grid::{named as named_composition, DEFAULT_NAME as DEFAULT_COMPOSITION};
pub use query_precision::{
    containment_satisfied, distinctive_tokens, has_distinctive_tokens, query_precision, word_tokens,
};
pub use reduction_composition::{
    assembly_expand, mmr_diversity_rerank, reduce, reduce_late, ReductionComposition,
    WeightedSignal, DEFAULT_SURVIVOR_MULTIPLE,
};
pub use reduction_signals::{
    reduction_score, reference_codes, ReductionCandidate, ReductionQuery, ReductionSignal,
};
pub use partial_recall::{
    partial_recall, FingerprintBlock, BLOCK_CHANNEL, BLOCK_CONCEPT, BLOCK_STRUCTURE, BLOCK_TEMPORAL,
};
pub use scenario_profile::ScenarioProfile;
pub use solver_bandit::{DreamingTriggerMode, SolverBandit};
pub use spreading_activation::{spreading_activation, Activation};
pub use theme_weather::{recency_weight, theme_weather, CategoryMomentum};
pub use moment_signature::{moment_signature, MomentSignatureResult, WindowRank};
pub use precedence::{precedence, AntecedentRank};
pub use rhythm::{rhythm, DominantPeriod};
pub use tournament::{bradley_terry, BradleyTerryScore, PairwiseOutcome, TournamentError};
pub use tournament_live::{
    rank_tournament, run_tournament, BranchScore, DisqualificationReason, DisqualifiedBranch,
    TournamentReport,
};
pub use infer_lattice_anchor::infer_lattice_anchor;
pub(crate) use infer_lattice_anchor_with_lookup::infer_lattice_anchor_with_lookup;
pub use linguistic_pipeline_mode::linguistic_pipeline_mode;
pub use version::VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_pinned() {
        assert_eq!(VERSION, "0.1.0");
    }

    #[test]
    fn rust_port_is_always_deterministic_reference() {
        assert_eq!(
            linguistic_pipeline_mode(),
            LinguisticPipelineMode::DeterministicReference
        );
    }

    #[test]
    fn nonsense_term_produces_qid_pending_via_000_sentinel() {
        // Pure gibberish only — a single real dictionary word resolves
        // through the FDC encoder, so the fixture must contain no real words.
        //
        // The FDC classifier's hierarchy mode never returns an empty
        // code for nonempty input: `FDCMatcher::encode_anchor` (LatticeLib)
        // falls back to the "000" Generalities/unclassified sentinel instead
        // of `None` whenever no signature overlap resolves a specific code.
        // Empty code is now reserved for genuinely empty/whitespace-only
        // input (see `encode_anchor`'s `text.trim().is_empty()` guard) —
        // NOT for unresolved-but-nonempty text. A "000" code never carries a
        // Q-ID (every code path that yields "000" returns `None` for the
        // concept Q-ID), so `infer_lattice_anchor`'s status derivation — which
        // branches on `code.is_empty()` before `wikidata_qid.is_none()` —
        // takes the non-empty-code branch and reports `QidPending`, not
        // `None`. `None` is reserved for the empty-code case only.
        let inference = infer_lattice_anchor("zxcvqwertyasdfgh qwertyzxcvb");
        assert_eq!(inference.code, "000");
        assert!(inference.wikidata_qid.is_none());
        assert_eq!(
            inference.enrichment_status_bits,
            EnrichmentStatus::QidPending.raw()
        );
    }

    #[test]
    fn realistic_content_produces_qid_completed_status() {
        // Production NEVER feeds the encoder a bare single noun — the FDC anchor
        // is computed over real captured content (drawer.content / frame.content),
        // which is always multi-token. A single token (e.g. "chemistry") maps to
        // one very common Q-ID present in ~111 code signatures, so every candidate
        // ties at the same Raw score and the tie-count guard
        // (MAX_TIED_WINNERS_FOR_CLASSIFICATION) correctly returns UNRESOLVED — a
        // confidently-wrong specific code is worse than the honest "000" sentinel.
        // Multi-token content carries several Q-IDs whose overlap DISCRIMINATES
        // one code, so a winner emerges and the anchor resolves with a Q-ID →
        // status = QidCompleted. This input resolves to FDC code "547" (organic
        // chemistry).
        let inference = infer_lattice_anchor("organic chemistry of carbon compounds and reactions");
        assert!(!inference.code.is_empty());
        assert!(inference.wikidata_qid.is_some());
        assert_eq!(
            inference.enrichment_status_bits,
            EnrichmentStatus::QidCompleted.raw()
        );
    }

    #[test]
    fn injected_qid_maps_to_qid_completed() {
        let inference = infer_lattice_anchor_with_lookup("any term", |_| eidetic_lib::Anchor {
            code: "004.42".to_string(),
            wikidata_qid: Some("Q21198".to_string()),
            confidence: 32,
            data_version: "test".to_string(),
        });
        assert_eq!(inference.wikidata_qid.as_deref(), Some("Q21198"));
        assert_eq!(
            inference.enrichment_status_bits,
            EnrichmentStatus::QidCompleted.raw()
        );

        let empty = infer_lattice_anchor_with_lookup("any term", |_| eidetic_lib::Anchor {
            code: "".to_string(),
            wikidata_qid: Some("Q21198".to_string()),
            confidence: 0,
            data_version: "test".to_string(),
        });
        assert_eq!(empty.enrichment_status_bits, EnrichmentStatus::None.raw());
    }

    #[test]
    fn inference_carries_deterministic_reference_pipeline_mode() {
        let inference = infer_lattice_anchor("any term");
        assert_eq!(
            inference.pipeline_mode,
            LinguisticPipelineMode::DeterministicReference
        );
    }
}
