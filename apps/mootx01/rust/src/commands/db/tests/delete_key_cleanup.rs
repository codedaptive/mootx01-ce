// codechi:test rit
use super::*;

/// Twin of the Swift `DbDeleteAuthenticationTests.deleteOfAFileLandingAfterTheListingKeepsTheKeyAndRecord`.
#[test]
fn delete_of_a_file_landing_after_the_listing_keeps_the_key_and_record() {
    let s = configuration("delete-late-file");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    let key = std::fs::read(&key_path).unwrap();
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    assert_eq!(records.len(), 1);
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(|_| Ok(())), Box::new(|_| Ok(())))
        .with_key_removal(Box::new(|directory| {
            assert_eq!(std::fs::read_dir(directory).unwrap().count(), 1, "the entry loop left only db.key before the files land");
            std::fs::write(directory.join("b-late"), b"late b bytes").unwrap();
            std::fs::write(directory.join("a-late"), b"late a bytes").unwrap();
        }));

    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert_eq!(
        err,
        format!(
            "cannot delete estate 'work': the estate's files are removed, but its key could not be removed: install key at {} was not removed: its directory still holds a-late. Nothing was changed. Remove the estate's files first, then remove the key.",
            key_path.display()
        )
    );
    assert!(!record.database_path().exists(), "the entry loop removed the estate files");
    assert!(!record.manifest_path().exists());
    assert_eq!(std::fs::read(&key_path).unwrap(), key, "db.key stays unchanged");
    assert_eq!(backup_bytes(&folder), records, "the backup record stays unchanged");
    assert_eq!(std::fs::read(record.directory.join("b-late")).unwrap(), b"late b bytes");
    assert_eq!(std::fs::read(record.directory.join("a-late")).unwrap(), b"late a bytes");
    assert_eq!(std::fs::read_dir(&record.directory).unwrap().count(), 3);
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the failed delete keeps its persisted catalog record");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.deleteUnlinksASymlinkAmongTheEstateEntriesWithoutFollowingIt`.
#[cfg(unix)]
#[test]
fn delete_unlinks_a_symlink_among_the_estate_entries_without_following_it() {
    let s = configuration("delete-entry-symlink");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let target = s.dir.join("outside");
    std::fs::write(&target, b"outside bytes").unwrap();
    let link = record.directory.join("outside-link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());

    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap();
    assert_eq!(std::fs::symlink_metadata(&link).unwrap_err().kind(), io::ErrorKind::NotFound, "the link is unlinked");
    assert_eq!(std::fs::read(&target).unwrap(), b"outside bytes", "the target stays untouched");
    assert!(!record.directory.exists(), "the estate directory is removed");
    assert_eq!(backup_entries(&s), 0);
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// Twin of the Swift `DbDeleteAuthenticationTests.deleteAfterAKeyRemovalFailureKeepsTheRecordAndARerunFinishes`.
#[cfg(unix)]
#[test]
fn delete_after_a_key_removal_failure_keeps_the_record_and_a_rerun_finishes() {
    let s = configuration("delete-key-failure-rerun");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    let key = std::fs::read(&key_path).unwrap();
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    assert_eq!(records.len(), 1);
    let prompts = Cell::new(0);
    let read_password = |prompt: &str| {
        assert_eq!(prompt, unlock_authority::password_prompt(SensitivityTier::Secret));
        prompts.set(prompts.get() + 1);
        Ok("owner".to_string())
    };

    chmod(&folder, 0o755);
    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, &read_password, || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert!(err.contains("its key could not be removed"), "{err}");
    assert_eq!(prompts.get(), 1, "the first delete authenticates the owner");
    assert!(record.directory.is_dir(), "the unfinished estate directory stays");
    assert!(!record.database_path().exists(), "the estate files were removed before the key failure");
    assert!(!record.manifest_path().exists());
    assert_eq!(std::fs::read(&key_path).unwrap(), key, "the refused key removal keeps db.key");
    assert_eq!(backup_bytes(&folder), records, "the backup record stays unchanged");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "a failed delete keeps its persisted catalog record");

    chmod(&folder, 0o700);
    let mut report = Vec::new();
    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, read_password, || panic!("--yes skips the confirmation"), &mut report, &mut io::sink()).unwrap();
    // Swift's report closure receives a line without its terminator; Rust's
    // byte sink includes the newline written by writeln!.
    assert_eq!(String::from_utf8(report).unwrap(), "Estate 'work' deleted.\n");
    assert_eq!(prompts.get(), 2, "the rerun authenticates the owner again");
    assert!(!record.directory.exists(), "the rerun removes the estate directory");
    assert!(!key_path.exists(), "the rerun removes db.key");
    assert_eq!(backup_entries(&s), 0, "the rerun removes the backup record");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "only the completed delete removes the catalog record");
}

#[cfg(unix)]
#[test]
fn delete_removes_the_files_first_and_keeps_the_key_while_its_backup_cannot_be_removed() {
    let s = configuration("delete-order");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    let folder = s.dir.join("key-backup");

    // A backup folder others can reach makes the key's removal refuse. By
    // then the estate's files are gone, and the key file and its backup
    // record both stay until the folder is closed again.
    chmod(&folder, 0o755);
    let first = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink());
    assert!(first.is_err(), "the key's removal refuses while its backup folder is open");
    assert!(!record.database_path().exists(), "estate.sqlite is removed first");
    assert!(!record.manifest_path().exists(), "the manifest is removed first");
    assert!(key_path.is_file(), "db.key stays until its backup record is cleared");
    assert!(
        EstateCatalog::open().unwrap().record_named("work").is_some(),
        "the catalog record goes last, so it is still registered"
    );

    chmod(&folder, 0o700);
    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap();
    assert!(!record.directory.exists(), "the second delete removes the rest of the estate");
    assert_eq!(backup_entries(&s), 0, "the backup record is removed");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// Deleting a plaintext estate removes its directory and leaves no backup
/// record. A plaintext estate has no key to mint, so none is ever recorded
/// and the backup folder holds no entry afterwards.
#[test]
fn delete_of_an_unencrypted_estate_succeeds_and_leaves_no_backup_record() {
    let s = configuration("delete-plaintext");
    make(&s, "work", true, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap();
    assert!(!dir.exists(), "the estate directory is removed");
    assert_eq!(backup_entries(&s), 0, "no key was minted, so no backup record exists or remains");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}
