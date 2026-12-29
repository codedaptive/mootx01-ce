// codechi:test rit
//! A sidecar of a stale generation with an equal count is rebuilt on reopen.

use super::*;

/// A publish flip that committed but never rebuilt the sidecar (the process
/// died between the two): the durable registry serves the new generation, the
/// sidecar still holds the old one, and both hold five rows. A fresh open must
/// rebuild from the table and serve the new rows.
#[test]
fn equal_count_stale_generation_sidecar_is_rebuilt_on_reopen() {
    // Dropped at the end of the test, on return or on panic, removing the
    // database, its -wal / -shm files and the sidecar together.
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let db = scratch.path().join(format!("synapsekit-sidecar-generation-{}.db", Uuid::new_v4()));
    let sidecar = db.with_extension("vectors.vec");
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.to_string_lossy().to_string(), busy_timeout_secs: 5.0 },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");

    // Store A: 5 serving rows (generation 0) flushed to the sidecar, then a
    // shadow build with 5 new rows that is NOT published through the store.
    let store_a = VectorStore::new_with_threshold(
        Arc::clone(&storage), Some(sidecar.clone()), 50_000, MIHBandCount::M16);
    for i in 0..5u64 { write(&store_a, &format!("old-{i}"), &old_engram(i)); }
    store_a.flush().expect("flush");
    store_a.begin_shadow_generation(&[MODEL]).expect("begin shadow");
    for i in 0..5u64 { write(&store_a, &format!("new-{i}"), &new_engram(i)); }
    store_a.flush().expect("flush");
    drop(store_a);

    // The registry flip alone, exactly the first transaction of
    // publish_shadow_generation, with the sidecar rebuild that follows it
    // never reached: serving_generation = shadow_generation, shadow cleared.
    let registry = storage
        .row_store()
        .query("vector_generations", Some(&StoragePredicate::IsTrue), &[], None, None)
        .expect("registry");
    let row = registry.iter().find(|r| matches!(r.get("model_id"), Some(TypedValue::Text(m)) if m == MODEL))
        .expect("registry row for the model");
    let shadow = match row.get("shadow_generation") { Some(TypedValue::Int(g)) => *g, other => panic!("shadow_generation: {other:?}") };
    let mut flipped = std::collections::BTreeMap::new();
    flipped.insert("model_id".to_string(), TypedValue::Text(MODEL.to_string()));
    flipped.insert("serving_generation".to_string(), TypedValue::Int(shadow));
    flipped.insert("shadow_generation".to_string(), TypedValue::Null);
    flipped.insert("shadow_state".to_string(), TypedValue::Text("pending-reclaim".to_string()));
    storage.row_store().upsert("vector_generations", flipped, &["model_id".to_string()]).expect("flip registry");

    // Store B: a fresh open. Five sidecar rows (old generation) against five
    // serving rows (new generation): the counts agree, the stamps do not.
    let store_b = VectorStore::new_with_threshold(
        Arc::clone(&storage), Some(sidecar.clone()), 50_000, MIHBandCount::M16);
    let hits = store_b.find_nearest(&new_engram(0), MODEL, 10).expect("find_nearest");
    let mut ids: Vec<String> = hits.iter().map(|m| m.item_id.clone()).collect();
    ids.sort();
    let expected: Vec<String> = (0..5).map(|i| format!("new-{i}")).collect();
    assert_eq!(ids, expected, "a reopen after an unfinished publish must serve the new generation, not the stale sidecar");
    assert_eq!(store_b.sidecar_rebuild_count(), 1, "the stale-generation sidecar was rebuilt exactly once");

    // The rebuilt sidecar carries the new stamp: a third open accepts it.
    drop(store_b);
    let store_c = VectorStore::new_with_threshold(
        Arc::clone(&storage), Some(sidecar.clone()), 50_000, MIHBandCount::M16);
    let _ = store_c.find_nearest(&new_engram(0), MODEL, 10).expect("find_nearest");
    assert_eq!(store_c.sidecar_rebuild_count(), 0, "the rebuilt sidecar is current");
}
