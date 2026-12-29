// codechi:test rit
use super::super::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;
use crate::CorpusContentSource as _;

#[test]
fn drained_batch_costs_one_keyword_commit() {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("engine");
    let queue_storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend: Box<dyn QueueBackend> = Box::new(PersistenceKitBackend::new(queue_storage));
    let queue = QueueKit::new(backend);
    let count = 6;
    for n in 0..count {
        let record = source
            .put(&format!("batch commit record number {n} alpha"), &format!("drawer-{n}"), 10 + n as i64)
            .expect("put source");
        let payload = ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: record.id,
                revision: record.revision,
                digest: record.digest,
            },
            None,
        );
        queue
            .send(&Job {
                id: JobId(format!("batch-commit-{n}")),
                stream_id: content_encode_stream_id(),
                submitted_at: queuekit::HLC {
                    physical_time: 10 + n as i64,
                    logical_count: 0,
                    node_id: 1,
                },
                priority: 50,
                payload: serde_json::to_vec(&payload).expect("payload"),
                extensions: serde_json::Map::new(),
            })
            .expect("enqueue");
    }
    let before = engine.keyword_durable_commits();
    let pass = engine.drain_content_with_queue(&queue).expect("drain");
    assert_eq!(pass.claimed, count);
    assert_eq!(
        engine.keyword_durable_commits() - before,
        1,
        "one claimed batch is one keyword commit, not one per record"
    );
    for n in 0..count {
        assert!(
            engine
                .bm25_top_k(&format!("number {n} alpha"), count)
                .expect("bm25_top_k")
                .iter()
                .any(|(id, _)| id == &format!("drawer-{n}")),
            "record {n} must be keyword-indexed"
        );
    }
}

/// Enqueue an upsert job for each of `n` freshly stored records.
fn enqueue_upserts(
    source: &CorpusDocumentStore,
    queue: &ContentQueue,
    tag: &str,
    n: usize,
) {
    for i in 0..n {
        let record = source
            .put(&format!("state read record number {i} bravo"), &format!("drawer-{i}"), 10 + i as i64)
            .expect("put source");
        let payload = ContentIndexJob::from_change(
            &CorpusContentChange::Upsert { id: record.id, revision: record.revision, digest: record.digest },
            None,
        );
        queue
            .send(&Job {
                id: JobId(format!("{tag}-{i}")),
                stream_id: content_encode_stream_id(),
                submitted_at: queuekit::HLC { physical_time: 10 + i as i64, logical_count: 0, node_id: 1 },
                priority: 50,
                payload: serde_json::to_vec(&payload).expect("payload"),
                extensions: serde_json::Map::new(),
            })
            .expect("enqueue");
    }
}

#[test]
fn drained_batch_reads_its_index_state_in_one_statement() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent)
            .expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("engine");
    let queue_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend: Box<dyn QueueBackend> = Box::new(PersistenceKitBackend::new(queue_storage));
    let queue = QueueKit::new(backend);
    let count = 6;
    enqueue_upserts(&source, &queue, "first", count);

    let before = engine.index_state_read_statements();
    let pass = engine.drain_content_with_queue(&queue).expect("drain");
    assert_eq!(pass.claimed, count);
    assert_eq!(
        engine.index_state_read_statements() - before,
        1,
        "one claimed batch reads its checkpoints in one statement, not one per record"
    );
    assert_eq!(engine.all_index_states().expect("states").len(), count, "every record is indexed");

    // Replaying the same revisions: the pre-read checkpoints short-circuit
    // every record exactly as the per-record read did — nothing is rewritten.
    let commits = engine.keyword_durable_commits();
    let replay: Vec<_> = (0..count)
        .map(|i| {
            let record = source.record(&format!("drawer-{i}")).expect("read").expect("record");
            ContentIndexJob::from_change(
                &CorpusContentChange::Upsert { id: record.id, revision: record.revision, digest: record.digest },
                None,
            )
        })
        .collect();
    for (i, payload) in replay.iter().enumerate() {
        queue
            .send(&Job {
                id: JobId(format!("replay-{i}")),
                stream_id: content_encode_stream_id(),
                submitted_at: queuekit::HLC { physical_time: 100 + i as i64, logical_count: 0, node_id: 1 },
                priority: 50,
                payload: serde_json::to_vec(payload).expect("payload"),
                extensions: serde_json::Map::new(),
            })
            .expect("enqueue replay");
    }
    let before = engine.index_state_read_statements();
    let pass = engine.drain_content_with_queue(&queue).expect("replay drain");
    assert_eq!(pass.claimed, count);
    assert_eq!(engine.index_state_read_statements() - before, 1, "the replay batch is one read too");
    assert_eq!(engine.keyword_durable_commits(), commits, "an already-indexed replay writes no postings");
}
