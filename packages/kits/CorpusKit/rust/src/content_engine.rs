// content_engine.rs: the module index plus the `CorpusContentEngine` struct, whose private fields the child impl files read; it stays over 150 lines for that reason.
//! The canonical indexing and recall engine.
//!
//! Every derived row — BM25 postings, vector items, checkpoints — is
//! keyed by the canonical content ID (the Drawer ID in attached mode).
//! No chunk identity lane, no translation map, no copied text. Text is
//! resolved BY ID at work time; `ContentIndexJob` payloads carry
//! id/revision/digest/cursor only; a stale job is rejected with
//! `StaleRevision` without advancing the checkpoint. Vector writes are
//! exact-key scoped and every representation is claimed under the
//! "corpus" consumer in the `VectorRepresentationClaims` ledger.
//!
//! Provider slots are built by `build_slot`, the machinery `Corpus` also
//! uses: one engine, not a fork.

use crate::basis_store::{BasisStore, PersistedBasis};
use crate::candidate_window;
use crate::content::{
    CorpusContentChange, CorpusContentId, CorpusContentRecord, CorpusContentSource,
};
use crate::corpus::{
    Corpus, CorpusPathReason, EmbeddingModelConfig, EncodeSpeed,
    ProviderSlot, TrainingPathDecision,
};
use crate::corpus_provider_counts_store::{
    CorpusProviderCountsStore, PersistedCounts, PersistedCountsReference,
};
use crate::document_store::CorpusDocumentStore;
use crate::engine::inverted_index_store::InvertedIndexStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::index_state_operational::{
    coverage_mask_bit_offset, fresh_checkpoint_bitmap, setting_coverage_slot,
    INDEX_BIT_HAS_DENSE_TEXT,
};
use crate::index_state_store::{CorpusIndexState, CorpusIndexStateStore};
use crate::schema_profile::{
    attached_declaration, standalone_declaration, CorpusContentConfiguration,
    CorpusIndexUnitPolicy, CorpusOperatingMode,
};
use crate::tokenizer::default_keyword_tokens;
use crate::trainable_embedding_basis::{RetrainingBudget, RetrainingOutcome, TrainableEmbeddingBasis};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use synapsekit::{
    EmbeddingProvider, RIRepresentation, VectorExactKey, VectorPayload, VectorPayloadInput,
    VectorRepresentationClaims, VectorRepresentationKey, VectorStore,
};

/// The whole-record dense float surface of the engine: per-signal nearest and
/// farthest recall, the discrimination signal, the float re-embed of one
/// record and the forced store-error test seams. Lives in `content_engine/float_lane.rs`.
mod float_lane;

/// The drain clock type and its epoch-milliseconds reading. Lives in `content_engine/drain_clock.rs`.
mod drain_clock;
pub use drain_clock::DrainClock;
pub(crate) use drain_clock::epoch_millis;

/// `CorpusContentEngine::with_drain_clock`. Lives in `content_engine/with_drain_clock.rs`.
mod with_drain_clock;
mod with_claim_gate;

/// `CorpusContentEngine::engine_mode`. Lives in `content_engine/engine_mode.rs`.
mod engine_mode;

/// The one-pass reindex gate, its seams, the settle's choice of owed models and its per-record slot filter: `content_engine/` `reindex_pass_gate.rs`, `reindex_pass_tries.rs`, `before_settle_gate.rs`, `young_grown_model_ids.rs`, `settle_record_filter.rs`.
mod reindex_pass_gate;
mod reindex_pass_tries;
mod before_settle_gate;
mod young_grown_model_ids;
mod settle_record_filter;
mod settle_owed;

/// The reindex pass's basis publication with its generation and the in-memory
/// restore of the serving bases on an unpublished exit; the pass serves
/// `reindex` and the young-basis settle. Lives in `content_engine/basis_publication.rs`.
mod basis_publication;

/// `CorpusContentEngine::reindex_publish_seams` and the seams that arm it,
/// `arm_reindex_kill_before_publish` and `set_before_reindex_publish`. Lives in
/// `content_engine/reindex_publish_seams.rs`.
#[cfg(feature = "test-seams")]
mod reindex_publish_seams;

/// `CorpusContentEngine::publish_busy_refusals`. Lives in
/// `content_engine/publish_busy_refusals.rs`.
#[cfg(feature = "test-seams")]
mod publish_busy_refusals;

/// `StagedBases` and the install and restore of the serving providers it
/// records. Lives in `content_engine/staged_bases.rs`.
mod staged_bases;
use staged_bases::StagedBases;

/// The memory of content whose queue job was replied `Blocked`. Lives in `content_engine/blocked_content.rs`.
mod blocked_content;

