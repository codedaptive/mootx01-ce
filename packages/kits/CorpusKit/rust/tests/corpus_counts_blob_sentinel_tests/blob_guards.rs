// codechi:test rit
use super::*;

// ─── T3: no-weakening guard ───────────────────────────────────────────────────

/// T3 — no-weakening guard: a valid, non-empty provider blob still restores and
/// returns `Ok(true)`. The sentinel check is narrow — it fires only on the empty
/// sentinel, never on real counts.
///
/// This test is a structural gate: if it
/// begins failing, the sentinel check is too broad and swallows
/// valid blobs.
#[test]
fn t3_valid_blob_still_restores() {
    let st = open_in_memory();
    seed_valid_counts_row(&st);

    let store = CorpusProviderCountsStore::new(st);
    let mut provider = RandomIndexingProvider::new();

    let result = store.restore_counts_into(
        &mut provider as &mut dyn TrainableEmbeddingBasis,
        "random-indexing-v1",
        "1.1.0",
    );

    // A valid blob must restore and return Ok(true) with or without the sentinel check.
    // Failure here means the sentinel check is intercepting real counts.
    assert_eq!(
        result,
        Ok(true),
        "restore_counts_into must return Ok(true) for a valid non-empty provider blob; \
         the sentinel fix must not swallow real counts"
    );
}

// ─── T4: non-empty undecodable blob propagates DecodingFailure ───────────────

/// T4 — deliberate loud failure: a non-empty but undecodable blob still
/// propagates `CorpusKitError::DecodingFailure`. This behaviour is intentional
/// and is a recorded residual risk. No known code path produces a
/// non-empty undecodable
/// blob; if one were ever observed in the field, a loud error is the correct
/// response — swallowing it would convert genuine corruption into silent data loss.
///
/// This test pins the intentional loud-failure contract so nobody widens the
/// sentinel to cover non-empty blobs without a deliberate, reviewed decision.
#[test]
fn t4_non_empty_undecodable_blob_errors() {
    let st = open_in_memory();
    seed_corrupt_counts_row(&st);

    let store = CorpusProviderCountsStore::new(st);
    let mut provider = RandomIndexingProvider::new();

    let result = store.restore_counts_into(
        &mut provider as &mut dyn TrainableEmbeddingBasis,
        "random-indexing-v1",
        "1.1.0",
    );

    // Must propagate DecodingFailure, not Ok(false).
    assert!(
        matches!(result, Err(CorpusKitError::DecodingFailure(_))),
        "restore_counts_into must propagate DecodingFailure for a non-empty undecodable blob; \
         got {:?}",
        result
    );
}

// ─── Sentinel predicate self-check ───────────────────────────────────────────

/// Sanity-check that `INVALIDATED_COUNTS_SENTINEL` and `is_invalidated_counts`
/// are consistent with each other and with the migration's write pattern.
///
/// This test pins the shared contract so a future format change (e.g. a 4-byte
/// magic header on the sentinel) requires a deliberate, reviewed decision and
/// cannot happen silently.
#[test]
fn sentinel_predicate_is_consistent() {
    // The sentinel is the empty slice — migration writes TypedValue::Blob(vec![]).
    assert!(
        INVALIDATED_COUNTS_SENTINEL.is_empty(),
        "INVALIDATED_COUNTS_SENTINEL must be an empty slice (matches the migration's write)"
    );
    assert!(
        is_invalidated_counts(INVALIDATED_COUNTS_SENTINEL),
        "is_invalidated_counts(SENTINEL) must return true"
    );
    // Any non-empty slice is NOT the sentinel, including a one-byte slice.
    assert!(
        !is_invalidated_counts(&[0u8]),
        "is_invalidated_counts must return false for any non-empty byte slice"
    );
    assert!(
        !is_invalidated_counts(b"valid-header-magic"),
        "is_invalidated_counts must return false for a non-empty blob"
    );
}
