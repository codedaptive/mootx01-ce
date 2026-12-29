// Shared setup for the anti-similar parity tests: the monotonic provider, the
// 80-drawer estate, the pinned-frontier unionBest request and the dense
// provenance probes.
// Past 150 lines: this folder's one setup file: the provider, the 80-drawer estate, the request and
// the probes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, RecallShape,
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
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const MINILM_ID: &str = "minilm-v6";
pub(super) const DRAWER_COUNT: usize = 80;
/// Dense pool depth pinned to the engine floor so the top-K truncation bites.
const PINNED_FRONTIER_K: usize = 64;

pub(super) fn open_one() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 200)
        .expect("open");
    (coord, handle)
}

pub(super) fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "recall-shape-antisim-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    )
}

/// MONOTONIC cosine spread keyed on WORD count: direction [cos θ, sin θ, 0…]
/// with θ = count × 0.018 rad. The query (one word) is closest; a drawer's
/// dissimilarity grows with its word count. Registered under `MINILM_ID` so
/// the `dense:minilm-v6` lane key the tests steer is this provider's. Mirrors
/// the Swift `WordCountAngleProvider`.
struct MonotonicProvider;
impl EmbeddingProvider for MonotonicProvider {
    fn model_id(&self) -> &str { MINILM_ID }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let theta = text.split_whitespace().count() as f32 * 0.018;
        let mut v = vec![0.0_f32; 384];
        v[0] = theta.cos();
        v[1] = theta.sin();
        Ok(v)
    }
}

pub(super) fn minilm_monotonic_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(MonotonicProvider) }
}

pub(super) fn make_vector_store() -> Arc<VectorStore> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Arc::new(VectorStore::open(storage).expect("VectorStore::open"))
}

/// Open a SINGLE-provider estate with `DRAWER_COUNT` drawers (drawer i has i+1
/// filler words → distinct token count → monotonic dissimilarity). Returns
/// (coord, handle, ids index-aligned, query word).
pub(crate) fn large_estate() -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Vec<String>,
    String,
) {
    let (mut coord, h) = open_one();
    let corpus = attached_corpus(&coord, &h, vec![minilm_monotonic_config()]);
    let vector_store = make_vector_store();

    let mut ids: Vec<String> = Vec::with_capacity(DRAWER_COUNT);
    for i in 0..DRAWER_COUNT {
        let filler = vec!["word"; i + 1].join(" ");
        let content = format!("doc{i} {filler}");
        let drawer = coord
            .capture(&h, cap_frame(&content), NOW + i as i64)
            .expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        let engram = corpus.embed(&content).expect("embed");
        vector_store
            .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
            .expect("add_vector");
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    (coord, h, ids, "queryword".to_string())
}

/// A unionBest RRF request with `frontier_k` pinned to the floor (so the dense
/// truncation is observable) plus optional weights / anti-similar lanes.
pub(super) fn union_best_rrf(
    query: &str,
    lane_weights: &[(&str, f32)],
    anti_similar: &[&str],
) -> GLKRecallRequest {
    let mut m = HashMap::new();
    for (k, v) in lane_weights {
        m.insert((*k).to_string(), *v);
    }
    let anti: HashSet<String> = anti_similar.iter().map(|s| s.to_string()).collect();
    let shape = RecallShape::new(m, Some(PINNED_FRONTIER_K)).with_anti_similar_lanes(anti);
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        DRAWER_COUNT,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query)
        .with_recall_shape(shape)
}

pub(super) fn has_dense_provenance(result: &GLKRecallResult, id: &str) -> bool {
    result
        .hits
        .iter()
        .find(|hh| hh.id == id)
        .map(|hh| hh.explanation.join(" | ").contains(&format!("vectorDense:{MINILM_ID}")))
        .unwrap_or(false)
}

/// The highest-index drawer present in the result WITHOUT dense provenance under
/// nearest — a most-dissimilar tail drawer that the dense top-K dropped.
pub(super) fn nearest_dropped_drawer(result: &GLKRecallResult, ids: &[String]) -> Option<String> {
    for id in ids.iter().rev() {
        if result.hits.iter().any(|hh| &hh.id == id) && !has_dense_provenance(result, id) {
            return Some(id.clone());
        }
    }
    None
}