/// The desired representation claims, their registration and the claim rule they follow: `content_engine/` `desired_claims.rs`, `desired_claim_keys.rs`.
mod desired_claims;
mod desired_claim_keys;
pub(crate) use desired_claim_keys::desired_claim_keys;

/// The provider coverage backfill. Lives in `content_engine/backfill_coverage.rs`.
mod backfill_coverage;

/// `DrainWrites`, the index writes a queue-drain batch parks, and its `for_batch`. Lives in `content_engine/drain_writes.rs`.
mod drain_writes;
pub(crate) use drain_writes::DrainWrites;

/// The training entries, the young-basis settle, the retrain-owed and provider-train-owed reads and the counts restore-miss probe: `content_engine/` `first_ingest_train_if_needed.rs`, `train_trainable_slots.rs`, `settle_young_basis_if_grown.rs`, `basis_retrain_owed.rs`, `provider_train_owed.rs`, `counts_restore_misses.rs`.
mod first_ingest_train_if_needed;
mod train_trainable_slots;
mod settle_young_basis_if_grown;
mod basis_retrain_owed;
mod provider_train_owed;
mod counts_restore_misses;

/// The public value types: `content_engine/` `corpus_evidence.rs`, `corpus_content_hit.rs`, `content_index_job.rs`, `content_index_job_kind.rs`, `slot_scope.rs`, `keyword_reindex_report.rs`.
mod corpus_evidence;
mod corpus_content_hit;
mod content_index_job;
mod content_index_job_kind;
mod slot_scope;
mod keyword_reindex_report;
pub use corpus_evidence::CorpusEvidence;
pub use corpus_content_hit::CorpusContentHit;
pub use content_index_job::ContentIndexJob;
pub use content_index_job_kind::ContentIndexJobKind;
pub use slot_scope::SlotScope;
pub use keyword_reindex_report::KeywordReindexReport;

/// The engine's shared constants. Lives in `content_engine/engine_constants.rs`, with the five public constants one per file in `content_engine/engine_constants/`.
mod engine_constants;
use engine_constants::INDEX_UNIT_KEY_SEPARATOR;
pub use engine_constants::{
    CLAIMED_LANES, CLAIMS_CONSUMER, CONTENT_ENGINE_INDEX_VERSION, DEFAULT_REEMBED_CHUNK_SIZE,
    WRITE_TRANSACTION_RECORDS,
};
pub(crate) use engine_constants::FEED_CURSOR_ROW_ID;

/// The hook callback types. Lives in `content_engine/engine_hook_types.rs`, with the three types one per file in `content_engine/engine_hook_types/`.
mod engine_hook_types;
pub use engine_hook_types::{ContentBackfillFaultHook, ContentIngestFailureHook, ContentOnEncoded};

/// Standalone passage ranges, their keys and the key separator: `content_engine/` `passage_ranges.rs`, `passage_key_separator.rs`.
#[cfg(feature = "standalone-passages")]
mod passage_ranges;
#[cfg(feature = "standalone-passages")]
mod passage_key_separator;
#[cfg(feature = "standalone-passages")]
pub use passage_ranges::{passage_ranges, PASSAGE_KEY_SEPARATOR};
#[cfg(feature = "standalone-passages")]
use passage_ranges::passage_key;

/// The keyword text of a record and the parse of a derived-row item key: `content_engine/` `lexical_index_text.rs`, `content_id_from_item_key.rs`.
mod lexical_index_text;
mod content_id_from_item_key;
pub use lexical_index_text::lexical_index_text;
pub use content_id_from_item_key::content_id_from_item_key;
use content_id_from_item_key::evidence_from_item_key;

/// The host's physical memory, read by provider training admission. Lives in `content_engine/physical_memory_bytes.rs`.
mod physical_memory_bytes;
use physical_memory_bytes::physical_memory_bytes;

/// One provider's training job and its prepared state: `content_engine/` `provider_training_job.rs`, `provider_training_job/prepared_provider_training.rs`.
mod provider_training_job;
use provider_training_job::{PreparedProviderTraining, ProviderTrainingJob};

mod engine_declarations;
mod engine_former_ids;
mod engine_open;
mod open_with_policy;

/// The standalone ingest, queue plumbing accessors, hooks and reads: `content_engine/` `engine_hooks.rs`, `engine_reads.rs`.
mod engine_hooks;
mod engine_reads;

/// Recall index destruction, provider reconciliation, the provider-train duty's work and the provider generation token: `content_engine/` `recall_index_admin.rs`, `reconcile_configured_providers.rs`, `train_and_attest_providers.rs`.
mod recall_index_admin;
mod reconcile_configured_providers;
mod train_and_attest_providers;

