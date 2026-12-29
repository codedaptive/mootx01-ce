//! Session-hybrid recall, the `session_hybrid` preset's path through `run`.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallShape,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

use crate::error::{RecipeRunError, SubstrateError};
use crate::precise_recall::PreciseMatch;
use crate::room_resolution::span_hits_by_id;
use crate::session_hybrid_fusion;

use super::ShapedRecallOutput;

/// Session-hybrid recall: shaped GLK recall, then SessionHybridFusion's
/// temporal-window and speaker-aware boosts. Returns the same `ShapedRecallOutput`
/// as `run()`.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_session_hybrid(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    shape: Option<RecallShape>,
    filter: Filter,
    limit: usize,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<ShapedRecallOutput, RecipeRunError> {
    // Fetch max(3 × limit, 50) candidates so the boosts have a pool to reorder.
    let pool_size = (limit * 3).max(50);
    let frame = RecallFrame {
        filter_chain: vec![filter.clone()],
        hydration_level: HydrationLevel::Full,
        limit: Some(pool_size),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let request = GLKRecallRequest {
        frame,
        mode: GLKRecallMode::UnionBest,
        scoring: GLKRecallScoring::MatrixAware,
        limit: pool_size,
        fallback: RecallFallbackPolicy::AllowDegraded,
        query_text: Some(query.to_string()),
        trace_limit: None,
        origin: genius_locus_kit::recall::RecallOrigin::Internal,
        recall_shape: shape,
        // The door names the trace rows and the signal log file. Composition
        // stays None on an internal-origin request.
        door: Some("recall_shaped".to_string()),
        composition: None,
        frontier_k: None,
        // GENIUSLOCUSKIT_SPEC § 11.18 (anomalous-flag admission gate): internal recall — no anomalous-flag filter applied.
        anomalous_filter: None,
        chest_diversity: None,
        // Sub-span scoring is an additive cost this recipe does not request.
        // Callers name the switch explicitly.
        sub_span_scoring: genius_locus_kit::recall::GLKSubSpanScoring::Off,
        rerank_directive: None,
    };
    let result = coord
        .recall_scored(handle, request, now)
        .map_err(|e| SubstrateError::new("recall_session_hybrid", format!("{e:?}")))?;

    // Span hits by id, taken before the hits are consumed: the fusion below
    // works on drawers and carries no span hits.
    let span_hits = span_hits_by_id(&result.hits);
    // Keep hydrated drawers only. Fusion needs the body to decode provenance.
    let drawers: Vec<locus_kit::drawer::Drawer> = result
        .hits
        .into_iter()
        .filter_map(|hit| hit.drawer)
        .collect();

    let boosted = session_hybrid_fusion::boost(drawers, &filter, query, limit);

    let matches: Vec<PreciseMatch> = boosted
        .into_iter()
        .map(|(drawer, score)| {
            let (_wing, room) = node_names
                .get(&drawer.parent_node_id)
                .cloned()
                .unwrap_or_default();
            PreciseMatch {
                event_time: Some(drawer.event_time),
                span_hit: span_hits.get(&drawer.id).cloned(),
                id: drawer.id,
                room,
                content: drawer.content,
                score,
            }
        })
        .collect();

    Ok(ShapedRecallOutput {
        matches,
        applied_preset: "session_hybrid".to_string(),
        selected_signal_result: None,
        read_receipt: None,
    })
}
