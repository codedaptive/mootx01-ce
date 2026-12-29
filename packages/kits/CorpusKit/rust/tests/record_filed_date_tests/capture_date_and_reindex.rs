// codechi:test rit
use super::*;

/// A first put answers with the backend's stored capture time, including when
/// SQLite clamps a timestamp but InMemory retains the caller's raw milliseconds.
#[test]
fn standalone_put_returns_stored_capture_date_at_timestamp_boundary() {
    let scratch = ScratchDir::new("filed-capture-boundary");
    let path = scratch.file("estate.sqlite3");
    let memory: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    // One millisecond beyond 9999-12-31T23:59:59.999Z, the durable ceiling.
    let beyond_ceiling = 253_402_300_800_000;
    for (backend, storage, stored_boundary) in [
        ("sqlite", sqlite_storage(&path), 253_402_300_799_999),
        ("in-memory", memory, beyond_ceiling),
    ] {
        storage.migrate(&CorpusDocumentStore::schema_declaration()).unwrap();
        let store = CorpusDocumentStore::new(Arc::clone(&storage));
        for (id, capture, expected) in [
            ("beyond-ceiling", beyond_ceiling, stored_boundary),
            ("valid", T_FILE, T_FILE),
        ] {
            let first = store.put(TEXT_A, id, capture).expect("first put");
            let read = store.record(id).unwrap().expect("stored record");
            let identical = store.put(TEXT_A, id, T_WRITE).expect("identical re-put");
            let changed = store.put(TEXT_B, id, T_WRITE + 1_000).expect("changed re-put");
            let changed_read = store.record(id).unwrap().expect("changed stored record");
            let rows = storage.row_store().query(
                "corpus_documents",
                Some(&StoragePredicate::Eq(
                    Column::new("corpus_documents", "content_id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[], Some(1), None,
            ).unwrap();
            assert_eq!(rows[0].get("created_at"), Some(&TypedValue::Timestamp(expected)));
            assert_eq!(read.filed_at_millis, expected, "{backend}: stored capture date");
            assert_eq!(identical.filed_at_millis, expected, "{backend}: identical re-put");
            assert_eq!(changed.filed_at_millis, expected, "{backend}: changed re-put");
            assert_eq!(changed_read.filed_at_millis, expected, "{backend}: changed read");
            assert_eq!(
                first.filed_at_millis, read.filed_at_millis,
                "{backend}: input {capture}; first put must match stored created_at and both re-puts",
            );
            assert_eq!(first.revision, 1);
            assert_eq!(identical.revision, 1);
            assert_eq!(changed.revision, 2);
            assert_eq!(changed_read.text, TEXT_B);
        }
    }
}

/// G1: a standalone reindex files the vector rows it writes at each record's filed date.
#[test]
fn g1_standalone_reindex_files_vectors_at_the_record_date() {
    let scratch = ScratchDir::new("filed-g1");
    let path = scratch.file("estate.sqlite3");
    let engine = standalone(sqlite_storage(&path), deterministic());
    engine.ingest(TEXT_A, "a", T_FILE).expect("ingest at the filed date");
    engine.reindex(T_WRITE).expect("reindex at the write instant");
    assert_filed_at(&path, "a", FILED_T_FILE);
}

/// G2: a reindex of a record that has no vector rows files the rows it writes at the record's
/// filed date.
#[test]
fn g2_reindex_of_an_unindexed_record_files_at_the_record_date() {
    let scratch = ScratchDir::new("filed-g2");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), deterministic());
    put_unindexed(&storage, "a", TEXT_A, T_FILE);
    engine.reindex(T_WRITE).expect("reindex at the write instant");
    assert_filed_at(&path, "a", FILED_T_FILE);
}

/// G3: a forced basis retrain, then a backfill run to completion, files every rewritten row at
/// its own record's filed date.
#[test]
fn g3_retrain_backfill_files_vectors_at_each_record_date() {
    let scratch = ScratchDir::new("filed-g3");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), random_indexing());
    engine.ingest(TEXT_A, "d1", T_FILE).expect("ingest d1 at its filed date");
    engine.ingest(TEXT_B, "d2", T_FILE + 1_000).expect("ingest d2 at its filed date");
    engine.ingest(TEXT_C, "d3", T_FILE + 2_000).expect("ingest d3 at its filed date");
    // A fourth record, stored but not indexed, changes the corpus the retrain reads. The
    // retrained basis then differs from the one the indexed records were embedded under, so
    // the backfill has rows to rewrite.
    put_unindexed(&storage, "d4", TEXT_D, T_FILE + 3_000);
    engine.train_trainable_slots(T_WRITE, true).expect("forced retrain");
    let mut rewritten = 0;
    for _ in 0..100 {
        let batch = engine.backfill_provider_coverage(T_WRITE, 2).expect("backfill");
        if batch == 0 {
            break;
        }
        rewritten += batch;
    }
    assert!(rewritten > 0, "the retrained basis must leave representations to backfill");
    assert_filed_at(&path, "d1", FILED_T_FILE);
    assert_filed_at(&path, "d2", FILED_T_FILE_PLUS_1S);
    assert_filed_at(&path, "d3", FILED_T_FILE_PLUS_2S);
}
