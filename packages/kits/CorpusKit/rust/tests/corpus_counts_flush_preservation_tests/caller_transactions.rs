// codechi:test rit
use super::*;

// ─── TX1 and TX2: caller-supplied transaction rollbacks ──────────────────────

/// TX1 — rollback: the decomposing header, payloads and anchors must all roll back
/// with the caller-supplied transaction, with no vocabulary access.
#[test]
fn tx1_decomposing_persist_rolled_back_without_touching_vocab() {
    let st = open_in_memory();
    let store = CorpusProviderCountsStore::new(st.clone());
    seed_stale_state(&st, &store, RI_MODEL);

    let mut provider = RandomIndexingProvider::new();
    provider.train_on_corpus(&RI_TEXTS);
    let as_trainable = &provider as &dyn TrainableEmbeddingBasis;
    let (header, terms) = as_trainable.decompose_counts()
        .expect("RandomIndexingProvider must decompose its counts");
    assert_eq!(&header[..4], b"RICT", "fixture header magic");
    let mut names: Vec<&str> = terms.iter().map(|(term, _)| term.as_str()).collect();
    names.sort();
    assert_eq!(names, RI_TERMS, "fixture canonical tokens");

    let log: AccessLog = Arc::new(Mutex::new(Vec::new()));
    persist_transaction(&st, &store, as_trainable, false, &log);
    assert_stale_state_intact(&store, RI_MODEL, false);

    // The writes went through the caller's transaction row store.
    assert!(
        logged(&log, "upsert", "corpus_provider_counts"),
        "the counts-row write must go through the transaction row store the caller received"
    );

    // The retirement: no call on the v3 table during the persist.
    let vocab = vocab_accesses(&log);
    assert!(
        vocab.is_empty(),
        "persist_counts_into (decomposing branch, transaction) must never query, write, delete \
         or count corpus_provider_vocab; recorded vocab accesses: {vocab:?}"
    );

    assert_eq!(
        store
            .load_vocab(RI_MODEL, MODEL_VERSION)
            .expect("load v3 rows must succeed"),
        vec![(LEGACY_TERM.to_string(), vector(5))],
        "the seeded v3 vocab row must survive the rolled-back persist"
    );
}

/// TX2 — rollback: the whole-blob write goes through the row store the caller
/// receives from the transaction, and the block then fails. The rollback must
/// discard the blob, the anchors and the v4 clear together. The seeded state must
/// be exactly as it was. If any persist write had bypassed the caller's row store,
/// it would survive the rollback and these checks would fail. The vocabulary table
/// must not be accessed.
#[test]
fn tx2_wholeblob_persist_rolled_back_with_its_transaction_restores_seeded_state_without_touching_vocab() {
    let st = open_in_memory();
    let store = CorpusProviderCountsStore::new(st.clone());
    seed_stale_state(&st, &store, WHOLEBLOB_MODEL);
    seed_shared_payloads(&st, &store);

    let provider = FixedWholeBlobProvider;
    let as_trainable = &provider as &dyn TrainableEmbeddingBasis;

    let log: AccessLog = Arc::new(Mutex::new(Vec::new()));
    assert!(as_trainable.decompose_counts().is_none(), "fixture must use the whole-blob branch");
    assert_eq!(as_trainable.serialize_counts(), WHOLEBLOB_COUNTS, "fixture whole blob");
    persist_transaction(&st, &store, as_trainable, false, &log);

    // The seeded state is restored exactly after the rollback, including foreign payloads.
    assert_stale_state_intact(&store, WHOLEBLOB_MODEL, true);

    // The writes went through the caller's transaction row store.
    assert!(
        logged(&log, "upsert", "corpus_provider_counts"),
        "the counts-row write must go through the transaction row store the caller received"
    );

    // The retirement: no call on the v3 table during the persist.
    let vocab = vocab_accesses(&log);
    assert!(
        vocab.is_empty(),
        "persist_counts_into (whole-blob branch, transaction) must never query, write, delete \
         or count corpus_provider_vocab; recorded vocab accesses: {vocab:?}"
    );
}
