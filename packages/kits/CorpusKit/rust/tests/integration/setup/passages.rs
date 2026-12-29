use super::*;
use std::sync::Mutex;
use corpus_kit::{ContentIndexJob, CorpusContentChange};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Column, StoragePredicate, TypedValue};

pub(crate) fn open_passages(storage: &Arc<dyn Storage>, both: bool) -> CorpusContentEngine {
    use corpus_kit::CorpusIndexUnitPolicy;
    let mut models = vec![EmbeddingModelConfig::RandomIndexing {
        provider: Box::new(RandomIndexingProvider::new()),
    }];
    if both {
        models.push(EmbeddingModelConfig::Lsa { provider: Box::new(LsaProvider::default_new()) });
    }
    CorpusContentEngine::standalone_on_with_policy(
        Arc::clone(storage), CorpusIndexUnitPolicy::TokenWindows { window_tokens: 4, overlap_tokens: 1 }, models,
    ).unwrap()
}

pub(crate) fn fixture() -> (Arc<CorpusContentEngine>, CorpusDocumentStore, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let engine = Arc::new(open_passages(&storage, false));
    let documents = CorpusDocumentStore::new(Arc::clone(&storage));
    documents.put("harbour ferry lantern tide anchor vessel quay water", "a", NOW).unwrap();
    documents.put("copper forest mountain trail river valley meadow sky", "b", NOW).unwrap();
    engine.reindex(NOW).unwrap();
    assert_eq!(BasisStore::new(Arc::clone(&storage)).trained_chunk_count(MODEL, VERSION).unwrap(), Some(2));
    assert_eq!(engine.indexed_content_ids().unwrap().len(), 2);
    assert_eq!(engine.covered_count(MODEL).unwrap(), Some(2));
    (engine, documents, storage)
}

pub(crate) fn enqueue_and_assert_settled(
    engine: &Arc<CorpusContentEngine>,
    documents: &CorpusDocumentStore,
    storage: &Arc<dyn Storage>,
) {
    let encoded = Arc::new(Mutex::new(Vec::<String>::new()));
    let observed = Arc::clone(&encoded);
    engine.set_on_encoded(move |ids, _, _| observed.lock().unwrap().extend_from_slice(ids));
    let record = documents.put("silver orchard blossoms garden meadow sunshine petals birds", "c", NOW).unwrap();
    let job = ContentIndexJob::from_change(&CorpusContentChange::Upsert {
        id: record.id, revision: record.revision, digest: record.digest,
    }, None);
    engine.enqueue_change(&job, NOW).unwrap();
    let queue = engine.weak_ingest_queue().expect("mounted queue").upgrade().expect("live queue");
    engine.await_ingest_drain().unwrap();

    let queue = queue.downcast_ref::<queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>>()
        .expect("content queue type");
    assert_eq!(queue.completed(Some(&corpus_kit::content_engine_queue::content_encode_stream_id())).unwrap().len(), 1);
    assert!(encoded.lock().unwrap().iter().any(|id| id == "c"));
    assert_eq!(engine.ingest_queue_depth().unwrap(), (0, 0));
    assert_eq!(BasisStore::new(Arc::clone(storage)).trained_chunk_count(MODEL, VERSION).unwrap(), Some(3));
    assert_eq!(engine.covered_count(MODEL).unwrap(), Some(3));
    let passages = StoragePredicate::Eq(
        Column::new("corpus_passages", "content_id"), TypedValue::Text("c".into()),
    );
    assert_eq!(storage.row_store().count("corpus_passages", Some(&passages)).unwrap(), 3);
}
