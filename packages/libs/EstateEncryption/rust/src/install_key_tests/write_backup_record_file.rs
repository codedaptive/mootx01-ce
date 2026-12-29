// codechi:test zut
//! Backup record write: temp + link, or a no-replace rename, or refuse
//!
//! `write_backup_record_file` stages the bytes in a hidden temp (`stage`, which
//! owns the file and writes, fsyncs and closes it, close result observed) and
//! publishes with a hard link. On unix, where the folder cannot hold a hard link
//! it publishes with a no-replace rename instead; where that rename is unsupported
//! too, it refuses (`BackupFileError::NoAtomicPublish`). Both are unix only. Nothing is ever
//! written in place at the record name. Production passes `stage_temp`, `publish_backup_record` and
//! `rename_no_replace`, through `write_backup_record`. The rename route and the
//! refusal (F1 V1-V6), the staging close errors (C1-C3) and every temp name taken
//! (A8) are tested in tests/integration/install_key_tests/. The helpers and errno
//! values both test programs use are in tests/test_support/mod.rs.

use crate::*;
use crate::test_support::{
    assert_backup_temp_name, entry_names, fresh_dir, record_fixture, rename_not_reached, setup,
    FIXTURE_RECORD_NAME, KEY_A, KEY_B,
};
#[cfg(unix)]
use crate::test_support::mode;
use std::path::PathBuf;

#[cfg(unix)]
use std::os::unix::fs::symlink;

/// A1: a successful publish leaves exactly the record under its name, holding
/// the bytes given, mode 0600, with one link (the temp's link is gone).
#[test]
fn write_backup_record_file_publishes_the_record_and_leaves_no_temp() {
    let folder = fresh_dir("record-file-success");
    let bytes = record_fixture();

    write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &bytes,
        stage_temp,
        publish_backup_record,
        rename_not_reached,
    )
    .unwrap();

    assert_eq!(entry_names(&folder), vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)]);
    let record = folder.join(FIXTURE_RECORD_NAME);
    assert_eq!(std::fs::read(&record).unwrap(), bytes);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(mode(&record), 0o600);
        assert_eq!(std::fs::symlink_metadata(&record).unwrap().nlink(), 1);
    }
}

/// A2: over a regular record the link fails with EEXIST, which is `Exists`.
/// The planted record keeps its bytes, and the temp is removed rather than left
/// beside it.
#[test]
fn write_backup_record_file_over_a_regular_record_refuses_and_keeps_it() {
    let folder = fresh_dir("record-file-exists");
    let record = folder.join(FIXTURE_RECORD_NAME);
    let planted = b"planted by another writer".to_vec();
    std::fs::write(&record, &planted).unwrap();

    let bytes = record_fixture();
    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &bytes,
        stage_temp,
        publish_backup_record,
        rename_not_reached,
    )
    .unwrap_err();

    assert!(matches!(err, BackupFileError::Exists), "an existing record is Exists: {err:?}");
    assert_eq!(std::fs::read(&record).unwrap(), planted, "the planted record is untouched");
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)],
        "no temp left"
    );
}

/// A3: over a dangling link at the final name the link fails with EEXIST,
/// because a link is not followed at the new name. The outcome is `Exists`, the
/// link stays a link with the same target, and no temp is left.
#[cfg(unix)]
#[test]
fn write_backup_record_file_over_a_dangling_link_refuses_and_keeps_the_link() {
    let folder = fresh_dir("record-file-dangling");
    let record = folder.join(FIXTURE_RECORD_NAME);
    let target = folder.join("missing-target");
    symlink(&target, &record).unwrap();

    let bytes = record_fixture();
    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &bytes,
        stage_temp,
        publish_backup_record,
        rename_not_reached,
    )
    .unwrap_err();

    assert!(matches!(err, BackupFileError::Exists), "a dangling link at the name is Exists: {err:?}");
    assert!(
        std::fs::symlink_metadata(&record).unwrap().file_type().is_symlink(),
        "the dangling link is still a link"
    );
    assert_eq!(std::fs::read_link(&record).unwrap(), target, "the link keeps its target");
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)],
        "no temp left"
    );
}

/// A4: an I/O error from the publish that is neither EEXIST nor link-unsupported
/// is returned as `Io` carrying that error, the final name is never created, the
/// rename is not reached, and the temp is removed, so the folder ends empty.
#[test]
fn write_backup_record_file_returns_a_failed_publish_and_leaves_nothing() {
    let folder = fresh_dir("record-file-publish-fails");

    let bytes = record_fixture();
    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &bytes,
        stage_temp,
        |_temp, _fin| Err(std::io::Error::other("injected publish failure")),
        rename_not_reached,
    )
    .unwrap_err();

    match err {
        BackupFileError::Io(e) => {
            assert_eq!(e.kind(), std::io::ErrorKind::Other);
            assert_eq!(e.to_string(), "injected publish failure");
        }
        other => panic!("a failed publish is Io: {other:?}"),
    }
    assert!(
        std::fs::symlink_metadata(folder.join(FIXTURE_RECORD_NAME)).is_err(),
        "the final name is absent"
    );
    assert!(entry_names(&folder).is_empty(), "the temp is removed when the publish fails");
}

