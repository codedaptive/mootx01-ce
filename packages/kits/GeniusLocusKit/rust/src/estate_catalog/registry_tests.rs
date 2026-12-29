// codechi:test rit
// Tests of the registry updates, the record's file names, the selector and
// the backend field.
// Over 150 lines: the tests of the registry updates, the record's file names, the selector and the backend field; the conversion splits a test file only past 300 lines.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use moot_product_identity::storage as identity;

use crate::estate_format::EstateFormatVersion;
use super::CatalogEntry;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateCatalogNames;
use super::EstateManifest;
use super::EstateManifestEncryption;
use super::EstateRecord;
use super::EstateRecordKind;
use super::EstateSelector;
use super::normalize;
use super::test_support::*;

#[test]
fn register_appends_and_saves() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    let external = PathBuf::from("/Volumes/work/moot/research");
    catalog.register("research", &external, EstateBackend::Sqlite).unwrap();
    assert_eq!(names(&catalog), ["default", "research"]);
    assert_eq!(catalog.active().name, "default");
    assert_eq!(file().estates, vec![
        CatalogEntry { backend: None, name: "default".into(), path: path_string(&catalog.directory_for_bare_name("default")) },
        CatalogEntry { backend: None, name: "research".into(), path: "/Volumes/work/moot/research".into() },
    ]);
    assert_eq!(EstateCatalog::load().unwrap(), catalog);
    assert_eq!(catalog.register("research", &external, EstateBackend::Sqlite),
               Err(EstateCatalogError::DuplicateName("research".into())));
    for bad in ["", ".", "..", "a/b", "a\\b", "a/\u{0301}b", "a\\\u{0301}b"] {
        assert_eq!(catalog.register(bad, &external, EstateBackend::Sqlite),
                   Err(EstateCatalogError::InvalidName(bad.into())));
    }
    assert_eq!(catalog.records().len(), 2);
    drop(s);
}

#[test]
fn relocate_rename_activate_remove_each_save() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &s.dir.join("databases/research"), EstateBackend::Sqlite).unwrap();

    let moved = PathBuf::from("/Volumes/big/research");
    catalog.relocate("research", &moved).unwrap();
    assert_eq!(EstateCatalog::load().unwrap().record_named("research").unwrap().directory, moved);
    assert_eq!(catalog.relocate("nope", &moved), Err(EstateCatalogError::UnknownName("nope".into())));

    catalog.rename("research", "lab").unwrap();
    assert_eq!(names(&EstateCatalog::load().unwrap()), ["default", "lab"]);
    assert_eq!(catalog.record_named("lab").unwrap().directory, moved);
    assert_eq!(catalog.rename("lab", "default"), Err(EstateCatalogError::DuplicateName("default".into())));
    assert_eq!(catalog.rename("lab", "a/b"), Err(EstateCatalogError::InvalidName("a/b".into())));
    assert_eq!(catalog.rename("nope", "x"), Err(EstateCatalogError::UnknownName("nope".into())));

    catalog.activate("lab").unwrap();
    assert_eq!(EstateCatalog::load().unwrap().active().name, "lab");
    assert_eq!(names(&catalog), ["lab", "default"]);
    assert_eq!(catalog.activate("nope"), Err(EstateCatalogError::UnknownName("nope".into())));

    catalog.remove("default").unwrap();
    assert_eq!(names(&EstateCatalog::load().unwrap()), ["lab"]);
    assert_eq!(catalog.remove("default"), Err(EstateCatalogError::UnknownName("default".into())));
}

#[test]
fn record_spells_every_owned_file() {
    let dir = PathBuf::from("/tmp/x/databases/default");
    let record = EstateRecord::new("default", &dir);
    let names: Vec<String> = record.owned_file_paths().iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, [
        "estate.json", "estate.pid",
        "estate.sqlite", "estate.sqlite-wal", "estate.sqlite-shm",
        "estate.queue.sqlite", "estate.queue.sqlite-wal", "estate.queue.sqlite-shm",
        "estate.vectors.vec", "encode.drain.lease",
    ]);
    assert_eq!(record.legacy_encryption_opt_out_path().file_name().unwrap(), "no-encrypt");
    assert_eq!(EstateCatalogNames::CATALOG_FILE, "estatecatalog.json");
    assert_eq!(EstateCatalogNames::DATABASES_FOLDER, "databases");
    assert_eq!(EstateCatalogNames::DEFAULT_ESTATE, "default");
    assert!(record.owned_file_paths().iter().all(|p| p.parent().unwrap() == dir));
}

