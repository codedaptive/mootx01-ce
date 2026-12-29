// codechi:test rit
use super::*;

#[cfg(unix)]
#[test]
fn delete_refuses_a_symlinked_estate_file() {
    let s = configuration("delete-symlink");
    make(&s, "work", true, 0).unwrap();
    let dir = s.dir.join("databases").join("work");
    let outside = s.dir.join("outside.sqlite");
    std::fs::write(&outside, b"x").unwrap();
    std::fs::remove_file(dir.join("estate.sqlite")).unwrap();
    std::os::unix::fs::symlink(&outside, dir.join("estate.sqlite")).unwrap();
    set_secret(&s.dir, "owner");
    assert!(delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || true, &mut io::sink(), &mut io::sink()).is_err(), "a file pointing outside the estate blocks delete");
    assert!(outside.exists());
}

/// The shared removal helper on a link at the estate directory. Listing a
/// link follows it, so without the directory check the removal would empty
/// the folder the link points at. The refusal names the link, and the link
/// and its target both stay as they were.
#[cfg(unix)]
#[test]
fn remove_refuses_a_symlinked_estate_directory_and_touches_nothing() {
    let s = scratch_directory("remove-symlink-dir");
    let victim = s.dir.join("victim");
    std::fs::create_dir_all(&victim).unwrap();
    std::fs::write(victim.join("keep.txt"), b"keep").unwrap();
    let link = s.dir.join("databases").join("work");
    std::fs::create_dir_all(s.dir.join("databases")).unwrap();
    std::os::unix::fs::symlink(&victim, &link).unwrap();
    let err = remove_estate_files_then_key(&link, &s.backup()).unwrap_err();
    assert_eq!(
        err,
        format!(
            "'{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place",
            link.display()
        )
    );
    assert!(victim.join("keep.txt").is_file(), "the link's target is not emptied");
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "the link stays");
}

/// The same link spelled with a trailing separator. `symlink_metadata` on
/// `link/` follows the link. `remove_estate_files_then_key` rebuilds its
/// argument from `components()` first and uses that lexical path for the
/// guard and the listing, so the guard lstats `link`, refuses, and names it
/// without the separator; the link's target is not emptied. The guard is
/// also called directly on `link/`: it drops the separator itself, so it
/// refuses with the same text when a caller has not normalized first.
///
/// Rust-only: Swift's `EstateRecord` init standardizes `<dir>/` to `<dir>` before the
/// private guard, so only the Rust helper and guard can be handed the raw
/// trailing-separator spelling. The Swift counterpart note is on
/// `symlinkedEstateDirectoryRefuses`.
#[cfg(unix)]
#[test]
fn remove_refuses_a_symlinked_estate_directory_spelled_with_a_trailing_separator() {
    let s = scratch_directory("remove-symlink-dir-slash");
    let victim = s.dir.join("victim");
    std::fs::create_dir_all(&victim).unwrap();
    std::fs::write(victim.join("keep.txt"), b"keep").unwrap();
    let link = s.dir.join("databases").join("work");
    std::fs::create_dir_all(s.dir.join("databases")).unwrap();
    std::os::unix::fs::symlink(&victim, &link).unwrap();
    let spelled = PathBuf::from(format!("{}/", link.display()));
    let refusal = format!(
        "'{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place",
        link.display()
    );
    let err = remove_estate_files_then_key(&spelled, &s.backup()).unwrap_err();
    assert_eq!(err, refusal);
    assert_eq!(
        refuse_unless_estate_directory(&spelled),
        Err(refusal),
        "the guard handed the raw `link/` drops the separator itself and refuses the link"
    );
    assert!(victim.join("keep.txt").is_file(), "the link's target is not emptied");
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "the link stays");
}

