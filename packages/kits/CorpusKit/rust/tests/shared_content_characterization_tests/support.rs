// The InMemory `Corpus` fixture and fixed values the characterization tests share.
use corpus_kit::{Corpus, EmbeddingModelConfig};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use uuid::Uuid;

/// Vector rows the RI slot writes per item: one engram row plus one float row (vector_index 1).
pub(super) const LANES_PER_ITEM: usize = 2;

pub(super) fn make_corpus_with_storage() -> (Corpus, Arc<dyn Storage>) {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic)
        .expect("Corpus::open must succeed");
    (corpus, storage)
}

pub(super) const NOW_MILLIS: i64 = 1_700_000_000_000;
