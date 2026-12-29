// coordinator.rs — EstateCoordinator: the estate registry and the full
// nine-verb dispatch surface.
//
// The registry holds a live `locus_kit::Estate` per open handle; each verb
// (capture/recall/mutate/withdraw/expunge/reanchor/learn/propose/associate)
// delegates to it. `NotSupportedByEstate` is the generic dispatch error an
// estate raises for a verb it does not implement (see `coordinator/remap.rs`).
//
// The boundary guards (EmptyReanchor at reanchor, ExpungeNotConfirmed at
// expunge) fire before any estate dispatch.

// After a committed source change, mutate, withdraw and reanchor fold the drawer's
// container centroids (`fold_derived_source_mutation`, with a bounded retry and a durable
// repair marker when the fold keeps losing its race); expunge removes the drawer from them.
//
// The verb taxonomy (VerbError, VERB_NAMES, Verb, Noun, SurfaceTarget)
// lives in `verbs::lexicon` and is imported by this coordinator and its tests.
//
// Scored recall: recall_scored(handle, request: GLKRecallRequest) -> Result<GLKRecallResult>
// is additive. The plain recall(handle, frame, now) method is unchanged and
// existing callers (CognitionKit recipes, ARIA_MCP, branches) continue to use it.
//
// Scoring modes implemented:
//   GLKRecallMode::LocusOnly — bitmap-index scan with RecallScoreVector::locus(1.0)
//   GLKRecallMode::Hybrid   — locus (bitmap), BM25 (CorpusKit) and vector
//                              (SynapseKit) lanes, RRF fusion (k=60) over all
//                              populated lists. The BM25 and vector lanes need a
//                              registered corpus; a VectorStore adds the vector
//                              lanes beside it. With no corpus the locus lane is
//                              fused alone, under its Shape weight.
//   GLKRecallMode::CorpusOnly — BM25 + vector lanes. With no corpus registered,
//                              FailClosed refuses (RecallLaneUnavailable(Corpus));
//                              AllowDegraded runs the LocusOnly recall under a
//                              LocusOnly plan, "corpusOnly.degraded" first.
//   GLKRecallMode::UnionBest — all three lanes + union profile. No fallback:
//                              every UnionBest request runs the full pipeline,
//                              over the locus and graph lanes alone with no query
//                              text, or with neither a corpus nor a vector store.
//   GLKRecallMode::NodeTreeNative — host-tree topology path; tree edges are
//                              frozen once per recall_tunnels call (G1) and
//                              unioned with estate tunnel edges for the
//                              structural lens path. Drawer retrieval delegates
//                              to the LocusOnly bitmap lane.
// All modes produce a GLKRecallResult. The scoring strategy (.raw / .rrf /
// .matrixAware) changes the final score math, producing ranked ≠ substring results.
//
// This module root holds the module list, the imports the method files take through
// `use super::*`, `DerivedRebuildSpanToken` and the EstateCoordinator struct, whose
// private fields every method file reads; it stays over 150 lines for that reason.
// Every other method, type, constant and helper lives in a file under coordinator/,
// named for it or for the item it sits with.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use locus_kit::{IdentityPosture, InMemoryEstateIdentityKeyStore};
use zeroize::Zeroizing;

