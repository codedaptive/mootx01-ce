//! HNSW graph persistence tests.
//!
//! Covers the persistence contract:
//!
//!   Persist and restart: After rebuild, assert `hnsw_graph` row count > 0
//!     and that a fresh store opened on the same SQLite estate loads the graph
//!     without rebuilding (`hnsw_build_count == 0`). Results must match.
//!
//!   Absent-graph fallback: A store with no persisted graph (hnsw_graph table empty) falls
//!     back to exact scan immediately. No inline build fires on the query path;
//!     `hnsw_build_count` stays at 0.
//!
//!   No delete resurrection: Tombstone a vector while the graph is on disk. Reopen a fresh
//!     store. Assert the deleted item is NOT returned as a live neighbour.
//!
//! HNSW threshold is set to 10 so tests activate the HNSW path without 5,000 vectors.
//! SplitMix64HP (local struct, seed-per-test) ensures deterministic corpora without
//! colliding with the unit-test seeds in engine/hnsw_index/tests/.

mod membership_fixture;
mod rebuild_and_destroy;
mod tombstone_recall;
mod layer_rejection;
mod blob_rejection;
mod hcf1_compact_index_zero;
mod hcf2_reload;
mod hcf3_corrupt_layer;
mod hcf4_endpoint_identity;
mod restart_proofs;
mod delete_resurrection;
mod load_reconcile;
mod reconciled_load;

use membership_fixture::*;

use std::sync::Arc;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use persistence_kit::Storage;
use uuid::Uuid;
use synapsekit::{engine::metric::FloatMetric, VectorPayload, VectorPayloadInput, VectorStore};

const MODEL_ID: &str = "hnsw-persist-model";
// HNSW threshold lowered to 10 so tests activate the HNSW path without 5,000 vectors.
const HNSW_THRESHOLD: u32 = 10;
// Number of vectors inserted by the persist-and-restart and delete-resurrection tests (above threshold).
const N: usize = 20;
const FILED_AT: i64 = 1_700_000_000;

// ── SplitMix64HP RNG (local copy — avoids cross-suite seed collisions) ────────

struct SplitMix64HP {
    state: u64,
}

impl SplitMix64HP {
    fn new(seed: u64) -> Self {
        SplitMix64HP { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 11) as f32 * (1.0_f32 / (1u64 << 53) as f32)
    }
}

// ── Storage helpers ───────────────────────────────────────────────────────────

/// Construct a SQLite-backed storage for the given file path.
fn make_sqlite_storage(path: &str) -> Arc<dyn Storage> {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"))
}

/// Open a VectorStore with HNSW threshold 10 on the given SQLite file.
/// Opens the schema on the storage (idempotent for subsequent opens on same DB).
fn open_store(path: &str) -> VectorStore {
    let storage = make_sqlite_storage(path);
    VectorStore::open_with_hnsw_threshold(storage, HNSW_THRESHOLD)
        .expect("open VectorStore")
}

/// Insert `count` random 4-d float vectors into `store` for MODEL_ID.
/// Uses SplitMix64HP with `seed` so the corpus is deterministic.
fn insert_random_float_vectors(store: &VectorStore, count: usize, seed: u64) {
    let mut rng = SplitMix64HP::new(seed);
    for i in 0..count {
        let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
        let payload = VectorPayload::from_f32(&floats);
        store
            .add_payload(
                &format!("item-{}", i),
                0,
                &payload,
                MODEL_ID,
                "1",
                FILED_AT,
            )
            .expect("add float payload");
    }
}

/// A fresh SQLite path `<prefix>_<uuid>.db` inside its own scratch directory.
/// The caller binds the returned `TempDir` for the whole test: dropping it, on
/// return or on panic, removes the database with its `-wal` / `-shm` files.
fn scratch_db(prefix: &str) -> (tempfile::TempDir, String) {
    let scratch = tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir");
    let path = scratch
        .path()
        .join(format!("{prefix}_{}.db", Uuid::new_v4()))
        .to_string_lossy()
        .to_string();
    (scratch, path)
}
