// codechi:test rit
// drop_while_standing_by.rs: teardown of a Corpus whose drain workers stand by on peer leases.

use super::*;

/// A Corpus whose two drain workers stand by on peer-held leases must
/// still tear down promptly: `drop_ingest_queue` joins both workers, so
/// either standby wait ignoring the stop flag costs the full wait.
#[test]
fn drop_returns_promptly_while_both_workers_stand_by_on_peer_leases() {
    use persistence_kit::EstateConfiguration;

    let scratch = crate::test_scratch::ScratchDir::new("corpus-standby-stop");
    let path = scratch.file("estate.sqlite3");
    let estate_dir = std::path::Path::new(&path).parent().expect("estate parent").to_path_buf();
    // A far-future heartbeat keeps both leases fresh for the whole test; the
    // owner names this live process so the lease reader counts it alive.
    let peer = format!("pid-{}-standby-peer", std::process::id());
    let peer_leases: Vec<DrainLease> = ["encode", "import"].into_iter().map(|stream| {
        let lease = DrainLease::new(&estate_dir, stream, peer.clone());
        assert!(lease.try_acquire(1e20));
        lease
    }).collect();
    let storage: Arc<dyn persistence_kit::Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
        )).expect("open sqlite"),
    );
    let corpus = Arc::new(
        Corpus::open(storage, crate::EmbeddingModelConfig::Deterministic).expect("open corpus"),
    );
    corpus.mount_ingest_queue().expect("mount ingest queue");
    let trace = Arc::clone(&corpus.ingest_queue.lock().expect("queue state")
        .as_ref().expect("mounted queue").standby_trace);
    let polls = trace.wait_for_both(Duration::from_secs(30));
    assert!(polls.0 >= 1 && polls.1 >= 1, "both workers must reach standby: {polls:?}");

    let started = std::time::Instant::now();
    corpus.drop_ingest_queue();
    let elapsed = started.elapsed();
    for lease in &peer_leases {
        lease.release();
    }
    assert!(
        elapsed < Duration::from_secs(1),
        "drop_ingest_queue must wake both standby workers on stop, took {elapsed:?}"
    );
}
