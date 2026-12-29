// Shared setup for the signed-weight parity tests: the estate builders wired to
// a deterministic corpus and vector store, and the hybrid RRF request.

use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallShape,
    RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::vector_store::VectorStore;

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn open_one() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

pub(super) fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "recall-shape-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    )
}

/// The estate's attached corpus (deterministic embedding).
pub(super) fn make_corpus(coord: &EstateCoordinator, h: &EstateHandle) -> Arc<CorpusContentEngine> {
    attached_corpus(coord, h, vec![EmbeddingModelConfig::Deterministic])
}

pub(super) fn make_vector_store() -> Arc<VectorStore> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Arc::new(VectorStore::open(storage).expect("VectorStore::open"))
}

/// Open an estate with three captured drawers wired to a deterministic corpus +
/// vector store, so the bm25 and hamming lanes produce real candidates. Returns
/// the coordinator, handle, and the drawer ids in capture order.
pub(crate) fn estate_with_drawers(
    contents: &[&str],
) -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Vec<String>,
) {
    let (mut coord, h) = open_one();
    let corpus = make_corpus(&coord, &h);
    let vector_store = make_vector_store();
    let mut ids = Vec::new();
    for content in contents {
        let drawer = coord.capture(&h, cap_frame(content), NOW).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        let engram = corpus.embed(&drawer.content).expect("embed");
        vector_store
            .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
            .expect("add_vector");
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    (coord, h, ids)
}

pub(super) fn hybrid_req(query: &str, shape: Option<RecallShape>) -> GLKRecallRequest {
    let mut req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query);
    if let Some(s) = shape {
        req = req.with_recall_shape(s);
    }
    req
}

pub(crate) const CONTENTS: [&str; 3] = [
    "apple mango banana fruit recall test content",
    "mango orange grapefruit citrus recall basket",
    "recall stochastic gradient descent optimizer notes",
];