/// A5: the temp is staged in the backup folder under `.<record_name>.<16 lowercase
/// hex>.tmp`. The leading dot keeps it from ever being read as a record, and
/// after the call it is gone.
#[test]
fn write_backup_record_file_stages_a_hidden_temp_that_is_gone_afterwards() {
    let folder = fresh_dir("record-file-temp-name");
    let mut staged: Option<PathBuf> = None;

    write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &record_fixture(),
        stage_temp,
        |temp, fin| {
            staged = Some(temp.to_path_buf());
            publish_backup_record(temp, fin)
        },
        rename_not_reached,
    )
    .unwrap();

    let temp = staged.expect("publish was called with the temp path");
    assert_backup_temp_name(&temp, &folder);
    assert!(std::fs::symlink_metadata(&temp).is_err(), "the temp is gone after success");
    assert_eq!(entry_names(&folder), vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)]);
}

/// P1: the backup refusal's detail is pinned byte for byte; Swift's
/// `InstallKeyPhrase.backupLinksUnsupported` renders the same text.
#[cfg(unix)]
#[test]
fn backup_links_unsupported_phrase_is_pinned() {
    assert_eq!(
        install_key_phrase::backup_links_unsupported("X"),
        "the key backup folder can hold neither a hard link nor a no-replace rename, \
         which the atomic backup write needs: X"
    );
}

/// Pin the errno constants to the numbers in the OS headers. The integration
/// vectors inject the crate's own constants, so only this test ties them to the
/// platform. Swift has no twin: it compares the SDK's errno names and declares
/// no constants of its own.
#[cfg(unix)]
#[test]
fn errno_constants_match_the_platform_headers() {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        assert_eq!(link_errno::EPERM, 1, "link_errno::EPERM: sys/errno.h");
        assert_eq!(link_errno::EXDEV, 18, "link_errno::EXDEV: sys/errno.h");
        assert_eq!(link_errno::ENOTSUP, 45, "link_errno::ENOTSUP: sys/errno.h");
        assert_eq!(link_errno::EOPNOTSUPP, 102, "link_errno::EOPNOTSUPP: sys/errno.h");
        assert_eq!(rename_errno::EINVAL, 22, "rename_errno::EINVAL: sys/errno.h");
        assert_eq!(rename_errno::ENOSYS, 78, "rename_errno::ENOSYS: sys/errno.h");
        assert_eq!(rename_errno::ENOTSUP, 45, "rename_errno::ENOTSUP: sys/errno.h");
        assert_eq!(rename_errno::EOPNOTSUPP, 102, "rename_errno::EOPNOTSUPP: sys/errno.h");
    }
    #[cfg(target_os = "linux")]
    {
        assert_eq!(link_errno::EPERM, 1, "link_errno::EPERM: asm-generic/errno-base.h");
        assert_eq!(link_errno::EXDEV, 18, "link_errno::EXDEV: asm-generic/errno-base.h");
        assert_eq!(link_errno::ENOTSUP, 95, "link_errno::ENOTSUP: glibc errno.h");
        assert_eq!(link_errno::EOPNOTSUPP, 95, "link_errno::EOPNOTSUPP: asm-generic/errno.h");
        assert_eq!(rename_errno::EINVAL, 22, "rename_errno::EINVAL: asm-generic/errno-base.h");
        assert_eq!(rename_errno::ENOSYS, 38, "rename_errno::ENOSYS: asm-generic/errno.h");
        assert_eq!(rename_errno::ENOTSUP, 95, "rename_errno::ENOTSUP: glibc errno.h");
        assert_eq!(rename_errno::EOPNOTSUPP, 95, "rename_errno::EOPNOTSUPP: asm-generic/errno.h");
    }
}

/// A7: `write_backup_record` itself, the function that ships, refuses a regular
/// record already at the record name. The tests above drive
/// `write_backup_record_file` with `publish_backup_record`; this one proves the
/// product writer hands that publish to the helper, since a publish that
/// replaced an existing entry (`std::fs::copy`, `std::fs::rename`) would pass
/// none of them but would overwrite the record here. The planted bytes stay, the
/// error names the record location, and no temp is left.
#[test]
fn write_backup_record_over_a_regular_record_refuses_and_keeps_it() {
    let root = fresh_dir("write-record-exists");
    let folder = root.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    // Create the folder as the product does (0700, owner checked) and plant the
    // record, so the write reaches the publish rather than failing on the folder.
    ensure_backup_folder(&folder).unwrap();
    let record = folder.join(FIXTURE_RECORD_NAME);
    let planted = b"planted by another writer".to_vec();
    std::fs::write(&record, &planted).unwrap();

    let err = write_backup_record(&backup, FIXTURE_RECORD_NAME, "/estates", &KEY_B).unwrap_err();

    assert_eq!(err, MigrationError::InstallKeyExists { path: record.display().to_string() });
    assert_eq!(std::fs::read(&record).unwrap(), planted, "the planted record is untouched");
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME)],
        "no temp left"
    );
}

/// A6 (create): the product path publishes its record through the helper and
/// leaves nothing else in the backup folder.
#[test]
fn create_install_key_leaves_only_the_record_in_the_backup_folder() {
    let (keys, folder, backup) = setup("a6-create");

    create_install_key(&keys, &backup).unwrap();

    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(install_key_backup_record_name(&keys).unwrap())]
    );
}

/// A6 (load): a good key file with no record makes load write the record (K-5)
/// through the helper, and the backup folder then holds only that record.
#[test]
fn load_that_writes_a_missing_record_leaves_only_the_record_in_the_backup_folder() {
    let (keys, folder, backup) = setup("a6-load");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();

    let loaded = load_install_key(&keys, &backup).unwrap();

    assert_eq!(loaded.source, InstallKeySource::KeyFile);
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(install_key_backup_record_name(&keys).unwrap())]
    );
}
