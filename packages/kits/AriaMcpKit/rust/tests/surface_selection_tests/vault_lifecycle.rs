// codechi:test zit
//! The vault export, job and import lifecycle on the selected estate.

use std::sync::Arc;

use aria_mcp::estate_posture::EstatePosture;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};
use crate::scratch::ScratchDir;

use super::contradictions_support::call;

#[test]
fn v2_vault_lifecycle_uses_the_selected_estate_and_dispatcher_job_ledger() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let scratch = ScratchDir::new("aria-v2-vault");
    let vault = scratch.path().to_path_buf();
    let vault_path = vault.to_string_lossy().into_owned();

    let exported = call(&dispatcher, "moot_vault_export", serde_json::json!({
        "vaultPath": vault_path,
        "scope": "exportable",
    }));
    assert_eq!(exported["result"]["isError"], false, "{exported}");
    assert_eq!(exported["result"]["structuredContent"]["tool"], "moot_vault_export");
    // Export writes a vault: effect write, as the mutation inventory lists it.
    assert_eq!(exported["result"]["structuredContent"]["meta"]["effect"], "write");
    let export_job_id = exported["result"]["structuredContent"]["data"]["job_id"]
        .as_str().expect("selected export returns a minted job id").to_owned();

    let export_job = call(&dispatcher, "moot_vault_job", serde_json::json!({
        "job_id": export_job_id,
    }));
    assert_eq!(export_job["result"]["isError"], false, "{export_job}");
    assert_eq!(export_job["result"]["structuredContent"]["data"]["kind"], "export");
    assert_eq!(export_job["result"]["structuredContent"]["data"]["status"], "complete");
    assert!(export_job["result"]["structuredContent"]["data"]["export"]["note_count"].is_u64());

    let imported = call(&dispatcher, "moot_vault_import", serde_json::json!({
        "vaultPath": vault.to_string_lossy(),
        "mode": "foreground",
    }));
    assert_eq!(imported["result"]["isError"], false, "{imported}");
    assert_eq!(imported["result"]["structuredContent"]["tool"], "moot_vault_import");
    assert_eq!(imported["result"]["structuredContent"]["meta"]["effect"], "write");

    let rejected_estate = call(&dispatcher, "moot_vault_export", serde_json::json!({
        "vaultPath": vault.to_string_lossy(),
        "estate_id": uuid::Uuid::new_v4().to_string(),
    }));
    assert_eq!(rejected_estate["result"]["isError"], true);
    assert_eq!(rejected_estate["result"]["structuredContent"]["error"]["code"], "mobility_unavailable");

    let frozen = v2_dispatcher(Arc::new(MonitoringProbe::enabled()))
        .with_posture(EstatePosture::Frozen);
    let frozen_import = call(&frozen, "moot_vault_import", serde_json::json!({
        "vaultPath": vault.to_string_lossy(),
    }));
    assert_eq!(frozen_import["result"]["structuredContent"]["error"]["code"], "estate_frozen");

    let invalid = call(&dispatcher, "moot_vault_job", serde_json::json!({
        "job_id": export_job["result"]["structuredContent"]["data"]["job_id"],
        "unexpected": true,
    }));
    assert_eq!(invalid["error"]["code"], -32602);
    assert_eq!(invalid["error"]["data"]["code"], "invalid_argument");
}
