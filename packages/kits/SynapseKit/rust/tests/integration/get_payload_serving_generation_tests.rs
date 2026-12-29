use std::sync::Arc;

use engram_lib::Engram;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use synapsekit::VectorStore;
use uuid::Uuid;

#[test]
fn get_payload_serves_the_serving_generation_after_reindex() {
    const MODEL: &str = "point-read-model";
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

    store.add_vector("k", &Engram::new(0xAA, 0, 0, 0), MODEL, "v1", 1_700_000_000).unwrap();
    store.begin_shadow_generation(&[MODEL]).unwrap();
    store.add_vector("k", &Engram::new(0xBB, 0, 0, 0), MODEL, "v2", 1_700_000_001).unwrap();
    store.publish_shadow_generation(&[MODEL]).unwrap();

    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("k".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(MODEL.into())),
    ]);
    let rows = storage.row_store().query("vectors", Some(&predicate), &[], None, None).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.iter().filter(|row| row.get("generation") == Some(&TypedValue::Int(0))).count(), 1);
    assert_eq!(rows.iter().filter(|row| row.get("generation") == Some(&TypedValue::Int(1))).count(), 1);
    let registry = storage.row_store().query(
        "vector_generations",
        Some(&StoragePredicate::Eq(
            Column::new("vector_generations", "model_id"), TypedValue::Text(MODEL.into()),
        )),
        &[], None, None,
    ).unwrap();
    assert_eq!(registry.len(), 1);
    assert_eq!(registry[0].get("serving_generation"), Some(&TypedValue::Int(1)));

    let payload = store.get_payload("k", 0, MODEL).unwrap().unwrap().as_engram().unwrap();
    let vector = store.get_vector("k", MODEL).unwrap().unwrap();
    assert_eq!((payload, vector), (Engram::new(0xBB, 0, 0, 0), Engram::new(0xBB, 0, 0, 0)));
}
