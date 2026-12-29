//! `obsidian_tool_specs`: the six Obsidian tools' listings for
//! `CommunityDispatch::tool_specs`, with Swift's descriptions and schemas
//! (`CommunityContractDispatch.obsidianTools`).

use serde_json::json;

use crate::community::contract::{empty_schema, CommunityToolSpec};

/// The Obsidian tools in Swift's order (status, authorization, select_vault,
/// enable, disable, retry). select_vault takes a bookmark and a display name;
/// the others take no arguments. status and authorization answer a `state`,
/// the other four an `outcome`.
pub fn obsidian_tool_specs() -> Vec<CommunityToolSpec> {
    let selection_schema = json!({
        "type": "object",
        "properties": {
            "bookmark": {"type": "string"},
            "displayName": {"type": "string"},
        },
        "required": ["bookmark", "displayName"],
        "additionalProperties": false,
    });
    [
        ("status", "Returns the current Obsidian continuous-sync service status. Read-only.", empty_schema(), "state"),
        (
            "authorization",
            "Returns the current Obsidian vault authorization state: missing, valid, or needsRenewal. Read-only.",
            empty_schema(),
            "state",
        ),
        (
            "select_vault",
            "Select the Obsidian vault from a base64-encoded bookmark and a display name. Returns \
             selected{vaultURL, displayName} on success or denied{reason} on failure.",
            selection_schema,
            "outcome",
        ),
        (
            "enable",
            "Enable the Obsidian continuous-sync service. Requires valid vault authorization. Returns enabled, \
             refused{reason}, or failed{reason}.",
            empty_schema(),
            "outcome",
        ),
        (
            "disable",
            "Disable the Obsidian continuous-sync service. Vault content is preserved on disk. Returns \
             disabledOnly, disabledAndRemoved, or failed{reason}.",
            empty_schema(),
            "outcome",
        ),
        (
            "retry",
            "Retry the sync service after a retryable interruption. Returns restarted, \
             refused{sync-not-retryable}, or failed{reason}.",
            empty_schema(),
            "outcome",
        ),
    ]
    .into_iter()
    .map(|(verb, description, input_schema, field)| CommunityToolSpec {
        name: format!("moot_community_obsidian_{verb}"),
        description: description.into(),
        input_schema,
        output_schema: json!({
            "type": "object",
            "properties": {field: {"type": "string"}},
            "required": [field],
        }),
    })
    .collect()
}

#[cfg(test)] #[path = "obsidian_tool_specs_tests.rs"] mod tests;
