//! Setup shared by the coaching tests: synthetic result envelopes and minimal
//! decoded requests.
use serde_json::{json, Value};

use crate::v2::core_memory::{V2FileMemoryRequest, V2MemorySearchRequest, V2SearchTarget};

/// Construct a minimal non-error v2 success result envelope.
pub(super) fn success_result(text: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": text }],
        "structuredContent": { "data": {}, "meta": {} },
        "isError": false
    })
}

/// Construct a v2 success result envelope with an empty "results" array.
pub(super) fn empty_results_result() -> Value {
    json!({
        "content": [{ "type": "text", "text": "no results" }],
        "structuredContent": { "data": { "results": [] }, "meta": {} },
        "isError": false
    })
}

/// Construct a v2 error result envelope (isError:true).
pub(super) fn error_result(msg: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": msg }],
        "structuredContent": { "error": { "code": "test", "message": msg } },
        "isError": true
    })
}

/// Build a minimal V2MemorySearchRequest with the given target and limit.
pub(super) fn search_request(target: V2SearchTarget) -> V2MemorySearchRequest {
    V2MemorySearchRequest {
        estate_id: None,
        target,
        limit: 10,
        filter: None,
        wing: None,
        media_type: None,
        explain: None,
        door: None,
        scoring: None,
        ordering: None,
        frontier_k: None,
        formula: None,
        formula_params: std::collections::HashMap::new(),
        answer: None,
    }
}

/// Build a minimal V2FileMemoryRequest with the given content.
pub(super) fn file_request(content: &str) -> V2FileMemoryRequest {
    V2FileMemoryRequest {
        estate_id: None,
        content: content.to_owned(),
        subject: "Test subject.".to_owned(),
        location: "default".to_owned(),
        wing: None,
        sensitivity: Some(crate::v2::core_memory::V2Sensitivity::Normal),
        exportability: Some(crate::v2::core_memory::V2Exportability::Private),
        kind: Some(crate::v2::core_memory::V2ContentKind::Prose),
        event_time: None,
        impatient: false,
    }
}
