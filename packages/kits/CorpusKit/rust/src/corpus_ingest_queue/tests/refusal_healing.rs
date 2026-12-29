// codechi:test rit
// refusal_healing.rs: a later successful ingest of a source clears its recorded permanent refusal.

use super::*;
use super::support::*;

/// C7: direct single-source success heals a refusal recorded by the real queue drain.
#[test]
fn direct_ingest_success_clears_a_queued_permanent_refusal() {
    let fixture = queued_refusal_on_healthy_clock("corpus-heal-direct");
    fixture.corpus.ingest("A successful direct retry.", "doc-heal", 2_000).expect("direct retry");
    assert_eq!(fixture.chunk_count(), 1);
    assert_only_unretried_source_is_refused(&fixture);
}

/// C7: batch success has the same source-scoped healing contract as direct single ingest.
#[test]
fn direct_ingest_batch_success_clears_a_queued_permanent_refusal() {
    let fixture = queued_refusal_on_healthy_clock("corpus-heal-direct-batch");
    fixture.corpus.ingest_batch(&[("A successful batch retry.".into(), "doc-heal".into(), 2_000)])
        .expect("direct batch retry");
    assert_eq!(fixture.chunk_count(), 1);
    assert_only_unretried_source_is_refused(&fixture);
}

/// C7: a direct import success heals the queued refusal on SQLite's sharded shipping path.
#[test]
fn direct_ingest_import_success_clears_a_queued_permanent_refusal() {
    let fixture = queued_refusal_on_healthy_clock("corpus-heal-direct-import");
    fixture.corpus.ingest_batch_import(&[("A successful import retry.".into(), "doc-heal".into(), 2_000)])
        .expect("direct import retry");
    assert_eq!(fixture.chunk_count(), 1);
    assert_only_unretried_source_is_refused(&fixture);
}

/// C7: the serial import body, which `ingest_batch_import` takes on every non-SQLite estate,
/// has the same healing boundary. The corpus is on an InMemory estate with no queue mounted,
/// so the public import reaches the serial body. The two refusal records are planted in
/// `refused_ingest`, the map the queue drain's `refuse_and_block` writes: `IngestFixture` is
/// SQLite-only, and a queue mounted on InMemory has drain workers that would race an explicit
/// drain. The queue-recorded refusal itself is covered by the SQLite tests above.
#[test]
fn direct_ingest_serial_import_success_clears_a_queued_permanent_refusal() {
    let storage: Arc<dyn persistence_kit::Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    assert!(
        !matches!(storage.configuration().backend, BackendConfiguration::Sqlite { .. }),
        "the serial import body runs only on a non-SQLite estate"
    );
    let corpus = Corpus::open(Arc::clone(&storage), crate::EmbeddingModelConfig::Deterministic)
        .expect("open corpus");
    corpus.refused_ingest.lock().expect("refused map").extend([
        ("doc-heal".to_string(), CorpusKitError::CounterExhausted),
        ("doc-still-refused".to_string(), CorpusKitError::CounterExhausted),
    ]);
    corpus.ingest_batch_import(&[
        ("A successful serial import retry.".into(), "doc-heal".into(), 2_000),
    ]).expect("direct serial import retry");
    let chunks = crate::bundle_store::BundleStore::open(Arc::clone(&storage))
        .expect("bundle store")
        .count(None)
        .expect("count chunks");
    assert_eq!(chunks, 1);
    assert_eq!(corpus.ingest_refused_content().expect("healed refusals"),
        BTreeMap::from([("doc-still-refused".into(), CorpusKitError::CounterExhausted)]));
}

/// C7: an empty single-source ingest returning success must also clear the source's refusal.
#[test]
fn direct_ingest_empty_success_clears_a_queued_permanent_refusal() {
    let fixture = queued_refusal_on_healthy_clock("corpus-heal-direct-empty");
    fixture.corpus.ingest("", "doc-heal", 2_000).expect("empty direct retry");
    assert_eq!(fixture.chunk_count(), 0);
    assert_only_unretried_source_is_refused(&fixture);
}

/// G5/C7: a fresh queued encode job, not a direct call, heals the refused source after success.
#[test]
fn queued_encode_retry_success_clears_a_permanent_refusal() {
    let fixture = queued_refusal_on_healthy_clock("corpus-heal-queued-encode");
    fixture.corpus.enqueue_ingest("A successful queued retry.", "doc-heal", 2_000)
        .expect("enqueue successful retry");
    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("retry drain"), 1);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked", "blocked", "done"]);
    assert_eq!(fixture.chunk_count(), 1);
    assert_only_unretried_source_is_refused(&fixture);
}

/// G5/C7: a refused import is healed by a fresh successful job on the actual import stream.
#[test]
fn queued_import_retry_success_clears_a_permanent_refusal() {
    let fixture = IngestFixture::new("corpus-heal-queued-import", false);
    let probe = IngestAttemptProbe::new(|_| Err(CorpusKitError::CounterExhausted));
    let item = ("An import document waiting for retry.".into(), "doc-heal".into(), 1_000);
    fixture.corpus.enqueue_ingest_batch_import(&[item]).expect("enqueue import refusal");
    assert_eq!(fixture.drain_import_once(), 1);
    assert_eq!(fixture.terminal_statuses(&import_stream_id()), ["blocked"]);
    assert_eq!(fixture.corpus.ingest_refused_content().expect("import refusal"),
        BTreeMap::from([("doc-heal".into(), CorpusKitError::CounterExhausted)]));
    assert_eq!(fixture.chunk_count(), 0);
    drop(probe);
    let retry = ("A successful queued import retry.".into(), "doc-heal".into(), 2_000);
    fixture.corpus.enqueue_ingest_batch_import(&[retry]).expect("enqueue import retry");
    assert_eq!(fixture.drain_import_once(), 1);
    assert_eq!(fixture.terminal_statuses(&import_stream_id()), ["blocked", "done"]);
    assert!(fixture.corpus.ingest_refused_content().expect("healed import refusal").is_empty());
    assert_eq!(fixture.chunk_count(), 1);
}
