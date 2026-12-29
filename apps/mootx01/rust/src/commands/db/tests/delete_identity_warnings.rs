// codechi:test rit
use super::*;

/// Read the manifest UUID with a regular file blocking the identity folder,
/// which makes every store operation fail, then with absent identity custody.
/// Neither read changes db.key or its backup. Absent and zero-byte databases
/// are refused without provisioning a database, a db key or a backup record.
#[test]
fn delete_identity_read_mints_no_key() {
    let s = configuration("delete-identity-read");
    make(&s, "work", false, 0).unwrap();
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let expected = manifest_uuid(&s, &record);
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    let db_key = std::fs::read(&key_path).unwrap();
    let records = backup_bytes(&s.dir.join("key-backup"));

    let folder = s.identity_folder();
    let obstruction = b"identity custody must not be contacted";
    std::fs::write(&folder, obstruction).unwrap();
    let identity_store = FileEstateIdentityKeyStore::new(folder.clone());
    let store_error = identity_store.load_private_key(expected).unwrap_err().to_string();
    assert!(store_error.contains("identity folder is not a directory"), "setup: even a load refuses the obstructed folder: {store_error}");
    assert!(identity_store.store_private_key(&SigningKey::from_bytes(&[0x5a; 32]), expected).is_err(), "setup: storing also refuses the obstructed folder");
    assert!(identity_store.delete_private_key(expected).is_err(), "setup: deleting also refuses the obstructed folder");
    assert_eq!(read_estate_id_for_delete(&record, &s.backup(), 0).unwrap(), expected, "the UUID is readable even when every identity-store operation fails");
    assert_eq!(std::fs::read(&folder).unwrap(), obstruction, "the identity-folder obstruction is unchanged");
    std::fs::remove_file(&folder).unwrap();
    assert_eq!(read_estate_id_for_delete(&record, &s.backup(), 0).unwrap(), expected, "the manifest's UUID with no identity folder");
    assert!(!folder.exists(), "the read creates no identity folder");
    assert_eq!(std::fs::read(&key_path).unwrap(), db_key, "db.key is unchanged");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "no backup record is written");

    let empty = s.dir.join("databases").join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let hollow = EstateRecord::with("empty", empty.clone(), EstateRecordKind::Registered, EstateBackend::Sqlite);
    assert!(read_estate_id_for_delete(&hollow, &s.backup(), 0).is_err(), "a directory with no database has no UUID to read");
    assert!(!hollow.database_path().exists(), "no estate.sqlite is created");
    assert!(!empty.join(INSTALL_KEY_FILE).exists(), "no db.key is minted");
    std::fs::write(hollow.database_path(), b"").unwrap();
    assert!(read_estate_id_for_delete(&hollow, &s.backup(), 0).is_err(), "a zero-byte database has no UUID to read");
    assert_eq!(std::fs::metadata(hollow.database_path()).unwrap().len(), 0, "the empty database is not provisioned");
    assert!(!empty.join(INSTALL_KEY_FILE).exists(), "an empty database mints no db.key");

    let absent = s.dir.join("databases").join("absent");
    let missing = EstateRecord::with("absent", absent.clone(), EstateRecordKind::Registered, EstateBackend::Sqlite);
    assert!(read_estate_id_for_delete(&missing, &s.backup(), 0).is_err(), "an absent directory has no UUID to read");
    assert!(!absent.exists(), "the read creates no estate directory");

    assert!(!folder.exists(), "still no identity folder");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "still no backup record written");
}

/// Compare an identity-disposal refusal with the store's complete error line.
/// Removing the blocking entry and rerunning `db delete` then reports success
/// and removes the estate files, db.key, its backup and the catalog record.
#[cfg(unix)]
#[test]
fn delete_rerun_after_identity_disposal_failure_finishes() {
    let s = configuration("delete-identity-rerun");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let estate_id = manifest_uuid(&s, &record);
    let folder = s.identity_folder();
    std::fs::create_dir_all(&folder).unwrap();
    chmod(&folder, 0o700);
    let blocker = folder.join(format!("{estate_id}.key"));
    std::fs::create_dir(&blocker).unwrap();
    let cause = genius_locus_kit::EstateCoordinator::dispose_estate_identity_key(estate_id, &folder)
        .expect_err("a directory at the key path is refused")
        .to_string();

    let mut refused_report = Vec::new();
    let mut refused_warn = Vec::new();
    let err = delete("work", true, &s.dir, &s.backup(), &folder, 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut refused_report, &mut refused_warn).unwrap_err();
    assert_eq!(
        err,
        format!("could not remove identity key file for estate 'work': {cause}. The catalog record is kept; rerun `mootx01 db delete work` to finish the removal.")
    );
    assert!(refused_report.is_empty(), "no success line after the refusal");
    assert!(refused_warn.is_empty(), "the UUID read succeeded: {}", String::from_utf8_lossy(&refused_warn));
    assert!(record.database_path().is_file(), "setup: the refusal left the estate in place");

    std::fs::remove_dir(&blocker).unwrap();
    let mut finished = Vec::new();
    let mut warn = Vec::new();
    delete("work", true, &s.dir, &s.backup(), &folder, 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut finished, &mut warn).unwrap();
    assert_eq!(String::from_utf8(finished).unwrap(), "Estate 'work' deleted.\n");
    assert!(warn.is_empty(), "{}", String::from_utf8_lossy(&warn));
    assert!(!record.directory.exists(), "the estate files and db.key are gone");
    assert_eq!(backup_entries(&s), 0, "the key's backup record is removed");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "the catalog record is removed");
}

#[test]
fn delete_refuses_when_the_identity_warning_cannot_be_written() {
    struct RefusingWarning(&'static str);

    impl Write for RefusingWarning {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other(self.0))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let s = configuration("delete-identity-warning-refused");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let estate_id = manifest_uuid(&s, &record);
    let identity_key_path = plant_identity_key(&s, estate_id);
    let identity_key = std::fs::read(&identity_key_path).unwrap();
    std::fs::remove_file(record.database_path()).unwrap();
    read_estate_id_for_delete(&record, &s.backup(), 0)
        .expect_err("with no database there is no UUID to read");
    std::fs::write(record.directory.join("payload.txt"), b"estate contents must survive").unwrap();
    let estate_files = backup_bytes(&record.directory);
    let db_key_path = record.directory.join(INSTALL_KEY_FILE);
    let db_key = std::fs::read(&db_key_path).unwrap();
    let backup = backup_bytes(&s.dir.join("key-backup"));
    let writer_failure = "stub warning write refusal";
    let mut warn = RefusingWarning(writer_failure);
    let mut report = Vec::new();

    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut report, &mut warn).unwrap_err();

    assert_eq!(
        err,
        format!("could not report that the identity of estate 'work' could not be read: {}", io::Error::other(writer_failure))
    );
    assert!(report.is_empty(), "the refusal prints no success line");
    assert!(record.directory.is_dir(), "the estate directory is kept");
    assert_eq!(backup_bytes(&record.directory), estate_files, "every estate entry keeps its name and original bytes");
    assert_eq!(std::fs::read(&db_key_path).unwrap(), db_key, "db.key is unchanged");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), backup, "the db key's backup record is unchanged");
    assert_eq!(std::fs::read(&identity_key_path).unwrap(), identity_key, "an unreadable UUID leaves the identity key unchanged");
    let catalog = EstateCatalog::open().unwrap();
    let remaining = catalog.record_named("work").expect("the catalog record is kept");
    assert_eq!(remaining.directory, record.directory);
}
