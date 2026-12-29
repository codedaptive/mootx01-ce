use std::collections::BTreeMap;
use crate::setup::storage;

use corpus_kit::{
    default_keyword_tokens, recall, BundleStore, Chunk, CorpusContentEngine,
    EmbeddingModelConfig, FloatLaneOutcome, HybridRecallConfiguration, InvertedIndexStore,
};
use engram_lib::Engram;
use queuekit::HLC;
use synapsekit::engine::mih::MIHBandCount;
use synapsekit::{EmbeddingProvider, FloatMetric, SynapseKitError, VectorStore};
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;
const MODEL: &str = "maximum-limit-fixture";
const TEXTS: [&str; 3] = ["alpha", "beta", "gamma"];
const IDS: [&str; 3] = [
    "00000000-0000-4000-8000-000000000001",
    "00000000-0000-4000-8000-000000000002",
    "00000000-0000-4000-8000-000000000003",
];

// Only the encoder is controlled. The stored directions and expected rank/score
// literals match Swift; retrieval, aggregation, fusion and hydration are real.
struct FixtureProvider;
impl EmbeddingProvider for FixtureProvider {
    fn model_id(&self) -> &str { MODEL }
    fn model_version(&self) -> &str { "1.0" }
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        match text {
            "alpha" => Ok(Engram::new(0, 0, 0, 0)),
            "beta" => Ok(Engram::new(1, 0, 0, 0)),
            "gamma" => Ok(Engram::new(3, 0, 0, 0)),
            _ => Err(SynapseKitError::EmbeddingFailed(format!("unexpected fixture text: {text}"))),
        }
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        match text {
            "alpha" => Ok(vec![1.0, 0.0]),
            "beta" => Ok(vec![0.0, 1.0]),
            "gamma" => Ok(vec![-1.0, 0.0]),
            _ => Err(SynapseKitError::EmbeddingFailed(format!("unexpected fixture text: {text}"))),
        }
    }
}

fn engine(population: usize) -> CorpusContentEngine {
    let subject = CorpusContentEngine::standalone_on(storage(), vec![
        EmbeddingModelConfig::Pretrained { provider: Box::new(FixtureProvider) },
    ]).expect("open canonical engine");
    for text in &TEXTS[..population] {
        subject.ingest(text, text, NOW).expect("index canonical content");
    }
    subject
}

#[test]
fn hybrid_recall_maximum_limit_joins_mih_and_hydration() {
    for population in [0, 1, 3] {
        // Threshold one exercises real MIH with a small population; MAX keeps
        // the same request on the brute-force tier. Neither is a replacement index.
        for threshold in [1, u32::MAX] {
            let db = storage();
            db.open(&VectorStore::schema_declaration()).expect("vector schema");
            let vectors = VectorStore::new_with_threshold(db.clone(), None, threshold, MIHBandCount::M16);
            let bundles = BundleStore::open(db.clone()).expect("bundle store");
            let index = InvertedIndexStore::open_for_storage(&db).expect("inverted index");
            for offset in 0..population {
                let text = TEXTS[offset];
                let id = Uuid::parse_str(IDS[offset]).unwrap();
                let chunk = Chunk::new(id, text, 0, text.len(), text,
                    HLC { physical_time: 1_000, logical_count: 0, node_id: 1 }, BTreeMap::new());
                bundles.insert(&[chunk], NOW).expect("store chunk");
                index.index(&id.to_string(), &default_keyword_tokens(text)).expect("index text");
                vectors.add_vector(&id.to_string(), &FixtureProvider.embed(text).unwrap(), MODEL, "1.0", NOW)
                    .expect("store binary vector");
            }
            for limit in [0, 1, usize::MAX / 4 + 1, usize::MAX] {
                let hits = recall(&Engram::new(0, 0, 0, 0), "alpha", MODEL, limit,
                    &vectors, &index, &bundles, HybridRecallConfiguration::default()).expect("hybrid recall");
                let count = match limit { 0 => 0, 1 => population.min(1), _ => population };
                let ids: Vec<_> = hits.iter().map(|hit| hit.chunk.id.to_string()).collect();
                assert_eq!(ids, IDS[..count]);
                assert_eq!(hits.iter().map(|hit| hit.chunk.text.as_str()).collect::<Vec<_>>(), TEXTS[..count]);
                assert_eq!(hits.iter().map(|hit| hit.vector_score).collect::<Vec<_>>(),
                    [Some(0.0), Some(1.0), Some(2.0)][..count]);
                if count > 0 { assert!(hits[0].keyword_score.unwrap() > 0.0); }
            }
            db.close().expect("close storage");
        }
    }
}

#[test]
fn content_recall_maximum_limit_joins_canonical_index_and_vector_store() {
    for population in [0, 1, 3] {
        let subject = engine(population);
        for limit in [0, 1, usize::MAX / 4 + 1, usize::MAX] {
            let hits = subject.recall("alpha", limit).expect("canonical recall");
            let count = match limit { 0 => 0, 1 => population.min(1), _ => population };
            assert_eq!(hits.iter().map(|hit| hit.id.as_str()).collect::<Vec<_>>(), TEXTS[..count]);
        }
    }
}

#[test]
fn float_recall_maximum_limit_joins_canonical_index_and_float_store() {
    for population in [0, 1, 3] {
        let subject = engine(population);
        for limit in [1, usize::MAX / 4 + 1, usize::MAX] {
            let nearest = subject.float_nearest_per_signal("alpha", limit, FloatMetric::Cosine);
            let farthest = subject.float_farthest_per_signal("alpha", limit, FloatMetric::Cosine);
            assert_eq!(nearest.iter().map(|(model, _)| model.as_str()).collect::<Vec<_>>(), [MODEL]);
            assert_eq!(farthest.iter().map(|(model, _)| model.as_str()).collect::<Vec<_>>(), [MODEL]);
            let near = &nearest[0].1;
            let far = &farthest[0].1;
            if population == 0 {
                assert!(matches!(near, FloatLaneOutcome::UnavailableNoFloatRows));
                assert!(matches!(far, FloatLaneOutcome::UnavailableNoFloatRows));
            } else {
                let FloatLaneOutcome::Hits(near_hits) = near else { panic!("expected nearest hits: {near:?}"); };
                let FloatLaneOutcome::Hits(far_hits) = far else { panic!("expected farthest hits: {far:?}"); };
                let count = if limit == 1 { 1 } else { population };
                assert_eq!(near_hits.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), TEXTS[..count]);
                assert_eq!(far_hits.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
                    TEXTS[..population].iter().rev().take(count).copied().collect::<Vec<_>>());
                assert_eq!(near_hits.iter().map(|(_, score)| *score).collect::<Vec<_>>(), [1.0, 0.0, -1.0][..count]);
                assert_eq!(far_hits.iter().map(|(_, score)| *score).collect::<Vec<_>>(),
                    [1.0, 0.0, -1.0][..population].iter().rev().take(count).copied().collect::<Vec<_>>());
            }
        }
    }
}
