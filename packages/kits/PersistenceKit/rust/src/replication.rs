//! Storage replication primitive — §5 full-snapshot flush/hydrate.
//!
//! CONTRACT:
//!   - Schema gate: source and destination must be at the same per-kit schema
//!     version. No auto-migration. The `current_schema_version_for(kit_id)`
//!     method returns the version recorded for a specific kit, so a multi-kit
//!     estate gates each kit independently. A backend whose schema ledger is
//!     absent reads 0 there; a failed ledger read is an error, not 0.
//!   - Atomicity: the entire destination write is wrapped in a serializable
//!     transaction. A failure mid-flush leaves the destination at its prior
//!     consistent state (the InMemory backend snapshot-restores on error;
//!     the SQLite backend rolls back via ROLLBACK; PostgreSQL rolls back via
//!     ROLLBACK).
//!   - Row snapshot: all rows in schema.tables are copied verbatim (including
//!     tombstoned and append-only rows). Generated columns are FILTERED OUT
//!     before upsert — the destination backend recomputes them from the base
//!     columns. Writing a generated column would error in SQLite/PostgreSQL.
//!   - Idempotent upsert: conflict_columns is table.primary_key, NOT the
//!     RowHandle.key (which is a random UUID differing between runs).
//!   - Audit copy: _storagekit_audit is NOT in schema.tables. It is copied
//!     via a separate audit_log().iterate() → append_batch() path.
//!   - Blob copy: full-snapshot enumerates all keys via BlobStore::list_keys(),
//!     reads each blob, and writes it to the destination inside the same
//!     serializable transaction as rows and audit events. Fail-loud: if a key
//!     present in list_keys() returns None from get() (TOCTOU gap — concurrent
//!     delete between enumeration and read), the entire flush aborts with
//!     ReplicationError::StorageFailure. The caller may retry. An empty blob
//!     (zero bytes) is a valid blob and is preserved correctly.
//!   - TypedValue is copied verbatim (no coercion).
//!   - HLC watermark: the max HLC seen across all row HLC columns and audit
//!     events is returned in ReplicationCursor.
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod flush;
mod hydrate;
mod replicate;
mod replicate_full;
mod replication_cursor;
mod replication_error;
mod snapshot_source;

pub use flush::flush;
pub use hydrate::hydrate;
pub use replicate::replicate;
pub use replication_cursor::ReplicationCursor;
pub use replication_error::ReplicationError;

// MARK: - Tests

#[cfg(test)]
mod replication_tests;
