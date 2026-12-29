// codechi:test zit
use super::*;

/// T1 owed-on-missing-row: a missing counts row makes a basis retrain owed,
/// with no growth threshold.
#[test]
fn t1_owed_on_missing_row() {
    let (storage, _source, engine) = setup_s();
    assert!(!engine.basis_retrain_owed().expect("owed"), "S: trained, not grown, not owed");
    delete_counts_row(&storage);
    assert!(
        engine.basis_retrain_owed().expect("owed"),
        "T1: a missing counts row under the current key must make a retrain owed"
    );
}

/// T2 non-forced-retrains-missing-row: a non-forced train retrains an
/// established slot whose counts row is missing, from the corpus.
#[test]
fn t2_non_forced_retrains_missing_row() {
    let (storage, _source, engine) = setup_s();
    delete_counts_row(&storage);
    engine.train_trainable_slots(NOW + 1_000, false).expect("non-forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(NO_COUNTS_ROW),
        "T2: a non-forced train over a missing counts row must record Corpus(NoCountsRow)"
    );
    assert_eq!(
        counts_snapshot(&storage),
        clean_retrain_snapshot(N),
        "T2: the republished counts must equal a clean retrain over N"
    );
    assert!(
        !engine.basis_retrain_owed().expect("owed"),
        "T2: no retrain owed once the counts row is republished"
    );
}

/// T3 pending-references: references admitted after the counts row was lost
/// are absorbed by the corpus retrain, never folded twice.
#[test]
fn t3_pending_references() {
    let (storage, source, engine) = setup_s();
    delete_counts_row(&storage);
    admit(&engine, &source, N..N + M);
    assert!(
        pending_reference_count(&storage) >= M,
        "setup: ingest admitted at least M non-subsumed reference rows (got {})",
        pending_reference_count(&storage)
    );
    assert!(
        engine.basis_retrain_owed().expect("owed"),
        "T3: a missing counts row must make a retrain owed with M pending references"
    );
    engine.train_trainable_slots(NOW + 1_000, false).expect("non-forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(NO_COUNTS_ROW),
        "T3: a non-forced train over a missing counts row must record Corpus(NoCountsRow)"
    );
    let snapshot = counts_snapshot(&storage);
    assert_eq!(snapshot.document_count, N + M, "T3: documentCount is N+M");
    assert_eq!(
        snapshot,
        clean_retrain_snapshot(N + M),
        "T3: the republished counts must equal a clean retrain over N+M"
    );
    assert_eq!(
        pending_reference_count(&storage),
        0,
        "T3: no non-subsumed reference rows remain (no double fold)"
    );
}
