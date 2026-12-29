// codechi:test zit
use super::*;

// ─── WB1: whole-blob branch ──────────────────────────────────────────────────

/// WB1 — whole-blob branch: a provider that does not decompose has its one
/// complete blob stored byte-for-byte, with the caller's anchors and time. The
/// stale v4 rows for the model are cleared. `corpus_provider_vocab` is never
/// queried, written, deleted or counted, and the seeded v3 rows are left as they
/// were.
#[test]
fn wb1_wholeblob_persist_stores_blob_clears_stale_v4_without_touching_vocab() {
    let st = open_in_memory();
    let store = CorpusProviderCountsStore::new(st.clone());
    seed_stale_state(&st, &store, WHOLEBLOB_MODEL);
    seed_shared_payloads(&st, &store);

    let provider = FixedWholeBlobProvider;
    let as_trainable = &provider as &dyn TrainableEmbeddingBasis;
    assert!(
        as_trainable.decompose_counts().is_none(),
        "precondition: the fixture must take the whole-blob branch"
    );
    assert_eq!(
        as_trainable.serialize_counts(),
        WHOLEBLOB_COUNTS,
        "precondition: the fixture's blob is the fixed fixture"
    );

    let log: AccessLog = Arc::new(Mutex::new(Vec::new()));
    persist_transaction(&st, &store, as_trainable, true, &log);

    // Positive state: the blob byte-for-byte, the anchors, and the cleared v4 rows.
    let loaded = store
        .load(WHOLEBLOB_MODEL, MODEL_VERSION)
        .expect("load must succeed")
        .expect("counts row must be present");
    assert_eq!(
        loaded.counts, WHOLEBLOB_COUNTS,
        "the whole-blob branch must store the provider's blob byte-for-byte"
    );
    assert_eq!(loaded.document_count, WHOLEBLOB_DOC_COUNT, "doc anchor must be the caller's value");
    assert_eq!(loaded.vocab_size, WHOLEBLOB_VOCAB_SIZE, "vocab anchor must be the caller's value");
    assert_eq!(loaded.updated_at_millis, PERSIST_MILLIS, "updated_at must be the caller's now");
    assert!(
        store
            .load_term_payloads(WHOLEBLOB_MODEL)
            .expect("load v4 payloads must succeed")
            .is_empty(),
        "the whole-blob write must clear the seeded stale v4 payloads for this model"
    );

    assert_foreign_payloads(&store);

    // The recorder must have observed the writes, so the vocabulary check below is not vacuous.
    assert!(
        logged(&log, "upsert", "corpus_provider_counts"),
        "the recorder must observe the counts-row write"
    );
    assert!(
        logged(&log, "delete", "corpus_provider_term_payload"),
        "the recorder must observe the v4 clear"
    );

    // The retirement: no call on the v3 table during the persist.
    let vocab = vocab_accesses(&log);
    assert!(
        vocab.is_empty(),
        "persist_counts_into (whole-blob branch) must never query, write, delete or count \
         corpus_provider_vocab; recorded vocab accesses: {vocab:?}"
    );

    // The seeded v3 rows are untouched (verification, outside the window).
    assert_eq!(
        store
            .load_vocab(WHOLEBLOB_MODEL, MODEL_VERSION)
            .expect("load v3 rows must succeed"),
        vec![(LEGACY_TERM.to_string(), vector(5))],
        "the seeded v3 vocab row must survive the persist"
    );
}
