//! Install key custody: the backup record's publish when the link fails (F1 V1-V3).
//! A link-unsupported errno publishes by the no-replace rename; EEXIST and any other
//! link error never reach the rename.

use crate::test_support::{
    assert_backup_temp_name, entry_names, fresh_dir, mode, record_fixture, rename_not_reached,
    EIO, EOPNOTSUPP, ENOTSUP, EPERM, EXDEV, FIXTURE_RECORD_NAME,
};
use estate_encryption::{rename_no_replace, stage_temp, write_backup_record_file, BackupFileError};
use std::path::PathBuf;

/// `EEXIST` is 17 on Darwin and Linux, the unix targets this crate builds for.
#[cfg(unix)]
const EEXIST: i32 = 17;

// An errno only this program injects, for the backup record's publish tests (F1 V3);
// the ones the unit tests inject too are in tests/test_support/mod.rs. EACCES is no
// crate constant: Darwin and Linux agree on it. The errno is injected as a raw OS
// error; the classification reads the raw value, not the error kind.
#[cfg(unix)]
const EACCES: i32 = 13;

/// F1 V1: when the link fails with a link-unsupported errno (EPERM, EXDEV,
/// ENOTSUP or EOPNOTSUPP), the record is published by the no-replace rename of
/// the staged temp itself. The rename seam records its arguments and the staged
/// temp's (device, inode) from `lstat`, calls the production
/// `rename_no_replace`, and then plants a sentinel file at the temp's old path.
/// The call succeeds; the rename ran once, from the staged temp to the record
/// name; the record is the staged temp's inode, so it was moved, not copied or
/// rewritten in place; the sentinel survives the call, so nothing unlinked the
/// consumed temp's name; and the folder holds exactly the record and the
/// sentinel. The record holds the bytes given, mode 0600, a regular file with
/// one link. ENOTSUP and EOPNOTSUPP are one value on Linux, so the list may
/// repeat; each errno gets a fresh folder.
#[cfg(unix)]
#[test]
fn rename_publishes_on_unsupported_link() {
    use std::os::unix::fs::MetadataExt;
    for errno in [EPERM, EXDEV, ENOTSUP, EOPNOTSUPP] {
        let folder = fresh_dir(&format!("rename-errno-{errno}"));
        let bytes = record_fixture();
        let calls = std::cell::RefCell::new(Vec::<(PathBuf, PathBuf)>::new());
        let staged_identity = std::cell::Cell::new(None::<(u64, u64)>);

        write_backup_record_file(
            &folder,
            FIXTURE_RECORD_NAME,
            &bytes,
            stage_temp,
            |_temp, _fin| Err(std::io::Error::from_raw_os_error(errno)),
            |from, to| {
                calls.borrow_mut().push((from.to_path_buf(), to.to_path_buf()));
                let staged = std::fs::symlink_metadata(from).expect("the staged temp exists");
                staged_identity.set(Some((staged.dev(), staged.ino())));
                rename_no_replace(from, to)?;
                std::fs::write(from, b"sentinel").expect("plant the sentinel at the old temp path");
                Ok(())
            },
        )
        .unwrap_or_else(|e| panic!("errno {errno}: the rename publishes the record: {e:?}"));

        let calls = calls.into_inner();
        assert_eq!(calls.len(), 1, "errno {errno}: the rename ran once");
        let (from, to) = &calls[0];
        assert_backup_temp_name(from, &folder);
        assert_eq!(to, &folder.join(FIXTURE_RECORD_NAME), "errno {errno}: to the record name");
        let record = folder.join(FIXTURE_RECORD_NAME);
        let published = std::fs::symlink_metadata(&record).unwrap();
        assert_eq!(
            Some((published.dev(), published.ino())),
            staged_identity.get(),
            "errno {errno}: the record is the staged temp moved, not a copy"
        );
        assert_eq!(
            std::fs::read(from).ok().as_deref(),
            Some(&b"sentinel"[..]),
            "errno {errno}: the sentinel at the old temp path survives: nothing unlinked it"
        );
        let mut expected =
            vec![std::ffi::OsString::from(FIXTURE_RECORD_NAME), from.file_name().unwrap().to_os_string()];
        expected.sort();
        let mut found = entry_names(&folder);
        found.sort();
        assert_eq!(
            found, expected,
            "errno {errno}: the folder holds the record and the sentinel, nothing else"
        );
        assert_eq!(std::fs::read(&record).unwrap(), bytes, "errno {errno}: the bytes given");
        assert_eq!(mode(&record), 0o600, "errno {errno}: mode 0600");
        let meta = std::fs::symlink_metadata(&record).unwrap();
        assert!(meta.file_type().is_file(), "errno {errno}: a regular file");
        assert_eq!(meta.nlink(), 1, "errno {errno}: one link");
    }
}

/// F1 V2: an EEXIST from the link is an answer, not a reason to rename. Nothing
/// is at the record name, so a rename would create it. The outcome is `Exists`,
/// the rename is never reached, the name stays absent, and no temp is left.
#[cfg(unix)]
#[test]
fn link_exists_tries_no_rename() {
    let folder = fresh_dir("no-rename-eexist");

    let err = write_backup_record_file(
        &folder,
        FIXTURE_RECORD_NAME,
        &record_fixture(),
        stage_temp,
        |_temp, _fin| Err(std::io::Error::from_raw_os_error(EEXIST)),
        rename_not_reached,
    )
    .unwrap_err();

    assert!(matches!(err, BackupFileError::Exists), "EEXIST from the link is Exists: {err:?}");
    assert!(
        std::fs::symlink_metadata(folder.join(FIXTURE_RECORD_NAME)).is_err(),
        "the record name is absent: a rename would have created it"
    );
    assert!(entry_names(&folder).is_empty(), "no temp left");
}

/// F1 V3: only the four link-unsupported errnos reach the rename. An EACCES or
/// an EIO from the link is `Io` carrying that errno: the rename is never
/// reached, the record name stays absent, and no temp is left.
#[cfg(unix)]
#[test]
fn other_link_error_tries_no_rename() {
    for errno in [EACCES, EIO] {
        let folder = fresh_dir(&format!("no-rename-errno-{errno}"));

        let err = write_backup_record_file(
            &folder,
            FIXTURE_RECORD_NAME,
            &record_fixture(),
            stage_temp,
            |_temp, _fin| Err(std::io::Error::from_raw_os_error(errno)),
            rename_not_reached,
        )
        .unwrap_err();

        match err {
            BackupFileError::Io(e) => {
                assert_eq!(e.raw_os_error(), Some(errno), "errno {errno}: the link error is returned")
            }
            other => panic!("errno {errno}: the link error is Io: {other:?}"),
        }
        assert!(
            std::fs::symlink_metadata(folder.join(FIXTURE_RECORD_NAME)).is_err(),
            "errno {errno}: the record name is absent"
        );
        assert!(entry_names(&folder).is_empty(), "errno {errno}: no temp left");
    }
}
