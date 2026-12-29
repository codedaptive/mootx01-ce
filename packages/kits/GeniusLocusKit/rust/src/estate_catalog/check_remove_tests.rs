// codechi:test rit
// The remove preflight matches refusals without changing the catalog.

use std::fs;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecordKind;
use super::test_support::{catalog_file_id, configuration, path_string};

#[test]
fn check_remove_refuses_exactly_as_remove() {
    for (row, registered_work, transient_head, name, expected) in [
        ("unknown", false, None, "absent", Err(EstateCatalogError::UnknownName("absent".into()))),
        ("active and last", false, None, "default", Err(EstateCatalogError::CannotRemoveActive("default".into()))),
        ("active", true, None, "default", Err(EstateCatalogError::CannotRemoveActive("default".into()))),
        ("last behind same-name transient", false, Some("default"), "default",
         Err(EstateCatalogError::CannotRemoveLastRegistered("default".into()))),
        ("last behind another transient", false, Some("scratch7"), "default",
         Err(EstateCatalogError::CannotRemoveLastRegistered("default".into()))),
        ("removable", true, None, "work", Ok(())),
    ] {
        let s = configuration();
        let mut catalog = EstateCatalog::create().unwrap();
        if registered_work {
            catalog.register("work", &s.dir.join("registered/work"), EstateBackend::Sqlite).unwrap();
        }
        if let Some(head) = transient_head {
            catalog = EstateCatalog::open_selecting(&path_string(&s.dir.join("elsewhere").join(head))).unwrap();
            assert_eq!(catalog.records()[0].kind, EstateRecordKind::Transient, "{row}");
        }
        let before = fs::read(EstateCatalog::catalog_path()).unwrap();
        let file_id = catalog_file_id();
        let records = catalog.records().to_vec();

        let checked = catalog.check_remove(name);

        assert_eq!(checked, expected, "{row}");
        assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before, "{row}");
        assert_eq!(catalog_file_id(), file_id, "{row}");
        assert_eq!(catalog.records(), records, "{row}");
        if expected.is_err() {
            assert_eq!(catalog.remove(name), expected, "{row}");
            assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before, "{row}");
            assert_eq!(catalog_file_id(), file_id, "{row}");
            assert_eq!(catalog.records(), records, "{row}");
        }
        if matches!(expected, Err(EstateCatalogError::CannotRemoveLastRegistered(_))) {
            assert_eq!(checked.unwrap_err().to_string(), "cannot remove 'default': it is the only registered estate", "{row}");
        }
    }
}
