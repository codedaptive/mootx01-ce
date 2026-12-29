// codechi:test rit
// recall_hybrid_raw_merge_parity.rs
//
// Rust pins for the hit order and `final_score` a Hybrid or CorpusOnly recall
// reports under `Raw`. Parity peer of Swift RecallHybridRawMergeTests.
//
// Swift recallHybrid `.raw` performs no fusion: it merges the locus list, then
// the BM25 list, then the vector list, in that order, dedups by id and takes
// `prefix(limit)`. Each hit's `final` is the score of the list it entered from,
// so a hit the locus lane supplied carries the locus ramp `(frontier_k - rank)
// / frontier_k`. recallCorpusOnly `.raw` is the same merge over BM25 then
// vector. The Rust Raw arm must produce the same order and the same finals.
//
// Tests:
//  1. hybrid_raw_returns_the_locus_order_on_text_free_estate: three drawers,
//     no corpus: capture-time DESC order with final 1.0 / 0.984375 / 0.96875
//     at frontier_k 64. With no corpus Hybrid fuses its locus lane alone,
//     so the merge is the locus list.
//  2. hybrid_raw_returns_the_locus_order_and_ramp_on_text_estate: six drawers
//     with a corpus and a vector store, a query every drawer matches: the
//     Hybrid `Raw` order is the locus order (newest first) and every final is
//     the locus ramp. A lane sum reads above 1.0 and orders by BM25 strength.
//  3. corpus_only_raw_returns_the_bm25_order_on_text_estate: the same estate
//     under CorpusOnly `Raw`: finals are non-increasing and each equals the
//     hit's BM25 column. A lane sum adds the Hamming similarity to every final.

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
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

const NOW: i64 = 1_700_000_100;
const TEXT_DRAWER_COUNT: usize = 6;
/// `min(max(limit * 4, 64), 256)` for every limit at or below 16.
const FRONTIER_K: usize = 64;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn open_one(suffix: &str) -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new(format!("owner-raw-merge-{suffix}")), 0, 100)
        .expect("open estate");
    (coord, handle)
}

fn capture_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "raw-merge-room",
        LatticeAnchor::udc("000"),
        "raw-merge-tests",
        "test-model-v1",
    )
}

/// Recall frame matching all currently-believed rows.
fn active_frame() -> RecallFrame {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Structured;
    frame
}

/// Raw request under the given mode and limit, optional query text.
fn raw_request(mode: GLKRecallMode, limit: usize, query: Option<&str>) -> GLKRecallRequest {
    let req = GLKRecallRequest::new(
        active_frame(),
        mode,
        GLKRecallScoring::Raw,
        limit,
        RecallFallbackPolicy::AllowDegraded,
        RecallOrigin::Internal,
    );
    match query {
        Some(q) => req.with_query_text(q),
        None => req,
    }
}

/// The locus ramp for a zero-based rank at the default frontier.
fn ramp(rank: usize) -> f32 {
    (FRONTIER_K - rank) as f32 / FRONTIER_K as f32
}

/// Word-count-based direction provider. Replaces the removed
/// `EmbeddingModelConfig::MiniLM { inference }` case. Word count is a close
/// proxy for token count for the simple test sentences used here.
struct MonotonicProvider;
impl EmbeddingProvider for MonotonicProvider {
    fn model_id(&self) -> &str { "test-monotonic-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let word_count = text.split_whitespace().count();
        let theta = word_count as f32 * 0.018;
        let mut v = vec![0.0_f32; 384];
        v[0] = theta.cos();
        v[1] = theta.sin();
        Ok(v)
    }
}

/// One-hot-ish direction keyed on word count, so the dense lane orders the
/// drawers without ties. Replaces the removed `.miniLM(inference:)` case.
fn minilm_monotonic_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(MonotonicProvider) }
}

fn make_vector_store() -> Arc<VectorStore> {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Arc::new(VectorStore::open(storage).expect("VectorStore::open"))
}

