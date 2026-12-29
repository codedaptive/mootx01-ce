// codechi:test zut
use super::*;
use serde_json::json;

#[test]
fn names_and_order_match_swift() {
    let names: Vec<_> = lan_tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(names, ["moot_community_lan_status", "moot_community_lan_policy", "moot_community_lan_start", "moot_community_lan_stop", "moot_community_lan_refresh_eligibility"]);
}

#[test]
fn descriptions_match_swift_verbatim() {
    let descriptions: Vec<_> = lan_tool_specs().into_iter().map(|spec| spec.description).collect();
    assert_eq!(descriptions, [
        "Returns the current LAN serving state: stopped, starting, active{endpoint,authentication}, interrupted{reason}, blocked{reason}, or failed{reason}. Read-only.",
        "Returns eligibility counts (eligible/ineligible) and the policy description. Counts are computed live from the capture ledger. Read-only.",
        "Start LAN serving. Returns started{endpoint,authentication} on success, denied{lan-authority-missing} when authority is absent, or failed{reason} on error.",
        "Stop LAN serving and close the socket. Returns stopped when the endpoint is no longer serving, or failed{reason} on error.",
        "Recompute LAN eligibility from the current capture ledger. Takes effect on the live server without restart. Returns updated{eligibleCount,ineligibleCount}, refused{reason}, or failed{reason}.",
    ]);
}

#[test]
fn input_schemas_are_empty_objects() {
    for spec in lan_tool_specs() {
        assert_eq!(spec.input_schema, json!({"type":"object","properties":{},"additionalProperties":false}), "{}", spec.name);
    }
}

#[test]
fn output_schemas_match_swift() {
    let schemas: Vec<_> = lan_tool_specs().into_iter().map(|spec| spec.output_schema).collect();
    assert_eq!(schemas, vec![
        json!({"type":"object","properties":{"state":{"type":"string"}},"required":["state"]}),
        json!({"type":"object","properties":{"eligibleCount":{"type":"integer"},"ineligibleCount":{"type":"integer"},"policyDescription":{"type":"string"}},"required":["eligibleCount","ineligibleCount","policyDescription"]}),
        json!({"type":"object","properties":{"outcome":{"type":"string"}},"required":["outcome"]}),
        json!({"type":"object","properties":{"outcome":{"type":"string"}},"required":["outcome"]}),
        json!({"type":"object","properties":{"outcome":{"type":"string"}},"required":["outcome"]}),
    ]);
}
