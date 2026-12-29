// codechi:test rit
// Tests of the catalog's create, open, frozen open and load, and of the
// configuration-directory seam.
// Over 150 lines: the tests of the catalog's create, open, frozen open and load; the conversion splits a test file only past 300 lines.

use std::fs;

use moot_product_identity::storage as identity;

use super::CatalogEntry;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateCatalogNames;
use super::EstateRecord;
use super::EstateRecordKind;
use super::normalize;
use super::remove_manifest_test_support::*;
use super::test_support::*;

#[test]
fn create_writes_the_default_record_and_is_idempotent() {
    let s = configuration();
    let catalog = EstateCatalog::create().unwrap();
    assert_eq!(catalog.records().len(), 1);
    assert_eq!(catalog.active().name, "default");
    assert_eq!(catalog.default_location, s.dir.join("databases"));
    assert_eq!(catalog.active().directory, catalog.directory_for_bare_name("default"));
    let on_disk = file();
    assert_eq!(on_disk.default_location, path_string(&s.dir.join("databases")));
    assert_eq!(on_disk.estates, vec![CatalogEntry {
        backend: None, name: "default".into(), path: path_string(&s.dir.join("databases/default")),
    }]);
    let mut again = EstateCatalog::create().unwrap();
    assert_eq!(again, catalog);
    again.register("extra", &s.dir.join("databases/extra"), EstateBackend::Sqlite).unwrap();
    assert_eq!(EstateCatalog::create().unwrap().records().len(), 2); // did not overwrite
}

#[test]
fn platform_directory_is_the_identity_rule() {
    EstateCatalog::set_configuration_directory_override(None);
    let expected = identity::configuration_directory();
    assert_eq!(EstateCatalog::configuration_directory(), expected);
    assert_eq!(EstateCatalog::catalog_path().file_name().unwrap(), "estatecatalog.json");
    assert_eq!(EstateCatalog::initial_default_location(), normalize(&expected.join("databases")));
}

/// Two threads each point the override at their own scratch directory.
/// The first barrier holds both until both have set it, so a shared
/// override would hand one thread the other's directory. The second
/// barrier holds both until both have created their catalog, so neither
/// clears its override while the other still reads.
#[test]
fn concurrent_overrides_each_see_only_their_own_directory() {
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let dir = scratch_dir();
                EstateCatalog::set_configuration_directory_override(Some(dir.clone()));
                barrier.wait();
                let seen = EstateCatalog::configuration_directory();
                let created = EstateCatalog::create().map(|c| c.default_location);
                barrier.wait();
                EstateCatalog::set_configuration_directory_override(None);
                let wrote_here = dir.join(EstateCatalog::FILE_NAME).exists();
                let _ = fs::remove_dir_all(&dir);
                (dir, seen, created, wrote_here)
            })
        })
        .collect();
    for thread in threads {
        let (dir, seen, created, wrote_here) = thread.join().unwrap();
        assert_eq!(seen, dir, "a thread saw another thread's configuration directory");
        assert_eq!(created.unwrap(), dir.join("databases"));
        assert!(wrote_here, "the catalog file landed outside the thread's own directory");
    }
}

/// A worker thread that never set the seam, spawned while a test holds an
/// override, reads a scratch directory, never the developer's real
/// catalog; the setting thread still reads its own directory.
#[test]
fn a_worker_thread_never_reaches_the_real_catalog() {
    let s = configuration();
    let worker = std::thread::spawn(EstateCatalog::configuration_directory).join().unwrap();
    assert_ne!(worker, identity::configuration_directory(),
        "a worker thread of a test fell through to the real configuration directory");
    assert_eq!(EstateCatalog::configuration_directory(), s.dir);
}

