// codechi:test rit
//! V1 to V5: the estate open paths with an absent estate beside its aside.

use crate::common;
use common::ScratchDir;
use persistence_kit::{EstateEncryptionConfig, SqliteStorage, Storage};

use super::support::*;
use super::support_asserts::*;

/// V1. The estate is absent and its aside is present. A plaintext open refuses
/// with the guard text, names the aside, and creates nothing: the estate path stays
/// absent and the directory holds only the aside.
///
/// Without the guard, the open takes the plaintext branch of `decide_file_key`
/// (no install key, no configured key) and creates a new empty estate.
#[test]
fn v1_open_orphan_refuses_plaintext_config() {
    let scratch = ScratchDir::new("pk_orphan_v1");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    let expected = guard_text(&estate);

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::plaintext())) {
        Ok(_) => panic!("a plaintext open of an orphaned estate must refuse, but it opened and created {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (plaintext)");
    assert_absent(&estate);
    assert_listing(&dir, &[ESTATE_ASIDE_NAME]);
}

/// V2. As V1, with a row-encryption configuration. The row-encryption branch of
/// `SqliteStorage::new` skips `decide_file_key`, so the guard has to run on that
/// branch too; the refusal and the empty listing are the same.
#[test]
fn v2_open_orphan_refuses_row_encryption_config() {
    let scratch = ScratchDir::new("pk_orphan_v2");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    let expected = guard_text(&estate);

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::row_encryption())) {
        Ok(_) => panic!("a row-encryption open of an orphaned estate must refuse, but it opened and created {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (row encryption)");
    assert_absent(&estate);
    assert_listing(&dir, &[ESTATE_ASIDE_NAME]);
}

/// V3. As V1, with a configured FullDatabase key. A configured key would key a new
/// file, so an unguarded open would create an encrypted empty estate in place of
/// the plaintext original. The guard refuses before the key is applied.
#[test]
fn v3_open_orphan_refuses_full_database_config() {
    let scratch = ScratchDir::new("pk_orphan_v3");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    let expected = guard_text(&estate);
    let key: Vec<u8> = (0u8..32).collect();

    let err = match SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::full_database_with_key(key))) {
        Ok(_) => panic!("a FullDatabase open of an orphaned estate must refuse, but it opened and created {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteStorage::new (FullDatabase)");
    assert_absent(&estate);
    assert_listing(&dir, &[ESTATE_ASIDE_NAME]);
}

/// V4. Control. An empty estates directory holds no orphan, so a new estate opens
/// and its file is created. The guard passes here, and it must keep passing.
#[test]
fn v4_control_new_estate_opens_in_empty_dir() {
    let scratch = ScratchDir::new("pk_orphan_v4");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    estate_encryption::check_pre_encryption_orphan(&estate)
        .expect("precondition: an empty directory holds no orphan");

    let storage = SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::plaintext()))
        .expect("a new estate in an empty directory opens");
    storage.open(&schema()).expect("open schema");
    storage.close().expect("close");
    assert!(estate.is_file(), "the new estate was created at {estate:?}");
}

/// V5. Control. The estate is present, beside its aside and an `.encrypting`
/// sidecar. The canonical name is not absent, so the guard passes and the open
/// succeeds. An estate that is present is never an orphan, whatever sits beside it.
#[test]
fn v5_control_encrypting_in_progress_estate_opens() {
    let scratch = ScratchDir::new("pk_orphan_v5");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    open_plaintext_estate(&dir, &backup).close().expect("close the plaintext estate");
    plant_aside(&dir, ESTATE_ASIDE_NAME);
    std::fs::write(dir.join("estate.sqlite.encrypting"), b"partial copy").expect("write the .encrypting sidecar");
    estate_encryption::check_pre_encryption_orphan(&estate)
        .expect("precondition: a present estate is not an orphan");

    let storage = SqliteStorage::new(config(&estate, &backup, EstateEncryptionConfig::plaintext()))
        .expect("an estate that is present beside an aside opens");
    storage.open(&schema()).expect("open schema");
    storage.close().expect("close");
}
