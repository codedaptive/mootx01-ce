use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::{install_key_path, InstallKeyBackup};

#[test]
fn from_path_with_install_key_backup_writes_the_backup_into_the_given_folder() {
    let scratch = ScratchDir::new("sqlite-install-key-backup");
    let estate_dir = scratch.path().join("estate");
    std::fs::create_dir_all(&estate_dir).expect("create estate directory");
    std::fs::write(install_key_path(&estate_dir), [42u8; 32]).expect("write install key");
    let backup = scratch.path().join("key-backup");
    assert!(!backup.exists());
    let path = estate_dir.join("estate.sqlite");

    let _store = SqliteDrawerStore::from_path_with_install_key_backup(
        path.to_str().expect("UTF-8 database path"),
        1_700_000_000_000,
        None,
        5.0,
        Some(InstallKeyBackup::Directory(backup.clone())),
    )
    .expect("open keyed SQLite estate");

    assert!(backup.is_dir());
    let entries = std::fs::read_dir(&backup)
        .expect("read backup directory")
        .collect::<Result<Vec<_>, _>>()
        .expect("read backup entries");
    assert_eq!(entries.len(), 1);
}

#[test]
fn from_path_with_install_key_backup_none_opens_like_from_path() {
    let scratch = ScratchDir::new("sqlite-no-install-key-backup");
    let path = scratch.file("estate.sqlite");
    let store = SqliteDrawerStore::from_path_with_install_key_backup(
        &path,
        1_700_000_000_000,
        None,
        5.0,
        None,
    )
    .expect("open plaintext SQLite estate");

    assert!(std::fs::read(&path)
        .expect("read database")
        .starts_with(b"SQLite format 3\0"));
    assert!(!install_key_path(scratch.path()).exists());
    let estate_uuid = store.read_manifest().expect("read manifest").estate_uuid;
    drop(store);

    let reopened = SqliteDrawerStore::from_path(&path, 1_700_000_000_000, None, 5.0)
        .expect("reopen SQLite estate");
    assert_eq!(
        reopened.read_manifest().expect("read reopened manifest").estate_uuid,
        estate_uuid
    );
}
