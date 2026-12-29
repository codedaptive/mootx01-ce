//! The public projection of a completed similar-recall run.
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use serving_lib::JSONRPCError;
use crate::v2::codec::canonical_uuid;
use crate::v2::core_memory::V2FetchReference;
use crate::v2::fetch::fetch;
use crate::v2::render::{compact_text, success, V2ResultMeta};

use super::SIMILAR_RECALL_TOOL;

#[derive(Serialize)]
struct SimilarMatch {
    memory_id: String,
    room: String,
    excerpt: String,
    score: f64,
    /// When the memory's event happened; on every row the AI picks from,
    /// absent only when the recipe had no drawer.
    #[serde(skip_serializing_if = "Option::is_none")]
    event_time: Option<String>,
    fetch: V2FetchReference,
}

#[derive(Serialize)]
struct SimilarData {
    matches: Vec<SimilarMatch>,
}

/// Project a completed typed recipe outcome.  The public response only
/// includes references constructed from drawer UUIDs returned by the recipe.
pub fn project_success(
    rows: Vec<cognition_kit::PreciseMatch>,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    let mut matches = Vec::with_capacity(rows.len());
    for row in rows {
        let memory_id = Uuid::parse_str(&row.id).map_err(|_| {
            JSONRPCError::new(
                serving_lib::JSONRPCErrorCode::INTERNAL_ERROR,
                "Similar recall returned a non-UUID drawer identifier.",
            )
        })?;
        matches.push(SimilarMatch {
            memory_id: canonical_uuid(memory_id),
            room: row.room,
            excerpt: compact_text(&row.content),
            score: row.score,
            event_time: row.event_time.map(crate::result_composer::iso8601_flex),
            fetch: fetch(memory_id),
        });
    }
    success(
        SIMILAR_RECALL_TOOL,
        &SimilarData { matches },
        meta,
        "similar recall completed",
    )
    .map_err(|error| {
        JSONRPCError::new(
            serving_lib::JSONRPCErrorCode::INTERNAL_ERROR,
            error.to_string(),
        )
    })
}
