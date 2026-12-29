// codechi:test rit
use super::*;

#[cfg(unix)]
#[test]
fn minted_create_manifest_failure_with_symlink_refuses_cleanup() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("create-minted-symlink");
    let dir = s.dir.join("databases/work");
    let holder = s.dir.join("holder");
    let target = s.dir.join("target");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("outside"), b"outside bytes").unwrap();
    let snapshot = Rc::new(RefCell::new(None));
    let captured = snapshot.clone();
    let backup = s.dir.join("key-backup");
    let moved = holder.clone();
    let linked = target.clone();
    let removals = Rc::new(Cell::new(0));
    let attempted = removals.clone();
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(move |record| {
        assert!(!record.manifest_path().exists());
        let key = std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap();
        assert_eq!(key.len(), 32);
        let records = backup_bytes(&backup);
        assert_eq!(records.len(), 1);
        *captured.borrow_mut() = Some((key, records));
        std::fs::write(record.directory.join("holder-marker"), b"holder bytes").unwrap();
        std::fs::rename(&record.directory, &moved).unwrap();
        std::os::unix::fs::symlink(&linked, &record.directory).unwrap();
        Err("injected manifest failure".into())
    }), Box::new(move |_| { attempted.set(attempted.get() + 1); Ok(()) }));

    let err = make(&s, "work", false, 0).unwrap_err();
    assert!(err.contains("Cleanup did not finish"), "{err}");
    assert!(err.contains("injected manifest failure"), "{err}");
    assert!(err.contains(&format!("'{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place", dir.display())), "{err}");
    assert!(!err.contains("Nothing was created"), "{err}");
    assert!(std::fs::symlink_metadata(&dir).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_link(&dir).unwrap(), target);
    assert_eq!(std::fs::read(target.join("outside")).unwrap(), b"outside bytes");
    assert_eq!(std::fs::read_dir(&target).unwrap().count(), 1);
    assert_eq!(std::fs::read(holder.join("holder-marker")).unwrap(), b"holder bytes");
    assert_eq!(std::fs::read_dir(&holder).unwrap().count(), 2);
    let snapshot = snapshot.borrow();
    let (key, records) = snapshot.as_ref().expect("post-mint manifest hook ran");
    assert_eq!(&std::fs::read(holder.join(INSTALL_KEY_FILE)).unwrap(), key);
    assert_eq!(&backup_bytes(&s.dir.join("key-backup")), records);
    assert_eq!(removals.get(), 0, "refusal precedes entry removal");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

