// codechi:test rit
use super::*;

/// SPEC B-14; twin ContentEngineAccountingFoundationTests.existing_sync_manifest_names_no_accounting_table.
#[test]
fn existing_sync_manifest_names_no_accounting_table() {
    let manifest = corpus_kit::CorpusKitSync::manifest("zone");
    let names: Vec<&str> = manifest.tables.iter().map(|table| table.name.as_str()).collect();
    assert_eq!(names, vec!["chunks", "corpus_erasures"]);
}

/// INTERFACE 988–997; twin ContentDrainBusyStoreTests.busyDetection.
#[test]
fn busy_detection() {
    use corpus_kit::CorpusKitError;
    for message in ["DatabaseBusy", "DatabaseLocked", "database is locked", "database table is locked"] {
        assert!(CorpusKitError::StoreUnavailable(message.into()).is_store_busy(), "{message}");
    }
    for error in [
        CorpusKitError::StoreUnavailable("DiskFull".into()),
        CorpusKitError::CounterExhausted,
        CorpusKitError::StaleRevision("stale".into()),
    ] {
        assert!(!error.is_store_busy(), "{error:?}");
    }
}

// ── Suites ───────────────────────────────────────────────────────────────

#[test]
fn document_store_satisfies_the_content_store_contract() {
    let storage = in_memory_storage();
    storage
        .migrate(&CorpusDocumentStore::schema_declaration())
        .expect("migrate");
    let store = CorpusDocumentStore::new(storage);
    exercise_content_store_conformance(&store);
}

#[test]
fn document_store_survives_reopen_on_sqlite() {
    let scratch = ScratchDir::new("docstore");
    let dir = scratch.path();
    let path = dir.join(format!("corpuskit-docstore-{}.sqlite3", Uuid::new_v4()));
    let path_str = path.to_string_lossy().to_string();

    {
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_str.clone(),
                busy_timeout_secs: 5.0,
            },
        );
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
        storage
            .migrate(&CorpusDocumentStore::schema_declaration())
            .expect("migrate");
        let store = CorpusDocumentStore::new(storage);
        store
            .put("Persisted across reopen.", "doc-r", NOW)
            .expect("put");
    }

    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path_str.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("reopen sqlite"));
    storage
        .migrate(&CorpusDocumentStore::schema_declaration())
        .expect("migrate");
    let store = CorpusDocumentStore::new(storage);
    assert_eq!(store.record("doc-r").unwrap().map(|r| r.revision), Some(1));
    store
        .put("Persisted across reopen, revised.", "doc-r", NOW)
        .expect("revise");
    let feed = store.changes(None, 10).unwrap();
    assert_eq!(
        feed.changes
            .iter()
            .map(|c| c.revision())
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}
