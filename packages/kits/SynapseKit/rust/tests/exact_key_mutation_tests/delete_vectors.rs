// codechi:test rit
//! delete_vectors removes exactly the named keys, every model version at a position.

use super::*;

#[test]
fn delete_vectors_removes_exactly_the_named_keys() {
    let (store, storage) = fresh_store();
    store
        .add_payloads(&[
            binary_input("keep-1", "model-a", 1),
            binary_input("drop-1", "model-a", 2),
            binary_input("drop-2", "model-a", 3),
            binary_input("keep-1", "model-b", 4),
            float_input("keep-1", "model-a", &[1.0, 0.0, 0.0]),
            float_input("drop-1", "model-a", &[0.0, 1.0, 0.0]),
        ])
        .expect("seed");
    let before = row_baseline(&storage);

    store
        .delete_vectors(&[
            VectorExactKey::new("drop-1", 0, "model-a"),
            VectorExactKey::new("drop-1", 1, "model-a"),
            VectorExactKey::new("drop-2", 0, "model-a"),
        ])
        .expect("delete");

    let after = row_baseline(&storage);
    assert!(after.get("model-a|drop-1|0").is_none());
    assert!(after.get("model-a|drop-1|1").is_none());
    assert!(after.get("model-a|drop-2|0").is_none());
    // Unaddressed rows survive byte-identically — including same-model
    // retained keys and the whole other model partition.
    assert_eq!(after.get("model-a|keep-1|0"), before.get("model-a|keep-1|0"));
    assert_eq!(after.get("model-a|keep-1|1"), before.get("model-a|keep-1|1"));
    assert_eq!(after.get("model-b|keep-1|0"), before.get("model-b|keep-1|0"));
    assert_eq!(after.len(), before.len() - 3);

    // Search coherence: the deleted binary key does not surface; the
    // retained one still does.
    let hits = store
        .find_nearest(&engram(2), "model-a", 10)
        .expect("search");
    assert!(!hits.iter().any(|h| h.item_id == "drop-1"));
    assert!(hits.iter().any(|h| h.item_id == "keep-1"));
}

#[test]
fn delete_vectors_clears_every_model_version_at_the_position() {
    let (store, storage) = fresh_store();
    store
        .add_payloads(&[binary_input("item", "model-a", 1)])
        .expect("seed");
    // A stale second-version row written directly, as an estate may hold one.
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
    values.insert("item_id".to_string(), TypedValue::Text("item-stale".into()));
    values.insert("vector_index".to_string(), TypedValue::Int(0));
    values.insert("model_id".to_string(), TypedValue::Text("model-a".into()));
    values.insert("model_version".to_string(), TypedValue::Text("0.9.0".into()));
    values.insert("kind".to_string(), TypedValue::Int(0));
    values.insert("dim".to_string(), TypedValue::Int(256));
    values.insert("payload".to_string(), TypedValue::Blob(vec![0xAB; 32]));
    values.insert("scale".to_string(), TypedValue::Null);
    values.insert("filed_at".to_string(), TypedValue::Timestamp(NOW));
    storage
        .row_store()
        .insert("vectors", values)
        .expect("insert stale");

    store
        .delete_vectors(&[
            VectorExactKey::new("item", 0, "model-a"),
            VectorExactKey::new("item-stale", 0, "model-a"),
        ])
        .expect("delete");
    assert!(row_baseline(&storage).is_empty());
}
