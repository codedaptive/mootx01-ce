//! Shared setup for the P01 signal-only suites: the hand-authored fixture,
//! the call-counting spies and the seeded estate.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GraphCache, GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use genius_locus_kit::span_rerank::{SpanRerankEncoding, SpanRerankError, SpanRerankVector, SpanVectorReading};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use serde::Deserialize;
use synapsekit::{EmbeddingProvider, SynapseKitError};

pub(super) const NOW: i64 = 1_700_000_000;
#[derive(Clone, Deserialize)]
pub(super) struct Source { pub(super) key: String, pub(super) text: String, pub(super) wing: String, pub(super) vector: Vec<f32> }
#[derive(Clone, Deserialize)]
pub(super) struct Expected {
    pub(super) authorized_wing: String, pub(super) dense_first: String, pub(super) lexical_first: String,
    pub(super) outside_lexical_head: String, pub(super) excluded_provider_calls: usize,
    pub(super) selected_float_calls: usize, pub(super) candidate_origin: String, pub(super) representation: String, pub(super) fallback: String,
}
#[derive(Clone, Deserialize)]
pub(super) struct Fixture {
    pub(super) query: String, pub(super) model: String, pub(super) model_alias: String, pub(super) excluded_model: String,
    pub(super) query_vector: Vec<f32>, pub(super) sources: Vec<Source>, pub(super) expected: Expected, pub(super) invalid_modes: Vec<String>,
    pub(super) valid_scope_json: Vec<String>, pub(super) invalid_scope_json: Vec<String>,
}
pub(super) fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P01-signal-only.json")).unwrap()
}

#[derive(Default)]
pub(super) struct Calls(Mutex<HashMap<String, usize>>);
impl Calls {
    pub(super) fn record(&self, key: &str) { *self.0.lock().unwrap().entry(key.to_string()).or_default() += 1; }
    pub(super) fn count(&self, key: &str) -> usize { *self.0.lock().unwrap().get(key).unwrap_or(&0) }
    pub(super) fn reset(&self) { self.0.lock().unwrap().clear(); }
}
struct Provider { model: String, fixture: Fixture, calls: Arc<Calls> }
impl EmbeddingProvider for Provider {
    fn model_id(&self) -> &str { &self.model }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        self.calls.record(&format!("{}.binary", self.model)); Ok(Engram::ZERO)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        self.calls.record(&format!("{}.float", self.model));
        if text == self.fixture.query { return Ok(self.fixture.query_vector.clone()); }
        Ok(self.fixture.sources.iter().find(|s| s.text == text)
            .map(|s| s.vector.clone()).unwrap_or_else(|| vec![0.0, 0.0, 0.0, 1.0]))
    }
}
struct Graph(Arc<Calls>);
impl GraphCache for Graph {
    fn graph_score(&self, _id: &str) -> f32 { self.0.record("graph"); 0.5 }
}
struct Encoder(Arc<Calls>);
impl SpanRerankEncoding for Encoder {
    fn model_id(&self) -> &str { "p01-arctic-spy" }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> {
        self.0.record("arctic"); Ok(vec![1.0, 0.0, 0.0, 0.0])
    }
}
struct Spans(Arc<Calls>);
impl SpanVectorReading for Spans {
    fn span_vectors(&self, _ids: &[String], _model: &str) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError> {
        self.0.record("span-rows"); Ok(HashMap::new())
    }
}
pub(super) struct Scorer { profile: CrossEncoderProfile, calls: Arc<Calls> }
impl Scorer {
    pub(super) fn new(calls: Arc<Calls>) -> Self { Self { profile: CrossEncoderProfile::minilm_l6(), calls } }
}
impl PairScorer for Scorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "p01-spy" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        self.calls.record("minilm-score"); Ok(vec![0.5; spans.len()])
    }
}
pub(super) struct Seed {
    pub(super) coord: EstateCoordinator, pub(super) handle: EstateHandle, pub(super) corpus: Arc<CorpusContentEngine>,
    pub(super) fixture: Fixture, pub(super) ids: HashMap<String, String>, pub(super) calls: Arc<Calls>,
}
pub(super) fn seed(register_corpus: bool) -> Seed { seed_with_scorer(register_corpus, true) }
pub(super) fn seed_with_scorer(register_corpus: bool, register_scorer: bool) -> Seed {
    let fixture = fixture();
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("p01-contract-owner"), 0, 100).unwrap();
    let calls = Arc::new(Calls::default());
    let models = [&fixture.model, &fixture.excluded_model].iter().map(|model| {
        EmbeddingModelConfig::Pretrained { provider: Box::new(Provider {
            model: (*model).clone(), fixture: fixture.clone(), calls: calls.clone(),
        }) }
    }).collect();
    let corpus = attached_corpus(&coord, &handle, models);
    let mut ids = HashMap::new();
    for source in &fixture.sources {
        let mut frame = CaptureFrame::new(&source.text, CaptureChannel::Typed, "p01-signals",
            LatticeAnchor::udc("000"), "p01-tests", "p01-test");
        frame.wing = Some(source.wing.clone());
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        assert!(corpus.index_content(&drawer.id, NOW).unwrap(), "captured source {} must index", source.key);
        ids.insert(source.key.clone(), drawer.id);
    }
    if register_corpus {
        register_attached(&mut coord, &handle, corpus.clone());
        coord.register_vector_store(&handle, corpus.shared_vector_store());
    }
    coord.register_graph_cache(&handle, Arc::new(Graph(calls.clone())));
    coord.register_span_rerank(&handle, Arc::new(Encoder(calls.clone())), Arc::new(Spans(calls.clone())), 30);
    if register_scorer { coord.register_pair_scorer(&handle, Arc::new(Scorer::new(calls.clone()))); }
    calls.reset();
    Seed { coord, handle, corpus, fixture, ids, calls }
}
pub(super) fn request(seed: &Seed) -> SignalReadRequest {
    SignalReadRequest {
        query: seed.fixture.query.clone(),
        signal: SignalSelector { kind: SignalKind::Dense, model: seed.fixture.model_alias.clone(), scope: SignalScope::Estate },
        mode: "only".to_string(),
        filter: Filter::All(vec![Filter::Unconfirmed, Filter::InWing(seed.fixture.expected.authorized_wing.clone())]),
        limit: 1, budget: None,
    }
}
pub(super) fn ordinary_rerank(seed: &Seed) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(10);
    GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware,
        10, RecallFallbackPolicy::FailClosed, RecallOrigin::Internal)
        .with_query_text(&seed.fixture.query).with_rerank_directive(RerankDirective::apply(None))
}
