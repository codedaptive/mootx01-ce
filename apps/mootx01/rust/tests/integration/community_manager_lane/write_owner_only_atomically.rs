//! `write_owner_only_atomically`: the whole contents written and replaced,
//! with mode 0600; on Unix, a path whose parent folder is missing fails as
//! `call: "open"` with ENOENT and creates nothing; on Windows, a missing
//! containing folder fails as `call: "owner-only access list"` with code 2,
//! and a missing folder above it fails the same way with code 3; both create nothing.
//!
//! Integration group: it writes, reads and checks the mode of files in a temporary directory.

use mootx01_cli::test_support::community::manager_lane::write_owner_only_atomically;
use std::fs;
use tempfile::tempdir;

#[test]
fn writes_and_replaces_the_complete_contents() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    write_owner_only_atomically(&path, b"first").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"first");
    write_owner_only_atomically(&path, b"second").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"second");
}

#[cfg(unix)]
#[test]
fn created_file_has_mode_0600() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let path = dir.path().join("secret");
    write_owner_only_atomically(&path, b"secret").unwrap();
    assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o600);
}

#[cfg(unix)]
#[test]
fn missing_parent_folder_fails_at_open_and_creates_nothing() {
    use mootx01_cli::community::manager_lane::ManagerLaneFileError;
    let dir = tempdir().unwrap();
    let path = dir.path().join("missing").join("secret");
    assert_eq!(
        write_owner_only_atomically(&path, b"secret"),
        Err(ManagerLaneFileError { call: "open", code: libc::ENOENT })
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[cfg(windows)]
#[test]
fn missing_folders_fail_as_owner_only_access_list_with_their_os_code_and_create_nothing() {
    use mootx01_cli::community::manager_lane::ManagerLaneFileError;
    for (row, components, code) in [
        ("missing containing folder", &["missing", "secret"][..], 2),
        ("missing folder above containing folder", &["missing", "deeper", "secret"][..], 3),
    ] {
        let dir = tempdir().unwrap();
        let path = components.iter().fold(dir.path().to_path_buf(), |path, component| path.join(component));
        assert_eq!(
            write_owner_only_atomically(&path, b"secret"),
            Err(ManagerLaneFileError { call: "owner-only access list", code }),
            "{row}"
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0, "{row}");
    }
}
