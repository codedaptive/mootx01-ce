// codechi:test zit
use super::*;

// MARK: - Multi-source and remove

#[test]
fn multi_source_remove_excludes_removed_source() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let text_a = "Cryptography is the practice of securing communication using \
                  mathematical algorithms and secret keys for authentication.";
    let text_b = "Machine learning enables computers to learn from data without \
                  explicit programming, using neural network architectures.";

    corpus.ingest(text_a, "source-crypto", NOW_MILLIS).unwrap();
    corpus.ingest(text_b, "source-ml", NOW_MILLIS).unwrap();
    corpus.remove("source-crypto").expect("remove must succeed");

    let crypto_results = corpus
        .recall("cryptography authentication", 10, NOW_MILLIS)
        .unwrap();
    assert!(
        crypto_results
            .iter()
            .all(|r| r.chunk.source_id != "source-crypto"),
        "removed source must not appear in recall"
    );
}

#[test]
fn remove_nonexistent_source_is_noop() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    corpus
        .remove("never-ingested")
        .expect("remove of nonexistent source must not error");
}

// MARK: - Count

#[test]
fn count_initially_zero() {
    let corpus = make_corpus();
    assert_eq!(corpus.count().unwrap(), 0);
}

#[test]
fn count_increases_after_ingest() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    corpus.ingest("First document text.", "doc-1", NOW_MILLIS).unwrap();
    assert!(corpus.count().unwrap() >= 1);
}

#[test]
fn count_excludes_removed_source() {
    // count() reports live recall content only: removing the sole source drops it
    // to zero (chunk rows survive in the append-only store). Re-ingest reactivates.
    let _guard = shared_lock();
    let corpus = make_corpus();
    corpus
        .ingest("Some content for removal test.", "src-x", NOW_MILLIS)
        .unwrap();
    let before = corpus.count().unwrap();
    assert!(before >= 1);
    corpus.remove("src-x").unwrap();
    assert_eq!(corpus.count().unwrap(), 0, "removed source must not be counted");
    corpus
        .ingest("Some content for removal test.", "src-x", NOW_MILLIS)
        .unwrap();
    assert_eq!(corpus.count().unwrap(), before, "re-ingest reactivates the source");
}

// A reindex after remove must NOT resurrect the
// removed source — reindex reads the append-only chunks table and must use ACTIVE
// chunks only (the auto-reindex daemon makes this a normal-operation hazard).
#[test]
fn reindex_does_not_resurrect_removed_source() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let text_a = "Cryptography secures communication using mathematical algorithms and keys.";
    let text_b = "Machine learning trains neural networks on data without explicit rules.";
    corpus.ingest(text_a, "source-crypto", NOW_MILLIS).unwrap();
    corpus.ingest(text_b, "source-ml", NOW_MILLIS).unwrap();

    corpus.remove("source-crypto").expect("remove");
    corpus.reindex(NOW_MILLIS).expect("reindex");

    let results = corpus
        .recall("cryptography authentication keys", 10, NOW_MILLIS)
        .unwrap();
    assert!(
        results.iter().all(|r| r.chunk.source_id != "source-crypto"),
        "reindex must not resurrect the removed source"
    );
    let ml = corpus
        .recall("neural network learning data", 10, NOW_MILLIS)
        .unwrap();
    assert!(
        ml.iter().any(|r| r.chunk.source_id == "source-ml"),
        "non-removed source must survive reindex"
    );
}

// A batch import path: sources arrive via
// ingest_batch (the drain path); the active-chunks fix must hold there too.
#[test]
fn batch_import_reindex_does_not_resurrect_removed_source() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    corpus
        .ingest_batch(&[
            (
                "Cryptography secures communication using mathematical algorithms and keys."
                    .to_string(),
                "source-crypto".to_string(),
                NOW_MILLIS,
            ),
            (
                "Machine learning trains neural networks on data without explicit rules."
                    .to_string(),
                "source-ml".to_string(),
                NOW_MILLIS,
            ),
        ])
        .expect("ingest_batch");
    corpus.remove("source-crypto").expect("remove");
    corpus.reindex(NOW_MILLIS).expect("reindex");

    let results = corpus
        .recall("cryptography authentication keys", 10, NOW_MILLIS)
        .unwrap();
    assert!(
        results.iter().all(|r| r.chunk.source_id != "source-crypto"),
        "batch-imported removed source must not resurrect on reindex"
    );
    let ml = corpus
        .recall("neural network learning data", 10, NOW_MILLIS)
        .unwrap();
    assert!(
        ml.iter().any(|r| r.chunk.source_id == "source-ml"),
        "non-removed batch-imported source must survive reindex"
    );
}
