// codechi:test rit
// Past 150 lines: two cases of the reference-only encode queue, reclaim after a restart and the pending upserts a live peer leaves, each with its own setup.
use super::*;

// ---------------------------------------------------------------------------
// Canonical reference-only queue restart
// ---------------------------------------------------------------------------

#[test]
fn orphaned_content_reference_is_reclaimed_and_hydrated_after_restart() {
    use queuekit::persistencekit::PersistenceKitBackend;
    use queuekit::{Job, JobId, QueueBackend, HLC};

    let (storage, _temp_dir, sqlite_path) = make_scratch_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let record = source
        .put(
            "durable canonical reference queue restart",
            "drawer-queue-restart",
            NOW_MILLIS,
        )
        .expect("put canonical content");
    let job_payload = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id.clone(),
            revision: record.revision,
            digest: record.digest.clone(),
        },
        Some("restart-cursor-1".to_string()),
    );
    let encoded = serde_json::to_vec(&job_payload).expect("encode reference job");
    assert!(
        !String::from_utf8_lossy(&encoded).contains("durable canonical reference"),
        "queue payload must carry no Drawer text"
    );

    // Persist then claim the reference without completing it, exactly as a
    // process crash leaves the queue's durable `cur` frontier.
    let sibling_cfg = storage
        .configuration()
        .queue_sibling("queue.sqlite")
        .expect("queue sibling");
    let queue_storage: Arc<dyn Storage> =
        Arc::new(SqliteStorage::new(sibling_cfg).expect("open queue.sqlite"));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend = PersistenceKitBackend::new(Arc::clone(&queue_storage));
    let queued = Job {
        id: JobId("content-reference-crash-001".to_string()),
        stream_id: content_encode_stream_id(),
        submitted_at: HLC {
            physical_time: NOW_MILLIS,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: encoded,
        extensions: serde_json::Map::new(),
    };
    backend.write(&queued).expect("persist queue reference");
    let claimed = backend
        .drain_available_for_stream(&content_encode_stream_id(), 100_000)
        .expect("claim reference");
    assert_eq!(claimed.len(), 1);

    let estate_dir = std::path::Path::new(&sqlite_path)
        .parent()
        .expect("estate parent")
        .to_path_buf();
    write_stale_encode_lease(&estate_dir);

    // A new engine mount reclaims the orphaned reference, resolves current
    // canonical text by ID, and publishes a directly-hydratable result.
    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            CorpusContentConfiguration::new(
                CorpusOperatingMode::Standalone,
                CorpusIndexUnitPolicy::WholeContent,
            )
            .expect("configuration"),
            Arc::clone(&source) as Arc<dyn CorpusContentSource>,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("open content engine"),
    );
    engine.mount_ingest_queue().expect("mount content queue");
    engine
        .await_ingest_drain()
        .expect("drain recovered reference");
    let hits = engine
        .bm25_top_k("canonical reference restart", 5)
        .expect("BM25 recall");
    assert_eq!(
        hits.first().map(|(id, _)| id.as_str()),
        Some("drawer-queue-restart")
    );
    assert!(backend.in_flight().expect("in-flight probe").is_empty());
    engine.drop_ingest_queue();
}

/// `live_encode_content_ids` lists the content IDs of the pending and claimed
/// UPSERT jobs on the encode stream (removes excluded), so a producer can skip
/// an item that already has a job. A live peer holds the lease, so the engine
/// stands down and the jobs stay pending.
#[test]
fn live_encode_content_ids_lists_pending_upserts() {
    let (storage, _temp_dir, sqlite_path) = make_scratch_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let estate_dir = std::path::Path::new(&sqlite_path)
        .parent()
        .expect("estate parent")
        .to_path_buf();
    write_fresh_encode_lease(&estate_dir, &format!("pid-{}-live-peer", std::process::id()));

    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            CorpusContentConfiguration::new(
                CorpusOperatingMode::Standalone,
                CorpusIndexUnitPolicy::WholeContent,
            )
            .expect("configuration"),
            Arc::clone(&source) as Arc<dyn CorpusContentSource>,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("open content engine"),
    );
    let upsert = |id: &str| {
        ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: id.to_string(),
                revision: 1,
                digest: "digest".to_string(),
            },
            None,
        )
    };
    let remove = ContentIndexJob::from_change(
        &CorpusContentChange::Remove { id: "gone".to_string(), revision: 2 },
        None,
    );
    engine
        .enqueue_change_batch(&[
            (upsert("drawer-a"), NOW_MILLIS),
            (upsert("drawer-b"), NOW_MILLIS),
            (remove, NOW_MILLIS),
        ])
        .expect("enqueue");

    let live = engine.live_encode_content_ids().expect("live ids");
    let expected: std::collections::HashSet<String> =
        ["drawer-a", "drawer-b"].iter().map(|s| s.to_string()).collect();
    assert_eq!(live, expected, "pending upserts are listed, the remove is not");
    engine.drop_ingest_queue();
}
