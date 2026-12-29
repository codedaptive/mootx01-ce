use std::sync::Arc;
use engram_lib::Engram;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{VectorPayloadInput, VectorStore};
use uuid::Uuid;

pub(crate) const FILED_AT: i64 = 1_700_000_000;

pub(crate) fn sqlite_storage(path: &str) -> Arc<dyn Storage> {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(cfg).expect("open SQLite"))
}

pub(crate) fn open_schema(storage: &Arc<dyn Storage>) {
    storage
        .open(&VectorStore::schema_declaration())
        .expect("open schema");
}

pub(crate) fn scratch_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir")
}

pub(crate) fn versioned_v1() -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: "versioned".to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&Engram::new(0, 0, 0, 0)),
        model_id: "test-model".to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    }
}

pub(crate) fn versioned_v2() -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: "versioned".to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&Engram::new(7, 0, 0, 0)),
        model_id: "test-model".to_string(),
        model_version: "2".to_string(),
        filed_at_ms: FILED_AT,
    }
}

pub(crate) fn live_versioned_slots(store: &VectorStore) -> Vec<(String, u32, String, String)> {
    let snap = store.resident_snapshot_for_testing();
    (0..snap.count)
        .filter(|&i| !snap.is_tombstoned(i))
        .map(|i| &snap.keys[i])
        .filter(|k| k.item_id == "versioned" && k.model_id == "test-model")
        .map(|k| {
            (
                k.item_id.clone(),
                k.vector_index,
                k.model_id.clone(),
                k.model_version.clone(),
            )
        })
        .collect()
}

pub(crate) fn assert_one_live_final_revision(store: &VectorStore) {
    let live = live_versioned_slots(store);
    assert_eq!(
        live.len(),
        1,
        "exactly one live slot must hold versioned/test-model; live slots: {live:?}"
    );
    assert_eq!(
        live[0].3, "2",
        "the live slot must hold model_version \"2\"; live slots: {live:?}"
    );

    let at_v2 = store
        .find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 10)
        .expect("find at v2 payload");
    assert_eq!(
        at_v2.len(),
        1,
        "query at the v2 payload must return 1 hit; got {} hits: {at_v2:?}",
        at_v2.len()
    );
    assert_eq!(at_v2[0].item_id, "versioned");
    assert_eq!(at_v2[0].distance, 0);

    let at_zero = store
        .find_nearest(&Engram::new(0, 0, 0, 0), "test-model", 10)
        .expect("find at zero probe");
    assert_eq!(
        at_zero.len(),
        1,
        "query at the zero probe must return 1 hit (v2 at distance 3); got {} hits: {at_zero:?}",
        at_zero.len()
    );
    assert_eq!(at_zero[0].item_id, "versioned");
    assert_eq!(at_zero[0].distance, 3);
}
