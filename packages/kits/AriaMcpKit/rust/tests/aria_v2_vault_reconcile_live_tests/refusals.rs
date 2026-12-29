use std::collections::BTreeMap;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};
use crate::test_support::SelectedV2Session;

use super::support::{reconcile, vault};

#[test]
fn selected_vault_reconcile_without_manifest_returns_error_result() {
    let (_scratch, vault) = vault();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = reconcile(&session, &vault, false);
    assert_eq!(result["isError"], serde_json::json!(true), "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "vault_manifest_missing", "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["message"], "No export manifest is available; run moot_vault_export first.");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
}

#[test]
fn selected_vault_reconcile_missing_vault_path_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let error = session.call("moot_vault_reconcile", &args!())
        .expect_err("omitted vaultPath must be invalid params");
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn reconcile_rejects_a_malformed_selected_estate_before_vault_io() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let malformed = session.call(
        "moot_vault_reconcile",
        &args!["vaultPath" => "/does/not/matter", "estate_id" => "not-a-uuid"],
    ).expect_err("a malformed estate selector must be invalid params before vault access");
    assert_eq!(malformed.code, JSONRPCErrorCode::INVALID_PARAMS);
}
