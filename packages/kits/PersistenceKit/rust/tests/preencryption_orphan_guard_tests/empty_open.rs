// codechi:test rit
//! V12 to V15 and V18 to V20: the open paths with a zero-length estate, with and without an aside.

use crate::common;
use common::ScratchDir;
use persistence_kit::{EstateEncryptionConfig, SqliteStorage, Storage};

use super::support::*;
use super::support_asserts::*;

/// V12. R-123. A zero-length estate file with its aside beside it, opened plaintext.
/// `decide_file_key` classifies the empty file `Empty`, a new database. Without the
/// guard that arm would open it as a plaintext estate. The guard runs on the arm and
/// refuses with its text before any key is loaded or any byte is written: the empty
/// file is still zero bytes, the aside is unchanged, and the directory holds only the
/// two files planted.
#[test]
fn v12_open_empty_orphan_refuses_plaintext_config() {
    let scratch = ScratchDir::new("pk_orphan_v12");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = plant_empty_canonical(&dir, ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    assert_state(&estate, estate_encryption::EstateFileState::Empty);
    let expected = guard_text(&estate);

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::plaintext())) {
        Ok(_) => panic!("a plaintext open of a zero-length estate with an aside must refuse, but it opened {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (plaintext, zero-length)");
    assert_empty_and_aside_untouched(&estate, &aside);
    assert_listing(&dir, &[ESTATE_NAME, ESTATE_ASIDE_NAME]);
}

/// V13. R-123. As V12, with a configured FullDatabase key. The `Empty` arm would key
/// the empty file as a new database, turning it into an encrypted estate under the
/// canonical name while the aside keeps the only copy of the data. The guard refuses
/// before the key is applied: the file stays zero bytes and no key is written into it.
#[test]
fn v13_open_empty_orphan_refuses_full_database_config() {
    let scratch = ScratchDir::new("pk_orphan_v13");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = plant_empty_canonical(&dir, ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    assert_state(&estate, estate_encryption::EstateFileState::Empty);
    let expected = guard_text(&estate);
    let key: Vec<u8> = (0u8..32).collect();

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::full_database_with_key(key))) {
        Ok(_) => panic!("a FullDatabase open of a zero-length estate with an aside must refuse, but it opened {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (FullDatabase, zero-length)");
    assert_empty_and_aside_untouched(&estate, &aside);
    assert_listing(&dir, &[ESTATE_NAME, ESTATE_ASIDE_NAME]);
}

/// V14. R-123. A zero-length estate file with a non-empty `-wal` sibling, the aside,
/// and a configured FullDatabase key. SQLite may replay the sibling, so the file is
/// not a new database: `detect_estate_file_state` classifies it `Ciphertext`, and
/// that arm applies the configured key. The guard runs on that arm too, so the open
/// refuses with the guard text before any key is applied. The empty file, the
/// sibling, and the aside are all left as they were.
#[test]
fn v14_open_empty_orphan_with_wal_refuses_full_database_config() {
    let scratch = ScratchDir::new("pk_orphan_v14");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = plant_empty_canonical(&dir, ESTATE_NAME);
    let wal = dir.join(ESTATE_WAL_NAME);
    std::fs::write(&wal, b"wal").expect("write the non-empty wal sibling");
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    assert_state(&estate, estate_encryption::EstateFileState::Ciphertext);
    let expected = guard_text(&estate);
    let key: Vec<u8> = (0u8..32).collect();

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::full_database_with_key(key))) {
        Ok(_) => panic!("a FullDatabase open of a zero-length estate with a wal sibling and an aside must refuse, but it opened {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (FullDatabase, zero-length with wal)");
    assert_empty_and_aside_untouched(&estate, &aside);
    assert_eq!(std::fs::read(&wal).expect("read the wal sibling"), b"wal", "a refused call must leave the wal sibling unaltered");
    assert_listing(&dir, &[ESTATE_NAME, ESTATE_WAL_NAME, ESTATE_ASIDE_NAME]);
}

/// V15. R-123. A zero-length estate file with its aside, opened with row encryption.
/// The row-encryption branch of `SqliteStorage::new` skips `decide_file_key` and runs
/// the guard before `sqlite_open_v2`, so it refuses here. This vector pins that the
/// row-encryption open keeps refusing a zero-length estate beside an aside.
#[test]
fn v15_open_empty_orphan_refuses_row_encryption_config() {
    let scratch = ScratchDir::new("pk_orphan_v15");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = plant_empty_canonical(&dir, ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    assert_state(&estate, estate_encryption::EstateFileState::Empty);
    let expected = guard_text(&estate);

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::row_encryption())) {
        Ok(_) => panic!("a row-encryption open of a zero-length estate with an aside must refuse, but it opened {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (row encryption, zero-length)");
    assert_empty_and_aside_untouched(&estate, &aside);
    assert_listing(&dir, &[ESTATE_NAME, ESTATE_ASIDE_NAME]);
}

