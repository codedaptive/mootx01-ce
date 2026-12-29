//! The content engine's `on_encoded` callback carries the injected drain-clock instant, not
//! the batch's submission instant. Twin:
//! Tests/Integration/CorpusKitIntegrationTests/DrainClockOnEncodedTests.swift.

use crate::drain_time::{put, upsert, BATCH, FIRST, TEXT_A, TEXT_C};
use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn on_encoded_carries_the_injected_drain_clock_instant() {
    use persistence_kit::inmemory::InMemoryStorage;
    use std::sync::Mutex;
    use std::time::{Duration, UNIX_EPOCH};

    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(
        EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory),
    ));
    let engine = Arc::new(
        CorpusContentEngine::standalone_on(
            Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
        ).expect("open standalone engine")
            .with_drain_clock(Arc::new(|| UNIX_EPOCH + Duration::from_millis(1_234_567_891))),
    );
    let calls = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&calls);
    engine.set_on_encoded(move |ids, session, instant| {
        recorded.lock().expect("encoded calls").push((ids.to_vec(), session.to_owned(), instant));
    });
    put(&storage, "a", TEXT_A, 10_000);
    put(&storage, "c", TEXT_C, 30_000);
    engine.enqueue_change_batch(&[(upsert("a", TEXT_A), FIRST), (upsert("c", TEXT_C), BATCH)])
        .expect("enqueue batch");
    engine.drain_content_queue_once().expect("drain batch");
    engine.drop_ingest_queue();

    let calls = calls.lock().expect("encoded calls");
    assert!(!calls.is_empty(), "expected an encoded callback");
    for (_, _, instant) in calls.iter() {
        assert_eq!(*instant, 1_234_567_891);
        assert_ne!(*instant, BATCH);
    }
}
