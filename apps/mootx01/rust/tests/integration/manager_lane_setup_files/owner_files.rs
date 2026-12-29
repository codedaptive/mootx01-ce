//! `OwnerFiles`: the setup command's port and challenge file reads.
//!
//! Integration group: it writes and reads the port and challenge files in a temporary directory.

use mootx01_cli::commands::manager_lane_setup::SetupFiles;
use mootx01_cli::test_support::commands::OwnerFiles;
use std::fs;
use tempfile::tempdir;

fn files(dir: &std::path::Path) -> OwnerFiles {
    OwnerFiles { port: dir.join("manager-lane-setup.port"), challenge: dir.join("manager-lane-setup.challenge") }
}

#[test]
fn missing_port_file_is_none() {
    let dir = tempdir().unwrap();
    assert_eq!(files(dir.path()).read_port(16).unwrap(), None);
}

#[test]
fn port_read_stops_at_the_limit() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("manager-lane-setup.port"), b"12345678901234567890").unwrap();
    assert_eq!(files(dir.path()).read_port(16).unwrap(), Some(b"1234567890123456".to_vec()));
}

#[test]
fn own_challenge_file_is_read() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("manager-lane-setup.challenge"), b"challenge-value").unwrap();
    assert_eq!(files(dir.path()).read_challenge(64).unwrap(), b"challenge-value".to_vec());
}

#[test]
fn challenge_over_the_limit_is_refused() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("manager-lane-setup.challenge"), [b'a'; 65]).unwrap();
    assert!(files(dir.path()).read_challenge(64).is_err());
}
