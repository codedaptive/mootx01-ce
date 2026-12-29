// Gate g: the host start.

use moot_mgr::manager::ManagerError;
use moot_mgr::resident_host::ResidentHost;
use moot_mgr::NewEstatePostureSource;
use persistence_kit::install_key_path;

use super::support::{
    assert_directory_key, assert_no_directory_key, backup_records, snapshot,
    write_default_estate, CatalogState, Case, HOST_NOW,
};

/// Gate g1, plaintext posture and no key. The host starts, and the start creates no key and no
/// backup record. The start loads only.
#[test]
fn gate_g1_plaintext_start_creates_no_key() {
    let case = Case::new("g1");
    write_default_estate(CatalogState::Plaintext);
    let mut host = ResidentHost::new(case.host_config(NewEstatePostureSource::DefaultEstate), HOST_NOW);
    host.start().expect("a plaintext posture starts with no key");
    host.stop();
    drop(host);
    assert_no_directory_key(&case.estates());
    assert!(backup_records(&case.backup()).is_empty(), "no key, so no backup record");
}

/// Gate g2, encrypted posture and no key. The start creates the key and its backup record, and
/// then serves.
#[test]
fn gate_g2_encrypted_start_creates_key() {
    let case = Case::new("g2");
    write_default_estate(CatalogState::Encrypted);
    let mut host = ResidentHost::new(case.host_config(NewEstatePostureSource::DefaultEstate), HOST_NOW);
    host.start().expect("an encrypted posture with no key creates the key and starts");
    host.stop();
    drop(host);
    assert_directory_key(&case.estates());
    assert_eq!(backup_records(&case.backup()).len(), 1, "the new key has one backup record");
}

#[test]
fn gate_g_off_start_leaves_planted_key_and_backup_untouched() {
    let case = Case::new("g-off-key");
    write_default_estate(CatalogState::Off);
    let estates = case.estates();
    std::fs::create_dir_all(&estates).expect("create estates directory");
    std::fs::write(install_key_path(&estates), b"not a usable key").expect("plant key");
    let key_before = std::fs::read(install_key_path(&estates)).expect("read planted key");
    std::fs::create_dir_all(case.backup()).expect("create backup directory");
    std::fs::write(case.backup().join("marker"), b"keep").expect("plant backup marker");
    let backup_before = snapshot(&case.backup());

    let mut host = ResidentHost::new(case.host_config(NewEstatePostureSource::DefaultEstate), HOST_NOW);
    host.start().expect("off starts without loading the planted key");
    host.stop();
    drop(host);

    assert_eq!(std::fs::read(install_key_path(&estates)).expect("read key"), key_before);
    assert_eq!(snapshot(&case.backup()), backup_before);
}

#[test]
fn gate_g_off_start_creates_no_key_or_backup() {
    let case = Case::new("g-off-empty");
    write_default_estate(CatalogState::Off);
    let mut host = ResidentHost::new(case.host_config(NewEstatePostureSource::DefaultEstate), HOST_NOW);
    host.start().expect("off starts with no key");
    host.stop();
    drop(host);
    assert_no_directory_key(&case.estates());
    assert!(backup_records(&case.backup()).is_empty());
}

/// Gate g3, plaintext posture and an unreadable key (a directory at db.key). The start fails with
/// a storage error, and nothing at the key path is replaced.
#[test]
fn gate_g3_plaintext_start_over_unreadable_key_fails() {
    let case = Case::new("g3");
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    std::fs::create_dir_all(install_key_path(&estates)).expect("a directory at the key path");
    std::fs::write(install_key_path(&estates).join("marker"), b"keep").expect("a marker inside");
    let before = snapshot(&estates);

    let mut host = ResidentHost::new(case.host_config(NewEstatePostureSource::DefaultEstate), HOST_NOW);
    let err = host.start().expect_err("an unreadable key must stop the start");
    drop(host);

    assert!(matches!(err, ManagerError::Storage { .. }), "expected a Storage error, got {err:?}");
    assert_eq!(snapshot(&estates), before, "the unreadable key at the key path is left as found");
    assert!(backup_records(&case.backup()).is_empty(), "the failed start writes no backup record");
}