mod estate_backing_storage;
pub use estate_backing_storage::EstateBackingStorage;
mod provision_admission;
mod conflict_proposal_batch_outcome;
pub use conflict_proposal_batch_outcome::ConflictProposalBatchOutcome;
mod file_selected_conflict_proposal_batch;
mod selected_conflict_proposal_request;
mod estate_tree_node_kind;
pub use estate_tree_node_kind::EstateTreeNodeKind;
mod estate_tree_drawer_group;
pub use estate_tree_drawer_group::EstateTreeDrawerGroup;
mod estate_tree_node;
pub use estate_tree_node::EstateTreeNode;
mod estate_node_tree;
pub use estate_node_tree::EstateNodeTree;
mod estate_node_tree_assembler;
mod estate_node_tree_read;
mod audit_trail;
mod meta;
mod set_meta;
mod recall_generation;
mod add_whole_diary_entry;
mod record_sensitivity_read_under_grant;
mod propose_system_state;
mod try_resolve_drawer_node_names;
mod per_estate_registries;
mod span_encoder_lane;
mod watched_span_encoder;
mod turn_span_encoder_lane_off;
mod span_encoder_lane_dead_cause;
mod span_rerank_source;
mod absent_signal_columns;
mod accept_kg_fact;
mod activate_span_encoder;
mod activate_span_encoder_if_provisioned;
mod install_pair_scorer_maker;
mod install_span_encoder_maker;
mod retry_lane_off_activation;
mod make_span_encoder;
mod active_drawers_after;
mod active_encoder_model_record;
mod active_tunnels_from;
mod active_tunnels_to;
mod active_tunnels_touching;
mod add_diary_entry;
mod add_kg_fact;
mod add_kg_fact_with_id_and_origin;
mod add_kg_fact_with_id_origin_and_extraction;
mod add_kg_fact_with_origin;
mod all_active_tunnels;
mod all_drawers;
mod all_drawers_bounded;
mod all_tunnels;
mod anomaly_flag_sweep;
mod anomaly_sweep_room_listings;
mod append_dream_cycle_marker;
mod append_grant_audit_entry;
mod append_reindex_complete_marker;
mod append_sensitivity_audit_entry;
mod apply_existing_provisioned_embedding_provider;
mod apply_provisioned_embedding_provider;
mod apply_provisioned_embedding_provider_with_seed;
mod arm_transient_encode_ingest_failures;
mod assign_derived_rebuild_generation;
mod associate;
mod associate_sweep;
mod attach_encoder_columns;
mod audit_events;
mod audit_log;
mod basis_retrain_owed;
mod bump_recall_generation;
mod capture;
mod capture_batch;
mod capture_dataset_handle;
mod capture_meeting_decisions;
mod capture_tunnel;
mod chest_mates_lane_on;
mod close;
mod close_derived_rebuild_span;
mod compose_and_distill;
mod compute_dataset_signatures_at;
mod conflict_projection_sweep;
mod consolidation_sweep;
mod consolidation_sweep_report;
mod contradiction_candidate_pairs;
mod corpus_for;
mod corpus_index_state_for;
mod count_drawer_rows;
mod topology_change_signature;
mod count_recall_traces;
mod count_status_drawers;
mod count_status_kg_facts;
mod create_composed_snapshot;
mod current_audit_log;
mod decline_kg_fact;
mod decline_reason;
mod default_encoder_model_row;
mod defrag_vague_item;
mod dense_consensus_boost;
mod derived_rebuild_active;
mod derived_rebuild_progress;
mod destroy;
mod developer_log_target;
mod developer_log_target_for_door;
mod diary_entries;
mod drain;
mod drain_dreaming_items;
mod drain_statuses_at;
mod drawers_carrying_lineages;
mod dreaming_queue_drain;
mod dreaming_queue_is_mounted;
mod dreaming_queue_pending_count;
mod dreaming_queue_pending_count_for_gate;
mod encode_markers_on;
mod encode_unqueued_owed;
mod encode_unqueued_owed_for_status;
mod encoder_compute_units;
mod encoder_lane_model_ids;
mod encoder_lane_model_ids_strict;
mod end_of_day_tournament;
mod endorse_tunnel;
mod enqueue_dreaming_item;
mod enqueue_recall_trace_job;
mod send_recall_queue_job;
mod drain_recall_traces;
mod pending_recall_trace_jobs;
#[cfg(feature = "test-seams")]
mod recall_trace_job_payloads_for_testing;
mod write_queued_recall_traces;
mod write_recall_trace_batch;
mod write_recall_trace_jobs;
mod ensure_dreaming_queue;
mod estate_for;
mod estate_for_verb;
mod expunge;
mod federated_recall;
mod file_dataset;
mod file_supersessions;
mod find_nearest_distilled;
mod fingerprint_bit_series;
mod fold_derived_source_mutation;
mod frontier_k_for;
mod get_drawers;
mod get_drawers_matching_frame;
mod glk_fingerprints_captured;
mod grant_store;
mod grant_store_mut;
mod graph_cache;
mod handles;
mod has_corpus;
mod has_runtime_accounting_context;
mod has_vector_store;
mod hunt_contradictions;
mod hydrate_with_sensitivity_count;
mod inference_budget;
mod inject_embed_error;
mod inject_recall_trace_ack_loss;
mod inject_recall_trace_enqueue_error;
mod inject_recall_trace_insert_error;
mod inject_pool_get_drawers_error;
mod inject_vector_hamming_error;
mod insert_recall_traces_at;
mod install_recall_settings;
mod inventory_snapshot_storage;
mod is_frozen_handle;
mod is_pair_scorer_registered;
mod is_span_rerank_registered;
mod issue_grant;
mod last_recall_read_counts;
mod learn;
mod lexical_tier_scan;
mod live_content_filter;
mod log_encoder_lane_off;
mod encoder_lane_off_lines;
mod mark_recall_used;
mod matrix_co_occurrence_and_temporal;
mod matrix_coords_for_drawer;
mod matrix_refresh_owner_for_test;
mod matrix_refresh_status;
#[cfg(feature = "test-seams")]
mod kg_fact_read_gate_probe;
mod kg_facts;
mod duty_count_gate_probe;
#[cfg(feature = "test-seams")]
mod force_mount_state;
mod matrix_tier;
mod meeting_decision_fact_id;
mod migration_fault_token;
mod migration_registered_corpus;
mod migration_storage;
mod mine_apriori_rules;
mod mine_apriori_rules_with_limit;
mod mount_dreaming_queue;
mod mount_state;
mod mutate;
mod new;
mod normalize_column;
mod object_to_tunnel;
mod occupied_lineage_ids;
mod open;
mod open_derived_rebuild_span;
mod open_estate_count;
mod open_with_federation;
mod open_with_identity_posture;
mod open_with_policy;
mod owed_count_calls;
mod packaged_cross_encoder_profile;
mod persisted_recall_settings;
mod plan_and_fetch_union_best;
mod plan_union_best;
mod positive_int_meta;
mod preference_store;
mod preference_table;
mod propose;
mod propose_conflict_tunnels;
mod provider_train_owed;
mod provision;
mod provision_cross_encoder_limits;
mod provision_default_encoder_if_absent;
mod provision_door_config;
mod provision_embedding_provider;
mod provision_encoder_batch;
mod provision_encoder_head;
mod provision_fact_confidence_floor;
mod provision_lane_weights;
mod provision_modes_config;
mod provision_preference;
mod provision_recall_tuning;
mod provisioned_cross_encoder_limits;
mod provisioned_door_config;
mod provisioned_embedding_provider;
mod provisioned_encoder_batch;
mod provisioned_encoder_head;
mod provisioned_fact_confidence_floor;
mod provisioned_lane_weights;
mod provisioned_modes_config;
mod provisioned_preference;
mod provisioned_recall_route_preferences;
mod provisioned_recall_tuning;
mod prune_recall_traces;
mod quiesce;
mod reanchor;
mod reanchor_anchor_at;
mod rebuild_derived_accelerators;
mod recall;
mod recall_associations;
mod recall_diary_entries;
mod recall_kg_fact_timeline;
mod recall_kg_facts;
mod recall_kg_facts_background;
mod recall_learned_references;
mod recall_proposals;
mod recall_scored;
mod recall_scored_corpus_only_without_corpus;
mod recall_scored_locus_only;
mod recall_scored_multi_lane;
mod recall_settings;
mod recall_settings_table;
mod recall_tunnels;
mod recall_tunnels_with_ceiling;
mod recall_union_best;
mod recent_recall_traces;
mod reclaim_stale_dreaming_jobs;
mod reclaim_stale_duty_jobs;
mod record_rebuild_progress;
mod record_sensitivity_grant_denials_suppressed;
mod record_sensitivity_grant_denied;
mod record_sensitivity_grant_issued;
mod record_sensitivity_grant_revoked;
mod record_supply_lane_ranks;
mod register_corpus;
mod register_corpus_index_state;
mod register_estate;
mod register_graph_cache;
mod register_matrix_tier;
mod register_node_topology;
mod register_pair_scorer;
mod register_preference_store;
mod register_span_encoder;
mod register_span_rerank;
mod register_subject_producer;
mod register_sync_engine;
mod register_vector_store;
mod registered_span_encoder;
mod registry;
mod reindex_corpus;
mod abandon_retrain;
mod commit_retrain;
mod prepare_retrain_work;
mod retrain_ran;
pub(crate) use retrain_ran::RetrainRan;
mod retrain_work;
pub(crate) use retrain_work::RetrainWork;
mod estate_open_reader;
pub(crate) use estate_open_reader::EstateOpenReader;
mod provider_training_stop;
pub(crate) use provider_training_stop::ProviderTrainingStop;
mod run_provider_jobs_while_open;
pub(crate) use run_provider_jobs_while_open::run_provider_jobs_while_open;
#[cfg(test)]
mod run_provider_jobs_while_open_tests;
mod run_provider_training;
pub(crate) use run_provider_training::run_provider_training;
mod run_retrain_model;
pub(crate) use run_retrain_model::run_retrain_model;
mod reindex_keywords;
mod request_matrix_refresh;
mod request_matrix_refresh_for_verb;
mod request_retrain_if_resident;
mod retire_tunnel;
mod reviewable_fact;
mod revoke_grant;
mod room_level_fingerprints;
mod run_expunge_integrity_sweep;
mod run_span_encode_batch;
mod run_span_encode_batch_with;
mod run_temporal_causality_fold;
mod run_training_tick;
mod scope_vault;
mod scope_vault_mut;
mod score_cross_column;
mod scrub_encoder_lanes;
mod seed_default_encoder_model_if_absent;
mod seed_default_encoder_model_in;
mod seed_default_wings;
mod sensitivity_audit_token;
mod sensitivity_withheld_count_for_drawers;
mod sentence_timestamps;
mod serve_transport;
mod set_audit_log;
mod set_candidate_pick;
mod set_duty_checkpoint_wal_pages;
mod set_encode_speed;
mod set_encoder_compute_units;
mod set_grant_store;
mod set_migration_fault_token;
mod set_model_directory_resolver;
mod set_owed_clock;
mod set_positive_int_meta;
mod set_rebuild_progress_observer;
mod set_recall_effort;
mod set_recall_settings;
mod set_runtime_accounting_context;
mod set_serve_transport;
mod settle_tunnel;
mod source_mask_jaccard;
mod span_encoder_for_lane;
mod stamp_fdc_recalculation_floor;
mod stored_fact_confidence_floor;
mod subject_backfill_sweep;
mod commit_subject_backfill;
mod prepare_subject_backfill_work;
mod run_subject_backfill_model;
pub(crate) use run_subject_backfill_model::run_subject_backfill_model;
mod subject_backfill_stop;
pub(crate) use subject_backfill_stop::SubjectBackfillStop;
mod subject_backfill_work;
pub(crate) use subject_backfill_work::SubjectBackfillWork;
mod subject_producer_pipeline;
mod sweep_stale_in_flight_jobs;
mod sync_state_token;
mod tiered_contradiction_search;
mod tombstoned_lineage_ids;
mod union_best_mmr_bodies;
mod union_best_mmr_containers;
mod union_best_mmr_lambda;
mod union_best_mmr_select;
mod union_best_pair_similarity;
mod union_best_source_masks;
mod vague_recall;
mod vector_store_for;
mod verb_preference_table;
mod verify_audit_chain;
mod verify_audit_chain_with_rejections;
mod wire_corpus_on_encoded;
mod wire_glk_substores;
mod wire_glk_substores_readonly;
mod wire_substores;
mod wire_substores_mode;
mod with_identity_folder;
mod with_provisioned_lane_weights;
mod withdraw;
mod withdraw_kg_fact;
mod write_structural_fingerprint;

