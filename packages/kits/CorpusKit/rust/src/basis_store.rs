// basis_store.rs: the module index plus the `BasisStore` struct, whose private fields the child impl files read (the content_engine.rs pattern; a child file named basis_store.rs would repeat the module's name).
//! BasisStore: persistence-kit-backed `corpus_provider_basis` table.
//! Persists a trained distributional provider's serialized basis blob so the dense
//! lane is trained-ready immediately after a process restart, without re-running
//! training on every open.
//!
//! ## Why chunked storage
//!
//! SQLite's `SQLITE_LIMIT_LENGTH` caps a single bound value at ~1 GB. A
//! large-vocabulary (≥122 k term) corpus produces a basis blob that
//! approaches or exceeds this cap. Binding one giant blob to
//! `sqlite3_bind_blob` therefore fails with `SQLITE_TOOBIG`, which surfaces
//! as `backendError("bind blob")`. Chunking splits the blob into parts of at
//! most `CHUNK_SIZE_LIMIT` bytes before storage and reassembles them on load.
//! Part identity is carried by `part_index` (0-based), which is also the
//! third component of the composite primary key.
//!
//! ## Schema (one row per (model_id, model_version, part_index))
//!
//!   corpus_provider_basis (
//!     model_id            TEXT NOT NULL,
//!     model_version       TEXT NOT NULL,
//!     part_index          INTEGER NOT NULL DEFAULT 0,  -- chunk sequence number
//!     basis               BLOB NOT NULL,               -- chunk bytes
//!     trained_at          TIMESTAMP NOT NULL,          -- TEXT ISO8601, never REAL
//!     trained_chunk_count INTEGER NOT NULL,
//!     ext                 JSON                         -- forward-compat slot (nullable, v2); NULL in 1.0
//!   )  PRIMARY KEY (model_id, model_version, part_index)
//!
//! ## Why each column
//!
//!   - model_id / model_version: the basis is valid only for the exact provider
//!     it was trained for; keying the row by this tuple makes the load query
//!     unambiguous and matches the (model_id, model_version) every vector row
//!     is keyed under.
//!   - part_index: 0-based chunk sequence number. All parts for the same
//!     provider key are loaded in ascending part_index order and concatenated.
//!     A single-chunk basis has exactly one row at index 0.
//!   - basis: one chunk of the serialized basis blob — raw little-endian bytes,
//!     so BLOB (not TEXT) avoids a lossy encoding round-trip.
//!   - trained_at: WHEN the basis was last (re)trained. TIMESTAMP maps to TEXT
//!     ISO8601 at the SQLite layer (schema invariant: human readability, string
//!     sortability, timezone correctness) — NEVER REAL/Unix-timestamp on disk.
//!     The value is the caller's `now` (determinism), never `SystemTime::now()`.
//!     Stored identically on every part row for the same provider key.
//!   - trained_chunk_count: chunks the basis was trained on, the staleness anchor for
//!     growth-threshold retraining. INTEGER, not a Bool flag: there are no Bool stored
//!     columns in this schema. Stored identically on every part row for the same provider
//!     key.
//!
//! ## Write path
//!
//! `upsert` deletes all existing part rows for the provider key, then inserts
//! fresh part rows for each chunk — all within one serializable transaction.
//! This delete-then-insert pattern ensures:
//!   (a) No orphaned part rows from a prior basis persist on retrain.
//!   (b) The new basis becomes visible atomically (no torn read).
//!
//! ## Read path
//!
//! `load` queries all rows for (model_id, model_version) ordered by
//! part_index ascending and concatenates the `basis` columns. Metadata
//! (trained_at, trained_chunk_count) is read from the first part row.
//!
//! ## Schema history
//!
//!   v2: single-blob row; PRIMARY KEY (model_id, model_version). Added
//!       nullable ext JSON column for forward-compat.
//!   v3: adds part_index; PRIMARY KEY becomes (model_id, model_version,
//!       part_index). Removes the 1 GB single-bind ceiling.
//!       The v2 -> v3 step is kept for schema protocol correctness.
//!
//! Layering: this store lives in core `corpus-kit` and depends only on
//! persistence-kit, exactly like `BundleStore`. It never depends on
//! `corpus-kit-providers` — the blob bytes are opaque here; only the
//! trainable provider (reached through the `TrainableEmbeddingBasis` seam)
//! interprets them.

use std::sync::Arc;

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The basis blob is produced by the codec via the
// TrainableEmbeddingBasis seam; this store only persists and returns
// the opaque bytes. It computes nothing.
// ─────────────────────────────────────────────────────────────────

pub(crate) mod basis_meta_table;
mod chunk_size_limit;
mod constructors;
mod decode_trained_at_secs;
mod delete_all;
mod load;
mod parse_iso8601_utc;
mod persisted_basis;
mod schema_declaration;
mod trained_chunk_count;
mod upsert;

use basis_meta_table::basis_meta_table;
pub use chunk_size_limit::CHUNK_SIZE_LIMIT;
use decode_trained_at_secs::decode_trained_at_secs;
pub(crate) use parse_iso8601_utc::parse_iso8601_utc;
pub use persisted_basis::PersistedBasis;

/// Storage for a trained embedding provider's serialized basis blob.
///
/// Blobs are split into parts of at most `chunk_byte_limit` bytes to avoid
/// SQLite's `SQLITE_LIMIT_LENGTH` ceiling (~1 GB per bound value). Each part
/// is one row; `load` reassembles them in `part_index` order.
///
/// One logical basis per (model_id, model_version). `upsert` writes/replaces
/// all parts; `load` reads them back reassembled; `delete_all` wipes every
/// basis row as part of `Corpus::destroy_recall_index`. The store interprets
/// none of the bytes — only the trainable provider does, via the
/// `TrainableEmbeddingBasis` seam.
pub struct BasisStore {
    storage: Arc<dyn persistence_kit::Storage>,
    /// Per-instance chunk ceiling. Defaults to `CHUNK_SIZE_LIMIT`; tests pass
    /// a small value (e.g. 64 bytes) to exercise multi-part paths cheaply.
    chunk_byte_limit: usize,
}
