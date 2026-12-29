// codechi:test zit
// Tests of the mounted estates list.

use std::fs;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecordKind;
use super::test_support::*;

#[test]
fn mounted_round_trips_and_an_empty_list_leaves_the_file_unchanged() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &s.dir.join("databases/research"), EstateBackend::Sqlite).unwrap();
    catalog.register("lab", &s.dir.join("databases/lab"), EstateBackend::Sqlite).unwrap();
    let unmounted_bytes = fs::read(EstateCatalog::catalog_path()).unwrap();
    assert!(!String::from_utf8_lossy(&unmounted_bytes).contains("mounted"));
    assert_eq!(file().mounted, None);

    catalog.mount("lab").unwrap();
    catalog.mount("research").unwrap();
    catalog.mount("lab").unwrap(); // already mounted: no repeat
    catalog.mount("default").unwrap(); // the default is never stored
    assert_eq!(catalog.mounted(), ["default", "lab", "research"]);
    assert!(catalog.is_mounted("lab") && catalog.is_mounted("default"));
    assert_eq!(file().mounted, Some(vec!["lab".to_string(), "research".to_string()]));
    let reloaded = EstateCatalog::load().unwrap();
    assert_eq!(reloaded, catalog);
    assert_eq!(reloaded.mounted(), ["default", "lab", "research"]);

    catalog.unmount("lab").unwrap();
    catalog.unmount("research").unwrap();
    catalog.unmount("research").unwrap(); // not mounted: nothing to do
    assert_eq!(catalog.mounted(), ["default"]);
    assert!(!catalog.is_mounted("research"));
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), unmounted_bytes);
}

#[test]
fn mounted_sits_between_estates_and_version_in_the_written_file() {
    // Sorted keys, the Swift writer's order, so the two ports agree on key order.
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &s.dir.join("databases/research"), EstateBackend::Sqlite).unwrap();
    catalog.mount("research").unwrap();
    let text = fs::read_to_string(EstateCatalog::catalog_path()).unwrap();
    let at = |key: &str| text.find(&format!("\"{key}\"")).unwrap();
    assert!(at("defaultLocation") < at("estates"));
    assert!(at("estates") < at("mounted"));
    assert!(at("mounted") < at("version"));
}

#[test]
fn an_old_catalog_reads_as_default_only() {
    let s = configuration();
    write_catalog(&s.dir, None);
    let catalog = EstateCatalog::load().unwrap();
    assert_eq!(catalog.mounted(), ["default"]);
    assert!(catalog.is_mounted("default"));
    assert!(!catalog.is_mounted("research"));
}

#[test]
fn the_default_stays_mounted_when_the_list_leaves_it_out() {
    let s = configuration();
    write_catalog(&s.dir, Some(r#"["research"]"#));
    assert_eq!(EstateCatalog::load().unwrap().mounted(), ["default", "research"]);
    // A list that names the default reads the same: the default first, once.
    write_catalog(&s.dir, Some(r#"["research", "default"]"#));
    assert_eq!(EstateCatalog::load().unwrap().mounted(), ["default", "research"]);
    // The default is whichever record is first: a selection puts it at the head.
    assert_eq!(EstateCatalog::open_selecting("research").unwrap().mounted(), ["research", "default"]);
}

#[test]
fn unmounting_the_default_and_mounting_a_stranger_are_refused() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &s.dir.join("databases/research"), EstateBackend::Sqlite).unwrap();
    let before = fs::read(EstateCatalog::catalog_path()).unwrap();
    assert_eq!(catalog.unmount("default"), Err(EstateCatalogError::CannotUnmountDefault("default".into())));
    assert_eq!(catalog.mount("ghost"), Err(EstateCatalogError::UnknownName("ghost".into())));
    assert_eq!(catalog.unmount("ghost"), Err(EstateCatalogError::UnknownName("ghost".into())));
    // A transient record is attached for one invocation and is never mountable.
    let mut attached = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere/scratch7"))).unwrap();
    assert_eq!(attached.active().kind, EstateRecordKind::Transient);
    assert_eq!(attached.unmount("scratch7"), Err(EstateCatalogError::CannotUnmountDefault("scratch7".into())));
    assert_eq!(attached.mount("scratch7"), Err(EstateCatalogError::UnknownName("scratch7".into())));
    // A transient head named like a registered estate stands in for that
    // name for the invocation: the list is keyed by name.
    let mut shadowed = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere/research"))).unwrap();
    assert_eq!(shadowed.active().kind, EstateRecordKind::Transient);
    assert_eq!(shadowed.mounted(), ["research"]);
    assert_eq!(shadowed.unmount("research"), Err(EstateCatalogError::CannotUnmountDefault("research".into())));
    assert_eq!(catalog.mounted(), ["default"]);
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before);
    assert_eq!(EstateCatalogError::CannotUnmountDefault("default".into()).to_string(),
               "'default' is the default estate and is always mounted; it cannot be unmounted");
}

#[test]
fn load_refuses_unknown_or_repeated_mounted_names() {
    let s = configuration();
    for bad in [r#"["ghost"]"#, r#"["research", "research"]"#, r#"["default", "default"]"#] {
        write_catalog(&s.dir, Some(bad));
        assert!(matches!(EstateCatalog::load(), Err(EstateCatalogError::UnreadableCatalog { .. })), "{bad}");
    }
}

#[test]
fn rename_and_remove_keep_the_mounted_list_consistent() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &s.dir.join("databases/research"), EstateBackend::Sqlite).unwrap();
    catalog.register("lab", &s.dir.join("databases/lab"), EstateBackend::Sqlite).unwrap();
    catalog.mount("research").unwrap();
    catalog.mount("lab").unwrap();

    catalog.rename("research", "papers").unwrap();
    assert_eq!(catalog.mounted(), ["default", "papers", "lab"]);
    assert_eq!(file().mounted, Some(vec!["papers".to_string(), "lab".to_string()]));
    assert_eq!(EstateCatalog::load().unwrap(), catalog);

    catalog.remove("papers").unwrap();
    assert_eq!(catalog.mounted(), ["default", "lab"]);
    assert_eq!(file().mounted, Some(vec!["lab".to_string()]));

    // Activate leaves the stored list unchanged: the new default heads the
    // list and the old default is mounted only if the list names it.
    catalog.activate("lab").unwrap();
    assert_eq!(file().mounted, Some(vec!["lab".to_string()]));
    assert_eq!(catalog.mounted(), ["lab"]);
    assert!(!catalog.is_mounted("default"));
    assert_eq!(EstateCatalog::load().unwrap(), catalog);

    // Removing the last stored name leaves the key out of the file again.
    catalog.activate("default").unwrap();
    catalog.remove("lab").unwrap();
    assert_eq!(file().mounted, None);
    assert_eq!(catalog.mounted(), ["default"]);
}
