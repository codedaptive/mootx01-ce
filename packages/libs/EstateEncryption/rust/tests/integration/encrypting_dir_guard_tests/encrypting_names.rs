//! T1 to T4: a directory at `<estate>.encrypting` or `<estate>.encrypting-journal` is
//! refused before anything is removed or the daemon is touched, and is kept.

use super::support::{
    assert_directory_refusal, assert_planted_directory_intact, directory_refusal_text,
    planted_directory, recording_daemon, retain_trash, ESTATE, KEY,
};
use crate::test_support::{entry_names, make_plaintext_estate, Scratch};
use estate_encryption::*;

/// The bytes of a regular file planted at a name that `remove_database` clears (the
/// `-wal` sibling in T1, the `.encrypting` copy in T2). The guard must refuse before
/// that removal runs, so the file must still hold these bytes after the refusal. A file
/// that is gone shows the removal ran first.
const SIDE_FILE: &[u8] = b"a regular file beside a directory that must survive";

/// T1. A directory at `<estate>.encrypting`, holding a file, makes `migrate` refuse
/// with `EncryptingPathIsDirectory` naming that directory. The directory and its file
/// are intact, the parent's entries are the same, the estate's bytes are the same,
/// and the daemon is never queried, stopped or started.
///
/// A regular file with `SIDE_FILE` is also planted at `<estate>.encrypting-wal`. The
/// removal clears that name, so the file survives only if the guard refuses before the
/// removal runs. A guard moved below `remove_database` would still refuse, but the file
/// would be gone.
#[test]
fn t01_directory_at_encrypting_refuses_and_is_kept() {
    let scratch = Scratch::new("t1-encrypting-dir");
    let estate = make_plaintext_estate(scratch.path(), 20);
    let copy_dir = scratch.path().join("estate.sqlite.encrypting");
    planted_directory(&copy_dir);
    let side_file = scratch.path().join("estate.sqlite.encrypting-wal");
    std::fs::write(&side_file, SIDE_FILE).expect("write the side file");
    let estate_bytes = std::fs::read(&estate).expect("read the estate");
    let listing_before = entry_names(scratch.path());
    let (daemon, log) = recording_daemon();

    let result = migrate(&estate, &KEY, &daemon, &default_trash());

    assert_directory_refusal(result, &copy_dir);
    assert_planted_directory_intact(&copy_dir);
    assert_eq!(
        std::fs::read(&side_file).expect("the side file at <estate>.encrypting-wal must still exist"),
        SIDE_FILE,
        "the regular file at <estate>.encrypting-wal must keep its bytes"
    );
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the parent's entries must not change"
    );
    assert_eq!(
        std::fs::read(&estate).expect("read the estate"),
        estate_bytes,
        "the estate's bytes must not change"
    );
    let seen = log.lock().unwrap().clone();
    assert!(
        seen.is_empty(),
        "the daemon must not be queried, stopped or started: {seen:?}"
    );
}

/// T2. The same refusal for a directory at `<estate>.encrypting-journal`. The guard
/// checks `<estate>.encrypting` first, finds a regular file there, and passes it over
/// (it is a stale copy, not a directory). It then reaches the journal name and refuses
/// with that one, and the same intact-state checks hold.
///
/// The regular file at `<estate>.encrypting` holds `SIDE_FILE`. `remove_database` clears
/// that name, so the file survives only if the guard refuses before the removal runs. A
/// guard moved below `remove_database` would still refuse, but the file would be gone.
#[test]
fn t02_directory_at_encrypting_journal_refuses_and_is_kept() {
    let scratch = Scratch::new("t2-journal-dir");
    let estate = make_plaintext_estate(scratch.path(), 20);
    let journal_dir = scratch.path().join("estate.sqlite.encrypting-journal");
    planted_directory(&journal_dir);
    let copy_file = scratch.path().join("estate.sqlite.encrypting");
    std::fs::write(&copy_file, SIDE_FILE).expect("write the regular file at the copy name");
    let estate_bytes = std::fs::read(&estate).expect("read the estate");
    let listing_before = entry_names(scratch.path());
    let (daemon, log) = recording_daemon();

    let result = migrate(&estate, &KEY, &daemon, &default_trash());

    assert_directory_refusal(result, &journal_dir);
    assert_planted_directory_intact(&journal_dir);
    assert_eq!(
        std::fs::read(&copy_file).expect("the regular file at <estate>.encrypting must still exist"),
        SIDE_FILE,
        "the regular file at <estate>.encrypting must keep its bytes"
    );
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the parent's entries must not change"
    );
    assert_eq!(
        std::fs::read(&estate).expect("read the estate"),
        estate_bytes,
        "the estate's bytes must not change"
    );
    let seen = log.lock().unwrap().clone();
    assert!(
        seen.is_empty(),
        "the daemon must not be queried, stopped or started: {seen:?}"
    );
}

/// T3. Directories at both `<estate>.encrypting` and `<estate>.encrypting-journal`.
/// The guard checks the copy name first, so the refusal names `<estate>.encrypting`,
/// and both directories are left intact.
#[test]
fn t03_directories_at_both_names_name_the_copy_path() {
    let scratch = Scratch::new("t3-both-dirs");
    let estate = make_plaintext_estate(scratch.path(), 20);
    let copy_dir = scratch.path().join("estate.sqlite.encrypting");
    let journal_dir = scratch.path().join("estate.sqlite.encrypting-journal");
    planted_directory(&copy_dir);
    planted_directory(&journal_dir);
    let estate_bytes = std::fs::read(&estate).expect("read the estate");
    let listing_before = entry_names(scratch.path());
    let (daemon, log) = recording_daemon();

    let result = migrate(&estate, &KEY, &daemon, &default_trash());

    assert_directory_refusal(result, &copy_dir);
    assert_planted_directory_intact(&copy_dir);
    assert_planted_directory_intact(&journal_dir);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the parent's entries must not change"
    );
    assert_eq!(
        std::fs::read(&estate).expect("read the estate"),
        estate_bytes,
        "the estate's bytes must not change"
    );
    let seen = log.lock().unwrap().clone();
    assert!(
        seen.is_empty(),
        "the daemon must not be queried, stopped or started: {seen:?}"
    );
}

/// T4. `migrate` refuses a directory at `<estate>.encrypting` with the pinned refusal:
/// the error names the copy path, and its Display text is the pinned line. No estate
/// file is planted because the guard refuses before opening it. The fixed-path half
/// of T4 is the unit test `t04_refusal_message_is_pinned_verbatim`.
#[test]
fn t04_migrate_returns_the_pinned_refusal() {
    let scratch = Scratch::new("t4-refusal-message");
    let copy = scratch.path().join("estate.sqlite.encrypting");
    planted_directory(&copy);
    let err = migrate(&scratch.path().join(ESTATE), &KEY, &DaemonControl::none(), &retain_trash())
        .expect_err("a directory at the copy path must refuse migration");
    assert_eq!(
        err,
        MigrationError::EncryptingPathIsDirectory { path: copy.display().to_string() },
        "the refusal must name the copy path"
    );
    assert_eq!(err.to_string(), directory_refusal_text(&copy), "migrate must return the pinned line");
}
