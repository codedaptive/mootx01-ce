// Chunked basis persistence tests, one subject per child module (declared at the end of this file).
//! Chunked basis persistence: Rust tests for the multi-part
//! write+read path that lifts the 1 GB SQLite single-bind ceiling.
//!
//! ## What is tested
//!
//!   1. Single-part round-trip: a basis that fits within the chunk limit is
//!      stored as exactly one row (part_index 0) and loads back intact.
//!   2. Multi-part round-trip: a basis larger than the chunk limit is split
//!      into multiple rows and reassembled byte-for-byte on load.
//!   3. Part-count correctness: the number of rows stored equals
//!      ceil(basis_bytes / chunk_byte_limit).
//!   4. Upsert replaces all parts: a second upsert with a different byte count
//!      deletes the old rows and writes only the new ones; no orphaned parts.
//!   5. Upsert from N to M parts: the part set is exactly the new set.
//!   6. delete_all removes all rows including multi-part bases.
//!   7. Metadata consistency: every part row carries the same trained_at_secs
//!      and trained_chunk_count as the first row.
//!   8. Empty basis: stored as a single empty row (part_index 0), loads back
//!      as an empty Vec.
//!   9. Transaction-scoped upsert_into works correctly for multi-part bases.
//!  10. Multiple provider keys coexist: each loads its own basis.
//!  11. Close and reopen on the same file (a second SQLite connection that
//!      registers the declaration before reading).
//!
//! All tests use a `chunk_byte_limit` of 16 bytes (via `BasisStore::with_chunk_limit`)
//! so the multi-part path is exercised without allocating large blobs.

use corpus_kit::{BasisStore, PersistedBasis};
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, IsolationLevel, OrderClause,
    SqliteStorage, Storage, StoragePredicate, TypedValue,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

const TEST_CHUNK_LIMIT: usize = 16;
const NOW_SECS: i64 = 1_750_000_000;
const MODEL_ID: &str = "test-model-v1";
const MODEL_VERSION: &str = "1.0.0";

/// A unique on-disk SQLite path inside a scratch directory. The directory,
/// with the file and its `-wal` / `-shm` siblings, goes when the guard drops.
fn scratch_path() -> (String, ScratchDir) {
    let scratch = ScratchDir::new("chunks");
    (scratch.file("estate.sqlite3"), scratch)
}

fn open_storage(path: &str) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite"))
}

fn migrate_and_store(storage: &Arc<dyn Storage>) -> BasisStore {
    storage
        .migrate(&BasisStore::schema_declaration())
        .expect("migrate");
    BasisStore::with_chunk_limit(storage.clone(), TEST_CHUNK_LIMIT)
}

/// Deterministic byte pattern: position mod 251 (a prime) so each chunk
/// has a distinct and checkable byte sequence, cheap to generate.
fn make_basis(size: usize) -> Vec<u8> {
    (0..size).map(|i| (i % 251) as u8).collect()
}

fn make_row(basis: Vec<u8>, chunk_count: usize) -> PersistedBasis {
    PersistedBasis {
        model_id: MODEL_ID.to_string(),
        model_version: MODEL_VERSION.to_string(),
        basis,
        trained_at_secs: NOW_SECS,
        trained_chunk_count: chunk_count,
    }
}

mod round_trip;
mod upsert;
mod delete_and_metadata;
mod provider_keys;
mod reopen;
