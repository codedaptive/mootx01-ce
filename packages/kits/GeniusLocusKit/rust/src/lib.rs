// lib.rs — GeniusLocusKit crate root.
// Over 150 lines: a crate root's module declarations and re-exports cannot leave it.
//
// The crate's surface, by area:
//   EstateHandle value type, EstateCoordinator (open / close / list /
//     per-handle access), and the lattice-scoped read fan-out across open
//     estates.
//   Unified nine-verb surface and frames, against AriaLexiconLib.
//   Unified audit log, projection, and recovery folding events from the
//     LocusKit and CorpusKit storage tiers.
//   Standing-signal scheduler (single-serial-dispatch lane through QueueKit).
//   Six v1 standing signals and default registration.
//   Matrix tier: F, C, O, T family, calibration curves, NMF latent factors,
//     selectable in-memory or snapshotted persistence.
//   Training daemon: manifest-set transition-count threshold gate, enrichment
//     pipeline that folds the post-watermark audit-log tail into the matrix
//     tier, and the daemon engine that composes the two with a held watermark.
//   SubstrateNodeTopologyProvider adapter (String↔UUID bridge over LocusKit
//     NodeStore, auto-registered on estate open).
//
// Conformance gate: the lattice-overlap routing, the verb / frame /
// acceptance enumeration, the unified audit log's content-hash shape,
// the scheduler, the six standing signals, the matrix tier, the
// training daemon, and the dormant-surfaces estate reads are checked
// against shared inputs and expected outputs in `tests/parity.rs`,
// `tests/verb_parity.rs`, `tests/audit_parity.rs`,
// `tests/scheduler_parity.rs`, `tests/standing_signals_parity.rs`,
// `tests/matrix_parity.rs`, `tests/training_parity.rs`, and
// `tests/dormant_surfaces.rs`. Each primitive must match bit-for-bit
// across ports, per `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md`
// §15 and the SubstrateLib pattern.

#![deny(rust_2018_idioms)]
#![deny(unused_must_use)]

pub mod audit;
pub mod brain;
pub mod derivations;
pub mod lattice_suggestion_adapter;
pub mod lattice_scoring;
pub mod runtime_lattice_scorer;
pub use brain::fact_extraction_duty::FactExtractionBatchResult;
pub use brain::foreground_gate::ForegroundGate;
pub use brain::foreground_ticket::ForegroundTicket;

