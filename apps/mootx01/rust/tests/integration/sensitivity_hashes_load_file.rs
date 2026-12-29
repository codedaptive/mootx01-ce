//! `sensitivity_hashes::load`: a legacy four-key file loads both tiers, an
//! absent file is both tiers sealed, and corrupt JSON, an unknown version or a
//! malformed salt/hash pair is `LoadError::Corrupt`. The save half is
//! `sensitivity_hashes_save_file.rs`.
//!
//! Integration group: every test creates real files in a scratch directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use mootx01_cli::core::sensitivity_hashes::{
    hashes_path, hex_enc, load, LoadError, SensitivityHashes, TierHash, HASH_LEN, SALT_LEN,
};
use std::path::Path;

fn pair(salt: u8, hash: u8) -> TierHash {
    TierHash { salt: [salt; SALT_LEN], hash: [hash; HASH_LEN] }
}

/// A four-key version-1 file loads with both tiers set.
#[test]
fn legacy_four_key_file_loads() {
    let dir = tempfile::tempdir().expect("tempdir");
    let json = serde_json::json!({
        "version": 1,
        "restricted_salt": hex_enc(&[0x10u8; SALT_LEN]),
        "restricted_hash": hex_enc(&[0x11u8; HASH_LEN]),
        "secret_salt":     hex_enc(&[0x20u8; SALT_LEN]),
        "secret_hash":     hex_enc(&[0x21u8; HASH_LEN]),
    });
    std::fs::write(hashes_path(dir.path()), serde_json::to_string_pretty(&json).unwrap()).unwrap();
    let loaded = load(dir.path()).expect("load");
    assert_eq!(loaded.restricted, Some(pair(0x10, 0x11)));
    assert_eq!(loaded.secret, Some(pair(0x20, 0x21)));
}

/// Missing file → both tiers sealed, not an error.
#[test]
fn load_absent_file_is_both_tiers_sealed() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert_eq!(load(dir.path()).expect("absent is not an error"), SensitivityHashes::default());
}

fn assert_corrupt(dir: &Path) {
    match load(dir) {
        Err(LoadError::Corrupt(_)) => {}
        other => panic!("expected Corrupt, got {other:?}"),
    }
}

/// Corrupt JSON → Corrupt, never "not configured".
#[test]
fn load_corrupt_json_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(hashes_path(dir.path()), b"not json").unwrap();
    assert_corrupt(dir.path());
}

/// Wrong schema version → Corrupt.
#[test]
fn load_unknown_version_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let json = serde_json::json!({
        "version": 999,
        "restricted_salt": hex_enc(&[0u8; SALT_LEN]),
        "restricted_hash": hex_enc(&[0u8; HASH_LEN]),
        "secret_salt":     hex_enc(&[0u8; SALT_LEN]),
        "secret_hash":     hex_enc(&[0u8; HASH_LEN]),
    });
    std::fs::write(hashes_path(dir.path()), serde_json::to_string(&json).unwrap()).unwrap();
    assert_corrupt(dir.path());
}

/// Half a pair, a short hash, bad hex, or a missing version → Corrupt.
#[test]
fn load_malformed_pairs_are_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cases = [
        serde_json::json!({ "version": 1, "secret_salt": hex_enc(&[0u8; SALT_LEN]) }),
        serde_json::json!({ "version": 1,
            "secret_salt": hex_enc(&[0u8; SALT_LEN]), "secret_hash": hex_enc(&[0u8; 4]) }),
        serde_json::json!({ "version": 1,
            "secret_salt": "zz".repeat(SALT_LEN), "secret_hash": hex_enc(&[0u8; HASH_LEN]) }),
        serde_json::json!({ "restricted_salt": hex_enc(&[0u8; SALT_LEN]) }),
    ];
    for case in cases {
        std::fs::write(hashes_path(dir.path()), serde_json::to_string(&case).unwrap()).unwrap();
        assert_corrupt(dir.path());
    }
}