// Top-level types, constants and helpers, one per file.
mod associate_sweep_report;
pub use associate_sweep_report::AssociateSweepReport;
mod binary_metric_for;
pub(crate) use binary_metric_for::binary_metric_for;
mod borderline_contradiction;
pub use borderline_contradiction::BorderlineContradiction;
mod bulk_span_encoder_slot;
pub(crate) use bulk_span_encoder_slot::BulkSpanEncoderSlot;
mod build_node_name_map;
use build_node_name_map::build_node_name_map;
mod centroid_rebuild_progress;
pub use centroid_rebuild_progress::CentroidRebuildProgress;
mod centroid_rebuild_progress_observer;
pub use centroid_rebuild_progress_observer::CentroidRebuildProgressObserver;
mod conflict_filing_state;
use conflict_filing_state::ConflictFilingState;
mod contradiction_hunt_report;
pub use contradiction_hunt_report::ContradictionHuntReport;
mod dataset_filing_error;
pub use dataset_filing_error::DatasetFilingError;
mod door_manifest;
pub use door_manifest::DoorManifest;
mod drain_status;
pub use drain_status::DrainStatus;
mod dreaming_item;
pub use dreaming_item::DreamingItem;
mod queued_job_outcome;
pub use queued_job_outcome::QueuedJobOutcome;
mod recall_trace_job;
pub use recall_trace_job::RecallTraceJob;
mod recall_trace_job_row;
pub use recall_trace_job_row::RecallTraceJobRow;
mod recall_trace_write_report;
pub use recall_trace_write_report::RecallTraceWriteReport;
mod encode_markers_enabled;
pub(crate) use encode_markers_enabled::encode_markers_enabled;
mod encode_owed_cache_entry;
use encode_owed_cache_entry::EncodeOwedCacheEntry;
pub use encode_owed_cache_entry::ENCODE_OWED_CACHE_TTL;
mod estate_coordinator_default;
mod estate_coordinator_drop;
mod estate_kind;
pub use estate_kind::EstateKind;
mod estate_lifetime;
pub use estate_lifetime::EstateLifetime;
mod estate_mount_state;
pub use estate_mount_state::EstateMountState;
mod estate_provision_params;
pub use estate_provision_params::EstateProvisionParams;
mod expunge_integrity_sweep_result;
pub use expunge_integrity_sweep_result::ExpungeIntegritySweepResult;
mod expunge_verb_outcome;
pub use expunge_verb_outcome::ExpungeVerbOutcome;
mod federated_read_refusal_reason;
pub use federated_read_refusal_reason::FederatedReadRefusalReason;
mod federated_recall_result;
pub use federated_recall_result::FederatedRecallResult;
mod file_conflict_proposal;
use file_conflict_proposal::file_conflict_proposal;
mod float_metric_for;
pub(crate) use float_metric_for::float_metric_for;
mod format_sync_state_token;
pub use format_sync_state_token::format_sync_state_token;
mod genius_locus_kit_error;
pub use genius_locus_kit_error::GeniusLocusKitError;
mod glk_hydration_result;
pub use glk_hydration_result::GLKHydrationResult;
mod hunt_bm25;
pub use hunt_bm25::HUNT_BM25_CANDIDATE_K;
pub use hunt_bm25::HUNT_BM25_QUERY_CHAR_LIMIT;
mod hunt_snippet_limit;
pub use hunt_snippet_limit::HUNT_SNIPPET_LIMIT;
mod lexical_lane_scan;
use lexical_lane_scan::LexicalLaneScan;
mod locus_rank_score;
pub(crate) use locus_rank_score::locus_rank_score;
mod map_brain_kind_to_substrate;
use map_brain_kind_to_substrate::map_brain_kind_to_substrate;
mod modes_manifest;
pub use modes_manifest::ModesManifest;
mod names_wing_scope;
pub(crate) use names_wing_scope::names_wing_scope;
mod proposed_contradiction;
pub use proposed_contradiction::ProposedContradiction;
mod provisioned_recall_formula;
pub use provisioned_recall_formula::RECALL_FORMULA_META_KEY;
pub use provisioned_recall_formula::RECALL_FORMULA_PARAMS_META_KEY;
pub(crate) use provisioned_recall_formula::provisioned_recall_formula;
mod provisioned_recall_formula_by_door;
pub(crate) use provisioned_recall_formula_by_door::provisioned_recall_formula_by_door;
mod rating_weight;
pub use rating_weight::RATING_WEIGHT;
mod read_bodies;
use read_bodies::read_bodies;
mod rebuild_progress_observer;
pub use rebuild_progress_observer::RebuildProgressObserver;
mod recall_tuning_manifest;
pub use recall_tuning_manifest::RecallTuningManifest;
mod remap;
pub(crate) use remap::remap;
mod remap_matrix;
pub(crate) use remap_matrix::remap_matrix;
mod rollup_rooms_coalesced;
mod room_rollup_watch;
pub(crate) use room_rollup_watch::RoomRollupWatch;
mod rebuild_pending_roots;
mod finish_root_rebuild;
mod root_rebuild_finish;
pub(crate) use root_rebuild_finish::RootRebuildFinish;
#[cfg(feature = "test-seams")]
mod hold_room_rollup_burst;
mod root_rebuild_work;
pub(crate) use root_rebuild_work::RootRebuildWork;
mod root_rebuild_ran;
pub(crate) use root_rebuild_ran::RootRebuildRan;
mod root_rebuild_meta_pending;
pub(crate) use root_rebuild_meta_pending::root_rebuild_meta_pending;
pub(crate) use rollup_rooms_coalesced::ROOM_ROLLUP_PENDING_META_KEY;
pub(crate) use rollup_rooms_coalesced::rollup_rooms_coalesced;
mod selected_conflict_proposal;
pub use selected_conflict_proposal::SelectedConflictProposal;
mod serve_transport_type;
pub use serve_transport_type::ServeTransport;
mod stable_locus_rank_rows;
pub(crate) use stable_locus_rank_rows::stable_locus_rank_rows;
mod subject_backfill_report;
pub use subject_backfill_report::SubjectBackfillReport;
mod subject_cut_to_contract;
use subject_cut_to_contract::subject_cut_to_contract;
mod subject_producer;
pub use subject_producer::SubjectProducer;
mod subject_producer_error;
pub use subject_producer_error::SubjectProducerError;
mod sync_engine_entry;
pub use sync_engine_entry::SyncEngineEntry;
mod sync_mode;
pub use sync_mode::SyncMode;
mod tiebreak_key;
pub(crate) use tiebreak_key::tiebreak_key;
mod uuid_to_str;
use uuid_to_str::uuid_to_str;
mod verb_dispatch_error;
pub use verb_dispatch_error::VerbDispatchError;
mod wing_scope;
use wing_scope::wing_scope;
mod with_body;
use with_body::with_body;

// ConvergenceKit: sync-backend abstraction. `SyncEngine` trait + `SyncState` enum
// are imported so GLK can store the active engine per estate and surface the real
// sync state through `sync_state_token`. Only the base protocol crate is imported;
// backend-specific crates (NoSyncEngine, FederationSyncEngine) are injected by callers.
use convergence_kit::engine::SyncEngine;
use convergence_kit::types::SyncState;

