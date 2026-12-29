// codechi:test rit
use std::{collections::BTreeMap, fs, path::Path};

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use sha2::{Digest, Sha256};
use crate::{scratch::ScratchDir, test_support::SelectedV2Session};

fn call(session: &SelectedV2Session, tool: &str, values: serde_json::Value) -> serde_json::Value {
    let args = values.as_object().unwrap().iter().map(|(k, v)| (k.clone(), JsonValue::try_from(v.clone()).unwrap())).collect();
    session.call(tool, &args).unwrap()
}

fn seed(vault: &Path, manifest: &str) {
    fs::create_dir_all(vault.join(".moot")).unwrap();
    fs::write(vault.join(".moot/export-manifest.json"), manifest).unwrap();
}

fn files(root: &Path) -> BTreeMap<String, String> {
    fn visit(root: &Path, dir: &Path, result: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() { visit(root, &path, result); }
            else { result.insert(path.strip_prefix(root).unwrap().to_str().unwrap().to_owned(), format!("{:x}", Sha256::digest(fs::read(&path).unwrap()))); }
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

fn count(session: &SelectedV2Session) -> usize {
    session.coord.lock().unwrap().all_drawers(&session.default.handle).unwrap().len()
}

fn file_memory(session: &SelectedV2Session) {
    let result = call(session, "moot_file_memory", serde_json::json!({"content":"Manifest export note", "subject":"manifest adoption", "location":"vault/adoption"}));
    assert_eq!(result["isError"], false, "{result:?}");
}

fn export(session: &SelectedV2Session, vault: &Path) -> serde_json::Value {
    call(session, "moot_vault_export", serde_json::json!({"vaultPath":vault.to_str().unwrap(), "scope":"believed"}))
}

const FUTURE: &str = r#"{"version":3,"exportedAt":"2026-01-01T00:00:00Z","noteCount":0,"files":{}}"#;

#[test]
fn export_with_future_manifest_fails_before_writing_notes() {
    let scratch = ScratchDir::new("manifest-export-future");
    let vault = scratch.path();
    seed(vault, FUTURE);
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    file_memory(&session);
    let before = files(vault);
    let drawers = count(&session);
    let result = export(&session, vault);
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert!(result["structuredContent"].get("data").is_none());
    assert_eq!(files(vault), before);
    assert_eq!(count(&session), drawers);
}

#[test]
fn future_manifest_is_readable_but_apply_refuses_without_rewriting() {
    let scratch = ScratchDir::new("manifest-apply-future");
    let vault = scratch.path();
    seed(vault, FUTURE);
    fs::write(vault.join("Pending.md"), "# Pending\n\nimport me\n").unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let before = files(vault);
    let drawers = count(&session);
    let status = aria_mcp::vault_tools::vault_status_snapshot(vault).unwrap();
    assert!(status.manifest_present);
    assert_eq!(status.last_export.as_deref(), Some("2026-01-01T00:00:00Z"));
    assert_eq!(status.note_count, Some(0));
    let dry = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":false}));
    assert_eq!(dry["isError"], false, "{dry:?}");
    assert_eq!(dry["structuredContent"]["data"]["added"], serde_json::json!(["Pending.md"]));
    assert_eq!(files(vault), before);
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":true}));
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert!(result["structuredContent"].get("data").is_none());
    assert_eq!(files(vault), before);
    assert_eq!(count(&session), drawers);
}

#[test]
fn vault_manifest_adoption_dry_run_accepts_future() {
    let scratch = ScratchDir::new("manifest-dry-future");
    let vault = scratch.path();
    seed(vault, FUTURE);
    fs::write(vault.join("Pending.md"), "# Pending\n\nimport me\n").unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let before = files(vault);
    let drawers = count(&session);
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":false}));
    assert_eq!(result["isError"], false, "{result:?}");
    assert_eq!(result["structuredContent"]["data"]["added"], serde_json::json!(["Pending.md"]));
    assert_eq!(files(vault), before);
    assert_eq!(count(&session), drawers);
}

#[test]
fn export_preserves_other_writer_and_replaces_written_stamp() {
    let scratch = ScratchDir::new("manifest-other-writer");
    let vault = scratch.path();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    file_memory(&session);
    let first = export(&session, vault);
    assert_eq!(first["isError"], false, "{first:?}");
    let initial: serde_json::Value = serde_json::from_slice(&fs::read(vault.join(".moot/export-manifest.json")).unwrap()).unwrap();
    let written_path = initial["files"].as_object().unwrap().keys().next().unwrap().clone();
    let mut manifest = serde_json::json!({"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":2,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","drawerID":"row-1"}},"futureKey":{"keep":true}});
    manifest["files"][written_path.as_str()] = serde_json::json!({"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","drawerID":"old-row"});
    seed(vault, &manifest.to_string());
    let result = export(&session, vault);
    assert_eq!(result["isError"], false, "{result:?}");
    let manifest: serde_json::Value = serde_json::from_slice(&fs::read(vault.join(".moot/export-manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["files"]["other.md"]["drawerID"], "row-1");
    assert_eq!(manifest["files"]["other.md"]["sha256"], "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    assert_eq!(manifest["futureKey"], serde_json::json!({"keep":true}));
    let written: Vec<_> = manifest["files"].as_object().unwrap().iter().filter(|(path, _)| *path != "other.md").collect();
    assert!(!written.is_empty(), "the estate must produce a written note");
    for (_, stamp) in written { assert!(stamp.get("drawerID").is_none()); }
    assert_eq!(manifest["noteCount"], 2);
    assert_eq!(manifest["files"][written_path.as_str()]["sha256"], format!("{:x}", Sha256::digest(fs::read(vault.join(&written_path)).unwrap())));
    let job_id = result["structuredContent"]["data"]["job_id"].as_str().unwrap();
    let job = call(&session, "moot_vault_job", serde_json::json!({"job_id":job_id}));
    assert_eq!(job["structuredContent"]["data"]["status"], "complete");
    assert_eq!(job["structuredContent"]["data"]["export"]["note_count"], 1);
    assert_eq!(job["structuredContent"]["data"]["export"]["exported_at"], manifest["exportedAt"]);
}

#[test]
fn reconcile_apply_preserves_other_stamps_and_replaces_imported_stamp() {
    let scratch = ScratchDir::new("manifest-restamp");
    let vault = scratch.path();
    seed(vault, r#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":2,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","drawerID":"row-1"},"Imported.md":{"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","drawerID":"old-row"}}}"#);
    fs::write(vault.join("Imported.md"), b"hello").unwrap();
    let original = fs::read(vault.join(".moot/export-manifest.json")).unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let dry = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":false}));
    assert_eq!(dry["isError"], false, "{dry:?}");
    assert_eq!(fs::read(vault.join(".moot/export-manifest.json")).unwrap(), original);
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":true}));
    assert_eq!(result["isError"], false, "{result:?}");
    let manifest: serde_json::Value = serde_json::from_slice(&fs::read(vault.join(".moot/export-manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["files"]["Imported.md"]["sha256"], "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    assert!(manifest["files"]["Imported.md"].get("drawerID").is_none());
    assert_eq!(manifest["files"]["other.md"]["drawerID"], "row-1");
    assert_eq!(manifest["files"]["other.md"]["sha256"], "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    assert_eq!(manifest["noteCount"], 2);
    assert_ne!(manifest["exportedAt"], "1970-01-01T00:00:00Z");
}

#[test]
fn export_with_undecodable_manifest_fails_before_writing_notes() {
    let scratch = ScratchDir::new("manifest-undecodable");
    let vault = scratch.path();
    seed(vault, "not json");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    file_memory(&session);
    let before = files(vault);
    let drawers = count(&session);
    let result = export(&session, vault);
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert!(result["structuredContent"].get("data").is_none());
    assert_eq!(files(vault), before);
    assert_eq!(count(&session), drawers);
}

#[cfg(unix)]
#[test]
fn vault_manifest_adoption_export_refuses_symlinked_manifest() {
    let scratch = ScratchDir::new("manifest-symlink");
    let vault = scratch.path();
    fs::create_dir_all(vault.join(".moot")).unwrap();
    let original = br#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#;
    fs::write(vault.join("target.json"), original).unwrap();
    std::os::unix::fs::symlink(vault.join("target.json"), vault.join(".moot/export-manifest.json")).unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    file_memory(&session);
    let before = files(vault);
    let drawers = count(&session);
    let result = export(&session, vault);
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert!(result["structuredContent"].get("data").is_none());
    assert_eq!(files(vault), before);
    assert_eq!(count(&session), drawers);
    assert!(fs::symlink_metadata(vault.join(".moot/export-manifest.json")).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(vault.join("target.json")).unwrap(), original);
}

#[test]
fn stamps_and_note_hashes_use_raw_bytes_including_bom() {
    let scratch = ScratchDir::new("adoption-bom");
    let vault = scratch.path();
    fs::write(vault.join("bom.md"), b"\xef\xbb\xbfhello").unwrap();
    fs::write(vault.join("plain.md"), b"hello").unwrap();
    let stamps = aria_mcp::vault_export_stamps::export_stamps(vault, &["bom.md".into(), "plain.md".into(), "bom.md".into()]).unwrap();
    let hashes: BTreeMap<String, String> = aria_mcp::vault_tools::hash_all_notes(vault).unwrap();
    assert_eq!(stamps.len(), 2);
    assert_eq!(stamps["bom.md"].sha256, "7489ebbcc2a00056ddaaaac190bce473e5c03696ea1bd8ed83cf59a174283862");
    assert_eq!(hashes["bom.md"], "7489ebbcc2a00056ddaaaac190bce473e5c03696ea1bd8ed83cf59a174283862");
    assert_eq!(stamps["plain.md"].sha256, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    assert_eq!(hashes["plain.md"], "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    assert!(stamps["bom.md"].drawer_id.is_none());
    assert!(stamps["plain.md"].drawer_id.is_none());
}

#[cfg(unix)]
#[test]
fn symlinked_manifest_is_refused_by_status_and_reconcile() {
    let scratch = ScratchDir::new("adoption-symlink-status");
    let vault = scratch.path();
    fs::create_dir_all(vault.join(".moot")).unwrap();
    let target = vault.join("outside.json");
    let original = br#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#;
    fs::write(&target, original).unwrap();
    std::os::unix::fs::symlink(&target, vault.join(".moot/export-manifest.json")).unwrap();
    assert!(aria_mcp::vault_tools::vault_status_snapshot(vault).is_err());
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":false}));
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert_eq!(fs::read(target).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn reconcile_apply_refuses_symlinked_moot_parent_dir() {
    let scratch = ScratchDir::new("adoption-symlink-parent");
    let vault = scratch.join("vault");
    let foreign = scratch.join("foreign");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&foreign).unwrap();
    let original = br#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#;
    fs::write(foreign.join("export-manifest.json"), original).unwrap();
    std::os::unix::fs::symlink(&foreign, vault.join(".moot")).unwrap();
    fs::write(vault.join("Pending.md"), b"# Pending\n\nImport must not run\n").unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let before = count(&session);
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":true}));
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert_eq!(count(&session), before);
    assert_eq!(fs::read(foreign.join("export-manifest.json")).unwrap(), original);
    let mut names = fs::read_dir(&foreign).unwrap().map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
    names.sort();
    assert_eq!(names, vec![std::ffi::OsString::from("export-manifest.json")]);
}

#[test]
fn malformed_manifest_is_refused_by_status_and_reconcile() {
    let scratch = ScratchDir::new("adoption-malformed");
    let vault = scratch.path();
    seed(vault, "{not-json");
    assert!(aria_mcp::vault_tools::vault_status_snapshot(vault).is_err());
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":false}));
    assert_eq!(result["isError"], true, "{result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable");
    assert_eq!(fs::read(vault.join(".moot/export-manifest.json")).unwrap(), b"{not-json");
}

#[test]
fn export_leaves_legacy_manifest_unchanged() {
    let scratch = ScratchDir::new("manifest-legacy");
    let vault = scratch.path();
    seed(vault, r#"{"exportedAt":"2026-01-01T00:00:00Z","noteCount":1,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}}"#);
    let original = fs::read(vault.join(".moot/export-manifest.json")).unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    file_memory(&session);
    let result = export(&session, vault);
    assert_eq!(result["isError"], false, "{result:?}");
    assert_eq!(fs::read(vault.join(".moot/export-manifest.json")).unwrap(), original);
    let job_id = result["structuredContent"]["data"]["job_id"].as_str().unwrap();
    let job = call(&session, "moot_vault_job", serde_json::json!({"job_id":job_id}));
    assert_eq!(job["structuredContent"]["data"]["status"], "complete");
    assert_eq!(job["structuredContent"]["data"]["export"]["exported_at"], "2026-01-01T00:00:00Z");
    assert_eq!(job["structuredContent"]["data"]["export"]["note_count"], 1);
    assert!(files(vault).keys().any(|path| path.ends_with(".md")));
}

#[test]
fn reconcile_apply_leaves_legacy_manifest_unchanged() {
    let scratch = ScratchDir::new("manifest-legacy-reconcile");
    let vault = scratch.path();
    seed(vault, r#"{"exportedAt":"2026-01-01T00:00:00Z","noteCount":1,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}}"#);
    fs::write(vault.join("Imported.md"), b"# Imported\n\nimport me\n").unwrap();
    let original = fs::read(vault.join(".moot/export-manifest.json")).unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let drawers = count(&session);
    let result = call(&session, "moot_vault_reconcile", serde_json::json!({"vaultPath":vault.to_str().unwrap(),"apply":true}));
    assert_eq!(result["isError"], false, "{result:?}");
    assert_eq!(fs::read(vault.join(".moot/export-manifest.json")).unwrap(), original);
    assert!(count(&session) > drawers);
}
