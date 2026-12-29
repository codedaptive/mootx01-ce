// codechi:test zut
//! R-78: the order of the create's checks, and what the key-directory scan reads.

use crate::*;
use super::support::*;
use crate::test_support::{fresh_dir, setup, KEY_A};
use std::path::Path;

/// A key directory that does not exist holds nothing, so create makes the
/// directory and the key as it does today. A missing directory is ENOENT on
/// the listing, which the scan reads as empty.
#[test]
fn create_makes_an_absent_key_directory_and_keys_it_as_before() {
    let root = fresh_dir("r78-absent");
    let keys = root.join("estates");
    let folder = root.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    assert!(std::fs::symlink_metadata(&keys).is_err(), "test premise: no key directory");

    assert_key_created(&keys, &folder, &backup);
}

/// An existing key file keeps its own error over an encrypted estate, because
/// the key path is checked first (step 1).
#[test]
fn create_keeps_the_existing_key_error_over_an_encrypted_estate() {
    let (keys, folder, backup) = setup("r78-key");
    let path = install_key_path(&keys);
    std::fs::write(&path, KEY_A).unwrap();
    std::fs::write(keys.join("estate.json"), manifest("encrypted")).unwrap();
    std::fs::write(keys.join("estate.sqlite"), ciphertext_bytes()).unwrap();

    assert_eq!(
        create_refusal(&keys, &backup),
        MigrationError::InstallKeyExists { path: path.display().to_string() }
    );
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "the key file is untouched");
    assert!(std::fs::symlink_metadata(&folder).is_err(), "no backup folder is created");
}

/// An existing backup record keeps its own error over an encrypted estate,
/// because the record is checked before the scan (step 2).
#[test]
fn create_keeps_the_existing_record_error_over_an_encrypted_estate() {
    let (keys, folder, backup) = setup("r78-record");
    establish(&keys, &backup, &KEY_A);
    let path = install_key_path(&keys);
    let record = record_path(&folder, &keys);
    let record_before = std::fs::read(&record).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::write(keys.join("estate.sqlite"), ciphertext_bytes()).unwrap();

    assert_eq!(
        create_refusal(&keys, &backup),
        MigrationError::InstallKeyExists { path: record.display().to_string() }
    );
    assert!(std::fs::symlink_metadata(&path).is_err(), "no key file is created");
    assert_eq!(std::fs::read(&record).unwrap(), record_before, "the record is unchanged");
}

/// A key directory that cannot be listed (mode 0300: search and write, no
/// read) is refused as `InstallKeyUnavailable` naming the DIRECTORY. Search is
/// granted, so the key path's `lstat` still gives ENOENT and the listing is the
/// only failure. Root reads a 0300 directory, so the test is skipped as root.
#[cfg(unix)]
#[test]
fn create_refuses_an_unlistable_key_directory_and_writes_nothing() {
    if skip_if_root(
        "create_refuses_an_unlistable_key_directory_and_writes_nothing",
        "a 0300 directory is listable by root, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, folder, backup) = setup("r78-unlistable");
    set_mode(&keys, 0o300);
    let result = create_install_key(&keys, &backup);
    // Restored before any assertion, so a failed assertion cannot leave the
    // directory unreadable for the temp-dir cleanup.
    set_mode(&keys, 0o700);

    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, keys.display().to_string());
            assert!(detail.starts_with("list the key directory: "), "{detail}");
        }
        // A key returned here is not printed: the test key must not reach the log.
        Ok(_) => panic!("an unlistable key directory must stop the create, but it returned a key"),
        Err(other) => panic!("an unlistable key directory stops the create: {other:?}"),
    }
    assert_nothing_written(&keys, &folder);
}

