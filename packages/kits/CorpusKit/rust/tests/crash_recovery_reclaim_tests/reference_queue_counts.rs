// codechi:test rit
// Past 150 lines: two cases of one rule, a duplicate reference batch or a remove and re-add folds into the counts once, each about 90 lines of engine setup and checks.
use super::*;

#[test]
fn duplicate_reference_batch_commits_counts_and_checkpoint_once() {
    use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
    use corpus_kit_providers::RandomIndexingProvider;

    let (storage, _temp_dir, _sqlite_path) = make_scratch_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    source
        .put("training anchor vocabulary", "drawer-anchor", NOW_MILLIS)
        .expect("put anchor");
    let models = || {
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }]
    };
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            config,
            Arc::clone(&source) as Arc<dyn CorpusContentSource>,
            models(),
        )
        .expect("engine"),
    );
    engine
        .train_trainable_slots(NOW_MILLIS, false)
        .expect("train anchor");
    let record = source
        .put(
            "new unique queue vocabulary",
            "drawer-queued",
            NOW_MILLIS + 1,
        )
        .expect("put queued content");
    let job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id,
            revision: record.revision,
            digest: record.digest,
        },
        Some("duplicate-cursor".to_string()),
    );
    engine
        .enqueue_change_batch(&[(job.clone(), NOW_MILLIS + 1), (job, NOW_MILLIS + 2)])
        .expect("enqueue duplicate references");
    engine.await_ingest_drain().expect("drain duplicate batch");
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage))
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts")
        .expect("counts row");
    assert_eq!(
        counts.document_count, 2,
        "the anchor columns advance transactionally; the base blob stays compact"
    );
    assert_eq!(
        CorpusProviderCountsStore::new(Arc::clone(&storage))
            .references("random-indexing-v1", "1.1.0")
            .expect("load count references")
            .into_iter()
            .filter(|reference| !reference.is_subsumed())
            .count(),
        1,
        "duplicate reference batch must persist one exact delta"
    );
    assert_eq!(engine.maintained_document_count(), 2);
    let anchor = engine.maintained_vocab_anchor();
    engine.drop_ingest_queue();

    let reopened = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        source as Arc<dyn CorpusContentSource>,
        models(),
    )
    .expect("reopen engine");
    assert_eq!(reopened.maintained_document_count(), 2);
    assert_eq!(reopened.maintained_vocab_anchor(), anchor);
    assert_eq!(
        reopened.applied_feed_cursor().expect("cursor"),
        Some("duplicate-cursor".to_string())
    );
}

#[test]
fn queue_remove_readd_does_not_double_fold_counts_reference() {
    use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
    use corpus_kit_providers::RandomIndexingProvider;

    let (storage, _temp_dir, _sqlite_path) = make_scratch_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    source
        .put("training anchor", "anchor", NOW_MILLIS)
        .expect("put anchor");
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    let engine = Arc::new(CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }],
    )
    .expect("engine"));
    engine
        .train_trainable_slots(NOW_MILLIS, false)
        .expect("train anchor");

    let first = source
        .put("identity delta", "readd", NOW_MILLIS + 1)
        .expect("put first");
    let first_job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: first.id,
            revision: first.revision,
            digest: first.digest,
        },
        Some("readd-1".into()),
    );
    engine
        .enqueue_change_batch(&[(first_job, NOW_MILLIS + 1)])
        .expect("enqueue first");
    engine.await_ingest_drain().expect("drain first");
    assert_eq!(engine.maintained_document_count(), 2);

    source.remove("readd", NOW_MILLIS + 2).expect("remove");
    let remove_job = ContentIndexJob::from_change(
        &CorpusContentChange::Remove {
            id: "readd".into(),
            revision: first.revision,
        },
        Some("readd-2".into()),
    );
    engine
        .enqueue_change_batch(&[(remove_job, NOW_MILLIS + 2)])
        .expect("enqueue remove");
    engine.await_ingest_drain().expect("drain remove");

    let second = source
        .put("identity delta", "readd", NOW_MILLIS + 3)
        .expect("put second");
    let second_job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: second.id,
            revision: second.revision,
            digest: second.digest,
        },
        Some("readd-3".into()),
    );
    engine
        .enqueue_change_batch(&[(second_job, NOW_MILLIS + 3)])
        .expect("enqueue second");
    engine.await_ingest_drain().expect("drain second");

    assert_eq!(engine.maintained_document_count(), 2);
    assert_eq!(
        CorpusProviderCountsStore::new(Arc::clone(&storage))
            .references("random-indexing-v1", "1.1.0")
            .expect("references")
            .into_iter()
            .filter(|reference| !reference.is_subsumed())
            .count(),
        1
    );
    engine.drop_ingest_queue();
}
