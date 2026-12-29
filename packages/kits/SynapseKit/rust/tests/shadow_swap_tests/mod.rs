//! Shadow-swap generation tests.
//!
//! Lifecycle properties and four interrupt cases for the shadow-swap
//! contracts (SPEC B-16 to B-16c).
//!
//! ## Lifecycle assertions
//! - shadow rows are invisible before publish
//! - crash mid-build recovery (reopen serves old generation)
//! - publish atomicity across models, interrupted-flip rollback, and
//!   publish idempotence (re-run has no effect)
//! - reclaim is resumable; a later pass is a no-op (idempotent)
//! - post-swap coherence — last_served_graph_generation == published gen
//!           AND hnsw_build_count == 0 (graph loaded, not rebuilt) AND
//!           hnsw_index_resident (residency probe, necessary but not sufficient)
//!
//! ## Interrupted-lifecycle cases
//! - crash mid shadow build: partial shadow rows written + registry 'building' → reopen serves old gen
//! - publish completes, then reopen: the one new-generation row is returned
//!   (the test builds the serving graph, and publish rebuilds it for the new
//!   generation; after reopen, the one row is below HNSW threshold 5, so exact
//!   search answers without building a graph; no crash is injected)
//! - rebuild after a swap: a standalone rebuild → hnsw_build_count advances
//! - recall across a swap: same content before and after swap → recall unchanged
//!
//! ## Additional coverage
//! - peak shadow storage bytes > 0 after shadow write
//! - shadow-only items invisible to find_by_keyword and recent_item_ids
//! - a single add_payload made while the swap's graph is resident and no
//!   float index is built reaches that graph (new row and replaced vector)
//! - a batch add_payloads that replaces a row updates the swap's resident graph
//!   under DiskBacked, as under RamResident
//! - a query-path HNSW load that reaches its install while a publish flip is
//!   open installs no graph (SPEC B-13h install guard)

mod rng;
mod fixtures;
mod fault_rows;
mod fault_storage;

mod shadow_visibility;
mod crash_recovery;
mod reopen_coherence;
mod atomic_publish;
mod interrupted_flip;
mod reclaim;
mod interrupt_cases;
mod single_write_after_swap;
mod resident_graph_after_swap;
mod rolled_back_flip;
mod rolled_back_flip_indexes;
mod flip_window;
mod in_flip_generation;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use persistence_kit::{
    AuditLog, BackendConfiguration, BlobStore, EstateConfiguration,
    IsolationLevel, ResidencyHint, RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome,
    SqliteStorage, Storage, StorageError, StorageObserver,
    StorageResult, StorageRow, StorageTransaction,
    TypedValue,
};
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use uuid::Uuid;
use synapsekit::{engine::metric::FloatMetric, VectorPayload, VectorPayloadInput, VectorStore};

use rng::*;
use fixtures::*;
use fault_rows::*;
use fault_storage::*;

// HNSW threshold lowered to 5 so tests activate the HNSW path without many vectors.
const HNSW_THRESHOLD: u32 = 5;
const FILED_AT: i64 = 1_700_000_000;
const MODEL_A: &str = "shadow-model-a";
