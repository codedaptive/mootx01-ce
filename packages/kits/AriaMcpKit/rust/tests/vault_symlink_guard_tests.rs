// codechi:test zit
use std::fs;
use aria_mcp::{vault_export_stamps::export_stamps, vault_tools::vault_status_snapshot};
use crate::scratch::ScratchDir;

const MANIFEST: &str = r#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#;

#[cfg(unix)]
#[test]
fn export_stamps_skips_symlinks_and_refuses_traversal() {
    let scratch = ScratchDir::new("disk-stamp-guard");
    let vault = scratch.join("vault");
    fs::create_dir_all(&vault).unwrap();
    fs::write(vault.join("Real.md"), b"# Real note").unwrap();
    let target = scratch.join("outside.md");
    fs::write(&target, b"outside-the-vault content").unwrap();
    std::os::unix::fs::symlink(&target, vault.join("Swapped.md")).unwrap();
    std::os::unix::fs::symlink(vault.join("missing.md"), vault.join("Broken.md")).unwrap();
    fs::create_dir(vault.join("Directory.md")).unwrap();
    let paths = ["Real.md", "Real.md", "Swapped.md", "Broken.md", "Directory.md"].map(str::to_owned);
    let stamps = export_stamps(&vault, &paths).unwrap();
    assert_eq!(stamps.keys().map(String::as_str).collect::<Vec<_>>(), vec!["Real.md"]);
    for path in ["../escape.md", "/absolute.md", "a\\b.md", "a//b.md", "a/./b.md", "a/../b.md", ""] {
        assert!(export_stamps(&vault, &[path.to_owned()]).is_err(), "{path:?}");
    }
}

#[cfg(unix)]
#[test]
fn status_snapshot_refuses_sibling_prefix_moot_dir() {
    let scratch = ScratchDir::new("status-sibling-guard");
    let vault = scratch.join("vault");
    let foreign = scratch.join("vault-evil/.moot");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("export-manifest.json"), MANIFEST).unwrap();
    std::os::unix::fs::symlink(&foreign, vault.join(".moot")).unwrap();
    assert!(vault_status_snapshot(&vault).is_err());
}

#[test]
fn status_snapshot_accepts_contained_moot_dir() {
    let scratch = ScratchDir::new("status-contained");
    fs::create_dir_all(scratch.join(".moot")).unwrap();
    fs::write(scratch.join(".moot/export-manifest.json"), MANIFEST).unwrap();
    let status = vault_status_snapshot(scratch.path()).unwrap();
    assert!(status.manifest_present);
    assert_eq!(status.last_export.as_deref(), Some("1970-01-01T00:00:00Z"));
    assert_eq!(status.note_count, Some(0));
}

#[cfg(unix)]
#[test]
fn status_snapshot_refuses_symlink_at_manifest_path() {
    let scratch = ScratchDir::new("status-symlink-guard");
    fs::create_dir_all(scratch.join(".moot")).unwrap();
    let target = scratch.join("target.json");
    fs::write(&target, MANIFEST).unwrap();
    std::os::unix::fs::symlink(&target, scratch.join(".moot/export-manifest.json")).unwrap();
    let error = vault_status_snapshot(scratch.path()).unwrap_err();
    assert!(error.contains("The export manifest path is a symbolic link"), "{error}");
    assert_eq!(fs::read(&target).unwrap(), MANIFEST.as_bytes());
}
