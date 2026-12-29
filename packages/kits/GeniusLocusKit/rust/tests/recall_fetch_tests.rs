// codechi:test rit
// recall_fetch_tests.rs — the FETCH stage of the union-best recall
// (RECALL-PLAN-01 § 3): the read counts the fetch records at its read sites
// against the read-count contract, on a four-drawer estate with a corpus, a
// vector store and a span source. Every count is taken at the call site of the
// read it names (`RecallReadCounts`): LocusKit and SynapseKit hand the
// coordinator concrete types with no seam to wrap, so the count lives where
// GLK makes the call. Twin of Swift RecallFetchTests.swift.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::span_rerank::{SpanRerankEncoding, SpanRerankError, SpanRerankVector, SpanVectorReading};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::vector_store::VectorStore;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::attached_corpus::{attached_corpus, register_attached};

const NOW: i64 = 1_700_000_100;

/// Every word adds a cosine ridge keyed on its FNV-1a hash (the hybrid
/// parity fixture's provider), so texts sharing a word share direction.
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

/// A query encoder with a fixed unit vector.
struct FixedEncoder;
impl SpanRerankEncoding for FixedEncoder {
    fn model_id(&self) -> &str { "minilm-l6-v2-w60" }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> { Ok(vec![1.0, 0.0, 0.0, 0.0]) }
}

/// One span row for every requested id.
struct EveryRowSpans;
impl SpanVectorReading for EveryRowSpans {
    fn span_vectors(&self, item_ids: &[String], _model_id: &str) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError> {
        Ok(item_ids.iter().map(|id| (id.clone(), vec![SpanRerankVector {
            index: 0, int8: vec![100, 0, 0, 0], scale: 0.005, start_word: 0, end_word: 4,
            content_version: String::new(),
        }])).collect())
    }
}

fn storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
}

/// Four drawers: two carry the query word, two are in the vector store, all
/// four in the corpus; a span source answers every id.
fn estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle, Vec<String>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner-fetch"), 0, 100).expect("open estate");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(WordBag) }]);
    let vector_store = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    let mut ids = Vec::new();
    for (i, content) in ["doc0 queryword alpha", "doc1 queryword beta beta", "doc2 gamma delta", "doc3 epsilon"].iter().enumerate() {
        let frame = CaptureFrame::new(*content, CaptureChannel::Typed, "fetch-room", LatticeAnchor::udc("000"),
                                      "fetch-tests", "test-model-v1");
        let drawer = coord.capture(&h, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        if i % 2 == 0 {
            let engram = corpus.embed(content).expect("embed");
            vector_store.add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW).expect("add_vector");
        }
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    coord.register_span_rerank(&h, Arc::new(FixedEncoder), Arc::new(EveryRowSpans), 30);
    (coord, h, ids)
}

fn request(query: Option<&str>, hydration: HydrationLevel, chain: Vec<Filter>, scoring: GLKRecallScoring) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(chain);
    frame.hydration_level = hydration;
    let req = GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, scoring, 10,
                                    RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal);
    match query { Some(q) => req.with_query_text(q), None => req }
}

struct SpreadProvider {
    id: &'static str,
    low_cosine: f32,
}
impl EmbeddingProvider for SpreadProvider {
    fn model_id(&self) -> &str { self.id }
    fn model_version(&self) -> &str { "1" }
    fn embed(&self, _: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let cosine = if text.starts_with("low") { self.low_cosine } else { 1.0 };
        let mut vector = vec![0.0; 384];
        vector[0] = cosine;
        vector[1] = (1.0 - cosine * cosine).sqrt();
        Ok(vector)
    }
}

fn discrimination_factor(cosines: &[f32]) -> f32 {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("spread"), 0, 100).unwrap();
    let configs = cosines.iter().zip(["spread-first", "spread-second"]).map(|(&low_cosine, id)|
        EmbeddingModelConfig::Pretrained { provider: Box::new(SpreadProvider { id, low_cosine }) }).collect();
    let corpus = attached_corpus(&coord, &handle, configs);
    let mut ids = Vec::new();
    for text in ["high document", "low document"] {
        let drawer = coord.capture(&handle, CaptureFrame::new(text, CaptureChannel::Typed,
            "spread", LatticeAnchor::udc("0"), "test", "test-v1"), NOW).unwrap();
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &handle, corpus);
    let (_, fetched) = coord.plan_and_fetch_union_best(&handle,
        &request(Some("query"), HydrationLevel::Structured, vec![Filter::Unconfirmed], GLKRecallScoring::Raw), NOW).unwrap();
    assert_eq!(fetched.reads.dense_nearest_reads, 1);
    assert_eq!(fetched.query_embeddings.len(), cosines.len());
    assert_eq!(fetched.dense_list.len(), 2);
    assert!(ids.iter().all(|id| fetched.dense_list.iter().any(|(found, _)| found == id)));
    fetched.dense_discrimination_factor
}

#[test]
fn dense_discrimination_factor_zero_spread_is_zero() {
    assert!(discrimination_factor(&[1.0]).abs() < 0.0001);
}

#[test]
fn dense_discrimination_factor_above_threshold_is_one() {
    assert_eq!(discrimination_factor(&[0.80]), 1.0);
}

#[test]
fn dense_discrimination_factor_at_threshold_is_one() {
    assert!((discrimination_factor(&[0.85]) - 1.0).abs() < 0.0001);
}

