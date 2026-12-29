// codechi:test rit
// Tests of remove_manifest against the inspected record: mismatches and refusal order.
// Over 150 lines: the tests of remove_manifest's mismatch and refusal-order cases; the conversion splits a test file only past 300 lines.

use std::fs;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;
use super::EstateRecordKind;
use super::remove_manifest_test_support::*;
use super::test_support::*;

/// `work` is relocated on disk and a fresh load receives it at the new
/// directory. The caller inspected it at the old one. The call refuses, and
/// both manifests, the catalog file and the sentinel stay as they were.
#[test]
fn remove_manifest_bound_relocated_record() {
    let s = configuration();
    let mut catalog = catalog_registering("work", &s.dir.join("databases/work-a"), EstateBackend::Sqlite);
    let inspected = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &inspected).unwrap();
    let moved_to = s.dir.join("databases/work-b");
    let moved = EstateRecord::new("work", &moved_to);
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-10-02T00:00:00Z"), &moved).unwrap();
    catalog.relocate("work", &moved_to).unwrap();
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[inspected.manifest_path(), moved.manifest_path(), moved.database_path(),
                           EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: moved.directory.clone(),
    }));
}

/// `work` is removed from the catalog and registered again at a new
/// directory; a fresh load receives the new record. The caller inspected the
/// first one. The call refuses, and both manifests, the catalog file and the
/// sentinel stay as they were.
#[test]
fn remove_manifest_bound_reregistered_name() {
    let s = configuration();
    let mut catalog = catalog_registering("work", &s.dir.join("databases/work-a"), EstateBackend::Sqlite);
    let inspected = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &inspected).unwrap();
    catalog.remove("work").unwrap();
    let reregistered_at = s.dir.join("databases/work-b");
    catalog.register("work", &reregistered_at, EstateBackend::Sqlite).unwrap();
    let reregistered = EstateRecord::new("work", &reregistered_at);
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-10-02T00:00:00Z"), &reregistered).unwrap();
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[inspected.manifest_path(), reregistered.manifest_path(),
                           reregistered.database_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: reregistered.directory.clone(),
    }));
}

/// The caller inspected a transient `work` at the registered directory. Only
/// a registered expected record permits manifest removal, so the kind alone
/// causes refusal, and the manifest at that directory stays byte-identical.
#[test]
fn remove_manifest_bound_transient_expected() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let mut inspected = EstateRecord::with("work", &held.directory, EstateRecordKind::Transient, EstateBackend::Sqlite);
    inspected.directory = s.dir.join("databases/missing/../work");
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), held.database_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// The caller inspected `work` on PostgreSQL at the directory the receiver
/// holds on SQLite. Backends must agree in full, so the call refuses, and the
/// manifest at that directory stays byte-identical.
#[test]
fn remove_manifest_bound_backend_mismatch() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::with(
        "work", &held.directory, EstateRecordKind::Registered,
        EstateBackend::Postgresql { connection_string: "postgresql://moot@db.example/estates".into() },
    );
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), held.database_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// Both records are PostgreSQL at one directory with different connection
/// strings. The call refuses as a mismatch before the non-SQLite gate, and
/// the refusal shows neither connection string.
#[test]
fn remove_manifest_bound_postgresql_connection_mismatch() {
    let s = configuration();
    let held_backend = EstateBackend::Postgresql { connection_string: "postgresql://moot:first-secret@db.example/estates".into() };
    let catalog = catalog_registering("pg", &s.dir.join("databases/pg"), held_backend);
    let held = registered(&catalog, "pg");
    EstateCatalog::write_manifest(&dated_manifest("pg", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::with(
        "pg", &held.directory, EstateRecordKind::Registered,
        EstateBackend::Postgresql { connection_string: "postgresql://moot:second-secret@db.example/other".into() },
    );
    let receiver = EstateCatalog::load().unwrap();
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path()]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "pg".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
    assert_eq!(outcome.as_ref().unwrap_err().to_string(), format!(
        "estate 'pg' does not match the inspected record (expected directory: {}, registered directory: {}); the manifest is kept",
        inspected.directory.clone().display(), held.directory.clone().display(),
    ));
    let shown = format!("{outcome:?} {}", outcome.as_ref().unwrap_err());
    assert!(!shown.contains("first-secret") && !shown.contains("second-secret"),
            "the refusal shows a connection string: {shown}");
}

/// `work` is registered at a directory with no manifest in it. The caller
/// inspected `work` at another directory, which holds a manifest. The mismatch
/// precedes the absence check, and both directories' files are unchanged.
#[test]
fn remove_manifest_bound_absent_manifest() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    fs::create_dir_all(&held.directory).unwrap();
    fs::write(held.queue_path(), "queue").unwrap();
    let listed_before = listing(&held.directory);
    let inspected = EstateRecord::new("work", s.dir.join("databases/work-inspected"));
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-10-02T00:00:00Z"), &inspected).unwrap();
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.queue_path(), inspected.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(listing(&held.directory), listed_before, "the registered directory changed");
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// `work` is registered at a directory that does not exist. The caller
/// inspected `work` at another directory, also absent. The mismatch precedes
/// the absence check, and neither directory appears.
#[test]
fn remove_manifest_bound_missing_directory() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    let inspected = EstateRecord::new("work", s.dir.join("databases/work-inspected"));
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert!(!held.directory.exists() && !inspected.directory.exists(), "the call created a directory");
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// The registered directory is a regular file, so looking for its database
/// fails with "not a directory". The caller inspected `work` at another
/// directory. The mismatch is reported first, so the refusal is not the
/// filesystem's, and the file is left as it was.
#[test]
fn remove_manifest_bound_filesystem_error_precedence() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    fs::create_dir_all(held.directory.parent().unwrap()).unwrap();
    fs::write(&held.directory, "not a directory").unwrap();
    let inspected = EstateRecord::new("work", s.dir.join("databases/work-inspected"));
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-10-02T00:00:00Z"), &inspected).unwrap();
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.directory.clone(), inspected.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// The registered directory holds a database file. The caller inspected
/// `work` at another directory. The mismatch precedes `DatabaseFilePresent`,
/// and the database file, the manifests and the catalog file are left alone.
#[test]
fn remove_manifest_bound_database_present_precedence() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    fs::write(held.database_path(), "db").unwrap();
    let inspected = EstateRecord::new("work", s.dir.join("databases/work-inspected"));
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-10-02T00:00:00Z"), &inspected).unwrap();
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), held.database_path(), inspected.manifest_path(),
                           EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// `ghost` is not registered, though a registered `work` sits at the
/// directory the transient `ghost` names. The name is looked up first, so the
/// call refuses with `UnknownName` for `ghost`, and the manifest at `work`
/// stays byte-identical.
#[test]
fn remove_manifest_bound_unknown_name_precedence() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::with("ghost", &held.directory, EstateRecordKind::Transient, EstateBackend::Sqlite);
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::UnknownName("ghost".into())));
}
