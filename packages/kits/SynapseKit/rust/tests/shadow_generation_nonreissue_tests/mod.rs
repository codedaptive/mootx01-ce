//! Shadow generation numbers are never reissued.
//!
//! Abandoning a shadow keeps its number as a high-water mark in the
//! `vector_generations` registry: the row becomes (serving, abandoned number,
//! 'abandoned'). The next `begin_shadow_generation` allocates
//! max(serving, shadow_generation) + 1, so a number handed out once is never
//! handed out again, in the same process or after a reopen. An 'abandoned' row
//! is not a building shadow: publish ignores it, reclaim keeps it, writes land
//! at the serving generation, and `building_shadow_generations` omits it.

mod raw_reads;

mod never_reissues;
mod high_water_mark;

use std::sync::Arc;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use uuid::Uuid;
use synapsekit::{VectorPayload, VectorStore};

use raw_reads::*;

const FILED_AT: i64 = 1_700_000_000;

/// A fresh SQLite path inside its own scratch directory. The caller binds the
/// returned `TempDir` for the whole test, so the database and its sidecars are
/// removed when the test ends.
fn tmp_db() -> (tempfile::TempDir, String) {
    let scratch = tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir");
    let path = scratch
        .path()
        .join(format!("vk_nr_{}.db", Uuid::new_v4()))
        .to_string_lossy()
        .to_string();
    (scratch, path)
}

/// Open a VectorStore on the SQLite file at `path` and keep a handle to its
/// storage for raw row queries.
fn open_store_with_storage(path: &str) -> (VectorStore, Arc<dyn Storage>) {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    let store = VectorStore::open_with_hnsw_threshold(Arc::clone(&storage), 100_000)
        .expect("open VectorStore");
    (store, storage)
}

/// Insert one Float32 row at the model's current write generation.
fn add_float(store: &VectorStore, item_id: &str, floats: &[f32], model_id: &str) {
    store
        .add_payload(
            item_id,
            0,
            &VectorPayload::from_f32(floats),
            model_id,
            "v1",
            FILED_AT,
        )
        .expect("add float payload");
}

/// The shadow generation `begin_shadow_generation` allocates for `model_id`.
fn begin(store: &VectorStore, model_id: &str) -> Option<i64> {
    store
        .begin_shadow_generation(&[model_id])
        .expect("begin shadow")
        .get(model_id)
        .copied()
}
