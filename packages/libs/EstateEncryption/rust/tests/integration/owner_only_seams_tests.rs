use crate::test_support::assert_unavailable;
use estate_encryption::{InstallKeyBackup, MigrationError};
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "ee-owner-only-seams-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create test directory: {e}"),
            }
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn owner_only_seams_new_file_is_owner_only_and_writable() {
    use std::io::Write as _;
    use std::os::unix::fs::PermissionsExt as _;

    let root = TestDirectory::new();
    let path = root.0.join("new-key");
    let mut file = estate_encryption::create_new_owner_only(&path).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    file.write_all(b"secret").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"secret");
}

#[test]
fn owner_only_seams_existing_file_is_not_replaced() {
    let root = TestDirectory::new();
    let path = root.0.join("existing-key");
    fs::write(&path, b"keep-me").unwrap();

    let error = estate_encryption::create_new_owner_only(&path).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&path).unwrap(), b"keep-me");
}

#[cfg(unix)]
#[test]
fn owner_only_seams_symlink_does_not_create_target() {
    use std::os::unix::fs::symlink;

    let root = TestDirectory::new();
    let path = root.0.join("link");
    let target = root.0.join("missing-target");
    symlink(&target, &path).unwrap();

    assert!(estate_encryption::create_new_owner_only(&path).is_err());
    assert!(!target.exists());
}

#[test]
fn owner_only_seams_pin_failure_removes_new_file_and_preserves_error() {
    let root = TestDirectory::new();
    let path = root.0.join("new-key");
    let error = estate_encryption::create_new_owner_only_with(&path, |_| {
        Err(io::Error::other("owner-only access list: the volume keeps no access lists"))
    })
    .unwrap_err();

    assert_eq!(error.to_string(), "owner-only access list: the volume keeps no access lists");
    assert!(!path.exists());
}

#[test]
fn owner_only_seams_repair_pin_failure_preserves_key_and_skips_stage_and_publish() {
    let root = TestDirectory::new();
    let keys = root.0.join("keys");
    fs::create_dir(&keys).unwrap();
    let backup = InstallKeyBackup::Directory(root.0.join("backup"));
    let key = estate_encryption::create_install_key(&keys, &backup).unwrap();
    let path = keys.join("db.key");
    fs::write(&path, b"short").unwrap();
    let stage_called = Cell::new(false);
    let publish_called = Cell::new(false);

    let result = estate_encryption::repair_install_key_seamed(
        &keys,
        &backup,
        &key,
        |_| Err(io::Error::other("owner-only access list: the volume keeps no access lists")),
        |_, _| { stage_called.set(true); Ok(()) },
        |_, _| { publish_called.set(true); Ok(()) },
    );

    assert_unavailable(result, &path, "repair: owner-only access list: the volume keeps no access lists");
    assert_eq!(fs::read(&path).unwrap(), b"short");
    assert!(fs::read_dir(&keys).unwrap().all(|entry| {
        !entry.unwrap().file_name().to_string_lossy().starts_with(".db.key.repair-")
    }));
    assert!(!stage_called.get());
    assert!(!publish_called.get());
}

#[test]
fn owner_only_seams_backup_folder_create_failure_reports_path_and_detail() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    let result = estate_encryption::ensure_backup_folder_with(&folder, |_| {
        Err(io::Error::other("owner-only access list: the volume keeps no access lists"))
    });

    assert_unavailable(result, &folder, "create the key backup folder: owner-only access list: the volume keeps no access lists");
    assert!(!folder.exists());
}

#[test]
fn owner_only_seams_backup_folder_create_succeeds() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    let result = estate_encryption::ensure_backup_folder_with(&folder, fs::create_dir);

    assert!(result.is_ok(), "create backup folder: {result:?}");
    assert!(folder.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        assert_eq!(fs::metadata(&folder).unwrap().permissions().mode() & 0o777, 0o700);
    }
}

#[test]
fn owner_only_seams_backup_folder_access_failure_reports_path_and_detail() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    fs::create_dir(&folder).unwrap();
    let result = estate_encryption::check_backup_folder_with(&folder, |_, _| {
        Err("the key backup folder's access list lets other users reach it; give it a list that names only you, with inheritance off, and start again".into())
    });

    assert_unavailable(result, &folder, "the key backup folder's access list lets other users reach it; give it a list that names only you, with inheritance off, and start again");
}

#[test]
fn owner_only_seams_missing_backup_folder_skips_access_check() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    let access_called = Cell::new(false);
    let result = estate_encryption::check_backup_folder_with(&folder, |_, _| {
        access_called.set(true);
        Ok(())
    });

    assert_eq!(result.unwrap(), false);
    assert!(!access_called.get());
}

#[test]
fn owner_only_seams_accessible_backup_folder_is_present() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    fs::create_dir(&folder).unwrap();

    let result = estate_encryption::check_backup_folder_with(&folder, |_, _| Ok(()));
    assert_eq!(result.unwrap(), true);
}

#[test]
fn owner_only_seams_backup_record_pin_failure_reports_location_and_removes_temp() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    let record_name = "abcdef0123456789";
    assert!(!folder.exists());
    let pin_called = Cell::new(false);

    let result = estate_encryption::write_backup_record_seamed(
        &backup,
        record_name,
        "/estates",
        &[0x42; 32],
        |path| estate_encryption::create_new_owner_only_with(path, |_| {
            assert!(path.is_file());
            pin_called.set(true);
            Err(io::Error::other("owner-only access list: the volume keeps no access lists"))
        }),
        |_, _| panic!("stage reached after failed temp creation"),
        |_, _| panic!("publish reached after failed temp creation"),
        |_, _| panic!("rename reached after failed temp creation"),
    );

    assert_unavailable(
        result,
        &folder.join(record_name),
        "write the key backup: owner-only access list: the volume keeps no access lists",
    );
    assert!(pin_called.get());
    assert!(folder.is_dir());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn owner_only_seams_backup_record_temp_collisions_exhaust_attempts() {
    let root = TestDirectory::new();
    let folder = root.0.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    let record_name = "abcdef0123456789";
    assert!(!folder.exists());
    let mut attempts = 0;

    let result = estate_encryption::write_backup_record_seamed(
        &backup,
        record_name,
        "/estates",
        &[0x42; 32],
        |_| {
            attempts += 1;
            Err(io::Error::new(io::ErrorKind::AlreadyExists, "taken"))
        },
        |_, _| panic!("stage reached after failed temp creation"),
        |_, _| panic!("publish reached after failed temp creation"),
        |_, _| panic!("rename reached after failed temp creation"),
    );

    assert_eq!(
        result,
        Err(MigrationError::InstallKeyExists {
            path: folder.join(record_name).display().to_string(),
        }),
    );
    assert_eq!(attempts, estate_encryption::BACKUP_TEMP_ATTEMPTS);
    assert!(folder.is_dir());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
}
