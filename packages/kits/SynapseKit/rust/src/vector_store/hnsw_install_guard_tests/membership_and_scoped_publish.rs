// codechi:test rit
//! Install-guard tests: membership moves and scoped publishes.

use super::*;

/// A cold session write moves the serving membership stamp when its commit is observed.
#[test]
fn cold_reopen_session_serving_write_moves_membership_at_observation() {
    const WRITTEN: &str = "cold-session-serving-write";
    let (_scratch, store, _) = seed_exact();
    stage_models(&store, &[MODEL]);
    store.publish_shadow_generation(&[MODEL]).expect("publish shadow");
    assert_eq!(store.serving_generation(MODEL).expect("serving generation"), 1);
    let config = store.storage.configuration().clone();
    drop(store);

    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("reopen SQLite"));
    let store = VectorStore::open_with_hnsw_threshold(storage, EXACT_THRESHOLD).expect("reopen store");
    let (release, held) = std::sync::mpsc::channel::<()>();
    let held = Mutex::new(held);
    store.set_commit_worker_entry_hold_for_testing(Some(Arc::new(move || {
        let _ = held.lock().expect("worker hold").recv();
    })));
    // Subscribe before the transaction; its own entry also ensures subscription.
    store.ensure_commit_observer().expect("subscribe to commits");
    assert!(!store.state.lock().expect("state").registry_loaded.contains(MODEL),
        "reopened model registry must be cold");
    let s0 = store.hnsw_membership_stamp_now(MODEL).expect("initial stamp");
    let vector = fresh_vector();
    store.with_shadow_mutation_transaction(
        |rows| store.add_payloads_into(&[shadow_input(WRITTEN, &vector)], rows), |error| error,
    ).expect("commit serving write");
    store.peak_shadow_storage_bytes(MODEL);
    {
        let state = store.state.lock().expect("state");
        assert!(state.commit_positions.values().any(|(position, generation)|
            position.item_id == WRITTEN && position.model_id == MODEL && *generation == 1),
            "the generation 1 write must have been observed");
    }
    assert_ne!(store.hnsw_membership_stamp_now(MODEL).expect("observed stamp"), s0,
        "observation of the cold serving write must move the membership stamp");

    release.send(()).expect("release worker");
    store.set_commit_worker_entry_hold_for_testing(None);
    let hits = store.find_nearest_float(&vector, MODEL, 10, FloatMetric::Cosine).expect("query");
    assert!(hits.iter().any(|hit| hit.item_id == WRITTEN && hit.generation == 1),
        "the serving write must be queryable: {:?}", ids(&hits));
    assert_eq!(store.serving_generation(MODEL).expect("serving generation"), 1);
}

/// Direct publication of one model keeps the other model's exact lane and stamp.
#[test]
fn direct_publish_of_one_model_leaves_another_models_float_lane() {
    let (_scratch, store, _) = seed_exact();
    build_lane(&store, OTHER_MODEL);
    stage_models(&store, &[MODEL]);
    let before = store.hnsw_membership_stamp_now(OTHER_MODEL).expect("stamp");
    store.publish_shadow_generation(&[MODEL]).expect("direct publish");
    assert!(store.float_index_resident(OTHER_MODEL), "other model's lane must remain resident");
    assert_eq!(store.hnsw_membership_stamp_now(OTHER_MODEL).expect("stamp"), before);
}

/// Participant publication of one model keeps the other model's exact lane and stamp.
#[test]
fn participant_publish_of_one_model_leaves_another_models_float_lane() {
    let (_scratch, store, _) = seed_exact();
    build_lane(&store, OTHER_MODEL);
    stage_models(&store, &[MODEL]);
    let before = store.hnsw_membership_stamp_now(OTHER_MODEL).expect("stamp");
    participant_publish(&store, &[MODEL]);
    store.publish_resident_index().expect("publish resident");
    assert!(store.float_index_resident(OTHER_MODEL), "other model's lane must remain resident");
    assert_eq!(store.hnsw_membership_stamp_now(OTHER_MODEL).expect("stamp"), before);
}
