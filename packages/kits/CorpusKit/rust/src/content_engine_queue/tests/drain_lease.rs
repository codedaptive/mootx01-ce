// codechi:test rit
use super::super::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;
use std::time::Instant;

/// Dropping the queue completes while a peer still holds the drain lease.
/// The test has no deadline: a drop that never returns hangs it rather
/// than failing it.
#[test]
fn drop_returns_while_a_peer_still_holds_the_drain_lease() {
    use persistence_kit::EstateConfiguration;

    let scratch = crate::test_scratch::ScratchDir::new("engine-standby-stop");
    let path = scratch.file("estate.sqlite3");
    let estate_dir = std::path::Path::new(&path).parent().expect("estate parent").to_path_buf();
    // A far-future heartbeat keeps the lease fresh for the whole test; the
    // owner names this live process so the lease reader counts it alive.
    let peer = DrainLease::new(&estate_dir, "encode", format!("pid-{}-standby-peer", std::process::id()));
    assert!(peer.try_acquire(1e20));
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
        )).expect("open sqlite"),
    );
    let engine = Arc::new(
        CorpusContentEngine::standalone_on(storage, vec![EmbeddingModelConfig::Deterministic])
            .expect("engine"),
    );
    engine.mount_ingest_queue_with(DrainTimers {
        // Stop must wake the standby sleep: if it does not, drop waits out
        // this pause, an hour, and the test passes slowly rather than
        // failing.
        standby_pause: Duration::from_secs(3600),
        ..DrainTimers::default()
    }).expect("mount content queue");
    let trace = engine.drain_lease_trace();
    let stop = Arc::clone(&engine.queue_state().lock().expect("queue state")
        .as_ref().expect("mounted queue").stop);
    let mut snapshot = trace.snapshot.lock().expect("lease trace");
    while snapshot.standby_polls < 1 {
        snapshot = trace.changed.wait(snapshot).expect("lease trace wait");
    }
    drop(snapshot);

    let done = Arc::new(AtomicBool::new(false));
    let drop_engine = Arc::clone(&engine);
    let drop_trace = Arc::clone(&trace);
    let drop_done = Arc::clone(&done);
    let drop_thread = std::thread::spawn(move || {
        drop_engine.drop_ingest_queue();
        let _snapshot = drop_trace.snapshot.lock().expect("lease trace");
        drop_done.store(true, Ordering::SeqCst);
        drop_trace.changed.notify_all();
    });
    let mut snapshot = trace.snapshot.lock().expect("lease trace");
    let mut polls_at_stop = None;
    while !done.load(Ordering::SeqCst) {
        if stop.load(Ordering::SeqCst) {
            let first = *polls_at_stop.get_or_insert(snapshot.standby_polls);
            // At most one pass can already be past the worker's stop check when stop
            // is set, so at most one more standby poll follows; the next check exits.
            assert!(snapshot.standby_polls < first + 2,
                "drop is waiting on the peer lease; worker stood by {} times after stop",
                snapshot.standby_polls - first);
        }
        snapshot = trace.changed.wait(snapshot).expect("lease trace wait");
    }
    drop(snapshot);
    drop_thread.join().expect("drop thread");
    let observer = DrainLease::new(&estate_dir, "encode", format!("pid-{}-standby-observer", std::process::id()));
    assert!(observer.is_held_by_other(wall_now_secs()), "peer must still hold the lease");
    assert_eq!(trace.snapshot.lock().expect("lease trace").holding_entries, 0);
    peer.release();
}