/// The entry named is the lowest blocking one by raw name bytes, not the first
/// the listing returns: `b.sqlite` is written first and `a.sqlite` is named;
/// `estate.json` sorts before `estate.sqlite` and is named when both block.
#[test]
fn create_names_the_lowest_blocking_entry_by_name_bytes() {
    let (keys, folder, backup) = setup("r78-lowest");
    std::fs::write(keys.join("b.sqlite"), ciphertext_bytes()).unwrap();
    std::fs::write(keys.join("a.sqlite"), ciphertext_bytes()).unwrap();
    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "a.sqlite"));

    let (keys, folder, backup) = setup("r78-lowest-manifest");
    std::fs::write(keys.join("estate.sqlite"), ciphertext_bytes()).unwrap();
    std::fs::write(keys.join("estate.json"), manifest("encrypted")).unwrap();
    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "estate.json"));
    assert_nothing_written(&keys, &folder);
}

/// A zero-length estate database whose `-wal` holds bytes is not empty: SQLite
/// would replay the WAL into it, so it classifies `Ciphertext` (R-55). The
/// database is named, never its sidecar, and the sidecar is left as found.
#[test]
fn create_refuses_a_zero_length_estate_database_whose_wal_holds_bytes() {
    let (keys, folder, backup) = setup("r78-zero-wal");
    std::fs::write(keys.join("estate.sqlite"), b"").unwrap();
    std::fs::write(keys.join("estate.sqlite-wal"), ciphertext_bytes()).unwrap();

    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "estate.sqlite"));
    assert_nothing_written(&keys, &folder);
    assert_eq!(std::fs::read(keys.join("estate.sqlite-wal")).unwrap(), ciphertext_bytes());
}

/// An estate in a SUBDIRECTORY does not block: its key is the `db.key` beside
/// its own database, not this directory's key, so the scan does not descend.
#[test]
fn create_keys_a_directory_whose_subdirectory_holds_an_encrypted_estate() {
    let (keys, folder, backup) = setup("r78-subdir");
    let estate = keys.join("default");
    std::fs::create_dir(&estate).unwrap();
    std::fs::write(estate.join("estate.json"), manifest("encrypted")).unwrap();
    std::fs::write(estate.join("estate.sqlite"), ciphertext_bytes()).unwrap();

    assert_key_created(&keys, &folder, &backup);
}

/// Only `.sqlite` names are candidates, so a ciphertext `a.sqlite3` and `a.db`,
/// which sort before `b.sqlite`, are not named. The scan names the lowest
/// candidate by raw name bytes, `b.sqlite`.
#[test]
fn the_scan_names_the_lowest_sqlite_candidate_and_skips_sqlite3_and_db_files() {
    let (keys, _folder, _backup) = setup("r78-scan-order");
    std::fs::write(keys.join("a.sqlite3"), ciphertext_bytes()).unwrap();
    std::fs::write(keys.join("a.db"), ciphertext_bytes()).unwrap();
    std::fs::write(keys.join("b.sqlite"), ciphertext_bytes()).unwrap();
    assert_eq!(encrypted_estate_in(&keys).unwrap(), Some("b.sqlite".to_string()));
}

/// A key directory that does not exist holds no estate: `None`, not an error.
#[test]
fn the_scan_of_a_missing_directory_finds_nothing() {
    let (keys, _folder, _backup) = setup("r78-scan-missing");
    assert_eq!(encrypted_estate_in(&keys.join("absent")).unwrap(), None);
}

/// The empty path is listed as the current directory, exactly as `.` is
/// (AMBER 3: GeniusLocusKit passes `database.parent()`, which is "" for a bare
/// file name). `read_dir("")` fails with ENOENT, which the scan would read as
/// "holds nothing", so this mapping is what makes "" scan at all.
#[test]
fn the_scan_lists_the_empty_path_as_the_current_directory() {
    assert_eq!(scan_directory(Path::new("")), Path::new("."));
    assert_eq!(scan_directory(Path::new("/k")), Path::new("/k"));
    assert_eq!(encrypted_estate_in(Path::new("")).unwrap(), encrypted_estate_in(Path::new(".")).unwrap());
}
