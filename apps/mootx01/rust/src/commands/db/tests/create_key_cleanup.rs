// codechi:test rit
use super::*;

/// A create that fails after it has restored the key from a backup record
/// already on file for its estate directory. The record is planted first:
/// a key is provided for the directory, then its key file and the directory
/// are deleted, so only the record survives. The failing create restores
/// that key from the record and mints nothing. Its cleanup removes the
/// directory and the restored key file, but not the record: only a key this
/// command minted has its record deleted. The gate is the record assertions
/// below. A create that treated the restored key as its own would delete the
/// record, and the probe at the end would then mint a different key.
#[cfg(unix)]
#[test]
fn create_that_fails_after_the_key_is_restored_leaves_the_backup_record_in_place() {
    let s = configuration("create-fail-after-restore");
    // Plant the record. provide_install_key writes into an existing
    // directory, so the directory is made first.
    let dir = s.dir.join("databases").join("work");
    std::fs::create_dir_all(&dir).unwrap();
    let planted = provide_install_key(&dir.join(EstateCatalogNames::DATABASE), None, &s.backup()).unwrap().key;
    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(backup_entries(&s), 1, "only the backup record survives the planting");

    // The seam is the catalog write. The configuration directory turns
    // read-only after the databases folder and the backup folder exist
    // and the catalog has been opened. The estate directory, the restored
    // key and the backup record are all in writable folders, so the key
    // restore succeeds, and only register's atomic catalog write (a
    // temporary file beside estatecatalog.json) is refused.
    std::fs::create_dir_all(s.dir.join("databases")).unwrap();
    std::fs::create_dir_all(s.dir.join("key-backup")).unwrap();
    chmod(&s.dir.join("key-backup"), 0o700);
    EstateCatalog::open().unwrap();
    chmod(&s.dir, 0o500);
    let _writable = OwnerOnlyOnDrop(s.dir.clone());

    let err = make(&s, "work", false, 0).unwrap_err();
    // The cleanup ran to completion here, so nothing this command created
    // is left behind. The planted record was on file before the command.
    assert!(err.contains("Nothing was created"), "{err}");
    assert!(!dir.exists(), "the estate directory is gone");
    assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "no db.key remains");
    assert_eq!(backup_entries(&s), 1, "the restored key's backup record stays: this command did not mint the key");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "nothing was registered");

    // The surviving record still holds the planted key. A record is named
    // for its directory's path, so the same path restores that key rather
    // than minting a new one.
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(
        provide_install_key(&dir.join(EstateCatalogNames::DATABASE), None, &s.backup()).unwrap().key,
        planted,
        "the record restores the planted key"
    );
}

/// Here cleanup succeeds after a minted-key create fails: the key, backup
/// record and estate directory are removed. Only a failed create that minted
/// its key attempts to delete the record.
/// A key the command restored from a backup keeps its record; see
/// `create_that_fails_after_the_key_is_restored_leaves_the_backup_record_in_place`.
#[cfg(unix)]
#[test]
fn create_that_fails_after_it_mints_the_key_removes_the_key_and_its_record() {
    let s = configuration("create-fail-after-mint");
    std::fs::create_dir_all(s.dir.join("databases")).unwrap();
    std::fs::create_dir_all(s.dir.join("key-backup")).unwrap();
    chmod(&s.dir.join("key-backup"), 0o700);
    EstateCatalog::open().unwrap();
    chmod(&s.dir, 0o500);
    let _writable = OwnerOnlyOnDrop(s.dir.clone());
    let dir = s.dir.join("databases").join("work");

    let err = make(&s, "work", false, 0).unwrap_err();
    assert!(err.contains("Nothing was created"), "{err}");
    assert!(!dir.exists(), "the estate directory is gone");
    assert_eq!(backup_entries(&s), 0, "the minted key's backup record goes with the key");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "nothing was registered");
}

/// Twin of the Swift `DbCreateOrderTests.createCleanupOfAFileLandingAfterTheListingKeepsTheKey`.
#[test]
fn create_cleanup_of_a_file_landing_after_the_listing_keeps_the_key() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("create-cleanup-late-file");
    let folder = s.dir.join("key-backup");
    let hook_folder = folder.clone();
    let snapshot = Rc::new(RefCell::new(None));
    let captured = snapshot.clone();
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(move |record| {
        assert!(!record.manifest_path().exists());
        let key = std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap();
        assert_eq!(key.len(), 32);
        let records = backup_bytes(&hook_folder);
        assert_eq!(records.len(), 1, "this create minted a backed-up key");
        *captured.borrow_mut() = Some((record.clone(), key, records));
        std::fs::write(record.directory.join("marker"), b"removed before the key").unwrap();
        Err("injected manifest failure".into())
    }), Box::new(|_| Ok(()))).with_key_removal(Box::new(|directory| {
        assert!(!directory.join("marker").exists(), "the entry loop has finished");
        assert_eq!(std::fs::read_dir(directory).unwrap().count(), 1, "only db.key remains before the files land");
        std::fs::write(directory.join("b-late"), b"late b bytes").unwrap();
        std::fs::write(directory.join("a-late"), b"late a bytes").unwrap();
    }));

    let err = make(&s, "work", false, 0).unwrap_err();
    let snapshot = snapshot.borrow();
    let (record, key, records) = snapshot.as_ref().expect("post-mint manifest hook ran");
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    assert_eq!(
        err,
        format!(
            "could not prepare estate 'work': injected manifest failure. Cleanup did not finish: the estate's files are removed, but its key could not be removed: install key at {} was not removed: its directory still holds a-late. Nothing was changed. Remove the estate's files first, then remove the key.",
            key_path.display()
        )
    );
    assert_eq!(&std::fs::read(&key_path).unwrap(), key, "db.key stays unchanged");
    assert_eq!(&backup_bytes(&folder), records, "the backup record stays unchanged");
    assert_eq!(std::fs::read(record.directory.join("b-late")).unwrap(), b"late b bytes");
    assert_eq!(std::fs::read(record.directory.join("a-late")).unwrap(), b"late a bytes");
    assert_eq!(std::fs::read_dir(&record.directory).unwrap().count(), 3);
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "nothing was registered");
}
