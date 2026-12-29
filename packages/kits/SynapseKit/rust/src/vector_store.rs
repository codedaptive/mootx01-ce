// Over 150 lines: the module doc (73 lines), its imports, which the child modules share through `use super::*`, `pub struct VectorStore` with its doc, and one `mod` line per piece.
//! VectorStore — persistence-kit-backed CRUD over the `vectors` table.
//!
//! Schema (version 7; `schema_declaration()` is the authoritative form):
//!
//!   vectors (
//!     id             UUID PRIMARY KEY,
//!     item_id        TEXT NOT NULL,        -- owning item id
//!     vector_index   INTEGER NOT NULL,     -- 0 for single-vector; token index for ColBERT
//!     model_id       TEXT NOT NULL,
//!     model_version  TEXT NOT NULL,
//!     kind           INTEGER NOT NULL,     -- VectorKind raw value (0 binary, 1 float32, 2 int8, 3 container)
//!     dim            INTEGER NOT NULL,     -- number of logical elements
//!     payload        BLOB NOT NULL,        -- raw bytes (Engram wire form for Binary)
//!     scale          REAL,                 -- dequantisation scale for Int8; NULL otherwise
//!     filed_at       TIMESTAMP NOT NULL,
//!     ext            JSON,                 -- nullable; span rows store their span metadata here
//!     generation     INTEGER NOT NULL DEFAULT 0  -- shadow-swap generation of the row
//!   )
//!   UNIQUE(item_id, vector_index, model_id, generation)
//!
//!   Also: `hnsw_graph` (the float-lane HNSW graph, one row per node per
//!   layer, stamped with the generation it indexes) and `vector_generations`
//!   (the shadow-swap registry).
//!
//! Convenience API for the binary and typed-payload paths:
//! - `add_vector` / `get_vector` / `vectors_for_item` wrap the binary
//!   Engram path for callers that don't need multi-vector or float lanes.
//! - `add_payload` / `get_payload` expose the general typed-payload path.
//!
//!
//! HOT-PATH WIRING: `find_nearest` scans a resident `ResidentVectorArray`
//! via a size-threshold policy:
//!
//!   - Below `mih_threshold` live binary vectors (default 50_000): routes
//!     through `BruteForceIndex` (O(N) exact scan).
//!   - At or above threshold: promotes to `MIHIndex` (sub-linear
//!     EXACT Hamming KNN, Norouzi & Fleet CVPR 2012).
//!
//! Both indexes are EXACT. `MIHIndex.search == BruteForceIndex.search`
//! bit-for-bit on identical inputs; the §1.10 MIH test vectors of
//! docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md and SYNAPSEKIT_SPEC C-14
//! (top-K boundary ties on the shared fixture) pin it.
//! Results are identical regardless of which index is active.
//!
//! FLOAT LANE HNSW ROUTING: `find_nearest_float` uses a separate
//! size-threshold policy:
//!
//!   - Below `hnsw_threshold` live float32 vectors (default 5,000): routes
//!     through `FloatBruteForceIndex` (O(N) exact scan).
//!   - At or above threshold: cosine queries can use `HNSWIndex`
//!     (approximate NN, Malkov & Yashunin 2018); L2 and dot use exact search.
//!     A test checks ≥90% recall@10 for one corpus-vector probe in a seeded
//!     200-vector corpus.
//!
//! `find_farthest_float` ALWAYS uses `FloatBruteForceIndex`: anti-similarity
//! with HNSW requires a full-graph scan and provides no speed benefit.
//!
//! Ordinary writes mirror the binary indexes. Caller-supplied transaction
//! batches install through post-commit notifications, never at staging. During a
//! deferred-index burst (`begin_deferred_index` / `publish_resident_index`),
//! pending binary records wait for publication or an intermediate flush before
//! becoming searchable. The size-threshold policy
//! (`select_index`) swaps `is_mih_active` when `live_binary_count` crosses
//! `mih_threshold`. Default band count M16 (§1.6: m ≈ b/log2(n); at 50k
//! log2(50000) ≈ 15.6, nearest conformance value is 16).
//!
//! I-7 satisfied: all Hamming arithmetic routes through the active index →
//! EngramLib → SubstrateKernel (four-way conformance-gated). VectorStore
//! does not reimplement Hamming distance.
//!
//! Telemetry: emits `synapsekit.*` metrics via IntellectusLib when
//! monitoring is enabled. Off by default; off-path cost is one
//! AtomicBool load.

