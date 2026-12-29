// Shared setup for the expunge encoder lane suites: the estate, its vector
// store, the encoder_models registry row, the span rows and their count.

use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::encoder_model_store::{EncoderModelRow, Pooling};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::LatticeAnchor, estate_types::OwnerCredentials, frames::CaptureFrame,
};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::{SpanVectorInput, VectorStore};

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const NOW2: i64 = 1_700_000_001;

/// The encoder lane under test. Same literal as the Swift twin.
pub(super) const ENCODER_MODEL_ID: &str = "fake-encoder-w3";

fn make_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

pub(super) fn make_vector_store() -> Arc<VectorStore> {
    Arc::new(VectorStore::open(make_storage()).expect("VectorStore::open"))
}

/// Registers the estate's attached corpus (deterministic embedding, no CoreML).
pub(super) fn register_corpus(coord: &mut EstateCoordinator, h: &EstateHandle) {
    let corpus = attached_corpus(coord, h, vec![EmbeddingModelConfig::Deterministic]);
    register_attached(coord, h, corpus);
}

/// Open one estate and hand back the estate's own storage (the LocusKit
/// schema, where `encoder_models` lives) beside the coordinator.
pub(super) fn open_one() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let storage = store.storage().expect("InMemoryDrawerStore exposes its storage");
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle, storage)
}

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "encoder-lane-tests",
        LatticeAnchor::udc("000"),
        "test-agent",
        "test-embed-v1",
    )
}

/// One `encoder_models` registry row for `ENCODER_MODEL_ID`.
pub(super) fn registry_row() -> EncoderModelRow {
    EncoderModelRow::new(
        ENCODER_MODEL_ID.to_string(),
        "v1".to_string(),
        4,
        "Q:".to_string(),
        "D:".to_string(),
        Pooling::Mean,
        "abc123".to_string(),
        3,
        2,
        4,
        512,
        true,
    )
}

/// Two int8 spans, the shape the span-encode duty writes. Same literals as
/// the Swift twin.
fn span_rows() -> Vec<SpanVectorInput> {
    vec![
        SpanVectorInput {
            index: 0,
            int8: vec![127, -127, 64, -64],
            scale: 0.0039,
            start_word: 0,
            end_word: 3,
            content_version: "cv-erase".to_string(),
        },
        SpanVectorInput {
            index: 1,
            int8: vec![1, -1, 2, -2],
            scale: 0.5,
            start_word: 1,
            end_word: 4,
            content_version: "cv-erase".to_string(),
        },
    ]
}

pub(super) fn span_count(vs: &VectorStore, id: &str) -> usize {
    vs.span_vectors(&[id], ENCODER_MODEL_ID)
        .expect("span_vectors")
        .get(id)
        .map(|rows| rows.len())
        .unwrap_or(0)
}

/// Capture two drawers, write two span rows for each under the encoder
/// lane, and confirm both sets are present. Returns `(erase_id, keep_id)`.
pub(super) fn seed_two_drawers_with_span_rows(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    vs: &VectorStore,
) -> (String, String) {
    let erase = coord
        .capture(h, cap_frame("erase me: span rows must not outlive the erase"), NOW)
        .expect("capture erase");
    let keep = coord
        .capture(h, cap_frame("keep me: span rows must survive a sibling erase"), NOW)
        .expect("capture keep");
    for id in [&erase.id, &keep.id] {
        vs.write_span_vectors(id, ENCODER_MODEL_ID, "v1", &span_rows(), NOW)
            .expect("write_span_vectors");
    }
    assert_eq!(span_count(vs, &erase.id), 2, "seed: erase drawer carries two span rows");
    assert_eq!(span_count(vs, &keep.id), 2, "seed: keep drawer carries two span rows");
    (erase.id, keep.id)
}
