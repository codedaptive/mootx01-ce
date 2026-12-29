// codechi:test rit
// Tests of remove_manifest's gates on the estate's files.
// Over 150 lines: the tests of remove_manifest's gates on the estate's files; the conversion splits a test file only past 300 lines.

use std::fs;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateCatalogNames;
use super::EstateRecord;
use super::EstateRecordKind;
use super::remove_manifest_test_support::*;
use super::test_support::*;

/// The database file is absent and an unrelated owned file sits beside the
/// manifest. The manifest goes; the other file is byte-identical, the rest of
/// the directory is unchanged, and the estate stays registered.
#[test]
fn remove_manifest_deletes_only_the_manifest_of_an_absent_database() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    EstateCatalog::write_manifest(&manifest_for("work"), &record).unwrap();
    fs::write(record.queue_path(), "queue").unwrap();
    let before = listing(&record.directory);

    catalog.remove_manifest(&record).unwrap();

    assert!(!record.manifest_path().exists());
    assert_eq!(fs::read(record.queue_path()).unwrap(), b"queue");
    let expected: Vec<String> = before.into_iter().filter(|n| n != EstateCatalogNames::MANIFEST).collect();
    assert_eq!(listing(&record.directory), expected);
    assert_eq!(EstateCatalog::load().unwrap().record_named("work").map(|r| r.directory.clone()),
               Some(record.directory.clone()));
}

/// A database file at the database path means the estate holds data. The
/// manifest is refused and both files stay exactly as they were.
#[test]
fn remove_manifest_refuses_when_the_database_file_is_present() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    EstateCatalog::write_manifest(&manifest_for("work"), &record).unwrap();
    let manifest_bytes = fs::read(record.manifest_path()).unwrap();
    fs::write(record.database_path(), "db").unwrap();

    assert_eq!(catalog.remove_manifest(&record),
               Err(EstateCatalogError::DatabaseFilePresent { path: record.database_path() }));
    assert_eq!(fs::read(record.manifest_path()).unwrap(), manifest_bytes);
    assert_eq!(fs::read(record.database_path()).unwrap(), b"db");
}

/// A directory at the database path counts as present, the same as a file:
/// the check asks whether anything is there, not whether it is a regular file.
#[test]
fn remove_manifest_refuses_when_the_database_path_is_a_directory() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    EstateCatalog::write_manifest(&manifest_for("work"), &record).unwrap();
    let manifest_bytes = fs::read(record.manifest_path()).unwrap();
    fs::create_dir_all(record.database_path()).unwrap();

    assert_eq!(catalog.remove_manifest(&record),
               Err(EstateCatalogError::DatabaseFilePresent { path: record.database_path() }));
    assert_eq!(fs::read(record.manifest_path()).unwrap(), manifest_bytes);
    assert!(record.database_path().is_dir());
}

/// A dangling symbolic link at the database path counts as present. A check
/// that follows links finds no file behind the link and would allow the
/// removal; the link itself has to be what is checked.
#[cfg(unix)]
#[test]
fn remove_manifest_refuses_a_dangling_symbolic_link_at_the_database_path() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    EstateCatalog::write_manifest(&manifest_for("work"), &record).unwrap();
    let manifest_bytes = fs::read(record.manifest_path()).unwrap();
    std::os::unix::fs::symlink(s.dir.join("nowhere.sqlite"), record.database_path()).unwrap();
    assert!(!record.database_path().exists()); // the link's target is absent

    assert_eq!(catalog.remove_manifest(&record),
               Err(EstateCatalogError::DatabaseFilePresent { path: record.database_path() }));
    assert!(is_symlink(&record.database_path()));
    assert_eq!(fs::read(record.manifest_path()).unwrap(), manifest_bytes);
}

/// A name no registered record carries is refused, even when a manifest for
/// that name sits in the directory it would have had.
#[test]
fn remove_manifest_refuses_a_name_that_is_not_registered() {
    let s = configuration();
    let catalog = EstateCatalog::create().unwrap();
    let ghost = EstateRecord::new("ghost", s.dir.join("databases/ghost"));
    EstateCatalog::write_manifest(&manifest_for("ghost"), &ghost).unwrap();
    let manifest_bytes = fs::read(ghost.manifest_path()).unwrap();

    assert_eq!(catalog.remove_manifest(&ghost), Err(EstateCatalogError::UnknownName("ghost".into())));
    assert_eq!(fs::read(ghost.manifest_path()).unwrap(), manifest_bytes);
}

/// A transient record of the name is at index zero for this invocation, but
/// it is not registered, so it does not count: its manifest stays in place.
#[test]
fn remove_manifest_ignores_a_transient_record_of_the_same_name() {
    let s = configuration();
    EstateCatalog::create().unwrap();
    let directory = s.dir.join("elsewhere/scratch7");
    EstateCatalog::write_manifest(
        &manifest_for("scratch7"),
        &EstateRecord::with("scratch7", &directory, EstateRecordKind::Transient, EstateBackend::Sqlite),
    ).unwrap();
    let manifest_bytes = fs::read(directory.join(EstateCatalogNames::MANIFEST)).unwrap();
    let attached = EstateCatalog::open_selecting(&path_string(&directory)).unwrap();
    assert_eq!((attached.active().kind, attached.active().name.as_str()),
               (EstateRecordKind::Transient, "scratch7"));

    assert_eq!(attached.remove_manifest(attached.active()), Err(EstateCatalogError::UnknownName("scratch7".into())));
    assert_eq!(fs::read(attached.active().manifest_path()).unwrap(), manifest_bytes);
}

