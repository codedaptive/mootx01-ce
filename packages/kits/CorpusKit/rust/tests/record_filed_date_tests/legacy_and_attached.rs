// codechi:test rit
use super::*;

/// G7: a job persisted with the payload the lane head writes (no filed-date key) decodes and
/// drains, and its vector rows are filed at the record's filed date.
#[test]
fn g7_legacy_payload_drains_to_the_record_date() {
    let scratch = ScratchDir::new("filed-g7");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), deterministic());
    let _lease = hold_encode_lease(scratch.path());
    put_unindexed(&storage, "a", TEXT_A, T_FILE);
    engine.mount_ingest_queue().expect("mount the queue");
    // The payload as the job encoder writes it today: kind, identity, revision, digest, cursor.
    let payload = format!(
        r#"{{"kind":"upsert","contentID":"a","revision":1,"digest":"{}","cursor":null}}"#,
        content_digest(TEXT_A)
    );
    assert!(
        serde_json::from_slice::<ContentIndexJob>(payload.as_bytes()).is_ok(),
        "the legacy payload decodes as a content job"
    );
    let job = Job {
        id: JobId("legacy-upsert-a".to_string()),
        stream_id: StreamId("encode".to_string()),
        submitted_at: HLC { physical_time: T_WRITE, logical_count: 0, node_id: 0 },
        priority: 50,
        payload: payload.into_bytes(),
        extensions: serde_json::Map::new(),
    };
    queue_backend(&storage).write_batch(&[job]).expect("persist the legacy job");
    assert_eq!(engine.drain_content_queue_once().expect("drain"), 1, "the drain claims the legacy job");
    assert_filed_at(&path, "a", FILED_T_FILE);
    engine.drop_ingest_queue();
}

/// G2, attached half: an attached engine files every row it writes for a record at the date
/// the source's record carries, not at the instant `index_content` runs. The canonical content
/// lives in a `CorpusDocumentStore` on its own SQLite file, outside the engine's estate, and
/// captured the record at the old instant through its public `put`. The estate holds no vector
/// row for the record, so the engine can only learn the date from the record the source returns.
#[test]
fn g2_attached_index_content_files_at_the_source_record_date() {
    let scratch = ScratchDir::new("filed-g2-attached");
    let path = scratch.file("estate.sqlite3");
    let source_storage = sqlite_storage(&scratch.file("source.sqlite3"));
    source_storage.migrate(&CorpusDocumentStore::schema_declaration()).expect("migrate the source store");
    put_unindexed(&source_storage, "a", TEXT_A, T_FILE);
    // Precondition: the source stored the old capture time.
    let created = source_storage
        .row_store()
        .query(
            "corpus_documents",
            Some(&StoragePredicate::Eq(
                Column::new("corpus_documents", "content_id"),
                TypedValue::Text("a".to_string()),
            )),
            &[], Some(1), None,
        )
        .expect("read the source row");
    assert_eq!(created[0].get("created_at"), Some(&TypedValue::Timestamp(T_FILE)), "the source captured a at T_FILE");
    let source: Arc<dyn CorpusContentSource> = Arc::new(CorpusDocumentStore::new(source_storage));
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent)
        .expect("attached whole-content configuration");
    let engine = CorpusContentEngine::open(sqlite_storage(&path), config, source, deterministic())
        .expect("open the attached engine");
    assert!(filed_at_rows(&path, "a").is_empty(), "the estate starts with no vector row for the record");
    engine.index_content("a", T_WRITE).expect("index at the write instant");
    assert_filed_at(&path, "a", FILED_T_FILE);
}
