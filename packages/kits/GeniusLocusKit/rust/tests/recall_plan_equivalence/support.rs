// Shared setup for the recall-plan equivalence tests: the three fixtures, the
// union-best request, and the cold-versus-served comparison.
// Past 150 lines: the fixtures and the comparison are this folder's one setup
// file, read together by every test here.

use std::collections::HashMap;
use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer};
use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
    RecallScoreVector, RecallShape,
};
use genius_locus_kit::recall_ranker::RecallFormula;
use genius_locus_kit::span_rerank::{SpanRerankEncoding, SpanRerankError, SpanRerankVector, SpanVectorReading};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::vector_store::VectorStore;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_100;

/// Every word adds a cosine ridge keyed on its FNV-1a hash (the hybrid
/// parity fixture's provider).
struct WordBag;
impl EmbeddingProvider for WordBag {
    fn model_id(&self) -> &str { "test-word-bag-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        if text.is_empty() { return Ok(Engram::ZERO); }
        let v = self.embed_float(text)?;
        let bits = |chunk: &[f32]| chunk.iter().enumerate().fold(0u64, |acc, (i, &x)| if x >= 0.0 { acc | (1u64 << i) } else { acc });
        use substrate_types::fingerprint256::Fingerprint256;
        Ok(Fingerprint256 { block0: bits(&v[..64]), block1: bits(&v[64..128]), block2: bits(&v[128..192]), block3: bits(&v[192..256]) })
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let mut v = vec![0.0_f32; 384];
        for word in text.split_whitespace() {
            let h = word.bytes().fold(14_695_981_039_346_656_037u64, |a, b| (a ^ u64::from(b)).wrapping_mul(1_099_511_628_211));
            let key = ((h % 251) + 1) as f32;
            for (j, slot) in v.iter_mut().enumerate() { *slot += (key * (j as f32 + 1.0) * 0.1).cos(); }
        }
        Ok(v)
    }
}

struct FixedEncoder;
impl SpanRerankEncoding for FixedEncoder {
    fn model_id(&self) -> &str { "minilm-l6-v2-w60" }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> { Ok(vec![1.0, 0.0, 0.0, 0.0]) }
}

/// Span rows for every id but every third, the cosine spread by the id's
/// bytes so the span order is a real order. Twin of Swift `EquivalenceSpans`.
struct SpreadSpans;
impl SpanVectorReading for SpreadSpans {
    fn span_vectors(&self, item_ids: &[String], _model_id: &str) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError> {
        let mut rows = HashMap::new();
        for id in item_ids {
            let h = id.bytes().fold(0i64, |acc, b| (acc * 31 + b as i64) & 0xFFFF);
            if h % 3 == 0 { continue; }
            rows.insert(id.clone(), vec![SpanRerankVector {
                index: 0, int8: vec![(20 + h % 100) as i8, 0, 0, 0], scale: 0.005, start_word: 0, end_word: 4,
                content_version: String::new(),
            }]);
        }
        Ok(rows)
    }
}

/// A pair scorer favouring the spans carrying one token.
struct FavouringScorer { profile: CrossEncoderProfile, favored: String }
impl PairScorer for FavouringScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "fake" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        Ok(spans.iter().map(|s| if s.contains(&self.favored) { 10.0 } else { (s.len() % 7) as f32 - 3.0 }).collect())
    }
}

pub(crate) struct Fixture {
    pub(crate) name: &'static str,
    pub(crate) coord: EstateCoordinator,
    pub(crate) handle: EstateHandle,
    pub(crate) query: String,
    pub(crate) limit: usize,
}

fn storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
}

fn open(owner: &str) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new(owner), 0, 100).expect("open estate");
    (coord, h)
}

pub(super) fn frame(content: &str, room: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"), "equivalence-tests", "test-model-v1")
}

