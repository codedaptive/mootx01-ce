use std::fs;

use mootx01_cli::core::estate_open::catalog;

use super::support::{scratch, write_file};

#[test]
fn catalog_adopts_before_open() {
    let s = scratch("ordering");
    let catalog_file = s.configuration.join("estatecatalog.json");
    write_file(&s.configuration.join("databases/default/estate.sqlite"), "collision");

    assert!(!catalog_file.exists());
    assert!(catalog(None).is_err(), "the colliding database must refuse adoption");
    assert!(!catalog_file.exists(), "refusal must happen before catalog open writes its file");
    assert_eq!(
        fs::read_to_string(s.legacy.join("databases/default/estate.sqlite")).unwrap(),
        "estate-bytes"
    );

    // Once the collision is removed, the catalog in the legacy base must be
    // moved before selection: a newly created catalog has no "moved" record.
    fs::remove_dir_all(s.configuration.join("databases")).unwrap();
    let estate_dir = s.configuration.join("databases/default");
    let legacy_catalog = serde_json::json!({
        "defaultLocation": s.configuration.join("databases"),
        "estates": [{ "name": "moved", "path": estate_dir }],
        "version": 1
    });
    write_file(&s.legacy.join("estatecatalog.json"), &legacy_catalog.to_string());
    let opened = catalog(Some("moved")).expect("adopt the legacy catalog before selecting");
    let record = opened.record_named("moved").expect("the moved catalog names the estate");
    assert_eq!(record.directory, estate_dir);
    assert_eq!(fs::read_to_string(record.directory.join("estate.sqlite")).unwrap(), "estate-bytes");
}
