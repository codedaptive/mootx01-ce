//! Model-scoped scans of the resident binary lane.
//!
//! Item ids sort first in a record key, so records filed by item interleave
//! across models (`item-0` of A, B, C, then `item-1` of A, B, C). The resident
//! array lays each model's slots out together, so a scan scoped to one model
//! visits that model's slots and no others. `model_scan_slot_count` is the
//! count of slots such a scan visits; these tests pin it to the model's own
//! slot count with two or more models interleaved. They also pin the `.vec`
//! format change that carries the layout: a sidecar written in the earlier
//! interleaved layout is rebuilt from the table on open.
//!
//! The Swift twin is ModelContiguityTests.swift; test names correspond (R-14).

mod model_scoped_scan;
mod interleaved_batches;
mod old_format_sidecar;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use synapsekit::engine::mih::MIHBandCount;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{VectorPayloadInput, VectorStore};
use uuid::Uuid;

const FILED_AT: i64 = 1_700_000_000;
const MODELS: [&str; 3] = ["model-a", "model-b", "model-c"];

/// Deterministic binary engram for vector number `i`.
fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

/// One vector per model for every item in `items`, in item order, so the
/// models interleave exactly as the keys sort.
fn interleaved_inputs(items: std::ops::Range<usize>) -> Vec<VectorPayloadInput> {
    let mut batch = Vec::new();
    for i in items {
        for (m, model) in MODELS.iter().enumerate() {
            batch.push(VectorPayloadInput {
                item_id: format!("item-{i:05}"),
                vector_index: 0,
                payload: VectorPayload::from_engram(&engram(i * MODELS.len() + m)),
                model_id: (*model).to_string(),
                model_version: "1".to_string(),
                filed_at_ms: FILED_AT,
            });
        }
    }
    batch
}

fn scratch_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir")
}

fn sqlite_storage(path: &Path) -> Arc<dyn Storage> {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    storage
}

fn memory_storage() -> Arc<dyn Storage> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    storage
}

fn sidecar_path(dir: &Path) -> PathBuf {
    dir.join(format!("contiguity_{}.vec", Uuid::new_v4()))
}

/// Slots of `model` in the resident array, live or not.
fn own_slots(snap: &synapsekit::engine::resident::ResidentVectorArray, model: &str) -> usize {
    snap.keys.iter().filter(|k| k.model_id == model).count()
}

/// True when every slot a scan scoped to `model` visits holds `model`.
fn scan_visits_only(snap: &synapsekit::engine::resident::ResidentVectorArray, model: &str) -> bool {
    snap.model_runs(model).all(|run| run.into_iter().all(|slot| snap.keys[slot].model_id == model))
}