// distillation_converter.rs: the product's one choice of read-time converter.
mod distillation_converter;
pub use distillation_converter::DISTILLATION_CONVERTER;
// packager.rs — GLKResultsPackager. Post-recall, pre-presentation packager:
// gate signals, confidence levels, cliff cutoff, and the packed result type
// consumed by the ARIA boundary.
pub mod packager;
// dataset_signatures.rs — layered dataset signatures.
// Tier-1 table SHA-256 + tier-2 per-column SHA-256 fingerprints computed from
// schema + sampled content.
pub mod dataset_signatures;
pub mod estate_catalog;
// Fact vectors (ADR fact-anchored candidate recall, Decision 1): a kg-fact's
// two span-store vectors and the five fact reads over them.
pub mod fact_vectors;
pub use fact_vectors::{
    FactHalf, FactLexicalMatch, FactMemoryMatch, FactProbe, FactVectorBatchResult, FactVectorMatch,
    FactVectorPage, RetiredFactSweepPage,
};
pub mod estate_open_posture;
pub mod estate_key_disposal;
pub mod estate_format;
pub mod estate_database_classifier;
pub use estate_database_classifier::{EstateDatabaseState, NewEstateDatabase};
pub use coordinator::EstateBackingStorage;
pub mod estate_preference;
pub mod estate_preference_table;
pub use estate_preference::*;
pub mod branches;
pub mod coordinator;
// now_ms.rs: the wall-clock read the clockless verb forms share.
pub(crate) mod now_ms;
pub(crate) mod encode_rider;
#[cfg(feature = "test-seams")]
mod run_encode_rider_seam;
// dreamed_tunnel_sink.rs: the dream sink's R-284 tunnel writes (create a
// dreamed tunnel, revive a retired one), an `impl EstateCoordinator` block.
pub mod dreamed_tunnel_sink;
pub use dreamed_tunnel_sink::{
    DreamGateVerdict, DreamedTunnelCandidate, DreamedTunnelOutcome, DreamedTunnelReport,
};
// first_capture_warmup.rs: once-per-process FDC classifier warm-up, started
// by the first estate admission on a background thread.
pub mod first_capture_warmup;
// recall_router.rs — estate recall route list: one ordered list consulted once
// per recall before the directive is read. Route 1 is the cross-encoder
// strict-transcript path gated on `cross_encoder_routing`.
pub mod recall_router;
pub mod signal_read;
pub mod span_content_version;
pub mod encoder_activation;
// The compute unit each encoder lane asks for (`encoder` settings), read through the
// shared well-formed check.
pub mod encoder_compute_units;
pub mod encoder_placement;
// The dead span-encoder lane: a lane-fatal encoder error ends the lane for
// the rest of an open (GENIUSLOCUSKIT_SPEC § Span encoder activation).
mod span_encoder_lane_fault;
mod span_encoder_lane_cause;
mod span_encoder_lane_state;
mod span_encoder_lane_watch;
mod dead_span_encoder_lane;
pub use cross_encoder_lifecycle::{CrossEncoderLaneState, CrossEncoderTimings};
pub use encoder_placement::{EncoderPlacementKind, EncoderPlacementReport, EncoderPlacementUnit};
pub use encoder_compute_units::{EncoderComputeUnits, EncoderLane};
mod span_encoder_maker;
pub use span_encoder_maker::SpanEncoderMaker;
mod pair_scorer_maker;
pub use pair_scorer_maker::PairScorerMaker;
// The recall effort and candidate pick server settings (`recall` section of
// config.json).
pub mod recall_settings;
pub use recall_settings::{CandidatePick, RecallSettings, RecallSettingsError};
pub use encoder_activation::{
    BundledModelDirectoryResolver, ModelDirectoryResolving, NilModelDirectoryResolver,
};
// telemetry.rs — per-estate rollup metrics. Metric name
// constants and the `glk_emit!` macro. Emit sites live in coordinator/ at
// open/close/provision/quiesce/drain and the verb-error remap boundary.
pub mod telemetry;
pub mod fan_out;
pub mod grants;
pub mod handle;
// hydration.rs — GLK-level hydrate-on-launch integration. Exposes
// `open_hydrating`, `flush`, and the `composite_schema` declaration. Also adds
// `open_hydrating` to `EstateCoordinator` via an impl block.
pub mod hydration;
// The recall-hydration representation selector (content/distilled/tokenized
// variants, every one computed at read from the verbatim content).
pub mod hydration_representation;
// intake.rs — Dual-Path Intake: WriteMode and mode-aware capture (D-A), the
// capture→encode orchestration. The encode queue + drain + worker pool + retry
// + job payload live in CorpusKit (corpus_ingest_queue.rs); GLK enqueues into
// the Corpus and coordinates the room rollup via on_encoded.
pub mod intake;
pub mod matrix;
pub mod kg_fact_search_projection_backfill_gateway;
pub mod migration;
pub mod node_topology;
pub mod substrate_node_topology_provider;
pub mod recall;
pub mod similar_recall;
pub mod recall_explainer;
pub mod span_rerank;
// The retrieval-time cross-encoder stage (fusion rule, span selection, report).
pub mod cross_encoder_stage;
pub mod cross_encoder_lifecycle;
pub mod recall_signal_budget;
#[cfg(feature = "developer")]
pub mod recall_signal_log;
pub mod recall_ranker;
// The union-best recall as plan, fetch, compute, select.
pub mod recall_plan;
pub mod recall_fetch;
// CorpusKit's tombstone rule on every read of the shared VectorStore.
pub(crate) mod live_content_filter;
// The composed-recall atomics; the pure operators and the
// handle-scoped verbs (an `impl EstateCoordinator` block).
pub mod composed_recall_operators;
pub mod composed_recall_verbs;
// The union-best candidate pool's admission under its denial-of-service ceiling.
pub mod recall_pool;
pub mod training;
pub mod verbs;

