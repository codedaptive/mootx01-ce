//! CognitionKit: the behaviour-recipe layer of the MOOTx01 substrate.
//!
//! CognitionKit implements no algorithms itself. Recipes SEQUENCE NeuronKit
//! reasoning and GeniusLocusKit verbs. The crate has two layers.
//!
//! 1. **Decision cores and estate-driven recipes**, gated against shared
//!    fixtures: the capability set and gate (`capability`), the error model
//!    (`error`), the catalog and descriptor self-discovery surface (`catalog`),
//!    the migration ranking decision core (`migration_ranking`), and the
//!    estate-driven bodies (`grounded_synthesis`, `migration_orchestration`,
//!    `migration_live`). `migration_live` provides `run_migration_benchmark_sqlite`,
//!    a production entry point over a durable WAL-mode `SqliteDrawerStore`-backed
//!    `EstateCoordinator`. Tests CK-SQLITE-1..3 cover the end-to-end path and the
//!    primitive-decode reopen round trip.
//!
//! 2. **Reasoning lenses** (`*_recipe` modules): named behaviours that sequence
//!    gated SubstrateML math into estate-level reasoning (Keystones,
//!    LatentThemes, TrustLens, Drift, Contradiction, Constellation,
//!    ThemeWeather, FeelsLike, TunnelSuccessor, EstateDivergence, Anticipate,
//!    MindOverlap, Bias, FreeAssociation, AssociationRules, AprioriRules,
//!    FormalConcepts, Moment, Rhythm, Precedence, Complexity, ExploratoryRecall).
//!    Each lens recipe has a catalog descriptor (SPEC C-7).
//!
//! Determinism: `migration_orchestration` is a pure function of its inputs; its
//! telemetry timestamp is the caller's `now` (epoch milliseconds) divided by 1000.
//! The live path (`migration_live::run_migration_benchmark_sqlite`) reads mutable
//! estate state through `EstateCoordinator` and reads no wall clock. Lens
//! recipes are read-only, and no unordered iteration reaches output.
//!
//! Conformance: a module's `tests` submodule (`<module>/tests.rs`) repeats, by value,
//! the shared fixture cases in `Tests/CognitionKitTests/Fixtures/` that cover it;
//! `match_span_hit_tests.rs` is the one crate-root test file.
//!
//! Over 150 lines: this file holds only the module declarations and re-exports
//! that make up the crate's single public surface.

pub mod anticipate_recipe;
// distilled_recall: DistilledRecallInput, DistilledRecallOutput, DistilledMatch,
// and the run_distilled_recall recipe. Exact-search geometry over originals, with
// the hydration selector pinned to `distilled`. Every row renders inline via
// ContextDistillLib at read time. Each match carries token_count and
// original_token_count, which the ARIA surface sums over the rows it emits.
pub mod distilled_recall;
// distilled_savings: DistilledSavings, DistilledSkim, and the
// measure_distilled_savings factory. The ARIA v2 surface applies it to the rows it
// emits, using the per-match counts that run_distilled_recall carries.
pub mod distilled_savings;
pub mod association_rules_recipe;
pub mod exploratory_recall_recipe;
pub mod bias_recipe;
pub mod capability;
pub mod catalog;
pub mod constellation_recipe;
pub mod contradiction_recipe;
pub mod drift_recipe;
pub mod error;
pub mod estate_divergence_recipe;
pub mod feels_like_recipe;
pub mod formal_concepts_recipe;
pub mod free_association_recipe;
pub mod grounded_synthesis;
pub mod keystones_recipe;
pub mod latent_themes_recipe;
pub mod complexity_recipe;
pub mod composed_recall;
// Dataset lens entry points take plain column-value arrays from the tool layer, not
// estate handles. The library takes no PersistenceKit dependency. Callers feed
// values from DatasetStore.
pub mod dataset_complexity;
pub mod dataset_associations;
pub mod dataset_cohesion;
pub mod migration_live;
pub mod migration_orchestration;
pub mod migration_ranking;
pub mod mind_overlap_recipe;
pub mod moment_recipe;
pub mod precedence_recipe;
pub mod connected_recall;
mod room_divergence;
mod room_resolution;
#[cfg(test)]
mod match_span_hit_tests;
pub mod scoped_recall;
pub mod precise_recall;
pub mod rhythm_recipe;
pub mod session_hybrid_fusion;
pub mod shaped_recall;
pub mod transcript_recall;
pub mod similar_recall;
pub mod theme_weather_recipe;
pub mod trust_lens_recipe;
pub mod tunnel_successor_recipe;
mod try_run_estate_divergence;

