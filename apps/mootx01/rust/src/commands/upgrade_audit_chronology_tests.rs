// codechi:test rit
//! Upgrade's explicit chronology repair on scratch copies of the owner fixture
//! and on a fresh estate, and the schema step's repair refusal line and
//! command instant.

use std::path::PathBuf;

use locus_kit::schema;
use locus_kit_schema_migrations::{upgrade_path, SchemaUpgradePath};
use persistence_kit::storage::Storage;
use persistence_kit::StorageError;
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, SchemaMigrationError};
use sha2::{Digest, Sha256};

use super::{execute_estate_step, repair_audit_chronology_before_schema_open, EstateStep, StepCause};
use crate::test_support::schema_step_fixtures::{reserve12_fixture as fixture, sqlite};
use genius_locus_kit::EstateRecord;

const NOW_MS: i64 = 1_700_000_000_123;

fn fixture_copy(dir: &tempfile::TempDir) -> PathBuf {
    let path = dir.path().join("historical_reserve12.flat.sqlite");
    std::fs::copy(fixture(), &path).unwrap();
    path
}

#[test]
fn reserve12_fixture_is_the_historical_no_ledger_shape() {
    let dir = tempfile::tempdir().unwrap();
    let source = std::fs::read(fixture()).unwrap();
    assert_eq!(format!("{:x}", Sha256::digest(&source)), "a150bd23ed8f7438b1ad509ed4eb7abe6f7a9359c8c3f9086b7fe4852770b686");
    assert_eq!(source.len(), 28672);
    assert_eq!(source[20], 12);
    let path = fixture_copy(&dir);
    assert_eq!(std::fs::read(&path).unwrap(), source);
    let storage = sqlite(&path);
    let version = storage.current_schema_version_for(schema::KIT_ID).unwrap();
    assert_eq!(version, 0);
    assert_eq!(upgrade_path(version), SchemaUpgradePath::Fresh);
}

#[test]
fn reserve12_fixture_repairs_two_rows_and_rebuilds_both_chronology_indexes() {
    let dir = tempfile::tempdir().unwrap();
    let storage = sqlite(&fixture_copy(&dir));
    let report = repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap().unwrap();
    assert_eq!(report.rows_repaired, 2);
    assert_eq!(report.rebuilt_indexes, ["_storagekit_audit_chrono", "_storagekit_audit_row_chrono"]);
}

#[test]
fn repeat_repair_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let storage = sqlite(&fixture_copy(&dir));
    repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap().unwrap();
    let report = repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap().unwrap();
    assert_eq!(report.rows_repaired, 0);
    assert!(report.rebuilt_indexes.is_empty());
}

#[test]
fn epoch_now_is_refused_before_any_write() {
    let dir = tempfile::tempdir().unwrap();
    let storage = sqlite(&fixture_copy(&dir));
    assert!(matches!(repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), 0), Err(SchemaMigrationError::Storage(StorageError::InvalidConfiguration { .. }))));
    let report = repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap().unwrap();
    assert_eq!(report.rows_repaired, 2);
}

#[test]
fn tableless_estate_is_fresh_and_not_repaired() {
    let dir = tempfile::tempdir().unwrap();
    let storage = sqlite(&dir.path().join("empty.sqlite"));
    assert!(storage.has_no_tables().unwrap());
    assert_eq!(upgrade_path(storage.current_schema_version_for(schema::KIT_ID).unwrap()), SchemaUpgradePath::Fresh);
    assert_eq!(repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap(), None);
}

#[test]
fn schema_step_repair_refusal_line_matches_swift() {
    let cause = StepCause::owner_display(StorageError::InvalidConfiguration { reason: "fixture refusal".into() })
        .context("audit chronology repair refused");
    let line = format!("schema upgrade {cause}");
    assert!(line.starts_with("schema upgrade audit chronology repair refused: "), "{line}");
}

#[test]
fn the_schema_step_forwards_the_command_instant_to_the_repair() {
    let dir = tempfile::tempdir().unwrap();
    let record = EstateRecord::new("fixture", dir.path());
    std::fs::copy(fixture(), record.database_path()).unwrap();
    let refusal = execute_estate_step(&record, EstateStep::Schema, 0).unwrap_err().to_string();
    assert!(refusal.contains("epoch sentinel"), "{refusal}");
    execute_estate_step(&record, EstateStep::Schema, NOW_MS).unwrap();
    let storage = sqlite(&record.database_path());
    let report = repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap().unwrap();
    assert_eq!(report.rows_repaired, 0);
}

#[test]
fn healthy_estate_repairs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    {
        let _estate = crate::commands::preference::open_estate(&path).unwrap();
    }
    let storage = sqlite(&path);
    let report = repair_audit_chronology_before_schema_open(&storage, &mint_schema_upgrade_admission(), NOW_MS).unwrap().unwrap();
    assert_eq!(report.rows_repaired, 0);
    assert!(report.rebuilt_indexes.is_empty());
}
