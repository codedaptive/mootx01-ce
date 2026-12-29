use crate::common::TempPath;
use std::collections::BTreeMap;
use std::fs;
use vault_kit::{VaultExportManifest, VaultExportManifestEntry, VaultKitError};

const TIME: i64 = 1_700_000_000;

fn stamps(path: &str, hash: &str, drawer_id: Option<&str>) -> BTreeMap<String, VaultExportManifestEntry> {
    BTreeMap::from([(path.to_owned(), VaultExportManifestEntry::new(
        hash.to_owned(), drawer_id.map(str::to_owned),
    ))])
}

fn adapter_error(result: Result<VaultExportManifest, VaultKitError>, expected: &str) {
    match result {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, expected),
        other => panic!("expected AdapterError({expected:?}), got {other:?}"),
    }
}

#[test]
fn invalid_or_future_manifest_preserved() {
    for (input, expected) in [
        ("not json", "The export manifest is not valid JSON"),
        (r#"{"version":3,"exportedAt":"future","noteCount":0,"files":{}}"#,
         "The export manifest has version 3, newer than 2, so it is left unchanged"),
    ] {
        let vault = TempPath::dir("manifest-invalid");
        let dir = vault.path().join(".moot");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("export-manifest.json");
        fs::write(&path, input).unwrap();
        adapter_error(VaultExportManifest::merge(&stamps("x.md", "x", None), TIME, vault.path()), expected);
        assert_eq!(fs::read(path).unwrap(), input.as_bytes());
    }
}

#[cfg(unix)]
#[test]
fn lock_symlink_is_refused_without_touching_target() {
    let vault = TempPath::dir("manifest-lock-vault");
    let outside = TempPath::dir("manifest-lock-outside");
    let dir = vault.path().join(".moot");
    fs::create_dir(&dir).unwrap();
    let target = outside.path().join("lock");
    fs::write(&target, b"original").unwrap();
    std::os::unix::fs::symlink(&target, dir.join("export-manifest.json.lock")).unwrap();
    match VaultExportManifest::merge(&stamps("x.md", "x", None), TIME, vault.path()) {
        // The suffix is the platform's strerror text.
        Err(VaultKitError::AdapterError(message)) => assert!(message.starts_with("Cannot open the export manifest lock: "), "{message}"),
        other => panic!("expected lock refusal, got {other:?}"),
    }
    assert_eq!(fs::read(target).unwrap(), b"original");
    assert!(!dir.join("export-manifest.json").exists());
}

#[test]
fn manifest_directory_is_refused() {
    let vault = TempPath::dir("manifest-directory");
    fs::create_dir_all(vault.path().join(".moot/export-manifest.json")).unwrap();
    match VaultExportManifest::read(vault.path()) {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "The export manifest path is not a regular file"),
        other => panic!("expected non-regular file refusal, got {other:?}"),
    }
    adapter_error(
        VaultExportManifest::merge(&stamps("x.md", "x", None), TIME, vault.path()),
        "The export manifest path is not a regular file",
    );
    assert!(vault.path().join(".moot/export-manifest.json").is_dir());
}

#[test]
fn merge_preserves_existing_unstamped_entries() {
    let vault = TempPath::dir("manifest-existing");
    let dir = vault.path().join(".moot");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("export-manifest.json"), br#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"old","drawerID":"old-row","extra":true}}}"#).unwrap();
    let merged = VaultExportManifest::merge(&stamps("b.md", "new", None), TIME, vault.path()).unwrap();
    let expected = br#"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a.md":{"drawerID":"old-row","extra":true,"sha256":"old"},"b.md":{"sha256":"new"}},"noteCount":2,"version":2}"#;
    assert_eq!(merged.encoded(), expected);
    assert_eq!(fs::read(dir.join("export-manifest.json")).unwrap(), expected);
    assert_eq!(VaultExportManifest::read(vault.path()).unwrap(), Some(merged));
}
