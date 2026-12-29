//! The transcript-recall refusal taken when a backend read fails mid-recall.

use serde_json::Value;

use crate::v2::render::{refusal, V2OperationalRefusal, V2ResultMeta};

use super::TRANSCRIPT_RECALL_TOOL;

/// Swift's thrown-backend refusal (`unavailable(outcome: nil)`), taken when the backend recall, a room-name read or a withheld-count read fails.
pub(super) fn backend_unavailable(meta: &V2ResultMeta) -> Value {
    refusal(TRANSCRIPT_RECALL_TOOL, &V2OperationalRefusal {
        code: "rerank_unavailable".to_owned(),
        message: "Strict transcript reranking is unavailable for this request.".to_owned(),
        retryable: true,
        recovery: Some(serde_json::json!({"required_operation": TRANSCRIPT_RECALL_TOOL})),
    }, meta)
}
