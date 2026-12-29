//! Install key custody: the backup record's no-replace rename never replaces an
//! entry (F1 V4), refuses where it is unsupported (F1 V5), and fails on any other
//! error (F1 V6).

use crate::test_support::{
    entry_names, fresh_dir, record_fixture, EIO, EOPNOTSUPP, ENOTSUP, EPERM, FIXTURE_RECORD_NAME,
    KEY_B,
};
// EINVAL and ENOSYS are the crate's own (`rename_errno`), so the refusal vectors
// inject exactly the values the classification reads. The errno is injected as a raw
// OS error; the classification reads the raw value, not the error kind.
use estate_encryption::{
    backup_links_unsupported, rename_no_replace, stage_temp, write_backup_record_file,
    write_backup_record_with, BackupFileError, InstallKeyBackup, MigrationError, EINVAL, ENOSYS,
};

use std::os::unix::fs::symlink;

/// F1 V4: the rename never replaces an entry. With the link failing EPERM and
/// the production `rename_no_replace`, a regular record with other bytes at the
/// name is `Exists` and keeps its bytes; a dangling symlink at the name is
/// `Exists`, still a link to its original target, which stays absent. No temp
/// is left in either case.
#[cfg(unix)]
#[test]
fn rename_refuses_existing_record() {
    let folder = fresh_dir("rename-existing-regular");
    let record = folder.join(FIXTURE_RECORD_NAME);
    let planted = b"planted by another writer".to_vec();
    std::fs::write(&record, &planted).unwrap();

    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &record_fixture(),
        stage_temp,
        |_temp, _fin| Err(std::io::Error::from_raw_os_error(EPERM)),
        rename_no_replace,
    )
    .unwrap_err();

    assert!(matches!(err, BackupFileError::Exists), "a record at the name is Exists: {err:?}");
    assert_eq!(std::fs::read(&record).unwrap(), planted, "the planted record is unchanged");
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)],
        "no temp left"
    );

    let folder = fresh_dir("rename-existing-dangling");
    let record = folder.join(FIXTURE_RECORD_NAME);
    let target = folder.join("missing-target");
    symlink(&target, &record).unwrap();

    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &record_fixture(),
        stage_temp,
        |_temp, _fin| Err(std::io::Error::from_raw_os_error(EPERM)),
        rename_no_replace,
    )
    .unwrap_err();

    assert!(matches!(err, BackupFileError::Exists), "a dangling link at the name is Exists: {err:?}");
    assert!(
        std::fs::symlink_metadata(&record).unwrap().file_type().is_symlink(),
        "the dangling link is still a link"
    );
    assert_eq!(std::fs::read_link(&record).unwrap(), target, "the link keeps its target");
    assert!(
        std::fs::symlink_metadata(&target).is_err(),
        "the target is still absent: nothing was created through the link"
    );
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)],
        "no temp left"
    );
}

/// F1 V5: a folder that can hold neither a hard link nor a no-replace rename is
/// refused, never written in place. The link fails EPERM and the rename seam
/// returns ENOTSUP, EOPNOTSUPP, EINVAL or ENOSYS: the outcome is
/// `NoAtomicPublish` carrying that errno, the record name stays absent, and no
/// temp is left. Through `write_backup_record_with` the refusal is
/// `InstallKeyUnavailable` naming the record, the detail exactly the pinned
/// `backup_links_unsupported` phrase over the rename's OS error text (P1 pins the
/// phrase). ENOTSUP and EOPNOTSUPP are one value on Linux; the list is deduped
/// so each distinct errno runs once.
#[cfg(unix)]
#[test]
fn refuses_without_an_atomic_publish() {
    let mut errnos = vec![ENOTSUP, EOPNOTSUPP, EINVAL, ENOSYS];
    errnos.dedup();
    for errno in errnos {
        let folder = fresh_dir(&format!("no-atomic-publish-{errno}"));

        let err = write_backup_record_file(
            &folder,
            FIXTURE_RECORD_NAME,
            &record_fixture(),
            stage_temp,
            |_temp, _fin| Err(std::io::Error::from_raw_os_error(EPERM)),
            |_from, _to| Err(std::io::Error::from_raw_os_error(errno)),
        )
        .unwrap_err();

        match err {
            BackupFileError::NoAtomicPublish(e) => {
                assert_eq!(e.raw_os_error(), Some(errno), "errno {errno}: the rename's errno")
            }
            other => panic!("errno {errno}: an unsupported rename is NoAtomicPublish: {other:?}"),
        }
        assert!(
            std::fs::symlink_metadata(folder.join(FIXTURE_RECORD_NAME)).is_err(),
            "errno {errno}: the record name is absent"
        );
        assert!(entry_names(&folder).is_empty(), "errno {errno}: no temp left");

        // The same refusal through the record writer the product calls.
        let root = fresh_dir(&format!("record-with-no-atomic-publish-{errno}"));
        let folder = root.join("backup");
        let backup = InstallKeyBackup::Directory(folder.clone());
        let err = write_backup_record_with(
            &backup,
            FIXTURE_RECORD_NAME,
            "/estates",
            &KEY_B,
            stage_temp,
            |_temp, _fin| Err(std::io::Error::from_raw_os_error(EPERM)),
            |_from, _to| Err(std::io::Error::from_raw_os_error(errno)),
        )
        .unwrap_err();
        assert_eq!(
            err,
            MigrationError::InstallKeyUnavailable {
                path: folder.join(FIXTURE_RECORD_NAME).display().to_string(),
                detail: backup_links_unsupported(
                    std::io::Error::from_raw_os_error(errno)
                ),
            },
            "errno {errno}: the refusal names the record with the pinned phrase"
        );
        assert!(entry_names(&folder).is_empty(), "errno {errno}: no record and no temp");
    }
}

/// F1 V6: a rename that fails for any other reason is a failed write, not a
/// refusal. The link fails EPERM and the rename seam returns EIO: the outcome is
/// `Io(EIO)`, the record name stays absent and no temp is left. Through
/// `write_backup_record_with` it is `InstallKeyUnavailable` naming the record,
/// detail `write the key backup: <EIO os text>`.
#[cfg(unix)]
#[test]
fn rename_io_error_is_failed() {
    let folder = fresh_dir("rename-fails-eio");

    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &record_fixture(),
        stage_temp,
        |_temp, _fin| Err(std::io::Error::from_raw_os_error(EPERM)),
        |_from, _to| Err(std::io::Error::from_raw_os_error(EIO)),
    )
    .unwrap_err();

    match err {
        BackupFileError::Io(e) => assert_eq!(e.raw_os_error(), Some(EIO), "the rename's errno"),
        other => panic!("a failed rename is Io(EIO), not a refusal: {other:?}"),
    }
    assert!(
        std::fs::symlink_metadata(folder.join(FIXTURE_RECORD_NAME)).is_err(),
        "the record name is absent"
    );
    assert!(entry_names(&folder).is_empty(), "no temp left");

    // The same failure through the record writer the product calls.
    let root = fresh_dir("record-with-rename-fails-eio");
    let folder = root.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    let err = write_backup_record_with(
        &backup,
        FIXTURE_RECORD_NAME,
        "/estates",
        &KEY_B,
        stage_temp,
        |_temp, _fin| Err(std::io::Error::from_raw_os_error(EPERM)),
        |_from, _to| Err(std::io::Error::from_raw_os_error(EIO)),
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
