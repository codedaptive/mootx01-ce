//! Shared helpers for the expunge vector-orphan suites: the estate opener,
//! the capture frame, the attached corpus and the standalone vector store.

use std::sync::Arc;

use crate::attached_corpus::attached_corpus;
use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use locus_kit::{estate_types::LatticeAnchor, frames::CaptureFrame};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::VectorStore;

// CaptureChannel lives in drawer_operational in the Rust port.
use locus_kit::drawer_operational::CaptureChannel;

pub(super) const NOW: i64 = 1_700_000_000;

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

fn make_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

/// Open a single estate on a fresh in-memory store.
pub(super) fn open_one() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

pub(super) fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "expunge-vector-tests",
        LatticeAnchor::udc("000"),
        "test-agent",
        "test-embed-v1",
    )
}

/// The estate's attached corpus (deterministic embedding, no CoreML).
pub(super) fn make_corpus(coord: &EstateCoordinator, h: &EstateHandle) -> Arc<CorpusContentEngine> {
    attached_corpus(coord, h, vec![EmbeddingModelConfig::Deterministic])
}

/// Indexes a captured drawer in `corpus` from its stored content.
pub(super) fn index_drawer(corpus: &CorpusContentEngine, drawer_id: &str) {
    assert!(corpus.index_content(drawer_id, NOW).expect("index"), "captured drawer {drawer_id} must index");
}

/// Open a standalone VectorStore on its own storage.
pub(super) fn make_vector_store() -> Arc<VectorStore> {
    Arc::new(VectorStore::open(make_storage()).expect("VectorStore::open"))
}
