//! `lan_tool_specs`: the five LAN tools' listings for
//! `CommunityDispatch::tool_specs`, with Swift's descriptions and schemas
//! (`CommunityContractDispatch.lanTools`).

use serde_json::json;

use crate::community::contract::{empty_schema, CommunityToolSpec};

/// The LAN tools in Swift's order (status, policy, start, stop,
/// refresh_eligibility), each taking no arguments.
pub fn lan_tool_specs() -> Vec<CommunityToolSpec> {
    let state_schema = json!({
        "type": "object",
        "properties": {"state": {"type": "string"}},
        "required": ["state"],
    });
    let policy_schema = json!({
        "type": "object",
        "properties": {
            "eligibleCount": {"type": "integer"},
            "ineligibleCount": {"type": "integer"},
            "policyDescription": {"type": "string"},
        },
        "required": ["eligibleCount", "ineligibleCount", "policyDescription"],
    });
    let outcome_schema = json!({
        "type": "object",
        "properties": {"outcome": {"type": "string"}},
        "required": ["outcome"],
    });
    [
        (
            "status",
            "Returns the current LAN serving state: stopped, starting, active{endpoint,authentication}, \
             interrupted{reason}, blocked{reason}, or failed{reason}. Read-only.",
            state_schema,
        ),
        (
            "policy",
            "Returns eligibility counts (eligible/ineligible) and the policy description. Counts are computed live \
             from the capture ledger. Read-only.",
            policy_schema,
        ),
        (
            "start",
            "Start LAN serving. Returns started{endpoint,authentication} on success, denied{lan-authority-missing} \
             when authority is absent, or failed{reason} on error.",
            outcome_schema.clone(),
        ),
        (
            "stop",
            "Stop LAN serving and close the socket. Returns stopped when the endpoint is no longer serving, or \
             failed{reason} on error.",
            outcome_schema.clone(),
        ),
        (
            "refresh_eligibility",
            "Recompute LAN eligibility from the current capture ledger. Takes effect on the live server without \
             restart. Returns updated{eligibleCount,ineligibleCount}, refused{reason}, or failed{reason}.",
            outcome_schema,
        ),
    ]
    .into_iter()
    .map(|(verb, description, output_schema)| CommunityToolSpec {
        name: format!("moot_community_lan_{verb}"),
        description: description.into(),
        input_schema: empty_schema(),
        output_schema,
    })
    .collect()
}

#[cfg(test)]
#[path = "lan_tool_specs_tests.rs"]
mod tests;