/// Direct indexing and the whole-content batch kernel: `content_engine/` `index_content.rs`, `index_whole_content_batch.rs`.
mod index_content;
mod index_whole_content_batch;

/// Changes, queue jobs and the queue batch commit: `content_engine/` `apply_change.rs`, `queue_job.rs`, `commit_queue_batch.rs`.
mod apply_change;
mod queue_job;
mod commit_queue_batch;

/// One record's index work, its units and its derived rows: `content_engine/` `index_record.rs`, `prepare_index_record.rs`, `replace_units.rs`, `derived_state.rs`.
mod index_record;
mod prepare_index_record;
mod replace_units;
mod derived_state;
mod release_retained_shared_rows;

/// The feed cursor, the training constants and fault seams: `content_engine/feed_cursor.rs`.
mod feed_cursor;

/// The training pass and its pieces: `content_engine/` `training_path_decisions.rs`, `try_counts_path_for_job.rs`, `prepare_provider_training.rs`, `train_trainable_slots_impl.rs`.
mod training_path_decisions;
mod try_counts_path_for_job;
mod prepare_provider_training;
mod train_trainable_slots_impl;

/// Coverage counts, provider generations and configuration fingerprints: `content_engine/configuration_fingerprint.rs`.
mod configuration_fingerprint;

/// The reindex entry points, the owned shadows and the pass: `content_engine/` `reindex_entry.rs`, `budgeted_reindex.rs`, `reindex_impl.rs`.
mod reindex_entry;
mod budgeted_reindex;
mod reindex_impl;

/// Maintained counts, their persistence and the direct index commit: `content_engine/` `counts_persistence.rs`, `commit_direct_index.rs`.
mod counts_persistence;
mod commit_direct_index;

/// Recall and the BM25 queries: `content_engine/` `recall.rs`, `bm25_queries.rs`.
mod recall;
mod bm25_queries;
mod keyword_index_residency;