/// Clearing restores the platform directory for the clearing thread only,
/// and leaves the fallback in place for workers still running.
#[test]
fn clearing_restores_the_platform_directory_for_that_thread() {
    let dir = scratch_dir();
    EstateCatalog::set_configuration_directory_override(Some(dir.clone()));
    EstateCatalog::set_configuration_directory_override(None);
    assert_eq!(EstateCatalog::configuration_directory(), identity::configuration_directory());
    let worker = std::thread::spawn(EstateCatalog::configuration_directory).join().unwrap();
    assert_ne!(worker, identity::configuration_directory());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn open_creates_when_absent_and_loads_when_present() {
    let mut failures = Vec::new();
    for (row, flat_present) in [("pending legacy flat base", true), ("normal open", false)] {
        let result = std::panic::catch_unwind(|| {
            let s = configuration();
            let flat = s.dir.join(EstateCatalogNames::DATABASE);
            if flat_present { fs::write(&flat, b"flat").unwrap(); }
            let before = listing(&s.dir);
            assert_eq!(EstateCatalog::configuration_directory(), s.dir);
            assert_eq!(EstateCatalog::catalog_path(), s.dir.join("estatecatalog.json"));
            assert!(!EstateCatalog::catalog_path().exists());
            if flat_present {
                let error = EstateCatalog::open().unwrap_err();
                assert_eq!(error, EstateCatalogError::MigrationRequired { flat: flat.clone() });
                assert_eq!(error.to_string(), format!(
                    "a pre-catalog estate at {} is not adopted into the catalog; run mootx01 upgrade with the estate stopped",
                    flat.display()
                ));
                assert!(!EstateCatalog::catalog_path().exists());
                assert_eq!(listing(&s.dir), before);
                assert_eq!(fs::read(&flat).unwrap(), b"flat");
            } else {
                let first = EstateCatalog::open().unwrap();
                assert_eq!(first.active().name, "default");
                assert_eq!(EstateCatalog::open().unwrap(), first);
            }
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

/// A frozen open with no catalog file returns the default catalog in
/// memory and writes nothing: the configuration directory stays empty,
/// and one that does not exist is not created. The catalog it returns is
/// the one `create()` writes.
#[test]
fn open_frozen_on_a_directory_with_no_catalog_writes_nothing() {
    let s = configuration();
    let frozen = EstateCatalog::open_frozen().unwrap();
    assert_eq!(frozen.records().len(), 1);
    assert_eq!(frozen.active().name, "default");
    assert_eq!(frozen.active().kind, EstateRecordKind::Registered);
    assert_eq!(frozen.default_location, s.dir.join("databases"));
    assert_eq!(frozen.active().directory, s.dir.join("databases/default"));
    assert!(!EstateCatalog::catalog_path().exists(), "the frozen open wrote the catalog file");
    assert!(listing(&s.dir).is_empty(), "the frozen open wrote into the configuration directory");
    assert_eq!(EstateCatalog::create().unwrap(), frozen);

    let absent = s.dir.join("absent");
    EstateCatalog::set_configuration_directory_override(Some(absent.clone()));
    let frozen = EstateCatalog::open_frozen().unwrap();
    assert_eq!(frozen.active().directory, absent.join("databases/default"));
    assert!(!absent.exists(), "the frozen open created the configuration directory");
}

/// A frozen selecting open selects exactly as `open_selecting` does and
/// writes nothing. With no catalog file: a transient path attaches in
/// memory and nothing appears on disk, and a bare unregistered name is
/// refused. With a catalog file: a registered name and a registered
/// record's directory select the registered record (S-139), any other
/// path attaches a transient, a bare unregistered name is refused, and
/// the file's bytes and modification time are unchanged.
#[test]
fn open_frozen_selecting_selects_as_open_selecting_and_writes_nothing() {
    let s = configuration();
    let scratch7 = s.dir.join("elsewhere/scratch7");
    let attached = EstateCatalog::open_frozen_selecting(&path_string(&scratch7)).unwrap();
    assert_eq!(*attached.active(),
               EstateRecord::with("scratch7", &scratch7, EstateRecordKind::Transient, EstateBackend::Sqlite));
    assert_eq!(names(&attached), ["scratch7", "default"]);
    assert_eq!(EstateCatalog::open_frozen_selecting("nowhere").err(),
               Some(EstateCatalogError::UnregisteredWithoutPath("nowhere".into())));
    assert!(listing(&s.dir).is_empty(), "the frozen selecting open wrote into the configuration directory");

    let research = s.dir.join("volumes/research");
    EstateCatalog::create().unwrap().register("research", &research, EstateBackend::Sqlite).unwrap();
    let path = EstateCatalog::catalog_path();
    let bytes = fs::read(&path).unwrap();
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let before = listing(&s.dir);

    assert_eq!(EstateCatalog::open_frozen().unwrap(), EstateCatalog::load().unwrap());
    for value in ["research".to_string(), path_string(&research)] {
        let selected = EstateCatalog::open_frozen_selecting(&value).unwrap();
        assert_eq!(selected.active().name, "research");
        assert_eq!(selected.active().kind, EstateRecordKind::Registered);
        assert_eq!(selected, EstateCatalog::open_selecting(&value).unwrap());
    }
    let transient = EstateCatalog::open_frozen_selecting(&path_string(&scratch7)).unwrap();
    assert_eq!(transient.active().kind, EstateRecordKind::Transient);
    assert_eq!(names(&transient), ["scratch7", "default", "research"]);
    assert_eq!(EstateCatalog::open_frozen_selecting("nowhere").err(),
               Some(EstateCatalogError::UnregisteredWithoutPath("nowhere".into())));

    assert_eq!(fs::read(&path).unwrap(), bytes, "the catalog file's bytes changed");
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified, "the catalog file was rewritten");
    assert_eq!(listing(&s.dir), before);
}

#[test]
fn load_reads_the_default_location_and_absolute_paths() {
    let s = configuration();
    let external = scratch_dir();
    let json = format!(
        r#"{{"version": 1, "defaultLocation": "{base}/databases", "estates": [
              {{"name": "research", "path": "{external}"}},
              {{"name": "default", "path": "{base}/databases/default"}}
            ]}}"#,
        base = path_string(&s.dir), external = path_string(&external)
    );
    fs::write(EstateCatalog::catalog_path(), json).unwrap();
    let catalog = EstateCatalog::load().unwrap();
    assert_eq!(names(&catalog), ["research", "default"]);
    assert_eq!(catalog.active().name, "research"); // index zero is active, whatever its name
    assert_eq!(catalog.active().directory, external);
    assert_eq!(catalog.default_location, s.dir.join("databases"));
    assert_eq!(catalog.record_named("default").unwrap().directory, s.dir.join("databases/default"));
    assert_eq!(catalog.directory_for_bare_name("x"), s.dir.join("databases/x"));
    assert!(catalog.record_named("nope").is_none());
    let _ = fs::remove_dir_all(external);
}

#[test]
fn load_refuses_missing_unreadable_and_empty() {
    let s = configuration();
    let path = EstateCatalog::catalog_path();
    let unreadable = |r: Result<EstateCatalog, EstateCatalogError>| matches!(r, Err(EstateCatalogError::UnreadableCatalog { .. }));
    assert!(unreadable(EstateCatalog::load()), "missing file");
    fs::write(&path, "not json").unwrap();
    assert!(unreadable(EstateCatalog::load()), "bad json");
    fs::write(&path, r#"{"version": 1, "defaultLocation": "/d", "estates": []}"#).unwrap();
    assert_eq!(EstateCatalog::load(), Err(EstateCatalogError::EmptyCatalog { path: path.clone() }));
    fs::write(&path, r#"{"version": 1, "defaultLocation": "relative/x", "estates": [{"name": "default", "path": "/x"}]}"#).unwrap();
    assert!(unreadable(EstateCatalog::load()), "relative default");
    fs::write(&path, r#"{"version": 99, "defaultLocation": "/d", "estates": [{"name": "default", "path": "/x"}]}"#).unwrap();
    assert!(unreadable(EstateCatalog::load()), "version");
    drop(s);
}
