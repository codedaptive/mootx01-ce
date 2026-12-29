// codechi:test rit
// Tests of rename and the estate's own manifest: the name in estate.json, the
// refusals, a failed catalog save, and an estate with no estate.json.

use std::fs;

use crate::estate_format::EstateFormatVersion;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateManifest;
use super::EstateManifestEncryption;
use super::EstateRecord;
use super::EstateRecordKind;
use super::test_support::*;

#[test]
fn rename_rewrites_the_manifest_name() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &s.dir.join("volumes/research"), EstateBackend::Sqlite).unwrap();
    // The format is not the current one, so a manifest built fresh instead of
    // carried over does not match.
    let manifest = |name: &str| EstateManifest::new(name, 44, EstateFormatVersion::V1_3,
                                                    EstateManifestEncryption::Encrypted, "2026-09-08T00:00:00Z");
    EstateCatalog::write_manifest(&manifest("research"), catalog.record_named("research").unwrap()).unwrap();

    catalog.rename("research", "lab").unwrap();

    assert_eq!(EstateCatalog::read_manifest(catalog.record_named("lab").unwrap()), Ok(manifest("lab")));
    assert_eq!(names(&EstateCatalog::load().unwrap()), ["default", "lab"]);
}

#[test]
fn rename_ignores_a_transient_record_of_the_same_name() {
    for (name, new_name, is_registered) in [("work", "office", true), ("scratch7", "other", false)] {
        let s = configuration();
        let mut catalog = EstateCatalog::create().unwrap();
        let registered_directory = catalog.directory_for_bare_name(name);
        let manifest = EstateManifest::new(name, 44, EstateFormatVersion::V1_3,
                                           EstateManifestEncryption::Encrypted, "2026-09-08T00:00:00Z");
        if is_registered {
            catalog.register(name, &registered_directory, EstateBackend::Sqlite).unwrap();
            EstateCatalog::write_manifest(&manifest, catalog.record_named(name).unwrap()).unwrap();
        }
        let transient = EstateRecord::with(name, s.dir.join("elsewhere").join(name),
                                           EstateRecordKind::Transient, EstateBackend::Sqlite);
        EstateCatalog::write_manifest(&manifest, &transient).unwrap();
        let manifest_bytes = fs::read(transient.manifest_path()).unwrap();
        let mut attached = EstateCatalog::open_selecting(&path_string(&transient.directory)).unwrap();
        assert_eq!((attached.active().kind, attached.active().name.as_str()),
                   (EstateRecordKind::Transient, name));

        let outcome = attached.rename(name, new_name);

        if is_registered {
            assert_eq!(outcome, Ok(()), "{name}");
            assert_eq!(fs::read(transient.manifest_path()).unwrap(), manifest_bytes, "{name}");
            assert_eq!(EstateCatalog::read_manifest(&EstateRecord::new(new_name, &registered_directory)).unwrap().name,
                       "office");
            let loaded = EstateCatalog::load().unwrap();
            assert_eq!(loaded.record_named("office").map(|r| &r.directory), Some(&registered_directory));
            assert!(loaded.record_named("work").is_none());
        } else {
            assert_eq!(outcome, Err(EstateCatalogError::UnknownName("scratch7".into())));
            assert_eq!(fs::read(transient.manifest_path()).unwrap(), manifest_bytes, "{name}");
            let loaded = EstateCatalog::load().unwrap();
            assert!(loaded.record_named("scratch7").is_none());
            assert!(loaded.record_named("other").is_none());
        }
    }
}

