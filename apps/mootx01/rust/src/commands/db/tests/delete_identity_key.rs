// codechi:test rit
use super::*;

// ── Identity key disposal (R-217 item 7, R-219 item 7) ──
//
// `db delete` reads the estate's UUID through the kits, then disposes of the
// Rust identity key file before anything is removed. A missing key is not an
// error. An unreadable UUID warns on stderr and does not block the delete. A
// disposal error fails the delete with nothing removed and the record kept.

/// Observe the manifest UUID while the identity key still exists, then its
/// absence before the first entry removal. A failed first removal leaves
/// estate files, db.key and the catalog record intact; a clean rerun with a
/// replanted identity key disposes of that key and finishes the delete.
#[test]
fn delete_disposes_identity_key_before_any_removal() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("delete-identity-first");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let estate_id = manifest_uuid(&s, &record);
    let key_path = plant_identity_key(&s, estate_id);
    let db_key = std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap();

    // The read hook sees the canonical UUID and the key still present; the
    // entry hook sees that same key gone before any estate file is removed.
    let events = Rc::new(RefCell::new(Vec::new()));
    let read_events = events.clone();
    let removal_events = events.clone();
    let read_key = key_path.clone();
    let read_database = record.database_path();
    let observed = Rc::new(RefCell::new(None));
    let seen = observed.clone();
    let hook_key = key_path.clone();
    let hook_database = record.database_path();
    {
        let _hooks = create_cleanup_hooks::Guard::install(
            Box::new(|_| Ok(())),
            Box::new(move |path: &Path| {
                removal_events.borrow_mut().push("first entry removal");
                *seen.borrow_mut() = Some((path.to_path_buf(), hook_key.exists(), hook_database.exists()));
                Err(io::Error::other("injected entry removal failure"))
            }),
        ).with_identity_read(Box::new(move |read_id| {
            assert_eq!(read_id, estate_id, "the read returned the manifest's UUID");
            assert!(read_key.is_file(), "the UUID read completes before identity disposal");
            assert!(read_database.is_file(), "the UUID is read before any database removal");
            read_events.borrow_mut().push("identity read");
        }));
        let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
        assert_eq!(*events.borrow(), ["identity read", "first entry removal"]);
        let (first, key_present, database_present) = observed.borrow().clone().expect("the first entry removal was reached");
        assert!(!key_present, "the identity key was disposed of before the first entry was removed");
        assert!(database_present, "no estate file was removed before the identity key");
        assert_eq!(
            err,
            format!("cannot delete estate 'work': could not remove '{}': injected entry removal failure", first.display())
        );
    }
    assert!(!key_path.exists(), "the identity key file is gone");
    assert!(record.database_path().is_file(), "estate.sqlite stays");
    assert!(record.manifest_path().is_file(), "the manifest stays");
    assert_eq!(std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap(), db_key, "db.key stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");

    // Phase two. A clean run removes the key file, the estate and the record.
    let key_path = plant_identity_key(&s, estate_id);
    let mut finished = Vec::new();
    let mut warn = Vec::new();
    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut finished, &mut warn).unwrap();
    assert_eq!(String::from_utf8(finished).unwrap(), "Estate 'work' deleted.\n");
    assert!(warn.is_empty(), "nothing to warn about: {}", String::from_utf8_lossy(&warn));
    assert!(!key_path.exists(), "the clean run removes the identity key file");
    assert!(!record.directory.exists(), "the estate directory is removed");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// A directory where the key file belongs is not a regular file, so the
/// disposal refuses it. The delete fails with the disposal's own text, after
/// authentication and before anything is removed: the estate files, db.key,
/// the key's backup record, the blocking entry and the catalog record all
/// stay as they were.
#[cfg(unix)]
#[test]
fn delete_identity_key_disposal_error_keeps_everything() {
    let s = configuration("delete-identity-refused");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let estate_id = manifest_uuid(&s, &record);
    let folder = s.identity_folder();
    std::fs::create_dir_all(&folder).unwrap();
    chmod(&folder, 0o700);
    let blocker = folder.join(format!("{estate_id}.key"));
    std::fs::create_dir(&blocker).unwrap();
    // The expected cause is the disposal's own Display, taken on the same state.
    let cause = genius_locus_kit::EstateCoordinator::dispose_estate_identity_key(estate_id, &folder)
        .expect_err("a directory at the key path is refused")
        .to_string();
    assert!(cause.contains("identity key is not a regular file"), "the cause names the refusal: {cause}");
    let files = backup_bytes(&record.directory);
    let records = backup_bytes(&s.dir.join("key-backup"));

    let mut finished = Vec::new();
    let mut warn = Vec::new();
    let err = delete("work", true, &s.dir, &s.backup(), &folder, 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut finished, &mut warn).unwrap_err();
    assert_eq!(
        err,
        format!("could not remove identity key file for estate 'work': {cause}. The catalog record is kept; rerun `mootx01 db delete work` to finish the removal.")
    );
    assert!(finished.is_empty(), "no success line after a refusal");
    assert!(warn.is_empty(), "the UUID was read, so there is no warning: {}", String::from_utf8_lossy(&warn));
    assert_eq!(backup_bytes(&record.directory), files, "the estate files and db.key are unchanged");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the key's backup record is unchanged");
    assert!(blocker.is_dir(), "the refused entry is left alone");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record is kept");
}

/// No identity key file and no identity folder: the disposal finds nothing
/// and that is not an error. The report is the success line alone, nothing
/// goes to stderr, and no identity folder is created.
#[test]
fn delete_treats_missing_identity_key_as_no_error() {
    let s = configuration("delete-identity-absent");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    assert!(!s.identity_folder().exists(), "setup: this estate never had an identity folder");

    let mut finished = Vec::new();
    let mut warn = Vec::new();
    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut finished, &mut warn).unwrap();
    assert_eq!(String::from_utf8(finished).unwrap(), "Estate 'work' deleted.\n");
    assert!(warn.is_empty(), "a missing key is not a warning: {}", String::from_utf8_lossy(&warn));
    assert!(!s.identity_folder().exists(), "a missing key creates no identity folder");
    assert!(!record.directory.exists(), "the estate directory is removed");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// The estate's database is gone, so its UUID cannot be read. The delete does
/// not block. It warns with the exact line, leaves the identity key that it
/// cannot name where it is, and finishes with the success line.
#[test]
fn delete_with_unreadable_identity_warns_and_finishes() {
    let s = configuration("delete-identity-unreadable");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let estate_id = manifest_uuid(&s, &record);
    let key_path = plant_identity_key(&s, estate_id);
    std::fs::remove_file(record.database_path()).unwrap();
    let cause = read_estate_id_for_delete(&record, &s.backup(), 0)
        .expect_err("with no database there is no UUID to read");

    let mut finished = Vec::new();
    let mut warn = Vec::new();
    delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut finished, &mut warn).unwrap();
    assert_eq!(
        String::from_utf8(warn).unwrap(),
        format!(
            "warning: could not read the identity of estate 'work': {cause}; its signing key, if it has one, is left in '{}'\n",
            s.identity_folder().display()
        )
    );
    assert_eq!(String::from_utf8(finished).unwrap(), "Estate 'work' deleted.\n");
    assert!(key_path.is_file(), "the key the warning names stays where it is");
    assert!(!record.directory.exists(), "the estate directory is removed");
    assert_eq!(backup_entries(&s), 0, "db.key's backup record is removed with db.key");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}
