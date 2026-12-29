// codechi:test rit
//! `install_key_path_occupied(directory)`: the public question the SQLite open
//! asks before it keys a file. True when anything (a regular file, a directory,
//! a link, live or dangling) is at `<directory>/db.key`, or when that path
//! cannot be inspected; false only when `lstat` reports the name absent.
//!
//! The function is reachable at the crate root and as
//! `persistence_kit::encryption::install_key_path_occupied`. The agreement
//! tests open real estates and prove the open answers the same question the
//! function does: a plaintext file reports `encryption_pending()` exactly when
//! the path is occupied, and an absent file is created keyed exactly when it is.
//!
//! Rust-only: this port keys from `db.key`; the Swift port takes its key from
//! the configuration and keeps custody in the Keychain.

use crate::common;

use common::ScratchDir;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::{
    create_install_key, install_key_path, BackendConfiguration, EstateConfiguration,
    EstateEncryptionConfig, InstallKeyBackup, SqliteStorage, Storage,
};
use std::path::{Path, PathBuf};

/// The first 16 bytes of every plaintext SQLite file.
const PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// What a test puts at `<dir>/db.key` (vectors V1-V5).
#[derive(Debug, Clone, Copy)]
enum KeyPathEntry {
    /// V1: a regular file holding bytes that are not a valid key.
    RegularFile,
    /// V2: a directory named `db.key`.
    Directory,
    /// V3: a symlink to an existing regular file.
    SymlinkToFile,
    /// V4: a symlink whose target does not exist.
    DanglingSymlink,
    /// V5: nothing.
    Nothing,
}

impl KeyPathEntry {
    /// Every V1-V5 case with the answer the contract gives for it.
    #[cfg(unix)]
    const ALL: [(KeyPathEntry, bool); 5] = [
        (KeyPathEntry::RegularFile, true),
        (KeyPathEntry::Directory, true),
        (KeyPathEntry::SymlinkToFile, true),
        (KeyPathEntry::DanglingSymlink, true),
        (KeyPathEntry::Nothing, false),
    ];

    /// Put this entry at `<dir>/db.key`. Link targets live beside `db.key`
    /// under other names, so the scratch directory removes them too.
    fn place(self, dir: &Path) {
        let key = install_key_path(dir);
        match self {
            KeyPathEntry::RegularFile => std::fs::write(&key, b"not a key").expect("write db.key file"),
            KeyPathEntry::Directory => std::fs::create_dir(&key).expect("create db.key dir"),
            KeyPathEntry::SymlinkToFile => {
                #[cfg(unix)]
                let target = dir.join("link-target.bin");
                #[cfg(unix)]
                std::fs::write(&target, b"target").expect("write link target");
                #[cfg(unix)]
                std::os::unix::fs::symlink(&target, &key).expect("symlink db.key -> file");
            }
            KeyPathEntry::DanglingSymlink => {
                #[cfg(unix)]
                std::os::unix::fs::symlink(dir.join("no-such-target"), &key)
                    .expect("dangling symlink db.key");
            }
            KeyPathEntry::Nothing => {}
        }
    }
}

/// A fresh, existing, empty estate directory inside the scratch directory.
fn estates_in(scratch: &ScratchDir) -> PathBuf {
    let dir = scratch.path().join("estates");
    std::fs::create_dir_all(&dir).expect("create estates dir");
    dir
}

/// The backup folder inside the scratch directory, outside the key directory,
/// so no test writes into `$HOME`.
fn backup_in(scratch: &ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(scratch.path().join("backup"))
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "InstallKeyPathOccupied",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// Open the SQLite estate at `path` with no configured key.
fn open(path: &Path, backup: &InstallKeyBackup) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup.clone());
    config.encryption_config = EstateEncryptionConfig::plaintext();
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    storage.open(&schema()).expect("open schema");
    storage
}

fn header(path: &Path) -> Vec<u8> {
    let bytes = std::fs::read(path).expect("read estate file");
    bytes[..bytes.len().min(16)].to_vec()
}

/// Restores a directory's permissions when dropped, so a failing assertion
/// still leaves a scratch directory the `ScratchDir` drop can remove.
#[cfg(unix)]
struct RestoreMode {
    dir: PathBuf,
    mode: u32,
}

#[cfg(unix)]
impl Drop for RestoreMode {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(self.mode));
    }
}

/// V1: a regular file at `db.key`, whatever it holds, occupies the path. Also
/// proves both public paths (crate root and `encryption` module) reach the
/// same function.
#[test]
fn regular_file_at_db_key_is_occupied() {
    let scratch = ScratchDir::new("pk_occupied_file");
    let dir = estates_in(&scratch);
    KeyPathEntry::RegularFile.place(&dir);
    assert!(persistence_kit::install_key_path_occupied(&dir));
    assert!(persistence_kit::encryption::install_key_path_occupied(&dir));
}

/// V2: a directory named `db.key` occupies the path.
#[test]
fn directory_at_db_key_is_occupied() {
    let scratch = ScratchDir::new("pk_occupied_dir");
    let dir = estates_in(&scratch);
    KeyPathEntry::Directory.place(&dir);
    assert!(persistence_kit::install_key_path_occupied(&dir));
}