pub use anticipate_recipe::run_anticipate;
pub use distilled_recall::{
    classify_distilled_discrimination, run_distilled_recall, run_distilled_recall_with_compression, DistilledDiscriminationLevel,
    DistilledMatch, DistilledRecallInput, DistilledRecallOutput,
};
pub use distilled_savings::{
    distilled_savings_text, measure_distilled_savings, DistilledSavings, DistilledSkim, ESTIMATOR_NAME,
};
pub use association_rules_recipe::{
    run_apriori_rules, run_association_rules, AprioriRulesOutput, AssociationRuleResult,
    AssociationRulesOutput,
};
pub use bias_recipe::{run_bias, BiasReport};
pub use capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
pub use catalog::{recipe_catalog, recipe_descriptor, recipe_names, RecipeDescriptor};
pub use constellation_recipe::run_constellation;
pub use contradiction_recipe::{run_contradiction, ContradictionOutput};
pub use drift_recipe::{run_drift, DriftOutput};
pub use error::{AnchorNotInRecalledSetError, DistilledRecallError, RecipeError, RecipeRunError, SubstrateError};
pub use estate_divergence_recipe::EstateDivergence;
pub use try_run_estate_divergence::try_run_estate_divergence;
pub use feels_like_recipe::{run_partial_cue_recall, CueMatch, CueMode};
pub use formal_concepts_recipe::{
    run_formal_concepts, run_formal_concepts_receipt, FormalConceptResult,
    FormalConceptsOutput, FormalConceptsReceipt,
};
pub use exploratory_recall_recipe::{run_exploratory_recall, ExploratoryRecallOutput, ExploratoryResult};
pub use free_association_recipe::{run_free_association, Association};
pub use grounded_synthesis::{
    run_grounded_synthesis, run_grounded_synthesis_with_provenance_gate,
    run_grounded_synthesis_with_provenance_gate_and_scoring, GroundedOutput,
};
pub use keystones_recipe::run_keystones;
pub use latent_themes_recipe::run_latent_themes;
pub use migration_live::{
    confirm_migration_discard, confirm_migration_promotion, confirm_migration_promotion_by_id,
    LiveRecipeSubstrate, MigrationDiscardOutcome, MigrationDiscardStatus,
    run_migration_benchmark_sqlite,
};
pub use migration_orchestration::{
    disqualification_reason, run_migration_benchmark, BenchmarkOutcome, CoreReport, CorpusEntry,
    OriginEntry, PlanInput, PlanResultCore, RecipeSubstrate,
};
pub use migration_ranking::{
    first_duplicate, lost_concepts, partition_origin, rank, DisqualifiedCore, PlanOutcome,
    RankedPlan, RankingResult,
};
pub use complexity_recipe::{run_complexity, ComplexityOutput, ComplexityResult};
pub use dataset_complexity::{run_dataset_column_entropy, ColumnEntropyOutput};
pub use dataset_associations::{run_dataset_associations, DatasetAssociationsOutput};
pub use dataset_cohesion::{
    run_dataset_cohesion, DatasetCohesionOutput, DatasetColumnValue, RowAnomalyScore, SCAN_CAP,
};
pub use mind_overlap_recipe::{run_mind_overlap, MindOverlap};
pub mod temporal_recall;
pub use temporal_recall::{run as run_temporal_recall, TemporalGrab, TemporalMatch, TemporalRecallOutcome, TemporalWindowMode, TEMPORAL_DEFAULT_POOL, TEMPORAL_MAX_PAD_DAYS, TEMPORAL_RERANK_CAP};
pub use precise_recall::{run as run_precise_recall, PreciseMatch, DEFAULT_POOL as PRECISE_DEFAULT_POOL};
pub use moment_recipe::{run_moment, MomentOutput};
pub use precedence_recipe::{run_precedence, PrecedenceOutput};
pub use rhythm_recipe::{run_rhythm, RhythmOutput};
pub use shaped_recall::{run as run_shaped_recall, ShapedRecallOutput};
pub use transcript_recall::{run as run_transcript_recall, TranscriptRecallOutput, TRANSCRIPT_HEAD, TRANSCRIPT_POOL, TRANSCRIPT_RRF_K, TRANSCRIPT_SPANS};
pub use similar_recall::{run as run_similar_recall, SimilarRecallOutput};
pub use theme_weather_recipe::run_theme_weather;
pub use trust_lens_recipe::{run_trust_grounded_synthesis, TrustGroundedOutput};
pub use tunnel_successor_recipe::{run_tunnel_successor, Successor};
pub mod walk_recall;
pub use walk_recall::{run as run_walk_recall, WalkRecallOutcome, WalkStage,
    STAGE1_POOL, STAGE1_PRESET, STAGE2_COMPOSITION, STOP_THRESHOLD,
    is_confident as walk_recall_is_confident};
