//! A Corpus's `on_encoded` callback carries the injected drain-clock instant.
//! Twin: Tests/Integration/CorpusKitIntegrationTests/CorpusOnEncodedDrainClockTests.swift.

use corpus_kit::Corpus;
use persistence_kit::inmemory::InMemoryStorage;
use std::sync::Arc;

#[test]
fn corpus_on_encoded_carries_the_injected_drain_clock_instant() {
    use std::time::{Duration, UNIX_EPOCH};

    let storage: Arc<dyn persistence_kit::Storage> = Arc::new(
        InMemoryStorage::with_estate(uuid::Uuid::new_v4()),
    );
    let corpus = Arc::new(
        Corpus::open(storage, corpus_kit::EmbeddingModelConfig::Deterministic).expect("open corpus")
            .with_drain_clock(Arc::new(|| UNIX_EPOCH + Duration::from_millis(1_234_567_891))),
    );
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = Arc::clone(&calls);
    corpus.set_on_encoded(move |ids, instant| {
        recorded.lock().expect("encoded calls").push((ids.to_vec(), instant));
    });
    corpus.enqueue_ingest_batch(&[
        ("alpha content one".into(), "src-A".into(), 1_000),
        ("beta content two".into(), "src-B".into(), 1_001),
    ]).expect("enqueue batch");
    corpus.drain_ingest_queue_once().expect("drain batch");
    corpus.drop_ingest_queue();

    let calls = calls.lock().expect("encoded calls");
    assert!(!calls.is_empty(), "expected an encoded callback");
    for (_, instant) in calls.iter() {
        assert_eq!(*instant, 1_234_567_891);
    }
}
