// codechi:test zut
use super::transfer_tool_specs;
use serde_json::json;

#[test]
fn names_and_descriptions_match_swift_in_order() {
    let actual: Vec<_> = transfer_tool_specs().into_iter().map(|s| (s.name, s.description)).collect();
    let expected = [
        ("moot_community_transfer_import_source", "Validate an import source file bookmark and detect its transfer format. Read-only. Returns selected{format} or denied{reason}."),
        ("moot_community_transfer_import_plan", "Plan an import without mutating the estate. Classifies records as recognized, duplicate, or invalid. Returns planned{plan} or failed{reason}."),
        ("moot_community_transfer_import_execute", "Execute an import job bound to a prior plan token. Exact planToken retry returns the existing jobID (idempotent). Returns submitted{jobID}, denied{reason}, or failed{reason}."),
        ("moot_community_transfer_export_destination", "Validate an export destination bookmark. Returns selected or denied{reason}."),
        ("moot_community_transfer_export_scopes", "Return available export scopes with real candidate counts from the current estate. Read-only."),
        ("moot_community_transfer_export_plan", "Plan an export without writing the final output file. Read-only — zero estate mutation. Returns planned{plan} or failed{reason}."),
        ("moot_community_transfer_export_execute", "Execute an export job bound to a prior plan token. Exact planToken retry returns the existing jobID (idempotent). Returns submitted{jobID}, denied{reason}, or failed{reason}."),
        ("moot_community_transfer_job_status", "Return the current state of a transfer job. jobID echo invariant: the jobID in the response equals the jobID in the request. States survive coordinator restarts."),
        ("moot_community_transfer_job_cancel", "Cancel a transfer job. Returns cancelled{stage}, notFound, alreadyComplete, or failed{reason}."),
    ];
    assert_eq!(actual, expected.into_iter().map(|(n,d)| (n.to_owned(), d.to_owned())).collect::<Vec<_>>());
}

#[test]
fn input_schemas_match_swift() {
    let actual: Vec<_> = transfer_tool_specs().into_iter().map(|s| s.input_schema).collect();
    assert_eq!(actual, vec![
        json!({"type":"object","properties":{"bookmark":{"type":"string"},"displayName":{"type":"string"}},"required":["bookmark","displayName"],"additionalProperties":false}),
        json!({"type":"object","properties":{"bookmark":{"type":"string"}},"required":["bookmark"],"additionalProperties":false}),
        json!({"type":"object","properties":{"planToken":{"type":"string"}},"required":["planToken"],"additionalProperties":false}),
        json!({"type":"object","properties":{"bookmark":{"type":"string"},"fileName":{"type":"string"}},"required":["bookmark","fileName"],"additionalProperties":false}),
        json!({"type":"object","properties":{},"additionalProperties":false}),
        json!({"type":"object","properties":{"bookmark":{"type":"string"},"fileName":{"type":"string"},"scopeToken":{"type":"string"}},"required":["bookmark","fileName","scopeToken"],"additionalProperties":false}),
        json!({"type":"object","properties":{"planToken":{"type":"string"}},"required":["planToken"],"additionalProperties":false}),
        json!({"type":"object","properties":{"jobID":{"type":"string"}},"required":["jobID"],"additionalProperties":false}),
        json!({"type":"object","properties":{"jobID":{"type":"string"}},"required":["jobID"],"additionalProperties":false}),
    ]);
}

#[test]
fn output_schemas_match_swift() {
    let actual: Vec<_> = transfer_tool_specs().into_iter().map(|s| s.output_schema).collect();
    let outcome = json!({"type":"object","properties":{"outcome":{"type":"string"}},"required":["outcome"]});
    let scopes = json!({"type":"object","properties":{"scopes":{"type":"array"}},"required":["scopes"]});
    assert_eq!(actual, vec![outcome.clone(),outcome.clone(),outcome.clone(),outcome.clone(),scopes,outcome.clone(),outcome.clone(),outcome.clone(),outcome]);
}
