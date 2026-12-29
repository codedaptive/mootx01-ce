//! `sensitivity_hashes::save`: the sidecar round-trips through `load`, a
//! sealed tier writes no keys, the saved file is a regular 0600 file even over
//! a stale wide staging file or a staging symlink, and a data directory that
//! is a file is an error that leaves it untouched. The load half is
//! `sensitivity_hashes_load_file.rs`.
//!
//! Integration group: every test creates real files in a scratch directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use mootx01_cli::core::sensitivity_hashes::{hashes_path, load, save, SensitivityHashes, TierHash, HASH_LEN, SALT_LEN};

fn pair(salt: u8, hash: u8) -> TierHash {
    TierHash { salt: [salt; SALT_LEN], hash: [hash; HASH_LEN] }
}

/// Save and load round-trip preserves both tiers exactly.
#[test]
fn save_load_round_trip() {
    let dir = tempfile::tempdir().expect("tempdir");
    let hashes = SensitivityHashes {
        restricted: Some(pair(0xAA, 0xBB)),
        secret: Some(pair(0xCC, 0xDD)),
    };
    save(dir.path(), &hashes).expect("save");
    assert_eq!(load(dir.path()).expect("load"), hashes);
    assert!(!dir.path().join("sensitivity_hashes.json.tmp").exists(), "staging file renamed away");
}

/// A sealed tier writes no keys and reloads sealed; the set tier survives.
#[test]
fn save_writes_only_present_tiers() {
    let dir = tempfile::tempdir().expect("tempdir");
    let hashes = SensitivityHashes { restricted: None, secret: Some(pair(0x01, 0x02)) };
    save(dir.path(), &hashes).expect("save");
    let text = std::fs::read_to_string(hashes_path(dir.path())).unwrap();
    assert!(!text.contains("restricted_"), "sealed tier has no keys: {text}");
    assert_eq!(load(dir.path()).expect("load"), hashes);
}

/// A stale staging file left at a wider mode does not widen the saved
/// sidecar: the save still lands at 0600.
#[cfg(unix)]
#[test]
fn save_lands_at_0600_over_a_stale_wide_staging_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("tempdir");
    let staging = dir.path().join("sensitivity_hashes.json.tmp");
    std::fs::write(&staging, b"stale").unwrap();
    std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o644)).unwrap();
    let hashes = SensitivityHashes { restricted: None, secret: Some(pair(0x05, 0x06)) };
    save(dir.path(), &hashes).expect("save");
    let meta = std::fs::symlink_metadata(hashes_path(dir.path())).unwrap();
    assert!(meta.file_type().is_file(), "the sidecar is a regular file");
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    assert_eq!(load(dir.path()).expect("load"), hashes);
}

/// A symlink planted at the staging path is not written through: its
/// target is untouched and the sidecar is a regular file.
#[cfg(unix)]
#[test]
fn save_does_not_write_through_a_staging_symlink() {
    let dir = tempfile::tempdir().expect("tempdir");
    let canary = dir.path().join("canary");
    std::fs::write(&canary, b"canary").unwrap();
    std::os::unix::fs::symlink(&canary, dir.path().join("sensitivity_hashes.json.tmp")).unwrap();
    let hashes = SensitivityHashes { restricted: None, secret: Some(pair(0x07, 0x08)) };
    save(dir.path(), &hashes).expect("save");
    assert_eq!(std::fs::read(&canary).unwrap(), b"canary", "symlink target untouched");
    let meta = std::fs::symlink_metadata(hashes_path(dir.path())).unwrap();
    assert!(meta.file_type().is_file(), "the sidecar is a regular file, not the symlink");
    assert_eq!(load(dir.path()).expect("load"), hashes);
}

#[test]
fn owner_only_hash_save_returns_error_when_data_dir_is_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("not-a-directory");
    std::fs::write(&data_dir, b"untouched").unwrap();
    assert!(save(&data_dir, &SensitivityHashes::default()).is_err());
    assert_eq!(std::fs::read(&data_dir).unwrap(), b"untouched");
    let entries: Vec<_> = std::fs::read_dir(dir.path()).unwrap()
        .map(|entry| entry.unwrap().path()).collect();
    assert_eq!(entries, vec![data_dir]);
}