pub use audit::{
    AuditChainReport, AuditChainVerifier, AuditProjectionFold, AuditRecovery,
    AuditRecoveryDivergence, AuditRecoveryResult, AuditTier, RowMismatch, UnifiedAuditEntry,
    UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb, UnifiedProjection, UnifiedProjectionKey,
    UnifiedRowProjection,
};
// Re-export for NeuronKit B-1 constraint: event_lag_pairs is the estate-
// surface entry point for converting UnifiedAuditEntry → TemporalAuditEntry.
pub use brain::event_lag_pairs::event_lag_pairs;
// Re-export for NeuronKit B-1 constraint: format_iso8601 is the shared
// epoch-millisecond formatter used by estate recall windows.
pub use persistence_kit::timestamp::format_iso8601;
pub use brain::scheduler::{
    trigger_tag as scheduler_trigger_tag, AssociationFrame as SchedulerAssociationFrame,
    ConcurrencyPolicy as SchedulerConcurrencyPolicy,
    ConditionPredicate as SchedulerConditionPredicate,
    CoordinatorDispatcher as SchedulerCoordinatorDispatcher,
    DiagnosticReport as SchedulerDiagnosticReport, Dispatcher as SchedulerDispatcher,
    MutationKind as SchedulerMutationKind,
    ProposalFrame as SchedulerProposalFrame, ProposalKind as SchedulerProposalKind,
    ResourceCostEstimate as SchedulerResourceCostEstimate, QueueOpenStep, SchedulerError,
    SerialLaneScheduler,
    SignalContext as SchedulerSignalContext, SignalEmission as SchedulerSignalEmission,
    SignalID as SchedulerSignalID, SignalReport as SchedulerSignalReport,
    SignalRouteOutcome as SchedulerSignalRouteOutcome, SignalSpec as SchedulerSignalSpec,
    SignalState as SchedulerSignalState, SignalTrigger as SchedulerSignalTrigger,
    SubscriptionID as SchedulerSubscriptionID, EMISSION_CLASS_TAGS,
    // stream_id stamped on every signal Job sent to the
    // shared per-estate queue.sqlite. The drain loop uses drain_for_stream to
    // claim only "signals" jobs, leaving encode jobs or dreaming jobs untouched.
    SIGNAL_STREAM_ID,
};
// Test-only stub dispatcher — compiled out of production (see brain/scheduler/serial_lane/noop_dispatcher.rs).
// Reachable from integration tests via the `test-seams` feature.
#[cfg(any(test, feature = "test-seams"))]
pub use brain::scheduler::NoopDispatcher as SchedulerNoopDispatcher;
// Test-only route to the crate-private encode rider, via the `test-seams` feature.
#[cfg(feature = "test-seams")]
pub use run_encode_rider_seam::run_encode_rider_seam;
pub use brain::signals::{
    default_standing_signal_names, default_standing_signal_specs, FactExtractionSignal, SpanEncodeSignal,
    AssociationEdgeChecker, ByReferenceValiditySignal, ConsolidationSignal, DecaySweepSignal,
    DreamingSignal, EndOfDayTournamentSignal, MaintenanceSignal,
    TemporalCausalitySignal, TrainingSignal, VectorSimilaritySignal,
};
pub use migration::{
    run_parallel, verify_migration, ExternalCorpus, ExternalEntry, MigrationDivergence,
    MigrationError, MigrationVerification, ParallelCaptureMode, ParallelRunHandle,
};
// Dual-Path Intake public surface: the write mode. The coordinator
// methods (`capture_with_mode`, `await_encode_drain`, `collect_reindex_jobs`) are
// inherent methods on `EstateCoordinator` and reachable through it directly;
// they delegate the encode mechanism to the estate's Corpus (CorpusKit owns the
// ingest queue + drain + worker pool).
pub use intake::WriteMode;
pub use hydration::{
    bridge_audit_event, composite_schema, open_hydrating, flush as glk_flush,
    HydratedEstate, HydrateError,
};
// Estate provisioning and lifecycle types.
pub use coordinator::{
    DatasetFilingError, EstateCoordinator, GeniusLocusKitError, VerbDispatchError,
    EstateKind, EstateLifetime, EstateMountState, EstateProvisionParams, SyncMode,
    FederatedRecallResult, FederatedReadRefusalReason,
    SyncEngineEntry, format_sync_state_token,
    ExpungeIntegritySweepResult, ExpungeVerbOutcome, DrainStatus,
    SubjectProducer, SubjectProducerError, SubjectBackfillReport,
    // dreaming-queue job payload. Public so the drainer
    // (a downstream crate) and integration tests can decode queue.sqlite payloads.
    DreamingItem,
    // Optimizer-owned recall tuning envelope. Public so NeuronKit and the
    // ARIA boundary can read/write it without reaching into coordinator internals.
    RecallTuningManifest,
};
pub use fan_out::{EstateRecallContribution, LatticeRegion};
pub use handle::EstateHandle;
pub use estate_open_posture::{EstateDeclarationClearError, EstateOpenPosture, EstateOpenPostureError, EstateOpenPostureKeyOrigin, EstateOpenPostureKind, EstatePostureMismatch, ENCRYPTION_PENDING_NOTICE};
pub use estate_catalog::{
    EstateBackend, EstateCatalog, EstateCatalogError, EstateCatalogNames, EstateManifest,
    EstateManifestEncryption, EstateRecord, EstateRecordKind, EstateSelector,
};
// Re-export the encode-speed knob so consumers that depend on GeniusLocusKit
// (VaultKit's PalaceBridge, AriaMcpKit) can name it without a direct CorpusKit
// dependency. `.foreground` / `.background` select the drain's embedding QoS;
// write strategy is size-gated separately.
pub use corpus_kit::corpus::EncodeSpeed;
// Re-exports for B-1-compliant reader types: NeuronKit readers import these
// from genius_locus_kit so they carry no direct locus_kit:: imports.
pub use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, State as DrawerState};
pub use locus_kit::container_fingerprint_store::{ContainerFingerprint, RoomLevelEntry};
pub use locus_kit::drawer::Drawer;
pub use locus_kit::recall_trace_item::RecallTraceItem;
pub use locus_kit::tunnel::Tunnel;
pub use locus_kit::frames::TunnelCaptureFrame;
pub use locus_kit::dataset_handle::DatasetColumnSummary;
pub use matrix::{
    MatrixCalibrationBucket, MatrixCalibrationCurve, MatrixCalibrationOutcome,
    MatrixCalibrationRegistry, MatrixCoOccurKey, MatrixFieldCell, MatrixNMF,
    MatrixNMFFactorization, MatrixTemporalKey, MatrixTier, MatrixValueCoord,
};
pub use training::{
    EnrichmentPassResult, EnrichmentPipeline, TrainingDaemon, TrainingDaemonReport,
    TrainingDaemonTick, TrainingThresholdDecision, TrainingThresholdGate,
};
pub use node_topology::{MemoryTopologyProvider, NodeTopologyProvider};
pub use substrate_node_topology_provider::SubstrateNodeTopologyProvider;
pub use recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, GLKSubSpanScoring,
    GraphCache, PreferenceStore,
    RecallEvidencePath, RecallFallbackPolicy, RecallHit, RecallLane,
    RecallOrigin, RecallPlan, RecallScoreVector, RecallShape, RecallUnionProfile, RecallWeights,
};
/// Request-borne rerank contract re-exported for recipes.  This keeps
/// CognitionKit downstream of GLK rather than adding a direct CorpusKit edge.
pub use corpus_kit::encoder::RerankDirective;
// GLKResultsPackager public surface. Re-exported from
// packager.rs so downstream crates (AriaMcpKit) import from `genius_locus_kit`
// without reaching into module internals.
pub use packager::{
    GLKAnswerBlock, GLKConfidenceSignals, GLKPackagedResult, GLKResponseLevel,
    GLKResultsPackager, PackagerAnswerMode, PackagerConfidenceLevel, PackagerThresholds,
};
pub use verbs::{
    Acceptance, Adjective, AssociateFrame, CaptureFrame, ExpungeFrame, LatticeAnchor, LearnFrame,
    MutateFrame, MutationKind, Noun, NounRole, ProposeFrame, ReanchorFrame, RecallFrame,
    SurfaceTarget, Verb, VerbError, VerbFlow, WithdrawFrame, VERB_NAMES,
};
pub use grants::{
    CustodyMode, DecayFieldElement, DecayPolicy, DecayShareProvider, DriftRate, Grant, GrantError,
    GrantLifetime, GrantOptions, GrantScope, GrantStore, GrantStoreError, IssueGrantResult,
    LagrangeDecayKey, ReSharePermission, ReferenceDecayShareProvider, ScopeKeyVault, StoredGrant,
    legacy_wire_form_fix_it, unconverted_wire_form_fix_it,
};

