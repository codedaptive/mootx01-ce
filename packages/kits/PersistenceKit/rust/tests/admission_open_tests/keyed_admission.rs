// codechi:test rit
//! G7: admission of estates under a configured key and under the install key.

use super::*;

// ─────────────────────────────────────────────────────────────────
// G7: keyed estates
// ─────────────────────────────────────────────────────────────────

/// G7 (G3 keyed): a ciphertext rollback-journal estate under a configured key
/// is admitted as `Ciphertext`, reads its ledger and catalog, and is
/// byte-identical with no sidecar after the drop. The install-key custody is
/// never consulted, so no backup record appears.
#[test]
fn g7_keyed_refused_admission_leaves_rollback_journal_file_byte_identical() {
    let scratch = ScratchDir::new("adm_g7_cfg_g3");
    let backup = backup_in(&scratch);
    let path = estates_in(&scratch).join("estate.sqlite");
    let key = configured_key();
    build_estate(&path, &backup, EstateEncryptionConfig::full_database_with_key(key.clone()));
    to_rollback_journal(&path, Some(&key));
    assert_ne!(&bytes(&path)[..16], PLAINTEXT_MAGIC, "precondition: the fixture is ciphertext");
    assert_no_sidecars(&path);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::full_database_with_key(key)));
    assert_eq!(storage.admitted_file_state(), Some(SqliteEstateFileState::Ciphertext));
    assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Version(KIT_VERSION)));
    assert_eq!(storage.table_exists(ITEMS), Ok(true));
    drop(storage);

    assert_eq!(bytes(&path), before, "the refused keyed admission leaves the file byte-identical");
    assert_no_sidecars(&path);
    assert!(!exists(&backup_dir(&scratch)), "a configured key never touches the install-key backup");
}

/// G7 (G5 keyed): with a configured key, `admit` on an absent file returns
/// `None` and creates nothing.
#[test]
fn g7_keyed_admit_on_absent_file_returns_nil_and_creates_nothing() {
    let scratch = ScratchDir::new("adm_g7_cfg_g5");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");

    assert_admits_none(config(&path, &backup, EstateEncryptionConfig::full_database_with_key(configured_key())));
    assert_eq!(snapshot(&dir), BTreeMap::new(), "nothing was created in the estate directory");
    assert!(!exists(&backup_dir(&scratch)), "no backup record was created");
}

/// G7 (G5 keyed, absent parent): with a configured key and the parent
/// directory absent, `admit` returns `None` and creates neither the directory,
/// the file nor a backup record.
#[test]
fn g7_keyed_admit_under_absent_parent_returns_nil_and_creates_nothing() {
    let scratch = ScratchDir::new("adm_g7_cfg_parent");
    let backup = backup_in(&scratch);
    let parent = scratch.path().join("missing");
    let path = parent.join("estate.sqlite");

    assert_admits_none(config(&path, &backup, EstateEncryptionConfig::full_database_with_key(configured_key())));
    assert!(!exists(&parent), "the parent directory was not created");
    assert!(!exists(&path), "the file was not created");
    assert!(!exists(&backup_dir(&scratch)), "no backup record was created");
}

/// G7 (Rust, install key present): admitting an install-key estate with
/// `db.key` present reads it as `Ciphertext` and writes nothing beside it:
/// the estate directory (listing, mtimes and bytes of `db.key` and the
/// estate) and the backup location are unchanged after the drop.
#[test]
fn g7_install_key_admission_with_db_key_present_writes_nothing_beside_the_file() {
    let scratch = ScratchDir::new("adm_g7_ik_present");
    let (dir, path, backup) = install_key_rollback_fixture(&scratch);
    let estates_before = snapshot(&dir);
    let backup_before = snapshot(&backup_dir(&scratch));
    assert!(!backup_before.is_empty(), "precondition: the backup record exists");

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    assert_eq!(storage.admitted_file_state(), Some(SqliteEstateFileState::Ciphertext));
    assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Version(KIT_VERSION)));
    drop(storage);

    assert_eq!(snapshot(&dir), estates_before, "nothing beside the estate changed (db.key, sidecars, the file)");
    assert_eq!(snapshot(&backup_dir(&scratch)), backup_before, "the backup location is unchanged");
}

/// G7 (Rust, install key absent, backup record present): admission is
/// load-only, so it refuses with `BackendUnavailable` naming `<dir>/db.key`
/// rather than restoring the key. Neither `db.key` nor a backup record is
/// created, and the estate file is unchanged.
#[test]
fn g7_install_key_admission_with_db_key_absent_refuses_and_restores_nothing() {
    let scratch = ScratchDir::new("adm_g7_ik_absent");
    let (dir, path, backup) = install_key_rollback_fixture(&scratch);
    let key_path = install_key_path(&dir);
    std::fs::remove_file(&key_path).expect("remove db.key");
    let backup_before = snapshot(&backup_dir(&scratch));
    assert!(!backup_before.is_empty(), "precondition: the backup record exists");
    let before = bytes(&path);

    match SqliteStorage::admit(config(&path, &backup, EstateEncryptionConfig::plaintext())) {
        Err(StorageError::BackendUnavailable { reason }) => {
            let named = key_path.to_string_lossy().into_owned();
            assert!(reason.contains(&named), "the refusal names {named}: {reason}");
        }
        Err(e) => panic!("expected BackendUnavailable, got {e:?}"),
        Ok(Some(storage)) => panic!(
            "admission must not restore the key and open (state {:?})",
            storage.admitted_file_state()
        ),
        Ok(None) => panic!("an existing estate file must not read as absent"),
    }

    assert!(!exists(&key_path), "admission did not restore db.key");
    assert_eq!(snapshot(&backup_dir(&scratch)), backup_before, "no backup record was created or changed");
    assert_eq!(bytes(&path), before, "the estate file is unchanged");
}
