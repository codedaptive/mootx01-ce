// codechi:test rit
// Tests of key creation, backup restore and the key-missing hard stop.

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::create_install_key;
use persistence_kit::load_install_key;

use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKind;
use super::test_support::*;

#[test]
fn a_new_registered_estate_creates_its_key_with_a_backup_and_is_encrypted() {
    let dir = scratch("registered");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    let (posture, _, _) = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap();
    assert_eq!(posture.kind, EstateOpenPostureKind::NewEncrypted);
    assert!(!posture.is_plaintext());
    assert!(dir.join(INSTALL_KEY_FILE).is_file(), "the key is created beside the database");
    assert_eq!(backup_records(&dir), 1, "the first key is backed up as it is created");
    let loaded = load_install_key(&dir, &backup).expect("the created key loads");
    assert_eq!(loaded.key, std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap());
}

#[test]
fn a_new_estate_recovers_its_backed_up_key_instead_of_making_another() {
    let dir = scratch("new-recovered");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    let original = create_install_key(&dir, &backup).unwrap();
    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    let (posture, _, _) = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap();
    assert_eq!(posture.kind, EstateOpenPostureKind::NewEncrypted);
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), original,
               "the key file is recreated from the backup, not minted");
}

#[test]
fn a_registered_encrypted_estate_restores_a_missing_key_file_from_its_backup() {
    let dir = scratch("ciphertext-restored");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    let original = create_install_key(&dir, &backup).unwrap();
    std::fs::write(&db, [0x9au8; 64]).unwrap();
    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    let (posture, _, _) = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap();
    assert_eq!(posture.kind, EstateOpenPostureKind::ExistingEncrypted);
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), original);
}

/// A registered encrypted estate with no key file and no backup is a hard
/// stop carrying the library's fix-it text (K-7), and nothing is minted:
/// no key file, no backup record, the database untouched.
#[test]
fn a_registered_encrypted_estate_with_its_key_missing_hard_stops_and_mints_nothing() {
    let dir = scratch("ciphertext-no-key");
    let db = dir.join("estate.sqlite");
    std::fs::write(&db, [0x9au8; 64]).unwrap();
    let backup = scratch_backup(&dir);
    match EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)) {
        Err(e @ EstateOpenPostureError::EncryptedEstateKeyMissing { .. }) => {
            let text = e.to_string();
            assert!(text.contains("MOOTx01 will not make a new key"), "the library's fix-it, as given: {text}");
            assert!(text.contains("key-backup"), "the fix-it names the backup location: {text}");
        }
        other => panic!("expected EncryptedEstateKeyMissing, got {other:?}"),
    }
    assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "no key was minted");
    assert_eq!(backup_records(&dir), 0, "no backup record was written");
    assert_eq!(std::fs::read(&db).unwrap(), vec![0x9au8; 64], "the database is untouched");
}

/// Something at the key path that is not a usable key, with no backup, is
/// never replaced by a new key, whether the estate is new or encrypted.
#[test]
fn an_unusable_key_file_is_never_replaced() {
    for file in ["absent", "ciphertext"] {
        let dir = scratch(&format!("short-key-{file}"));
        let db = dir.join("estate.sqlite");
        if file == "ciphertext" {
            std::fs::write(&db, [0x9au8; 64]).unwrap();
        }
        std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 5]).unwrap();
        let backup = scratch_backup(&dir);
        let result = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup));
        if !cfg!(feature = "harness-keyfile") {
            assert!(result.is_err(), "{file}: a short key file is a hard stop, got {result:?}");
        }
        assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), vec![0x11u8; 5],
                   "{file}: the key file is left exactly as found");
        assert_eq!(backup_records(&dir), 0, "{file}: no backup record was written");
    }
}