pub mod scoped_lsa;
pub mod wing_lexicon_expansion;
pub mod wing_lexicon_duty;
mod wing_lexicon_budget;
mod cohort_records;
mod require_attached_whole_content;
mod genius_locus_kit_error_display;
mod verb_dispatch_error_display;
mod verb_error_display;
mod reindex_max_jobs;
mod sub_span_window_budget;
mod lexical_depth;
pub mod centroid_arctic;
pub use centroid_arctic::ContainerBuildReport;
pub(crate) mod mark_container_centroids_dirty;
mod centroid_dirty_marker_rival;
pub use centroid_dirty_marker_rival::CentroidDirtyMarkerRival;

pub mod fact_query;

pub mod fact_query_coverage;
pub mod glk_fact_derivation_acceptance_source;

pub mod room_topics;

pub mod derivation_receiver;
mod derivation_sync_local_only_update;
pub mod derivation_sync_storage;

pub mod preferred_worker;

pub mod preferred_worker_control;
mod feature_preference_absent;
pub mod local_execution_eligibility;

pub mod derivation_receiver_configuration;

/// The integration tests' scratch-directory guard, shared with the unit tests.
#[cfg(test)]
#[path = "../tests/scratch.rs"]
pub(crate) mod test_scratch;

/// Test-only helpers shared by the unit tests and the tests/ programs: drawer-read
/// counters, counting storage, the attached-corpus fixture and the cohort-records door.
#[cfg(any(test, feature = "test-seams"))]
pub mod test_support;


/// Every schema declaration this crate ships has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration::ladder_ends_at_declared_version`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. The historical composite declarations are listed in both forms
/// the capsules migrate to. A new declaration joins this list.
#[cfg(test)]
mod ladder_end_tests;