#[test]
fn dense_discrimination_factor_five_percent_spread_is_one_third() {
    assert!((discrimination_factor(&[0.95]) - 1.0 / 3.0).abs() < 0.0001);
}

#[test]
fn dense_discrimination_factor_averages_two_signals() {
    assert!((discrimination_factor(&[1.0, 0.95]) - 1.0 / 6.0).abs() < 0.0001);
}

#[test]
fn dense_discrimination_factor_without_a_dense_lane_is_one() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("no-dense"), 0, 100).unwrap();
    let (_, fetched) = coord.plan_and_fetch_union_best(&handle,
        &request(Some("query"), HydrationLevel::Structured, vec![Filter::Unconfirmed], GLKRecallScoring::Raw), NOW).unwrap();
    assert_eq!(fetched.reads.dense_nearest_reads, 0);
    assert_eq!(fetched.dense_discrimination_factor, 1.0);
}

#[test]
fn a_full_frame_question_reads_once_per_signal() {
    let (coord, h, _) = estate();
    let (_, f) = coord.plan_and_fetch_union_best(
        &h, &request(Some("queryword"), HydrationLevel::Full, vec![Filter::Unconfirmed], GLKRecallScoring::MatrixAware), NOW,
    ).expect("fetch");
    let r = &f.reads;
    assert_eq!(r.frame_scans, 0, "a question proposes nothing from the frame scan and names no scope");
    assert_eq!(r.lexical_reads, 1);
    assert_eq!(r.pool_loads, 1, "one frame-matched load of the lane union");
    assert_eq!(r.per_id_vector_reads + r.per_id_payload_reads, 0);
    assert!(r.engram_batch_reads <= 1);
    assert!(r.dense_fill_calls <= 1 && r.dense_fill_signal_batches == r.dense_fill_calls);
    assert_eq!((r.query_embeddings, r.dense_nearest_reads), (1, 1), "the query is embedded once for both dense reads");
    assert_eq!((r.span_query_encodes, r.span_row_reads), (1, 1), "matrixAware fills span: one encode, one row read");
    assert_eq!(r.rating_reads, 1, "the matrixAware default formula is weighted: one ratings read");
    assert!(f.locus_list.is_empty() && !f.scan_ran);
    assert!(!f.drawer_index.is_empty());
    assert!(f.drawer_index.values().all(|d| d.content.is_empty()), "the pool loads without bodies");
    assert!(r.tie_content_loads <= 1, "the tied rows' bodies in at most one read");
    assert_eq!(r.body_reads, 0, "the fetch reads no other body");
    // The compute stage reads the bodies late: under a `Full` frame the MMR
    // view's one read, which the returned rows reuse.
    let result = coord.recall_scored(
        &h, request(Some("queryword"), HydrationLevel::Full, vec![Filter::Unconfirmed], GLKRecallScoring::MatrixAware),
        NOW + 100_000,
    ).expect("recall");
    let late = coord.last_recall_read_counts(&h).expect("counts");
    assert_eq!(late.body_reads, 1, "one late body read: the MMR view, reused by the returned rows");
    assert!(!result.hits.is_empty() && result.hits.iter().all(|hit| hit.drawer.as_ref().is_some_and(|d| !d.content.is_empty())),
        "a Full recall returns every hit's body");
}

#[test]
fn a_raw_question_reads_no_span_and_no_ratings() {
    let (coord, h, _) = estate();
    let (_, f) = coord.plan_and_fetch_union_best(
        &h, &request(Some("queryword"), HydrationLevel::Structured, vec![Filter::Unconfirmed], GLKRecallScoring::Raw), NOW,
    ).expect("fetch");
    assert_eq!((f.reads.span_query_encodes, f.reads.span_row_reads), (0, 0), "raw reads no span column");
    assert_eq!(f.reads.rating_reads, 0, "raw reads no ratings");
    assert_eq!(f.reads.pool_loads, 1);
}

#[test]
// slow: estate captures fixture rows through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn no_question_scans_the_frame() {
    let (coord, h, ids) = estate();
    let (_, f) = coord.plan_and_fetch_union_best(
        &h, &request(None, HydrationLevel::Structured, vec![Filter::Unconfirmed], GLKRecallScoring::Raw), NOW,
    ).expect("fetch");
    assert_eq!(f.reads.frame_scans, 1);
    assert_eq!((f.reads.lexical_reads, f.reads.binary_nearest_reads, f.reads.dense_nearest_reads), (0, 0, 0));
    let listed: HashSet<&String> = f.locus_list.iter().map(|(id, _)| id).collect();
    assert_eq!(listed, ids.iter().collect::<HashSet<_>>());
    assert!(f.scan_ran);
}

#[test]
fn a_named_scope_scans_the_frame_without_proposing() {
    let (coord, h, _) = estate();
    let (_, f) = coord.plan_and_fetch_union_best(
        &h, &request(Some("queryword"), HydrationLevel::Structured,
                     vec![Filter::Unconfirmed, Filter::InWing("Agentic Memory".into())], GLKRecallScoring::Raw), NOW,
    ).expect("fetch");
    assert_eq!(f.reads.frame_scans, 1);
    assert!(f.scan_ran && f.locus_list.is_empty(), "the scope's rows are read; the locus lane supplies none");
}
