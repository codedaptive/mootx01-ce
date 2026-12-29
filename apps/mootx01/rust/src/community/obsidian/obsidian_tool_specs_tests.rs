// codechi:test zut
use super::obsidian_tool_specs;
use serde_json::json;

#[test]
fn names_descriptions_and_schemas_match_swift() {
    let specs = obsidian_tool_specs();
    let expected = [
        ("moot_community_obsidian_status", "Returns the current Obsidian continuous-sync service status. Read-only.", "state"),
        ("moot_community_obsidian_authorization", "Returns the current Obsidian vault authorization state: missing, valid, or needsRenewal. Read-only.", "state"),
        ("moot_community_obsidian_select_vault", "Select the Obsidian vault from a base64-encoded bookmark and a display name. Returns selected{vaultURL, displayName} on success or denied{reason} on failure.", "outcome"),
        ("moot_community_obsidian_enable", "Enable the Obsidian continuous-sync service. Requires valid vault authorization. Returns enabled, refused{reason}, or failed{reason}.", "outcome"),
        ("moot_community_obsidian_disable", "Disable the Obsidian continuous-sync service. Vault content is preserved on disk. Returns disabledOnly, disabledAndRemoved, or failed{reason}.", "outcome"),
        ("moot_community_obsidian_retry", "Retry the sync service after a retryable interruption. Returns restarted, refused{sync-not-retryable}, or failed{reason}.", "outcome"),
    ];
    assert_eq!(specs.len(), 6);
    for (spec, (name, description, field)) in specs.iter().zip(expected) {
        assert_eq!(spec.name, name);
        assert_eq!(spec.description, description);
        let input = if name == "moot_community_obsidian_select_vault" {
            json!({"type":"object","properties":{"bookmark":{"type":"string"},"displayName":{"type":"string"}},"required":["bookmark","displayName"],"additionalProperties":false})
        } else {
            json!({"type":"object","properties":{},"additionalProperties":false})
        };
        assert_eq!(spec.input_schema, input, "{name}");
        assert_eq!(spec.output_schema, json!({"type":"object","properties":{field:{"type":"string"}},"required":[field]}), "{name}");
    }
}
