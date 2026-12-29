use std::fs;

use genius_locus_kit::EstateCatalog;
use mootx01_cli::core::estate_open::catalog;

use super::support::{scratch, write_file};

/// `catalog(None)` adopts then opens: the estate moves to the catalog base
/// before the catalog names it.
#[test]
fn catalog_adopts_then_opens() {
    let s = scratch("open");
    let cat = catalog(None).expect("catalog opens after adoption");
    let record = cat.record_named(EstateCatalog::DEFAULT_NAME).expect("default record present");
    assert_eq!(record.directory, s.configuration.join("databases").join("default"));
    assert_eq!(
        fs::read_to_string(record.directory.join("estate.sqlite")).unwrap(),
        "estate-bytes",
        "the adopted estate is at the catalog path"
    );
    assert!(
        s.configuration.join("lattice/WordClassTable.json").exists(),
        "the lattice pool moved with the estate"
    );
    assert!(!s.legacy.exists(), "the emptied old base is gone");
}

/// A collision stops the funnel before any catalog open.
#[test]
fn collision_stops_before_catalog_open() {
    let s = scratch("refuse");
    // Scenario: a serve at logon created the catalog base's
    // databases folder before install ran, producing a collision.
    write_file(&s.configuration.join("databases/default/estate.sqlite"), "new-estate");

    let error = catalog(None).expect_err("a colliding base stops the funnel");
    assert!(error.contains("two copies of the same item"), "got: {error}");
    assert_eq!(
        fs::read_to_string(s.legacy.join("databases/default/estate.sqlite")).unwrap(),
        "estate-bytes",
        "a refusal leaves the old base untouched"
    );
    assert!(!s.configuration.join("lattice").exists(), "and moves nothing");
}

/// A second call on an adopted machine opens normally.
#[test]
fn adopted_machine_opens_normally() {
    let s = scratch("idempotent");
    catalog(None).expect("first open adopts");
    let cat = catalog(None).expect("second open is plain");
    assert_eq!(cat.active().name, EstateCatalog::DEFAULT_NAME);
    assert!(!s.legacy.exists());
}
