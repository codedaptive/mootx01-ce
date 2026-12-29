use crate::common::TempPath;
use vault_kit::test_seams::{ensure_contained_directory, existing_bytes, lstat_type};
use vault_kit::VaultKitError;

fn message<T: std::fmt::Debug>(result: Result<T, VaultKitError>) -> String {
    match result {
        Err(VaultKitError::AdapterError(message)) => message,
        other => panic!("expected AdapterError, got {other:?}"),
    }
}

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<_> =
        std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn lstat_type_absent_is_none_and_a_link_is_not_followed() {
    let dir = TempPath::dir("disk-lstat");
    assert!(lstat_type(&dir.path().join("absent")).unwrap().is_none());
    assert!(lstat_type(dir.path()).unwrap().unwrap().is_dir());
    #[cfg(unix)]
    {
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(dir.path(), &link).unwrap();
        assert!(lstat_type(&link).unwrap().unwrap().is_symlink());
    }
}

#[test]
fn existing_bytes_reads_regular_file_and_absent_is_none() {
    let dir = TempPath::dir("disk-io-bytes");
    let path = dir.path().join("export-manifest.json");
    assert_eq!(existing_bytes(&path).unwrap(), None);
    std::fs::write(&path, b"{}").unwrap();
    assert_eq!(existing_bytes(&path).unwrap(), Some(b"{}".to_vec()));
    std::fs::write(&path, b"").unwrap();
    assert_eq!(existing_bytes(&path).unwrap(), Some(Vec::new()));
}

#[test]
fn vault_root_itself_counts_as_contained() {
    let vault = TempPath::dir("disk-io-root");
    ensure_contained_directory(vault.path(), vault.path()).unwrap();
}

#[test]
fn sibling_sharing_the_vault_name_as_prefix_is_outside() {
    let parent = TempPath::dir("disk-io-parent");
    let vault = parent.path().join("vault");
    let sibling = parent.path().join("vault-other");
    std::fs::create_dir(&vault).unwrap();
    std::fs::create_dir(&sibling).unwrap();
    assert_eq!(
        message(ensure_contained_directory(&sibling, &vault)),
        "vault export path resolves outside the vault root after symlink expansion"
    );
}

#[test]
fn missing_directory_is_not_a_directory_inside_the_vault() {
    let vault = TempPath::dir("disk-io-missing");
    assert_eq!(
        message(ensure_contained_directory(&vault.path().join(".moot"), vault.path())),
        ".moot is not a directory inside the vault"
    );
}

#[cfg(unix)]
#[test]
fn new_lock_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempPath::dir("disk-lock-mode");
    let path = dir.path().join("export-manifest.json.lock");
    drop(vault_kit::test_seams::lock_exclusive(&path).unwrap());
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
}

#[cfg(unix)]
#[test]
fn existing_lock_file_is_not_truncated_and_relocks_after_drop() {
    let dir = TempPath::dir("disk-lock-keep");
    let path = dir.path().join("export-manifest.json.lock");
    std::fs::write(&path, b"held").unwrap();
    drop(vault_kit::test_seams::lock_exclusive(&path).unwrap());
    let again = vault_kit::test_seams::lock_exclusive(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"held");
    drop(again);
}

#[cfg(unix)]
#[test]
fn replaces_existing_contents_and_leaves_only_the_target() {
    let dir = TempPath::dir("disk-replace");
    let path = dir.path().join("export-manifest.json");
    std::fs::write(&path, b"old").unwrap();
    vault_kit::test_seams::replace_export_manifest(&path, b"new", dir.path()).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert_eq!(names(dir.path()), ["export-manifest.json"]);
}

#[cfg(unix)]
#[test]
fn failed_rename_removes_the_temporary_file() {
    let dir = TempPath::dir("disk-replace-fail");
    let path = dir.path().join("export-manifest.json");
    std::fs::create_dir_all(path.join("occupied")).unwrap();
    match vault_kit::test_seams::replace_export_manifest(&path, b"new", dir.path()) {
        Err(VaultKitError::AdapterError(message)) => {
            assert!(message.starts_with("Cannot replace the export manifest: "), "{message}")
        }
        other => panic!("expected AdapterError, got {other:?}"),
    }
    assert_eq!(names(dir.path()), ["export-manifest.json"]);
    assert!(path.join("occupied").is_dir());
}
