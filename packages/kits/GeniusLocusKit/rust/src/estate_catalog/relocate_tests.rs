// codechi:test rit
// Tests of relocate with a transient estate attached under the same name.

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
fn relocate_ignores_a_transient_record_of_the_same_name() {
    for (name, is_registered) in [("work", true), ("scratch7", false)] {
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
        let catalog_bytes = fs::read(EstateCatalog::catalog_path()).unwrap();
        let mut attached = EstateCatalog::open_selecting(&path_string(&transient.directory)).unwrap();
        assert_eq!((attached.active().kind, attached.active().name.as_str()),
                   (EstateRecordKind::Transient, name));

        let moved_directory = s.dir.join("moved").join(name);
        let outcome = attached.relocate(name, &moved_directory);

        if is_registered {
            assert_eq!(outcome, Ok(()), "{name}");
            assert_eq!(fs::read(transient.manifest_path()).unwrap(), manifest_bytes, "{name}");
            assert_eq!((attached.active().kind, &attached.active().directory),
                       (EstateRecordKind::Transient, &transient.directory), "{name}");
            let loaded = EstateCatalog::load().unwrap();
            let records: Vec<_> = loaded.records().iter().filter(|r| r.name == name).collect();
            assert_eq!(records.len(), 1, "{name}");
            assert_eq!(records[0].directory, moved_directory, "{name}");
        } else {
            assert_eq!(outcome, Err(EstateCatalogError::UnknownName("scratch7".into())));
            assert_eq!(fs::read(transient.manifest_path()).unwrap(), manifest_bytes, "{name}");
            assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), catalog_bytes, "{name}");
            assert!(EstateCatalog::load().unwrap().record_named("scratch7").is_none());
        }
    }
}
