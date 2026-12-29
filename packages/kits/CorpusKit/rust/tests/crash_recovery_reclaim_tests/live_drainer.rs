// codechi:test rit
use super::*;

// ---------------------------------------------------------------------------
// 2. Live-drainer anti-yank (negative)
// ---------------------------------------------------------------------------

/// With a FRESH lease held by another "drainer", a second Corpus must NOT
/// reclaim that drainer's cur rows. We verify via in_flight() on the PK backend:
/// the cur row stays cur for the observation window.
#[test]
fn live_drainer_fresh_lease_blocks_reclaim() {
    use persistence_kit::SqliteStorage as Sq;
    use queuekit::persistencekit::PersistenceKitBackend;
    use queuekit::{Job, JobId, QueueBackend, StreamId, HLC};
    use serde_json::Map;

    let (storage, _temp_dir, _sqlite_path) = make_scratch_storage();
    let estate_dir = {
        let cfg = storage.configuration();
        match &cfg.backend {
            BackendConfiguration::Sqlite { path, .. } => std::path::Path::new(path)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| std::path::PathBuf::from(".")),
            _ => std::path::PathBuf::from("."),
        }
    };

    // Write a "cur" row directly into the sibling queue (mimicking a live drainer).
    let sibling_cfg = storage
        .configuration()
        .queue_sibling("queue.sqlite")
        .expect("queue_sibling");
    let qs: Arc<dyn Storage> = Arc::new(Sq::new(sibling_cfg).expect("open queue.sqlite"));
    PersistenceKitBackend::open_schema(qs.as_ref()).expect("open_schema");
    let pk = PersistenceKitBackend::new(Arc::clone(&qs));

    let j = Job {
        id: JobId("live-drainer-job-001".to_string()),
        stream_id: StreamId("encode".to_string()),
        submitted_at: HLC {
            physical_time: 1_000_000,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: b"live-drainer-payload".to_vec(),
        extensions: Map::new(),
    };
    pk.write(&j).unwrap();
    let _claimed = pk.drain_available(100_000).unwrap(); // → cur

    // Write a FRESH lease: another "live" process holds the encode stream.
    // The holder must be a LIVE process: a lease names its holder by pid and a
    // dead holder's lease is stale at once (QueueKit drain lease rule). This
    // test process is alive, and its owner token differs from corpus2's.
    let live_owner = format!("pid-{}-live-drainer", std::process::id());
    write_fresh_encode_lease(&estate_dir, &live_owner);

    // Mount corpus2 — it should stand down because the fresh lease blocks acquire.
    let corpus2 = make_corpus(Arc::clone(&storage));
    corpus2.mount_ingest_queue().expect("mount queue 2");

    // A negative window: nothing signals a reclaim that did not happen, so the test gives the
    // worker 400 ms for its first lease check at mount (where a reclaim would run), then reads.
    std::thread::sleep(std::time::Duration::from_millis(400));

    // The cur row must still be cur — corpus2 did not reclaim it.
    let in_flight = pk.in_flight().expect("in_flight");
    assert_eq!(
        in_flight.len(),
        1,
        "live drainer's cur row must NOT be reclaimed when lease is fresh"
    );
    assert_eq!(in_flight[0].id, j.id);

    corpus2.drop_ingest_queue();
}

// ---------------------------------------------------------------------------
// 3. Corpus Drop idempotency
// ---------------------------------------------------------------------------

/// INTERFACE 3437-3442; twin CrashRecoveryReclaimTests.swift drop-idempotency row.
#[test]
fn repeated_drop_releases_queues_and_allows_remount() {
    let _guard = shared_lock();
    let (storage, temp_dir, _) = make_scratch_storage();
    let corpus = make_corpus(storage);
    let lease = temp_dir.0.join("encode.drain.lease");
    corpus.mount_ingest_queue().expect("mount");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !lease.exists() && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert!(lease.exists(), "the worker must acquire its lease before teardown");
    for _ in 0..2 {
        corpus.drop_ingest_queue();
        assert_eq!(corpus.ingest_queue_depth().expect("depth"), (0, 0));
        assert!(!lease.exists(), "drop must release the lease");
    }
    corpus.mount_ingest_queue().expect("remount");
    corpus.enqueue_ingest("vanadium steel treatment", "remounted", NOW_MILLIS).expect("enqueue");
    corpus.await_ingest_drain().expect("drain");
    assert!(!corpus.recall("vanadium steel", 5, NOW_MILLIS).expect("recall").is_empty());
    corpus.drop_ingest_queue();
}
