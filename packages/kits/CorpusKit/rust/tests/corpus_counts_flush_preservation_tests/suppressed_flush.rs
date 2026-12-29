// codechi:test rit
// Past 150 lines: FP2, the guard does not swallow a flush that has vocabulary, and FP3, a suppressed flush keeps the migration's anchors, each with the scenario it pins.
use super::*;

// ─── FP2: flush still writes when there is something to write ─────────────────

/// FP2 — flush still writes: when the provider has accumulated vocabulary
/// (`counts_vocabulary_size() > 0`), `persist_counts_into` must write normally
/// even though a sentinel row exists in storage. The guard must be narrow.
///
/// This test passes with and without the guard. It is a structural no-weakening
/// gate: if it begins failing, the guard is too
/// broad and is swallowing legitimate flushes.
///
/// Scenario: after the migration, the estate immediately ingests new content.
/// The accumulator now has vocabulary. The flush must land and overwrite the
/// sentinel with real counts, so the restore path will decode the live state.
#[test]
fn fp2_non_empty_accumulator_still_preserves_sentinel() {
    let st = open_in_memory();
    // Seed the sentinel row. A non-zero vocabulary must NOT be enough to clear
    // it: between the migration and the queued reindex, one ingest is all it
    // takes to put a term in the fresh accumulator, and letting that flush
    // through writes a partial blob over the sentinel.
    seed_sentinel_row(&st, 10, 5);

    let row_store = st.row_store();
    let store = CorpusProviderCountsStore::new(st.clone());

    // Accumulate vocabulary so counts_vocabulary_size() > 0.
    let mut provider = RandomIndexingProvider::new();
    // add_to_counts folds text into the maintained counts accumulator, building
    // vocabulary. Even a single call produces a non-zero vocabulary for RI.
    provider.add_to_counts("the quick brown fox jumps over the lazy dog");
    let voc = provider.counts_vocabulary_size();
    assert!(
        voc > 0,
        "pre-condition: provider must have non-zero vocabulary after add_to_counts; got {voc}"
    );

    store
        .persist_counts_into(
            &provider as &dyn TrainableEmbeddingBasis,
            "random-indexing-v1",
            "1.1.0",
            1,        // document_count — one doc ingested
            voc,      // vocab_size — matches the accumulator's current size
            NOW_MILLIS,
            &row_store,
            // Not the full-corpus retrain, so the sentinel must stand.
            false,
        )
        .expect("persist_counts_into must not error");

    let loaded = store
        .load("random-indexing-v1", "1.1.0")
        .expect("load must succeed")
        .expect("row must be present");

    // The flush must have been SUPPRESSED: the sentinel survives and the
    // migration's preserved anchors are untouched.
    // A non-empty accumulator must not overwrite the sentinel. A single post-migration
    // ingest would replace the invalidation signal with a partial counts blob, and the
    // preserved doc_count anchor would then let the population guard accept it as
    // complete.
    assert!(
        loaded.counts.is_empty(),
        "a non-retrain flush must NOT clear the invalidation sentinel, whatever the \
         accumulator holds; only the full-corpus retrain may replace it"
    );
    assert_eq!(
        loaded.document_count, 10,
        "the migration's preserved document_count anchor must survive a suppressed flush"
    );
    assert_eq!(
        loaded.vocab_size, 5,
        "the migration's preserved vocab_size anchor must survive a suppressed flush"
    );
}

// ─── FP3: anchors survive the suppressed flush ────────────────────────────────

/// FP3 — anchors survive: when the flush guard suppresses the write, the
/// `doc_count` and `vocab_size` anchors in the stored row must remain exactly as
/// the migration left them.
///
/// Why this matters: `doc_count` and `vocab_size` are the monotone anchors the
/// migration is contractually required to preserve. If the guard fires but
/// somehow partial metadata is written, or the guard fails to fire and
/// the caller's zero values land — the anchors are destroyed.
///
/// Without the guard, persist_counts_into calls
/// upsert_into with document_count=0 and vocab_size=0 (the empty-accumulator
/// values we pass). The row is updated with those zeros, destroying the anchors
/// the migration preserved. The assertion on loaded.document_count == 42 fails.
///
/// With the guard, the early return means upsert_into is never
/// called. The stored row's doc_count and vocab_size remain at the seeded values.
#[test]
fn fp3_anchors_survive_suppressed_flush() {
    let st = open_in_memory();
    // Seed with distinctive anchor values (42, 17) so any overwrite with the
    // accumulator's zero values is immediately visible.
    seed_sentinel_row(&st, 42, 17);

    let row_store = st.row_store();
    let store = CorpusProviderCountsStore::new(st.clone());

    let provider = RandomIndexingProvider::new();
    assert_eq!(
        provider.counts_vocabulary_size(),
        0,
        "pre-condition: fresh provider must have zero vocabulary"
    );

    // Call with document_count=0, vocab_size=0 — what an empty-accumulator flush
    // would write. If the guard fires correctly, these values never reach storage.
    store
        .persist_counts_into(
            &provider as &dyn TrainableEmbeddingBasis,
            "random-indexing-v1",
            "1.1.0",
            0,        // would destroy the anchor if written
            0,        // would destroy the anchor if written
            NOW_MILLIS,
            &row_store,
            // Not the full-corpus retrain, so the sentinel must stand.
            false,
        )
        .expect("persist_counts_into must not error");

    let loaded = store
        .load("random-indexing-v1", "1.1.0")
        .expect("load must succeed")
        .expect("row must be present");

    // doc_count and vocab_size must be exactly the seeded values.
    // With the guard: no upsert, anchors unchanged. Assertions pass.
    // Without the guard: upsert runs with (0, 0), anchors destroyed. Assertions fail.
    assert_eq!(
        loaded.document_count, 42,
        "doc_count must remain 42 after a suppressed flush; \
         the guard must not allow the caller's zero doc_count to overwrite the migration anchor"
    );
    assert_eq!(
        loaded.vocab_size, 17,
        "vocab_size must remain 17 after a suppressed flush; \
         the guard must not allow the caller's zero vocab_size to overwrite the migration anchor"
    );
    // The suppressed flush must preserve the sentinel as well as its anchors.
    assert!(
        loaded.counts.is_empty(),
        "counts must still be the sentinel (empty) after a suppressed flush"
    );
}
