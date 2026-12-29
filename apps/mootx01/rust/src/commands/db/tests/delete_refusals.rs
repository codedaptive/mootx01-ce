// codechi:test rit
use super::*;

#[test]
fn delete_that_cannot_write_the_abort_report_leaves_the_estate_untouched() {
    struct RefusingReport;
    impl Write for RefusingReport {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("report refused"))
        }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }

    let s = configuration("delete-abort-report-refused");
    make(&s, "work", true, 0).unwrap();
    set_secret(&s.dir, "owner");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let files = backup_bytes(&record.directory);
    let catalog = std::fs::read(EstateCatalog::catalog_path()).unwrap();
    let mut warnings = Vec::new();

    let error = delete("work", false, &s.dir, &s.backup(), &s.identity_folder(), 0,
        answer("owner"), || false, &mut RefusingReport, &mut warnings).unwrap_err();

    assert_eq!(error, "could not report that deletion of estate 'work' was aborted: report refused");
    assert_eq!(backup_bytes(&record.directory), files, "the refused abort report changes no estate file");
    assert_eq!(std::fs::read(EstateCatalog::catalog_path()).unwrap(), catalog);
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some());
    assert!(!record.directory.join(INSTALL_KEY_FILE).exists(), "the fixture stays plaintext");
    assert_eq!(backup_entries(&s), 0);
    assert!(!s.identity_folder().exists());
    assert!(warnings.is_empty(), "an abort never reaches the identity-read warning");
}

#[test]
fn delete_refuses_default_and_active_then_removes_files_and_record() {
    let s = configuration("delete");
    make(&s, "work", false, 0).unwrap();
    let dir = s.dir.join("databases").join("work");
    set_secret(&s.dir, "owner");
    // These refusals come before the password is asked for.
    assert!(delete("default", true, &s.dir, &s.backup(), &s.identity_folder(), 0, never, || true, &mut io::sink(), &mut io::sink()).unwrap_err().contains("cannot delete 'default'"));
    open("work").unwrap();
    assert!(delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, never, || true, &mut io::sink(), &mut io::sink()).unwrap_err().contains("is the active estate"));
    open("default").unwrap();

    // Abort returns Ok(()) and exits 0 — the user made a deliberate choice.
    let mut report = Vec::new();
    delete("work", false, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || false, &mut report, &mut io::sink()).unwrap();
    assert_eq!(String::from_utf8(report).unwrap(), "Aborted.\n");
    assert!(dir.exists(), "an aborted delete touches nothing");
    assert_eq!(backup_entries(&s), 1, "an aborted delete keeps the key's backup record");

    // Garbage bytes are not a readable estate, so the identity read fails:
    // the delete warns on stderr, makes no identity-key disposal, and
    // finishes. The expected cause is what the reader itself returns.
    std::fs::write(dir.join("estate.sqlite"), b"ciphertext").unwrap();
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let cause = read_estate_id_for_delete(&record, &s.backup(), 0)
        .expect_err("bytes that are not an estate cannot yield its identity");
    let mut finished = Vec::new();
    let mut warn = Vec::new();
    delete("work", false, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("owner"), || true, &mut finished, &mut warn).unwrap();
    assert_eq!(
        String::from_utf8(warn).unwrap(),
        format!(
            "warning: could not read the identity of estate 'work': {cause}; its signing key, if it has one, is left in '{}'\n",
            s.identity_folder().display()
        )
    );
    assert_eq!(String::from_utf8(finished).unwrap(), "Estate 'work' deleted.\n", "the delete still finishes");
    assert!(!dir.exists(), "estate dir removed with the database and db.key");
    assert_eq!(backup_entries(&s), 0, "the key's backup record is removed with the key");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
    assert!(delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, never, || true, &mut io::sink(), &mut io::sink()).unwrap_err().contains("no estate named"));
}

// ── db delete refusals (R-242) ──
//
// A mounted estate is refused before owner authentication. The active
// refusal keeps its own text. A live resident is refused as the last check,
// before any removal. A stale marker is no resident. An unlistable key
// directory left after the entries are removed is refused and keeps the key,
// the backup record and the catalog record.