pub(crate) fn four_drawer() -> Fixture {
    let (mut coord, h) = open("owner-eq-four");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(WordBag) }]);
    let vector_store = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    let mut ids = Vec::new();
    for (i, content) in ["doc0 queryword alpha", "doc1 queryword beta beta beta beta", "doc2 gamma delta", "doc3 epsilon zeta"]
        .iter().enumerate()
    {
        let drawer = coord.capture(&h, frame(content, "eq-room"), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        if i % 2 == 0 {
            let engram = corpus.embed(content).expect("embed");
            vector_store.add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW).expect("add_vector");
        }
        ids.push(drawer.id);
    }
    let mut tunnel = TunnelCaptureFrame::new("eq-room", "eq-room", "eq-room", "eq-room", "eq-link", "equivalence-tests");
    tunnel.source_drawer_id = Some(ids[0].clone());
    tunnel.target_drawer_id = Some(ids[3].clone());
    coord.estate_for(&h).expect("estate").capture_tunnel(tunnel, NOW + 10).expect("capture tunnel");
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    coord.register_span_rerank(&h, Arc::new(FixedEncoder), Arc::new(SpreadSpans), 30);
    Fixture { name: "four-drawer", coord, handle: h, query: "queryword".into(), limit: 3 }
}

#[derive(serde::Deserialize)]
struct MmrFixture { query: String, limit: usize, bodies: Vec<String> }