/// V18. R-123 control. A zero-length estate with no aside beside it is a new
/// database, and both a plaintext open and a FullDatabase keyed open take it. The
/// guard refuses a zero-length file only when an aside holds an estate, so the
/// empty file alone must not be refused on either arm.
#[test]
fn v18_control_zero_length_estate_without_aside_opens() {
    let key: Vec<u8> = (0u8..32).collect();
    let cases = [
        ("plaintext", EstateEncryptionConfig::plaintext()),
        ("full_database", EstateEncryptionConfig::full_database_with_key(key)),
    ];
    for (label, encryption) in cases {
        let scratch = ScratchDir::new(&format!("pk_orphan_v18_{label}"));
        let backup = backup_in(&scratch);
        let dir = estates_in(&scratch);
        let estate = plant_empty_canonical(&dir, ESTATE_NAME);
        assert_state(&estate, estate_encryption::EstateFileState::Empty);
        estate_encryption::check_pre_encryption_orphan(&estate)
            .expect("precondition: a zero-length estate with no aside is not an orphan");

        let storage = SqliteStorage::new(config(&estate, &backup, encryption))
            .unwrap_or_else(|e| panic!("a zero-length estate with no aside opens ({label}): {e}"));
        storage.open(&schema()).unwrap_or_else(|e| panic!("open schema ({label}): {e}"));
        storage.close().unwrap_or_else(|e| panic!("close ({label}): {e}"));
        assert!(estate.is_file(), "the estate is still a file at {estate:?} ({label})");
    }
}

/// V19. R-123, the plaintext twin of V14. A zero-length estate file with a non-empty
/// `-wal` sibling and its aside, opened plaintext with no install key anywhere. The WAL
/// bytes make the file classify `Ciphertext` (R-55), so `decide_file_key` takes the
/// `Ciphertext` arm: it runs the R-55 link check and then the guard before any key is
/// loaded. The guard refuses with its text and names the aside, so the install-key load
/// never runs. The empty file, the WAL sibling, and the aside are left as they were, no
/// key file is created, and the directory holds only the three planted names. Parity
/// pin: Swift V20 in `PreEncryptionOrphanGuardTests+ZeroLength.swift` covers the same input.
#[test]
fn v19_open_empty_orphan_with_wal_refuses_plaintext_config() {
    let scratch = ScratchDir::new("pk_orphan_v19");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = plant_empty_canonical(&dir, ESTATE_NAME);
    let wal = dir.join(ESTATE_WAL_NAME);
    std::fs::write(&wal, b"wal").expect("write the non-empty wal sibling");
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    assert_state(&estate, estate_encryption::EstateFileState::Ciphertext);
    let key_path = estate_encryption::install_key_path(&dir);
    assert!(
        std::fs::symlink_metadata(&key_path).is_err(),
        "precondition: no install key at {key_path:?}"
    );
    let expected = guard_text(&estate);

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::plaintext())) {
        Ok(_) => panic!("a plaintext open of a zero-length estate with a wal sibling and an aside must refuse, but it opened {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (plaintext, zero-length with wal)");
    assert_empty_and_aside_untouched(&estate, &aside);
    assert_eq!(std::fs::read(&wal).expect("read the wal sibling"), b"wal", "a refused call must leave the wal sibling unaltered");
    assert_listing(&dir, &[ESTATE_NAME, ESTATE_WAL_NAME, ESTATE_ASIDE_NAME]);
    assert_absent(&key_path);
}

/// V20. Control for V19: the same zero-length estate with a non-empty `-wal` sibling,
/// opened plaintext with no install key, but with no aside beside it. The estate is not
/// an orphan (R-93), so the guard passes and the `Ciphertext` arm goes on to `load_key`.
/// Nothing is at the install key path or in the scratch backup, so `load_install_key`
/// refuses with `InstallKeyUnrecoverable` (K-7: neither copy is usable, and no key is
/// ever created). The open is refused, not opened, and the refusal is that key error,
/// not the guard's text. The `-wal` sibling and the zero-length estate are unchanged,
/// and no key file is created.
#[test]
fn v20_control_open_empty_with_wal_without_aside_refuses_on_missing_key() {
    let scratch = ScratchDir::new("pk_orphan_v20");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = plant_empty_canonical(&dir, ESTATE_NAME);
    let wal = dir.join(ESTATE_WAL_NAME);
    std::fs::write(&wal, b"wal").expect("write the non-empty wal sibling");
    assert_state(&estate, estate_encryption::EstateFileState::Ciphertext);
    estate_encryption::check_pre_encryption_orphan(&estate)
        .expect("precondition: with no aside the zero-length estate is not an orphan");
    let key_path = estate_encryption::install_key_path(&dir);
    assert!(
        std::fs::symlink_metadata(&key_path).is_err(),
        "precondition: no install key at {key_path:?}"
    );

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::plaintext())) {
        Ok(_) => panic!("a plaintext open of a zero-length estate with a wal sibling and no install key must refuse, but it opened {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert!(
        err.contains("no usable backup was found"),
        "the control must refuse on the missing install key (InstallKeyUnrecoverable), got: {err}"
    );
    assert!(
        err.contains("the key file is absent; the backup record is absent"),
        "the control's key error must say both the key file and the backup record are absent, got: {err}"
    );
    assert!(
        !err.contains(ESTATE_ASIDE_NAME),
        "the control has no aside, so its refusal must not name one (it is not the guard text), got: {err}"
    );
    assert_eq!(
        std::fs::symlink_metadata(&estate).expect("stat the zero-length estate").len(),
        0,
        "a refused call must leave {estate:?} zero bytes"
    );
    assert_eq!(std::fs::read(&wal).expect("read the wal sibling"), b"wal", "a refused call must leave the wal sibling unaltered");
    assert_listing(&dir, &[ESTATE_NAME, ESTATE_WAL_NAME]);
    assert_absent(&key_path);
}
