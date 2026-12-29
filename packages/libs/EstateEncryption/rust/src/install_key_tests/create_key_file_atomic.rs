// codechi:test zut
//! Atomic key-file create: stage a temp, publish with no replace (K1-K6)

use crate::*;
use crate::test_support::{entry_names, is_record_name_shape, setup, KEY_A};
#[cfg(unix)]
use crate::test_support::{mode, stage_with_close_error, EIO, EOPNOTSUPP, ENOTSUP, EPERM, EXDEV};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::symlink;

/// K1: a create on a fresh directory leaves exactly `db.key` in the key
/// directory, owner-only, 32 bytes, holding the key the call returned. No
/// staging temp remains.
#[test]
fn create_leaves_only_the_key_file_owner_only() {
    let (keys, _folder, backup) = setup("atomic-create-only-key");
    let key = create_install_key(&keys, &backup).unwrap();

    let path = install_key_path(&keys);
    assert_eq!(entry_names(&keys), vec![std::ffi::OsString::from("db.key")]);
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(bytes.len(), INSTALL_KEY_BYTE_COUNT);
    assert_eq!(bytes, key);
    #[cfg(unix)]
    assert_eq!(mode(&path), 0o600);
}

/// The publish the product uses: a hard link, which fails rather than replace
/// an entry at the key path.
fn link_publish(temp: &Path, key_path: &Path) -> std::io::Result<()> {
    std::fs::hard_link(temp, key_path)
}

/// K2: the bytes are staged in a private temp before anything appears at the
/// key path. The publish seam sees a regular, owner-only temp in the key
/// directory named `.db.key.create-<16 lowercase hex>`, holding the key, with
/// `db.key` still absent; it then publishes with the real link. Afterwards only
/// `db.key` remains.
#[test]
fn create_stages_a_private_temp_before_publish() {
    let (keys, _folder, _backup) = setup("atomic-create-stage");
    let path = install_key_path(&keys);
    let mut seen_temp = false;

    create_key_file_with(&keys, &KEY_A, stage_temp, |temp, key_path| {
        seen_temp = true;
        assert_eq!(key_path, path.as_path(), "the publish targets db.key");
        assert_eq!(temp.parent(), Some(keys.as_path()), "the temp lives in the key directory");
        let name = temp.file_name().unwrap().to_str().unwrap();
        let random = name
            .strip_prefix(".db.key.create-")
            .unwrap_or_else(|| panic!("temp name {name:?} is not .db.key.create-<random>"));
        assert!(is_record_name_shape(random), "the random part is 16 lowercase hex, got {random:?}");
        assert!(
            std::fs::symlink_metadata(temp).unwrap().file_type().is_file(),
            "the staged temp is a regular file"
        );
        #[cfg(unix)]
        assert_eq!(mode(temp), 0o600, "the staged temp is owner-only");
        assert_eq!(std::fs::read(temp).unwrap(), KEY_A, "the temp holds the whole key");
        assert!(std::fs::symlink_metadata(key_path).is_err(), "db.key is absent before publish");
        link_publish(temp, key_path)
    })
    .unwrap();

    assert!(seen_temp, "the publish seam was called");
    assert_eq!(entry_names(&keys), vec![std::ffi::OsString::from("db.key")]);
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A);
}

/// Assert `result` is `InstallKeyUnavailable` at the key path with a `create: `
/// detail.
#[cfg(unix)]
fn assert_create_unavailable(result: MigrationResult<()>, keys: &Path) {
    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, install_key_path(keys).display().to_string());
            assert!(detail.starts_with("create: "), "detail {detail:?} starts with create: ");
        }
        other => panic!("expected InstallKeyUnavailable with a create: detail, got {other:?}"),
    }
}

/// K3: a write that fails part-way through staging (5 bytes, then EIO) never
/// reaches the key path. The stage seam owns the temp's file and drops it after
/// the failed write. The create is unavailable, and the key directory is empty:
/// no `db.key`, short or whole, and no temp.
#[cfg(unix)]
#[test]
fn create_staging_failure_leaves_no_key_and_no_temp() {
    let (keys, _folder, _backup) = setup("atomic-create-fill-fails");
    let result = create_key_file_with(
        &keys,
        &KEY_A,
        |mut file: std::fs::File, bytes: &[u8]| {
            use std::io::Write as _;
            file.write_all(&bytes[..5])?;
            Err(std::io::Error::from_raw_os_error(EIO))
        },
        link_publish,
    );

    assert_create_unavailable(result, &keys);
    assert!(entry_names(&keys).is_empty(), "no key file and no temp remain");
}

/// K3b: a key-file staging whose close reports an error fails the create. The
/// stage seam is production `stage_temp_with` with a close step that closes the
/// file and reports EIO (`stage_with_close_error`). The create is
/// `InstallKeyUnavailable` at the key path, detail `create: <EIO os text>`; the
/// publish is never reached; the key directory is empty: no `db.key` and no
/// `.db.key.create-*` temp.
#[cfg(unix)]
#[test]
fn create_staging_close_error_leaves_no_key_and_no_temp() {
    let (keys, _folder, _backup) = setup("atomic-create-close-error");
    let path = install_key_path(&keys);
    let result = create_key_file_with(&keys, &KEY_A, stage_with_close_error, |temp, key_path| {
        panic!("the publish was reached after a failed staging ({temp:?} -> {key_path:?})")
    });

    assert_eq!(
        result.unwrap_err(),
        MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: format!("create: {}", std::io::Error::from_raw_os_error(EIO)),
        }
    );
    assert!(entry_names(&keys).is_empty(), "no key file and no temp remain");
}

