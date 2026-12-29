//! `FileVerifierStore`: the verifier file's load limits and formats, and the
//! owner-only file it saves.
//!
//! Integration group: it writes, reads and checks the mode of verifier files in a temporary directory.

use mootx01_cli::community::manager_lane::FileVerifierStore;
use mootx01_cli::community::manager_lane::ManagerLaneVerifier;
use mootx01_cli::community::manager_lane::ManagerLaneVerifierStore;
use std::fs;
use tempfile::tempdir;

const SAMPLE: &str = r#"{"algorithm":"scram-sha-256","iterations":600000,"salt":"AAEC","storedKey":"//4=","serverKey":"ECAw"}"#;

fn expected() -> ManagerLaneVerifier {
    ManagerLaneVerifier { algorithm: "scram-sha-256".into(), iterations: 600_000,
        salt: vec![0, 1, 2], stored_key: vec![255, 254], server_key: vec![16, 32, 48] }
}

#[test]
fn valid_encoding_returns_verifier() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    fs::write(&path, SAMPLE).unwrap();
    assert_eq!(FileVerifierStore::new(path).load().unwrap(), Some(expected()));
}

#[test]
fn verifier_at4096_bytes_is_accepted() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    let mut bytes = SAMPLE.as_bytes().to_vec();
    bytes.resize(4096, b' ');
    fs::write(&path, bytes).unwrap();
    assert_eq!(FileVerifierStore::new(path).load().unwrap(), Some(expected()));
}

#[test]
fn verifier_at4097_bytes_is_rejected() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    let mut bytes = SAMPLE.as_bytes().to_vec();
    bytes.resize(4097, b' ');
    fs::write(&path, bytes).unwrap();
    assert!(FileVerifierStore::new(path).load().is_err());
}

#[test]
fn earlier_verifier_format_is_rejected() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    fs::write(&path, r#"{"algorithm":"scram-sha-256","iterations":600000,"salt":"AQEBAQEBAQEBAQEBAQEBAQ==","derivedKey":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI="}"#).unwrap();
    assert!(FileVerifierStore::new(path).load().is_err());
}

#[test]
fn garbage_is_rejected() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    fs::write(&path, b"not JSON").unwrap();
    assert!(FileVerifierStore::new(path).load().is_err());
}

#[test]
fn absent_file_loads_none() {
    let dir = tempdir().unwrap();
    assert_eq!(FileVerifierStore::new(dir.path().join("absent.json")).load().unwrap(), None);
}

#[cfg(unix)]
#[test]
fn saved_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let path = dir.path().join("verifier.json");
    FileVerifierStore::new(path.clone()).save(expected()).unwrap();
    assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o600);
}
