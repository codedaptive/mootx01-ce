// codechi:test zit
use super::*;

/// T5 forced parity: a forced train over a missing counts row records
/// NoCountsRow, ahead of the fold-safe guard.
#[test]
fn t5_forced_parity_missing_row() {
    let (storage, _source, engine) = setup_s();
    delete_counts_row(&storage);
    engine.train_trainable_slots(NOW + 1_000, true).expect("forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(NO_COUNTS_ROW),
        "T5: a forced train over a missing counts row must record Corpus(NoCountsRow)"
    );
}

/// T5 variant: sentinel plus M pending references, forced, records
/// NoCountsRow ahead of the fold-safe guard.
#[test]
fn t5_forced_parity_sentinel_with_pending_references() {
    let (storage, source, engine) = setup_s();
    write_sentinel(&storage);
    admit(&engine, &source, N..N + M);
    assert!(
        pending_reference_count(&storage) >= M,
        "setup: ingest admitted at least M non-subsumed reference rows (got {})",
        pending_reference_count(&storage)
    );
    engine.train_trainable_slots(NOW + 1_000, true).expect("forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(NO_COUNTS_ROW),
        "T5b: a forced train over the sentinel with pending references must record Corpus(NoCountsRow)"
    );
}

/// T6 control, counts present: a non-forced train skips an established slot
/// whose counts restore.
#[test]
fn t6_control_counts_present() {
    let (storage, _source, engine) = setup_s();
    assert!(!engine.basis_retrain_owed().expect("owed"), "T6: not owed with counts present");
    let basis_store = BasisStore::new(Arc::clone(&storage));
    let before = basis_store
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .unwrap()
        .expect("basis row before");

    let first = engine.train_trainable_slots(NOW + 1_000, false).expect("non-forced train");
    assert_eq!(ri_decision(&engine), None, "T6: a skipped slot records no decision");
    let digest = first.get(RI_MODEL_ID).cloned().expect("T6: skipped slot returns its digest");
    assert!(!digest.is_empty(), "T6: the returned digest is the trained one");

    let after = basis_store
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .unwrap()
        .expect("basis row after");
    assert_eq!(after.trained_at_secs, before.trained_at_secs, "T6: basis trainedAt unchanged");
    assert_eq!(after.basis, before.basis, "T6: basis bytes unchanged");

    let second = engine.train_trainable_slots(NOW + 2_000, false).expect("non-forced train");
    assert_eq!(second.get(RI_MODEL_ID), Some(&digest), "T6: digest unchanged");
}

/// T7: basis row absent while the in-memory digest is still set; a forced
/// train records FirstTrain.
#[test]
fn t7_basis_row_absent_forced_first_train() {
    let (storage, _source, engine) = setup_s();
    BasisStore::new(Arc::clone(&storage)).delete_all().expect("delete basis rows");
    assert!(
        BasisStore::new(Arc::clone(&storage))
            .load(RI_MODEL_ID, RI_MODEL_VERSION)
            .unwrap()
            .is_none(),
        "setup: basis row is gone"
    );
    engine.train_trainable_slots(NOW + 1_000, true).expect("forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(TrainingPathDecision::Corpus(CorpusPathReason::FirstTrain)),
        "T7: a forced train with no basis row must record Corpus(FirstTrain)"
    );
}
