//! The balanced unionBest request shared by shaped and transcript recall.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
};
use genius_locus_kit::RerankDirective;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

/// The unsteered balanced composition shared by shaped and transcript recall.
/// It sits below the public tool layer, so a specialised operation can add a
/// typed rerank directive without building a second recipe.
pub(crate) fn balanced_union_best_request(
    query: &str,
    filter: Filter,
    limit: usize,
    frontier_k: Option<usize>,
    rerank_directive: Option<RerankDirective>,
    door: &str,
) -> GLKRecallRequest {
    let frame = RecallFrame {
        filter_chain: vec![filter], hydration_level: HydrationLevel::Full,
        limit: Some(limit), ordering: Ordering::ByEventTimeDesc, as_of: None, trace_limit: None,
    };
    GLKRecallRequest {
        frame, mode: GLKRecallMode::UnionBest, scoring: GLKRecallScoring::MatrixAware,
        limit, fallback: RecallFallbackPolicy::AllowDegraded, query_text: Some(query.to_string()), trace_limit: None,
        origin: genius_locus_kit::recall::RecallOrigin::Internal, recall_shape: None,
        // The door names the trace rows and the signal log file.
        door: Some(door.to_string()), composition: None,
        frontier_k, anomalous_filter: None, chest_diversity: None,
        sub_span_scoring: genius_locus_kit::recall::GLKSubSpanScoring::Off,
        rerank_directive,
    }
}
