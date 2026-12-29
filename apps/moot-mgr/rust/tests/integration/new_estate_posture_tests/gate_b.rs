// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::path::Path;

#[cfg(unix)]
use genius_locus_kit::coordinator::EstateLifetime;
#[cfg(unix)]
use moot_mgr::estate_admin::EstateAdmin;
use moot_mgr::NewEstatePostureSource;
use persistence_kit::{create_install_key, install_key_path, EncryptionMode, InstallKeyBackup};

use super::support::{
    assert_no_directory_key, assert_plaintext, backup_records, estate_file, provision_sqlite,
    snapshot, write_default_estate, CatalogState, Case,
};

/// Gate b, the default estate reads plaintext and no key exists. The new estate is plaintext
/// SQLite, and the posture creates no key and no backup record.
#[test]
fn gate_b_plaintext_posture_writes_plaintext_without_key() {
    let case = Case::new("b-plain");
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    let mut admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let uuid = provision_sqlite(&mut admin, &estates, "PostureB");
    let handle = admin.handle_for(&admin.payload().hosted[0].estate_uuid).expect("hosted estate");
    assert_eq!(
        admin.coordinator().migration_storage(&handle).expect("estate storage")
            .configuration().encryption_config.mode,
        EncryptionMode::Off
    );
    drop(admin);
    assert_plaintext(&estate_file(&estates, &uuid));
    assert_no_directory_key(&estates);
    assert!(backup_records(&case.backup()).is_empty(), "no key, so no backup record");
}

#[test]
fn gate_b_plaintext_posture_admits_when_key_exists() {
    let case = Case::new("b-admit");
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    std::fs::create_dir_all(&estates).expect("the estates directory");
    create_install_key(&estates, &InstallKeyBackup::Directory(case.backup()))
        .expect("the key in place");
    let key_before = snapshot(&estates).get(Path::new("db.key")).cloned();
    let backup_before = snapshot(&case.backup());

    let mut admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let uuid = provision_sqlite(&mut admin, &estates, "PostureBAdmitted");
    let handle = admin.handle_for(&admin.payload().hosted[0].estate_uuid).expect("hosted estate");
    assert_eq!(
        admin.coordinator().migration_storage(&handle).expect("estate storage")
            .configuration().encryption_config.mode,
        EncryptionMode::Off
    );
    drop(admin);

    assert_plaintext(&estate_file(&estates, &uuid));
    assert_eq!(snapshot(&estates).get(Path::new("db.key")).cloned(), key_before);
    assert_eq!(snapshot(&case.backup()), backup_before, "the backup record is untouched");
}

#[cfg(unix)]
#[test]
fn gate_b_plaintext_create_through_link_admits_when_key_exists() {
    let case = Case::new("b-through-link");
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    std::fs::create_dir_all(&estates).expect("the estates directory");
    let link = case.root.join("estates-link");
    std::os::unix::fs::symlink(&estates, &link).expect("a link to the estates directory");
    create_install_key(&estates, &InstallKeyBackup::Directory(case.backup()))
        .expect("the key in place");
    let key_before = snapshot(&estates).get(Path::new("db.key")).cloned();
    let backup_before = snapshot(&case.backup());
    let link_backup = case.root.join("estates-link.key-backup");
    assert!(!link_backup.exists());
    let link_backup_before = snapshot(&link_backup);

    let mut admin = EstateAdmin::new(link.to_string_lossy().into_owned(), case.root.join("estates.identity"))
        .with_lifetime(EstateLifetime::Ephemeral)
        .with_posture_source(NewEstatePostureSource::DefaultEstate);
    let uuid = provision_sqlite(&mut admin, &estates, "PostureBThroughLink");
    drop(admin);

    assert_plaintext(&estate_file(&estates, &uuid));
    assert_eq!(snapshot(&estates).get(Path::new("db.key")).cloned(), key_before);
    assert_eq!(snapshot(&case.backup()), backup_before, "the backup record is untouched");
    assert_eq!(snapshot(&link_backup), link_backup_before, "the link backup is untouched");
    assert!(!link_backup.exists());
}

fn assert_plaintext_admitted_over_occupied_key_path(tag: &str, occupy: fn(&Path)) {
    let case = Case::new(tag);
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    std::fs::create_dir_all(&estates).expect("the estates directory");
    occupy(&install_key_path(&estates));
    let mut before = snapshot(&estates);
    before.retain(|path, _| path.starts_with("db.key"));
    assert!(!case.backup().exists());
    let backup_before = snapshot(&case.backup());

    let mut admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let uuid = provision_sqlite(&mut admin, &estates, "PostureBOccupied");
    drop(admin);

    assert_plaintext(&estate_file(&estates, &uuid));
    let mut after = snapshot(&estates);
    after.retain(|path, _| path.starts_with("db.key"));
    assert_eq!(after, before, "what is at db.key is untouched");
    assert_eq!(snapshot(&case.backup()), backup_before, "the backup record is untouched");
    assert!(!case.backup().exists());
}

#[test]
fn gate_b_plaintext_default_estate_with_a_directory_at_the_key_path_is_admitted() {
    assert_plaintext_admitted_over_occupied_key_path("b-dir", |key_path| {
        std::fs::create_dir_all(key_path).expect("a directory at the key path");
        std::fs::write(key_path.join("marker"), b"keep").expect("a marker inside");
    });
}

#[cfg(unix)]
#[test]
fn gate_b_plaintext_default_estate_with_a_dangling_link_at_the_key_path_is_admitted() {
    assert_plaintext_admitted_over_occupied_key_path("b-link", |key_path| {
        let target = key_path.with_file_name("absent-key-target");
        std::os::unix::fs::symlink(&target, key_path).expect("a dangling link at the key path");
    });
}