use crate::engine::brute_force::BruteForceIndex;
use crate::engine::float_brute_force::FloatBruteForceIndex;
use crate::engine::float_scan::{
    distance_from_bytes, float_scan_page_rows, plan_page, scan_under_stable_serving_generation,
    FloatScanTopK, PageEnd, FLOAT_SCAN_COLUMNS, FLOAT_SCAN_GENERATION_ATTEMPTS,
    FLOAT_SCAN_PAGE_BUDGET_BYTES,
};
use crate::engine::hnsw_index::{
    GraphRow, HNSWIndex, HNSW_DEFAULT_THRESHOLD, HNSW_M0, HNSW_MAX_PERSISTED_LAYER,
};
use crate::engine::key::VectorRecordKey;
use crate::engine::metric::{DenseMetric, FloatMetric};
use crate::engine::mih::{MIHBandCount, MIHIndex};
use crate::engine::payload::{VectorKind, VectorPayload};
use crate::engine::resident_store::{GenerationStamp, ResidentArrayStore};
use crate::engine::seam::{DenseIndex, MetadataFilter};
use crate::error::SynapseKitError;
use engram_lib::Engram;
use intellectus_lib::{StatSample, report};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use persistence_kit::observer::{StorageEvent, TableChange};
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, IndexDeclaration, Migration, OrderClause,
    OrderDirection, ResidencyHint, SchemaDeclaration, SchemaKitRenameOutcome, SchemaOperation,
    IsolationLevel, RowStore, Storage, StoragePredicate, StorageRow, TableDeclaration, TypedValue,
    with_transaction, ResidentMemoryLedger, escape_like_literal,
};
use uuid::Uuid;

// Encoder span rows (int8 lane): the write/read/delete/reclaim surface over
// the same `vectors` table. A child module so it reaches this module's private
// fields and helpers (`storage`, `state`, `serving_generation`) without
// widening their visibility.
#[path = "ri_representation.rs"]
pub mod ri_representation;
mod span_vectors;
mod direct_spans;
pub use direct_spans::SpanVectorHit;
mod container_vectors;
mod get_payload;
mod vectors_for_item;
mod exact_key_columns;
mod decode_exact_key;
mod vector_positions;
mod delete_undecodable_vectors;
mod has_serving_vectors;
mod vector_keys;
mod shared_registry;
mod resident_float_indices;
use resident_float_indices::ResidentFloatIndices;
mod serving_float_rows;
use serving_float_rows::ServingFloatRow;
mod shadow_payload_history;
use shadow_payload_history::ShadowPayloadHistory;
mod shadow_admission;
pub(crate) use shadow_admission::{shadow_admission, ShadowAdmission};
mod shadow_admission_state;
mod shadow_busy;
pub(crate) use shadow_busy::SHADOW_BUSY;
mod ordinary_permit;
mod shadow_exclusive;
mod shadow_session;
mod shadow_sessions;
mod session_for_rows;
mod shadow_session_state;
mod shadow_effect;
mod shadow_operation;
pub(crate) use shadow_session::ShadowSession;
use shadow_session::{session_for_rows, ShadowEffect};
mod claim_session;
pub(crate) use claim_session::claim_session;
mod shadow_mutation_rows;
mod shadow_mutation;
#[cfg(test)]
mod shared_registry_tests;
#[cfg(test)]
mod append_tests;
#[cfg(test)]
mod open_scans_tests;
#[cfg(test)]
mod float_coherence_tests;
#[cfg(test)]
mod hnsw_install_guard_tests;
#[cfg(test)]
mod write_mirror_tests;
mod stored_vector;
mod vector_match;
mod vector_match_eq;
mod vector_match_ord;
mod vector_match_partial_ord;
mod vector_payload_input;
mod vector_exact_key;
mod deferred_pending_limit;
mod incremental_compaction_interval;
mod incremental_publish_limit;
mod payload_query_id_chunk;
mod swap_hnsw_rebuild_attempts;
mod serving_payloads;
mod hot_state;
mod registry_flip_window;
mod hnsw_membership_stamp;
#[cfg(test)]
mod hnsw_install_site;
mod hnsw_rebuild_outcome;
#[cfg(test)]
mod write_mirror_site;
mod durable_mutation;
mod decode_payload;
mod decode_stored_vector;
mod prepare_schema_ledger_for;
mod row_predicate;
mod session_effects;
mod commit_observer;
mod commit_inventory;
mod commit_staging;
mod recovery;
mod commit_notifications;
mod notification_rows;
mod schema_ledger;
mod schema_declaration;
mod constructors;
mod open;
mod upsert;
mod binary_mirror;
mod committed_mirror;
mod add_vectors;
mod add_payload;
mod add_payloads;
mod write_payload_batch;
mod deferred_index;
mod publish_resident;
mod deferred_flush;
mod snapshot_merge;
mod payload_reads;
mod find_nearest;
mod find_nearest_float;
mod float_queries;
mod find_by_keyword;
mod destroy_all_vectors;
mod recent_item_ids;
mod delete_all_vectors;
mod replace_model_vectors;
mod binary_rebuild;
mod delete_vectors;
mod reconcile_model_vectors;
mod ensure_index_built;
mod float_table_scan;
mod scan_float_pages;
mod hnsw_rebuild;
mod rebuild_hnsw_index_attempt;
mod hnsw_graph_rows;
mod load_hnsw_graph;
mod residency_probes;
mod ensure_float_index_built;
mod float_records;
mod serving_gen_predicate;
mod generation_routing;
mod binary_records;
mod sidecar_count_matches;
mod tombstones;
mod begin_shadow_generation;
mod publish_shadow_generation;
mod abandon_shadow_generation;
mod shadow_probes;
mod reclaim_superseded_generations;
mod reclaim_model;
mod flip_epochs;
mod interleave_seams;
mod generation_lookup;
pub use container_vectors::{CentroidVectorContribution, ContainerVectorRow, ContainerVectorWrite};
pub use span_vectors::{
    SpanVectorInput, SpanVectorRow, StrictSpanVectorMalformedRow,
    StrictSpanVectorSnapshot, SpanVectorWrite,
};
pub use stored_vector::StoredVector;
pub use vector_match::VectorMatch;
pub use vector_payload_input::VectorPayloadInput;
pub use vector_exact_key::VectorExactKey;
use deferred_pending_limit::DEFERRED_PENDING_LIMIT;
use incremental_compaction_interval::INCREMENTAL_COMPACTION_INTERVAL;
use incremental_publish_limit::INCREMENTAL_PUBLISH_LIMIT;
use payload_query_id_chunk::PAYLOAD_QUERY_ID_CHUNK;
use swap_hnsw_rebuild_attempts::SWAP_HNSW_REBUILD_ATTEMPTS;
use serving_payloads::ServingPayloads;
use hot_state::HotState;
use registry_flip_window::RegistryFlipWindow;
use hnsw_membership_stamp::HnswMembershipStamp;
#[cfg(test)]
pub(crate) use hnsw_install_site::HnswInstallSite;
use hnsw_rebuild_outcome::HnswRebuildOutcome;
#[cfg(test)]
pub(crate) use write_mirror_site::WriteMirrorSite;
use durable_mutation::DurableMutation;
use decode_payload::decode_payload;
use decode_stored_vector::{decode_stored_vector, decode_stored_vector_light};
pub(crate) use prepare_schema_ledger_for::prepare_schema_ledger_for;
use row_predicate::row_predicate;

