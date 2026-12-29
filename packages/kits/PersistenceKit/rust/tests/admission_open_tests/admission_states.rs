// codechi:test zit

use super::*;


#[test]
fn g3_refused_admission_leaves_rollback_journal_file_byte_identical() {
    let scratch = ScratchDir::new("adm_g3");
    let (path, backup) = plaintext_rollback_fixture(&scratch);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    assert_eq!(
        storage.admitted_file_state(),
        Some(SqliteEstateFileState::Plaintext { journal: SqliteJournalFormat::Rollback })
    );
    assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Version(KIT_VERSION)));
    assert_eq!(storage.table_exists(ITEMS), Ok(true));
    drop(storage);

    assert_eq!(bytes(&path), before, "the refused admission leaves the file byte-identical");
    assert_eq!(header_18_19(&path), ROLLBACK_HEADER, "the journal mode is unchanged (01 01)");
    assert_no_sidecars(&path);
}


#[test]
fn g4_admission_close_keeps_a_crashed_writers_wal_frames() {
    let scratch = ScratchDir::new("adm_g4");
    let (path, backup) = crashed_writer_wal_fixture(&scratch);
    let wal_path = sidecar(&path, "-wal");
    let wal_before = bytes(&wal_path);
    let main_before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    assert_eq!(
        storage.admitted_file_state(),
        Some(SqliteEstateFileState::Plaintext { journal: SqliteJournalFormat::Wal })
    );
    storage.open_existing(&schema()).expect("register the kit read-only");
    assert_eq!(val(&storage, "wal-1").as_deref(), Some("in the wal"), "the WAL rows are visible");
    assert_eq!(storage.row_store().count(ITEMS, None), Ok(3), "the seed row and both WAL rows read");
    drop(storage);

    assert_eq!(bytes(&path), main_before, "the admission's close did not checkpoint into the main file");
    assert_eq!(bytes(&wal_path), wal_before, "the crashed writer's -wal frames survive");
}


#[test]
fn g5_admit_on_absent_file_returns_nil_and_creates_nothing() {
    let scratch = ScratchDir::new("adm_g5_file");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");

    assert_admits_none(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    assert_eq!(snapshot(&dir), BTreeMap::new(), "nothing was created in the estate directory");
    assert!(!exists(&backup_dir(&scratch)), "no backup record was created");
}

#[test]
fn g5_admit_under_absent_parent_returns_nil_and_creates_nothing() {
    let scratch = ScratchDir::new("adm_g5_parent");
    let backup = backup_in(&scratch);
    let parent = scratch.path().join("missing");
    let path = parent.join("estate.sqlite");

    assert_admits_none(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    assert!(!exists(&parent), "the parent directory was not created");
    assert!(!exists(&path), "the file was not created");
}


#[test]
fn g9_admit_on_zero_byte_file_reports_empty_and_leaves_it_empty() {
    let scratch = ScratchDir::new("adm_g9");
    let backup = backup_in(&scratch);
    let path = estates_in(&scratch).join("estate.sqlite");
    std::fs::write(&path, b"").expect("create the empty file");

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    assert_eq!(storage.admitted_file_state(), Some(SqliteEstateFileState::Empty));
    drop(storage);

    assert_eq!(std::fs::metadata(&path).expect("stat").len(), 0, "the empty file stays zero bytes");
}
