// codechi:test rit
// Past 150 lines: two cases of one race, provider publication against an admission pending from before the snapshot, each 80 to 130 lines of engine setup and checks.
use super::*;

#[test]
fn provider_publication_does_not_refold_pre_snapshot_pending_admission() {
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
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: anchor.id.clone(),
                revision: anchor.revision,
                digest: anchor.digest.clone(),
            },
            None,
            NOW,
        )
        .expect("checkpoint anchor");

    let pending_text = "pre snapshot pending vocabulary";
    let pending = CorpusContentRecord {
        id: "pending".into(),
        revision: 1,
        digest: content_digest(pending_text),
        text: pending_text.into(),
        filed_at_millis: 1_000,
        dense_composition_text: None,
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    source.add(pending.clone());

    source.block_next_record(&anchor.id);
    let retraining_engine = Arc::clone(&engine);
    let retrain = std::thread::spawn(move || {
        retraining_engine
            .train_trainable_slots(NOW + 1, true)
            .expect("force retrain");
    });
    assert!(
        source.wait_until_blocked(),
        "provider_publication_does_not_refold_pre_snapshot_pending_admission: timed out \
         waiting for retrain thread to block on anchor record fetch"
    );
    let admission_engine = Arc::clone(&engine);
    let pending_for_admission = pending.clone();
    let admission = std::thread::spawn(move || {
        admission_engine
            .apply_change(
                &CorpusContentChange::Upsert {
                    id: pending_for_admission.id,
                    revision: pending_for_admission.revision,
                    digest: pending_for_admission.digest,
                },
                None,
                NOW + 1,
            )
            .expect("apply pre-snapshot pending admission");
    });
    // The admission commits under the counts commit lock (`commit_direct_index`),
    // which the blocked retrain holds. Nothing signals a thread waiting on that
    // lock, so the test gives the admission 50 ms to reach it before the release.
    std::thread::sleep(Duration::from_millis(50));
    source.release_blocked_record();
    retrain.join().expect("join retrain");
    admission.join().expect("join admission");

    let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let after = counts_store
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts")
        .expect("counts row");
    assert_eq!(after.document_count, 2);
    assert_eq!(
        counts_store
            .reference_for("random-indexing-v1", "1.1.0", &pending.id)
            .expect("load pending reference"),
        None
    );
    assert_eq!(
        CorpusIndexStateStore::new(Arc::clone(&storage))
            .state(&pending.id)
            .expect("load pending checkpoint")
            .map(|state| state.digest),
        Some(pending.digest)
    );

    let reopened = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        source as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }],
    )
    .expect("reopen engine");
    assert_eq!(reopened.maintained_document_count(), 2);
}

#[test]
fn provider_publication_marker_survives_reopen_before_admission() {
    use corpus_kit_providers::RandomIndexingProvider;

    let storage = in_memory_storage();
    let text = "published before delayed admission";
    let pending = CorpusContentRecord {
        id: "pending-reopen".into(),
        revision: 1,
        digest: content_digest(text),
        text: text.into(),
        filed_at_millis: 1_000,
        dense_composition_text: None,
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    let source = Arc::new(PublicationRaceSource::new(vec![pending.clone()]));
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    let models = || {
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }]
    };
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        models(),
    )
    .expect("open engine");
    engine
        .train_trainable_slots(NOW, false)
        .expect("publish pending content");
    engine
        .persist_counts_snapshot(NOW + 1)
        .expect("compact counts while marker is pending");

    let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
    assert_eq!(
        counts_store
            .reference_for("random-indexing-v1", "1.1.0", &pending.id)
            .expect("load marker")
            .map(|reference| reference.is_subsumed()),
        Some(true)
    );

    let reopened = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        models(),
    )
    .expect("reopen engine");
    reopened
        .apply_change(
            &CorpusContentChange::Upsert {
                id: pending.id.clone(),
                revision: pending.revision,
                digest: pending.digest.clone(),
            },
            None,
            NOW + 2,
        )
        .expect("apply delayed admission after reopen");

    let after = counts_store
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts")
        .expect("counts row");
    assert_eq!(after.document_count, 1);
    assert_eq!(
        counts_store
            .reference_for("random-indexing-v1", "1.1.0", &pending.id)
            .expect("load consumed marker"),
        None
    );
    assert_eq!(reopened.maintained_document_count(), 1);
}
