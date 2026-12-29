// codechi:test rit
use super::*;

// ─── T1: sentinel recovery, no term rows ─────────────────────────────────────

/// T1 — open-path sentinel recovery: an empty-blob post-migration counts row
/// with no v3 vocab rows and no v4 term rows returns `Ok(false)` from
/// `restore_counts_into`, indicating "nothing stored, start from zero".
///
/// The empty blob must not reach `provider.restore_counts(&[])`, which calls
/// `BasisReader::expect_magic` on an empty slice and returns
/// `Err(CorpusKitError::DecodingFailure(...))`.
///
/// `is_invalidated_counts` intercepts the sentinel before any provider
/// call; callers adopt the anchors from the row and start training from zero.
#[test]
fn t1_sentinel_recovery_no_term_rows() {
    let st = open_in_memory();
    // Seed: one counts row exactly as the migration leaves it.
    // doc_count=42, vocab_size=17 are the monotone anchors the migration preserves.
    seed_sentinel_counts_row(&st, 42, 17);

    let store = CorpusProviderCountsStore::new(st);
    let mut provider = RandomIndexingProvider::new();

    let result = store.restore_counts_into(
        &mut provider as &mut dyn TrainableEmbeddingBasis,
        "random-indexing-v1",
        "1.1.0",
    );

    // Returns Ok(false): sentinel detected, provider left untouched.
    assert_eq!(
        result,
        Ok(false),
        "restore_counts_into must return Ok(false) for a sentinel (empty) counts blob, \
         not propagate DecodingFailure — the migration cannot synthesise a per-provider \
         header; the empty blob is the defined invalidation signal"
    );
    // The provider must be untouched: zero vocabulary, ready to train from zero.
    assert_eq!(
        provider.counts_vocabulary_size(),
        0,
        "provider vocabulary must be zero after a sentinel recovery (no counts transferred)"
    );
}

// ─── T2: sentinel recovery with surviving v4 term rows ───────────────────────

/// T2 — open-path sentinel recovery with v4 term residue: the migration does NOT
/// delete `corpus_provider_term_dictionary` / `corpus_provider_term_payload`
/// rows, so they can outlive the invalidated blob. When v4 term rows survive,
/// `restore_counts_into` must check the sentinel before the v4 branch, which would call
/// `restore_counts_from_parts(empty_header, terms)`. Every
/// provider's header decode starts with `BasisReader::expect_magic` on the empty
/// header, which fails identically to the direct `restore_counts(&[])` case.
///
/// Returns `Ok(false)`: the sentinel intercepts before the v4 branch is reached.
#[test]
fn t2_sentinel_recovery_with_v4_term_residue() {
    let st = open_in_memory();
    // Seed the sentinel counts row.
    seed_sentinel_counts_row(&st, 10, 5);

    // Seed surviving v4 term rows (simulates the migration leaving the v4 pair
    // intact — the migration's scope is the counts blob and vocab table only).
    // replace_term_payloads_into needs the row_store handle.
    let row_store = st.row_store();
    let store = CorpusProviderCountsStore::new(st.clone());
    let residue_terms: Vec<(String, Vec<u8>)> = vec![
        ("alpha".to_string(), vec![1u8; 8]),
        ("beta".to_string(), vec![2u8; 8]),
    ];
    store
        .replace_term_payloads_into("random-indexing-v1", &residue_terms, &row_store)
        .expect("seeding v4 term residue must succeed");

    // Verify the residue is actually present so the test covers the v4 branch.
    let loaded = store
        .load_term_payloads("random-indexing-v1")
        .expect("load_term_payloads");
    assert_eq!(
        loaded.len(),
        2,
        "two v4 term rows must be present before calling restore_counts_into"
    );

    let mut provider = RandomIndexingProvider::new();
    let result = store.restore_counts_into(
        &mut provider as &mut dyn TrainableEmbeddingBasis,
        "random-indexing-v1",
        "1.1.0",
    );

    // Returns Ok(false): sentinel detected before the v4 branch.
    assert_eq!(
        result,
        Ok(false),
        "restore_counts_into must return Ok(false) even when v4 term rows survive the migration; \
         the sentinel check must fire before the v4 branch so the empty header never reaches \
         restore_counts_from_parts"
    );
    assert_eq!(
        provider.counts_vocabulary_size(),
        0,
        "provider vocabulary must be zero: sentinel recovery transfers no counts"
    );
}
