// codechi:test rit
use super::*;

// ---------------------------------------------------------------------------
// 1. Orphaned cur reclaim on mount
// ---------------------------------------------------------------------------

/// Simulate a crashed drainer:
///   (a) create corpus1, mount its queue, enqueue and drain one job (now "cur"),
///   (b) write a stale lease (simulating a crash),
///   (c) drop corpus1 without completing the job (orphan the cur row),
///   (d) create corpus2 on the same estate,
///   (e) verify the orphaned cur row is reclaimed and eventually ingested.
#[test]
fn orphaned_cur_reclaimed_on_mount() {
    let _guard = shared_lock();
    let (storage, _temp_dir, _sqlite_path) = make_scratch_storage();
    let estate_dir = {
        // Derive the estate dir from the sqlite path: its parent.
        let cfg = storage.configuration();
        match &cfg.backend {
            BackendConfiguration::Sqlite { path, .. } => std::path::Path::new(path)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| std::path::PathBuf::from(".")),
            _ => std::path::PathBuf::from("."),
        }
    };

    // ── Phase 1: enqueue and orphan a "cur" job ──────────────────────────────

    let corpus1 = make_corpus(Arc::clone(&storage));
    corpus1.mount_ingest_queue().expect("mount queue");
    corpus1
        .enqueue_ingest(
            "vanadium steel alloy heat treatment",
            "orphan-doc",
            NOW_MILLIS,
        )
        .expect("enqueue");

    // Wait for the drain worker to claim the job (→ cur): it leaves the pending frontier.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while corpus1.ingest_queue_depth().expect("ingest queue depth").0 > 0
        && std::time::Instant::now() < deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    // Write a stale lease to make corpus2 think the prior drainer is dead.
    write_stale_encode_lease(&estate_dir);

    // Drop corpus1 WITHOUT completing the job — the cur row is orphaned.
    corpus1.drop_ingest_queue();

    // ── Phase 2: corpus2 mounts, sees stale lease, reclaims, and ingests ─────

    let corpus2 = make_corpus(Arc::clone(&storage));
    corpus2.mount_ingest_queue().expect("mount queue 2");

    // Wait for the drain worker to reclaim and ingest the orphaned job.
    corpus2.await_ingest_drain().expect("await drain");

    // Verify the job was re-ingested and is now recallable.
    let hits = corpus2
        .recall("vanadium steel heat treatment", 5, NOW_MILLIS)
        .expect("recall");
    assert!(
        !hits.is_empty(),
        "reclaimed orphaned job must be ingested and recallable by corpus2"
    );

    corpus2.drop_ingest_queue();
}