// The worker runs with shortened lease timers (`mount_ingest_queue_with`; production
// refreshes every 5 s and stands by 3 s), so the handoffs take milliseconds, not the
// production floor. Transition waits are event-driven; deadlines are ceilings only. The
// trace proves first entry precedes the peer claim and that a second entry, not a
// refresh, reclaims exactly that claim.
#[test]
fn killed_peers_claim_is_reclaimed_when_the_drainer_takes_the_lease_back() {
    use persistence_kit::EstateConfiguration;

    let started = Instant::now();
    const NOW_MILLIS: i64 = 1_500_000_000_000;
    let scratch = crate::test_scratch::ScratchDir::new("peer-reclaim");
    let path_string = scratch.file("estate.sqlite3");
    let estate_dir = std::path::Path::new(&path_string).parent().expect("estate parent");
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_string.clone(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("open sqlite"),
    );
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let record = source
        .put("peer killed after claiming reference", "drawer-peer-killed", NOW_MILLIS)
        .expect("put canonical content");
    let engine = Arc::new(CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        ).expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    ).expect("engine"));
    engine.mount_ingest_queue_with(DrainTimers {
        lease_refresh_interval: Duration::from_millis(100),
        standby_pause: Duration::from_millis(25),
    }).expect("mount content queue");
    let first = engine.wait_for_drain_lease(
        |snapshot| snapshot.holding_entries >= 1,
        Duration::from_secs(30),
    );
    assert_eq!((first.holding_entries, first.reclaim_runs, first.reclaimed_jobs), (1, 1, 0));

    // Rename publishes a complete lease even when the worker reads or writes
    // concurrently. Refresh the peer until the worker has actually stood down.
    let write_lease = |owner: &str, heartbeat: f64| {
        let temp = estate_dir.join("peer-lease.tmp");
        std::fs::write(&temp, format!("{owner}\n{heartbeat}\n")).expect("write lease temp");
        std::fs::rename(temp, estate_dir.join("encode.drain.lease")).expect("publish lease");
    };
    let peer_owner = format!("pid-{}-live-peer", std::process::id());
    let deadline = Instant::now() + Duration::from_secs(30);
    let standby = loop {
        write_lease(&peer_owner, wall_now_secs());
        let snapshot = engine.wait_for_drain_lease(
            |snapshot| snapshot.standby_polls >= 1,
            Duration::from_millis(200).min(deadline.saturating_duration_since(Instant::now())),
        );
        if snapshot.standby_polls >= 1 || Instant::now() >= deadline {
            break snapshot;
        }
    };
    assert!(standby.standby_polls >= 1, "worker must observe the live peer: {standby:?}");
    assert_eq!(standby.holding_entries, 1);

    let sibling_cfg = storage.configuration().queue_sibling("queue.sqlite").expect("queue sibling");
    let queue_storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(sibling_cfg).expect("open queue"));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend = PersistenceKitBackend::new(queue_storage);
    let payload = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id.clone(),
            revision: record.revision,
            digest: record.digest.clone(),
        },
        None,
    );
    backend.write(&Job {
        id: JobId("peer-claimed-001".to_string()),
        stream_id: content_encode_stream_id(),
        submitted_at: queuekit::HLC { physical_time: NOW_MILLIS, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: serde_json::to_vec(&payload).expect("encode reference job"),
        extensions: serde_json::Map::new(),
    }).expect("persist queue reference");
    let claimed = backend.drain_available_for_stream(&content_encode_stream_id(), 100_000)
        .expect("claim reference");
    assert_eq!(claimed.len(), 1, "the standing-by engine must not have claimed it");
    assert_eq!(engine.drain_lease_snapshot().holding_entries, 1);

    write_lease("pid-99999-dead-drainer", wall_now_secs() - 20.0);
    let second = engine.wait_for_drain_lease(
        |snapshot| snapshot.holding_entries >= 2,
        Duration::from_secs(40),
    );
    assert_eq!((second.holding_entries, second.reclaim_runs, second.reclaimed_jobs), (2, 2, 1));
    // Entry publishes reclaim, not indexing completion. The barrier must
    // settle the reclaimed job before checking the durable result.
    engine.await_ingest_drain().expect("drain recovered reference");
    assert!(backend.in_flight().expect("in-flight probe").is_empty());
    let hits = engine.bm25_top_k("peer killed claiming reference", 5).expect("BM25 recall");
    assert_eq!(hits.first().map(|(id, _)| id.as_str()), Some(record.id.as_str()));
    engine.drop_ingest_queue();
    eprintln!("second-entry reclaim test elapsed: {:?}", started.elapsed());
}