/// Six drawers with a corpus and a vector store, oldest first. Drawer i
/// carries the shared query word and i + 1 filler words, so BM25 ranks the
/// shorter (older) drawers first, the opposite of the locus order. Content
/// strings sort the same way as capture time, the Swift twin's tiebreak.
pub(crate) fn text_estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle, Vec<String>, String) {
    let (mut coord, h) = open_one("text");
    let corpus = attached_corpus(&coord, &h, vec![minilm_monotonic_config()]);
    let vector_store = make_vector_store();
    let mut ids = Vec::with_capacity(TEXT_DRAWER_COUNT);
    for i in 0..TEXT_DRAWER_COUNT {
        let filler = vec!["word"; i + 1].join(" ");
        let content = format!("doc{i} queryword {filler}");
        let drawer = coord
            .capture(&h, capture_frame(&content), NOW + i as i64)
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

// ---------------------------------------------------------------------------
// 1. Text-free control: the locus order and ramp
// ---------------------------------------------------------------------------

/// Twin of Swift `hybridRawReturnsTheLocusOrderOnTextFreeEstate`.
#[test]
fn hybrid_raw_returns_the_locus_order_on_text_free_estate() {
    let (coord, h) = open_one("text-free");
    let oldest = coord.capture(&h, capture_frame("merge-1-oldest"), NOW).expect("capture oldest");
    let middle = coord.capture(&h, capture_frame("merge-2-middle"), NOW + 1).expect("capture middle");
    let newest = coord.capture(&h, capture_frame("merge-3-newest"), NOW + 2).expect("capture newest");

    let result = coord
        .recall_scored(&h, raw_request(GLKRecallMode::Hybrid, 10, None), NOW + 3)
        .expect("hybrid raw recall");

    let got: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(
        got,
        vec![newest.id.as_str(), middle.id.as_str(), oldest.id.as_str()],
        "hybrid Raw is the locus order, newest first"
    );
    for (rank, hit) in result.hits.iter().enumerate() {
        assert!(
            (hit.score.final_score - ramp(rank)).abs() < 1e-6,
            "rank {rank}: final got {}, want {}",
            hit.score.final_score,
            ramp(rank)
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Text estate: Hybrid Raw under a question is the lexical list
// ---------------------------------------------------------------------------

/// Twin of Swift `hybridRawReturnsTheLexicalOrderAndBM25FinalOnTextEstate`.
/// Under a question the locus lane supplies nothing (ruling 2026-09-28):
/// the merge is the BM25 list, in its own order, with the BM25 score as
/// every final; time never orders a candidate.
#[test]
fn hybrid_raw_returns_the_lexical_order_and_bm25_final_on_text_estate() {
    let (coord, h, ids, query) = text_estate();
    let result = coord
        .recall_scored(&h, raw_request(GLKRecallMode::Hybrid, 10, Some(&query)), NOW + 10)
        .expect("hybrid raw recall");
    let got: std::collections::BTreeSet<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    let want: std::collections::BTreeSet<&str> = ids.iter().map(|id| id.as_str()).collect();
    assert_eq!(got, want, "every drawer carries the query word");
    assert!(
        result.hits.iter().all(|hit| hit.sources.contains(&RecallEvidencePath::CorpusBm25)
            && !hit.sources.contains(&RecallEvidencePath::LocusBitmap)),
        "every hit entered from the BM25 lane and none from the locus lane (sources {:?})",
        result.hits.iter().map(|hit| hit.sources.clone()).collect::<Vec<_>>()
    );
    let finals: Vec<f32> = result.hits.iter().map(|hit| hit.score.final_score).collect();
    assert!(finals.windows(2).all(|w| w[0] >= w[1]), "the lexical order is the BM25 score order (got {finals:?})");
    for hit in &result.hits {
        assert!((hit.score.bm25 - hit.score.final_score).abs() < 1e-6, "the BM25 score is every final");
        assert_eq!(hit.score.locus, 0.0, "no locus ramp under a question");
    }
    // The limit truncates the merged list, never re-sorts it.
    let want_order: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    let three = coord
        .recall_scored(&h, raw_request(GLKRecallMode::Hybrid, 3, Some(&query)), NOW + 11)
        .expect("hybrid raw recall, limit 3");
    let got_three: Vec<&str> = three.hits.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(got_three, want_order[..3].to_vec(), "limit 3 keeps the first three of the same order");
}

// ---------------------------------------------------------------------------
// 3. Text estate: CorpusOnly Raw is the BM25 list first
// ---------------------------------------------------------------------------

/// Twin of Swift `corpusOnlyRawReturnsTheBm25OrderOnTextEstate`.
#[test]
fn corpus_only_raw_returns_the_bm25_order_on_text_estate() {
    let (coord, h, ids, query) = text_estate();

    let result = coord
        .recall_scored(&h, raw_request(GLKRecallMode::CorpusOnly, 10, Some(&query)), NOW + 10)
        .expect("corpusOnly raw recall");

    assert_eq!(result.hits.len(), TEXT_DRAWER_COUNT, "every drawer matches the query");
    let mut got_ids: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    got_ids.sort_unstable();
    let mut want_ids: Vec<&str> = ids.iter().map(|id| id.as_str()).collect();
    want_ids.sort_unstable();
    assert_eq!(got_ids, want_ids, "the same six drawers surface");
    let mut previous = f32::MAX;
    for hit in &result.hits {
        assert!(
            hit.sources.contains(&RecallEvidencePath::CorpusBm25),
            "{}: a BM25 hit (sources {:?})",
            hit.id,
            hit.sources
        );
        assert!(hit.score.final_score > 0.0, "{}: a BM25 score is positive (got {})", hit.id, hit.score.final_score);
        assert!(
            (hit.score.final_score - hit.score.bm25).abs() < 1e-6,
            "{}: final is the BM25 lane score {}, got {}",
            hit.id,
            hit.score.bm25,
            hit.score.final_score
        );
        assert!(hit.score.final_score <= previous, "{}: BM25 order is non-increasing", hit.id);
        previous = hit.score.final_score;
    }
    // BM25 prefers the shorter drawers, so the oldest drawer leads.
    assert_eq!(result.hits[0].id, ids[0], "the shortest drawer ranks first under BM25");
}
