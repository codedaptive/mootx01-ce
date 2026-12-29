// Shared setup for the union-best fetch Hamming suites: the probe engram and
// its distance rows, the constant provider, the tag-recording pair scorer, the
// fixture estate and the kept-only recall request.
// Past 150 lines: this folder's one setup file: the probe, its provider and scorer, the fixture
// estate and the request.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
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

pub(super) const NOW: i64 = 1_700_000_000;
const QUERY: &str = "ledger reconciled";
/// limit 20 plans frontier_k = min(max(20 × 4, 64), 256) = 80, the Hamming cut.
pub(super) const FRONTIER_K: usize = 80;
const MODEL_ID: &str = "fetch-hamming-probe";

/// The query probe and every text's engram: a fixed mixed bit pattern (the
/// Swift twin's blocks are the same).
const PROBE: Engram = Engram {
    block0: 0xA5A5_5A5A_F0F0_0F0F, block1: 0x0123_4567_89AB_CDEF,
    block2: 0xFEDC_BA98_7654_3210, block3: 0x3C3C_C3C3_9696_6969,
};

/// `PROBE` with its first `distance` bits flipped (block 0's low bits first):
/// exactly `distance` from the probe.
fn at_distance(distance: usize) -> Engram {
    let mask = |block: usize| -> u64 {
        let n = distance.saturating_sub(64 * block).min(64);
        if n == 64 { u64::MAX } else { (1u64 << n) - 1 }
    };
    Engram {
        block0: PROBE.block0 ^ mask(0), block1: PROBE.block1 ^ mask(1),
        block2: PROBE.block2 ^ mask(2), block3: PROBE.block3 ^ mask(3),
    }
}

/// Every text embeds to `PROBE`; the float lane opts out (the dense lane dark).
struct ConstantProbeProvider;
impl EmbeddingProvider for ConstantProbeProvider {
    fn model_id(&self) -> &str { MODEL_ID }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(PROBE) }
    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, SynapseKitError> { Ok(Vec::new()) }
}

/// Records the drawer tag of every candidate the scorer is called for and
/// scores a span by an FNV-1a hash of its text (the Swift twin's logits).
pub(super) struct HammingPairScorer {
    pub(super) profile: CrossEncoderProfile,
    pub(super) tags: Arc<Mutex<Vec<String>>>,
}

impl PairScorer for HammingPairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "fixture" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        let tag = spans.iter().flat_map(|s| s.split(' ')).find(|w| w.starts_with("tag") && w.ends_with("zz"))
            .unwrap_or("untagged").to_string();
        self.tags.lock().unwrap().push(tag);
        Ok(spans.iter().map(|span| {
            let hash = span.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));
            (hash % 100_000) as f32 / 1_000.0 - 50.0
        }).collect())
    }
}

/// One fixture drawer: its `reconciled` count, `filler` count, room and
/// Hamming distance from the probe (`None`: no vector).
struct Row { reconciled: usize, filler: usize, room: &'static str, distance: Option<usize> }

/// The estate's rows in capture order (tag i is row i).
/// - 60 dropped rows at distances 1 to 60, each with `reconciled` once.
/// - `kept_matches` kept rows with `reconciled` 1 + j / 19 times and
///   1 + 7 × (j mod 19) fillers and no vector (the structural test's lexical
///   lane; the fixture has none).
/// - 100 kept rows at distances 61 to 160, one filler.
/// - 40 kept rows with no vector, one filler.
fn rows(kept_matches: usize) -> Vec<Row> {
    let mut rows: Vec<Row> = (0..60).map(|j| Row { reconciled: 1, filler: 0, room: "dropped", distance: Some(1 + j) }).collect();
    rows.extend((0..kept_matches).map(|j| Row { reconciled: 1 + j / 19, filler: 1 + 7 * (j % 19), room: "kept", distance: None }));
    rows.extend((0..100).map(|j| Row { reconciled: 0, filler: 1, room: "kept", distance: Some(61 + j) }));
    rows.extend((0..40).map(|_| Row { reconciled: 0, filler: 1, room: "kept", distance: None }));
    rows
}

pub(super) struct Fixture {
    pub(super) coord: EstateCoordinator,
    pub(super) handle: EstateHandle,
    pub(super) tags: HashMap<String, String>,
    pub(super) rooms: HashMap<String, &'static str>,
    pub(super) distances: HashMap<String, usize>,
}

/// A fresh estate of `rows(kept_matches)` with its corpus and vector store.
pub(super) fn open_estate(owner: &str, kept_matches: usize) -> Fixture {
    let storage = || -> Arc<dyn Storage> {
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
    };
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new(owner), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(ConstantProbeProvider) }]);
    let vectors = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    let (mut tags, mut rooms, mut distances) = (HashMap::new(), HashMap::new(), HashMap::new());
    for (i, row) in rows(kept_matches).iter().enumerate() {
        let mut words: Vec<String> = vec!["entry".into(), format!("tag{i}zz"), "ledger".into()];
        words.extend(std::iter::repeat_n("reconciled".to_string(), row.reconciled));
        words.extend(std::iter::repeat_n("filler".to_string(), row.filler));
        let content = words.join(" ");
        let frame = CaptureFrame::new(&content, CaptureChannel::Typed, row.room, LatticeAnchor::udc("000"),
                                      "recall-fetch-hamming", "test-model-v1");
        let drawer = coord.capture(&handle, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        if let Some(d) = row.distance {
            vectors.add_vector(&drawer.id, &at_distance(d), MODEL_ID, "1.0.0", NOW).expect("add_vector");
            distances.insert(drawer.id.clone(), d);
        }
        tags.insert(drawer.id.clone(), format!("tag{i}zz"));
        rooms.insert(drawer.id, row.room);
    }
    register_attached(&mut coord, &handle, corpus);
    coord.register_vector_store(&handle, vectors);
    Fixture { coord, handle, tags, rooms, distances }
}

/// The frame that excludes every `dropped` drawer.
fn kept_only() -> Vec<Filter> { vec![Filter::InRoom("kept".to_string())] }

pub(super) fn request(directive: Option<RerankDirective>) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(kept_only());
    frame.hydration_level = HydrationLevel::Full;
    let req = GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, 20,
                                    RecallFallbackPolicy::FailClosed, RecallOrigin::Internal).with_query_text(QUERY);
    match directive { Some(d) => req.with_rerank_directive(d), None => req }
}

pub(super) fn tag_of(tags: &HashMap<String, String>, id: &str) -> String {
    tags.get(id).cloned().unwrap_or_else(|| "untagged".to_string())
}
