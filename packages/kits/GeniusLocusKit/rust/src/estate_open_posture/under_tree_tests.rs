// codechi:test rit
use persistence_kit::INSTALL_KEY_FILE;

use crate::estate_catalog::EstateCatalog;
use crate::estate_catalog::EstateCatalogError;
use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKind;
use super::test_support::*;

struct HomeOverride;

impl Drop for HomeOverride {
    fn drop(&mut self) {
        EstateCatalog::set_install_tree_home_override(None);
    }
}

#[test]
fn resolve_file_with_key_origin_refuses_a_new_estate_inside_the_tree() {
    let scratch_home = scratch("under-tree");
    let home = std::fs::canonicalize(scratch_home.path()).unwrap();
    EstateCatalog::set_install_tree_home_override(Some(home.clone()));
    let _reset = HomeOverride;
    let backup = scratch_backup(&home);
    let directory = home.join(".mootx01/estates/work");
    let db = directory.join("estate.sqlite");
    let expected = EstateOpenPostureError::NewEstateRefused(EstateCatalogError::InsideInstallTree {
        path: directory.clone(), tree: home.join(".mootx01"),
    });
    for registered in [true, false] {
        for manifest in [None, Some(EstateManifestEncryption::Off)] {
            let outcome = EstateOpenPosture::resolve_file_with_key_origin(&db, registered, manifest, Some(&backup))
                .map(|(posture, _, origin, _)| (posture, origin));
            assert_eq!(outcome, Err(expected.clone()), "registered {registered}, manifest {manifest:?}");
            assert!(std::fs::symlink_metadata(&directory).is_err(), "registered {registered}: no directory");
            assert!(std::fs::symlink_metadata(directory.join(INSTALL_KEY_FILE)).is_err(), "registered {registered}: no db.key");
            assert_eq!(backup_records(&home), 0, "registered {registered}: no backup record");
        }
    }
    assert_eq!(expected.to_string(), format!(
        "refused: {} is inside {}, which uninstall removes; choose a path outside it",
        directory.display(), home.join(".mootx01").display()));

    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(&db, b"SQLite format 3\0 and a body").unwrap();
    let existing = EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup)).unwrap();
    assert_eq!(existing.0.kind, EstateOpenPostureKind::ExistingPlaintext);
}