#[test]
fn selector_splits_value_into_path_and_name() {
    let bare = EstateSelector::parse("research").unwrap();
    assert!(bare.name == "research" && bare.path.is_none() && bare.directory().is_none());
    let abs = EstateSelector::parse("/Volumes/big/research").unwrap();
    assert_eq!(abs.name, "research");
    assert_eq!(abs.path, Some(PathBuf::from("/Volumes/big")));
    assert_eq!(abs.directory(), Some(PathBuf::from("/Volumes/big/research")));
    let combining = EstateSelector::parse("/Volumes/big/\u{0301}x").unwrap();
    assert_eq!(combining.name, "\u{0301}x");
    assert_eq!(combining.path, Some(PathBuf::from("/Volumes/big")));
    let prepended = EstateSelector::parse("/Volumes/big/\u{0600}/").unwrap();
    assert_eq!(prepended.name, "\u{0600}");
    assert_eq!(prepended.path, Some(PathBuf::from("/Volumes/big")));
    let rel = EstateSelector::parse("sets/estate_set1/u7").unwrap();
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(rel.directory(), Some(normalize(&cwd.join("sets/estate_set1/u7"))));
    let trailing = EstateSelector::parse("/Volumes/big/research/").unwrap();
    assert_eq!(trailing, abs);
    let home = EstateSelector::parse("~/moot/x").unwrap();
    let home_dir = home.directory().unwrap();
    assert!(home_dir.ends_with("moot/x") && home_dir.is_absolute());
    let marked_home = EstateSelector::parse("~/\u{0301}lab").unwrap();
    assert_eq!(marked_home.name, "\u{0301}lab");
    assert_eq!(marked_home.path, Some(identity::process_home()));
    for bad in ["", "/", "a/..", "./."] {
        assert_eq!(EstateSelector::parse(bad), Err(EstateCatalogError::InvalidName(bad.into())));
    }
}

#[test]
fn db_value_selects_registered_or_attaches_transient() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", Path::new("/Volumes/big/research"), EstateBackend::Sqlite).unwrap();

    // Registered name: selected, made active, kind registered.
    let by_name = EstateCatalog::open_selecting("research").unwrap();
    assert!(by_name.active().name == "research" && by_name.active().kind == EstateRecordKind::Registered);
    assert_eq!(names(&by_name), ["research", "default"]);

    // Unregistered with a path: transient attach at path/name, active, not saved.
    let attached = EstateCatalog::open_selecting("/Volumes/tmp/scratch7").unwrap();
    assert_eq!(*attached.active(), EstateRecord::with("scratch7", "/Volumes/tmp/scratch7",
                                                      EstateRecordKind::Transient, EstateBackend::Sqlite));
    assert_eq!(attached.records().len(), 3);
    assert_eq!(EstateCatalog::load().unwrap().records().len(), 2);

    // A mutation while a transient is active still never writes it.
    let mut live = attached.clone();
    live.register("another", &s.dir.join("databases/another"), EstateBackend::Sqlite).unwrap();
    assert_eq!(names(&EstateCatalog::load().unwrap()), ["default", "research", "another"]);

    // Unregistered without a path: format error.
    assert_eq!(EstateCatalog::open_selecting("nowhere").err(),
               Some(EstateCatalogError::UnregisteredWithoutPath("nowhere".into())));
    // A path no record owns is transient even when its name is registered elsewhere.
    let explicit = EstateCatalog::open_selecting("/elsewhere/research").unwrap();
    assert_eq!(explicit.active().kind, EstateRecordKind::Transient);
    assert_eq!(explicit.active().directory, PathBuf::from("/elsewhere/research"));
    // The registered record's own directory selects that record, as its name does.
    let by_directory = EstateCatalog::open_selecting("/Volumes/big/research").unwrap();
    assert_eq!(by_directory.active(), by_name.active());
    assert_eq!(names(&by_directory), ["research", "default", "another"]);
    // The selector argument re-selects the same record in a child process.
    assert_eq!(by_name.active().selector_argument(), "research");
    assert_eq!(attached.active().selector_argument(), "/Volumes/tmp/scratch7");
    assert_eq!(EstateCatalog::open_selecting(&attached.active().selector_argument()).unwrap().active(),
               attached.active());
}

/// `~` and `~/` expand; `~user` is a literal component (no user-database lookup).
#[test]
fn selector_expands_a_bare_tilde_only() {
    let home = identity::process_home();
    assert_eq!(EstateSelector::parse("~/moot/x").unwrap().directory(), Some(normalize(&home.join("moot/x"))));
    let user = EstateSelector::parse("~bob/x").unwrap();
    let cwd = normalize(&std::env::current_dir().unwrap());
    assert_eq!(user.path, Some(cwd.join("~bob")), "`~bob` is a directory named `~bob` under the working directory");
    assert_eq!(user.name, "x");
}

#[test]
fn register_from_value_lands_where_db_would_look() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register_value("research").unwrap();
    assert_eq!(catalog.record_named("research").unwrap().directory, catalog.directory_for_bare_name("research"));
    assert_eq!(catalog.record_named("research").unwrap().directory, s.dir.join("databases/research"));
    catalog.register_value("/Volumes/big/lab").unwrap();
    assert_eq!(catalog.record_named("lab").unwrap().directory, PathBuf::from("/Volumes/big/lab"));
    assert_eq!(EstateCatalog::open_selecting("lab").unwrap().active().kind, EstateRecordKind::Registered);
    assert_eq!(catalog.register_value("/other/lab"), Err(EstateCatalogError::DuplicateName("lab".into())));
}

