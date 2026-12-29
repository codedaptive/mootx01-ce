// codechi:test rit
use super::*;

/// G4: a drained upsert files its vector rows at the record's filed date. Its queue stamp is
/// the enqueue instant the caller passed.
#[test]
fn g4_drained_upsert_files_vectors_at_the_record_date() {
    let scratch = ScratchDir::new("filed-g4");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), deterministic());
    let _lease = hold_encode_lease(scratch.path());
    put_unindexed(&storage, "a", TEXT_A, T_FILE);
    engine.enqueue_change(&upsert("a", TEXT_A), T_WRITE).expect("enqueue the upsert");
    let queued = live_jobs(&storage);
    assert_eq!(queued.len(), 1, "the upsert is queued");
    assert_eq!(queued[0].submitted_at.physical_time, T_WRITE, "the queue stamp is the enqueue instant");
    assert_eq!(engine.drain_content_queue_once().expect("drain"), 1, "the drain claims the upsert");
    assert_filed_at(&path, "a", FILED_T_FILE);
    engine.drop_ingest_queue();
}

/// G5: recent item ids order by filed date, newest first, not by the order the rows were written.
#[test]
fn g5_recent_ids_follow_filed_dates_not_write_order() {
    let scratch = ScratchDir::new("filed-g5");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), deterministic());
    put_unindexed(&storage, "r1", TEXT_A, T_FILE);
    put_unindexed(&storage, "r2", TEXT_B, T_FILE + 1_000);
    put_unindexed(&storage, "r3", TEXT_C, T_FILE + 2_000);
    // Indexed in reverse filed order at a later instant, so write order and filed order disagree.
    for id in ["r3", "r2", "r1"] {
        engine.index_content(id, T_INDEX).expect("index at the index instant");
    }
    engine.reindex(T_WRITE).expect("reindex at the write instant");
    let recent = engine.shared_vector_store().recent_item_ids(10).expect("recent item ids");
    assert_eq!(recent, vec!["r3", "r2", "r1"], "the newest filed date comes first");
}

/// G6: two guarantees about one batched drain, kept apart.
///
/// - Counts `updated_at` (the determinism fix, and parity with the Swift drain): the drain stamps
///   the counts row it maintains with the batch's submission instant, never the wall clock. The
///   seed trains the basis, so the drained records arrive as growth on a young basis. The drain's
///   post-commit settle retrains over the grown corpus and publishes the counts row, and that
///   publication must carry the batch instant. This assertion runs first, so a drain that reads
///   the wall clock fails here, on the counts row.
/// - Vector filing (S-202): each drained record is captured at its own old date and enqueued at
///   the much later write instant; its vector rows are filed at its capture date.
#[test]
fn g6_drain_stamps_counts_with_the_batch_submission_instant() {
    let scratch = ScratchDir::new("filed-g6");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), random_indexing());
    let _lease = hold_encode_lease(scratch.path());
    engine.ingest(TEXT_C, "seed", T_FILE).expect("seed ingest trains the basis");
    // Each record's capture date is distinct, and both are far before the write instant.
    put_unindexed(&storage, "a", TEXT_A, T_FILE);
    put_unindexed(&storage, "b", TEXT_B, T_FILE + 1_000);
    engine
        .enqueue_change_batch(&[(upsert("a", TEXT_A), T_WRITE), (upsert("b", TEXT_B), T_WRITE)])
        .expect("enqueue the batch");
    assert_eq!(engine.drain_content_queue_once().expect("drain"), 2, "the drain claims both jobs");
    // Counts `updated_at`: the batch's submission instant, not the wall clock.
    let row = CorpusProviderCountsStore::new(Arc::clone(&storage))
        .load("random-indexing-v1", "1.1.0")
        .expect("load the counts")
        .expect("the counts row is persisted");
    // The same instant read raw from the estate file: the stored text is epoch milliseconds
    // 9_000_000_000, which is 1970-04-15T04:00:00Z, not a seconds count read as milliseconds.
    assert_eq!(
        counts_updated_at_millis(&path, "random-indexing-v1", "1.1.0"),
        T_WRITE,
        "the stored counts updated_at is the batch's submission instant"
    );
    assert_eq!(
        row.updated_at_millis,
        T_WRITE,
        "the counts row carries the batch's submission instant, not the wall clock"
    );
    // Vector filing: each drained record's rows carry its own capture date.
    assert_filed_at(&path, "a", FILED_T_FILE);
    assert_filed_at(&path, "b", FILED_T_FILE_PLUS_1S);
    engine.drop_ingest_queue();
}

/// SPEC S-202 G6; twin: RecordFiledDateTests.g6DrainFilesRecordDatesAndStampsCountsAtWriteInstant.
#[test]
fn g6_drain_files_record_dates_and_stamps_counts_at_write_instant() {
    let scratch = ScratchDir::new("filed-first-batch");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    let engine = standalone(Arc::clone(&storage), random_indexing());
    let _lease = hold_encode_lease(scratch.path());
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    assert!(counts.load("random-indexing-v1", "1.1.0").unwrap().is_none());
    put_unindexed(&storage, "a", TEXT_A, T_FILE);
    put_unindexed(&storage, "b", TEXT_B, T_FILE + 1_000);
    engine.enqueue_change_batch(&[(upsert("a", TEXT_A), T_WRITE), (upsert("b", TEXT_B), T_WRITE)]).unwrap();
    assert_eq!(engine.drain_content_queue_once().unwrap(), 2);
    let row = counts.load("random-indexing-v1", "1.1.0").unwrap().expect("first batch writes counts");
    assert_eq!(row.updated_at_millis, T_WRITE);
    assert_eq!(counts_updated_at_millis(&path, "random-indexing-v1", "1.1.0"), T_WRITE);
    assert_filed_at(&path, "a", FILED_T_FILE);
    assert_filed_at(&path, "b", FILED_T_FILE_PLUS_1S);
    engine.drop_ingest_queue();
}

/// The counts store writes `updated_at` as the caller's epoch milliseconds: the raw estate file
/// holds that instant (the SQLite backend stores TEXT ISO8601 with millisecond precision, so a
/// non-round millisecond survives), and the typed load returns the same value.
#[test]
fn counts_store_upsert_stores_the_caller_milliseconds() {
    let scratch = ScratchDir::new("filed-counts-store");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite_storage(&path);
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).expect("migrate counts schema");
    let store = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let instant = 9_000_000_123;
    store
        .upsert(&PersistedCounts {
            model_id: "model".into(),
            model_version: "1".into(),
            counts: vec![1, 2, 3],
            document_count: 1,
            vocab_size: 1,
            updated_at_millis: instant,
        })
        .expect("upsert the counts row");
    assert_eq!(counts_updated_at_millis(&path, "model", "1"), instant, "raw stored instant");
    let loaded = store.load("model", "1").expect("load").expect("the row is stored");
    assert_eq!(loaded.updated_at_millis, instant, "typed load returns the written instant");
}