use crate::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};

/// One progress report from a running basis retrain, as `moot_rebuild_status`
/// exposes it (`data.progress`). CorpusKit's report type, re-exported so the
/// host layers name one type.
pub use corpus_kit::CorpusRetrainingProgress as RebuildProgress;

/// The receipt of one open derived-rebuild span
/// (`EstateCoordinator::open_derived_rebuild_span`), presented to close it.
/// It carries the estate's span generation, so a close from a run that
/// outlived an estate close is ignored rather than taking a count from a span
/// opened after the reopen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerivedRebuildSpanToken {
    /// The estate's span generation when the span opened.
    generation: u64,
}
use crate::telemetry::metric_names;
// glk_emit! costs one AtomicBool load (Acquire) and a branch when telemetry is
// off; the macro itself allocates nothing.
use crate::glk_emit;
use crate::brain::subject_backfill_wait::SubjectBackfillWait;

use corpus_kit::corpus::{EmbeddingModelConfig, EncodeSpeed};
use corpus_kit::encoder::{
    CrossEncoderProfile, EncoderModelSpec, PairScorer, RerankAction, RerankDirective, SpanEncoder,
};
use corpus_kit_providers::{EncoderModelSeed, SpanEncoderFactory};
use crate::encoder_activation::{ModelDirectoryResolving, NilModelDirectoryResolver};
use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
};
use crate::intake::LocusDrawerContentSource;
use crate::live_content_filter::{LiveContentFilter, TOMBSTONE_STAGE};
use engram_lib::Engram;
use synapsekit::vector_store::{VectorMatch, VectorStore};
use persistence_kit::dataset_store::{ColumnStats, DatasetSchema};
use persistence_kit::storage::{Storage, BackendConfiguration};
use persistence_kit::types::{StorageRow, TypedValue};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::sqlite::SqliteStorage;
use queuekit::{DrainLease, PersistenceKitBackend};
use std::path::Path;
use locus_kit::default_wings::DEFAULT_WINGS;
use locus_kit::bitmap_evaluator::BitmapEvaluator;
use locus_kit::diary_entry::DiaryEntry;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::ContentKind;
use uuid::Uuid;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::recall_trace_item::RecallTraceItem;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{HydrationLevel, RecallFrame};
use locus_kit::frames::{AssociateFrame as LocusAssociateFrame, CaptureFrame, LearnFrame as LocusLearnFrame, MutationKind, ProposeFrame as LocusProposeFrame};
// GLK-level LearnFrame — the public verb boundary type that callers supply.
// Mapped to LocusLearnFrame at the dispatch boundary (same pattern as
// ProposeFrame → LocusProposeFrame). Imported here for the `learn` method
// signature and the test helper below.
use crate::verbs::frames::LearnFrame as GlkLearnFrame;
use locus_kit::tunnel::Tunnel;
use locus_kit::dataset_handle::DatasetColumnSummary;
use locus_kit::frames::TunnelCaptureFrame;

use crate::grants::{
    CustodyMode, DecayPolicy, Grant, GrantError, GrantLifetime, GrantOptions, IssueGrantResult, GrantStore,
    ScopeKeyVault,
};
use crate::handle::{EstateHandle, EstateUuid};
use crate::cross_encoder_stage::{CrossEncoderLimits, CrossEncoderReport};
use crate::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, GLKSubSpanScoring,
    RecallEvidencePath, RecallHit, RecallOrigin, RecallPlan, RecallScoreVector,
    RecallShape, RecallUnionProfile, RecallWeights,
};
use crate::verbs::lexicon::VerbError;

