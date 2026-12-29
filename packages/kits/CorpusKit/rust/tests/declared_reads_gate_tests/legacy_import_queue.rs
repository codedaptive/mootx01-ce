// codechi:test rit
use super::*;

// ── C1: the legacy import queue drains on a SQLite estate ──────────────────

/// C1 Rust twin of Swift `ChunkClockRefusalTests` (the import drain on a SQLite estate).
/// A bulk import through `Corpus::enqueue_ingest_batch_import` drains on its own
/// connection to `queue.sqlite`: every job ends done, nothing is pending or in flight,
/// and each imported source has stored chunks.
///
/// Integrate-only: green today, and it can only go red under PersistenceKit push 2, when
/// the import connection's undeclared `queuekit_jobs` reads are refused (the table has
/// only text, int and blob columns, so today's undeclared decode reads it correctly).
#[test]
fn import_drain_on_a_sqlite_estate_completes() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("declared-reads-import");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite(&path, Uuid::new_v4());
    let corpus = Arc::new(Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus"));
    let sources = ["import-alpha", "import-beta"];
    let items: Vec<(String, String, i64)> = vec![
        ("Import alpha harbour ferry note.".into(), sources[0].into(), NOW),
        ("Import beta copper lantern note.".into(), sources[1].into(), NOW),
    ];
    corpus.enqueue_ingest_batch_import(&items).expect("enqueue import jobs");

    // The import worker drains in the background; wait on the stream's depth, with a
    // bound so a stuck drain fails instead of hanging.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if corpus.import_queue_depth().expect("import depth") == (0, 0) {
            break;
        }
        assert!(Instant::now() < deadline, "the import drain did not finish within 20 s");
        std::thread::sleep(Duration::from_millis(20));
    }
    corpus.drop_ingest_queue();

    let bundle = BundleStore::open(Arc::clone(&storage)).expect("bundle store");
    for source in sources {
        let chunks = bundle.chunks_for_source(source, None).expect("read imported chunks");
        assert!(!chunks.is_empty(), "{source} must be imported");
    }

    // Read the persisted job rows on a fresh queue connection that opens QueueKit's schema
    // first, so the read is of a declared table.
    let queue_storage = SqliteStorage::new(
        storage.configuration().queue_sibling("queue.sqlite").expect("queue sibling configuration"),
    )
    .expect("open queue.sqlite");
    PersistenceKitBackend::open_schema(&queue_storage).expect("open the QueueKit schema");
    let rows = Storage::row_store(&queue_storage)
        .query(
            "queuekit_jobs",
            Some(&StoragePredicate::Eq(
                Column::new("queuekit_jobs", "stream_id"),
                TypedValue::Text("import".into()),
            )),
            &[],
            None,
            None,
        )
        .expect("read import jobs");
    assert_eq!(rows.len(), sources.len(), "one job row per imported source");
    for row in &rows {
        assert_eq!(row.get("status"), Some(&TypedValue::Text("done".into())), "no import job is left pending");
        assert_eq!(row.get("signal_status"), Some(&TypedValue::Text("done".into())), "each import job replied done");
    }
}
