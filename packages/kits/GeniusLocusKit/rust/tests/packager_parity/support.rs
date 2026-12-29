// Shared setup for packager_parity: the fixture hit shape and the builders
// that turn fixture hits into a GLKRecallResult.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, RecallEvidencePath, RecallFallbackPolicy,
    RecallHit, RecallOrigin, RecallPlan, RecallScoreVector, RecallWeights,
};
use genius_locus_kit::span_rerank::SpanRerankHit;
use locus_kit::drawer::Drawer;
use locus_kit::filter::RecallFrame;

#[derive(serde::Deserialize)]
pub(super) struct HitFixture {
    pub(super) id: String,
    pub(super) final_score: f32,
    /// Cosine of the best span under the active encoder (span rerank evidence).
    /// Null when the stage did not score this hit.
    pub(super) span_cosine: Option<f32>,
    /// 1-based rank of this hit in the lexical head the span stage read.
    /// Null when the stage did not score this hit.
    pub(super) lexical_rank: Option<usize>,
    pub(super) drawer_content: Option<String>,
}

// ---------------------------------------------------------------------------
// Helpers that mirror GLKResultsPackagerTests.swift fixture helpers
// ---------------------------------------------------------------------------

/// Minimal GLKRecallRequest for fixture use (same defaults as Swift).
fn fixture_request() -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        genius_locus_kit::recall::GLKRecallScoring::Raw,
        20,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
}

/// Minimal RecallPlan for fixture use.
fn fixture_plan() -> RecallPlan {
    RecallPlan {
        effective_mode: GLKRecallMode::LocusOnly,
        frontier_k: 64,
        weights: RecallWeights::UNIFORM,
    }
}

/// Build a RecallHit from fixture values.
///
/// Attaches a SpanRerankHit when span_cosine and lexical_rank are both
/// present (bestSpanIndex/Start/End are zeroed; the packager reads only
/// cosine and bm25_rank). score.dense stays 0 — the packager's m3 now reads
/// span cosines, not the dense-lane score column. union_profile is left None
/// for the same reason (m2 now reads the span order, not signal_agreement).
pub(super) fn make_hit(hf: &HitFixture) -> RecallHit {
    let drawer = hf.drawer_content.as_deref().map(|content| {
        Drawer::new(&hf.id, content, "test-wing-id", "packager-parity-test", 0, "test-model-v1")
    });
    let span_hit = match (hf.span_cosine, hf.lexical_rank) {
        (Some(cosine), Some(bm25_rank)) => Some(SpanRerankHit {
            item_id: hf.id.clone(),
            best_span_index: 0,
            best_span_start: 0,
            best_span_end: 0,
            cosine,
            bm25_rank,
            content_version: String::new(),
        }),
        _ => None,
    };
    RecallHit {
        id: hf.id.clone(),
        drawer,
        sources: vec![RecallEvidencePath::LocusBitmap],
        score: RecallScoreVector {
            locus: hf.final_score,
            bm25: 0.0,
            vector: 0.0,
            field_fit: 0.0,
            co_occurrence: 0.0,
            temporal: 0.0,
            graph: 0.0,
            preference: 0.0,
            redundancy_penalty: 0.0,
            final_score: hf.final_score,
            dense: 0.0,
            span: f32::NAN,
            cross: f32::NAN,
        },
        explanation: vec![],
        span_hit,
    }
}

/// Build a GLKRecallResult from fixture hits.
///
/// union_profile is None: m2 now reads the span order, not signal_agreement.
pub(super) fn make_result(hits: Vec<RecallHit>) -> GLKRecallResult {
    GLKRecallResult {
        request: fixture_request(),
        plan: fixture_plan(),
        union_profile: None,
        hits,
        withheld_by_sensitivity: 0,
        dense_lane_status: None,
        degraded_stages: vec![],
        lane_ranks: std::collections::HashMap::new(),
        query_lattice_anchor: None,
        cross_encoder: None,
        route: None,
    }
}