/// The coordinator. Owns the registry of currently-open estates and is the
/// live verb-dispatch surface. Construction is cheap; the registry starts
/// empty. Callers admit estates via `open` and address them by
/// `EstateHandle` thereafter.
///
/// It also owns the COW-branch registry (`branches`): branches are inserted by
/// `glk_derive_branch` and retained through every lifecycle state so the
/// audit trail stays reachable (GLK SPEC I-7). A branch's disqualification
/// marker (`glk_disqualify_branch`) lives on the branch, so the registry and its
/// markers are in-memory only: they last as long as this coordinator instance
/// and are not persisted. The branch verbs live in `branches.rs` as an
/// `impl EstateCoordinator` block.
///
/// Grant subsystem fields (`grant_stores`, `scope_vaults`) are parallel
/// maps indexed by `EstateHandle`. One `GrantStore` and one `ScopeKeyVault`
/// per open estate, inserted on `open` and removed on `close`.
///
/// Corpus and vector store registrations (`corpus_kits`, `vector_stores`)
/// are optional per-estate handles that activate the BM25 and vector recall
/// lanes in `recall_scored`. Callers wire them via `register_corpus` and
/// `register_vector_store` after opening the estate. With no corpus,
/// Hybrid fuses its locus lane alone and CorpusOnly runs the LocusOnly
/// recall under AllowDegraded (under FailClosed it refuses).
/// UnionBest has no fallback: each lane proposes when its inputs exist
/// (`plan_union_best.rs`): the fingerprint lane needs a vector store and
/// query text; the BM25 and dense lanes a corpus and query text; the Hamming
/// (embed) lane a corpus, a vector store and query text; the locus lane
/// proposes unless a corpus and query text are both present. With no query
/// text, or with neither a corpus nor a vector store, the locus and graph
/// lanes run alone.
///
/// # Adding a per-estate registry
///
/// Every field below keyed by `EstateHandle` (a `HashMap` or `HashSet`, bare,
/// in a `RefCell`, or through a type alias) is a PER-ESTATE REGISTRY, and
/// a handle is stable across reopens of the same estate (`handle.rs`). A
/// registry that `close` does not remove therefore survives into the next open
/// of that estate and resolves to state the caller never re-registered.
///
/// A new registry needs a removal in `close`, of the form
/// `self.<field>.remove(handle);` (or `self.<field>.borrow_mut().remove(handle);`
/// for a `RefCell` map), teardown-ordered if the value owns a worker, a lease,
/// or a connection. Every field is listed in `coordinator/per_estate_registries.rs`,
/// as a per-estate registry or not, or the crate's tests do not compile. The
/// test `close_clears_every_per_estate_registry` fails when a listed registry
/// is neither filled before `close` nor named in its not-populated list, and
/// names each filled registry that still holds the handle after `close`.
pub struct EstateCoordinator {
    /// Per-user identity folder supplied by the host for durable federation.
    identity_folder: Option<PathBuf>,
    registry: HashMap<EstateHandle, Estate>,
    estate_open_flags: HashMap<EstateHandle, Arc<std::sync::atomic::AtomicBool>>,
    /// Per-estate drawer stores, read and written outside the scored recall
    /// stream. Reads: count-only bitmap evaluation and withheld/grant counts
    /// (`federated_recall`, `sensitivity_withheld_count_for_drawers`), and KG
    /// fact reads in `fact_vectors.rs` (`get_kg_fact`, via
    /// `reclaim_if_retired_after_write`). Writes: `brain/enrichment_resolve.rs`
    /// (`reanchor_gated`, `mutate_provenance`), whose callers are tests only
    /// (R-227), and `brain/update_enrichment_status.rs` (`mutate_provenance`),
    /// the maintenance enrichment-status retry. The scored recall path keeps
    /// using Estate's stream for rows, scoring, and ordering.
    pub(crate) recall_stores: HashMap<EstateHandle, Arc<dyn DrawerStore>>,
    pub(crate) branches: HashMap<crate::branches::BranchId, crate::branches::EstateBranch>,
    /// Per-estate grant stores. Parallel to `registry`.
    grant_stores: HashMap<EstateHandle, GrantStore>,
    /// Per-estate scope key vaults. Parallel to `registry`.
    scope_vaults: HashMap<EstateHandle, ScopeKeyVault>,
    /// Per-estate CorpusKit handles. Optional; activates BM25 lane in recall_scored.
    pub(crate) corpus_kits: HashMap<EstateHandle, Arc<CorpusContentEngine>>,
    /// Per-estate cache of the encode lane's unqueued-owed count (see
    /// `encode_unqueued_owed_for_status`). Interior mutability: the status poll
    /// runs behind `&self`.
    encode_owed_cache: std::cell::RefCell<HashMap<EstateHandle, EncodeOwedCacheEntry>>,
    /// Monotonic clock the owed-count cache ages against; a field so tests
    /// inject time.
    owed_clock: Box<dyn Fn() -> std::time::Instant + Send>,
    /// How many times the drawer-status count ran on behalf of the owed count
    /// (test seam: a status poll that skips the count leaves this unchanged).
    owed_count_calls: std::cell::Cell<usize>,
    /// Estates with a derived-state rebuild span in flight (reindex backfill
    /// and/or a corpus basis retrain). A DEPTH, not a flag: nested spans
    /// increment and decrement symmetrically. A close carrying a stale
    /// generation token (one issued before the estate's current open, or on
    /// a handle that was not open) is ignored and moves no count. Backs
    /// `derived_rebuild_active` (the `moot_rebuild_status` surface; rebuild
    /// status is its own vocabulary, never a drain lane).
    /// Derived-rebuild span depth per estate (`moot_rebuild_status`). Interior
    /// mutability so the basis retrain, which runs behind `&self` like every
    /// verb body, opens and closes its own span.
    derived_rebuild_depth: std::cell::RefCell<std::collections::HashMap<EstateHandle, usize>>,
    /// The derived-rebuild span generation per open estate: assigned fresh
    /// when the estate is registered (`assign_derived_rebuild_generation`,
    /// from `derived_rebuild_generation_serial`, by `open_with_policy` and
    /// `register_estate`) and carried by every span token
    /// issued during that open. Dropped in `close`, so a token issued before
    /// a close closes nothing after it, reopen or not.
    derived_rebuild_generations: std::cell::RefCell<std::collections::HashMap<EstateHandle, u64>>,
    /// Source of the span generations: incremented per generation assigned,
    /// never reused, so no two opens of any estate share one. The first
    /// generation assigned is 1, so generation 0 is never an estate's and
    /// serves as the token of a span opened on a handle that is not open.
    derived_rebuild_generation_serial: std::cell::Cell<u64>,
    /// The running rebuild's latest progress report per estate, cleared when
    /// its span closes. Read by `moot_rebuild_status` (`data.progress`).
    derived_rebuild_progress: std::cell::RefCell<std::collections::HashMap<EstateHandle, RebuildProgress>>,
    /// Host observers for rebuild progress, one per estate: the resident and
    /// the drain command log a heartbeat line; kits never print.
    rebuild_progress_observers: std::cell::RefCell<std::collections::HashMap<EstateHandle, RebuildProgressObserver>>,
    /// Host observers for container-centroid rebuild progress, one per estate
    /// (`set_centroid_rebuild_progress_observer`).
    pub(crate) centroid_rebuild_progress_observers: std::cell::RefCell<std::collections::HashMap<EstateHandle, CentroidRebuildProgressObserver>>,
    /// Open `begin_deferred_fact_vectors` scopes per estate: while any is open, a filed fact keeps
    /// its vector debt instead of being encoded alone, and the outermost `end` pays the debt in
    /// encoder batches (`fact_vectors.rs`).
    pub(crate) deferred_fact_vectors: std::cell::RefCell<std::collections::HashMap<EstateHandle, usize>>,
    /// Room container listings the anomaly sweep's owed read has made (test seam
    /// `anomaly_sweep_room_listings`).
    pub(crate) anomaly_sweep_room_listings: std::cell::Cell<usize>,
    /// The WAL bound, in pages, duty batches defer the estate and queue checkpoints to:
    /// `DUTY_CHECKPOINT_WAL_PAGES`, lowered only by the test seam
    /// `set_duty_checkpoint_wal_pages` so a small estate can cross it.
    pub(crate) duty_checkpoint_wal_pages: std::cell::Cell<i64>,
    /// The retraining budget `reindex_corpus` uses instead of the backstops, for
    /// every estate: `None` except through the test seam `set_retraining_budget_override`.
    pub(crate) retraining_budget_override: RefCell<Option<corpus_kit::RetrainingBudget>>,
    /// The duty census cursor per estate when its running basis retrain began
    /// (`basis_retrain_began`), taken by `record_retrain_outcome`.
    pub(crate) retrain_entry_census_cursors: RefCell<HashMap<EstateHandle, Option<substrate_types::hlc::HLC>>>,
    /// The serving transport per estate; `Stdio` until the resident runtime
    /// says otherwise. Read by the import tails (`ServeTransport`).
    serve_transports: std::cell::RefCell<std::collections::HashMap<EstateHandle, ServeTransport>>,
    /// Subject-backfill rider registry (dark lane): the pluggable producer
    /// that writes subjects for subject-debt rows. No producer ships in Rust
    /// until a model exists; tests inject stubs. While empty for a handle, the
    /// subject_backfill drain lane does not render and the sweep refuses.
    pub(crate) subject_producers: HashMap<EstateHandle, Arc<dyn SubjectProducer>>,
    /// The subject-backfill lane's wait per open estate, recorded when the
    /// producer answers `Unavailable` (`brain/subject_backfill_wait.rs`).
    /// In memory only; replacing the producer leaves it. Dropped in `close`.
    pub(crate) subject_backfill_waits: RefCell<HashMap<EstateHandle, SubjectBackfillWait>>,
    /// Per-estate SynapseKit handles. Optional; activates vector lane in recall_scored.
    /// `pub(crate)` so `intake.rs` can access it without routing through a public
    /// accessor that would expose the type externally.
    pub(crate) vector_stores: HashMap<EstateHandle, Arc<VectorStore>>,
    /// Per-estate index state of the registered Corpus (`corpus_index_state`
    /// on the storage the Corpus was opened over). Every read of the shared
    /// VectorStore drops the content ids CorpusKit has tombstoned there
    /// (`LiveContentFilter`). Populated by `register_corpus_index_state` when
    /// the estate opens with a Corpus; dropped when the estate is closed.
    pub(crate) corpus_index_states: HashMap<EstateHandle, Arc<corpus_kit::CorpusIndexStateStore>>,
    /// Per-estate span encoder for the recall rerank stage and the `spanEncode`
    /// duty. Populated by `activate_span_encoder` when the estate's
    /// `embedding_provider` is `"encoder"`, an active `encoder_models` row is
    /// recorded and the model loads; absent otherwise (lexical-only recall).
    /// Removed on close.
    pub(crate) span_encoders: HashMap<EstateHandle, Arc<dyn SpanEncoder>>,
    /// Per-estate span-encoder lane of this open, live or dead
    /// (`span_encoder_lane`), shared with the watch around every encoder the
    /// lane hands out (`watched_span_encoder`). Removed on close, so a reopen
    /// starts live.
    pub(crate) span_encoder_lanes: RefCell<HashMap<EstateHandle, Arc<crate::span_encoder_lane_state::SpanEncoderLaneState>>>,
    /// Per-estate span encoder of the bulk lanes, used only when an operator
    /// sets `encoder.bulk_compute_unit` to another unit than
    /// `encoder.compute_unit` (`span_encoder_for_lane`): built on first use
    /// and held, or a failed load with its retry time. Removed at the first
    /// read of the span-encoder lane after it goes off
    /// (`span_encoder_lane_dead_cause`) and on close, which clears a failure
    /// too. `RefCell` because the fact-vector pass takes `&self`.
    pub(crate) bulk_span_encoders: RefCell<HashMap<EstateHandle, BulkSpanEncoderSlot>>,
    /// The compute unit each encoder lane asks for, from the estate settings
    /// (`set_encoder_compute_units`); both on the Neural Engine by default.
    /// Read when an encoder is built.
    encoder_compute_units: crate::encoder_compute_units::EncoderComputeUnits,
    /// The recall effort and candidate pick in force, read by every recall
    /// (`recall_settings.rs`); unset (low, score) until a host installs them,
    /// and again when `close` clears the slot.
    recall_settings: crate::recall_settings::RecallSettings,
    /// Where `set_recall_effort` / `set_candidate_pick` persist: the estate
    /// whose preferences table `install_recall_settings` read. `close` clears
    /// it when it names the closing estate, and resets `recall_settings`.
    recall_settings_handle: Option<EstateHandle>,
    pub(crate) encoder_lane_off_logged: RefCell<HashSet<EstateHandle>>,
    encoder_lane_off_lines: std::cell::Cell<usize>,
    /// Per-estate runtime and recipe for the distilled-fact duty. Explicitly
    /// activated; no model loads as a side effect of estate open.
    pub(crate) fact_extractors:
        HashMap<EstateHandle, Arc<dyn fact_extraction_kit::contract::FactExtractor>>,
    pub(crate) local_execution_input_providers: HashMap<EstateHandle, crate::local_execution_eligibility::LocalExecutionInputProvider>,
    pub(crate) preferred_worker_configurations: HashMap<EstateHandle, crate::preferred_worker_control::PreferredWorkerConfiguration>,
    pub(crate) fact_extractor_recipe_ids: HashMap<EstateHandle, String>,
    /// Test seam: runs before every receiver acceptance and fails it with the
    /// returned error.
    #[cfg(test)]
    pub(crate) receiver_acceptance_fault: Option<Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>>,
    /// Test seam: the gate that decided each estate's last receiver
    /// acceptance; `close` drops the estate's entry.
    #[cfg(test)]
    pub(crate) receiver_acceptance_decisions: std::cell::RefCell<HashMap<EstateHandle, crate::derivations::ReceiverAcceptanceDecision>>,
    pub(crate) lattice_scorers: HashMap<EstateHandle, crate::lattice_scoring::LatticeScorerActivation>,
    pub(crate) fact_qualifiers: HashMap<EstateHandle, Arc<dyn fact_extraction_kit::FactQualifier>>,
    pub(crate) fact_qualification_policies: HashMap<EstateHandle, fact_extraction_kit::FactQualificationPolicy>,
    pub(crate) fact_qualification_languages: HashMap<EstateHandle, String>,
    /// Where encoder model directories live on this device. The bundling
    /// unit installs the production resolver via `set_model_directory_resolver`;
    /// the default answers `None` for every model id.
    pub(crate) model_directory_resolver: Box<dyn ModelDirectoryResolving>,
    pub(crate) runtime_accounting_context: Option<corpus_kit_providers::RuntimeModelAccountingContext>,
    /// Per-estate span rerank seams (encoder + span rows + head), registered by
    /// `register_span_rerank`. Absent ⇒ the UnionBest lane skips the span
    /// rerank stage (lexical-only, contract sheet §7). Recall reads it only
    /// through `span_rerank_source`, which hides it while the span-encoder
    /// lane is dead for this open; the composed-recall span score
    /// (`composed_recall_verbs.rs`) reads it the same way.
    pub(crate) span_rerank_sources: HashMap<EstateHandle, Arc<crate::span_rerank::SpanRerankSource>>,
    /// Checkpoint rows (lane rows and member rows) read by the container-centroid
    /// fold since this coordinator was created. A test seam: a fold must read
    /// O(batch) rows, not every container in the estate.
    pub(crate) centroid_rows_read: Arc<std::sync::atomic::AtomicUsize>,
    /// Bytes of checkpoint rows the container-centroid fold has read and written. A test seam:
    /// a fold's bytes must not grow with the size of the containers it touches.
    pub(crate) centroid_bytes_read: Arc<std::sync::atomic::AtomicUsize>,
    pub(crate) centroid_bytes_written: Arc<std::sync::atomic::AtomicUsize>,
    /// Test seam: the next N container-centroid commits are treated as lost races
    /// (`force_centroid_commit_losses_for_tests`). Production never sets it; zero means no
    /// effect.
    pub(crate) centroid_commit_losses_for_tests: Arc<std::sync::atomic::AtomicUsize>,
    /// Test seam: rival writes applied to the container-centroid refresh marker between the dirty
    /// write's read and its compare-and-swap (`force_centroid_dirty_marker_rivals_for_tests`).
    /// Production never sets it; empty means no effect.
    pub(crate) centroid_dirty_marker_rivals_for_tests: Arc<std::sync::Mutex<std::collections::VecDeque<crate::CentroidDirtyMarkerRival>>>,
    /// The wing-lexicon document budget every wing-lexicon reader uses
    /// (`wing_lexicon_budget`): `WING_LEXICON_MAX_DOCUMENTS` unless the test seam
    /// `set_wing_lexicon_budget_for_tests` lowers it. Per coordinator.
    pub(crate) wing_lexicon_budget: std::sync::atomic::AtomicUsize,
    /// The per-pass job limit `enqueue_missing_drawers` slices at
    /// (`reindex_max_jobs`): `REINDEX_MAX_JOBS` unless the test seam
    /// `set_reindex_max_jobs_for_tests` lowers it. Per coordinator.
    pub(crate) reindex_max_jobs: std::sync::atomic::AtomicUsize,
    /// Test seam: taken and run once by `enqueue_missing_drawers` before a pass
    /// (`set_reindex_pass_start_hook_for_tests`), so a test can run a rival sweep
    /// between the sweep and the pass. Production never sets it; `None` means no
    /// effect.
    pub(crate) reindex_pass_start_hook_for_tests: Option<Box<dyn FnOnce(&mut EstateCoordinator) + Send>>,
    /// The window count of the sub-span budget recall scores under
    /// (`sub_span_budget`): `SubSpanBudget::DEFAULT_MAX_WINDOWS` unless the test
    /// seam `set_sub_span_window_budget_for_tests` lowers it. Per coordinator.
    pub(crate) sub_span_window_budget: std::sync::atomic::AtomicUsize,
    /// The lexical lane's read depth (`lexical_depth`): `LEXICAL_DEPTH` unless
    /// the test seam `set_lexical_depth_for_tests` lowers it. Per coordinator.
    pub(crate) lexical_depth: std::sync::atomic::AtomicUsize,
    /// Per-estate cross-encoder lane: checked when the estate's substores are
    /// wired (`activate_cross_encoder`), loaded by the first rerank, released
    /// when idle, retried after a failed load, or registered by a host or test
    /// (`register_pair_scorer`). `RefCell` because `recall_scored` takes
    /// `&self`, like `dreaming_queues`. Absent until a check runs (and for an
    /// estate that provisions no encoder); removed on close. See
    /// cross_encoder_lifecycle.rs.
    pub(crate) pair_scorers: RefCell<HashMap<EstateHandle, crate::cross_encoder_lifecycle::CrossEncoderLane>>,
    /// The idle-unload and retry-wait values the cross-encoder lifecycle runs
    /// under: the named constants by default, shorter ones from a test.
    pub(crate) cross_encoder_timings: std::cell::Cell<crate::cross_encoder_lifecycle::CrossEncoderTimings>,
    /// Per-estate cross encoder of the bulk lane (whole-pool cross scoring
    /// under the developer signal log), held only when the two compute units
    /// differ (`pair_scorer_for` with `EncoderLane::Bulk`), outside the
    /// lifecycle. Removed on close.
    pub(crate) bulk_pair_scorers: RefCell<HashMap<EstateHandle, Arc<dyn PairScorer>>>,
    /// Per-estate mount state. Set to `Mounted` on open, updated by quiesce/drain,
    /// removed on close.
    mount_states: HashMap<EstateHandle, EstateMountState>,
    // CorpusKit owns the per-estate encode queue, drain worker pool, retry, and HLC
    // (see corpus_kit::corpus_ingest_queue). The coordinator reaches them through
    // `corpus_kits[handle]` and is pure orchestration: it enqueues work and, via the
    // Corpus `on_encoded` callback wired at provision, rolls up the touched LocusKit rooms.
    /// Per-estate unified audit log, minted empty on `open`. Populated by
    /// `set_audit_log` on the hydrate-on-launch path (`open_hydrating`) after
    /// replaying the durable audit trail, and directly by
    /// `append_sensitivity_audit_entry` / `append_grant_audit_entry` on every
    /// sensitivity-unlock and grant-lifecycle write, so a live session sees its
    /// own writes without a hydrate cycle. An estate with no such activity keeps
    /// the empty log for its lifetime. `current_audit_log`, `verify_audit_chain`
    /// and `verify_audit_chain_with_rejections` build a fresh transient log per
    /// call via `hydration::feed_audit_log_from_estate` and do not read this
    /// registry. Read back by the public `audit_log(&self, handle)` getter, the
    /// live-session read path while durability is layered on top via the
    /// `_storagekit_audit` seam.
    audit_logs: HashMap<EstateHandle, crate::audit::UnifiedAuditLog>,
    /// Per-estate recall-scoring matrix tier. Registered by
    /// `register_matrix_tier` (called from `rebuild_derived_accelerators` and
    /// the hydration path), read by the `matrixAware` recall lane. Absent ⇒
    /// all matrix score columns read 0.0, correct for a fresh estate.
    matrix_tiers: HashMap<EstateHandle, Arc<crate::matrix::MatrixTier>>,
    matrix_refresh_workers: HashMap<EstateHandle, Arc<crate::matrix::MatrixRefreshWorker>>,
    matrix_frozen_handles: HashSet<EstateHandle>,
    /// Per-estate graph-centrality caches. Registered by `register_graph_cache`
    /// (called by the dreaming cycle once it has computed per-drawer graph
    /// centrality), read by the `matrixAware` recall lane to populate the `graph`
    /// score column. Absent ⇒ the `graph` column reads 0.0, correct for a fresh
    /// estate with no graph priors.
    graph_caches: HashMap<EstateHandle, Arc<dyn crate::recall::GraphCache>>,
    /// Per-estate learned-preference stores. Registered by
    /// `register_preference_store` (called by the training daemon once Bradley-
    /// Terry / RecallTrace weights are trained), read by the `matrixAware` recall
    /// lane to populate the `preference` score column. Absent ⇒ the `preference`
    /// column reads 0.0, correct for a fresh estate with no preference priors.
    preference_stores: HashMap<EstateHandle, Arc<dyn crate::recall::PreferenceStore>>,
    /// Per-estate host-tree topology providers for the `NodeTreeNative` recall
    /// mode and the structural lens path.
    ///
    /// Populated via `register_node_topology`. When present, `recall_tunnels`
    /// calls `provider.tree_edges(None)` EXACTLY ONCE at the top of the call
    /// (G1 — read-once-and-freeze), keeps the edges whose child resolves to the
    /// queried wing (G5), and unions them as containment edges with the
    /// estate's stored tunnel edges before returning. When absent,
    /// `recall_tunnels` returns only stored tunnels (existing behaviour,
    /// unchanged). Dropped when the estate is closed.
    ///
    /// Topology boundary invariant (G4): this registry stores ONLY the
    /// three-method `NodeTopologyProvider` adapter — no content is accessible
    /// through it. Any node-content need routes through CorpusKit.
    node_topology_providers: HashMap<EstateHandle, Arc<dyn crate::node_topology::NodeTopologyProvider>>,