/// K4: a publish that fails with EIO leaves nothing: the create is
/// unavailable, `db.key` was never made, and the temp is removed.
#[cfg(unix)]
#[test]
fn create_publish_failure_leaves_no_key_and_no_temp() {
    let (keys, _folder, _backup) = setup("atomic-create-publish-fails");
    let result = create_key_file_with(&keys, &KEY_A, stage_temp, |_temp, _key_path| {
        Err(std::io::Error::from_raw_os_error(EIO))
    });

    assert_create_unavailable(result, &keys);
    assert!(entry_names(&keys).is_empty(), "no key file and no temp remain");
}

/// K5: an entry that appears at the key path after staging and before the
/// publish is refused, never replaced (K-2). The publish plants the entry, then
/// links. A regular file is `InstallKeyExists` and keeps its bytes; a dangling
/// link and a directory are `InstallKeyPathOccupied` and are left as found. No
/// create temp remains in any case.
#[cfg(unix)]
#[test]
fn create_refuses_an_entry_that_appears_before_publish() {
    // Regular file.
    let (keys, _folder, _backup) = setup("atomic-create-race-file");
    let path = install_key_path(&keys);
    let result = create_key_file_with(&keys, &KEY_A, stage_temp, |temp, key_path| {
        std::fs::write(key_path, b"old").unwrap();
        link_publish(temp, key_path)
    });
    assert_eq!(
        result.unwrap_err(),
        MigrationError::InstallKeyExists { path: path.display().to_string() }
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"old", "the planted file keeps its bytes");
    assert_eq!(entry_names(&keys), vec![std::ffi::OsString::from("db.key")], "no temp remains");

    // Dangling symbolic link.
    let (keys, _folder, _backup) = setup("atomic-create-race-link");
    let path = install_key_path(&keys);
    let target = keys.join("does-not-exist");
    let result = create_key_file_with(&keys, &KEY_A, stage_temp, |temp, key_path| {
        symlink(&target, key_path).unwrap();
        link_publish(temp, key_path)
    });
    assert_eq!(
        result.unwrap_err(),
        MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: "symbolic link".to_string(),
        }
    );
    assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_link(&path).unwrap(), target, "the link keeps its target");
    assert!(std::fs::symlink_metadata(&target).is_err(), "the link target was not created");
    assert_eq!(entry_names(&keys), vec![std::ffi::OsString::from("db.key")], "no temp remains");

    // Directory.
    let (keys, _folder, _backup) = setup("atomic-create-race-dir");
    let path = install_key_path(&keys);
    let result = create_key_file_with(&keys, &KEY_A, stage_temp, |temp, key_path| {
        std::fs::create_dir(key_path).unwrap();
        link_publish(temp, key_path)
    });
    assert_eq!(
        result.unwrap_err(),
        MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: "directory".to_string(),
        }
    );
    assert!(std::fs::symlink_metadata(&path).unwrap().is_dir());
    assert_eq!(entry_names(&keys), vec![std::ffi::OsString::from("db.key")], "no temp remains");
}

/// K6: a key file is never written non-atomically. When the publish link fails
/// because the key directory cannot hold a hard link (EPERM, EXDEV, ENOTSUP or
/// EOPNOTSUPP), the create refuses with `InstallKeyUnavailable` at the key path,
/// detail the pinned `key_links_unsupported` phrase over the OS error text. The
/// key directory is left empty: no `db.key` and no create temp. ENOTSUP and
/// EOPNOTSUPP are one value on Linux, so the list may repeat; each errno gets a
/// fresh key directory.
#[cfg(unix)]
#[test]
fn create_refuses_when_the_key_directory_cannot_hold_a_hard_link() {
    for errno in [EPERM, EXDEV, ENOTSUP, EOPNOTSUPP] {
        let (keys, _folder, _backup) = setup(&format!("atomic-create-no-link-{errno}"));
        let path = install_key_path(&keys);
        let result = create_key_file_with(&keys, &KEY_A, stage_temp, |_temp, _key_path| {
            Err(std::io::Error::from_raw_os_error(errno))
        });

        assert_eq!(
            result.unwrap_err(),
            MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: install_key_phrase::key_links_unsupported(
                    std::io::Error::from_raw_os_error(errno)
                ),
            },
            "errno {errno}: the create refuses"
        );
        assert!(
            entry_names(&keys).is_empty(),
            "errno {errno}: no key file and no temp remain"
        );
    }
}

/// K6: the link-unsupported detail is pinned byte for byte; Swift's
/// `InstallKeyPhrase.keyLinksUnsupported` renders the same text.
#[test]
fn key_links_unsupported_phrase_is_pinned() {
    assert_eq!(
        install_key_phrase::key_links_unsupported("X"),
        "the key directory cannot hold a hard link, which the atomic key write needs: X"
    );
}