/// V3: a symlink at `db.key` pointing to an existing file occupies the path.
#[cfg(unix)]
#[test]
fn symlink_to_a_file_at_db_key_is_occupied() {
    let scratch = ScratchDir::new("pk_occupied_link");
    let dir = estates_in(&scratch);
    KeyPathEntry::SymlinkToFile.place(&dir);
    assert!(persistence_kit::install_key_path_occupied(&dir));
}

/// V4: a dangling symlink at `db.key` occupies the path; the link is not
/// followed, so a missing target does not read as absent.
#[cfg(unix)]
#[test]
fn dangling_symlink_at_db_key_is_occupied() {
    let scratch = ScratchDir::new("pk_occupied_dangling");
    let dir = estates_in(&scratch);
    KeyPathEntry::DanglingSymlink.place(&dir);
    assert!(persistence_kit::install_key_path_occupied(&dir));
}

/// V5: an existing, empty directory has nothing at `db.key`; the only false
/// answer is a name `lstat` reports absent. Checked through both public paths.
#[test]
fn nothing_at_db_key_is_not_occupied() {
    let scratch = ScratchDir::new("pk_occupied_nothing");
    let dir = estates_in(&scratch);
    assert!(!persistence_kit::install_key_path_occupied(&dir));
    assert!(!persistence_kit::encryption::install_key_path_occupied(&dir));
}

/// V6: a path that cannot be inspected counts as occupied. Passing a regular
/// file as the directory makes `lstat(<file>/db.key)` fail with ENOTDIR, an
/// error other than NotFound.
#[test]
fn uninspectable_path_through_a_file_is_occupied() {
    let scratch = ScratchDir::new("pk_occupied_notdir");
    let not_a_dir = scratch.path().join("plain-file");
    std::fs::write(&not_a_dir, b"x").expect("write plain file");
    assert!(persistence_kit::install_key_path_occupied(&not_a_dir));
}

/// V7: a directory the caller cannot search counts as occupied. With mode 000
/// on the directory, `lstat(<dir>/db.key)` fails with EACCES, not NotFound.
#[cfg(unix)]
#[test]
fn uninspectable_path_under_an_unreadable_directory_is_occupied() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = ScratchDir::new("pk_occupied_eacces");
    let dir = estates_in(&scratch);
    let mode = std::fs::metadata(&dir).expect("stat dir").permissions().mode();
    let restore = RestoreMode { dir: dir.clone(), mode };
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).expect("chmod 000");

    // A privileged process (root) still reads a mode-000 directory, so the
    // EACCES this vector needs cannot be produced; the vector does not apply.
    if std::fs::read_dir(&dir).is_ok() {
        drop(restore);
        return;
    }

    let occupied = persistence_kit::install_key_path_occupied(&dir);
    drop(restore);
    assert!(occupied, "an EACCES on db.key reads as occupied");
}

/// V8: on a plaintext estate opened with no configured key, the open's
/// `encryption_pending()` equals `install_key_path_occupied(dir)` for every
/// V1-V5 entry at `db.key`, and both equal the contract's answer.
#[cfg(unix)]
#[test]
fn plaintext_open_reports_pending_exactly_when_the_key_path_is_occupied() {
    for (entry, expected) in KeyPathEntry::ALL {
        let scratch = ScratchDir::new("pk_occupied_plaintext_open");
        let backup = backup_in(&scratch);
        let dir = estates_in(&scratch);
        let path = dir.join("estate.sqlite");

        // A plaintext estate made with nothing at db.key.
        let first = open(&path, &backup);
        assert!(!first.encryption_pending(), "{entry:?}: no key, nothing pending");
        first.close().expect("close");
        assert_eq!(header(&path), PLAINTEXT_MAGIC.to_vec(), "{entry:?}: plaintext on disk");

        entry.place(&dir);
        let occupied = persistence_kit::install_key_path_occupied(&dir);
        assert_eq!(occupied, expected, "{entry:?}: the function's answer");

        let s = open(&path, &backup);
        assert_eq!(s.encryption_pending(), occupied, "{entry:?}: the open agrees with the function");
        s.close().expect("close");
        assert_eq!(header(&path), PLAINTEXT_MAGIC.to_vec(), "{entry:?}: the file stays plaintext");
    }
}

/// V9a: with nothing at `db.key`, the function says false and an open of an
/// absent estate file creates it plaintext.
#[test]
fn absent_estate_file_with_nothing_at_db_key_is_created_plaintext() {
    let scratch = ScratchDir::new("pk_occupied_absent_plain");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");

    assert!(!persistence_kit::install_key_path_occupied(&dir));
    let s = open(&path, &backup);
    assert!(!s.encryption_pending(), "a new estate is not pending");
    s.close().expect("close");
    assert_eq!(header(&path), PLAINTEXT_MAGIC.to_vec(), "the new estate is plaintext");
}

/// V9b: with a valid install key at `db.key`, the function says true and an
/// open of an absent estate file creates it keyed.
#[test]
fn absent_estate_file_beside_an_install_key_is_created_keyed() {
    let scratch = ScratchDir::new("pk_occupied_absent_keyed");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    create_install_key(&dir, &backup).expect("create install key");
    let path = dir.join("estate.sqlite");

    assert!(persistence_kit::install_key_path_occupied(&dir));
    let s = open(&path, &backup);
    assert!(!s.encryption_pending(), "a new estate is not pending");
    s.close().expect("close");
    assert_ne!(header(&path), PLAINTEXT_MAGIC.to_vec(), "the new estate is encrypted");
}
