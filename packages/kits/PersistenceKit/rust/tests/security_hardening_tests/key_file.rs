// codechi:test rit
//! db.key is created atomically, owner-only, and never through a planted symlink.

use crate::common;
use common::ScratchDir;

#[test]
#[cfg(unix)]
fn key_file_permissions_are_0600_at_creation() {
    use persistence_kit::{ensure_install_key, InstallKeyBackup};
    use std::os::unix::fs::PermissionsExt;

    let scratch = ScratchDir::new("pk_keytest");
    let dir = scratch.path().join("estates");
    let backup = InstallKeyBackup::Directory(scratch.path().join("backup"));

    ensure_install_key(&dir, &backup).expect("ensure_install_key must succeed");

    let key_path = dir.join("db.key");
    let meta = std::fs::metadata(&key_path).expect("key file must exist");
    let mode = meta.permissions().mode() & 0o777;
    assert_eq!(
        mode, 0o600,
        "db.key must be 0o600 from creation — got {:#o}",
        mode
    );
}

#[test]
#[cfg(unix)]
fn key_file_creation_refuses_pre_planted_symlink() {
    use persistence_kit::{ensure_install_key, InstallKeyBackup};

    let scratch = ScratchDir::new("pk_symlinktest");
    let dir = scratch.path().join("estates");
    std::fs::create_dir(&dir).expect("create estates dir");
    let backup = InstallKeyBackup::Directory(scratch.path().join("backup"));
    let key_path = dir.join("db.key");

    let nowhere = dir.join("_nonexistent_target");
    std::os::unix::fs::symlink(&nowhere, &key_path)
        .expect("failed to create test symlink");

    let result = ensure_install_key(&dir, &backup);
    let symlink_intact = key_path
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    assert!(
        result.is_err(),
        "ensure_install_key must fail when a symlink already exists at the key path"
    );
    assert!(
        symlink_intact,
        "the pre-planted symlink must still exist after the rejected create"
    );
}
