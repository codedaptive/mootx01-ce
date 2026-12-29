// CROSS_ENCODER_ROUTE: Route 1, cross-encoder conversation routing, and its transform.

use corpus_kit::encoder::RerankDirective;

use crate::recall::GLKRecallRequest;

use super::{is_conversation_question, RecallRoute, CROSS_ENCODER_ROUTE_REASON};

/// Route 1 — cross-encoder conversation routing.
///
/// - Preference: `cross_encoder_routing` estate setting (a preferences-table row), absent = on.
/// - Predicate: `is_conversation_question` — the question carries a quoted
///   phrase, a speaker cue or a conversation reference.
/// - Transform: set `rerank_directive =
///   RerankDirective::apply(Some(CROSS_ENCODER_ROUTE_REASON))` — the
///   degradable directive, never the transcript operation's fail-closed
///   `strict_transcript`.
pub const CROSS_ENCODER_ROUTE: RecallRoute = RecallRoute {
    preference_key: "cross_encoder_routing",
    predicate: is_conversation_question,
    transform: apply_cross_encoder_rerank,
};

/// Route 1 transform: the request leaves carrying the degradable `apply`
/// directive, so the cross-encoder stage reranks the head when it can run and
/// otherwise reports its degrade reason and leaves the lane order standing.
///
/// Not `strict_transcript`: that directive fails closed (an empty strict pool
/// returns zero rows) and belongs to the `moot_memory_recall_transcript`
/// operation alone. A routed ordinary question — one that merely trips a cue
/// such as "meeting" — must never lose results to it.
fn apply_cross_encoder_rerank(request: GLKRecallRequest) -> GLKRecallRequest {
    request.with_rerank_directive(RerankDirective::apply(Some(CROSS_ENCODER_ROUTE_REASON)))
}
