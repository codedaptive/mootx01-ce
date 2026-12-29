// codechi:test rit
use super::*;

#[test]
fn direct_checkpoint_failure_rolls_back_counts_admission() {
    use corpus_kit_providers::RandomIndexingProvider;

    let scratch = ScratchDir::new("direct-atomic");
    let root = scratch.path();
    let path = root.join("estate.sqlite");
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("open SQLite storage"),
    );
    storage
        .migrate(&CorpusDocumentStore::schema_declaration())
        .expect("document schema");
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    source
        .put("direct atomic anchor", "anchor", NOW)
        .expect("put anchor");
    let configuration = CorpusContentConfiguration::new(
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
        configuration,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        models(),
    )
    .expect("open engine");
    engine
        .train_trainable_slots(NOW, false)
        .expect("train anchor");

    let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let before = counts_store
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts")
        .expect("counts row");
    let revision = source
        .put(
            "direct atomic novel vocabulary",
            "direct-atomic",
            NOW + 1,
        )
        .expect("put direct revision");

    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open trigger connection")
        .execute_batch(
            "CREATE TRIGGER fail_direct_checkpoint \
             BEFORE INSERT ON corpus_index_state \
             BEGIN SELECT RAISE(ABORT, 'injected direct checkpoint failure'); END;",
        )
        .expect("install checkpoint trigger");
    let result = engine.apply_change(
        &CorpusContentChange::Upsert {
            id: revision.id.clone(),
            revision: revision.revision,
            digest: revision.digest.clone(),
        },
        Some("direct-atomic-1"),
        NOW + 1,
    );
    assert!(result.is_err(), "checkpoint trigger must fail direct apply");

    let after_failure = counts_store
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts after failure")
        .expect("counts row after failure");
    assert_eq!(after_failure.document_count, before.document_count);
    assert_eq!(after_failure.vocab_size, before.vocab_size);
    assert_eq!(
        counts_store
            .references("random-indexing-v1", "1.1.0")
            .expect("load references")
            .into_iter()
            .filter(|reference| !reference.is_subsumed())
            .count(),
        0
    );
    assert!(
        CorpusIndexStateStore::new(Arc::clone(&storage))
            .state(&revision.id)
            .expect("load failed checkpoint")
            .is_none()
    );

    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open trigger cleanup connection")
        .execute_batch("DROP TRIGGER fail_direct_checkpoint;")
        .expect("drop checkpoint trigger");
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: revision.id.clone(),
                revision: revision.revision,
                digest: revision.digest.clone(),
            },
            Some("direct-atomic-1"),
            NOW + 1,
        )
        .expect("retry direct apply");
    let after_retry = counts_store
        .load("random-indexing-v1", "1.1.0")
        .expect("load counts after retry")
        .expect("counts row after retry");
    assert_eq!(after_retry.document_count, before.document_count + 1);
    assert_eq!(
        counts_store
            .references("random-indexing-v1", "1.1.0")
            .expect("load retry references")
            .into_iter()
            .filter(|reference| !reference.is_subsumed())
            .count(),
        1
    );
    assert_eq!(
        CorpusIndexStateStore::new(Arc::clone(&storage))
            .state(&revision.id)
            .expect("load retry checkpoint")
            .map(|state| state.digest),
        Some(revision.digest)
    );

    drop(engine);
    drop(source);
    drop(storage);
}
