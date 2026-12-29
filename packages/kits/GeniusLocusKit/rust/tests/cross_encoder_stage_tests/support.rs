// Shared setup for the cross-encoder stage tests: the recording pair scorer,
// the 200-drawer and empty estates, the union-best request and the id and
// pool helpers.

use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

/// Records every (query, spans) it scores; a span carrying `favored` wins.
pub(super) struct FakePairScorer {
    profile: CrossEncoderProfile,
    favored: String,
    calls: Arc<Mutex<Vec<(String, Vec<String>)>>>,
    failing: bool,
}

impl FakePairScorer {
    pub(super) fn new(favored: &str, failing: bool) -> (Arc<Self>, Arc<Mutex<Vec<(String, Vec<String>)>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        (
            Arc::new(Self { profile: CrossEncoderProfile::minilm_l6(), favored: favored.to_string(), calls: Arc::clone(&calls), failing }),
            calls,
        )
    }
}

impl PairScorer for FakePairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "fake" }
    fn score(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        self.calls.lock().unwrap().push((query.to_string(), spans.iter().map(|s| s.to_string()).collect()));
        if self.failing {
            return Err(EncoderError::InferenceFailed("fake failure".into()));
        }
        Ok(spans.iter().map(|s| if s.contains(&self.favored) { 10.0 } else { -10.0 }).collect())
    }
}

/// 200 drawers; every fourth carries the query terms at differing lengths and
/// every drawer carries a unique `tag<i>zz` token so a scorer can favour one.
pub(crate) fn open_estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    for i in 0..200usize {
        let padding: Vec<String> = (0..(i % 9 + 1)).map(|p| format!("filler{}", p + i)).collect();
        let content = if i % 4 == 0 {
            format!("ledger note tag{i}zz {} reconciled by clerk {}", padding.join(" "), i % 13)
        } else {
            format!("invoice archive tag{i}zz {} filed by assistant {}", padding.join(" "), i % 11)
        };
        let frame = CaptureFrame::new(
            &content, CaptureChannel::Typed, "cross-stage-tests", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1",
        );
        let drawer = coord.capture(&h, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer {} must index", drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h)
}

/// Lifecycle and eligibility tests do not need the golden's 200-row corpus.
pub(super) fn empty_estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    (coord, h)
}

pub(super) fn request(limit: usize, query: Option<&str>, frontier_k: Option<usize>, directive: Option<RerankDirective>) -> GLKRecallRequest {
    // Full hydration, as the Swift twin requests: the stage pairs the query
    // with the hydrated content, so a body-free hit is unscored.
    let mut frame = RecallFrame::new(vec![]);
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    let mut req = GLKRecallRequest::new(
        frame,
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        limit,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    if let Some(q) = query {
        req = req.with_query_text(q);
    }
    if let Some(k) = frontier_k {
        req = req.with_frontier_k(k);
    }
    if let Some(d) = directive {
        req = req.with_rerank_directive(d);
    }
    req
}

pub(super) const QUERY: &str = "ledger reconciled clerk";

pub(super) fn ids(r: &GLKRecallResult) -> Vec<String> {
    r.hits.iter().map(|h| h.id.clone()).collect()
}

/// The page an apply widens to: the pool as the limit, at the frontier the
/// caller's own limit-20 request computes (`min(max(20 × 4, 64), 256)`).
pub(super) fn pool_page(coord: &EstateCoordinator, h: &genius_locus_kit::handle::EstateHandle) -> GLKRecallResult {
    coord.recall_scored(h, request(50, Some(QUERY), Some(80), None), NOW + 1000).expect("wide")
}
