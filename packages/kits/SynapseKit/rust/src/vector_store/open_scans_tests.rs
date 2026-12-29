// codechi:test rit
//! Sidecar validation and commit addressing on the first binary read.

use super::*;

fn fixture() -> (tempfile::TempDir, VectorStore, PathBuf) {
    let (scratch, initial) = super::append_tests::open_store();
    let storage = Arc::clone(&initial.storage);
    drop(initial);
    let sidecar = scratch.path().join("open-scans.vec");
    let store = VectorStore::new(storage, Some(sidecar.clone()));
    store.add_vector("alpha", &Engram::new(0, 0, 0, 0), "m", "1", 1_700_000_000).unwrap();
    store.add_vector("beta", &Engram::new(1, 0, 0, 0), "m", "1", 1_700_000_000).unwrap();
    (scratch, store, sidecar)
}

#[test]
fn undecodable_binary_row_does_not_rebuild_current_sidecar() {
    let (_scratch, store, sidecar) = fixture();
    let storage = Arc::clone(&store.storage);
    drop(store);
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("item_id".to_string(), TypedValue::Text("invalid".into())),
        ("vector_index".to_string(), TypedValue::Int(-1)),
        ("model_id".to_string(), TypedValue::Text("m".into())),
        ("model_version".to_string(), TypedValue::Text("1".into())),
        ("kind".to_string(), TypedValue::Int(VectorKind::Binary.raw())),
        ("dim".to_string(), TypedValue::Int(256)),
        ("payload".to_string(), TypedValue::Blob(vec![0; 32])),
        ("scale".to_string(), TypedValue::Null),
        ("filed_at".to_string(), TypedValue::Timestamp(1_700_000_000)),
        ("generation".to_string(), TypedValue::Int(0)),
    ]);
    storage.row_store().insert("vectors", values).unwrap();

    let first = VectorStore::new(Arc::clone(&storage), Some(sidecar.clone()));
    first.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).unwrap();
    first.flush().unwrap();
    drop(first);

    let reopened = VectorStore::new(storage, Some(sidecar));
    let hits = reopened.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), vec!["alpha", "beta"]);
    assert_eq!(reopened.sidecar_rebuild_count(), 0);
}

#[test]
fn current_sidecar_first_read_does_not_inventory_addresses() {
    let (_scratch, store, sidecar) = fixture();
    store.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).unwrap();
    store.flush().unwrap();
    let storage = Arc::clone(&store.storage);
    drop(store);

    let reopened = VectorStore::new(storage, Some(sidecar));
    let hits = reopened.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), vec!["alpha", "beta"]);
    assert_eq!(reopened.sidecar_rebuild_count(), 0);
    assert!(reopened.state.lock().unwrap().commit_positions.is_empty());

    reopened.delete_vector("alpha", "m").unwrap();
    let hits = reopened.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), vec!["beta"]);
}
