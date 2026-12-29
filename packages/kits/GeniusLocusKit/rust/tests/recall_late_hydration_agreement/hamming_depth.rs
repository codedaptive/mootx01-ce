// codechi:test rit
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring};
use locus_kit::drawer_id_mint::set_sequential_drawer_ids;
use locus_kit::filter::HydrationLevel;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::vector_store::VectorStore;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::attached_corpus::{attached_corpus, register_attached};

use super::support::{d, frame, labels, open, request, NOW};

fn storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
}

/// Every word and every query its own ridge; `embed` (the Hamming engram) is
/// zero for every text, so the Hamming lane ties every row.
struct ZeroEngram;
impl EmbeddingProvider for ZeroEngram {
    fn model_id(&self) -> &str { "minilm-v6" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let theta = text.split_whitespace().count() as f32 * 0.018;
        let mut v = vec![0.0_f32; 384];
        v[0] = theta.cos();
        v[1] = theta.sin();
        Ok(v)
    }
}

#[test]
// slow: the 80-row cross-port fixture must cross the shipping 64-row frontier so excluded alpha bodies sort ahead of admitted zeta bodies.
fn g_multi_lane_hamming_reads_frontier_k_deep() {
    set_sequential_drawer_ids(true);
    let (mut coord, h) = open();
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(ZeroEngram) }]);
    let vector_store = Arc::new(VectorStore::open(storage()).expect("VectorStore::open"));
    let mut ids = Vec::new();
    // Rows past the frontier (64) sort first by body; the lane must never
    // read them.
    for i in 0..80usize {
        let content = if i < 64 { format!("zeta {i}") } else { format!("alpha {i}") };
        let drawer = coord.capture(&h, frame(&content, "depth-room"), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        let engram = corpus.embed(&content).expect("embed");
        vector_store.add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW).expect("add_vector");
        ids.push(drawer.id);
    }
    set_sequential_drawer_ids(false);
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    let mut want = vec!["d0".to_string(), "d1".to_string()];
    want.extend(d(10..=17));
    let mut now = NOW + 1000;
    for mode in [GLKRecallMode::CorpusOnly, GLKRecallMode::Hybrid] {
        let result = coord.recall_scored(&h,
            request(mode, GLKRecallScoring::Raw, HydrationLevel::Full, 10, "queryword"), now).expect("recall");
        now += 100_000;
        assert_eq!(labels(&result, &ids), want, "{mode:?}");
    }
}