    /// Per-estate NodeStore references for resolving drawer parent_node_id
    /// to human-readable (wing, room) display names. Populated
    /// alongside the topology provider during `open`. The NodeStore is the
    /// same Arc that backs the SubstrateNodeTopologyProvider, so no extra
    /// database connection is created. Read by `try_resolve_drawer_node_names`,
    /// by every per-room name map (`build_node_name_map`), and by the node-tree
    /// reads (`estate_node_tree`, `wing_container_node_ids`).
    node_stores: HashMap<EstateHandle, Arc<locus_kit::node_store::NodeStore>>,

    /// Per-estate `Storage` references retained for storage-keyed accelerators:
    /// the `capture_batch` open-estate check and the matrix snapshot
    /// store (which loads/persists the matrix tier on disk). Populated during
    /// `open` from `DrawerStore::storage()`, and during hydration by
    /// `open_estate_directly`. Every production drawer store — InMemory, SQLite,
    /// and Postgres — overrides `storage()` to return `Some`, so real estates
    /// always populate this field; only a test/mock store that leaves the trait's
    /// `None` default in place (no backing `Storage`) is absent here, and such a
    /// store correctly gets the no-persistence fallback.
    pub(crate) storages: HashMap<EstateHandle, Arc<dyn Storage>>,
    /// Opaque fault token used by optional migration crates' resume proofs.
    /// Core stores no historical migration state-machine type.
    migration_fault_token: Option<String>,

