// codechi:test rit
// scoped_semantic_lanes_tests.rs — scope-first semantic lanes
// (GENIUSLOCUSKIT_SPEC 4.65.0, lanes 3 and 5): under a named scope the
// unionBest Hamming lane and the dense lane rank only the scope's drawers and
// take their top-k from those, so a wing- or id-scoped recall is not starved
// by an estate-wide head that lies in other wings. Unscoped recalls read
// exactly as before.
//
// The fixture: 300 "near" drawers in wing "near" that all but repeat the
// question, and 80 "far" drawers in wing "far" (the scope) that share fewer of
// its words. At frontier_k 64 the estate-wide Hamming over-fetch (256) and the
// dense top 64 are all near drawers, so a recall scoped to "far" that filtered
// the estate-wide lists after the cut had no semantic candidate.
// Twin of Swift ScopedSemanticLanesTests.swift.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use engram_lib::{Engram, EngramLib};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::recall_fetch::{scoped_binary_nearest, RecallFetched};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::engine::metric::{BinaryMetric, DenseMetric, FloatMetric};
use synapsekit::engine::payload::VectorPayload;
use synapsekit::vector_store::VectorStore;
use synapsekit::{EmbeddingProvider, SynapseKitError};

const NOW: i64 = 1_700_000_100;
const QUERY: &str = "orchard lantern harbor meadow";
const FRONTIER_K: usize = 64;
const FAR_WORDS: [&str; 11] = ["orchard", "pebble", "lantern", "violet", "copper", "harbor",
                               "thistle", "meadow", "quartz", "willow", "saffron"];

/// Every word adds a cosine ridge keyed on its FNV-1a hash (the fetch tests'
/// provider), so texts sharing a word share direction.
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

fn storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
}

fn far_content(i: usize) -> String {
    format!("far {i} {} {} {}", FAR_WORDS[i % 11], FAR_WORDS[(i * 3 + 1) % 11], FAR_WORDS[(i * 7 + 2) % 11])
}

struct Fixture {
    coord: EstateCoordinator,
    handle: genius_locus_kit::handle::EstateHandle,
    corpus: Arc<CorpusContentEngine>,
    content_by_id: HashMap<String, String>,
    far_ids: HashSet<String>,
}

fn fixture() -> Fixture {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("owner-scoped-lanes"), 0, 100).expect("open estate");
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(WordBag) }]);
    let vector_store = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    let mut rows: Vec<(String, &str)> = (0..300).map(|i| (format!("{QUERY} near {i}"), "near")).collect();
    rows.extend((0..80).map(|i| (far_content(i), "far")));
    let mut content_by_id = HashMap::new();
    let mut far_ids = HashSet::new();
    for (i, (content, wing)) in rows.iter().enumerate() {
        let mut frame = CaptureFrame::new(content.as_str(), CaptureChannel::Typed, format!("{wing}-room"),
                                          LatticeAnchor::udc("000"), "scoped-lane-tests", "test-model-v1");
        frame.wing = Some(wing.to_string());
        let drawer = coord.capture(&handle, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer {} must index", drawer.id);
        let engram = corpus.embed(content).expect("embed");
        vector_store.add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW).expect("add_vector");
        content_by_id.insert(drawer.id.clone(), content.clone());
        if *wing == "far" { far_ids.insert(drawer.id); }
    }
    register_attached(&mut coord, &handle, Arc::clone(&corpus));
    coord.register_vector_store(&handle, vector_store);
    Fixture { coord, handle, corpus, content_by_id, far_ids }
}

fn fetch(fx: &Fixture, chain: Vec<Filter>) -> RecallFetched {
    let mut frame = RecallFrame::new(chain);
    frame.hydration_level = HydrationLevel::Structured;
    let req = GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, GLKRecallScoring::Raw, 10,
                                    RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal)
        .with_query_text(QUERY);
    fx.coord.plan_and_fetch_union_best(&fx.handle, &req, NOW + 1_000).expect("fetch").1
}