// ── VectorStore ───────────────────────────────────────────────────────────

/// persistence-kit-backed CRUD over the `vectors` table.
///
/// Thread-safety: the hot-path resident array is protected by a `Mutex`.
/// The `Storage` handle is `Arc<dyn Storage>` and is assumed thread-safe
/// by the PersistenceKit contract.
///
/// The `vectors` table is the durable source of truth. The resident array is a
/// regenerable cache initially loaded from a validated .vec sidecar or the table.
/// Ordinary writes mirror resident state; caller-supplied transaction batches
/// install through post-commit notifications, not at staging. Publication can
/// rebuild the cache on the same handle. `find_nearest` drains eligible pending
/// notifications before searching the resident array.
pub struct VectorStore {
    storage: Arc<dyn Storage>,
    admission: Arc<ShadowAdmission>,
    state: Arc<Mutex<HotState>>,
    /// Serializes publication and notification installation, never durable writers.
    publication_lock: Arc<Mutex<()>>,
    mutation_finished: Arc<Condvar>,
    /// Dropping the owning store disconnects the worker's timed wait. The worker
    /// holds only weak references between drains, so it cannot keep an estate alive.
    observer_shutdown: Mutex<Option<Sender<()>>>,
    /// Live float32 count per modelID above which `HNSWIndex` activates for
    /// `find_nearest_float`. Below this count `FloatBruteForceIndex` is used.
    hnsw_threshold: u32,
    /// Rows per page of the float table scan when non-zero; zero means the
    /// byte-budget default (`float_scan_page_rows`). A test sets it to put
    /// page boundaries inside a small table.
    #[cfg(any(test, feature = "test-support"))]
    float_scan_page_rows_override: std::sync::atomic::AtomicUsize,
}
