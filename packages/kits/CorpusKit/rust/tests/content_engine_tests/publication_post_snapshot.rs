// codechi:test rit
use super::*;

#[test]
fn provider_publication_preserves_post_snapshot_admission() {
    use corpus_kit_providers::RandomIndexingProvider;

    let storage = in_memory_storage();
    let anchor_text = "publication anchor";
    let anchor = CorpusContentRecord {
        id: "anchor".into(),
        revision: 1,
        digest: content_digest(anchor_text),
        text: anchor_text.into(),
        filed_at_millis: 1_000,
        dense_composition_text: None,
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    let source = Arc::new(PublicationRaceSource::new(vec![anchor.clone()]));
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            config,
            Arc::clone(&source) as Arc<dyn CorpusContentSource>,
            vec![EmbeddingModelConfig::RandomIndexing {
                provider: Box::new(RandomIndexingProvider::new()),
            }],
        )
        .expect("open engine"),
    );
    engine
        .train_trainable_slots(NOW, false)
        .expect("train anchor");

    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("corpus_provider_counts", "model_id"),
            TypedValue::Text("random-indexing-v1".to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("corpus_provider_counts", "model_version"),
            TypedValue::Text("1.1.0".to_string()),
        ),
    ]);
    assert_eq!(
        storage
            .row_store()
            .delete("corpus_provider_counts", &predicate)
            .expect("delete counts row"),
        1,
        "setup: exactly one RI counts row deleted"
    );

    source.block_next_record(&anchor.id);
    let retraining_engine = Arc::clone(&engine);
    let retrain = std::thread::spawn(move || {
        retraining_engine
            .train_trainable_slots(NOW + 1, true)
            .expect("force retrain");
    });
    assert!(
        source.wait_until_blocked(),
        "provider_publication_preserves_post_snapshot_admission: timed out waiting for \
         retrain thread to block on anchor record fetch"
    );

    let late_text = "post snapshot vocabulary";
    let late = CorpusContentRecord {
        id: "late".into(),
        revision: 1,
        digest: content_digest(late_text),
        text: late_text.into(),
        filed_at_millis: 1_000,
        dense_composition_text: None,
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    source.add(late.clone());
    let admission_engine = Arc::clone(&engine);
    let admission = std::thread::spawn(move || {
        admission_engine
            .apply_change(
                &CorpusContentChange::Upsert {
                    id: late.id,
                    revision: late.revision,
                    digest: late.digest,
                },
                None,
                NOW + 1,
            )
            .expect("apply post-snapshot admission");
    });
    // The admission commits under the counts commit lock (`commit_direct_index`),
    // which the blocked retrain holds. Nothing signals a thread waiting on that
    // lock, so the test gives the admission 50 ms to reach it before the release.
    std::thread::sleep(Duration::from_millis(50));
    source.release_blocked_record();
    retrain.join().expect("join retrain");
    admission.join().expect("join admission");
    assert_eq!(
        engine.training_path_decisions().get("random-indexing-v1"),
        Some(&TrainingPathDecision::Corpus(CorpusPathReason::NoCountsRow)),
        "the retrain must publish from the corpus after the counts restore miss"
    );

    let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let after = counts_store
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts")
        .expect("counts row");
    assert_eq!(after.document_count, 2);
    assert_eq!(
        counts_store
            .reference_for("random-indexing-v1", "1.1.0", "late")
            .expect("load late reference")
            .map(|reference| reference.digest),
        Some(content_digest(late_text))
    );
}