    /// Per-estate active sync engine entry (ConvergenceKit backend + label).
    ///
    /// Registered via `register_sync_engine`. When present, `sync_state_token`
    /// queries `engine.state()` and formats the canonical `sync:` field token.
    /// When absent, `sync_state_token` returns `"local-only"`.
    ///
    /// `SyncEngineEntry` pairs the engine (erased behind the `SyncEngine` trait)
    /// with the human-readable backend name ("none", "cloudkit", "federation").
    /// Callers supply the name at registration time because Rust trait objects
    /// cannot recover the concrete type name. Dropped when the estate is closed.
    sync_engines: HashMap<EstateHandle, SyncEngineEntry>,

    /// Per-estate dreaming queue handles.
    ///
    /// Lazy-mounted in `ensure_dreaming_queue` for explicit mounts, duties,
    /// checkpoints, an external-origin scored recall on a non-frozen handle
    /// that queues a job, or the recall-trace writer (the readers' drain). Non-frozen SQLite handles open the same per-estate `queue.sqlite`
    /// that the encode and signals streams use, isolated by `stream_id = "dreaming"`.
    /// Frozen handles use a transient queue for the handle without opening that
    /// sibling. InMemory and PostgreSQL estates also use transient queues. A stale handle
    /// (closed or never opened) gets no entry.
    ///
    /// The `HLCGenerator` is paired with the queue so dreaming jobs carry a
    /// monotone HLC stamp. nodeID derivation: first four estate UUID bytes
    /// big-endian → u32 → cast to i32.
    ///
    /// The queue also carries the `"recall-trace"` stream: one job per
    /// external-origin recall, written into `recall_trace` by
    /// `write_recall_trace_jobs`.
    ///
    /// `RefCell` provides interior mutability so `ensure_dreaming_queue` and
    /// `send_recall_queue_job` can operate on `&self` — matching `recall_scored`'s
    /// `&self` signature (which has many callers and must not become `&mut self`).
    /// The coordinator is not `Sync`-shared across threads for per-estate mutable
    /// state — it is accessed under the transport's lock — so `RefCell` is sound
    /// here (no concurrent mutable borrows).
    ///
    /// No `DrainLease` is held: the lease belongs to the drainer, not to enqueue.
    /// Dropped in `close` alongside all other per-estate registries.
    pub(crate) dreaming_queues: RefCell<HashMap<EstateHandle, (queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>, substrate_types::hlc::HLCGenerator)>>,
    /// Duties this process has queued and not yet drained, per estate: the
    /// single-occupancy guard for `enqueue_duty` (brain/duty_queue.rs).
    pub(crate) duty_queued: crate::brain::duty_queue::DutyQueued,
    pub(crate) pending_retrain_reasons: RefCell<HashMap<EstateHandle, crate::brain::duty_queue::RetrainBasisReason>>,
    /// Claim leases held for jobs claimed through `claim_duty_jobs` and not yet
    /// completed, per estate (brain/duty_claim_lease.rs). Dropped in `close`.
    pub(crate) duty_claim_leases: crate::brain::duty_claim_lease::DutyClaimLeases,
    /// Whether this open's last recorded retrain (`reindex_corpus`, or
    /// `record_retrain_outcome`) completed (`false`: a budget was reached and
    /// the serving basis kept), per estate. While it is
    /// `false` the resident does not queue the retrain on its own cadence.
    /// Dropped in `close`.
    pub(crate) last_reindex_completed: RefCell<HashMap<EstateHandle, bool>>,
    /// Host-supplied batch limits per estate (brain/duty_queue.rs `DutyLimits`).
    pub(crate) duty_limits: crate::brain::duty_queue::DutyLimitsByHandle,
    /// Recall signal log path per estate (recall_signal_log.rs); absent →
    /// no log is written. Developer builds only (feature `developer`).
    #[cfg(feature = "developer")]
    pub(crate) signal_logs: std::cell::RefCell<HashMap<EstateHandle, (String, Option<String>)>>,
    /// The incremental duty census per open estate (brain/duty_census.rs):
    /// the audit cursor last folded, the duties whose count may have
    /// changed, and the last count per duty. Dropped in `close`.
    pub(crate) duty_census: crate::brain::duty_census::DutyCensusByHandle,
    pub(crate) foreground_gate: crate::brain::foreground_gate::ForegroundGate,
    /// The anomaly sweep's retained owed set per open estate
    /// (brain/anomaly_flag_sweep.rs): listed from the tree once per open,
    /// fed by the audit fold and the dirty marks, drained at settle.
    /// Dropped in `close`.
    pub(crate) anomaly_sweep_owed: crate::brain::anomaly_flag_sweep::AnomalySweepOwedByHandle,
    pub(crate) fact_vector_cursors: RefCell<HashMap<EstateHandle, String>>,
    /// The span-encode duty's retired-fact sweep cursor per open estate
    /// (fact_vectors.rs `run_fact_vector_batch`): the last holder id the
    /// previous sweep read, so the next sweep reads the holders after it and
    /// a holder whose delete keeps failing cannot hold back the holders
    /// behind it. Absent → the sweep starts at the lowest holder id. In
    /// memory only: a restart starts from the lowest id again. Dropped in
    /// `close`.
    pub(crate) retired_fact_sweep_cursors: RefCell<HashMap<EstateHandle, String>>,
    pub(crate) facts_backfill_cursors: RefCell<HashMap<EstateHandle, String>>,
    /// The background fact pass of an import tail (AriaMcpKit's JSON import
    /// below the reindex cap), per open estate: its serial, its thread once
    /// spawned (so a caller can join it, `take_fact_vector_pass_thread`),
    /// and whether another import tail asked for a pass while it ran. See
    /// fact_vectors.rs `begin_fact_vector_pass`. Dropped in `close`, which
    /// detaches the thread; before its next page the thread finds its serial
    /// no longer current (`fact_vector_pass_is_current`) and ends, reopened
    /// estate or not.
    pub(crate) fact_vector_passes: RefCell<HashMap<EstateHandle, crate::fact_vectors::FactVectorPass>>,
    /// Source of `FactVectorPass::serial`: incremented per pass begun.
    pub(crate) fact_vector_pass_serial: std::cell::Cell<u64>,
    /// The background recall-trace writer's Calm back-off per open estate
    /// (`write_queued_recall_traces`): (passes without progress, next attempt
    /// in epoch ms). Present only while backing off; a pass that writes a job
    /// or finds nothing queued removes it. Dropped in `close`.
    pub(crate) recall_trace_write_calm: RefCell<HashMap<EstateHandle, (u32, i64)>>,

