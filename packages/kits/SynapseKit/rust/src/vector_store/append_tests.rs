// codechi:test rit
//! The write-behind binary path appends to the resident array without
//! cloning it, whatever the array's size.
//!
//! In-crate rather than under `tests/` because the clone counter is a
//! `cfg(test)` seam of `ResidentVectorArray`.

use super::*;
use crate::engine::resident::array_clone_count;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use persistence_kit::inmemory::InMemoryStorage;

const FILED_AT: i64 = 1_700_000_000;

fn engram(i: u64) -> Engram {
    Engram::new(i, i.wrapping_mul(3), i.wrapping_mul(5), i.wrapping_mul(7))
}

/// A sidecar-backed SQLite store inside its own scratch directory. The caller
/// binds the returned `TempDir` for the whole test: dropping it, on return or
/// on panic, removes the database, its -wal / -shm files and the sidecar.
pub(super) fn open_store() -> (tempfile::TempDir, VectorStore) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let db = scratch.path().join(format!("vk_append_{}.db", Uuid::new_v4()));
    let vec = scratch.path().join(format!("vk_append_{}.vec", Uuid::new_v4()));
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    (scratch, VectorStore::new(storage, Some(vec)))
}

fn items(range: std::ops::Range<u64>) -> Vec<(String, Engram)> {
    range.map(|i| (format!("item-{i}"), engram(i + 1))).collect()
}

/// Batched writes into a store whose resident index already serves searches
/// never clone the resident array.
#[test]
fn add_vectors_batches_do_not_clone_the_resident_array() {
    let (_scratch, store) = open_store();
    store.add_vectors(&items(0..500), "m", "1", FILED_AT).unwrap();
    // A search between batches, as a live encode run does.
    store.find_nearest(&engram(3), "m", 3).unwrap();

    let before = array_clone_count();
    for b in 0..20u64 {
        let first = 500 + b * 5;
        store.add_vectors(&items(first..first + 5), "m", "1", FILED_AT).unwrap();
        store.find_nearest(&engram(first + 1), "m", 1).unwrap();
    }
    assert_eq!(array_clone_count() - before, 0, "batched appends must not clone the array");
    let hit = store.find_nearest(&engram(600), "m", 1).unwrap();
    assert_eq!(hit[0].item_id, "item-599");
}

/// A run of single `add_vector` writes does not clone the array either.
#[test]
fn single_add_vector_does_not_clone_the_resident_array() {
    let (_scratch, store) = open_store();
    store.add_vectors(&items(0..300), "m", "1", FILED_AT).unwrap();
    let before = array_clone_count();
    for i in 300..340u64 {
        store.add_vector(&format!("item-{i}"), &engram(i + 1), "m", "1", FILED_AT).unwrap();
    }
    assert_eq!(array_clone_count() - before, 0);
}

/// `add_vectors` leaves the same live rows and search results as one
/// `add_vector` per element, including a re-write and a repeated item.
#[test]
fn add_vectors_matches_sequential_add_vector() {
    let (_scratch_seq, seq) = open_store();
    let (_scratch_bat, bat) = open_store();
    let first = items(0..30);
    for (id, e) in &first {
        seq.add_vector(id, e, "m", "1", FILED_AT).unwrap();
    }
    bat.add_vectors(&first, "m", "1", FILED_AT).unwrap();

    let mut second: Vec<(String, Engram)> =
        vec![("item-3".into(), engram(900)), ("item-4".into(), engram(901))];
    second.extend(items(30..40));
    second.push(("item-40".into(), engram(1000)));
    second.push(("item-40".into(), engram(1001)));
    for (id, e) in &second {
        seq.add_vector(id, e, "m", "1", FILED_AT).unwrap();
    }
    bat.add_vectors(&second, "m", "1", FILED_AT).unwrap();

    for probe in [1u64, 3, 4, 17, 40, 900, 1001] {
        let x = seq.find_nearest(&engram(probe), "m", 5).unwrap();
        let y = bat.find_nearest(&engram(probe), "m", 5).unwrap();
        let fx: Vec<_> = x.iter().map(|h| (h.item_id.clone(), h.distance)).collect();
        let fy: Vec<_> = y.iter().map(|h| (h.item_id.clone(), h.distance)).collect();
        assert_eq!(fx, fy, "probe {probe}");
    }
}

/// Two immediate memory-only writes at one logical position (item_id,
/// vector_index, model_id) leave one live binary slot. The second write is at
/// model_version "2", and the logical position excludes model_version, so the
/// second write replaces the first and the live count stays at 1 (SPEC B-3e).
/// `live_binary_count` is private state, read the way `write_mirror_tests.rs`
/// reads `live_float_counts`.
#[test]
fn memory_only_immediate_revision_keeps_live_binary_count_at_one() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    let store = VectorStore::new_no_sidecar(storage);

    let revision = |model_version: &str, blocks: u64| VectorPayloadInput {
        item_id: "versioned".to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&Engram::new(blocks, 0, 0, 0)),
        model_id: "test-model".to_string(),
        model_version: model_version.to_string(),
        filed_at_ms: FILED_AT,
    };
    store.add_payloads(&[revision("1", 0)]).expect("add v1");
    store.add_payloads(&[revision("2", 7)]).expect("add v2");

    assert_eq!(
        store.state.lock().expect("state lock").live_binary_count,
        1,
        "v2 must replace v1 at the same logical position"
    );
}
