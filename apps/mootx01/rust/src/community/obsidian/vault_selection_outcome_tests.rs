// codechi:test zit
use super::VaultSelectionOutcome;
use serde_json::json;

#[test]
fn selected_envelope() {
    assert_eq!(VaultSelectionOutcome::Selected { vault_url: "vault".into(), display_name: "Notes".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"displayName\":\"Notes\",\"outcome\":\"selected\",\"vaultURL\":\"vault\"}"}],
        "structuredContent": {"outcome":"selected", "vaultURL":"vault", "displayName":"Notes"}
    }));
}

#[test]
fn denied_envelope() {
    assert_eq!(VaultSelectionOutcome::Denied { reason: "vault-authorization-missing".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"denied\",\"reason\":\"vault-authorization-missing\"}"}],
        "structuredContent": {"outcome":"denied", "reason":"vault-authorization-missing"}
    }));
}
