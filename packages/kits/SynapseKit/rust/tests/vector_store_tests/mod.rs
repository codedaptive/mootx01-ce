//! Tests for the `VectorStore` -- persistence-kit-backed CRUD over
//! the `vectors` table.
//!
//! Schema uses `item_id`,
//! `vector_index`, `kind`, `dim`, `payload`, `scale`.
//! UNIQUE(item_id, vector_index, model_id, generation).

mod round_trip;
mod find_nearest;
mod find_by_keyword;
mod recent_and_column_projection;
mod sqlite_reopen;
mod sidecar_reopen;
mod schema_declaration;
mod hnsw_routing;
mod batch_reads;
mod delete_vector;

use engram_lib::Engram;
use std::sync::Arc;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use uuid::Uuid;
use synapsekit::{engine::metric::FloatMetric, VectorStore};

const FILED_AT_1: i64 = 1_700_000_000;
const FILED_AT_2: i64 = 1_700_000_100;
const FILED_AT_3: i64 = 1_700_000_200;

fn fresh_store() -> VectorStore {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    VectorStore::open(storage).expect("open")
}

// ---------------------------------------------------------------------------
// find_nearest / find_by_keyword
// ---------------------------------------------------------------------------

/// Seed a 4-row corpus. Hamming distance from the zero probe equals
/// popcount(engram), so expected sort order is alpha < bravo < charlie < delta.
fn seed_corpus(store: &VectorStore, model_id: &str) {
    let entries: &[(&str, u64)] = &[
        ("alpha-doc",   0x1),
        ("bravo-doc",   0x3),
        ("charlie-doc", 0x7),
        ("delta-doc",   0xF),
    ];
    for (item, bits) in entries {
        let engram = Engram::new(*bits, 0, 0, 0);
        store
            .add_vector(item, &engram, model_id, "1.0.0", FILED_AT_1)
            .expect("seed add_vector");
    }
}
