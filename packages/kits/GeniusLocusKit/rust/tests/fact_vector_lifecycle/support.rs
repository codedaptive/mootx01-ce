// Shared setup for the fact-vector lifecycle pieces: the stub encoder, the
// provisioned estate and the row, lane and fact readers.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling as EncoderPooling, SpanEncoder};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{
    DrainStatus, EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::kg_fact::KGFact;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use synapsekit::{SpanVectorRow, VectorStore};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_790_000_000_000; // millis since epoch
pub(super) const MODEL_ID: &str = "stub-fact-encoder-w4";

/// Deterministic 4-dim encoder: a text that mentions "alpha" points along
/// axis 0, anything else along axis 1. Queries use the same rule. Same rule
/// as the Swift twin's `StubEncoder`.
pub(super) struct StubEncoder {
    spec: EncoderModelSpec,
}

impl StubEncoder {
    pub(super) fn new() -> Self {
        StubEncoder {
            spec: EncoderModelSpec {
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
            },
        }
    }

    pub(super) fn vector(text: &str) -> Vec<f32> {
        if text.to_lowercase().contains("alpha") {
            vec![1.0, 0.0, 0.0, 0.0]
        } else {
            vec![0.0, 1.0, 0.0, 0.0]
        }
    }
}

impl SpanEncoder for StubEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(Self::vector(text))
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|s| Self::vector(s)).collect())
    }
}

/// A provisioned GLK estate (embedding provider `encoder`, no model
/// directory, so no encoder loads by itself) and its vector store.
pub(super) fn provision() -> (EstateCoordinator, EstateHandle, Arc<VectorStore>, Arc<dyn Storage>) {
    let (coord, handle, vector_store, storage, _) = provision_with_store();
    (coord, handle, vector_store, storage)
}

/// `provision`, plus the estate's drawer store: the handle another thread
/// holds when it retires a fact through LocusKit directly.
pub(super) fn provision_with_store() -> (EstateCoordinator, EstateHandle, Arc<VectorStore>, Arc<dyn Storage>, Arc<dyn DrawerStore>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let drawer_store = Arc::clone(&store);
    let storage_dyn: Arc<dyn Storage> = storage;
    let estate_storage = Arc::clone(&storage_dyn);
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Fact Vector Lifecycle Estate".to_string(),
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
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("owner-fact-vectors"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate");
    let vector_store = coord.vector_store_for(&handle).expect("provision registers a vector store");
    (coord, handle, vector_store, estate_storage, drawer_store)
}

pub(super) fn rows(store: &VectorStore, fact_id: &str, model: &str) -> Vec<SpanVectorRow> {
    store.span_vectors(&[fact_id], model).expect("span_vectors").remove(fact_id).unwrap_or_default()
}

pub(super) fn fact_lane(coord: &EstateCoordinator, h: &EstateHandle) -> DrainStatus {
    coord
        .drain_statuses_at(h, NOW)
        .expect("drain_statuses")
        .into_iter()
        .find(|s| s.name == DrainStatus::FACT_VECTORS_NAME)
        .expect("facts.vectors lane")
}

pub(super) fn file(coord: &EstateCoordinator, h: &EstateHandle, id: &str, subject: &str, object: &str) {
    coord
        .add_kg_fact_with_id_and_origin(
            h,
            id,
            subject,
            "is owned by",
            object,
            "",
            &locus_kit::kg_fact::KGFactOrigin::default(),
            NOW,
        )
        .expect("file fact");
}

pub(super) fn stored_fact(coord: &EstateCoordinator, h: &EstateHandle, id: &str) -> KGFact {
    coord
        .estate_for(h)
        .unwrap()
        .all_kg_facts_including_retired()
        .unwrap()
        .into_iter()
        .find(|f| f.id == id)
        .expect("fact row")
}
