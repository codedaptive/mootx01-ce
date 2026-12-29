use std::fs;
use std::path::PathBuf;

use genius_locus_kit::estate_catalog::EstateBackend;
use genius_locus_kit::estate_catalog::EstateCatalog;
use genius_locus_kit::estate_catalog::EstateCatalogError;

use crate::estate_catalog_under_tree_support::configuration;
use crate::estate_catalog_under_tree_support::inside;
use crate::estate_catalog_under_tree_support::override_home;

#[test]
fn refuse_inside_install_tree_public_entry() {
    let s = configuration();
    let home = s.dir.join("home");
    fs::create_dir_all(home.join(".mootx01")).unwrap();
    let _home = override_home(&home);
    let rows: Vec<(&str, PathBuf, Result<(), EstateCatalogError>)> = vec![
        ("under the tree", home.join(".mootx01/db"), inside(&home, ".mootx01/db")),
        ("the tree itself", home.join(".mootx01"), inside(&home, ".mootx01")),
        ("outside", s.dir.join("elsewhere/db"), Ok(())),
    ];
    let failures: Vec<String> = rows.iter()
        .filter_map(|(name, path, expected)| {
            let actual = EstateCatalog::refuse_inside_install_tree(path);
            (actual != *expected).then(|| format!("{name}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn register_refuses_a_directory_inside_the_tree_and_writes_nothing() {
    let s = configuration();
    let home = s.dir.join("home");
    fs::create_dir_all(&home).unwrap();
    let _home = override_home(&home);
    let mut catalog = EstateCatalog::create().unwrap();
    let before = fs::read(EstateCatalog::catalog_path()).unwrap();
    let target = home.join(".mootx01/estates/work");
    assert_eq!(catalog.register("work", &target, EstateBackend::Sqlite), inside(&home, ".mootx01/estates/work"));
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before);
    assert!(fs::symlink_metadata(home.join(".mootx01")).is_err());
    assert!(catalog.record_named("work").is_none());
    let outside = s.dir.join("estates/work");
    assert_eq!(catalog.register("work", &outside, EstateBackend::Sqlite), Ok(()));
    assert_eq!(catalog.record_named("work").unwrap().directory, outside);
}

#[test]
fn relocate_refuses_a_directory_inside_the_tree_and_writes_nothing() {
    let s = configuration();
    let home = s.dir.join("home");
    fs::create_dir_all(&home).unwrap();
    let _home = override_home(&home);
    let mut catalog = EstateCatalog::create().unwrap();
    let original = s.dir.join("estates/work");
    catalog.register("work", &original, EstateBackend::Sqlite).unwrap();
    let before = fs::read(EstateCatalog::catalog_path()).unwrap();
    assert_eq!(catalog.relocate("work", &home.join(".mootx01/work")), inside(&home, ".mootx01/work"));
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before);
    assert!(fs::symlink_metadata(home.join(".mootx01")).is_err());
    assert_eq!(catalog.record_named("work").unwrap().directory, original);
    let moved = s.dir.join("moved/work");
    assert_eq!(catalog.relocate("work", &moved), Ok(()));
    assert_eq!(catalog.record_named("work").unwrap().directory, moved);
}

#[test]
fn install_tree_matches_refusal_tree() {
    let s = configuration();
    let home = s.dir.join("home");
    fs::create_dir_all(&home).unwrap();
    let _home = override_home(&home);
    assert_eq!(EstateCatalog::install_tree(), Some(home.join(".mootx01")));
    let refusal = EstateCatalog::refuse_inside_install_tree(&home.join(".mootx01/estates/x"));
    let Err(EstateCatalogError::InsideInstallTree { tree, .. }) = refusal else {
        panic!("expected InsideInstallTree, got {refusal:?}");
    };
    assert_eq!(Some(tree), EstateCatalog::install_tree());
}

#[test]
fn load_keeps_scalar_separator_default_location() {
    let _s = configuration();
    let marked = "{\"version\": 1, \"defaultLocation\": \"/\u{0301}estates\", \"estates\": [{\"name\": \"default\", \"path\": \"/x\"}]}";
    fs::write(EstateCatalog::catalog_path(), marked).unwrap();
    assert_eq!(EstateCatalog::load().unwrap().default_location, PathBuf::from("/\u{0301}estates"));
}
