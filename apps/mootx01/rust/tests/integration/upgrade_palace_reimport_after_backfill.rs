//! Twin: UpgradePalaceReimportAfterBackfillTests.swift
extern crate sqlcipher;

#[path = "upgrade_palace_reimport_after_backfill_support.rs"]
mod support;

use genius_locus_kit::EstateRecord;
use mootx01_cli::test_support::commands::{schema_step_operations, SchemaStepOperation, SchemaStepOutcome};

#[test]
fn reimport_after_upgrade_backfill_files_zero_duplicates() {
    let root = tempfile::tempdir().unwrap();
    let estate_dir = root.path().join("estate");
    std::fs::create_dir(&estate_dir).unwrap();
    let record = EstateRecord::new("fixture", &estate_dir);
    let database = record.database_path();
    let palace = support::palace(root.path());
    support::provision(&database);
    support::import_palace(&database, &palace);
    assert_eq!(support::count(&database, "1"), 5);
    assert_eq!(support::count(&database, "foreignSourceKey = 'drawer_alpha_0001'"), 3);
    support::execute(&database, support::DOWNGRADE);
    assert_eq!(support::scalar(&database, "SELECT version FROM _storagekit_migrations WHERE kit_id = 'LocusKit'"), 10);
    assert_eq!(support::count(&database, "sourceDrawerID = 'drawer_alpha_0001'"), 3);

    let (outcome, operations) = schema_step_operations(&record, support::NOW);
    assert!(matches!(outcome, SchemaStepOutcome::Done), "schema step: {outcome:?}");
    assert!(operations.contains(&SchemaStepOperation::LocusKitUpgrade));
    assert_eq!(support::count(&database, "foreignSourceKey = 'drawer_alpha_0001' AND sourceDrawerID = ''"), 3);
    assert_eq!(support::count(&database, "1"), 5);

    support::import_palace(&database, &palace);
    assert_eq!(support::count(&database, "1"), 5);
    assert_eq!(support::count(&database, "subject = 'fleet' AND predicate = 'works_with' AND object = 'skippy'"), 1);
    support::import_palace(&database, &palace);
    assert_eq!(support::count(&database, "1"), 5);
}
