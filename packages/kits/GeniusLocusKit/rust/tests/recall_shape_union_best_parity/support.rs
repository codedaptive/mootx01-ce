// Shared setup for the recall_shape_union_best_parity pieces: the two planted
// dense providers, the two-provider estate, the request builders and the
// provenance probe.
// Past 150 lines: this folder's one setup file: the two planted providers, the estate, the request
// builders and the probe.

use std::collections::HashMap;
use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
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
pub(super) const MPNET_ID: &str = "mpnet-base-v2";

// Two docs: one ranked by BOTH dense signals (consensus), one ranked ONLY by
// mpnet (single). Captured single-first so byEventTimeDesc + dense agree.
const SINGLE_CONTENT: &str = "zeta unrelated divergent wording only one signal aligns here";
const CONSENSUS_CONTENT: &str = "alpha consensus topic shared across both embedding signals";
pub(crate) const QUERY: &str = "alpha consensus topic shared across both embedding signals";

fn open_one() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "recall-shape-unionbest-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    )
}

/// First-word one-hot provider (384-d) that ranks BOTH docs: the FNV-1a hash
/// of the first word picks the axis and a shared component (`v[0] += 0.5`)
/// pulls everything toward the query. Registered under `MINILM_ID` so the
/// `dense:minilm-v6` lane key the assertions steer is this provider's.
struct FirstWordProvider;
impl EmbeddingProvider for FirstWordProvider {
    fn model_id(&self) -> &str { MINILM_ID }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let first = text.split_whitespace().next().unwrap_or("");
        let h = first.bytes().fold(14_695_981_039_346_656_037u64, |a, b| {
            (a ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
        });
        let mut v = vec![0.0_f32; 384];
        v[(h % 384) as usize] = 1.0;
        v[0] += 0.5; // shared component pulls everything toward the query
        Ok(v)
    }
}

/// Two-axis provider (384-d) that aligns ONLY the consensus doc with the
/// query: an odd leading code point ("alpha…", the consensus doc and the
/// query) routes to axis 1, an even one ("zeta…", the single doc) to a
/// distant axis. Registered under `MPNET_ID` for the `dense:mpnet-base-v2`
/// lane key.
struct TwoAxisProvider;
impl EmbeddingProvider for TwoAxisProvider {
    fn model_id(&self) -> &str { MPNET_ID }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let lead = text.chars().next().map(|c| c as u32).unwrap_or(0);
        let mut v = vec![0.0_f32; 384];
        let axis = if lead % 2 == 1 { 1 } else { 300 };
        v[axis] = 1.0;
        Ok(v)
    }
}

fn minilm_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(FirstWordProvider) }
}

fn mpnet_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(TwoAxisProvider) }
}

fn corpus_two_provider(coord: &EstateCoordinator, h: &EstateHandle) -> Arc<CorpusContentEngine> {
    attached_corpus(coord, h, vec![minilm_config(), mpnet_config()])
}

fn make_vector_store() -> Arc<VectorStore> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Arc::new(VectorStore::open(storage).expect("VectorStore::open"))
}

/// Open an estate with `[single, consensus]` captured, wired to a TWO-provider
/// corpus + a Hamming vector store so the dense float lane fans out across both
/// signals AND the bm25/hamming lanes vote. Returns (coord, handle, [single_id, consensus_id]).
pub(crate) fn two_provider_estate() -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Vec<String>,
) {
    let (mut coord, h) = open_one();
    let corpus = corpus_two_provider(&coord, &h);
    let vector_store = make_vector_store();
    let single = coord.capture(&h, cap_frame(SINGLE_CONTENT), NOW).expect("capture single");
    let consensus = coord
        .capture(&h, cap_frame(CONSENSUS_CONTENT), NOW + 1)
        .expect("capture consensus");
    // Index both drawers in the corpus, and add Hamming vectors so the fixed lanes vote.
    assert!(corpus.index_content(&single.id, NOW).expect("index single"), "the single drawer must index");
    assert!(corpus.index_content(&consensus.id, NOW).expect("index consensus"), "the consensus drawer must index");
    for d in [&single, &consensus] {
        let engram = corpus.embed(&d.content).expect("embed");
        vector_store
            .add_vector(&d.id, &engram, &corpus.model_id(), "1", NOW)
            .expect("add_vector");
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    (coord, h, vec![single.id, consensus.id])
}

pub(super) fn union_best_rrf(query: &str, shape: Option<RecallShape>) -> GLKRecallRequest {
    let mut req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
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

pub(super) fn union_best_matrix(query: &str, shape: Option<RecallShape>) -> GLKRecallRequest {
    let mut req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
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

pub(super) fn shape(weights: &[(&str, f32)]) -> RecallShape {
    let mut m = HashMap::new();
    for (k, v) in weights {
        m.insert((*k).to_string(), *v);
    }
    RecallShape::new(m, None)
}

pub(super) fn mpnet_in_provenance(result: &GLKRecallResult, id: &str) -> bool {
    result
        .hits
        .iter()
        .find(|hh| hh.id == id)
        .map(|hh| hh.explanation.join(" | ").contains(&format!("vectorDense:{MPNET_ID}")))
        .unwrap_or(false)
}
