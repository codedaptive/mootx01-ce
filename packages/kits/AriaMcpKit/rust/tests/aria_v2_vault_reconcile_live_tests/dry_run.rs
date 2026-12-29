use std::{collections::BTreeMap, fs, path::Path};

use serving_lib::JsonValue;
use aria_mcp::estate_registry::EstateRegistry;
use sha2::{Digest, Sha256};
use crate::test_support::SelectedV2Session;

use super::support::{
    data, drawer_contents, empty_certified_manifest, only, paths, reconcile, vault, write_note,
};

fn reconcile_default(session: &SelectedV2Session, vault: &Path) -> serde_json::Value {
    session.call("moot_vault_reconcile", &args![
        "vaultPath" => vault.to_str().unwrap(),
    ]).expect("selected-v2 vault reconcile must return an envelope")
}

#[test]
fn reconcile_omitted_apply_is_a_dry_run_with_no_estate_write() {
    let (_scratch, vault) = vault();
    empty_certified_manifest(&vault);
    write_note(&vault, "DryRun.md", "default apply must not import this note");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let result = reconcile_default(&session, &vault);
    assert!(data(&result).get("applied").is_none());
    assert_eq!(result["content"][0]["text"], "Vault reconciliation complete.");
    assert_eq!(paths(&result, "added"), only("DryRun.md"));
    assert_eq!(data(&result)["import_set_count"], serde_json::json!(1));
    assert!(!drawer_contents(&session).iter().any(|content| content.contains("default apply must not import this note")));
}

#[test]
fn legacy_manifest_surfaces_notes_for_review() {
    let (_scratch, vault) = vault();
    write_note(&vault, "Legacy.md", "legacy manifest note");
    fs::create_dir_all(vault.join(".moot")).unwrap();
    let hash = format!("{:x}", Sha256::digest(fs::read(vault.join("Legacy.md")).unwrap()));
    let legacy = serde_json::json!({"exportedAt":"1970-01-01T00:00:00Z", "noteCount":1, "files":{"Legacy.md":{"sha256":hash}}});
    fs::write(vault.join(".moot/export-manifest.json"), serde_json::to_vec(&legacy).unwrap()).unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let dry = reconcile(&session, &vault, false);
    assert_eq!(data(&dry)["candidate_count"], serde_json::json!(1));
    assert!(data(&dry)["candidates"].as_array().unwrap().iter().any(|candidate|
        candidate["vault_path"] == serde_json::json!("Legacy.md")));
}

#[test]
fn missing_manifest_hash_is_classified_as_added() {
    let (_scratch, vault) = vault();
    empty_certified_manifest(&vault);
    write_note(&vault, "Unstamped.md", "this note has no manifest hash");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let dry = reconcile(&session, &vault, false);
    assert!(paths(&dry, "added").contains("Unstamped.md"));
    assert_eq!(data(&dry)["candidate_count"], serde_json::json!(1));
}