#[test]
fn move_default_refuses_in_this_version() {
    let _s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    let before = file();
    assert_eq!(catalog.move_default(Path::new("/Volumes/big/moot")),
               Err(EstateCatalogError::NotAvailableInThisVersion { operation: "moveDefault".into() }));
    assert_eq!(file(), before);
    assert_eq!(catalog.default_location, EstateCatalog::initial_default_location());
}

#[test]
fn backend_round_trips_and_defaults_to_sqlite() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    assert_eq!(catalog.active().backend, EstateBackend::Sqlite);
    let connection = "postgresql://moot@db.example/estates";
    let pg = EstateBackend::Postgresql { connection_string: connection.into() };
    catalog.register("pg", &s.dir.join("databases/pg"), pg.clone()).unwrap();
    // The file spells the backend only when it is not SQLite; the default record has no field.
    let entries = file().estates;
    assert_eq!(entries[0].backend, None);
    assert_eq!(entries[1].backend, Some(pg.clone()));
    let text = fs::read_to_string(EstateCatalog::catalog_path()).unwrap();
    assert!(text.contains(r#""kind": "postgresql""#));
    assert!(text.contains(r#""connectionString": "postgresql://moot@db.example/estates""#));
    // Reload, rename and relocate keep the backend.
    let mut loaded = EstateCatalog::load().unwrap();
    assert_eq!(loaded.record_named("pg").unwrap().backend, pg);
    loaded.rename("pg", "warehouse").unwrap();
    loaded.relocate("warehouse", &s.dir.join("elsewhere/warehouse")).unwrap();
    assert_eq!(EstateCatalog::load().unwrap().record_named("warehouse").unwrap().backend, pg);
    // A transient attach is always SQLite.
    let dir = scratch_dir();
    assert_eq!(EstateCatalog::open_selecting(&path_string(&dir)).unwrap().active().backend, EstateBackend::Sqlite);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn rename_rewrites_a_postgresql_manifest_name() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    let pg = EstateBackend::Postgresql { connection_string: "postgresql://moot@db.example/estates".into() };
    catalog.register("pg", &s.dir.join("databases/pg"), pg).unwrap();
    let manifest = |name: &str| EstateManifest::new(name, 1, EstateFormatVersion::CURRENT,
                                                    EstateManifestEncryption::Plaintext, "2026-09-08T00:00:00Z");
    EstateCatalog::write_manifest(&manifest("pg"), catalog.record_named("pg").unwrap()).unwrap();
    catalog.rename("pg", "warehouse").unwrap();
    assert_eq!(names(&EstateCatalog::load().unwrap()), ["default", "warehouse"]);
    assert_eq!(EstateCatalog::read_manifest(catalog.record_named("warehouse").unwrap()), Ok(manifest("warehouse")));
}

#[test]
fn load_refuses_a_malformed_backend_entry() {
    let _s = configuration();
    let path = EstateCatalog::catalog_path();
    for entry in [
        r#"{"name": "default", "path": "/x", "backend": {"kind": "postgresql"}}"#,
        r#"{"name": "default", "path": "/x", "backend": {"kind": "postgresql", "connectionString": ""}}"#,
        r#"{"name": "default", "path": "/x", "backend": {"kind": "sqlite", "connectionString": "postgresql://h/d"}}"#,
        r#"{"name": "default", "path": "/x", "backend": {"kind": "oracle"}}"#,
    ] {
        fs::write(&path, format!(r#"{{"version": 1, "defaultLocation": "/d", "estates": [{entry}]}}"#)).unwrap();
        assert!(matches!(EstateCatalog::load(), Err(EstateCatalogError::UnreadableCatalog { .. })), "{entry}");
    }
    // The explicit SQLite spelling is accepted.
    fs::write(&path, r#"{"version": 1, "defaultLocation": "/d", "estates": [{"name": "default", "path": "/x", "backend": {"kind": "sqlite"}}]}"#).unwrap();
    assert_eq!(EstateCatalog::load().unwrap().active().backend, EstateBackend::Sqlite);
}

#[test]
fn the_registry_operations_never_touch_estate_files() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("r", &s.dir.join("databases/r"), EstateBackend::Sqlite).unwrap();
    catalog.relocate("r", &s.dir.join("elsewhere/r")).unwrap();
    catalog.activate("r").unwrap();
    catalog.remove("default").unwrap();
    // Only estatecatalog.json exists under the configuration directory: no databases/, no elsewhere/.
    let contents: Vec<String> = fs::read_dir(&s.dir).unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(contents, [EstateCatalog::FILE_NAME]);
}
