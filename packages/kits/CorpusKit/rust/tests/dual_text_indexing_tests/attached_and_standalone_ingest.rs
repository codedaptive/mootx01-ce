// codechi:test zit
use super::*;

// ─── Source-protocol (attached) mode tests ────────────────────────────────────

#[test]
fn source_protocol_dense_text_supplied_via_record() {
    // In attached mode the source adapter is responsible for populating
    // dense_composition_text in the records it returns. The engine uses
    // effective_dense_text() for embedding; the lexical text goes to BM25.
    // This test verifies the record-passing contract end-to-end.
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();

    let source = DualTextStaticSource::new(vec![
        CorpusContentRecord {
            id: "doc1".into(),
            revision: 1,
            digest: content_digest("lexical about dogs"),
            text: "lexical about dogs".into(),
            filed_at_millis: 1_000,
            dense_composition_text: Some("dense summary of dogs".into()),
            ssc_facts: None, // supplied by GLK layer (schema 19)
        },
    ]);

    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("open engine");

    // Should succeed: the engine resolves effective_dense_text() from the record.
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "doc1".into(),
                revision: 1,
                digest: content_digest("lexical about dogs"),
            },
            None,
            NOW,
        )
        .expect("apply change with dense text in source");
}

#[test]
fn source_protocol_nil_dense_text_means_lexical_used_for_both() {
    // A source that supplies None dense_composition_text must behave identically
    // to lexical-only ingest: lexical text is used for both BM25 and the float lane.
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();

    let source = DualTextStaticSource::new(vec![
        CorpusContentRecord {
            id: "doc1".into(),
            revision: 1,
            digest: content_digest("only lexical text"),
            text: "only lexical text".into(),
            filed_at_millis: 1_000,
            dense_composition_text: None, // explicit None: lexical text for both lanes
            ssc_facts: None, // supplied by GLK layer (schema 19)
        },
    ]);

    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("open engine");

    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "doc1".into(),
                revision: 1,
                digest: content_digest("only lexical text"),
            },
            None,
            NOW,
        )
        .expect("apply change with nil dense text");
}

// ─── Standalone ingest dual-text tests ───────────────────────────────────────

#[test]
fn standalone_ingest_nil_dense_text_backward_compat() {
    // The standard ingest path (no dense text) takes the lexical-only route.
    let (engine, store, _storage) = make_standalone_with_store();

    let record = store.put("lexical content only", "doc1", NOW).unwrap();
    assert!(record.dense_composition_text.is_none());

    engine
        .index_content("doc1", NOW)
        .expect("index without dense text");

    // Recall must work: the lexical text was BM25-indexed.
    let hits = engine.recall("lexical", 5).expect("recall");
    assert!(hits.iter().any(|h| h.id == "doc1"), "doc1 must appear in recall");
}

#[test]
fn standalone_ingest_with_dense_text_stores_and_uses_it() {
    let (engine, store, _storage) = make_standalone_with_store();

    store
        .put_with_dense_text(
            "original lexical content",
            Some("dense composition representation"),
            "doc1",
            NOW,
        )
        .expect("put with dense text");

    engine
        .index_content("doc1", NOW)
        .expect("index with dense text");

    // BM25 was indexed on the lexical text — recall on lexical tokens must work.
    let hits = engine.recall("lexical", 5).expect("recall");
    assert!(hits.iter().any(|h| h.id == "doc1"), "doc1 must appear via BM25 on lexical text");
}