/// A PostgreSQL estate keeps its database at a connection string, so the
/// files in its directory cannot show whether it holds data. The call
/// refuses it outright and its manifest stays byte-identical.
#[test]
fn remove_manifest_refuses_a_postgresql_estate_and_leaves_its_manifest() {
    let s = configuration();
    let backend = EstateBackend::Postgresql { connection_string: "postgresql://moot@db.example/estates".into() };
    let catalog = catalog_registering("pg", &s.dir.join("databases/pg"), backend.clone());
    let record = registered(&catalog, "pg");
    assert_eq!(record.backend, backend);
    EstateCatalog::write_manifest(&manifest_for("pg"), &record).unwrap();
    let manifest_bytes = fs::read(record.manifest_path()).unwrap();

    assert_eq!(catalog.remove_manifest(&record), Err(EstateCatalogError::NotSqliteEstate("pg".into())));
    assert_eq!(fs::read(record.manifest_path()).unwrap(), manifest_bytes);
}

/// A manifest that is a symbolic link is refused. The link and the file it
/// points at, which lies outside the estate directory, both stay in place
/// and the target is byte-identical.
#[cfg(unix)]
#[test]
fn remove_manifest_refuses_a_symbolic_linked_manifest_and_leaves_its_target() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    fs::create_dir_all(&record.directory).unwrap();
    let outside = EstateRecord::new("work", s.dir.join("outside"));
    EstateCatalog::write_manifest(&manifest_for("work"), &outside).unwrap();
    let target_bytes = fs::read(outside.manifest_path()).unwrap();
    std::os::unix::fs::symlink(outside.manifest_path(), record.manifest_path()).unwrap();

    let outcome = catalog.remove_manifest(&record);
    assert!(matches!(outcome, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{outcome:?}");
    assert!(is_symlink(&record.manifest_path()));
    assert_eq!(fs::read(outside.manifest_path()).unwrap(), target_bytes);
}

/// An estate directory that is itself a symbolic link is refused, although
/// the link resolves to a directory holding a valid manifest. The real
/// directory's manifest is left byte-identical.
#[cfg(unix)]
#[test]
fn remove_manifest_refuses_a_symbolic_linked_estate_directory() {
    let s = configuration();
    let real = EstateRecord::new("work", s.dir.join("volumes/work"));
    EstateCatalog::write_manifest(&manifest_for("work"), &real).unwrap();
    let manifest_bytes = fs::read(real.manifest_path()).unwrap();
    fs::create_dir_all(s.dir.join("links")).unwrap();
    let link = s.dir.join("links/work");
    std::os::unix::fs::symlink(&real.directory, &link).unwrap();
    let catalog = catalog_registering("work", &link, EstateBackend::Sqlite);

    let outcome = catalog.remove_manifest(&registered(&catalog, "work"));
    assert!(matches!(outcome, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{outcome:?}");
    assert!(is_symlink(&link));
    assert_eq!(fs::read(real.manifest_path()).unwrap(), manifest_bytes);
}

/// With no manifest to remove the call succeeds, and the estate directory's
/// contents are the same afterwards.
#[test]
fn remove_manifest_succeeds_when_the_manifest_is_already_absent() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    fs::create_dir_all(&record.directory).unwrap();
    fs::write(record.queue_path(), "queue").unwrap();
    let before = listing(&record.directory);
    assert_eq!(before, [EstateCatalogNames::QUEUE]);

    catalog.remove_manifest(&record).unwrap();

    assert_eq!(listing(&record.directory), before);
}

/// With no estate directory the call succeeds and creates nothing: the
/// directory is still absent afterwards, and no manifest is written into it.
#[test]
fn remove_manifest_succeeds_without_creating_a_missing_estate_directory() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    assert!(!record.directory.exists());

    catalog.remove_manifest(&record).unwrap();

    assert!(!record.directory.exists());
}

/// A manifest path that is a directory is refused and left as it was. A
/// marker file inside it still exists afterwards, so the directory was not
/// deleted along with the refusal.
#[test]
fn remove_manifest_refuses_a_manifest_path_that_is_a_directory() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    fs::create_dir_all(record.manifest_path()).unwrap();
    let marker = record.manifest_path().join("marker");
    fs::write(&marker, "keep").unwrap();

    let outcome = catalog.remove_manifest(&record);
    assert!(matches!(outcome, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{outcome:?}");
    assert_eq!(fs::read(&marker).unwrap(), b"keep");
}

/// A database path whose lstat fails for a reason other than "no such
/// file" proves neither presence nor absence, so the call refuses. Here the
/// estate directory path is a regular file, so the lstat fails with "not a
/// directory"; the file is byte-identical afterwards.
#[test]
fn remove_manifest_refuses_when_the_database_path_cannot_be_checked() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let record = registered(&catalog, "work");
    fs::create_dir_all(record.directory.parent().unwrap()).unwrap();
    fs::write(&record.directory, "not a directory").unwrap();

    let outcome = catalog.remove_manifest(&record);
    assert!(matches!(outcome, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{outcome:?}");
    assert_eq!(fs::read(&record.directory).unwrap(), b"not a directory");
}
