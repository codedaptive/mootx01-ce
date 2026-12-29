// codechi:test rit
// Registered-only catalog lookup when a transient shadows a name.

use std::fs;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecordKind;
use super::test_support::*;

#[test]
fn activate_refuses_a_name_only_a_transient_carries() {
    let s = configuration();
    EstateCatalog::create().unwrap();
    let mut attached = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere/scratch7"))).unwrap();
    let before = fs::read(EstateCatalog::catalog_path()).unwrap();

    assert_eq!(attached.activate("scratch7"), Err(EstateCatalogError::UnknownName("scratch7".into())));
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before);
}

#[test]
fn register_accepts_a_name_only_a_transient_carries() {
    let s = configuration();
    EstateCatalog::create().unwrap();
    let mut attached = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere/scratch7"))).unwrap();
    let registered_directory = s.dir.join("registered/scratch7");

    assert_eq!(attached.register("scratch7", &registered_directory, EstateBackend::Sqlite), Ok(()));
    let loaded = EstateCatalog::load().unwrap();
    assert!(loaded.records().iter().any(|r| r.name == "scratch7"
        && r.kind == EstateRecordKind::Registered && r.directory == registered_directory));
}

#[test]
fn remove_of_a_registered_name_shadowed_by_a_transient_succeeds() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("work", &s.dir.join("registered/work"), EstateBackend::Sqlite).unwrap();
    let transient_directory = s.dir.join("elsewhere/work");
    let mut attached = EstateCatalog::open_selecting(&path_string(&transient_directory)).unwrap();

    assert_eq!(attached.remove("work"), Ok(()));
    assert_eq!(attached.records()[0].name, "work");
    assert_eq!(attached.records()[0].kind, EstateRecordKind::Transient);
    assert_eq!(attached.records()[0].directory, transient_directory);
    assert!(!EstateCatalog::load().unwrap().records().iter().any(|r| r.name == "work"));
}

#[test]
fn registered_record_selecting_ignores_a_transient() {
    for (row, name, found) in [("transient only", "scratch7", false), ("shadowed registered", "work", true)] {
        let s = configuration();
        let registered_directory = s.dir.join("registered/work");
        let mut catalog = EstateCatalog::create().unwrap();
        catalog.register("work", &registered_directory, EstateBackend::Sqlite).unwrap();
        let attached = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere").join(name))).unwrap();
        let expected = if found { Some((EstateRecordKind::Registered, registered_directory)) } else { None };

        assert_eq!(attached.registered_record_selecting(name).unwrap().map(|r| (r.kind, r.directory.clone())),
                   expected, "{row}");
    }
}

#[test]
fn registered_position_finds_only_registered_records() {
    // The created catalog holds `default` at 0, so a registered `work` is at 1,
    // or at 2 behind a transient head.
    for (row, name, registered, transient, expected) in [
        ("only registered", "work", true, false, Some(1)),
        ("only a transient", "work", false, true, None),
        ("registered behind a transient", "work", true, true, Some(2)),
        ("absent", "absent", true, true, None),
    ] {
        let s = configuration();
        let mut catalog = EstateCatalog::create().unwrap();
        if registered {
            catalog.register("work", &s.dir.join("registered/work"), EstateBackend::Sqlite).unwrap();
        }
        if transient {
            catalog = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere/work"))).unwrap();
        }

        assert_eq!(catalog.registered_position(name), expected, "{row}");
    }
}
