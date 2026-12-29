// codechi:test zit
// Tests of remove_manifest against the inspected record: case, link, Unicode
// and backend spellings, and the receiver's snapshot.
// Over 150 lines: the tests of remove_manifest's case, link, Unicode and backend spellings; the conversion splits a test file only past 300 lines.

use std::fs;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateCatalogNames;
use super::EstateRecord;
use super::EstateRecordKind;
use super::remove_manifest_test_support::*;
use super::test_support::*;

/// The inspected record names the registered directory through another
/// letter case. On a case-insensitive volume both spellings reach the same
/// files, but the comparison is lexical, so the call refuses and the manifest
/// stays byte-identical. The refusal does not depend on the volume's answer.
#[test]
fn remove_manifest_bound_case_variant_refused() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::new("work", s.dir.join("databases/Work"));
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// The inspected record reaches the registered directory through a symbolic
/// link. The link resolves to the same files, but the comparison is lexical,
/// so the call refuses. The manifest, the link and the catalog file stay as
/// they were.
#[cfg(unix)]
#[test]
fn remove_manifest_bound_symlink_alias_refused() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    fs::create_dir_all(s.dir.join("links")).unwrap();
    let alias = s.dir.join("links/work");
    std::os::unix::fs::symlink(&held.directory, &alias).unwrap();
    let inspected = EstateRecord::new("work", &alias);
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert!(is_symlink(&alias), "the alias link was changed");
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
}

/// The receiver loads the catalog, then another handle relocates `work` on
/// disk. The receiver answers from the snapshot it loaded, so the call with
/// that snapshot's record removes the manifest at the old directory and
/// leaves the new one. This pins the limitation the contract keeps: the call
/// does not reload. A reload would see the new directory and refuse.
#[test]
fn remove_manifest_bound_receiver_snapshot() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work-a"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let snapshot = EstateCatalog::load().unwrap();
    let inspected = registered(&snapshot, "work");
    let moved_to = s.dir.join("databases/work-b");
    let moved = EstateRecord::new("work", &moved_to);
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-10-02T00:00:00Z"), &moved).unwrap();
    let mut writer = EstateCatalog::load().unwrap();
    writer.relocate("work", &moved_to).unwrap();
    assert_eq!(registered(&EstateCatalog::load().unwrap(), "work").directory, moved.directory,
               "the disk does not name the new directory");
    let before = capture(&[moved.manifest_path(), EstateCatalog::catalog_path()]);

    let outcome = snapshot.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert!(outcome.is_ok(), "{outcome:?}");
    assert!(!held.manifest_path().exists(), "the snapshot's own directory kept its manifest");
}

#[test]
fn remove_manifest_bound_space_directory_matches() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/a b"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    fs::write(held.queue_path(), "queue").unwrap();
    let listed_before = listing(&held.directory);
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.queue_path(), EstateCatalog::catalog_path(), sentinel]);

    assert_eq!(catalog.remove_manifest(&held), Ok(()));

    assert!(!held.manifest_path().exists());
    assert!(!held.database_path().exists());
    let only_the_manifest: Vec<String> =
        listed_before.into_iter().filter(|n| n != EstateCatalogNames::MANIFEST).collect();
    assert_eq!(listing(&held.directory), only_the_manifest);
    assert_captured_unchanged(&before);
}

#[test]
fn remove_manifest_bound_literal_percent_directory_mismatch() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/a b"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::new("work", s.dir.join("databases/a%20b"));
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path(), sentinel]);
    let listed_before = listing(&held.directory);

    let outcome = catalog.remove_manifest(&inspected);

    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
    assert_captured_unchanged(&before);
    assert_eq!(listing(&held.directory), listed_before);
    assert!(!held.database_path().exists());
}

/// The registered directory is spelled with precomposed `café` (U+00E9).
/// The inspected record spells the same name decomposed, `cafe` and U+0301.
/// The spellings are canonically equivalent but differ as bytes, so the
/// lexical comparison refuses. Only the registered directory is created:
/// a normalising volume would make the two spellings one folder. The manifest,
/// the catalog file and the sentinel stay as they were, and no database is
/// created.
#[test]
fn remove_manifest_bound_unicode_directory_mismatch() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/caf\u{e9}"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::new("work", s.dir.join("databases/cafe\u{301}"));
    let expected_directory = inspected.directory.clone();
    let actual_directory = held.directory.clone();
    assert!(expected_directory.to_string_lossy().ends_with("cafe\u{301}"), "the inspected spelling changed");
    assert!(actual_directory.to_string_lossy().ends_with("caf\u{e9}"), "the registered spelling changed");
    assert_ne!(expected_directory.as_os_str().as_encoded_bytes(), actual_directory.as_os_str().as_encoded_bytes(),
               "the two spellings must differ as bytes");
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert!(!held.database_path().exists(), "the call created a database");
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "work".into(), expected_directory, actual_directory,
    }));
}

/// Both records are PostgreSQL at one directory with one connection string,
/// except that the held password spells `K` in ASCII and the inspected one
/// spells the Kelvin sign (U+212A), which canonically equals `K`. Full backend
/// equality compares the bytes, so the call refuses as a mismatch before the
/// non-SQLite gate. The refusal shows the estate name and the two directories
/// only, never the connection string. The manifest, the catalog file and the
/// sentinel stay as they were, and no database is created.
#[test]
fn remove_manifest_bound_unicode_postgresql_mismatch() {
    let s = configuration();
    let held_connection = "postgresql://moot:token-K9@db.example/estates";
    let inspected_connection = "postgresql://moot:token-\u{212A}9@db.example/estates";
    assert!(held_connection.as_bytes() != inspected_connection.as_bytes(),
            "the connection strings must differ as bytes");
    let held_backend = EstateBackend::Postgresql { connection_string: held_connection.into() };
    let catalog = catalog_registering("pg", &s.dir.join("databases/pg"), held_backend);
    let held = registered(&catalog, "pg");
    EstateCatalog::write_manifest(&dated_manifest("pg", "2026-09-08T00:00:00Z"), &held).unwrap();
    let inspected = EstateRecord::with(
        "pg", &held.directory, EstateRecordKind::Registered,
        EstateBackend::Postgresql { connection_string: inspected_connection.into() },
    );
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.manifest_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    assert_captured_unchanged(&before);
    assert!(!held.database_path().exists(), "the call created a database");
    assert_eq!(outcome, Err(EstateCatalogError::RecordMismatch {
        name: "pg".into(), expected_directory: inspected.directory.clone(),
        actual_directory: held.directory.clone(),
    }));
    let shown = format!("{outcome:?} {}", outcome.as_ref().unwrap_err());
    assert!(!shown.contains("token") && !shown.contains("postgresql"), "the refusal shows a connection string");
}
