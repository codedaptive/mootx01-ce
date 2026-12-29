// Gate d: an encrypted posture with no obtainable key refuses.

use moot_mgr::NewEstatePostureSource;
use persistence_kit::{install_key_path, InstallKeyBackup};

use super::support::{
    assert_key_unavailable, estate_file, request, snapshot, write_default_estate, CatalogState,
    Case, NOW,
};

/// Gate d1, encrypted posture with a directory at the key path. The key cannot be obtained, so the
/// create refuses with EstateKeyUnavailable. No .sqlite is written, and the directory at db.key
/// is untouched.
#[test]
fn gate_d1_unreadable_key_refuses_and_is_unchanged() {
    let case = Case::new("d1");
    write_default_estate(CatalogState::Encrypted);
    let estates = case.estates();
    std::fs::create_dir_all(install_key_path(&estates)).expect("a directory at the key path");
    std::fs::write(install_key_path(&estates).join("marker"), b"keep").expect("a marker inside");
    let before = snapshot(&estates);

    let mut admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let err = admin
        .provision(&request("PostureD1", "SQLite"), NOW)
        .expect_err("an encrypted posture with no obtainable key must refuse");
    drop(admin);

    assert_key_unavailable(&err);
    assert_eq!(
        snapshot(&estates),
        before,
        "no .sqlite is created, and the directory at db.key is untouched"
    );
    assert!(!case.backup().exists(), "the refusal writes no backup record");
}

/// Gate d2, encrypted posture over an encrypted estate with no key (R-78). The create refuses to
/// mint a first key into a directory that holds an encrypted estate, so the provision fails with
/// EstateKeyUnavailable. Nothing is minted, and the estate file keeps its bytes. The backup folder
/// named with `with_install_key_backup` is not created.
#[test]
fn gate_d2_ciphertext_estate_refuses_mint() {
    let case = Case::new("d2");
    write_default_estate(CatalogState::Encrypted);
    let estates = case.estates();
    std::fs::create_dir_all(&estates).expect("the estates directory");
    let existing = estate_file(&estates, &uuid::Uuid::new_v4().to_string());
    std::fs::write(&existing, vec![0xA5u8; 4096]).expect("an encrypted estate file");
    let before = snapshot(&estates);

    let explicit_backup = case.root.join("explicit-backup");
    let mut admin = case
        .admin(NewEstatePostureSource::DefaultEstate)
        .with_install_key_backup(InstallKeyBackup::Directory(explicit_backup.clone()));
    let err = admin
        .provision(&request("PostureD2", "SQLite"), NOW)
        .expect_err("an encrypted estate with no key must refuse the provision");
    drop(admin);

    assert_key_unavailable(&err);
    assert_eq!(
        snapshot(&estates),
        before,
        "no key is minted over an encrypted estate, and no .sqlite is written"
    );
    assert!(!explicit_backup.exists(), "the refusal creates no backup folder");
}
