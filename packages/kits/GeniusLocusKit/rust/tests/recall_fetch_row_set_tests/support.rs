// Shared setup for recall_fetch_row_set_tests: the query, the Lane A probe
// and its distance helper, the constant-probe provider, the fixture rows and
// tunnels, the estate builder, the request, and the tag and graph readers.
// Past 150 lines: this folder's one setup file: the probe, its provider, the fixture rows and the
// estate builder.

use std::collections::HashMap;
use std::sync::Arc;

use corpus_kit::encoder::RerankDirective;
use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use substrate_ml::distillation_pipeline::DistillationPipeline;
use synapsekit::vector_store::VectorStore;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_000;
/// One entity (`Reconciled`, a capitalised word after the first), so the
/// structural fingerprint is not zero and Lane B runs.
const QUERY: &str = "ledger Reconciled";
const MODEL_ID: &str = "fetch-row-set-probe";

/// The Lane A probe and every text's engram (the Swift twin's blocks are the same).
const PROBE: Engram = Engram {
    block0: 0xA5A5_5A5A_F0F0_0F0F, block1: 0x0123_4567_89AB_CDEF,
    block2: 0xFEDC_BA98_7654_3210, block3: 0x3C3C_C3C3_9696_6969,
};

/// `probe` with its first `distance` bits flipped (block 0's low bits first):
/// exactly `distance` from it.
fn at_distance(probe: Engram, distance: usize) -> Engram {
    let mask = |block: usize| -> u64 {
        let n = distance.saturating_sub(64 * block).min(64);
        if n == 64 { u64::MAX } else { (1u64 << n) - 1 }
    };
    Engram {
        block0: probe.block0 ^ mask(0), block1: probe.block1 ^ mask(1),
        block2: probe.block2 ^ mask(2), block3: probe.block3 ^ mask(3),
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

/// One fixture drawer: its `Reconciled` count, room, Lane A and Lane B
/// distances (`None`: no vector in that lane).
#[derive(Clone, Copy)]
pub(super) struct Row { reconciled: usize, room: &'static str, lane_a: Option<usize>, lane_b: Option<usize> }

pub(super) const fn row(reconciled: usize, room: &'static str, lane_a: Option<usize>, lane_b: Option<usize>) -> Row {
    Row { reconciled, room, lane_a, lane_b }
}

/// The shared fixture's rows in capture order (tag i is row i, event time NOW + i).
pub(super) const FIXTURE_ROWS: [Row; 13] = [
    row(3, "kept", None, None),         // 0: lexical, the tunnel anchor
    row(2, "kept", None, None),         // 1: lexical
    row(1, "kept", Some(70), None),     // 2: lexical and Lane A
    row(4, "dropped", None, None),      // 3: excluded lexical
    row(0, "dropped", Some(5), None),   // 4: excluded Lane A
    row(0, "kept", Some(20), Some(8)),  // 5: both lanes, Lane B nearer (8)
    row(0, "kept", Some(12), Some(50)), // 6: both lanes, Lane A nearer (12)
    row(0, "kept", Some(30), None),     // 7: Lane A
    row(0, "kept", None, Some(16)),     // 8: Lane B
    row(0, "dropped", None, Some(3)),   // 9: excluded Lane B
    row(0, "dropped", None, None),      // 10: excluded graph neighbour
    row(0, "kept", None, None),         // 11: admitted graph neighbour, older
    row(0, "kept", None, None),         // 12: admitted graph neighbour, newer
];
/// Tunnels in filed order: the excluded neighbour first, then the older
/// admitted one, then the newer.
pub(super) const FIXTURE_TUNNELS: [(usize, usize); 3] = [(0, 10), (0, 11), (0, 12)];

pub(super) struct Fixture {
    pub(super) coord: EstateCoordinator,
    pub(super) handle: EstateHandle,
    pub(super) ids: Vec<String>,
    pub(super) tags: HashMap<String, String>,
}

/// A fresh estate of `rows` and `tunnels` with its corpus and vector store.
pub(super) fn open_estate(owner: &str, rows: &[Row], tunnels: &[(usize, usize)]) -> Fixture {
    let storage = || -> Arc<dyn Storage> {
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
    };
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new(owner), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(ConstantProbeProvider) }]);
    let vectors = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    let fingerprint = DistillationPipeline::query_fingerprint(QUERY, DistillationPipeline::default_extractor);
    assert_ne!(fingerprint, Engram::ZERO, "the query names an entity, so Lane B runs");
    let (mut ids, mut tags) = (Vec::new(), HashMap::new());
    for (i, row) in rows.iter().enumerate() {
        let mut words: Vec<String> = vec!["entry".into(), format!("tag{i}zz")];
        words.extend(std::iter::repeat_n("Reconciled".to_string(), row.reconciled));
        let content = words.join(" ");
        let frame = CaptureFrame::new(&content, CaptureChannel::Typed, row.room, LatticeAnchor::udc("000"),
                                      "recall-fetch-row-set", "test-model-v1");
        let drawer = coord.capture(&handle, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        if let Some(d) = row.lane_a {
            vectors.add_vector(&drawer.id, &at_distance(PROBE, d), MODEL_ID, "1.0.0", NOW).expect("lane A");
        }
        if let Some(d) = row.lane_b {
            vectors.add_vector(&drawer.id, &at_distance(fingerprint, d), DISTILLATION_LANE_MODEL_ID, "1", NOW)
                .expect("lane B");
        }
        tags.insert(drawer.id.clone(), format!("tag{i}zz"));
        ids.push(drawer.id);
    }
    {
        let estate = coord.estate_for(&handle).expect("estate");
        for (k, (source, target)) in tunnels.iter().enumerate() {
            let mut frame = TunnelCaptureFrame::new(rows[*source].room, rows[*source].room, rows[*target].room,
                                                    rows[*target].room, format!("row-set-link-{k}"), "recall-fetch-row-set");
            frame.source_drawer_id = Some(ids[*source].clone());
            frame.target_drawer_id = Some(ids[*target].clone());
            estate.capture_tunnel(frame, NOW + 100 + k as i64).expect("capture tunnel");
        }
    }
    register_attached(&mut coord, &handle, corpus);
    coord.register_vector_store(&handle, vectors);
    Fixture { coord, handle, ids, tags }
}

pub(super) fn request(directive: Option<RerankDirective>) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(vec![Filter::InRoom("kept".to_string())]);
    frame.hydration_level = HydrationLevel::Full;
    let req = GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, 20,
                                    RecallFallbackPolicy::FailClosed, RecallOrigin::Internal).with_query_text(QUERY);
    match directive { Some(d) => req.with_rerank_directive(d), None => req }
}

pub(super) fn tag_of(tags: &HashMap<String, String>, id: &str) -> String {
    tags.get(id).cloned().unwrap_or_else(|| "untagged".to_string())
}

/// The graph lane's ids in rank order.
pub(super) fn graph_order(map: &HashMap<String, (usize, f32)>) -> Vec<String> {
    let mut ranked: Vec<(&String, usize)> = map.iter().map(|(id, (r, _))| (id, *r)).collect();
    ranked.sort_by_key(|(_, r)| *r);
    ranked.into_iter().map(|(id, _)| id.clone()).collect()
}
