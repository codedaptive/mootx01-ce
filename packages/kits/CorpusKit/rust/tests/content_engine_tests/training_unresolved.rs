// codechi:test rit
use super::*;

/// SPEC B-22 guard 6 and B-14's skipped-ID sentinel; twin
/// CorpusContentEngineTests.unresolvedPendingReferenceRetrainsFromSurvivingContent.
#[test]
fn unresolved_pending_reference_retrains_from_surviving_content() {
    let storage = in_memory_storage();
    let records = MutableSource::new();
    records.put("anchor", "surviving anchor");
    let source = Arc::new(MissingPendingSource {
        source: records,
        missing_ids: vec!["missing".into()],
    });
    let engine = open_attached_engine(&storage, source,
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(FoldSafeGuardProvider(
            corpus_kit_providers::RandomIndexingProvider::new())) }]);
    engine.train_trainable_slots(NOW, false).unwrap();
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    counts.upsert_reference_into(&PersistedCountsReference {
        model_id: "random-indexing-v1".into(), model_version: "1.1.0".into(),
        content_id: "missing".into(), revision: 1, digest: "missing-digest".into(),
        updated_at_millis: NOW, flags: 0, growth_term_digests: Vec::new(),
    }, &storage.row_store()).unwrap();
    assert!(counts.references("random-indexing-v1", "1.1.0").unwrap().iter()
        .any(|reference| reference.content_id == "missing" && !reference.is_subsumed()));
    engine.train_trainable_slots(NOW + 1, true).unwrap();
    assert_eq!(engine.training_path_decisions().get("random-indexing-v1"),
        Some(&TrainingPathDecision::Corpus(CorpusPathReason::PendingUnresolvable)));
    let references = counts.references("random-indexing-v1", "1.1.0").unwrap();
    assert_eq!(references.len(), 2);
    assert_eq!(references.iter().filter(|reference|
        reference.content_id == "anchor" && reference.revision == 1
            && reference.digest == content_digest("surviving anchor") && reference.is_subsumed()
    ).count(), 1);
    assert_eq!(references.iter().filter(|reference|
        reference.content_id == "missing" && reference.revision == 0
            && reference.digest.is_empty() && !reference.is_subsumed()
    ).count(), 1);
    let basis = corpus_kit::basis_store::BasisStore::new(Arc::clone(&storage))
        .load("random-indexing-v1", "1.1.0").unwrap().unwrap();
    assert_eq!(basis.trained_chunk_count, 1);
    let mut expected = corpus_kit_providers::RandomIndexingProvider::new();
    corpus_kit::TrainableEmbeddingBasis::train_on_corpus(&mut expected, &["surviving anchor"]);
    assert_eq!(basis.basis, expected.serialize_basis());
}

/// SPEC B-22 guard 6 and B-14 sentinel rule (S-448).
#[test]
fn indexed_unresolved_sentinel_keeps_indexed_revision_and_digest() {
    let storage = in_memory_storage();
    let records = MutableSource::new();
    records.put("anchor", "surviving anchor");
    let source = Arc::new(TemporarilyUnresolvedSource {
        source: Arc::clone(&records),
        unresolved: std::sync::atomic::AtomicBool::new(false),
    });
    let engine = open_attached_engine(
        &storage,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(FoldSafeGuardProvider(
                corpus_kit_providers::RandomIndexingProvider::new(),
            )),
        }],
    );
    engine.train_trainable_slots(NOW, false).unwrap();
    records.put("flaky", "flaky body words");
    engine.index_content("flaky", NOW + 1).unwrap();

    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let basis = corpus_kit::basis_store::BasisStore::new(Arc::clone(&storage));
    let references = counts.references("random-indexing-v1", "1.1.0").unwrap();
    let flaky: Vec<_> = references.iter().filter(|r| r.content_id == "flaky").collect();
    assert_eq!(flaky.len(), 1);
    assert!(!flaky[0].is_subsumed());
    assert_eq!(flaky[0].revision, 1);
    assert_eq!(flaky[0].digest, content_digest("flaky body words"));
    assert_eq!(basis.load("random-indexing-v1", "1.1.0").unwrap().unwrap().trained_chunk_count, 1);

    source.unresolved.store(true, Ordering::SeqCst);
    engine.train_trainable_slots(NOW + 2, true).unwrap();
    assert_eq!(engine.training_path_decisions().get("random-indexing-v1"),
        Some(&TrainingPathDecision::Corpus(CorpusPathReason::PendingUnresolvable)));
    let references = counts.references("random-indexing-v1", "1.1.0").unwrap();
    let flaky: Vec<_> = references.iter().filter(|r| r.content_id == "flaky").collect();
    assert_eq!(flaky.len(), 1);
    assert!(!flaky[0].is_subsumed());
    assert_eq!(flaky[0].revision, 1);
    assert_eq!(flaky[0].digest, content_digest("flaky body words"));
    assert_eq!(basis.load("random-indexing-v1", "1.1.0").unwrap().unwrap().trained_chunk_count, 1);

    let document_count = counts.growth_anchor("random-indexing-v1", "1.1.0")
        .unwrap().unwrap().document_count;
    records.records.lock().unwrap().get_mut("flaky").unwrap().revision = 2;
    source.unresolved.store(false, Ordering::SeqCst);
    engine.index_content("flaky", NOW + 3).unwrap();
    let references = counts.references("random-indexing-v1", "1.1.0").unwrap();
    let flaky: Vec<_> = references.iter().filter(|r| r.content_id == "flaky").collect();
    assert_eq!(flaky.len(), 1);
    assert!(!flaky[0].is_subsumed());
    assert_eq!(flaky[0].revision, 1);
    assert_eq!(flaky[0].digest, content_digest("flaky body words"));
    assert!(flaky[0].growth_term_digests.is_empty());
    assert_eq!(counts.growth_anchor("random-indexing-v1", "1.1.0")
        .unwrap().unwrap().document_count, document_count);
}
