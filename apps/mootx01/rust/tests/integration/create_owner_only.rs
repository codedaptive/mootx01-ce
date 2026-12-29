//! `create_owner_only` (S-558): a new file is created writable and private
//! (0600 on Unix), an existing file or a link at the path is refused and left
//! as it was, and a missing parent directory is reported.
//!
//! Integration group: every test creates real files in a scratch directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use mootx01_cli::core::create_owner_only::create_owner_only;
use std::io::{ErrorKind, Write};

#[test]
fn owner_only_create_returns_a_writable_new_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private");
    let mut file = create_owner_only(&path).unwrap();
    file.write_all(b"private bytes").unwrap();
    drop(file);
    assert_eq!(std::fs::read(path).unwrap(), b"private bytes");
}

#[cfg(unix)]
#[test]
fn owner_only_create_sets_private_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private");
    create_owner_only(&path).unwrap();
    assert_eq!(std::fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn owner_only_create_rejects_an_existing_file_without_changing_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("existing");
    std::fs::write(&path, b"original").unwrap();
    assert_eq!(create_owner_only(&path).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read(path).unwrap(), b"original");
}

#[cfg(unix)]
#[test]
fn owner_only_create_leaves_existing_permissions_unchanged() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("existing");
    std::fs::write(&path, b"original").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(create_owner_only(&path).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(std::fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o644);
}

#[cfg(unix)]
#[test]
fn owner_only_create_rejects_symlinks_without_touching_targets() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("existing-target");
    let missing = dir.path().join("missing-target");
    std::fs::write(&existing, b"original").unwrap();
    for (name, target) in [("existing-link", &existing), ("missing-link", &missing)] {
        let link = dir.path().join(name);
        symlink(target, &link).unwrap();
        assert!(create_owner_only(&link).is_err());
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    }
    assert_eq!(std::fs::read(existing).unwrap(), b"original");
    assert!(!missing.exists());
}

#[test]
fn owner_only_create_reports_a_missing_parent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing").join("private");
    assert_eq!(create_owner_only(&path).unwrap_err().kind(), ErrorKind::NotFound);
    assert!(!path.exists());
}
