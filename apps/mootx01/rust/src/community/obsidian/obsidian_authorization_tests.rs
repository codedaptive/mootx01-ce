// codechi:test zut
use super::ObsidianAuthorization;
use serde_json::json;

#[test]
fn missing_envelope() {
    assert_eq!(ObsidianAuthorization::Missing.to_json(), json!({
        "content": [{"type":"text", "text":"{\"state\":\"missing\"}"}],
        "structuredContent": {"state":"missing"}
    }));
}

#[test]
fn valid_envelope() {
    assert_eq!(ObsidianAuthorization::Valid { vault_url: "vault".into(), display_name: "Notes".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"displayName\":\"Notes\",\"state\":\"valid\",\"vaultURL\":\"vault\"}"}],
        "structuredContent": {"state":"valid", "vaultURL":"vault", "displayName":"Notes"}
    }));
}

#[test]
fn needs_renewal_envelope() {
    assert_eq!(ObsidianAuthorization::NeedsRenewal { vault_url: "vault".into(), display_name: "Notes".into(), reason: "vault-access-revoked".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"displayName\":\"Notes\",\"reason\":\"vault-access-revoked\",\"state\":\"needsRenewal\",\"vaultURL\":\"vault\"}"}],
        "structuredContent": {"state":"needsRenewal", "vaultURL":"vault", "displayName":"Notes", "reason":"vault-access-revoked"}
    }));
}
