//! In-memory backend. Stored in a single `Mutex<State>` for simplicity.
//! RowStore, BlobStore and AuditLog views are thin wrappers that hold and
//! lock the same `Arc<Mutex<State>>`; the StorageObserver view holds the hubs.
//!
//! No persistence between process runs; this backend exists for tests and
//! rapid iteration. The SQLite and PostgreSQL backends (sqlite.rs, postgres.rs)
//! share the same trait surface.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod apply_migrations_inner;
mod apply_operation;
mod apply_schema;
mod checked_version;
mod column_index;
mod compare_typed_values;
mod evaluate_predicate;
mod evaluate_predicate_3v;
mod hlc_cmp;
mod in_memory_audit_log;
mod in_memory_blob_store;
mod in_memory_observer;
mod in_memory_row_store;
mod in_memory_storage;
mod keep_columns;
mod materialize_generated;
mod non_null;
mod predicate_comparison_null;
mod predicate_eq;
mod predicate_numeric_order;
mod predicate_order;
mod register_declared_indexes;
mod sqlite_integer_cast;
mod state;
mod stored_eq;
mod stored_row_key;
mod table;

pub use in_memory_storage::InMemoryStorage;
pub(crate) mod migration_exports {
    pub use super::in_memory_storage::inmemory_run_admitted_ladder;
}
pub(crate) use predicate_comparison_null::predicate_comparison_null;
pub(crate) use predicate_numeric_order::predicate_numeric_order;
pub(crate) use sqlite_integer_cast::sqlite_integer_cast;
