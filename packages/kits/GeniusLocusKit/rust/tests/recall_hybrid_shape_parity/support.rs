// Shared setup for the recall_hybrid_shape_parity pieces: the estate builders,
// the word-bag provider, the lane oracle and the column checks.
// Past 150 lines: this folder's one setup file: the estate builders, the word-bag provider, the
// lane oracle and the column checks.

use std::collections::HashMap;
use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallHit, RecallOrigin,
};
use synapsekit::{EmbeddingProvider, SynapseKitError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::vector_store::VectorStore;

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_100;
/// `min(max(limit * 4, 64), 256)` for every limit at or below 16.
pub(super) const FRONTIER_K: usize = 64;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub(super) fn open_one(suffix: &str) -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new(format!("owner-shape-{suffix}")), 0, 100)
        .expect("open estate");
    (coord, handle)
}

pub(super) fn capture_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "shape-room",
        LatticeAnchor::udc("000"),
        "shape-tests",
        "test-model-v1",
    )
}

/// Recall frame matching all currently-believed rows.
fn active_frame() -> RecallFrame {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Structured;
    frame
}

pub(super) fn request(mode: GLKRecallMode, scoring: GLKRecallScoring, limit: usize, query: Option<&str>) -> GLKRecallRequest {
    let req = GLKRecallRequest::new(
        active_frame(),
        mode,
        scoring,
        limit,
        RecallFallbackPolicy::AllowDegraded,
        RecallOrigin::Internal,
    );
    match query {
        Some(q) => req.with_query_text(q),
        None => req,
    }
}

/// A word-bag direction provider. Every word in the text adds a cosine ridge
/// keyed on its FNV-1a hash, so two texts that share a word share part of
/// their direction and the Hamming lane ranks the text sharing the query word
/// nearer than one that shares none.
///
/// Replaces the removed `EmbeddingModelConfig::MiniLM { inference }` case.
/// (A direction that varies in two dimensions alone never flips a +-1 SimHash
/// plane, so word count alone cannot separate drawers — the bag approach is
/// required.)
struct WordBagProvider;
impl EmbeddingProvider for WordBagProvider {
    fn model_id(&self) -> &str { "test-word-bag-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        if text.is_empty() { return Ok(Engram::ZERO); }
        // Project the float vector to a 256-bit Engram by taking the sign bit
        // of the first 256 floats (4 groups of 64). Texts sharing words share
        // cosine-sum components, producing correlated sign patterns and low
        // Hamming distance — the discrimination the vector-lane tests rely on.
        let v = self.embed_float(text)?;
        let bits = |chunk: &[f32]| -> u64 {
            chunk.iter().enumerate().fold(0u64, |acc, (i, &x)| {
                if x >= 0.0 { acc | (1u64 << i) } else { acc }
            })
        };
        use substrate_types::fingerprint256::Fingerprint256;
        Ok(Fingerprint256 {
            block0: bits(&v[..64]),
            block1: bits(&v[64..128]),
            block2: bits(&v[128..192]),
            block3: bits(&v[192..256]),
        })
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let mut v = vec![0.0_f32; 384];
        for word in text.split_whitespace() {
            // FNV-1a hash of the word bytes, then reduce to [1, 251] — the same
            // domain as the original token-id approach.
            let h = word.bytes().fold(14_695_981_039_346_656_037u64, |a, b| {
                (a ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
            });
            let key = ((h % 251) + 1) as f32;
            for (j, slot) in v.iter_mut().enumerate() {
                *slot += (key * (j as f32 + 1.0) * 0.1).cos();
            }
        }
        Ok(v)
    }
}

fn minilm_bag_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(WordBagProvider) }
}

/// The estate's attached corpus over the word-bag model.
pub(super) fn make_corpus(coord: &EstateCoordinator, h: &EstateHandle) -> Arc<CorpusContentEngine> {
    attached_corpus(coord, h, vec![minilm_bag_config()])
}

fn make_vector_store() -> Arc<VectorStore> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Arc::new(VectorStore::open(storage).expect("VectorStore::open"))
}

/// The lane oracles for the four-drawer estate, read from the corpus and the
/// vector store directly so the pins do not depend on the coordinator.
pub(crate) struct LaneOracle {
    /// BM25 score by drawer id for the query, from `bm25_top_k_by_source`.
    pub(super) bm25: HashMap<String, f32>,
    /// Hamming similarity `(256 - distance) / 256` by drawer id for the query
    /// engram, from `find_nearest`.
    pub(super) vector: HashMap<String, f32>,
}

