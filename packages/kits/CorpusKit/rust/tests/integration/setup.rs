pub(crate) mod drain_settle_fixture;
pub(crate) mod bm25_overlay;
pub(crate) mod inverted_index;
pub(crate) mod rebuild_duty;
pub(crate) mod provider_train_owed;
#[cfg(feature = "standalone-passages")]
mod passages;
#[cfg(feature = "standalone-passages")]
pub(super) use passages::*;

use std::sync::Arc;

use corpus_kit::{BasisStore, CorpusContentEngine, CorpusContentStore, CorpusDocumentStore, EmbeddingModelConfig};
use corpus_kit_providers::{LsaProvider, RandomIndexingProvider};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use synapsekit::VectorStore;

pub(super) fn storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()))
}

pub(super) fn ledger_estate(cap: u64, hint: persistence_kit::ResidencyHint)
    -> (crate::scratch::ScratchDir, Arc<dyn Storage>, Arc<corpus_kit::InvertedIndexStore>, &'static persistence_kit::ResidentMemoryLedger) {
    let scratch = crate::scratch::ScratchDir::new("bm25-ledger");
    let mut config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: scratch.file("estate.sqlite3"), busy_timeout_secs: 5.0,
    });
    config.residency_hint = hint;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
    let ledger = Box::leak(Box::new(persistence_kit::ResidentMemoryLedger::new(
        persistence_kit::ResidentIndexBudget::Bytes(cap), Some(10_000))));
    let store = corpus_kit::InvertedIndexStore::open_with_resident_memory_ledger(&storage, ledger).unwrap();
    for (id, terms) in [("a", &["alpha", "beta"][..]), ("b", &["beta"][..]), ("c", &["gamma"][..])] {
        store.index(id, &bm25_overlay::words(terms)).unwrap();
    }
    (scratch, storage, store, ledger)
}

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const MODEL: &str = "random-indexing-v1";
pub(super) const LSA: &str = "lsa-v1";
pub(super) const VERSION: &str = "1.1.0";
const QUERY: &str = "harbour ferry lantern";

pub(super) fn open_engine(storage: &Arc<dyn Storage>) -> CorpusContentEngine {
    CorpusContentEngine::standalone_on(
        Arc::clone(storage),
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }],
    ).expect("open engine")
}

pub(super) struct Fixture {
    pub storage: Arc<dyn Storage>,
    pub vectors: Arc<VectorStore>,
    pub engine: CorpusContentEngine,
    pub old: Vec<f32>,
    pub basis: Vec<u8>,
    pub generation: i64,
    _scratch: crate::scratch::ScratchDir,
}

impl Fixture {
    pub fn new() -> Self {
        let scratch = crate::scratch::ScratchDir::new("reindex-basis");
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: scratch.file("estate.sqlite3"), busy_timeout_secs: 5.0 },
        )).expect("open storage"));
        let engine = open_engine(&storage);
        let documents = CorpusDocumentStore::new(Arc::clone(&storage));
        for (id, text) in [
            ("a", "harbour ferry lantern tide anchor vessel quay water"),
            ("b", "copper forest mountain trail river valley meadow sky"),
            ("c", "harbour ferry sail wind vessel ocean shore"),
        ] {
            documents.put(text, id, NOW).expect("put initial document");
        }
        engine.reindex(NOW).expect("publish first generation");
        let vectors = VectorStore::shared_for(Arc::clone(&storage), VectorStore::default_sidecar_path(&storage))
            .expect("shared vector store");
        let generation = vectors.serving_generation(MODEL).expect("serving generation");
        assert_eq!(generation, 1, "first reindex publishes G1");
        let old = query(&engine);
        let basis = basis(&storage);
        Self { storage, vectors, engine, old, basis, generation, _scratch: scratch }
    }

    pub fn add_documents(&self) {
        let documents = CorpusDocumentStore::new(Arc::clone(&self.storage));
        for (id, text) in [
            ("d", "harbour ferry lantern galaxy planet astronomy telescope stars"),
            ("e", "harbour ferry lantern orchard garden apple blossom petals"),
            ("f", "harbour ferry lantern music violin concert orchestra melody"),
        ] {
            documents.put(text, id, NOW + 1).expect("put new document");
        }
    }
}

pub(super) fn query(engine: &CorpusContentEngine) -> Vec<f32> {
    engine.embed_query_per_signal(QUERY).remove(MODEL).expect("query vector")
}

pub(super) fn basis(storage: &Arc<dyn Storage>) -> Vec<u8> {
    BasisStore::new(Arc::clone(storage)).load(MODEL, VERSION).expect("load basis")
        .expect("trained basis").basis
}

pub(super) fn open_both(storage: &Arc<dyn Storage>) -> CorpusContentEngine {
    CorpusContentEngine::standalone_on(Arc::clone(storage), vec![
        EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) },
        EmbeddingModelConfig::Lsa { provider: Box::new(LsaProvider::default_new()) },
    ]).unwrap()
}

pub(super) fn open_attached_both(storage: &Arc<dyn Storage>) -> CorpusContentEngine {
    use corpus_kit::{CorpusContentConfiguration, CorpusContentSource, CorpusDocumentStore,
        CorpusIndexUnitPolicy, CorpusOperatingMode};
    CorpusContentEngine::open(
        Arc::clone(storage),
        CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent).unwrap(),
        Arc::new(CorpusDocumentStore::new(Arc::clone(storage))) as Arc<dyn CorpusContentSource>,
        vec![
            EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) },
            EmbeddingModelConfig::Lsa { provider: Box::new(LsaProvider::default_new()) },
        ],
    ).unwrap()
}