    // ── Recall degradation test seams (P1 fail-loud contract) ──
    //
    // Each field is single-use: taken on the first recall call that checks it;
    // subsequent calls behave normally. Gated behind
    // `#[cfg(any(test, feature = "test-seams"))]` so they compile to nothing in
    // production builds: zero footprint on the non-test path. Never set in production code.

    /// Test-only: when `Some`, the Hamming vector lane returns this error string
    /// instead of calling `VectorStore::find_nearest`. Taken once; cleared on use.
    /// `RefCell` allows the seam to be consumed from `&self` without requiring
    /// callers to hold `&mut`.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_vector_hamming_error: std::cell::RefCell<Option<String>>,

    /// Test-only: when `Some`, `Corpus::embed` in the multi-lane path returns
    /// this error string instead of computing an embedding. Taken once; cleared on use.
    /// `RefCell` allows the seam to be consumed from `&self`.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_embed_error: std::cell::RefCell<Option<String>>,

    /// Test-only: when `Some`, the next scored recall's by-id candidate load
    /// (the union-best pool load, the Hybrid/CorpusOnly extra-id load) fails
    /// with this message. Taken once.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_pool_get_drawers_error: std::cell::RefCell<Option<String>>,

    /// Test-only: when `Some`, the next recall-trace job enqueue fails with
    /// this message. Taken once.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_recall_trace_enqueue_error: std::cell::RefCell<Option<String>>,

    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_recall_trace_insert_error: std::cell::RefCell<Option<(String, Option<i64>)>>,

    /// Test-only: when `true`, the next committed recall-trace transaction
    /// leaves its jobs for release instead of replying Done. Taken once.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_recall_trace_ack_loss: std::cell::Cell<bool>,

    /// The union-best fetch cache per open estate (recall_fetch.rs,
    /// RECALL-PLAN-01 § 8.1): the last two fetched pools, served to a later
    /// call with the same fetch key within the window while the generation
    /// below is unchanged. Dropped by every generation bump and in `close`.
    pub(crate) recall_fetch_caches: std::cell::RefCell<HashMap<EstateHandle, crate::recall_fetch::RecallFetchCache>>,
    /// The recall mutation generation per estate, bumped by every write verb,
    /// duty run and registration that can change what a recall reads.
    pub(crate) recall_generations: std::cell::RefCell<HashMap<EstateHandle, u64>>,
    /// The reads the last union-best recall on each estate made.
    pub(crate) last_recall_read_counts: std::cell::RefCell<HashMap<EstateHandle, crate::recall_fetch::RecallReadCounts>>,
    pub(crate) room_rollup_watches: RefCell<HashMap<EstateHandle, Arc<RoomRollupWatch>>>,

    pub(crate) span_encoder_maker: std::cell::RefCell<Option<crate::SpanEncoderMaker>>,
    pub(crate) pair_scorer_maker: std::cell::RefCell<Option<crate::PairScorerMaker>>,

    // Transient encode-ingest failure injection is
    // `CorpusContentEngine::arm_ingest_failure_hook` (corpus_kit::content_engine),
    // reached via `corpus_for(handle)`; the engine's drain fires it.
}

// Tests live in coordinator/tests.rs (see its header for the single-provider note).
#[cfg(test)]
mod tests;