#[test]
fn minted_create_removal_failure_keeps_key() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("create-minted-removal-failure");
    let dir = s.dir.join("databases/work");
    let snapshot = Rc::new(RefCell::new(None));
    let captured = snapshot.clone();
    let backup = s.dir.join("key-backup");
    let removals = Rc::new(Cell::new(0));
    let attempted = removals.clone();
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(move |record| {
        assert!(!record.manifest_path().exists());
        let key = std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap();
        assert_eq!(key.len(), 32);
        let records = backup_bytes(&backup);
        assert_eq!(records.len(), 1);
        *captured.borrow_mut() = Some((key, records));
        std::fs::write(record.directory.join("marker"), b"surviving marker").unwrap();
        Err("injected manifest failure".into())
    }), Box::new(move |path| {
        assert_eq!(path.file_name().unwrap(), "marker", "actual non-key removal boundary");
        attempted.set(attempted.get() + 1);
        Err(io::Error::other("injected entry removal failure"))
    }));

    let err = make(&s, "work", false, 0).unwrap_err();
    assert!(err.contains("Cleanup did not finish"), "{err}");
    assert!(err.contains("injected manifest failure"), "{err}");
    assert!(err.contains("injected entry removal failure"), "{err}");
    assert!(!err.contains("Nothing was created"), "{err}");
    assert_eq!(removals.get(), 1, "entry removal was attempted");
    assert_eq!(std::fs::read(dir.join("marker")).unwrap(), b"surviving marker");
    let snapshot = snapshot.borrow();
    let (key, records) = snapshot.as_ref().expect("post-mint manifest hook ran");
    assert_eq!(&std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), key);
    assert_eq!(&backup_bytes(&s.dir.join("key-backup")), records);
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// A minted create whose manifest fails after it plants a `marker` entry in
/// the estate directory. Cleanup removes the entries before the key: the
/// removal hook for `marker` finds `db.key` still in the directory and the
/// key's backup record still on file, and it runs once. The removal then
/// completes, so the create reports `Nothing was created`, the directory is
/// gone and no backup record remains. Twin of the Swift
/// `successfulCleanupRemovesFilesBeforeDisposingKey`.
#[test]
fn successful_cleanup_removes_files_before_disposing_key() {
    use std::rc::Rc;
    let s = configuration("create-cleanup-order");
    let dir = s.dir.join("databases/work");
    let folder = s.dir.join("key-backup");
    let hook_folder = folder.clone();
    let removal_folder = folder.clone();
    let removal_dir = dir.clone();
    let removals = Rc::new(Cell::new(0));
    let attempted = removals.clone();
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(move |record| {
        assert!(!record.manifest_path().exists());
        assert_eq!(backup_bytes(&hook_folder).len(), 1, "this create minted a backed-up key");
        std::fs::write(record.directory.join("marker"), b"surviving marker").unwrap();
        Err("injected manifest failure".into())
    }), Box::new(move |path| {
        assert_eq!(path.file_name().unwrap(), "marker", "actual non-key removal boundary");
        assert!(removal_dir.join(INSTALL_KEY_FILE).is_file(), "db.key is still present when an entry is removed");
        assert_eq!(backup_bytes(&removal_folder).len(), 1, "the key's backup record is still present when an entry is removed");
        attempted.set(attempted.get() + 1);
        Ok(())
    }));

    let err = make(&s, "work", false, 0).unwrap_err();
    assert!(err.contains("Nothing was created"), "{err}");
    assert!(!err.contains("Cleanup did not finish"), "{err}");
    assert_eq!(removals.get(), 1, "one entry removal: the marker");
    assert!(!dir.exists(), "the estate directory is gone");
    assert_eq!(backup_entries(&s), 0, "the minted key's backup record goes with the key");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "nothing was registered");
}

/// Twin of the Swift `DbCreateOrderTests.nonMintedRemovalFailureReportsIncompleteCleanup`.
#[test]
fn non_minted_removal_failure_reports_incomplete_cleanup() {
    let s = configuration("create-plaintext-cleanup-failure");
    let dir = s.dir.join("databases/work");
    let expected = dir.clone();
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(|record| {
        assert!(record.directory.is_dir(), "the create made its directory before failing");
        assert!(!record.directory.join(INSTALL_KEY_FILE).exists(), "plaintext create mints no key");
        std::fs::write(record.directory.join("marker"), b"unfinished plaintext estate").unwrap();
        Err("injected manifest failure".into())
    }), Box::new(|_| Ok(()))).with_directory_removal(Box::new(move |path| {
        assert_eq!(path, expected);
        Err(format!("could not remove '{}': injected directory removal failure", path.display()))
    }));

    let err = make(&s, "work", true, 0).unwrap_err();
    assert!(err.contains("Cleanup did not finish: "), "{err}");
    assert!(err.contains("injected manifest failure"), "{err}");
    assert!(err.contains(&format!("could not remove '{}': injected directory removal failure", dir.display())), "{err}");
    assert!(!err.contains("Nothing was created"), "{err}");
    assert_eq!(std::fs::read(dir.join("marker")).unwrap(), b"unfinished plaintext estate");
    assert!(!dir.join(INSTALL_KEY_FILE).exists());
    assert_eq!(backup_entries(&s), 0);
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// Twin of the Swift `DbCreateOrderTests.disposalFailureReportsIncompleteCleanup`.
#[cfg(unix)]
#[test]
fn disposal_failure_reports_incomplete_cleanup() {
    let s = configuration("create-minted-key-removal-failure");
    let dir = s.dir.join("databases/work");
    let folder = s.dir.join("key-backup");
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(move |record| {
        assert!(!record.manifest_path().exists());
        assert_eq!(std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap().len(), 32);
        assert_eq!(backup_bytes(&folder).len(), 1, "this create minted a backed-up key");
        chmod(&folder, 0o755);
        Err("injected manifest failure".into())
    }), Box::new(|_| Ok(())));

    let err = make(&s, "work", false, 0).unwrap_err();
    assert!(err.contains("Cleanup did not finish: "), "{err}");
    assert!(err.contains("injected manifest failure"), "{err}");
    assert!(err.contains("the estate's files are removed, but its key could not be removed"), "{err}");
    assert!(!err.contains("Nothing was created"), "{err}");
    assert!(dir.is_dir(), "the unfinished directory stays");
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap().len(), 32, "the refused key removal keeps db.key");
    assert_eq!(backup_entries(&s), 1, "the key's backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
}