/// Four drawers, oldest first:
///   ids[0] "doc0 queryword alpha": query word, in the vector store (three lanes)
///   ids[1] "doc1 queryword beta beta beta beta": query word, not in the store
///          (locus + BM25); longer, so BM25 ranks it below ids[0]
///   ids[2] "doc2 gamma delta":     no query word, in the store (locus + vector);
///          it shares no token with the query, so it sits further from the
///          query than ids[0], which shares the query word
///   ids[3] "doc3 epsilon zeta":    no query word, not in the store (locus only)
/// The locus lane ranks newest first, so ids[3] has locus rank 0. No lane
/// holds a tie, so every rank the RRF pins read is fixed.
pub(crate) fn four_drawer_estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle, Vec<String>, String, LaneOracle) {
    let (mut coord, h) = open_one("four");
    let corpus = make_corpus(&coord, &h);
    let vector_store = make_vector_store();
    let query = "queryword".to_string();
    let contents = ["doc0 queryword alpha", "doc1 queryword beta beta beta beta", "doc2 gamma delta", "doc3 epsilon zeta"];
    let in_store = [0usize, 2];
    let mut ids = Vec::with_capacity(contents.len());
    for (i, content) in contents.iter().enumerate() {
        let drawer = coord
            .capture(&h, capture_frame(content), NOW + i as i64)
            .expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        if in_store.contains(&i) {
            let engram = corpus.embed(content).expect("embed");
            vector_store
                .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
                .expect("add_vector");
        }
        ids.push(drawer.id);
    }

    let bm25: HashMap<String, f32> = corpus
        .bm25_top_k_by_source(&query, FRONTIER_K)
        .expect("bm25 read")
        .into_iter()
        .collect();
    let probe = corpus.embed(&query).expect("embed query");
    let vector: HashMap<String, f32> = vector_store
        .find_nearest(&probe, &corpus.model_id(), FRONTIER_K)
        .expect("find_nearest")
        .into_iter()
        .map(|m| (m.item_id, (256 - m.distance.clamp(0, 256)) as f32 / 256.0))
        .collect();
    let mut bm25_ids: Vec<&str> = bm25.keys().map(|k| k.as_str()).collect();
    bm25_ids.sort_unstable();
    let mut want_bm25: Vec<&str> = vec![ids[0].as_str(), ids[1].as_str()];
    want_bm25.sort_unstable();
    assert_eq!(bm25_ids, want_bm25, "BM25 matches the two query-word drawers");
    let mut vector_ids: Vec<&str> = vector.keys().map(|k| k.as_str()).collect();
    vector_ids.sort_unstable();
    let mut want_vector: Vec<&str> = vec![ids[0].as_str(), ids[2].as_str()];
    want_vector.sort_unstable();
    assert_eq!(vector_ids, want_vector, "the vector store holds two drawers");
    assert!(bm25[&ids[0]] > bm25[&ids[1]], "the shorter query-word drawer leads BM25 (no tie): {:?}", bm25);
    assert!(vector[&ids[0]] > vector[&ids[2]], "the drawer sharing the query word is nearer the query (no tie): {:?}", vector);

    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    (coord, h, ids, query, LaneOracle { bm25, vector })
}

/// The columns a Hybrid hit for `hit.id` must carry under a question: locus 0
/// (the locus lane supplies nothing and casts no vote),
/// the BM25 oracle or 0, the Hamming oracle or 0.
pub(super) fn expect_hybrid_columns(hit: &RecallHit, oracle: &LaneOracle, label: &str) {
    let want_bm25 = oracle.bm25.get(&hit.id).copied().unwrap_or(0.0);
    let want_vector = oracle.vector.get(&hit.id).copied().unwrap_or(0.0);
    assert_eq!(hit.score.locus, 0.0, "{label}: no locus ramp under a question");
    assert!(
        (hit.score.bm25 - want_bm25).abs() < 1e-6,
        "{label}: bm25 is the BM25 lane score {want_bm25}, got {}",
        hit.score.bm25
    );
    assert!(
        (hit.score.vector - want_vector).abs() < 1e-6,
        "{label}: vector is the Hamming similarity {want_vector}, got {}",
        hit.score.vector
    );
    assert!(!hit.sources.contains(&RecallEvidencePath::LocusBitmap), "{label}: the locus lane supplied nothing under a question");
    assert_eq!(
        hit.sources.contains(&RecallEvidencePath::CorpusBm25),
        want_bm25 > 0.0,
        "{label}: BM25 provenance matches the column"
    );
    assert_eq!(
        hit.sources.contains(&RecallEvidencePath::VectorHamming),
        want_vector > 0.0,
        "{label}: vector provenance matches the column"
    );
    assert!(!hit.sources.contains(&RecallEvidencePath::LocusGraph), "{label}: Hybrid has no graph lane");
}

pub(super) fn by_id(hits: &[RecallHit]) -> HashMap<&str, &RecallHit> {
    hits.iter().map(|h| (h.id.as_str(), h)).collect()
}
