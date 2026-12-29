// codechi:test zit
// Past 150 lines: five cases of one rule, the persisted counts and their anchor across ingest, reopen, reindex and re-ingest, each about 40 lines of setup and checks.
use super::*;

#[test]
fn ingest_persists_counts_with_growing_anchor() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    let counts = CorpusProviderCountsStore::new(counts_storage_at(&path));

    // No counts row before any ingest.
    assert!(counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .is_none());

    corpus
        .ingest(RI_DOCS[0], "doc-0", NOW_MILLIS)
        .expect("ingest 0");
    let a0 = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("ingest must persist a counts row");
    assert_eq!(a0.document_count, 1);
    assert!(a0.vocab_size > 0);

    // A second ingest with new vocabulary grows both anchors.
    corpus
        .ingest(RI_DOCS[3], "doc-3", NOW_MILLIS)
        .expect("ingest 3");
    let a1 = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");
    assert_eq!(a1.document_count, 2);
    assert!(
        a1.vocab_size > a0.vocab_size,
        "new-vocabulary doc must grow the vocab anchor"
    );
}

#[test]
fn reopen_restores_counts_anchor() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    {
        let corpus = fresh_ri_corpus(storage_at(&path));
        for (i, doc) in RI_DOCS.iter().enumerate() {
            corpus
                .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
                .expect("ingest");
        }
    }
    let counts = CorpusProviderCountsStore::new(counts_storage_at(&path));
    let before = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");
    assert_eq!(before.document_count, RI_DOCS.len());

    // Reopen and ingest ONE more document. A reset accumulator would read 1;
    // a restored one continues from the persisted anchor.
    let reopened = fresh_ri_corpus(storage_at(&path));
    reopened
        .ingest("airplane wing flight sky", "doc-new", NOW_MILLIS)
        .expect("ingest new");
    let after = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");
    assert_eq!(
        after.document_count,
        RI_DOCS.len() + 1,
        "reopened accumulator must continue from the restored doc count, not reset"
    );
}

#[test]
fn reopened_corpus_retrains_on_reindex() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    {
        let corpus = fresh_ri_corpus(storage_at(&path));
        for (i, doc) in RI_DOCS.iter().enumerate() {
            corpus
                .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
                .expect("ingest");
        }
        corpus.reindex(NOW_MILLIS).expect("reindex");
    }
    let store = BasisStore::new(basis_storage_at(&path));
    assert_eq!(
        store
            .load(RI_MODEL_ID, RI_MODEL_VERSION)
            .expect("load")
            .expect("basis row")
            .trained_chunk_count,
        RI_DOCS.len()
    );

    // Reopen, add a doc, reindex. The reopened corpus keeps its empty-basis factory,
    // so reindex retrains the basis from scratch on the full 6-chunk corpus,
    // not only re-embedding it with the 5-chunk basis.
    let reopened = fresh_ri_corpus(storage_at(&path));
    reopened
        .ingest("airplane wing flight sky", "doc-new", NOW_MILLIS)
        .expect("ingest new");
    reopened.reindex(NOW_MILLIS).expect("reindex");

    assert_eq!(
        store
            .load(RI_MODEL_ID, RI_MODEL_VERSION)
            .expect("load")
            .expect("basis row")
            .trained_chunk_count,
        RI_DOCS.len() + 1,
        "reopened corpus must retrain on the full corpus (incl. the new doc)"
    );
}

#[test]
fn reingest_does_not_inflate_counts() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    let counts = CorpusProviderCountsStore::new(counts_storage_at(&path));

    for (i, doc) in RI_DOCS.iter().enumerate() {
        corpus
            .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
            .expect("ingest");
    }
    let chunk_count0 = corpus.count().expect("count");
    let a0 = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");
    assert_eq!(a0.document_count, RI_DOCS.len());

    // Re-ingest the IDENTICAL sources: same text + source_id → same
    // content-addressed chunk ids → idempotent no-op in the bundle store. The
    // maintained counts must NOT advance — the fold runs only over newly-inserted
    // chunks, of which there are none on the second pass.
    for (i, doc) in RI_DOCS.iter().enumerate() {
        corpus
            .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
            .expect("re-ingest");
    }
    let chunk_count1 = corpus.count().expect("count");
    let a1 = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");

    assert_eq!(
        chunk_count1, chunk_count0,
        "re-ingest must not add chunks (idempotent)"
    );
    assert_eq!(
        a1.document_count, a0.document_count,
        "re-ingest must not inflate the maintained document count"
    );
    assert_eq!(
        a1.vocab_size, a0.vocab_size,
        "re-ingest must not inflate the maintained vocabulary anchor"
    );
}

#[test]
fn reingest_batch_does_not_inflate_counts() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    let counts = CorpusProviderCountsStore::new(counts_storage_at(&path));

    let batch: Vec<(String, String, i64)> = RI_DOCS
        .iter()
        .enumerate()
        .map(|(i, d)| (d.to_string(), format!("doc-{i}"), NOW_MILLIS))
        .collect();
    corpus.ingest_batch(&batch).expect("ingest_batch");
    let chunk0 = corpus.count().expect("count");
    let a0 = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");
    assert_eq!(a0.document_count, RI_DOCS.len());

    // Re-import the IDENTICAL batch via the drain path: every chunk is an
    // idempotent no-op, so the maintained counts must not advance.
    corpus.ingest_batch(&batch).expect("re-ingest_batch");
    let a1 = counts
        .growth_anchor(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("growth_anchor")
        .expect("counts row");

    assert_eq!(
        corpus.count().expect("count"),
        chunk0,
        "batch re-import must not add chunks"
    );
    assert_eq!(
        a1.document_count, a0.document_count,
        "batch re-import must not inflate the maintained document count"
    );
    assert_eq!(
        a1.vocab_size, a0.vocab_size,
        "batch re-import must not inflate the maintained vocabulary anchor"
    );
}