#[test]
// slow: both scopes are ranked against the complete 380-row semantic fixture, preserving the recorded frontier geometry.
fn scoped_lanes_rank_the_scope() {
    let fx = fixture();
    let f = fetch(&fx, vec![Filter::Unconfirmed, Filter::InWing("far".into())]);
    assert!(f.degraded_stages.is_empty(), "no lane degraded: {:?}", f.degraded_stages);

    // Hamming lane: the scope's brute-force order (similarity, then the
    // content tie-break the lane applies), cut at frontier_k. The scope is 80
    // rows, inside the 4x over-fetch, so the over-fetch cuts nothing.
    let probe = f.query_probe.expect("query engram");
    let mut hamming_truth: Vec<(String, f32)> = fx.far_ids.iter().map(|id| {
        let stored = fx.corpus.embed(&fx.content_by_id[id]).expect("embed");
        (id.clone(), (256 - EngramLib::distance(&probe, &stored) as i64) as f32 / 256.0)
    }).collect();
    hamming_truth.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then_with(|| fx.content_by_id[&a.0].cmp(&fx.content_by_id[&b.0])));
    hamming_truth.truncate(FRONTIER_K);
    assert!(!f.vector_list.is_empty(), "the scoped Hamming lane proposes");
    assert!(f.vector_list.iter().all(|(id, _)| fx.far_ids.contains(id)), "every Hamming candidate is in scope");
    assert_eq!(f.vector_list, hamming_truth, "the Hamming list is the scope's top-k in order, with its values");

    // Dense lane: the scope's brute-force top-k by the stored rows'
    // similarity (ties by id), the same values the back-fill reads.
    let mut scope: Vec<String> = fx.far_ids.iter().cloned().collect();
    scope.sort();
    let sims = fx.corpus.float_similarity_per_signal_embedded(&f.query_embeddings, &scope, FloatMetric::Cosine);
    let (_, signal) = sims.first().expect("one signal");
    let mut dense_truth: Vec<(&String, &f32)> = signal.iter().collect();
    dense_truth.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap().then_with(|| a.0.cmp(b.0)));
    let dense_truth: HashSet<String> = dense_truth.into_iter().take(FRONTIER_K).map(|(id, _)| id.clone()).collect();
    assert!(!f.dense_list.is_empty(), "the scoped dense lane proposes");
    assert!(f.dense_list.iter().all(|(id, _)| fx.far_ids.contains(id)), "every dense candidate is in scope");
    assert_eq!(f.dense_list.iter().map(|(id, _)| id.clone()).collect::<HashSet<_>>(), dense_truth,
               "the dense list is the scope's top-k");
    assert_eq!(f.dense_list.len(), FRONTIER_K.min(signal.len()));
    let unscoped = fetch(&fx, vec![Filter::Unconfirmed]);
    assert_eq!((f.reads.binary_nearest_reads, f.reads.dense_nearest_reads),
               (unscoped.reads.binary_nearest_reads, unscoped.reads.dense_nearest_reads),
               "the scope changes what each lane reads, not how many reads it makes");
}

#[test]
// slow: the complete 380-row semantic fixture proves the scope's frontier is not the estate's already-capped head.
fn the_estate_head_does_not_hold_the_scopes_k() {
    let fx = fixture();
    let f = fetch(&fx, vec![Filter::Unconfirmed]);
    assert_eq!((f.vector_list.len(), f.dense_list.len()), (FRONTIER_K, FRONTIER_K));
    let far_in = |list: &Vec<(String, f32)>| list.iter().filter(|(id, _)| fx.far_ids.contains(id)).count();
    assert!(far_in(&f.vector_list) < FRONTIER_K && far_in(&f.dense_list) < FRONTIER_K,
            "the unscoped heads hold {} / {} far drawers: a filter after the cut cannot fill the scope's k",
            far_in(&f.vector_list), far_in(&f.dense_list));
}

