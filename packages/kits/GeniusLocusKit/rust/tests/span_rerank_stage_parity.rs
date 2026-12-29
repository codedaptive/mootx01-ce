// codechi:test rit
//! The span rerank stage inside the UnionBest lane (Encoder Rerank Program,
//! contract sheet §8) on a 200-drawer in-memory estate with a corpus. Mirrors
//! Swift SpanRerankStageTests.swift:
//!
//!   (a) `no_encoder` == today's `no_vector` order (the order before any encoder
//!       existed) while an encoder is registered whose stage WOULD reorder the
//!       head. Failure mode: the stage leaks into the ablation (no_encoder then
//!       equals the balanced order instead).
//!   (b) balanced runs the stage: the drawer the fake encoder scores rises to
//!       the top, carries its span bounds on the hit, and its `score:` explain
//!       line carries the `span:<index>:<cosine>` token. `no_vector` with an
//!       encoder registered runs the stage too (it only names the default
//!       vector budget), so it equals balanced.
//!   (c) the default fusion (None shape) equals `no_vector` before any encoder.
//!   (d) an encoder failure leaves the lexical order standing and names the
//!       stage on degraded_stages.

use std::collections::HashMap;
use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, RecallFallbackPolicy,
    RecallOrigin, RecallShape,
};
use genius_locus_kit::span_rerank::{
    SpanRerankEncoding, SpanRerankError, SpanRerankHit, SpanRerankVector, SpanVectorReading,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000;

/// A query encoder that returns a fixed unit vector (dim 4) so the stage's
/// cosines are decided entirely by the fake span rows below.
struct FixedEncoder;
impl SpanRerankEncoding for FixedEncoder {
    fn model_id(&self) -> &str { "minilm-l6-v2-w60" }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> { Ok(vec![1.0, 0.0, 0.0, 0.0]) }
}

struct ThrowingEncoder;
impl SpanRerankEncoding for ThrowingEncoder {
    fn model_id(&self) -> &str { "minilm-l6-v2-w60" }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> {
        Err(SpanRerankError("model unavailable".to_string()))
    }
}

/// Span rows for exactly one drawer: one span whose cosine against the fixed
/// query is 100 × 0.005 = 0.5. Every other drawer has no rows.
struct OneDrawerRows {
    item_id: String,
}
impl SpanVectorReading for OneDrawerRows {
    fn span_vectors(
        &self,
        item_ids: &[String],
        _model_id: &str,
    ) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError> {
        let mut out = HashMap::new();
        if item_ids.contains(&self.item_id) {
            out.insert(
                self.item_id.clone(),
                vec![SpanRerankVector { index: 2, int8: vec![100, 0, 0, 0], scale: 0.005, start_word: 60, end_word: 120, content_version: String::new() }],
            );
        }
        Ok(out)
    }
}

/// 200 drawers. Every fourth drawer carries the query terms (`ledger`,
/// `reconciled`, `clerk`) at differing document lengths so BM25 returns 50
/// candidates with distinct scores; the rest are lexical noise. A term that
/// appears in EVERY document has an IDF that quantises to a zero impact and
/// produces no BM25 hit at all, so the query terms must stay rare.
pub(crate) fn open_estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    for i in 0..200usize {
        let padding: Vec<String> = (0..(i % 9 + 1)).map(|p| format!("filler{}", p + i)).collect();
        let content = if i % 4 == 0 {
            format!("ledger note {i} {} reconciled by clerk {}", padding.join(" "), i % 13)
        } else {
            format!("invoice archive {i} {} filed by assistant {}", padding.join(" "), i % 11)
        };
        let frame = CaptureFrame::new(
            &content, CaptureChannel::Typed, "span-stage-tests", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1",
        );
        let drawer = coord.capture(&h, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer {} must index", drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h)
}

fn request(shape: Option<RecallShape>) -> GLKRecallRequest {
    let mut req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        20,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_query_text("ledger reconciled clerk");
    if let Some(s) = shape {
        req = req.with_recall_shape(s);
    }
    req
}

fn ids(r: &GLKRecallResult) -> Vec<String> {
    r.hits.iter().map(|h| h.id.clone()).collect()
}

#[test]
// slow: all encoder states are compared on the shared 200-row golden-input estate with score, order, and log assertions.
fn no_encoder_skips_the_column_and_the_column_is_scored_logged_and_fused_into_nothing() {
    let (mut coord, h) = open_estate();

    let before = coord.recall_scored(&h, request(RecallShape::preset("no_encoder")), NOW + 1000).expect("before");
    assert!(before.hits.len() >= 20, "got {}", before.hits.len());
    // A lexical candidate that is NOT the BM25 leader, so the column has a
    // row the keywords did not put first.
    let candidate = before.hits[1..].iter().find(|hit| {
        hit.sources.contains(&genius_locus_kit::recall::RecallEvidencePath::CorpusBm25)
            && before.lane_ranks.get(&hit.id).and_then(|m| m.get("bm25")).is_some_and(|r| *r > 1 && *r <= 30)
    }).expect("a lexical candidate inside the head");
    let target = candidate.id.clone();
    let bm25_rank = before.lane_ranks.get(&target).and_then(|m| m.get("bm25")).copied().expect("bm25 rank");
    assert!(before.hits.iter().all(|hit| hit.span_hit.is_none()));
    // (c) with no encoder registered, no_encoder, no_vector and the None shape
    // are one order: the vector column is out by default.
    let no_vector_before = coord.recall_scored(&h, request(RecallShape::preset("no_vector")), NOW + 1000).expect("nv before");
    let default_before = coord.recall_scored(&h, request(None), NOW + 1000).expect("default before");
    assert_eq!(ids(&no_vector_before), ids(&before));
    assert_eq!(ids(&default_before), ids(&before));

    assert!(!coord.is_span_rerank_registered(&h), "is_span_rerank_registered must be false before register_span_rerank");
    coord.register_span_rerank(&h, Arc::new(FixedEncoder), Arc::new(OneDrawerRows { item_id: target.clone() }), 30);
    assert!(coord.is_span_rerank_registered(&h), "is_span_rerank_registered must be true after register_span_rerank");

    #[cfg(feature = "developer")]
    // Keep the log available for assertions; the guard attempts cleanup on drop, including unwinding.
    let scratch = crate::scratch::ScratchDir::new("span-column");
    #[cfg(feature = "developer")]
    let log_path = scratch.join("span-column.jsonl");
    #[cfg(feature = "developer")]
    coord.configure_signal_log(&h, Some(log_path.to_string_lossy().into_owned()), None);
    let balanced = coord.recall_scored(&h, request(None), NOW + 1001).expect("balanced");
    #[cfg(feature = "developer")]
    coord.configure_signal_log(&h, None, None);
    let no_encoder = coord.recall_scored(&h, request(RecallShape::preset("no_encoder")), NOW + 1002).expect("no_encoder");
    let no_vector = coord.recall_scored(&h, request(RecallShape::preset("no_vector")), NOW + 1003).expect("no_vector");

    // (a) the ablation skips the column: identical to the order before the
    // encoder existed, no span on any hit, no stage named.
    assert_eq!(ids(&no_encoder), ids(&before));
    assert!(no_encoder.hits.iter().all(|hit| hit.span_hit.is_none()));
    assert!(!no_encoder.degraded_stages.iter().any(|s| s == "spanRerank"));
    assert_eq!(ids(&no_vector), ids(&balanced));

    // (b) the column is atomic and `weighted` reads it through its own budget
    // slice: the one scored row (span 1.0 after normalisation, every other row
    // 0) rises and the returned set is the same. The unscored rows may
    // reorder among themselves (the span slice joins the budget, so the other
    // columns' redistribution factor changes against the fixed agreement bonus
    // and the MMR similarity term). Twin of Swift (b).
    let before_ids = ids(&before);
    let balanced_ids = ids(&balanced);
    let was_at = before_ids.iter().position(|id| *id == target).expect("target before");
    let now_at = balanced_ids.iter().position(|id| *id == target).expect("target after");
    assert!(now_at < was_at, "the scored row rises: was {was_at}, now {now_at}");
    let set = |v: &Vec<String>| v.iter().cloned().collect::<std::collections::HashSet<_>>();
    assert_eq!(set(&before_ids), set(&balanced_ids), "the returned set is unchanged");
    let scored = balanced.hits.iter().find(|hit| hit.id == target).expect("the target is returned");
    assert_eq!(
        scored.span_hit,
        Some(SpanRerankHit { item_id: target.clone(), best_span_index: 2, best_span_start: 60, best_span_end: 120, cosine: 0.5, bm25_rank: bm25_rank as usize, content_version: String::new() })
    );
    assert!((scored.score.span - 0.5).abs() < 1e-6);
    let score_line = scored.explanation.iter().find(|l| l.starts_with("score: ")).expect("score line");
    assert!(score_line.contains(" span:2:0.500"), "got {score_line}");
    assert!(balanced.hits.iter().filter(|hit| hit.id != target).all(|hit| hit.span_hit.is_none()));
    // The signal log carries the raw cosine for the scored row and null for
    // every other row, with the row's span rank 1 (developer builds).
    #[cfg(feature = "developer")]
    {
        let text = std::fs::read_to_string(&log_path).expect("log written");
        let mut saw_target = false;
        for line in text.lines().filter(|l| !l.starts_with("{\"kind\":")) {
            let object: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("bad line {line}: {e}"));
            if object["id"] == target.as_str() {
                saw_target = true;
                assert!((object["span"].as_f64().expect("span number") - 0.5).abs() < 1e-6, "got {}", object["span"]);
                assert_eq!(object["ranks"]["span"], 1);
            } else {
                assert!(object["span"].is_null(), "unscored rows read null, never 0: {line}");
            }
        }
        assert!(saw_target);
    }
}

#[test]
// slow: the shared 200-row golden-input estate preserves the incoming recall order tested under encoder failure.
fn encoder_failure_leaves_the_column_unscored_the_order_standing_and_names_the_stage() {
    let (mut coord, h) = open_estate();
    let before = coord.recall_scored(&h, request(None), NOW + 2000).expect("before");
    coord.register_span_rerank(&h, Arc::new(ThrowingEncoder), Arc::new(OneDrawerRows { item_id: "none".to_string() }), 30);
    let after = coord.recall_scored(&h, request(None), NOW + 2001).expect("after");
    assert_eq!(ids(&after), ids(&before));
    assert!(after.degraded_stages.iter().any(|s| s == "spanRerank"), "got {:?}", after.degraded_stages);
}
