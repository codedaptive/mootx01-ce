// codechi:test zit
use super::*;

// ── Tests ──────────────────────────────────────────────────────────────────

/// A forced RI train with no pending references uses the restored counts.
#[test]
fn forced_ri_zero_pending_records_counts_restore() {
    let (storage, _source, engine) = setup_s();
    assert_eq!(pending_reference_count(&storage), 0, "setup: no pending references");
    engine.train_trainable_slots(NOW + 1_000, true).expect("forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(TrainingPathDecision::CountsRestore),
        "B-22: the fold-safe guard applies only to a non-empty pending delta"
    );
}

/// A counts-path publication stamps both rows with the forced training instant.
#[test]
fn counts_path_publication_stamps_trained_at_now() {
    let (storage, _source, engine) = setup_s();
    assert_eq!(pending_reference_count(&storage), 0, "setup: no pending references");
    let basis_store = BasisStore::new(Arc::clone(&storage));
    let before = basis_store
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .unwrap()
        .expect("basis row before");
    let train_now = NOW + 5_000;
    assert_ne!(before.trained_at_secs, train_now / 1_000, "setup: distinct training instant");

    engine.train_trainable_slots(train_now, true).expect("forced train");
    assert_eq!(ri_decision(&engine), Some(TrainingPathDecision::CountsRestore));
    let after = basis_store
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .unwrap()
        .expect("basis row after");
    let counts = counts_store(&storage)
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .unwrap()
        .expect("counts row after");
    assert_eq!(
        (after.trained_at_secs, counts.updated_at_millis),
        (train_now / 1_000, train_now),
        "B-22: basis and counts publication use the forced training instant"
    );
}

/// A counts-path publication increments the global basis generation.
#[test]
fn counts_path_publication_bumps_basis_generation() {
    let (storage, _source, engine) = setup_s();
    assert_eq!(pending_reference_count(&storage), 0, "setup: no pending references");
    let state = CorpusIndexStateStore::new(Arc::clone(&storage));
    let before = state.basis_generation().expect("basis generation before");
    assert_eq!(before, 1, "setup: the first training published a basis");

    engine.train_trainable_slots(NOW + 5_000, true).expect("forced train");
    assert_eq!(ri_decision(&engine), Some(TrainingPathDecision::CountsRestore));
    assert_eq!(
        state.basis_generation().expect("basis generation after"),
        before + 1,
        "B-22: counts-path publication increments the basis generation"
    );
}
