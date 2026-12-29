// codechi:test rit
use super::*;

// ─── DP1: decomposing branch ─────────────────────────────────────────────────

/// DP1 — decomposing branch: a provider that splits its counts writes the header
/// to the counts row and the term pairs to the v4 pair, replacing the stale v4
/// rows. It stores the caller's anchors and time. It never queries, writes,
/// deletes or counts `corpus_provider_vocab`, and the seeded v3 rows are left as
/// they were.
#[test]
fn dp1_decomposing_persist_writes_header_and_v4_payloads_without_touching_vocab() {
    let st = open_in_memory();
    let store = CorpusProviderCountsStore::new(st.clone());
    seed_stale_state(&st, &store, RI_MODEL);

    let mut provider = RandomIndexingProvider::new();
    provider.train_on_corpus(&RI_TEXTS);
    assert_eq!(
        provider.counts_vocabulary_size(),
        RI_TERMS.len(),
        "precondition: the RI fold must produce exactly RI_TERMS"
    );
    let as_trainable = &provider as &dyn TrainableEmbeddingBasis;
    let (header, terms) = as_trainable
        .decompose_counts()
        .expect("RandomIndexingProvider must decompose its counts");

    let log: AccessLog = Arc::new(Mutex::new(Vec::new()));
    persist_transaction(&st, &store, as_trainable, true, &log);

    // Positive state: the header and the anchors, read back through the real storage.
    let loaded = store
        .load(RI_MODEL, MODEL_VERSION)
        .expect("load must succeed")
        .expect("counts row must be present");
    assert_eq!(loaded.counts, header, "the counts row must hold the decomposed header");
    assert_eq!(&loaded.counts[..4], b"RICT", "the header must begin with the RICT magic");
    assert_eq!(loaded.document_count, RI_DOC_COUNT, "doc anchor must be the caller's value");
    assert_eq!(loaded.vocab_size, RI_VOCAB_SIZE, "vocab anchor must be the caller's value");
    assert_eq!(loaded.updated_at_millis, PERSIST_MILLIS, "updated_at must be the caller's now");

    // Positive state: the v4 pair holds exactly the decomposed terms, and the stale v4 row is gone.
    let mut payloads = store
        .load_term_payloads(RI_MODEL)
        .expect("load v4 payloads must succeed");
    payloads.sort();
    let mut expected_terms = terms;
    expected_terms.sort();
    let names: Vec<&str> = payloads.iter().map(|(term, _)| term.as_str()).collect();
    assert_eq!(names, RI_TERMS, "the v4 pair must hold exactly the RI vocabulary");
    assert_eq!(payloads, expected_terms, "each v4 payload must be the decomposed term bytes");
    for (term, vector) in &payloads {
        assert_eq!(
            vector.len(),
            RI_TERM_PAYLOAD_BYTES,
            "term {term} payload must be a u32 count plus 2048 f32 values"
        );
    }

    // The recorder must have observed the writes, so the vocabulary check below is not vacuous.
    assert!(
        logged(&log, "upsert", "corpus_provider_counts"),
        "the recorder must observe the counts-row write"
    );
    assert!(
        logged(&log, "upsert", "corpus_provider_term_payload"),
        "the recorder must observe the v4 payload writes"
    );

    // The retirement: no call on the v3 table during the persist.
    let vocab = vocab_accesses(&log);
    assert!(
        vocab.is_empty(),
        "persist_counts_into (decomposing branch) must never query, write, delete or count \
         corpus_provider_vocab; recorded vocab accesses: {vocab:?}"
    );

    // The seeded v3 rows are untouched (verification, outside the window).
    assert_eq!(
        store
            .load_vocab(RI_MODEL, MODEL_VERSION)
            .expect("load v3 rows must succeed"),
        vec![(LEGACY_TERM.to_string(), vector(5))],
        "the seeded v3 vocab row must survive the persist"
    );
}
