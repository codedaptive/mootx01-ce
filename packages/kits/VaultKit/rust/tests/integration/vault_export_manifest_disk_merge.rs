use crate::common::TempPath;
use std::collections::BTreeMap;
use vault_kit::{VaultExportManifest, VaultExportManifestEntry, VaultKitError};

fn stamp(path: &str, hash: &str, drawer_id: Option<&str>) -> BTreeMap<String, VaultExportManifestEntry> {
    BTreeMap::from([(path.to_owned(), VaultExportManifestEntry::new(hash.to_owned(), drawer_id.map(str::to_owned)))])
}

fn message<T: std::fmt::Debug>(result: Result<T, VaultKitError>) -> String {
    match result {
        Err(VaultKitError::AdapterError(message)) => message,
        other => panic!("expected AdapterError, got {other:?}"),
    }
}

#[test]
fn moot_that_is_a_file_is_refused_by_read_and_merge() {
    let vault = TempPath::dir("disk-moot-file");
    std::fs::write(vault.path().join(".moot"), b"x").unwrap();
    assert_eq!(message(VaultExportManifest::read(vault.path())), ".moot is not a directory inside the vault");
    #[cfg(unix)]
    assert_eq!(
        message(VaultExportManifest::merge(&stamp("a.md", "h", None), 0, vault.path())),
        ".moot is not a directory inside the vault"
    );
    assert_eq!(std::fs::read(vault.path().join(".moot")).unwrap(), b"x");
}

#[cfg(unix)]
#[test]
fn second_merge_restamps_whole_entry_and_leaves_no_temporary_file() {
    let vault = TempPath::dir("disk-restamp");
    VaultExportManifest::merge(&stamp("a.md", "one", Some("row-1")), 0, vault.path()).unwrap();
    VaultExportManifest::merge(&stamp("b.md", "two", Some("row-2")), 0, vault.path()).unwrap();
    let merged = VaultExportManifest::merge(&stamp("a.md", "three", None), 60, vault.path()).unwrap();
    let expected = br#"{"exportedAt":"1970-01-01T00:01:00Z","files":{"a.md":{"sha256":"three"},"b.md":{"drawerID":"row-2","sha256":"two"}},"noteCount":2,"version":2}"#;
    assert_eq!(merged.encoded(), expected);
    assert_eq!(std::fs::read(vault.path().join(".moot/export-manifest.json")).unwrap(), expected);
    let mut names: Vec<_> = std::fs::read_dir(vault.path().join(".moot"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["export-manifest.json", "export-manifest.json.lock"]);
}

#[cfg(unix)]
#[test]
fn merge_into_missing_vault_reports_the_mkdir_failure() {
    let vault = TempPath::dir("disk-missing-vault");
    let missing = vault.path().join("absent");
    assert_eq!(
        message(VaultExportManifest::merge(&stamp("a.md", "h", None), 0, &missing)),
        "Cannot create .moot: No such file or directory"
    );
}