/// Twin of the Swift `DbDeleteAuthenticationTests.mountedEstateRefusedBeforeAuthentication`.
///
/// A registered, non-active estate that is mounted is refused with the mount
/// text before owner authentication and before the confirmation, even without
/// `--yes`. Nothing is touched: the estate files, db.key, the backup record,
/// the catalog record and the mount all stay.
#[test]
fn mounted_estate_refused_before_authentication() {
    let s = configuration("delete-mounted");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    mount("work").unwrap();
    assert!(EstateCatalog::open().unwrap().is_mounted("work"), "setup: the estate is mounted");
    let dir = s.dir.join("databases").join("work");
    let files = backup_bytes(&dir);
    let records = backup_bytes(&s.dir.join("key-backup"));

    let err = delete(
        "work",
        false,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        never,
        || panic!("no confirmation before the mount refusal"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(err, "'work' is mounted; run `mootx01 db unmount work` first.");
    assert_eq!(backup_bytes(&dir), files, "the estate files and db.key stay");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    let catalog = EstateCatalog::open().unwrap();
    assert!(catalog.record_named("work").is_some(), "the catalog record stays");
    assert!(catalog.is_mounted("work"), "the mount stays");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.activeEstateKeepsActiveRefusalText`.
///
/// The active estate counts as mounted, so the active check runs first and
/// keeps its own text. Owner authentication does not run.
#[test]
fn active_estate_keeps_active_refusal_text() {
    let s = configuration("delete-active-text");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    open("work").unwrap();
    assert!(EstateCatalog::open().unwrap().is_mounted("work"), "setup: the active estate counts as mounted");

    let err = delete(
        "work",
        true,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        never,
        || panic!("no confirmation before the active refusal"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(err, "'work' is the active estate; run `mootx01 db open <other>` first.");
    assert!(s.dir.join("databases").join("work").is_dir(), "the refused delete touches nothing");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.unknownEstateRefusedBeforeAuthentication`.
///
/// A name the catalog does not hold is refused with the unknown-name text
/// before owner authentication and before the confirmation, even without
/// `--yes`. The registered estate `work` beside it is untouched: its files,
/// its key backup record and its catalog record all stay.
#[test]
fn unknown_estate_refused_before_authentication() {
    let s = configuration("delete-unknown");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    let files = backup_bytes(&dir);
    let records = backup_bytes(&s.dir.join("key-backup"));

    let err = delete(
        "ghost",
        false,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        never,
        || panic!("no confirmation before the unknown-name refusal"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(err, "no estate named 'ghost' is registered. Run `mootx01 db list`.");
    assert_eq!(backup_bytes(&dir), files, "the estate files and db.key stay");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.defaultRefusedBeforeAuthentication`.
///
/// `default` is refused with its own text before owner authentication and
/// before the confirmation, even without `--yes`. The registered estate
/// `work` beside it is untouched.
#[test]
fn default_refused_before_authentication() {
    let s = configuration("delete-default");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    let files = backup_bytes(&dir);
    let records = backup_bytes(&s.dir.join("key-backup"));

    let err = delete(
        "default",
        false,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        never,
        || panic!("no confirmation before the default refusal"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(err, "cannot delete 'default' (use uninstall --purge).");
    assert_eq!(backup_bytes(&dir), files, "the estate files and db.key stay");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("default").is_some(), "the default catalog record stays");
}

/// Twin of the Swift `DbDeleteAuthenticationTests.activeRefusedBeforeAuthentication`.
///
/// The active estate `work` is refused with the active text before owner
/// authentication and before the confirmation, even without `--yes`. Its
/// files and both records stay.
#[test]
fn active_refused_before_authentication() {
    let s = configuration("delete-active");
    make(&s, "work", false, 0).unwrap();
    set_secret(&s.dir, "owner");
    open("work").unwrap();
    let dir = s.dir.join("databases").join("work");
    let files = backup_bytes(&dir);
    let records = backup_bytes(&s.dir.join("key-backup"));

    let err = delete(
        "work",
        false,
        &s.dir,
        &s.backup(),
        &s.identity_folder(),
        0,
        never,
        || panic!("no confirmation before the active refusal"),
        &mut io::sink(),
        &mut io::sink(),
    )
    .unwrap_err();
    assert_eq!(err, "'work' is the active estate; run `mootx01 db open <other>` first.");
    assert_eq!(backup_bytes(&dir), files, "the estate files and db.key stay");
    assert_eq!(backup_bytes(&s.dir.join("key-backup")), records, "the backup record stays");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some(), "the catalog record stays");
}
