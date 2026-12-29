use std::collections::BTreeMap;

use serving_lib::JsonValue;
use aria_mcp::estate_registry::EstateRegistry;
use crate::test_support::SelectedV2Session;

use super::support::vault;

#[test]
fn selected_vault_status_reports_an_empty_unstamped_vault() {
    let (_scratch, vault) = vault();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = session.call("moot_vault_status", &args!["vaultPath" => vault.to_str().unwrap()])
        .expect("selected-v2 vault status must return an envelope");
    assert_eq!(result["isError"], serde_json::json!(false), "{result:?}");
    assert_eq!(result["structuredContent"]["data"]["manifest_present"], serde_json::json!(false));
    assert!(result["structuredContent"]["data"]["note_count"].is_null(),
        "an unstamped vault has no note count: {result:?}");
}