/// `db delete` of a registered estate whose directory has been replaced by
/// a regular file. Delete refuses with the not-a-directory message, and the
/// file and the catalog record stay. Twin of the Swift
/// `DbDeleteAuthenticationTests.regularFileEstateDirectoryRefuses`.
#[test]
fn regular_file_estate_directory_refuses() {
    let s = configuration("delete-file-dir");
    make(&s, "work", true, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, b"not a directory").unwrap();
    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert_eq!(
        err,
        format!("cannot delete estate 'work': '{}' is not a directory; nothing was removed", dir.display())
    );
    assert!(dir.is_file(), "the file stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}

/// `db delete` of a registered, encrypted estate whose directory has been
/// replaced by a link to a folder holding the estate's files, its key and
/// another file, with the estate registered as `<dir>/`. The separator is
/// stripped when the record is made: `EstateRecord::with` stores
/// `normalize(directory)`, and `register` appends that record. Delete reads
/// the stored record and rebuilds its directory from `components()` before
/// the guard, so the guard sees `<dir>` and refuses the link. This test
/// proves that stripping and that refusal. It hands no helper a raw
/// `<dir>/`:
/// `remove_refuses_a_symlinked_estate_directory_spelled_with_a_trailing_separator`
/// passes that spelling to `remove_estate_files_then_key`, which normalizes
/// it before its guard and listing, and to `refuse_unless_estate_directory`
/// directly, which drops the separator itself. Delete asks for the
/// secret-tier password once, then
/// refuses because the estate directory is a symbolic link, before removing
/// anything, so the folder, its key, the link and the catalog record all
/// stay. Twin of the Swift
/// `DbDeleteAuthenticationTests.symlinkedEstateDirectoryRefuses`. `delete`
/// opens its own catalog and does not return it, so the record is checked
/// as persisted.
#[cfg(unix)]
#[test]
fn symlinked_estate_directory_refuses() {
    let s = configuration("delete-symlink-dir");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    let victim = s.dir.join("victim");
    std::fs::rename(&dir, &victim).unwrap();
    std::fs::write(victim.join("keep.txt"), b"keep").unwrap();
    std::os::unix::fs::symlink(&victim, &dir).unwrap();
    let spelled = PathBuf::from(format!("{}/", dir.display()));
    let mut catalog = EstateCatalog::open().unwrap();
    catalog.remove("work").unwrap();
    catalog.register("work", &spelled, EstateBackend::Sqlite).unwrap();
    let prompts = std::cell::RefCell::new(Vec::new());
    let read_password = |prompt: &str| {
        prompts.borrow_mut().push(prompt.to_string());
        Ok("owner".to_string())
    };
    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, read_password, || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert_eq!(
        *prompts.borrow(),
        [unlock_authority::password_prompt(SensitivityTier::Secret)],
        "authentication runs before the refusal"
    );
    assert_eq!(
        err,
        format!(
            "cannot delete estate 'work': '{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place",
            dir.display()
        )
    );
    assert!(victim.join("keep.txt").is_file(), "the link's target keeps its other files");
    assert!(victim.join(INSTALL_KEY_FILE).is_file(), "the key behind the link stays");
    assert!(std::fs::symlink_metadata(&dir).unwrap().file_type().is_symlink(), "the link stays");
    let persisted = EstateCatalog::open().unwrap();
    let record = persisted.record_named("work").expect("the catalog record stays");
    assert_eq!(
        record.directory.as_os_str(),
        dir.as_os_str(),
        "the catalog records the directory without the trailing separator"
    );
}

/// `db delete` of a registered, encrypted estate whose directory is missing,
/// as on an unmounted volume or under a renamed parent. Both ports refuse an
/// absent directory (R-216). The guard refuses after authentication and
/// before anything is removed, with `cannot delete estate 'work': could not
/// inspect '<dir>': <cause>; nothing was removed`. The catalog record and the
/// key's backup record stay. Twin of the Swift
/// `DbDeleteAuthenticationTests.deleteOfAMissingEstateDirectoryRefusesAndKeepsTheKeyAndRecord`.
#[test]
fn delete_of_a_missing_estate_directory_refuses_and_keeps_the_key_and_record() {
    let s = configuration("delete-missing-dir");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    assert_eq!(records.len(), 1, "the encrypted create minted a backed-up key");
    std::fs::remove_dir_all(&dir).unwrap();
    let missing = std::fs::symlink_metadata(&dir).unwrap_err();
    assert_eq!(missing.kind(), io::ErrorKind::NotFound, "the fixture must be genuinely absent");
    let prompts = Cell::new(0);
    let read_password = |prompt: &str| {
        assert_eq!(prompt, unlock_authority::password_prompt(SensitivityTier::Secret));
        prompts.set(prompts.get() + 1);
        Ok("owner".to_string())
    };

    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, read_password, || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert_eq!(err, format!("cannot delete estate 'work': could not inspect '{}': {missing}; nothing was removed", dir.display()));
    assert_eq!(prompts.get(), 1, "authentication runs before the refusal");
    assert!(std::fs::symlink_metadata(&dir).is_err(), "nothing is created at the estate directory");
    assert_eq!(backup_bytes(&folder), records, "the key's backup record stays unchanged");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}

/// `db delete` of a registered, encrypted estate whose directory has been
/// replaced by a link to a folder that does not exist. The guard inspects
/// the link without following it, so the dangling link is refused as a link,
/// not taken for a missing directory: after authentication and before
/// anything is removed, and the link, the catalog record and the key's
/// backup record all stay. Twin of the Swift
/// `DbDeleteAuthenticationTests.danglingEstateDirectoryRefuses`.
#[cfg(unix)]
#[test]
fn dangling_estate_directory_refuses() {
    let s = configuration("delete-dangling-dir");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    let missing_target = s.dir.join("missing-target");
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    assert_eq!(records.len(), 1, "the encrypted create minted a backed-up key");
    std::fs::remove_dir_all(&dir).unwrap();
    std::os::unix::fs::symlink(&missing_target, &dir).unwrap();
    let prompts = Cell::new(0);
    let read_password = |prompt: &str| {
        assert_eq!(prompt, unlock_authority::password_prompt(SensitivityTier::Secret));
        prompts.set(prompts.get() + 1);
        Ok("owner".to_string())
    };

    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, read_password, || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert_eq!(
        err,
        format!(
            "cannot delete estate 'work': '{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place",
            dir.display()
        )
    );
    assert_eq!(prompts.get(), 1, "authentication runs before the refusal");
    assert_eq!(std::fs::read_link(&dir).unwrap(), missing_target, "the link stays, still pointing at its missing target");
    assert!(std::fs::symlink_metadata(&missing_target).is_err(), "nothing is created at the link's target");
    assert_eq!(backup_bytes(&folder), records, "the key's backup record stays unchanged");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}

/// `db delete` of a registered, encrypted estate whose parent folder cannot
/// be searched (mode 000). Inspecting the estate directory then fails with
/// permission denied, which is not a missing directory: the guard refuses
/// with `could not inspect '<dir>': <cause>; nothing was removed` (R-216),
/// framed as `cannot delete estate 'work': ...`, after authentication and
/// before anything is removed. The estate's files, `db.key`, the catalog
/// record and the key's backup record all stay. Twin of the Swift
/// `DbDeleteAuthenticationTests.unreadableEstateDirectoryRefuses`.
#[cfg(unix)]
#[test]
fn unreadable_estate_directory_refuses() {
    let s = configuration("delete-unreadable-parent");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let dir = s.dir.join("databases").join("work");
    let parent = s.dir.join("databases");
    let key = std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap();
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    assert_eq!(records.len(), 1, "the encrypted create minted a backed-up key");
    chmod(&parent, 0o000);
    let _searchable = OwnerOnlyOnDrop(parent.clone());
    let denied = std::fs::symlink_metadata(&dir).unwrap_err();
    assert_eq!(denied.kind(), io::ErrorKind::PermissionDenied, "the fixture must produce permission denied, not not-found");
    let prompts = Cell::new(0);
    let read_password = |prompt: &str| {
        assert_eq!(prompt, unlock_authority::password_prompt(SensitivityTier::Secret));
        prompts.set(prompts.get() + 1);
        Ok("owner".to_string())
    };

    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, read_password, || panic!("--yes skips the confirmation"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert_eq!(err, format!("cannot delete estate 'work': could not inspect '{}': {denied}; nothing was removed", dir.display()));
    assert_eq!(prompts.get(), 1, "authentication runs before the refusal");
    assert_eq!(backup_bytes(&folder), records, "the key's backup record stays unchanged");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
    chmod(&parent, 0o700);
    assert!(record.database_path().is_file(), "the estate's database stays");
    assert!(record.manifest_path().is_file(), "the estate's manifest stays");
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), key, "db.key stays");
}
