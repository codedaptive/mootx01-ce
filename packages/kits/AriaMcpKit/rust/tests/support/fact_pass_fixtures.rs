// fact_pass_fixtures.rs
//
// The fact-pass test fixtures: a provisioned GLK estate with its drawer store
// and vector store, the stub encoder's spec and its deterministic 4-dim
// vectors, and the count of a fact's span-vector rows. Two programs include
// this file by `#[path]`: the unit tests in src/interface_tools_fact_pass_tests.rs
// and the integration program tests/integration/main.rs, whose
// fact_pass_json_import_tests.rs imports it as `crate::fact_pass_fixtures`.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::encoder::{EncoderModelSpec, Pooling as EncoderPooling};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use synapsekit::VectorStore;
use uuid::Uuid;

pub(crate) const NOW: i64 = 1_790_000_000_000;
const MODEL_ID: &str = "stub-fact-pass-encoder";

pub(crate) fn spec() -> EncoderModelSpec {
    EncoderModelSpec {
        model_id: MODEL_ID.to_string(),
        model_version: "v1".to_string(),
        dim: 4,
        query_prefix: String::new(),
        doc_prefix: String::new(),
        pooling: EncoderPooling::Mean,
        tokenizer_hash: "stub".to_string(),
        window_words: 4,
        overlap_divisor: 2,
        max_spans: 4,
        max_sequence: 256,
    }
}

pub(crate) fn vector(text: &str) -> Vec<f32> {
    if text.to_lowercase().contains("alpha") {
        vec![1.0, 0.0, 0.0, 0.0]
    } else {
        vec![0.0, 1.0, 0.0, 0.0]
    }
}

/// A provisioned GLK estate (no model directory, so no encoder loads by
/// itself), its drawer store and its vector store.
pub(crate) fn provision() -> (EstateCoordinator, EstateHandle, Arc<dyn DrawerStore>, Arc<VectorStore>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let EstateDatabaseState::New(new_database) = classify(&*storage).expect("classify the fresh storage") else {
        panic!("a fresh in-memory storage classifies as a new database");
    };
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Fact Pass Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(
            new_database,
            Arc::clone(&store),
            storage_dyn,
            None,
            OwnerCredentials::new("owner-fact-pass"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate");
    let vectors = coord.vector_store_for(&handle).expect("provision registers a vector store");
    (coord, handle, store, vectors)
}

pub(crate) fn row_count(vectors: &VectorStore, fact_id: &str) -> usize {
    vectors.span_vectors(&[fact_id], MODEL_ID).expect("span_vectors").remove(fact_id).unwrap_or_default().len()
}
