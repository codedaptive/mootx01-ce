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
fn missing_manifest_is_nil() {
    let vault = TempPath::dir("manifest-missing");
    assert_eq!(VaultExportManifest::read(vault.path()).unwrap(), None);
    fs::create_dir(vault.path().join(".moot")).unwrap();
    assert_eq!(VaultExportManifest::read(vault.path()).unwrap(), None);
}

#[test]
fn merge_read_and_canonical_bytes() {
    let vault = TempPath::dir("manifest-canonical");
    let merged = VaultExportManifest::merge(&stamps("note.md", "abc", Some("row")), TIME, vault.path()).unwrap();
    let read = VaultExportManifest::read(vault.path()).unwrap().unwrap();
    let expected = br#"{"exportedAt":"2023-11-14T22:13:20Z","files":{"note.md":{"drawerID":"row","sha256":"abc"}},"noteCount":1,"version":2}"#;
    assert_eq!(read, merged);
    assert_eq!(fs::read(vault.path().join(".moot/export-manifest.json")).unwrap(), expected);
    assert_eq!(merged.encoded(), expected);
    assert_eq!(read.encoded(), expected);
}

#[cfg(unix)]
#[test]
fn concurrent_merges_lose_no_stamps() {
    let vault = TempPath::dir("manifest-concurrent");
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        for worker in 0..2 {
            let vault = vault.path();
            let start = &start;
            scope.spawn(move || {
                start.wait();
                for index in 0..20 {
                    let path = format!("{worker}-{index}.md");
                    VaultExportManifest::merge(&stamps(&path, &path, None), TIME, vault).unwrap();
                }
            });
        }
    });
    let result = VaultExportManifest::read(vault.path()).unwrap().unwrap();
    assert_eq!(result.note_count, 40);
    assert_eq!(result.files.len(), 40);
    for worker in 0..2 {
        for index in 0..20 {
            let path = format!("{worker}-{index}.md");
            assert_eq!(result.files.get(&path).unwrap().sha256, path);
        }
    }
    assert_eq!(fs::read(vault.path().join(".moot/export-manifest.json")).unwrap(), result.encoded());
}

#[cfg(unix)]
#[test]
fn outside_moot_symlink_is_refused() {
    let vault = TempPath::dir("manifest-vault");
    let outside = TempPath::dir("manifest-outside");
    std::os::unix::fs::symlink(outside.path(), vault.path().join(".moot")).unwrap();
    adapter_error(
        VaultExportManifest::merge(&stamps("x.md", "x", None), TIME, vault.path()),
        "vault export path resolves outside the vault root after symlink expansion",
    );
    assert!(fs::read_dir(outside.path()).unwrap().next().is_none());
}

#[cfg(unix)]
#[test]
fn manifest_symlink_is_refused() {
    for broken in [false, true] {
        let vault = TempPath::dir("manifest-link-vault");
        let outside = TempPath::dir("manifest-link-outside");
        let dir = vault.path().join(".moot");
        fs::create_dir(&dir).unwrap();
        let target = outside.path().join("target.json");
        if !broken { fs::write(&target, b"original").unwrap(); }
        std::os::unix::fs::symlink(&target, dir.join("export-manifest.json")).unwrap();
        adapter_error(
            VaultExportManifest::merge(&stamps("x.md", "x", None), TIME, vault.path()),
            "The export manifest path is a symbolic link",
        );
        match VaultExportManifest::read(vault.path()) {
            Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "The export manifest path is a symbolic link"),
            other => panic!("expected symbolic link refusal, got {other:?}"),
        }
        if broken {
            assert!(!target.exists());
        } else {
            assert_eq!(fs::read(&target).unwrap(), b"original");
        }
    }
}

