// codechi:test zut
//! read_install_key refusals (K-2, K-3): an unreadable key file, a link or a directory
//! at the key path, and a key directory that cannot be inspected.

use crate::*;
#[cfg(unix)]
use super::support::*;
use crate::test_support::setup;
#[cfg(unix)]
use crate::test_support::{mode, KEY_A};

#[cfg(unix)]
use std::os::unix::fs::symlink;

/// K-2: a key file the read cannot open is unavailable, with the OS reason, and
/// the file's mode and bytes stay as found. Root reads through chmod 000, so the
/// gate is skipped there.
#[cfg(unix)]
#[test]
fn read_with_an_unreadable_key_file_is_unavailable_and_changes_nothing() {
    if skip_if_root(
        "read_with_an_unreadable_key_file_is_unavailable_and_changes_nothing",
        "chmod 000 does not stop root from reading, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, _folder, _backup) = setup("read-unreadable");
    let path = install_key_path(&keys);
    std::fs::write(&path, KEY_A).unwrap();
    set_mode(&path, 0o000);

    let result = read_install_key(&keys);
    let mode_after = mode(&path);
    // Restored before any assertion, so a failed assertion leaves the file readable.
    set_mode(&path, 0o600);
    assert_eq!(mode_after, 0o000, "the unreadable file's mode must not change");
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "the file's bytes must not change");

    match result.unwrap_err() {
        MigrationError::InstallKeyUnavailable { path: p, detail } => {
            assert_eq!(p, path.display().to_string());
            assert!(detail.starts_with("the key file cannot be read: "), "{detail}");
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
}

/// K-2: a link at the key path is refused and never followed, even when its
/// target is a valid key. The link and the target are both left as they were.
#[cfg(unix)]
#[test]
fn read_refuses_a_symbolic_link_at_the_key_path_and_never_follows_it() {
    let (keys, _folder, _backup) = setup("read-link");
    let root = keys.parent().unwrap().to_path_buf();
    let target = root.join("elsewhere.key");
    std::fs::write(&target, KEY_A).unwrap();
    let path = install_key_path(&keys);
    symlink(&target, &path).unwrap();

    assert_eq!(
        read_install_key(&keys).unwrap_err(),
        MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: "symbolic link".to_string(),
        }
    );
    assert!(
        std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink(),
        "the link must still be a link"
    );
    assert_eq!(std::fs::read_link(&path).unwrap(), target, "the link's target must not change");
    assert_eq!(std::fs::read(&target).unwrap(), KEY_A, "the target's bytes must not change");
}

/// K-2: a directory at the key path is refused and left in place.
#[test]
fn read_refuses_a_directory_at_the_key_path_and_leaves_it() {
    let (keys, _folder, _backup) = setup("read-dir");
    let path = install_key_path(&keys);
    std::fs::create_dir(&path).unwrap();

    assert_eq!(
        read_install_key(&keys).unwrap_err(),
        MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: "directory".to_string(),
        }
    );
    assert!(
        std::fs::symlink_metadata(&path).unwrap().is_dir(),
        "the directory must still be there"
    );
}

/// The parent of the key path cannot be inspected: the read is unavailable with
/// an `inspect:` detail, and the directory's mode is restored before any
/// assertion. Root inspects through chmod 000, so the gate is skipped there.
#[cfg(unix)]
#[test]
fn read_with_an_uninspectable_key_directory_is_unavailable_with_an_inspect_detail() {
    if skip_if_root(
        "read_with_an_uninspectable_key_directory_is_unavailable_with_an_inspect_detail",
        "chmod 000 does not stop root from inspecting, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, _folder, _backup) = setup("read-locked-key-dir");
    let path = install_key_path(&keys);
    std::fs::write(&path, KEY_A).unwrap();
    let original = mode(&keys);
    set_mode(&keys, 0o000);

    let result = read_install_key(&keys);
    set_mode(&keys, original);

    match result.unwrap_err() {
        MigrationError::InstallKeyUnavailable { path: p, detail } => {
            assert_eq!(p, path.display().to_string());
            assert!(detail.starts_with("inspect: "), "{detail}");
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "the key file must not change");
}