#[test]
fn rename_to_a_name_only_a_transient_carries_succeeds() {
    let s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    let registered_directory = catalog.directory_for_bare_name("lab");
    catalog.register("lab", &registered_directory, EstateBackend::Sqlite).unwrap();
    let manifest = |name: &str| EstateManifest::new(name, 44, EstateFormatVersion::V1_3,
                                                    EstateManifestEncryption::Encrypted, "2026-09-08T00:00:00Z");
    EstateCatalog::write_manifest(&manifest("lab"), catalog.record_named("lab").unwrap()).unwrap();
    let transient = EstateRecord::with("work", s.dir.join("elsewhere/work"),
                                       EstateRecordKind::Transient, EstateBackend::Sqlite);
    EstateCatalog::write_manifest(&manifest("work"), &transient).unwrap();
    let manifest_bytes = fs::read(transient.manifest_path()).unwrap();
    let mut attached = EstateCatalog::open_selecting(&path_string(&transient.directory)).unwrap();

    assert_eq!(attached.rename("lab", "work"), Ok(()));

    assert_eq!(fs::read(transient.manifest_path()).unwrap(), manifest_bytes);
    assert_eq!(EstateCatalog::read_manifest(&EstateRecord::new("work", &registered_directory)).unwrap().name, "work");
    let loaded = EstateCatalog::load().unwrap();
    assert_eq!(loaded.record_named("work").map(|r| &r.directory), Some(&registered_directory));
    assert!(loaded.record_named("lab").is_none());
}

#[cfg(unix)]
#[test]
fn rename_refuses_a_foreign_manifest_and_changes_nothing() {
    for (case, json, linked) in [
        ("names another estate", sample_manifest_json("other", ""), false),
        ("unknown top-level key", sample_manifest_json("research", r#","path":"/elsewhere""#), false),
        ("symbolic link to a valid manifest", sample_manifest_json("research", ""), true),
    ] {
        let s = configuration();
        let directory = s.dir.join("volumes/research");
        fs::create_dir_all(&directory).unwrap();
        let manifest = directory.join("estate.json");
        if linked {
            let elsewhere = s.dir.join("elsewhere.json");
            fs::write(&elsewhere, json).unwrap();
            std::os::unix::fs::symlink(&elsewhere, &manifest).unwrap();
        } else {
            fs::write(&manifest, json).unwrap();
        }
        let mut catalog = EstateCatalog::create().unwrap();
        catalog.register("research", &directory, EstateBackend::Sqlite).unwrap();
        // The bytes (read through a link) and the link's destination, if it is one.
        let on_disk = || (fs::read(&manifest).unwrap(), fs::read_link(&manifest).ok());
        let before = on_disk();

        let outcome = catalog.rename("research", "lab");

        assert!(matches!(outcome, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{case}: {outcome:?}");
        assert_eq!(names(&catalog), ["default", "research"], "{case}");
        assert_eq!(names(&EstateCatalog::load().unwrap()), ["default", "research"], "{case}");
        assert_eq!(on_disk(), before, "{case}");
    }
}

#[test]
fn rename_with_a_failed_catalog_save_keeps_catalog_and_manifest_together() {
    let s = configuration();
    let research = registered_encrypted_estate(&s, None);
    let mut catalog = EstateCatalog::load().unwrap();
    let injected = EstateCatalogError::UnwritableCatalog {
        path: EstateCatalog::catalog_path(),
        detail: "injected".into(),
    };

    let outcome = catalog.rename_saving("research", "lab", |renamed| {
        // The save sees the renamed catalog, with the manifest already rewritten.
        assert_eq!(EstateCatalog::read_manifest(renamed.record_named("lab").unwrap()).unwrap().name, "lab");
        Err(injected.clone())
    });

    assert_eq!(outcome, Err(injected));
    assert_eq!(names(&catalog), ["default", "research"]);
    assert_eq!(names(&EstateCatalog::load().unwrap()), ["default", "research"]);
    assert_eq!(EstateCatalog::read_manifest(&research).unwrap().name, "research");
}

#[test]
fn rename_without_a_manifest_creates_no_directory() {
    let s = configuration();
    let directory = s.dir.join("never-created/research");
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &directory, EstateBackend::Sqlite).unwrap();

    catalog.rename("research", "lab").unwrap();

    assert!(!directory.exists());
    assert_eq!(names(&catalog), ["default", "lab"]);
}
