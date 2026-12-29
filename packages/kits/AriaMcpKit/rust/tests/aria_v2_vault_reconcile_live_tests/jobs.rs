use std::collections::BTreeMap;

use serving_lib::JsonValue;
use aria_mcp::estate_registry::EstateRegistry;
use crate::test_support::SelectedV2Session;

use super::support::vault;

fn file_memory(session: &SelectedV2Session, content: &str) {
    let result = session.call("moot_file_memory", &args![
        "content" => content,
        "subject" => "vault lifecycle receipt",
        "location" => "vault/lifecycle",
    ]).expect("selected-v2 filing must succeed");
    assert_eq!(result["isError"], serde_json::json!(false), "{result:?}");
}

#[test]
fn selected_vault_export_import_jobs_keep_terminal_and_skip_receipts() {
    let (_scratch, vault) = vault();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    file_memory(&session, "vault export must create a durable terminal receipt");

    let exported = session.call("moot_vault_export", &args![
        "vaultPath" => vault.to_str().unwrap(),
        "scope" => "believed",
    ]).expect("selected-v2 vault export must dispatch");
    assert_eq!(exported["isError"], serde_json::json!(false), "{exported:?}");
    let export_job_id = exported["structuredContent"]["data"]["job_id"].as_str()
        .expect("export must return its job id").to_owned();
    assert_eq!(exported["structuredContent"]["data"], serde_json::json!({
        "job_id": export_job_id, "status": "complete"
    }));
    let export_job = session.call("moot_vault_job", &args!["job_id" => export_job_id])
        .expect("selected-v2 export job must dispatch");
    let export_data = &export_job["structuredContent"]["data"];
    assert_eq!(export_data["kind"], serde_json::json!("export"));
    assert_eq!(export_data["status"], serde_json::json!("complete"));
    assert_eq!(export_data["job_id"], export_job_id);
    assert_eq!(export_job["content"][0]["text"], format!("Vault job {export_job_id} status is available."));
    assert!(export_data["export"]["note_count"].as_u64().is_some(), "{export_job:?}");

    let imported = session.call("moot_vault_import", &args![
        "vaultPath" => vault.to_str().unwrap(),
        "mode" => "foreground",
    ]).expect("selected-v2 vault import must dispatch");
    assert_eq!(imported["isError"], serde_json::json!(false), "{imported:?}");
    let import_job_id = imported["structuredContent"]["data"]["job_id"].as_str()
        .expect("import must return its job id").to_owned();
    let import_job = session.call("moot_vault_job", &args!["job_id" => import_job_id])
        .expect("selected-v2 import job must dispatch");
    let import_data = &import_job["structuredContent"]["data"];
    assert_eq!(import_data["kind"], serde_json::json!("import"));
    assert_eq!(import_data["status"], serde_json::json!("complete"));
    assert!(import_data["import"]["drawers_skipped_unchanged"].as_u64().is_some(),
        "the terminal import receipt must expose unchanged skips: {import_job:?}");
    assert!(import_data["import"]["drawers_skipped_tombstoned"].as_u64().is_some(),
        "the terminal import receipt must expose tombstoned skips: {import_job:?}");
}