/// FNV-1a 64 over the lanes' rows in order, `lane \t content \t score` with
/// the score at six decimals: the unscoped lanes' content order and values,
/// independent of the drawer ids a capture mints. Each lane's last score
/// class (the rows tied with its last row) is left out: which of the tied
/// rows survive a cut is decided by drawer id (the indexes' id tie-break),
/// and the ids are minted fresh by every capture, so that class alone is not
/// reproducible between runs.
fn lane_digest(f: &RecallFetched, content_by_id: &HashMap<String, String>) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (lane, list) in [("hamming", &f.vector_list), ("dense", &f.dense_list)] {
        let floor = list.last().map_or(f32::MIN, |(_, s)| *s);
        for (id, score) in list.iter().filter(|(_, s)| *s > floor) {
            lines.push(format!("{lane}\t{}\t{:.6}", content_by_id.get(id).unwrap_or(id), score));
        }
    }
    let hash = lines.join("\n").bytes().fold(14_695_981_039_346_656_037u64, |a, b| (a ^ u64::from(b)).wrapping_mul(1_099_511_628_211));
    format!("{hash:016x}")
}

/// Recorded from the unscoped fetch before the scope-first change (base
/// 0fa256fbb): the Hamming and dense row counts and the lane digest.
const RECORDED_UNSCOPED: (usize, usize, &str) = (64, 64, "9d5b2cd4a71fb9fa");

#[test]
// slow: the complete 380-row semantic geometry is pinned by the recorded cross-port frontier digest.
fn unscoped_lanes_match_the_recorded_fixture() {
    let fx = fixture();
    let f = fetch(&fx, vec![Filter::Unconfirmed]);
    let digest = lane_digest(&f, &fx.content_by_id);
    assert_eq!((f.vector_list.len(), f.dense_list.len(), digest.as_str()), RECORDED_UNSCOPED);
}

/// The cross-port binary vector: a probe with the low 64 bits set, eight
/// stored engrams at Hamming distances 0, 1, 1, 2, 2, 3, 3, 4 from it (bits
/// cleared from the low word), keyed so the ties sort by id, and one float
/// payload that is skipped. Twin of Swift `scopedBinaryNearestIsBruteForce`.
#[test]
fn scoped_binary_nearest_is_brute_force() {
    let engram = |b0: u64| Engram { block0: b0, block1: 0, block2: 0, block3: 0 };
    let probe = engram(u64::MAX);
    let cleared: [(&str, u64); 8] = [("e", 0), ("d", 0b1), ("b", 0b10), ("h", 0b11), ("a", 0b101),
                                     ("g", 0b111), ("c", 0b1011), ("f", 0b1111)];
    let mut payloads: HashMap<String, VectorPayload> = cleared.iter()
        .map(|(id, bits)| (id.to_string(), VectorPayload::from_engram(&engram(u64::MAX ^ bits))))
        .collect();
    payloads.insert("z-float".into(), VectorPayload::from_f32(&[0.5, 0.5]));
    let got = scoped_binary_nearest(&probe, &payloads, "m", DenseMetric::Binary(BinaryMetric::Hamming), 5);
    assert_eq!(got.iter().map(|m| m.item_id.as_str()).collect::<Vec<_>>(), vec!["e", "b", "d", "a", "h"]);
    assert_eq!(got.iter().map(|m| m.distance).collect::<Vec<_>>(), vec![0, 1, 1, 2, 2]);

    let jaccard = scoped_binary_nearest(&probe, &payloads, "m", DenseMetric::Binary(BinaryMetric::Jaccard), 3);
    let mut truth: Vec<(String, f32)> = payloads.iter().filter_map(|(id, p)| {
        let e = p.as_engram().ok()?;
        Some((id.clone(), EngramLib::jaccard_similarities(&probe, &[e])[0] as f32))
    }).collect();
    truth.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then_with(|| a.0.cmp(&b.0)));
    assert_eq!(jaccard.iter().map(|m| m.item_id.clone()).collect::<Vec<_>>(),
               truth.iter().take(3).map(|(id, _)| id.clone()).collect::<Vec<_>>());
    assert_eq!(jaccard.iter().map(|m| m.score.map(|s| s as f32)).collect::<Vec<_>>(),
               truth.iter().take(3).map(|(_, s)| Some(*s)).collect::<Vec<_>>());
    assert!(scoped_binary_nearest(&probe, &payloads, "m", DenseMetric::Binary(BinaryMetric::Hamming), 0).is_empty());
}
