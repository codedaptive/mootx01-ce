//! `read_challenge_file_as`: the challenge read refuses a directory, a
//! symlink and a file owned by another uid.
//!
//! Integration group: it makes the directory, symlink and challenge file in a temporary directory and reads their metadata.

use mootx01_cli::test_support::commands::read_challenge_file_as;
use std::path::Path;

#[cfg(unix)]
const CHALLENGE: &str = "distinctive-secret-challenge";

#[test]
fn challenge_read_refuses_a_directory() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_challenge_file_as(dir.path(), current_uid(dir.path()), 64).is_err());
}

#[cfg(unix)]
fn current_uid(path: &Path) -> u32 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).unwrap().uid()
}
#[cfg(not(unix))]
fn current_uid(_: &Path) -> u32 { 0 }

#[cfg(unix)]
#[test]
fn challenge_read_refuses_symlink() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    let link = dir.path().join("challenge");
    std::fs::write(&target, CHALLENGE).unwrap();
    symlink(&target, &link).unwrap();
    assert!(read_challenge_file_as(&link, current_uid(&target), 64).is_err());
}

#[cfg(unix)]
#[test]
fn challenge_read_refuses_a_file_owned_by_another_uid() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("challenge");
    std::fs::write(&file, CHALLENGE).unwrap();
    let owner = current_uid(&file);
    assert!(read_challenge_file_as(&file, owner.wrapping_add(1), 64).is_err());
}
