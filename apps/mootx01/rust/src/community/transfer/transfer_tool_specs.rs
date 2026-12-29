//! `transfer_tool_specs`: the nine transfer tools' listings for
//! `CommunityDispatch::tool_specs`, with Swift's descriptions and schemas
//! (`CommunityContractDispatch.transferTools`).

use serde_json::{json, Map, Value};

use crate::community::contract::{empty_schema, CommunityToolSpec};

/// The transfer tools in Swift's order (import source, plan, execute; export
/// destination, scopes, plan, execute; job status, cancel).
pub fn transfer_tool_specs() -> Vec<CommunityToolSpec> {
    let outcome_schema = json!({
        "type": "object",
        "properties": {"outcome": {"type": "string"}},
        "required": ["outcome"],
    });
    let scopes_schema = json!({
        "type": "object",
        "properties": {"scopes": {"type": "array"}},
        "required": ["scopes"],
    });
    [
        (
            "import_source",
            "Validate an import source file bookmark and detect its transfer format. Read-only. Returns \
             selected{format} or denied{reason}.",
            string_fields(&["bookmark", "displayName"]),
        ),
        (
            "import_plan",
            "Plan an import without mutating the estate. Classifies records as recognized, duplicate, or invalid. \
             Returns planned{plan} or failed{reason}.",
            string_fields(&["bookmark"]),
        ),
        (
            "import_execute",
            "Execute an import job bound to a prior plan token. Exact planToken retry returns the existing jobID \
             (idempotent). Returns submitted{jobID}, denied{reason}, or failed{reason}.",
            string_fields(&["planToken"]),
        ),
        (
            "export_destination",
            "Validate an export destination bookmark. Returns selected or denied{reason}.",
            string_fields(&["bookmark", "fileName"]),
        ),
        (
            "export_scopes",
            "Return available export scopes with real candidate counts from the current estate. Read-only.",
            empty_schema(),
        ),
        (
            "export_plan",
            "Plan an export without writing the final output file. Read-only — zero estate mutation. Returns \
             planned{plan} or failed{reason}.",
            string_fields(&["bookmark", "fileName", "scopeToken"]),
        ),
        (
            "export_execute",
            "Execute an export job bound to a prior plan token. Exact planToken retry returns the existing jobID \
             (idempotent). Returns submitted{jobID}, denied{reason}, or failed{reason}.",
            string_fields(&["planToken"]),
        ),
        (
            "job_status",
            "Return the current state of a transfer job. jobID echo invariant: the jobID in the response equals \
             the jobID in the request. States survive coordinator restarts.",
            string_fields(&["jobID"]),
        ),
        (
            "job_cancel",
            "Cancel a transfer job. Returns cancelled{stage}, notFound, alreadyComplete, or failed{reason}.",
            string_fields(&["jobID"]),
        ),
    ]
    .into_iter()
    .map(|(verb, description, input_schema)| CommunityToolSpec {
        output_schema: if verb == "export_scopes" { scopes_schema.clone() } else { outcome_schema.clone() },
        name: format!("moot_community_transfer_{verb}"),
        description: description.into(),
        input_schema,
    })
    .collect()
}

/// An object schema whose `fields`, all strings, are all required and the
/// only ones allowed.
fn string_fields(fields: &[&str]) -> Value {
    let properties: Map<String, Value> =
        fields.iter().map(|field| (field.to_string(), json!({"type": "string"}))).collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": fields,
        "additionalProperties": false,
    })
}

#[cfg(test)]
#[path = "transfer_tool_specs_tests.rs"]
mod tests;
