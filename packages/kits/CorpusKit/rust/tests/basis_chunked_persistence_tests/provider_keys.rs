// codechi:test rit
use super::*;

// ── §10 Multiple provider keys coexist ──

#[test]
fn multiple_provider_keys_coexist() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    let basis_a = make_basis(50); // 4 parts
    let basis_b = make_basis(32); // 2 parts
    store.upsert(&PersistedBasis {
        model_id: "model-a".to_string(),
        model_version: "1".to_string(),
        basis: basis_a.clone(),
        trained_at_secs: NOW_SECS,
        trained_chunk_count: 1,
    }).expect("upsert model-a");
    store.upsert(&PersistedBasis {
        model_id: "model-b".to_string(),
        model_version: "1".to_string(),
        basis: basis_b.clone(),
        trained_at_secs: NOW_SECS,
        trained_chunk_count: 2,
    }).expect("upsert model-b");

    let loaded_a = store.load("model-a", "1").expect("load-a").expect("model-a basis");
    let loaded_b = store.load("model-b", "1").expect("load-b").expect("model-b basis");
    assert_eq!(loaded_a.basis, basis_a, "model-a basis must load correctly");
    assert_eq!(loaded_b.basis, basis_b, "model-b basis must load correctly");
    assert_eq!(loaded_a.trained_chunk_count, 1);
    assert_eq!(loaded_b.trained_chunk_count, 2);

    // Missing key returns None.
    assert!(store.load("model-c", "1").expect("load-c").is_none());
}
