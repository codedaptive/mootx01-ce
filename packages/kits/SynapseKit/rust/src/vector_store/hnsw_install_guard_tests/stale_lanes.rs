// codechi:test rit
//! Install-guard tests: no float lane is served from a stale generation.

use super::*;

/// A foreign generation flip cannot make a stale exact lane answer under the new tag.
#[test]
fn float_lane_is_never_served_under_a_generation_it_was_not_built_from() {
    let (_scratch, store, _) = seed_exact();
    build_lane(&store, OTHER_MODEL);
    let config = store.storage.configuration().clone();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("second SQLite"));
    let foreign = VectorStore::open_with_hnsw_threshold(storage, EXACT_THRESHOLD).expect("second store");
    foreign.begin_shadow_generation(&[OTHER_MODEL]).expect("begin shadow");
    foreign.add_payload("new-foreign", 0, &VectorPayload::from_f32(&[1.0; DIM]),
        OTHER_MODEL, "2", FILED_AT + 1).expect("new row");
    foreign.publish_shadow_generation(&[OTHER_MODEL]).expect("foreign publish");
    assert!(!store.find_by_keyword("new-", 10).expect("refresh").is_empty(), "refresh must find the new row");
    let nearest = store.find_nearest_float(&[1.0; DIM], OTHER_MODEL, 10, FloatMetric::Cosine).expect("nearest");
    let farthest = store.find_farthest_float(&[1.0; DIM], OTHER_MODEL, 10, FloatMetric::Cosine).expect("farthest");
    for hits in [&nearest, &farthest] {
        assert!(!hits.is_empty(), "float query must return new rows");
        assert!(hits.iter().all(|hit| hit.item_id.starts_with("new-") && hit.generation == 1),
            "only generation 1 rows may answer: {hits:?}");
    }
}

/// A farthest-first query cannot serve a stale lane after a foreign generation flip.
#[test]
fn farthest_first_is_never_served_from_a_stale_lane() {
    let (_scratch, store, _) = seed_exact();
    build_lane(&store, OTHER_MODEL);
    let config = store.storage.configuration().clone();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("second SQLite"));
    let foreign = VectorStore::open_with_hnsw_threshold(storage, EXACT_THRESHOLD).expect("second store");
    foreign.begin_shadow_generation(&[OTHER_MODEL]).expect("begin shadow");
    foreign.add_payload("new-foreign", 0, &VectorPayload::from_f32(&[1.0; DIM]),
        OTHER_MODEL, "2", FILED_AT + 1).expect("new row");
    foreign.publish_shadow_generation(&[OTHER_MODEL]).expect("foreign publish");
    assert!(!store.find_by_keyword("new-", 10).expect("refresh").is_empty(), "refresh must find the new row");
    assert!(store.float_index_resident(OTHER_MODEL), "stale lane must remain resident before farthest");
    let hits = store.find_farthest_float(&[1.0; DIM], OTHER_MODEL, 10, FloatMetric::Cosine).expect("farthest");
    assert!(!hits.is_empty(), "farthest query must return new rows");
    assert!(hits.iter().all(|hit| hit.item_id.starts_with("new-") && hit.generation == 1),
        "only generation 1 rows may answer: {hits:?}");
}

/// Recovery advances both published models' stamps while preserving a third lane.
#[test]
fn two_scoped_publishes_drop_both_models_and_keep_a_third() {
    let (_scratch, store, _) = seed_exact();
    for model in [MODEL, THIRD_MODEL, OTHER_MODEL] { build_lane(&store, model); }
    stage_models(&store, &[MODEL, THIRD_MODEL]);
    store.publish_resident_index().expect("drain staging");
    participant_publish(&store, &[MODEL, THIRD_MODEL]);
    {
        let mut state = store.state.lock().expect("state");
        VectorStore::collect_commit_notifications(&mut state);
        assert!(state.commit_queue.is_empty(), "participant transaction must leave no queued vector changes");
    }
    let a = store.hnsw_membership_stamp_now(MODEL).expect("A stamp");
    let c = store.hnsw_membership_stamp_now(THIRD_MODEL).expect("C stamp");
    let b = store.hnsw_membership_stamp_now(OTHER_MODEL).expect("B stamp");
    store.publish_resident_index().expect("recover scoped publishes");
    assert!(store.hnsw_membership_stamp_now(MODEL).expect("A stamp").model > a.model, "A stamp must move in recovery");
    assert!(store.hnsw_membership_stamp_now(THIRD_MODEL).expect("C stamp").model > c.model, "C stamp must move in recovery");
    assert!(store.float_index_resident(OTHER_MODEL), "B lane must remain resident");
    assert_eq!(store.hnsw_membership_stamp_now(OTHER_MODEL).expect("B stamp"), b);
}

/// A failed sidecar publication makes unknown debt dominate scoped debt.
#[test]
fn unknown_scope_debt_still_drops_every_lane() {
    let (_scratch, seeded, _) = seed_exact();
    let storage = Arc::clone(&seeded.storage);
    let sidecar = VectorStore::default_sidecar_path(&storage).expect("sidecar path");
    drop(seeded);
    let store = VectorStore::new(storage, Some(sidecar.clone()));
    build_lane(&store, OTHER_MODEL);
    stage_models(&store, &[MODEL]);
    let before = store.hnsw_membership_stamp_now(OTHER_MODEL).expect("stamp");
    participant_publish(&store, &[MODEL]);
    if sidecar.is_file() { std::fs::remove_file(&sidecar).expect("clear sidecar"); }
    std::fs::create_dir(&sidecar).expect("block sidecar");
    assert!(store.publish_resident_index().is_err(), "owed sidecar publish must fail");
    std::fs::remove_dir(&sidecar).expect("unblock sidecar");
    store.publish_resident_index().expect("retry publication");
    assert!(!store.float_index_resident(OTHER_MODEL), "unknown debt must drop B lane");
    assert!(store.hnsw_membership_stamp_now(OTHER_MODEL).expect("stamp").all > before.all,
        "unknown debt must move store-wide stamp");
}
