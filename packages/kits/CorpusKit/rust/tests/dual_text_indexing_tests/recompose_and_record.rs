// codechi:test zit
use super::*;

/// INTERFACE §§ 1.1, 424, 709, 867; twins: RecomposeDenseVectorTests.recomposesAfterDistillateWrite and recomposeLeaveBM25Unchanged.
#[test]
fn recompose_uses_dense_text_changes_similarity_and_preserves_bm25() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent).unwrap();
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage), config, Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Pretrained { provider: Box::new(RecordingDenseProvider { seen: Arc::clone(&seen) }) }],
    ).unwrap();
    let lexical = "reactor coolant temperature";
    store.put(lexical, "doc", NOW).unwrap();
    assert!(engine.index_content("doc", NOW).unwrap());
    let bm25 = engine.bm25_top_k("reactor coolant", 5).unwrap();
    assert!(!bm25.is_empty());
    let before = match engine.float_nearest("probe", 5) {
        corpus_kit::FloatLaneOutcome::Hits(hits) => hits.into_iter().find(|(id, _)| id == "doc").unwrap().1,
        other => panic!("expected float hit: {other:?}"),
    };
    store.put_with_dense_text(lexical, Some("dense summary"), "doc", NOW + 1).unwrap();
    seen.lock().unwrap().clear();
    assert!(engine.recompose_dense_vector("doc").unwrap());
    assert_eq!(&*seen.lock().unwrap(), &["dense summary".to_string()]);
    let after = match engine.float_nearest("probe", 5) {
        corpus_kit::FloatLaneOutcome::Hits(hits) => hits.into_iter().find(|(id, _)| id == "doc").unwrap().1,
        other => panic!("expected float hit: {other:?}"),
    };
    assert_ne!(before, after);
    assert_eq!(engine.bm25_top_k("reactor coolant", 5).unwrap(), bm25);
    store.put_with_dense_text(lexical, None, "doc", NOW + 2).unwrap();
    seen.lock().unwrap().clear();
    assert!(engine.recompose_dense_vector("doc").unwrap());
    assert_eq!(&*seen.lock().unwrap(), &[lexical.to_string()]);
}

/// INTERFACE 424, 709, 867; twin: RecomposeDenseVectorTests.returnsFalseForMissingRecord.
#[test]
fn returns_false_for_missing_record() {
    let (engine, _, storage) = make_standalone_with_store();
    let before = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    assert!(!engine.recompose_dense_vector("missing").unwrap());
    let after = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    assert_eq!(after.len(), before.len());
}

// ─── CorpusContentRecord unit tests ──────────────────────────────────────────

#[test]
fn effective_dense_text_fallback_to_lexical_text_when_none() {
    let record = CorpusContentRecord {
        id: "doc1".into(),
        revision: 1,
        digest: content_digest("lexical text"),
        text: "lexical text".into(),
        filed_at_millis: 1_000,
        dense_composition_text: None,
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    // When dense_composition_text is None, effective_dense_text() returns text.
    assert_eq!(record.effective_dense_text(), "lexical text");
}

#[test]
fn effective_dense_text_returns_dense_when_set() {
    let record = CorpusContentRecord {
        id: "doc1".into(),
        revision: 1,
        digest: content_digest("lexical text"),
        text: "lexical text".into(),
        filed_at_millis: 1_000,
        dense_composition_text: Some("dense text".into()),
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    assert_eq!(record.effective_dense_text(), "dense text");
    // Lexical text must remain unmodified.
    assert_eq!(record.text, "lexical text");
}
