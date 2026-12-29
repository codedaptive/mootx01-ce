//! Install key custody: the staging temp. A staging whose close reports an error
//! (C1 for the backup record, C2 for repair), the first error winning in the staging
//! (C3), and every temp name taken (A8).

use crate::test_support::{entry_names, fresh_dir, FIXTURE_RECORD_NAME};
#[cfg(unix)]
use crate::test_support::{
    close_reporting_eio, record_fixture, rename_not_reached, setup, stage_with_close_error, EIO,
    KEY_A, KEY_B,
};
use estate_encryption::{create_backup_temp_with, BackupFileError, BACKUP_TEMP_ATTEMPTS};
#[cfg(unix)]
use estate_encryption::{
    create_install_key, install_key_path, repair_install_key_with, stage_temp_with,
    write_backup_record_file, write_backup_record_with, InstallKeyBackup, MigrationError,
};

// An errno only this program injects, for the staging close tests (C1-C3); the ones
// the unit tests inject too are in tests/test_support/mod.rs. EBADF is no crate
// constant: Darwin and Linux agree on it.
#[cfg(unix)]
const EBADF: i32 = 9;

/// C1: a staging whose close reports an error fails the write. The stage seam
/// is production `stage_temp_with` with a close step that closes the file and
/// reports EIO (`stage_with_close_error`), so the close result is handled by
/// the code that ships. The outcome is `Io(EIO)`; the publish and the rename are
/// never reached; the record name is absent and the folder holds no temp.
/// Through `write_backup_record_with` the same staging is
/// `InstallKeyUnavailable` naming the record, detail
/// `write the key backup: <EIO os text>`.
#[cfg(unix)]
#[test]
fn staging_close_error_is_reported() {
    let folder = fresh_dir("record-file-close-error");

    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &record_fixture(),
        stage_with_close_error,
        |temp, fin| panic!("the link was reached after a failed staging ({temp:?} -> {fin:?})"),
        rename_not_reached,
    )
    .unwrap_err();

    match err {
        BackupFileError::Io(e) => assert_eq!(e.raw_os_error(), Some(EIO), "the staging's errno"),
        other => panic!("a failed staging is Io(EIO): {other:?}"),
    }
    assert!(
        std::fs::symlink_metadata(folder.join(FIXTURE_RECORD_NAME)).is_err(),
        "the record name is absent"
    );
    assert!(entry_names(&folder).is_empty(), "no temp left");

    // The same staging through the record writer the product calls.
    let root = fresh_dir("record-with-close-error");
    let folder = root.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    let err = write_backup_record_with(
        &backup,
        FIXTURE_RECORD_NAME,
        "/estates",
        &KEY_B,
        stage_with_close_error,
        |temp, fin| panic!("the link was reached after a failed staging ({temp:?} -> {fin:?})"),
        rename_not_reached,
    )
    .unwrap_err();
    assert_eq!(
        err,
        MigrationError::InstallKeyUnavailable {
            path: folder.join(FIXTURE_RECORD_NAME).display().to_string(),
            detail: format!("write the key backup: {}", std::io::Error::from_raw_os_error(EIO)),
        }
    );
    assert!(entry_names(&folder).is_empty(), "no record and no temp in the backup folder");
}

/// C3: the first error wins in the staging. The file is opened read-only, so
/// the write fails with EBADF; the close step then closes it and reports EIO.
/// `stage_temp_with` runs the close after the failed write and returns the
/// write's EBADF, not the close's EIO. The file is left empty.
#[cfg(unix)]
#[test]
fn fill_temp_first_error_wins() {
    let dir = fresh_dir("stage-first-error-wins");
    let path = dir.join("staged");
    std::fs::write(&path, b"").unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let closed = std::cell::Cell::new(false);

    let err = stage_temp_with(file, &KEY_A, |file| {
        closed.set(true);
        close_reporting_eio(file)
    })
    .unwrap_err();

    assert!(closed.get(), "the close step runs after a failed write");
    assert_eq!(
        err.raw_os_error(),
        Some(EBADF),
        "the write's EBADF is returned over the close's EIO: {err:?}"
    );
    assert!(std::fs::read(&path).unwrap().is_empty(), "nothing was written");
}

/// A8: every attempt at a free temp name finding its name taken is `Exists`,
/// as the Swift port reports it, never `Io`. The suffix source gives the same
/// eight zero bytes every time and that one temp name is planted, so all
/// `BACKUP_TEMP_ATTEMPTS` opens fail with EEXIST. The planted entry keeps its
/// bytes and nothing else appears in the folder.
#[test]
fn every_temp_name_taken_is_exists() {
    let folder = fresh_dir("record-temp-names-taken");
    let taken = folder.join(format!(".{FIXTURE_RECORD_NAME}.0000000000000000.tmp"));
    std::fs::write(&taken, b"another writer's temp").unwrap();
    let mut draws = 0_u32;

    let result = create_backup_temp_with(&folder, FIXTURE_RECORD_NAME, |suffix| {
        draws += 1;
        *suffix = [0; 8];
        Ok(())
    });

    match result {
        Err(BackupFileError::Exists) => {}
        Err(other) => panic!("every temp name taken is Exists: {other:?}"),
        Ok((path, _)) => panic!("a taken temp name was opened: {path:?}"),
    }
    assert_eq!(draws, BACKUP_TEMP_ATTEMPTS, "one suffix per attempt, every attempt made");
    assert_eq!(std::fs::read(&taken).unwrap(), b"another writer's temp", "the entry is kept");
    assert_eq!(entry_names(&folder), vec![taken.file_name().unwrap().to_os_string()]);
}

/// C2: a repair staging whose close reports an error fails the repair. `db.key`
/// holds 5 bytes and the record holds the key. The stage seam is production
/// `stage_temp_with` with a close step that closes the file and reports EIO
/// (`stage_with_close_error`), as a close(2) that returned a deferred write
/// error would. The repair is `InstallKeyUnavailable` at the key path, detail
/// `repair: <EIO os text>`; the publish is never reached; `db.key` keeps its 5
/// bytes, and no `.db.key.repair-*` entry remains.
#[cfg(unix)]
#[test]
fn repair_staging_close_error_keeps_key_file() {
    let (keys, _, backup) = setup("repair-close-error");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::write(&path, [7; 5]).unwrap();

    let result = repair_install_key_with(
        &keys,
        &backup,
        &key,
        stage_with_close_error,
        |temp, final_path| {
            panic!("the publish was reached after a failed staging ({temp:?} -> {final_path:?})")
        },
    );

    assert_eq!(
        result.unwrap_err(),
        MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: format!("repair: {}", std::io::Error::from_raw_os_error(EIO)),
        }
    );
    assert_eq!(std::fs::read(&path).unwrap(), [7; 5], "db.key keeps its 5 bytes");
    assert_eq!(
        entry_names(&keys),
        vec![std::ffi::OsString::from("db.key")],
        "no repair temp remains in the key directory"
    );
}
