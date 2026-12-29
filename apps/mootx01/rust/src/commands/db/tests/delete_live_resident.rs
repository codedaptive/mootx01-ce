// codechi:test rit
use super::*;

/// Twin of the Swift `DbDeleteAuthenticationTests.liveResidentRefusedAndNothingRemoved`.
///
/// The liveness seam names pid 4242 as a live resident. The delete refuses
/// with the live-resident text as its last check: after authentication and
/// confirmation, and before the estate-ID read, the identity-key disposal and
/// any removal. The identity key, every estate entry, db.key, the backup
/// record and the catalog record all stay. The seam receives the lexical
/// estate directory's `estate.pid` (the record's directory rebuilt from its
/// `components()`).
#[test]
fn live_resident_refused_and_nothing_removed() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("delete-live-resident");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let estate_id = manifest_uuid(&s, &record);
    let key_path = plant_identity_key(&s, estate_id);
    let identity = std::fs::read(&key_path).unwrap();
    let files = backup_bytes(&record.directory);
    let records = backup_bytes(&s.dir.join("key-backup"));
    assert_eq!(records.len(), 1, "setup: the key's backup record exists");

    let probed: Rc<RefCell<Vec<PathBuf>>> = Rc::new(RefCell::new(Vec::new()));
    let reads = Rc::new(RefCell::new(0));
    let removals = Rc::new(RefCell::new(0));
    let key_removals = Rc::new(RefCell::new(0));
    let (probe_seen, read_seen, removal_seen, key_seen) =
        (probed.clone(), reads.clone(), removals.clone(), key_removals.clone());
    let _hooks = create_cleanup_hooks::Guard::install(
        Box::new(|_| Ok(())),
        Box::new(move |_: &Path| {
            *removal_seen.borrow_mut() += 1;
            Ok(())
        }),
    )
    .with_live_resident(Box::new(move |pid_file: &Path| {
        probe_seen.borrow_mut().push(pid_file.to_path_buf());
        Some(ResidentMarker { pid: 4242, start_token: Some(0x5a5a), port: Some(7777) })
    }))
    .with_identity_read(Box::new(move |_| *read_seen.borrow_mut() += 1))
    .with_key_removal(Box::new(move |_: &Path| *key_seen.borrow_mut() += 1));

    let err = delete(
        "work",
        true,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        answer("owner"),
        || panic!("--yes skips the confirmation"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(
        err,
        "cannot delete estate 'work': mootx01 process 4242 is serving it; stop that process and rerun; nothing was removed"
    );
    let pid_file = record.directory.join("estate.pid");
    assert!(probed.borrow().contains(&pid_file), "the liveness seam received the lexical directory's estate.pid");
    assert!(probed.borrow().iter().all(|p| *p == pid_file), "every liveness probe names the same estate.pid");
    assert_eq!(*reads.borrow(), 0, "the refusal comes before the estate-ID read");
    assert_eq!(*removals.borrow(), 0, "no estate entry is removed");
    assert_eq!(*key_removals.borrow(), 0, "no key removal runs");
    assert_eq!(std::fs::read(&key_path).unwrap(), identity, "the identity key is not disposed of");
    assert_eq!(backup_bytes(&record.directory), files, "every estate entry and db.key stay");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.symlinkedEstateDirectoryRefusedBeforeLiveResident`.
///
/// A linked estate directory and a live-resident answer compete. The
/// directory refusal must win before the probe, UUID read or any removal.
#[cfg(unix)]
#[test]
fn symlinked_estate_directory_refused_before_live_resident() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let s = configuration("delete-directory-before-resident");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let key_path = plant_identity_key(&s, manifest_uuid(&s, &record));
    let identity = std::fs::read(&key_path).unwrap();
    let victim = s.dir.join("victim");
    std::fs::rename(&record.directory, &victim).unwrap();
    std::os::unix::fs::symlink(&victim, &record.directory).unwrap();
    let files = backup_bytes(&victim);
    let records = backup_bytes(&s.dir.join("key-backup"));
    let catalog = std::fs::read(EstateCatalog::catalog_path()).unwrap();

    let probes = Rc::new(RefCell::new(0));
    let probe_seen = probes.clone();
    let _hooks = create_cleanup_hooks::Guard::install(
        Box::new(|_| Ok(())),
        Box::new(|_| panic!("no estate entry is removed before the directory refusal")),
    )
    .with_live_resident(Box::new(move |_| {
        *probe_seen.borrow_mut() += 1;
        Some(ResidentMarker { pid: 4242, start_token: Some(0x5a5a), port: Some(7777) })
    }))
    .with_identity_read(Box::new(|_| panic!("no UUID read before the directory refusal")))
    .with_key_removal(Box::new(|_| panic!("no key removal before the directory refusal")));

    let err = delete(
        "work",
        true,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        answer("owner"),
        || panic!("--yes skips the confirmation"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(
        err,
        format!(
            "cannot delete estate 'work': '{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place",
            record.directory.display()
        )
    );
    assert_eq!(*probes.borrow(), 0, "the directory refusal precedes the live-resident probe");
    assert!(std::fs::symlink_metadata(&record.directory).unwrap().file_type().is_symlink(), "the link stays");
    assert_eq!(backup_bytes(&victim), files, "every estate entry and db.key behind the link stay");
    assert_eq!(std::fs::read(&key_path).unwrap(), identity, "the identity key stays");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    assert_eq!(std::fs::read(EstateCatalog::catalog_path()).unwrap(), catalog, "the catalog record stays");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.staleMarkerIsNotRefused`.
///
/// `estate.pid` names pid 999999 with no start token, so it names no live
/// resident: `names_live_resident` needs the token. The delete does not
/// refuse. The marker is an ordinary estate entry and goes with the rest.
#[test]
fn stale_marker_is_not_refused() {
    let s = configuration("delete-stale-marker");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let marker = record.pid_path();
    ResidentMarker { pid: 999_999, start_token: None, port: None }.write(&marker).unwrap();
    assert!(!ResidentMarker::read(&marker).unwrap().names_live_resident(), "setup: the marker is stale");

    let mut report = Vec::new();
    delete(
        "work",
        true,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        answer("owner"),
        || panic!("--yes skips the confirmation"),
        &mut report,
        &mut io::sink(),
    )
    .unwrap();
    assert_eq!(String::from_utf8(report).unwrap(), "Estate 'work' deleted.\n");
    assert!(!marker.exists(), "the stale marker goes with the other entries");
    assert!(!record.directory.exists(), "the estate directory, estate.pid included, is removed");
    assert_eq!(backup_entries(&s), 0, "the key's backup record is removed with the key");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "the catalog record is removed");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.relistUnavailableKeyDirectoryRefuses`.
///
/// The key-removal seam runs after the last estate entry is removed, and it
/// makes the estate directory unlistable: mode 0o300, not 000, so db.key can
/// still be inspected. The delete refuses with the install-key text, and
/// db.key, the backup record and the catalog record stay. `OwnerOnlyOnDrop`
/// restores the mode if the test unwinds; the explicit restore runs before
/// the directory is read.
#[cfg(unix)]
#[test]
fn relist_unavailable_key_directory_refuses() {
    // SAFETY: geteuid has no preconditions; root bypasses directory permissions.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let s = configuration("delete-relist-unavailable");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    let key = std::fs::read(&key_path).unwrap();
    let records = backup_bytes(&s.dir.join("key-backup"));
    assert_eq!(records.len(), 1, "setup: the key's backup record exists");

    let _restore = OwnerOnlyOnDrop(record.directory.clone());
    let _hooks = create_cleanup_hooks::Guard::install(Box::new(|_| Ok(())), Box::new(|_| Ok(())))
        .with_key_removal(Box::new(|directory: &Path| chmod(directory, 0o300)));

    let err = delete(
        "work",
        true,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        answer("owner"),
        || panic!("--yes skips the confirmation"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    chmod(&record.directory, 0o700);
    let unavailable = format!(
        "install key at {} is unavailable: list the key directory:",
        record.directory.display()
    );
    assert!(err.contains(&unavailable), "{err}");
    assert_eq!(std::fs::read(&key_path).unwrap(), key, "db.key stays");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}
