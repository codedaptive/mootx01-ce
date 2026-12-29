use std::sync::Arc;
use persistence_kit::{BackendConfiguration, EstateConfiguration, ResidencyHint, SqliteStorage, Storage};
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::storage::{IsolationLevel, StorageTransaction};
use synapsekit::{FloatMetric, VectorPayloadInput, VectorStore};
use synapsekit::engine::payload::VectorPayload;
use uuid::Uuid;

#[test]
fn caller_store_batch_reaches_lane_only_after_commit() {
    const MODEL: &str = "caller-batch";
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: scratch.path().join("vectors.db").to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
    });
    cfg.residency_hint = ResidencyHint::RamResident;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).unwrap());
    let store = VectorStore::open_with_hnsw_threshold(storage.clone(), 1).unwrap();
    store.add_payload("seed", 0, &VectorPayload::from_f32(&[1.0, 0.0]), MODEL, "1", 1).unwrap();
    store.rebuild_hnsw_index(MODEL).unwrap();
    store.find_nearest_float(&[1.0, 0.0], MODEL, 1, FloatMetric::Cosine).unwrap();
    store.publish_resident_index().unwrap();
    let builds = store.hnsw_build_count_for(MODEL);
    for (id, vector, commit) in [("rolled-back", [0.0, -1.0], false), ("committed", [0.0, 1.0], true)] {
        let batch = [VectorPayloadInput { item_id: id.into(), vector_index: 0,
            payload: VectorPayload::from_f32(&vector), model_id: MODEL.into(), model_version: "1".into(), filed_at_ms: 1 }];
        let result = storage.transaction(IsolationLevel::ReadCommitted, &mut |txn: &dyn StorageTransaction| -> StorageResult<()> {
            store.add_payloads_into(&batch, &txn.row_store()).unwrap();
            assert!(store.hnsw_index_resident(MODEL));
            assert!(store.float_index_resident(MODEL));
            if commit { Ok(()) } else { Err(StorageError::TransactionConflict { detail: "rollback".into() }) }
        });
        assert_eq!(result.is_ok(), commit);
        store.publish_resident_index().unwrap();
        assert!(store.hnsw_index_resident(MODEL), "notification must keep the graph for {id}");
        assert!(store.float_index_resident(MODEL), "notification must keep the exact index for {id}");
        let hits = store.find_nearest_float(&vector, MODEL, 10, FloatMetric::Cosine).unwrap();
        assert_eq!(hits.iter().any(|h| h.item_id == id && h.distance == 0), commit);
        assert_eq!(store.hnsw_build_count_for(MODEL), builds);
    }
}
