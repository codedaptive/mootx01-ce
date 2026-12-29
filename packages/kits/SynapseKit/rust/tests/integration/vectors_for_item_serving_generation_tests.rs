use std::sync::Arc;

use engram_lib::Engram;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use synapsekit::{VectorPayload, VectorStore};
use uuid::Uuid;

#[test]
fn vectors_for_item_serving_generation_after_reindex() {
    const MODEL: &str = "item-read-model";
    let scratch = tempfile::tempdir().unwrap();
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.path().join("vectors.db").to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).unwrap());
    let store = VectorStore::open_with_hnsw_threshold(Arc::clone(&storage), 100_000).unwrap();

    for (index, block) in [(0, 0xAA), (1, 0xAB)] {
        store.add_payload("k", index, &VectorPayload::from_engram(&Engram::new(block, 0, 0, 0)),
                          MODEL, "v1", 1_700_000_000).unwrap();
    }
    store.begin_shadow_generation(&[MODEL]).unwrap();
    for (index, block) in [(0, 0xBB), (1, 0xBC)] {
        store.add_payload("k", index, &VectorPayload::from_engram(&Engram::new(block, 0, 0, 0)),
                          MODEL, "v2", 1_700_000_001).unwrap();
    }
    store.publish_shadow_generation(&[MODEL]).unwrap();

    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("k".into())),
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(MODEL.into())),
    ]);
    let rows = storage.row_store().query("vectors", Some(&predicate), &[], None, None).unwrap();
    assert_eq!(rows.iter().filter(|row| row.get("generation") == Some(&TypedValue::Int(0))).count(), 2);
    assert_eq!(rows.iter().filter(|row| row.get("generation") == Some(&TypedValue::Int(1))).count(), 2);

    let mut vectors = store.vectors_for_item("k").unwrap();
    assert_eq!(vectors.len(), 2);
    vectors.sort_by_key(|vector| vector.vector_index);
    assert_eq!(vectors.iter().map(|vector| (vector.vector_index, vector.engram)).collect::<Vec<_>>(),
               vec![(0, Engram::new(0xBB, 0, 0, 0)), (1, Engram::new(0xBC, 0, 0, 0))]);
}
