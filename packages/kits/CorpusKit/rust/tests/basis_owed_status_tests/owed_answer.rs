// codechi:test rit
use super::*;

// ── Tests ───────────────────────────────────────────────────────────────────

#[test]
fn owed_answer_matches_full_load_path_in_every_state() {
    let (storage, _counters, _guard) = make_scratch_storage();
    let source = MapSource::new();
    seed(&source, 50);
    let engine = make_engine(storage.clone(), source.clone());

    // Never trained: the slot digest is empty; owed without touching storage.
    assert!(engine.basis_retrain_owed().expect("owed"), "never trained: owed");

    // Trained and not grown.
    engine.reindex(NOW_MILLIS).expect("reindex");
    assert!(!reference_owed(&storage));
    assert_eq!(engine.basis_retrain_owed().expect("owed"), reference_owed(&storage));
    assert!(!engine.basis_retrain_owed().expect("owed"), "trained, not grown");

    // At PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD (50), index_content no longer
    // retrains on every addition; 25 writes reach max(GROWTH_FLOOR, ceil(5)) = 25 growth.
    for i in 50..75 {
        let id = format!("owed-{i:03}");
        source.put(&id, &format!("owed corpus row {i} gamma delta"));
        engine.index_content(&id, NOW_MILLIS + i as i64).expect("index");
    }
    assert!(reference_owed(&storage));
    assert_eq!(engine.basis_retrain_owed().expect("owed"), reference_owed(&storage));
    assert!(engine.basis_retrain_owed().expect("owed"), "grown past the gate");

    // Retrain, then remove the basis rows while the slot digest stays set:
    // "no persisted basis row" is owed, as the full-load path says. The forced
    // train is the retrain a reindex runs; the re-embed that follows it in a
    // reindex changes neither the basis and counts rows nor the indexed count
    // the owed check reads.
    engine.train_trainable_slots(NOW_MILLIS + 1_000, true).expect("forced retrain");
    assert!(!engine.basis_retrain_owed().expect("owed"));
    BasisStore::new(storage.clone()).delete_all().expect("delete basis rows");
    assert!(reference_owed(&storage));
    assert_eq!(engine.basis_retrain_owed().expect("owed"), reference_owed(&storage));
    assert!(engine.basis_retrain_owed().expect("owed"), "no basis row: owed");
}
