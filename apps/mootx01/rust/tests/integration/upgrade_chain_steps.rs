//! Twin: UpgradeChainStepsTests.swift
extern crate sqlcipher;

#[path = "upgrade_chain_steps_support.rs"]
mod support;

use genius_locus_kit::estate_catalog::EstateCatalog;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateRecord;
use mootx01_cli::test_support::commands::{upgrade_chain_step_operations, SchemaStepOperation, SchemaStepOutcome};
use mootx01_cli::test_support::schema_step_fixtures::sqlite;
use mootx01_cli::test_support::ConfigurationOverrideReset;
use persistence_kit::storage::Storage;

#[test]
fn upgrade_runs_geometry_chain_and_manifest_refresh_under_the_admission() {
    let config = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(config.path().to_path_buf()));
    let _reset = ConfigurationOverrideReset;
    EstateCatalog::open().unwrap();

    for row in ["geometry", "chain", "manifest refresh", "refused admission"] {
        let dir = tempfile::tempdir().unwrap();
        let record = EstateRecord::new("fixture", dir.path());
        if row == "geometry" || row == "refused admission" {
            support::historical_reserve12_estate(&record.database_path());
            assert_eq!(support::stored_format(&record.database_path()), (1, 18), "{row}");
            if row == "refused admission" {
                let storage: Arc<dyn Storage> = Arc::new(sqlite(&record.database_path()));
                EstateFormatStore::new(storage)
                    .stamp(EstateFormatVersion { major: 9, minor: 9 }, 1_700_000_000_123).unwrap();
            }
            assert_eq!(std::fs::read(record.database_path()).unwrap()[20], 12, "{row}");
        } else {
            support::historical_estate(&record.database_path());
            assert_eq!(support::stored_format(&record.database_path()), (1, 18), "{row}");
            assert!(!record.manifest_path().exists(), "{row}");
        }
        let (outcome, operations) = upgrade_chain_step_operations(&record, 1_700_000_000_123);
        if row == "refused admission" {
            assert!(matches!(&outcome, SchemaStepOutcome::Other(reason)
                if reason.contains("estate admission") && reason.contains("newer")), "{row}: {outcome:?}");
            assert_eq!(std::fs::read(record.database_path()).unwrap()[20], 12, "{row}");
            continue;
        }
        assert!(matches!(outcome, SchemaStepOutcome::Done), "{row}: {outcome:?}");
        if row == "geometry" {
            assert_eq!(std::fs::read(record.database_path()).unwrap()[20], 0, "{row}");
        } else {
            assert_eq!(support::stored_format(&record.database_path()), (1, 19), "{row}");
            let schema = operations.iter().position(|op| *op == SchemaStepOperation::SchemaOpen).unwrap();
            let migration = operations.iter().position(|op| *op == SchemaStepOperation::MigrationChain).unwrap();
            assert!(schema < migration, "{row}: {operations:?}");
            if row == "manifest refresh" {
                let manifest = EstateCatalog::read_manifest(&record).unwrap();
                assert_eq!(manifest.format_version, EstateFormatVersion { major: 1, minor: 19 });
                let refresh = operations.iter().position(|op| *op == SchemaStepOperation::ManifestRefresh).unwrap();
                assert!(migration < refresh, "{row}: {operations:?}");
            }
        }
    }
}
