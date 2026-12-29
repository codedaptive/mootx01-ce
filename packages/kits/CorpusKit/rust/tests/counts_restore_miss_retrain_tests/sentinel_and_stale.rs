// codechi:test zit
use super::*;

/// T4 sentinel: the empty invalidation sentinel is a restore miss on a
/// non-forced train attempt.
#[test]
fn t4_sentinel_retrains_on_non_forced_train() {
    let (storage, _source, engine) = setup_s();
    write_sentinel(&storage);
    engine.train_trainable_slots(NOW + 1_000, false).expect("non-forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(NO_COUNTS_ROW),
        "T4: a non-forced train over the sentinel must record Corpus(NoCountsRow)"
    );
    assert_eq!(
        counts_snapshot(&storage),
        clean_retrain_snapshot(N),
        "T4: the republished counts must equal a clean retrain over N"
    );
}

/// T4 variant b, stale frame: a counts frame carrying the previous codec
/// version byte is a restore miss on a non-forced train attempt.
#[test]
fn t4_stale_frame_retrains_on_non_forced_train() {
    let (storage, _source, engine) = setup_s();
    write_stale_frame(&storage);
    engine.train_trainable_slots(NOW + 1_000, false).expect("non-forced train");
    assert_eq!(
        ri_decision(&engine),
        Some(NO_COUNTS_ROW),
        "T4b: a non-forced train over a stale counts frame must record Corpus(NoCountsRow)"
    );
    assert_eq!(
        counts_snapshot(&storage),
        clean_retrain_snapshot(N),
        "T4b: the republished counts must equal a clean retrain over N"
    );
}
