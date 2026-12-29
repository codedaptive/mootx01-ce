// codechi:test rit
// GROUP H (dense fan-out): the dense lane's per-signal fan-out and N-way RRF
// consensus, with the planted providers those tests use.
// Past 150 lines: GROUP H's two tests and the two planted providers only they use.

use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::{attached_corpus, register_attached};

use super::support::{cap_frame, open_one, NOW};

// ---------------------------------------------------------------------------
// GROUP H — dense lane PER-SIGNAL fan-out + N-way RRF consensus (6b-core)
// ---------------------------------------------------------------------------
//
// The dense lane consumes Corpus::float_nearest_per_signal so every held
// distributional signal is an independent RRF voter alongside locus / BM25 /
// Hamming. These tests mirror the Swift DenseLanePerSignalFusionTests:
//   H-1  N=1 single provider (production default): dense lane runs and surfaces
//        a VectorDense source — the pre-6b single-float_nearest path, unchanged.
//   H-2  N>1 consensus: a two-provider corpus contributes both dense signals,
//        the fused hit records per-signal dense provenance for both model_ids,
//        and a strong-cross-signal-agreement drawer ranks at/above a
//        weak-agreement drawer.

use engram_lib::Engram;
use synapsekit::{EmbeddingProvider as DenseEmbeddingProvider, SynapseKitError as DenseSynapseKitError};

/// First-word-hash one-hot provider (384-d). Replaces the removed
/// `EmbeddingModelConfig::MiniLM { inference }` case.
///
/// First word determines the one-hot axis (FNV-1a hash mod 384), with
/// a small shared component v[0] += 0.5 that pulls all embeddings
/// slightly toward each other — preserving the original test's
/// "shared component toward the query" property.
struct FirstWordProvider;
impl DenseEmbeddingProvider for FirstWordProvider {
    fn model_id(&self) -> &str { "test-first-word-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, DenseSynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, DenseSynapseKitError> {
        let first = text.split_whitespace().next().unwrap_or("");
        let h = first.bytes().fold(14_695_981_039_346_656_037u64, |a, b| {
            (a ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
        });
        let mut v = vec![0.0_f32; 384];
        let axis = (h as usize) % 384;
        v[axis] = 1.0;
        v[0] += 0.5;
        Ok(v)
    }
}

/// Two-axis first-word provider (384-d). Replaces the removed
/// `EmbeddingModelConfig::MPNet { inference }` case.
///
/// If the first char of the first word has an ODD Unicode code point
/// (e.g. 'a' = 97), axis = 1. Even code points route to axis 300.
/// The consensus content ("alpha...") starts with 'a' (odd) → axis 1;
/// the single content ("zeta...") starts with 'z' (even) → axis 300.
/// The query "alpha..." also routes to axis 1, so only the consensus
/// doc aligns with the query under this provider.
struct TwoAxisProvider;
impl DenseEmbeddingProvider for TwoAxisProvider {
    fn model_id(&self) -> &str { "test-two-axis-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, DenseSynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, DenseSynapseKitError> {
        let first = text.split_whitespace().next().unwrap_or("");
        let lead_code = first.chars().next().map(|c| c as u32).unwrap_or(0);
        let mut v = vec![0.0_f32; 384];
        let axis = if lead_code % 2 == 1 { 1 } else { 300 };
        v[axis] = 1.0;
        Ok(v)
    }
}

fn minilm_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(FirstWordProvider) }
}

fn mpnet_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::Pretrained { provider: Box::new(TwoAxisProvider) }
}

fn corpus_with_models(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    models: Vec<EmbeddingModelConfig>,
) -> Arc<CorpusContentEngine> {
    attached_corpus(coord, h, models)
}