/// A minted create whose estate parent, `databases`, becomes unsearchable
/// (mode 000) once the key is minted and before the manifest is written. The
/// cleanup guard cannot inspect the estate directory. Permission denied is
/// not a missing directory, so the guard refuses before anything is listed:
/// the create reports `Cleanup did not finish:` with `could not inspect` and
/// `; nothing was removed`, no entry removal is attempted, and once the
/// parent is restored the minted key and its backup record both remain.
/// Twin of the Swift `mintedCleanupOfAnUninspectableDirectoryReportsCouldNotInspect`.
#[cfg(unix)]
#[test]
fn minted_cleanup_of_an_uninspectable_directory_reports_could_not_inspect() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("create-minted-uninspectable");
    let parent = s.dir.join("databases");
    let dir = parent.join("work");
    let folder = s.dir.join("key-backup");
    let hook_parent = parent.clone();
    let hook_folder = folder.clone();
    let snapshot = Rc::new(RefCell::new(None));
    let captured = snapshot.clone();
    let denied_slot = Rc::new(RefCell::new(None));
    let denied_captured = denied_slot.clone();
    let removals = Rc::new(Cell::new(0));
    let attempted = removals.clone();
    let _searchable = OwnerOnlyOnDrop(parent.clone());
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(move |record| {
        assert!(!record.manifest_path().exists());
        let key = std::fs::read(record.directory.join(INSTALL_KEY_FILE)).unwrap();
        assert_eq!(key.len(), 32);
        let records = backup_bytes(&hook_folder);
        assert_eq!(records.len(), 1, "this create minted a backed-up key");
        *captured.borrow_mut() = Some((key, records));
        chmod(&hook_parent, 0o000);
        let denied = std::fs::symlink_metadata(&record.directory).unwrap_err();
        assert_eq!(denied.kind(), io::ErrorKind::PermissionDenied, "the fixture must produce permission denied, not not-found");
        *denied_captured.borrow_mut() = Some(denied);
        Err("injected manifest failure".into())
    }), Box::new(move |_| { attempted.set(attempted.get() + 1); Ok(()) }));

    let err = make(&s, "work", false, 0).unwrap_err();
    let denied = denied_slot.borrow_mut().take().expect("post-mint manifest hook ran");
    assert_eq!(
        err,
        format!(
            "could not prepare estate 'work': injected manifest failure. Cleanup did not finish: could not inspect '{}': {denied}; nothing was removed",
            dir.display()
        )
    );
    assert_eq!(removals.get(), 0, "refusal precedes entry removal");
    chmod(&parent, 0o700);
    let snapshot = snapshot.borrow();
    let (key, records) = snapshot.as_ref().expect("post-mint manifest hook ran");
    assert_eq!(&std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), key, "db.key stays");
    assert_eq!(&backup_bytes(&folder), records, "the key's backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "nothing was registered");
}
