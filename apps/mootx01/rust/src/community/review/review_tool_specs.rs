//! `review_tool_specs`: the six review tools' listings for
//! `CommunityDispatch::tool_specs`, with Swift's descriptions and schemas.

use serde_json::{json, Map, Value};

use crate::community::contract::{empty_schema, CommunityToolSpec};

/// The review tools in Swift's order, with its descriptions and schemas.
pub(crate) fn review_tool_specs() -> Vec<CommunityToolSpec> {
    let outcome_schema = json!({
        "type": "object",
        "properties": {"outcome": {"type": "string"}},
        "required": ["outcome"],
    });
    let string_fields = |fields: &[&str]| {
        let properties: Map<String, Value> =
            fields.iter().map(|field| (field.to_string(), json!({"type": "string"}))).collect();
        json!({
            "type": "object",
            "properties": properties,
            "required": fields,
            "additionalProperties": false,
        })
    };
    let spec = |verb: &str, description: &str, input_schema: Value, output_schema: Value| CommunityToolSpec {
        name: format!("moot_community_review_{verb}"),
        description: description.into(),
        input_schema,
        output_schema,
    };
    vec![
        spec(
            "dashboard",
            "Returns the current review dashboard showing all three review kinds (morning, endOfDay, weekly) with \
             their current status. Read-only — never mutates the estate.",
            empty_schema(),
            json!({
                "type": "object",
                "properties": {"modes": {"type": "array"}},
                "required": ["modes"],
            }),
        ),
        spec(
            "session",
            "Returns or generates the current review session for the given kind. Read-only on the estate — \
             persists only the session record to the sidecar. A session result carries skippedCount: the number \
             of records above the caller's unlock that the session hides, counted, never listed.",
            string_fields(&["kind"]),
            json!({
                "type": "object",
                "properties": {"outcome": {"type": "string"}, "skippedCount": {"type": "integer"}},
                "required": ["outcome"],
            }),
        ),
        spec(
            "apply",
            "Apply a review action. Exact actionID retry returns alreadyApplied (idempotent). Returns staleSession \
             if the estate changed since the session was generated.",
            string_fields(&["actionID", "sessionID"]),
            outcome_schema.clone(),
        ),
        spec(
            "reverse",
            "Reverse a previously applied review action. Refused if the action has not been applied or \
             reversalAvailable is false.",
            string_fields(&["actionID", "sessionID"]),
            outcome_schema.clone(),
        ),
        spec(
            "resolve_duplicate",
            "Resolve a duplicate group by applying a daemon-owned resolution choice. Idempotent for exact groupID + \
             choiceID retry. Resolves under the caller's unlock: the session lists only records within it, and a \
             record above it is skipped and counted, never tombstoned. Returns partiallyApplied with keptMemoryIDs \
             and skippedCount when some records were kept (once accepted, or a lineage sibling the estate would not \
             tombstone) or skipped (outside the caller's unlock, never named), refused (ever-accepted) when no older \
             record was tombstoned and one was once accepted, and refused (above-unlock) when every older record was \
             outside the caller's unlock when the resolution ran. Sessions are kept per caller unlock.",
            string_fields(&["groupID", "choiceID", "sessionID"]),
            outcome_schema.clone(),
        ),
        spec(
            "complete",
            "Complete a review session and return a durable completion receipt. The receipt.sessionID equals the \
             request sessionID. Durable across daemon restarts.",
            string_fields(&["sessionID"]),
            outcome_schema,
        ),
    ]
}

#[cfg(test)]
#[path = "review_tool_specs_tests.rs"]
mod tests;