// H-1: single-provider (production default) dense lane runs and surfaces a
// VectorDense source — the pre-6b single-float_nearest path.
#[test]
fn h1_single_provider_dense_lane_runs_unchanged() {
    let (mut coord, h) = open_one();
    let content = "photosynthesis converts light into chemical energy in plants";
    let drawer = coord
        .capture(&h, cap_frame(content, "biology"), NOW)
        .expect("capture");

    let corpus = corpus_with_models(&coord, &h, vec![minilm_config()]);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(content);
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");

    // Dense lane produced hits → no dark marker (pre-6b semantics).
    assert!(
        result.dense_lane_status.is_none(),
        "single-provider dense lane that produced hits must carry None dense_lane_status; got {:?}",
        result.dense_lane_status
    );
    let dense_hit = result.hits.iter().find(|hh| hh.id == drawer.id)
        .expect("the indexed drawer must surface in unionBest recall");
    assert!(
        dense_hit.sources.contains(&RecallEvidencePath::VectorDense),
        "the dense-lane hit must carry VectorDense evidence; sources: {:?}",
        dense_hit.sources
    );
}

// H-2: two-provider consensus — both dense signals vote, the fused hit records
// per-signal provenance for both model_ids, and the strong-agreement drawer
// ranks at/above the weak-agreement drawer.
#[test]
fn h2_two_provider_dense_consensus_records_provenance_and_outranks() {
    let (mut coord, h) = open_one();
    // Single doc captured FIRST, consensus doc LAST so the locus lane
    // (byEventTimeDesc) and the dense consensus agree on ordering.
    let single_content = "zeta unrelated divergent wording only one signal aligns here";
    let consensus_content = "alpha consensus topic shared across both embedding signals";
    let single = coord
        .capture(&h, cap_frame(single_content, "room"), NOW)
        .expect("capture single");
    let consensus = coord
        .capture(&h, cap_frame(consensus_content, "room"), NOW + 1)
        .expect("capture consensus");

    let corpus = corpus_with_models(&coord, &h, vec![minilm_config(), mpnet_config()]);
    assert!(corpus.index_content(&consensus.id, NOW).expect("index consensus"), "the consensus drawer must index");
    assert!(corpus.index_content(&single.id, NOW).expect("index single"), "the single drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(consensus_content);
    let result = coord.recall_scored(&h, req, NOW + 2).expect("recall_scored");

    let consensus_hit = result.hits.iter().find(|hh| hh.id == consensus.id)
        .expect("consensus drawer must surface in the fused result");

    // Per-signal dense provenance: the consensus hit's explanation must name BOTH
    // registered dense providers (test-first-word-v1 and test-two-axis-v1) —
    // direct proof both held signals voted (the dense lane fanned out across
    // both). Same gate as the Swift twin, which names its own two providers.
    let consensus_expl = consensus_hit.explanation.join(" | ");
    assert!(
        consensus_expl.contains("vectorDense:test-first-word-v1"),
        "consensus hit explanation must record the first-word dense signal; got: {consensus_expl}"
    );
    assert!(
        consensus_expl.contains("vectorDense:test-two-axis-v1"),
        "consensus hit explanation must record the two-axis dense signal; got: {consensus_expl}"
    );
    assert!(
        consensus_hit.score.dense > 0.0,
        "consensus drawer must carry a positive dense cosine column; got {}",
        consensus_hit.score.dense
    );

    // Consensus property: the strong-agreement drawer ranks at/above the
    // weak-agreement drawer, with a fused final at least as large.
    if let (Some(c_idx), Some(s_idx)) = (
        result.hits.iter().position(|hh| hh.id == consensus.id),
        result.hits.iter().position(|hh| hh.id == single.id),
    ) {
        assert!(
            c_idx <= s_idx,
            "consensus drawer (rank {c_idx}) must rank at/above the weak-agreement drawer (rank {s_idx})"
        );
        let single_final = result.hits[s_idx].score.final_score;
        assert!(
            consensus_hit.score.final_score >= single_final,
            "consensus final {} must be >= weak-agreement final {}",
            consensus_hit.score.final_score, single_final
        );
    }
}