/// The canonical-ID indexing/recall engine. One engine serves BOTH
/// operating modes; only the content source and configuration differ.
pub struct CorpusContentEngine {
    storage: Arc<dyn Storage>,
    /// The storage instance's shared estate clocks, used for the QUEUE clock only
    /// (submission stamps). In every mode the engine never reads or seeds the
    /// chunk clock and never reads the chunks table.
    pub(crate) estate_clocks: Arc<crate::estate_clock::EstateClocks>,
    configuration: CorpusContentConfiguration,
    source: Arc<dyn CorpusContentSource>,
    pub(crate) inverted_index: Arc<InvertedIndexStore>,
    pub(crate) rebuild_duty: Mutex<Option<Arc<crate::bm25_rebuild_duty::BM25RebuildDuty>>>,
    vector_store: Arc<VectorStore>,
    basis_store: BasisStore,
    counts_store: CorpusProviderCountsStore,
    index_state: CorpusIndexStateStore,
    coverage_store: crate::provider_coverage_store::CorpusProviderCoverageStore,
    provider_configuration_store:
        crate::provider_configuration_store::CorpusProviderConfigurationStore,
    claims: VectorRepresentationClaims,
    slots: Vec<ProviderSlot>,
    queue_state: Mutex<Option<crate::content_engine_queue::ContentQueueState>>,
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) lease_trace: Arc<crate::content_engine_queue::DrainLeaseTrace>,
    /// Process-local drain progress: finished jobs, and phases of a batch that finished one.
    /// Direct indexing never advances this counter; it is not persisted.
    pub(crate) drain_progress: AtomicU64,
    /// Counter at the most recent busy-failed pass; earlier ticks cannot re-arm a wait.
    pub(crate) drain_busy_failure: AtomicU64,
    /// A failed counts/checkpoint transaction must rehydrate maintained counts
    /// before any durable queue reference is attempted again.
    counts_reload_required: AtomicBool,
    /// Invocation counter used only by selected-signal execution proofs.
    #[cfg(feature = "test-seams")]
    bm25_query_invocation_count: std::sync::atomic::AtomicUsize,
    /// Serializes identity admission, durable reference/checkpoint commit, and
    /// the corresponding in-memory fold at the queue batch boundary.
    counts_commit_lock: Mutex<()>,
    /// One reindex pass at a time on this engine: held from a pass's Find step
    /// (`owned_building_shadows`) through `settle_owned_shadows`. A second pass
    /// would find the live pass's building shadow as its own, resume it and end
    /// it, and the live pass's publish would then refuse.
    reindex_pass: Mutex<()>,
    /// Reindex calls waiting for `reindex_pass`, for the test seam
    /// `reindex_pass_waiters`.
    #[cfg(feature = "test-seams")]
    reindex_pass_waiters: std::sync::atomic::AtomicUsize,
    /// Settle attempts to take `reindex_pass`, for the test seam
    /// `reindex_pass_tries`.
    #[cfg(feature = "test-seams")]
    reindex_pass_tries: std::sync::atomic::AtomicUsize,
    /// GLK's room-rollup coordination hook (fired with Drawer IDs, the unit's
    /// session id and its encode-end instant from `drain_clock`).
    on_encoded: Mutex<Option<ContentOnEncoded>>,
    /// The drain clock: read once per drain unit, after the batch commits, for
    /// the on-encoded instant only.
    drain_clock: DrainClock,
    pub(crate) claim_gate: Option<Arc<dyn queuekit::QueueClaimGate>>,
    /// Declared encode speed. Sizes the embed concurrency.
    encode_speed: Mutex<EncodeSpeed>,
    /// Test-only drain failure-injection hook.
    ingest_failure_hook: Mutex<Option<ContentIngestFailureHook>>,
    /// Content IDs whose queue job was replied `Blocked` — retry budget spent
    /// on a non-busy failure — mapped to the job kind that failed. A Blocked
    /// reply is terminal in the queue (the job leaves both frontiers), so
    /// this is the only record that the content still owes its index work;
    /// `ingest_blocked_owed` reads it against the durable index state. The
    /// second field is the permanent refusal that blocked the job at once
    /// (`CorpusKitError::is_permanent_refusal`), or None when the retry budget
    /// was spent; `ingest_refused_content` reads it.
    blocked_content: Mutex<HashMap<String, (ContentIndexJobKind, Option<CorpusKitError>)>>,
    /// Test-only single-use forced float store error (default slot).
    forced_float_error: Mutex<Option<String>>,
    /// Test-only single-use provider opt-out for the default float slot.
    #[cfg(feature = "canonical-test-seams")]
    forced_float_provider_opt_out: AtomicBool,
    /// Test-only training fault seams (crash-boundary suites).
    train_fault_after_model: Mutex<Option<String>>,
    train_fault_before_commit_model: Mutex<Option<String>>,
    /// Test-only one-shot kill of a reindex pass just before its publish.
    #[cfg(feature = "test-seams")]
    reindex_kill_before_publish: AtomicBool,
    /// Test-only one-shot mark that the armed kill took a pass, so its entry
    /// point returns the outcome without settling the owned shadows.
    #[cfg(feature = "test-seams")]
    reindex_killed: AtomicBool,
    /// Test-only hook run just before a reindex pass's publish transaction.
    #[cfg(feature = "test-seams")]
    before_reindex_publish: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// Test seam: runs in a young-basis settle after it decides to retrain and
    /// before it goes to the reindex gate (`set_before_settle_gate`).
    #[cfg(feature = "test-seams")]
    before_settle_gate: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// Test-only count of busy refusals the publish commit has met.
    #[cfg(feature = "test-seams")]
    publish_busy_refusals: AtomicU64,
    /// Test-only backfill fault hook (crash-boundary suites).
    backfill_fault_hook: Mutex<Option<ContentBackfillFaultHook>>,
    /// In-memory cache of the global basis-generation counter. Loaded from
    /// `corpus_bitmap_generation` at engine open; bumped in-memory after each
    /// `train_trainable_slots` call. All bitmap coverage writes stamp this value.
    current_basis_generation: AtomicI64,
    /// Records per chunk of the whole-estate re-embed (`reindex`): one chunk
    /// is embedded across all cores at once, then written
    /// `WRITE_TRANSACTION_RECORDS` records per commit. Large enough that the
    /// per-chunk bookkeeping vanishes against the work itself; small enough
    /// that a chunk's prepared rows stay bounded in memory (a record's RI
    /// float row is about 8 KB, so 20,000 records hold roughly 160 MB). A
    /// crash loses at most the open slice; its records keep their old
    /// checkpoint and coverage and are redone.
    reembed_chunk_size: AtomicUsize,
    /// Nanoseconds spent in the parallel embed phase / the durable-write
    /// phase of whole-content batches, summed over the engine's lifetime.
    /// Read by the re-embed bench to split compute from writes.
    batch_embed_nanos: AtomicU64,
    batch_write_nanos: AtomicU64,
    /// Training-path decision seam, keyed by model_id. Reset at the
    /// start of every `train_trainable_slots` call. Tests use this to assert
    /// that the counts path (not corpus path) was taken, without re-reading
    /// corpus text.
    training_path_decisions: Mutex<BTreeMap<String, TrainingPathDecision>>,
}

#[cfg(test)]
#[path = "content_engine_claims_tests.rs"]
mod claims_tests;

#[cfg(test)]
mod training_admission_tests;

#[cfg(test)]
mod attached_accounting_foundation_tests;
