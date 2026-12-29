// codechi:test zut
use super::*;

// ─── I-4 sentinel with surviving v3 vocab rows ───────────────────────────────

/// A generation carrying the invalidation sentinel that
/// still has v3 vocab rows. The migration deletes every one of them
/// (upgrade.rs, "legacy vocab rows must be gone"), so their survival
/// contradicts the migration's own contract — and a restore would find and use
/// them, which is what the sentinel exists to prevent.
#[test]
fn i4_sentinel_with_surviving_vocab_rows_is_caught() {
    let st = open_in_memory();
    seed_vocab_row(&st, "survivor");
    seed_counts_row(&st, INVALIDATED_COUNTS_SENTINEL.to_vec());

    let v = invalidated_counts_has_no_surviving_term_rows(&st, "i4-broken");
    assert_eq!(v.len(), 1, "I-4 must report the surviving vocab row: {v:?}");
    assert!(v[0].contains(MODEL_ID), "violation must name the provider: {v:?}");
}

/// A populated blob with vocab rows is an ordinary trained generation.
#[test]
fn i4_clean_passes() {
    let st = open_in_memory();
    seed_vocab_row(&st, "ordinary");
    seed_counts_row(&st, vec![0x01, 0x02]);

    assert!(
        invalidated_counts_has_no_surviving_term_rows(&st, "i4-clean").is_empty(),
        "I-4 must stay silent on a populated counts blob"
    );
}

/// Surviving v4 term rows alongside the sentinel are LEGAL — the migration
/// leaves them deliberately (T2 of corpus_counts_blob_sentinel_tests/sentinel_recovery.rs).
/// Widening I-4 to v4 would fail on a correctly migrated estate, so this test
/// pins the boundary rather than the behaviour.
#[test]
fn i4_does_not_fire_on_surviving_v4_term_rows() {
    let st = open_in_memory();
    seed_dictionary_row(&st, 1, "kept", 1i64 << NMF_BIT);
    seed_payload_row(&st, NMF_BIT, 1);
    seed_counts_row(&st, INVALIDATED_COUNTS_SENTINEL.to_vec());

    assert!(
        invalidated_counts_has_no_surviving_term_rows(&st, "i4-v4").is_empty(),
        "I-4 is scoped to the v3 vocab table; v4 term rows survive the migration by design"
    );
}

// ─── Whole-set smoke ─────────────────────────────────────────────────────────

/// An empty store satisfies every invariant vacuously. Without this, a runner
/// that panicked on the state every test starts from would make every call site
/// look broken.
#[test]
fn empty_store_is_coherent() {
    let st = open_in_memory();
    let v = verify_integrity(&st, "empty");
    assert!(v.is_empty(), "an empty store must be coherent: {v:?}");
}

/// Exercises `assert_integrity` — the entry point mutating tests actually call
/// — on a coherent store carrying every table's rows. `verify_integrity` being
/// green does not prove its panicking wrapper is, and an untested wrapper is
/// the one every future call site depends on.
#[test]
fn assert_integrity_accepts_a_fully_populated_coherent_store() {
    let st = open_in_memory();
    seed_counts_row(&st, vec![0x01]);
    seed_reference_row(&st, "doc-1");
    seed_dictionary_row(&st, 1, "coherent", 1i64 << NMF_BIT);
    seed_payload_row(&st, NMF_BIT, 1);
    seed_vocab_row(&st, "coherent");

    assert_integrity(&st, "fully-populated");
}
