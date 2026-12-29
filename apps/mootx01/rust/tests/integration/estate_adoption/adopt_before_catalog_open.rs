use std::fs;

use genius_locus_kit::EstateCatalog;
use mootx01_cli::test_support::commands::open_catalog;

use super::support::{scratch, write_file as write};

#[test]
fn the_db_command_adopts_before_its_catalog_open() {
    let s = scratch("db-open");

    // `db` reaches the catalog through one function, so this covers every
    // db subcommand. A successful open must find the estate already at
    // the catalog's base.
    let catalog = open_catalog().expect("the catalog opens");
    let record = catalog.record_named(EstateCatalog::DEFAULT_NAME).expect("the default record");
    assert_eq!(record.directory, s.configuration.join("databases").join("default"));
    assert_eq!(
        fs::read_to_string(record.directory.join("estate.sqlite")).unwrap(),
        "estate-bytes",
        "the adopted estate sits where the record names it"
    );
    assert!(
        s.configuration.join("lattice/WordClassTable.json").exists(),
        "the lattice pool came with the estate"
    );
    assert!(!s.legacy.exists(), "the emptied old base is gone");
}

#[test]
fn a_refusal_stops_the_db_command_before_it_gets_a_catalog() {
    let s = scratch("db-refuse");
    // The collision this test covers: a serve at logon already created the
    // catalog base's databases folder, so the two bases collide.
    write(&s.configuration.join("databases/default/estate.sqlite"), "new-estate");

    let error = open_catalog()
        .expect_err("a colliding base must stop the command");
    assert!(error.contains("two copies of the same item"), "got: {error}");
    // A refusal is all-or-nothing: no db subcommand gets a catalog, and
    // the machine is exactly as it was.
    assert_eq!(
        fs::read_to_string(s.legacy.join("databases/default/estate.sqlite")).unwrap(),
        "estate-bytes",
        "a refusal leaves the old base untouched"
    );
    assert!(!s.configuration.join("lattice").exists(), "and moves nothing");
}

#[test]
fn an_adopted_machine_opens_normally() {
    let s = scratch("db-idempotent");
    open_catalog().expect("first open adopts");
    let catalog = open_catalog().expect("second open is plain");
    assert_eq!(catalog.active().name, EstateCatalog::DEFAULT_NAME);
    assert!(!s.legacy.exists());
}