pub(crate) fn mmr() -> Fixture {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/union_best_mmr_fixture.json");
    let fixture: MmrFixture = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("parse");
    let (mut coord, h) = open("owner-eq-mmr");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    let vector_store = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    for (idx, body) in fixture.bodies.iter().enumerate() {
        let ts = NOW + idx as i64;
        let drawer = coord.capture(&h, frame(body, "eq-mmr"), ts).expect("capture");
        assert!(corpus.index_content(&drawer.id, ts).expect("index"), "captured drawer must index");
        let engram = corpus.embed(body).expect("embed");
        vector_store.add_vector(&drawer.id, &engram, &corpus.model_id(), "1.0", ts).expect("add_vector");
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    Fixture { name: "mmr-2", coord, handle: h, query: fixture.query, limit: fixture.limit }
}

pub(crate) fn cross_stage() -> Fixture {
    let (mut coord, h) = open("owner-eq-cross");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    for i in 0..200usize {
        let padding: Vec<String> = (0..(i % 9 + 1)).map(|p| format!("filler{}", p + i)).collect();
        let content = if i % 4 == 0 {
            format!("ledger note tag{i}zz {} reconciled by clerk {}", padding.join(" "), i % 13)
        } else {
            format!("invoice archive tag{i}zz {} filed by assistant {}", padding.join(" "), i % 11)
        };
        let drawer = coord.capture(&h, frame(&content, "eq-cross"), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_pair_scorer(&h, Arc::new(FavouringScorer { profile: CrossEncoderProfile::minilm_l6(), favored: "tag36zz".into() }));
    Fixture { name: "cross-stage", coord, handle: h, query: "ledger reconciled clerk".into(), limit: 10 }
}

pub(super) fn request(f: &Fixture, scoring: GLKRecallScoring, hydration: HydrationLevel, formula: RecallFormula, door: &str) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = hydration;
    GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, scoring, f.limit, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal)
        .with_query_text(f.query.clone())
        .with_recall_shape(RecallShape::new(HashMap::new(), None).with_formula(formula.as_str()))
        .with_door(door)
}

/// Every float of a score vector as its bit pattern (NaN equals NaN; one ulp fails).
fn bits(v: &RecallScoreVector) -> Vec<u32> {
    [v.locus, v.bm25, v.vector, v.field_fit, v.co_occurrence, v.temporal, v.graph, v.preference,
     v.redundancy_penalty, v.final_score, v.dense, v.span, v.cross].iter().map(|x| x.to_bits()).collect()
}

fn expect_same(a: &GLKRecallResult, b: &GLKRecallResult, label: &str) {
    let ids = |r: &GLKRecallResult| r.hits.iter().map(|h| h.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(a), ids(b), "{label}: ids in order");
    assert_eq!(a.hits.iter().map(|h| h.explanation.clone()).collect::<Vec<_>>(),
               b.hits.iter().map(|h| h.explanation.clone()).collect::<Vec<_>>(), "{label}: explanations");
    assert_eq!(a.hits.iter().map(|h| h.drawer.as_ref().map(|d| d.content.clone())).collect::<Vec<_>>(),
               b.hits.iter().map(|h| h.drawer.as_ref().map(|d| d.content.clone())).collect::<Vec<_>>(), "{label}: bodies");
    assert_eq!(a.hits.iter().map(|h| h.span_hit.clone()).collect::<Vec<_>>(),
               b.hits.iter().map(|h| h.span_hit.clone()).collect::<Vec<_>>(), "{label}: span evidence");
    assert_eq!(a.hits.iter().map(|h| bits(&h.score)).collect::<Vec<_>>(),
               b.hits.iter().map(|h| bits(&h.score)).collect::<Vec<_>>(), "{label}: score columns");
    assert_eq!(a.lane_ranks, b.lane_ranks, "{label}: lane ranks");
    assert_eq!(a.withheld_by_sensitivity, b.withheld_by_sensitivity, "{label}: withheld");
    assert_eq!(a.dense_lane_status, b.dense_lane_status, "{label}: dense status");
    assert_eq!(a.degraded_stages, b.degraded_stages, "{label}: degraded stages");
    // The cross report's `ms=` token is the stage's wall-clock time, which
    // two runs never share; every other token must agree.
    let untimed = |r: &GLKRecallResult| r.cross_encoder.as_ref().map(|c| {
        c.summary_line().split(' ').filter(|t| !t.starts_with("ms=")).map(str::to_string).collect::<Vec<_>>()
    });
    assert_eq!(untimed(a), untimed(b), "{label}: cross report");
    let profile = |r: &GLKRecallResult| r.union_profile.as_ref().map(|p| [p.locus_sharpness, p.bm25_sharpness, p.vector_sharpness,
        p.signal_agreement, p.redundancy, p.matrix_coherence].map(f32::to_bits));
    assert_eq!(profile(a), profile(b), "{label}: union profile");
}

/// One request twice at `now`: a cold call (the caller picks a `now` past
/// every earlier call's fetch-cache window, so the cache misses) and the
/// same request served from the cache. Under the log each call writes its own file and the two are
/// compared byte for byte. Returns both calls' read counts.
pub(super) fn compare(f: &Fixture, request: GLKRecallRequest, log: bool, label: &str, now: i64)
    -> (Option<genius_locus_kit::recall_fetch::RecallReadCounts>, Option<genius_locus_kit::recall_fetch::RecallReadCounts>)
{
    #[cfg(not(feature = "developer"))]
    let _ = log;
    // Both logs sit in a scratch directory that goes when this returns or
    // panics.
    let scratch = crate::scratch::ScratchDir::new("eq-logs");
    let cold_log = scratch.file("cold.jsonl");
    let served_log = scratch.file("served.jsonl");
    #[cfg(feature = "developer")]
    if log { f.coord.configure_signal_log(&f.handle, Some(cold_log.clone()), Some("eq".into())); }
    let cold = f.coord.recall_scored(&f.handle, request.clone(), now).expect("cold recall");
    let cold_reads = f.coord.last_recall_read_counts(&f.handle);
    #[cfg(feature = "developer")]
    if log { f.coord.configure_signal_log(&f.handle, Some(served_log.clone()), Some("eq".into())); }
    let served = f.coord.recall_scored(&f.handle, request, now).expect("served recall");
    let served_reads = f.coord.last_recall_read_counts(&f.handle);
    #[cfg(feature = "developer")]
    if log { f.coord.configure_signal_log(&f.handle, None, None); }
    expect_same(&cold, &served, label);
    let served_counts = served_reads.clone().expect("served counts");
    assert_eq!((served_counts.pool_loads, served_counts.lexical_reads), (0, 0),
               "{label}: the second call is served from the cache (got {served_counts:?})");
    #[cfg(feature = "developer")]
    if log {
        let a = std::fs::read_to_string(&cold_log).expect("cold log");
        let b = std::fs::read_to_string(&served_log).expect("served log");
        assert!(!a.is_empty() && a == b, "{label}: the two logs are equal byte for byte");
    }
    (cold_reads, served_reads)
}
