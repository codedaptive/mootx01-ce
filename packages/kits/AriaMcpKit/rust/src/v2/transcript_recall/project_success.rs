//! The public projection of a completed transcript recall, with the reply
//! shapes only it builds.

use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use serving_lib::JSONRPCError;
use crate::v2::codec::canonical_uuid;
use crate::v2::core_memory::V2FetchReference;
use crate::v2::fetch::fetch;
use crate::v2::render::{compact_text, success, V2ResultMeta};

use super::TRANSCRIPT_RECALL_TOOL;

#[derive(Serialize)]
struct TranscriptMatch {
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
struct StrictEvidence {
    status: &'static str,
    policy_version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    encoder_model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    encoder_model_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query_dimension: Option<usize>,
    fresh_head_candidates: usize,
    scored_head_candidates: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    classifier_profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    classifier_model_revision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pool: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    head: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spans: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rrf_k: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    serving_generation: Option<i64>,
    freshness_verified: bool,
}

#[derive(Serialize)]
struct TranscriptData {
    matches: Vec<TranscriptMatch>,
    strict_rerank: StrictEvidence,
}

/// Project a completed typed recipe outcome.  The public response only
/// includes references constructed from drawer UUIDs returned by the recipe.
pub fn project_success(
    rows: Vec<cognition_kit::PreciseMatch>,
    evidence: genius_locus_kit::cross_encoder_stage::StrictTranscriptEvidence,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    let mut matches = Vec::with_capacity(rows.len());
    for row in rows {
        let memory_id = Uuid::parse_str(&row.id).map_err(|_| {
            JSONRPCError::new(
                serving_lib::JSONRPCErrorCode::INTERNAL_ERROR,
                "Transcript recall returned a non-UUID drawer identifier.",
            )
        })?;
        matches.push(TranscriptMatch {
            memory_id: canonical_uuid(memory_id),
            room: row.room,
            excerpt: compact_text(&row.content),
            score: row.score,
            event_time: row.event_time.map(crate::result_composer::iso8601_flex),
            fetch: fetch(memory_id),
        });
    }
    let strict = StrictEvidence {
        status: if evidence.available { "applied" } else { "unavailable" },
        policy_version: "transcript_strict_v1",
        reason: evidence.reason,
        encoder_model_id: evidence.active_model_id,
        encoder_model_version: evidence.active_model_version,
        query_dimension: evidence.query_dimension,
        fresh_head_candidates: evidence.fresh_head_candidates,
        scored_head_candidates: evidence.scored_head_candidates,
        classifier_profile: evidence.classifier_profile_id,
        classifier_model_revision: evidence.classifier_model_revision,
        pool: evidence.validated_pool_limit,
        head: evidence.validated_head_limit,
        spans: evidence.validated_spans_limit,
        rrf_k: evidence.validated_rrf_k,
        serving_generation: evidence.serving_generation,
        freshness_verified: evidence.freshness_verified,
    };
    success(
        TRANSCRIPT_RECALL_TOOL,
        &TranscriptData { matches, strict_rerank: strict },
        meta,
        "transcript recall completed",
    )
    .map_err(|error| {
        JSONRPCError::new(
            serving_lib::JSONRPCErrorCode::INTERNAL_ERROR,
            error.to_string(),
        )
    })
}
