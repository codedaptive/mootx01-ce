use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use corpus_kit::{
    with_content_drain_claim_limit_on_this_thread, CorpusContentEngine, EmbeddingModelConfig,
};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

use crate::drain_time::{put, upsert};

#[test]
fn a_scoped_claim_limit_bounds_each_claim_of_the_mounted_worker() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let engine = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
    ).expect("open engine"));
    let batches = Arc::new(Mutex::new(Vec::<Vec<String>>::new()));
    let recorded = Arc::clone(&batches);
    engine.set_on_encoded(move |ids, _, _| recorded.lock().unwrap().push(ids.to_vec()));

    let ids = ["a", "b", "c", "d", "e", "f", "g"];
    let items: Vec<_> = ids.iter().map(|id| {
        put(&storage, id, "content", 1_000);
        (upsert(id, "content"), 1_000)
    }).collect();
    with_content_drain_claim_limit_on_this_thread(3, || {
        engine.mount_ingest_queue().expect("mount queue");
        engine.enqueue_change_batch(&items).expect("enqueue batch");
    });
    engine.await_ingest_drain().expect("drain queue");
    engine.drop_ingest_queue();

    let batches = batches.lock().unwrap();
    assert!(batches.iter().all(|batch| batch.len() <= 3), "batches: {batches:?}");
    assert_eq!(batches.iter().map(|b| b.len()).max(), Some(3));
    let seen: BTreeSet<_> = batches.iter().flatten().map(String::as_str).collect();
    assert_eq!(seen, BTreeSet::from(ids));
}
