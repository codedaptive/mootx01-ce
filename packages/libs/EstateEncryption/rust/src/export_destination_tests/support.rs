//! What the destination-guard vectors share: the key, the refusal details, the source
//! fixtures and the checks that record a failure instead of panicking.

use crate::test_support::entry_names;
use crate::*;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The byte every key in this file is made of. Its hex is `abab...`, so a
/// substring check against that hex means something.
pub(super) const KEY_BYTE: u8 = 0xAB;

/// A key of the length the export accepts.
pub(super) const KEY: [u8; INSTALL_KEY_BYTE_COUNT] = [KEY_BYTE; INSTALL_KEY_BYTE_COUNT];

/// The detail of the attach refusal when the destination names the source file.
pub(super) const SAME_FILE: &str = "the destination is the source database";

/// The detail of the attach refusal when anything is already at the destination.
pub(super) const EXISTS: &str = "the destination already exists";

/// A plaintext estate with three rows, written with no key and no WAL, so its main
/// file opens with the plaintext SQLite header and classifies as `Plaintext`.
pub(super) fn plaintext_source(dir: &Path) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "CREATE TABLE drawers (id TEXT PRIMARY KEY);
         INSERT INTO drawers VALUES ('a'), ('b'), ('c');",
    )
    .unwrap();
    drop(conn);
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the source fixture must be a plaintext estate"
    );
    path
}

/// `path` with `suffix` appended to its file name, as SQLite names a sibling
/// (`export.sqlite-wal`).
pub(super) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// The attach-step refusal for `detail`. Built directly, so the expected value does
/// not depend on the `sqlite_error` helper the code under test uses.
fn attach_refusal(detail: &str) -> MigrationError {
    MigrationError::Sqlite {
        step: "attach".into(),
        detail: detail.into(),
    }
}

/// Records a failure unless `result` is exactly the attach refusal for `detail`,
/// and its Display text is the contract's line, byte for byte.
pub(super) fn check_attach_refusal(result: &MigrationResult<()>, detail: &str, failures: &mut Vec<String>) {
    let expected = attach_refusal(detail);
    let display = format!("estate encryption attach failed: {detail}");
    match result {
        Err(e) if *e == expected && e.to_string() == display => {}
        other => failures.push(format!(
            "expected {expected:?} displayed as {display:?}, got {other:?}"
        )),
    }
}

/// Records a failure unless `path` still holds exactly the bytes `before`. A file
/// that was removed or cannot be read is reported as a failure, not a panic, so
/// the other checks in the same test still run.
pub(super) fn check_bytes_unchanged(path: &Path, before: &[u8], failures: &mut Vec<String>) {
    match std::fs::read(path) {
        Ok(bytes) if bytes == before => {}
        Ok(bytes) => failures.push(format!(
            "{} changed: {} bytes became {} bytes",
            path.display(),
            before.len(),
            bytes.len()
        )),
        Err(e) => failures.push(format!("{} is unreadable after the call: {e}", path.display())),
    }
}

/// Records a failure unless `path` still classifies as a plaintext estate.
pub(super) fn check_still_plaintext(path: &Path, failures: &mut Vec<String>) {
    let state = detect_estate_file_state(path);
    if state != EstateFileState::Plaintext {
        failures.push(format!("{} classifies as {state:?}, not Plaintext", path.display()));
    }
}

/// Records a failure unless `dir` holds exactly the entries in `before`. This is
/// the check that catches a file created or removed beside the destination,
/// including a `-wal` or `-shm` the call should not have made.
pub(super) fn check_entries_unchanged(dir: &Path, before: &[OsString], failures: &mut Vec<String>) {
    let after = entry_names(dir);
    if after != before {
        failures.push(format!(
            "directory entries changed: before {before:?}, after {after:?}"
        ));
    }
}

/// A WAL-mode plaintext source with its siblings gone: checkpointed and closed, so
/// SQLite has removed its `-wal` and `-shm`. The file header magic is unchanged, so
/// the source still classifies as plaintext.
pub(super) fn wal_source_without_siblings(dir: &Path) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE drawers (id TEXT PRIMARY KEY);
         INSERT INTO drawers VALUES ('a'), ('b'), ('c');
         PRAGMA wal_checkpoint(TRUNCATE);",
    )
    .unwrap();
    drop(conn);
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(
            std::fs::symlink_metadata(with_suffix(&path, suffix)).is_err(),
            "the source fixture must leave no {suffix} behind"
        );
    }
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the WAL source fixture must be a plaintext estate"
    );
    path
}
