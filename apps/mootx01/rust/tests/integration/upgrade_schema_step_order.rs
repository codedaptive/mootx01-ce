//! The schema step of `mootx01 upgrade` runs the audit chronology repair before
//! every schema-capable operation: one estate shape per arm of the step, each
//! with the operations it runs, in order.
//!
//! The Swift twin is
//! `Tests/Integration/Mootx01CLIIntegrationTests/UpgradeSchemaStepOrderTests.swift`.
//!
//! Integration kind: the real schema step over real SQLite files in tempdirs.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateRecord;
use locus_kit::schema;
use mootx01_cli::test_support::commands::{schema_step_operations, SchemaStepOperation, SchemaStepOutcome};
use mootx01_cli::test_support::schema_step_fixtures::{create_estate, reserve12_fixture as fixture, sqlite};
use persistence_kit::storage::Storage;

const NOW_MS: i64 = 1_700_000_000_123;

fn raw_sql(path: &Path, sql: &str) {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    connection.execute_batch(sql).unwrap();
}

/// A current estate stamped at the current format, as GeniusLocusKit's
/// provisioning leaves one (`create_estate` alone admits it unstamped).
fn healthy_estate(path: &Path) {
    create_estate(path).unwrap();
    let storage: Arc<dyn Storage> = Arc::new(sqlite(path));
    EstateFormatStore::new(storage).stamp(EstateFormatVersion::CURRENT, NOW_MS).unwrap();
}

/// The repair runs before every schema-capable operation, one estate shape per arm
/// of the step. The Swift twin is `theSchemaStepRepairsBeforeEverySchemaOperation`.
#[test]
fn the_schema_step_repairs_before_every_schema_operation() {
    use SchemaStepOperation::*;
    type Build = fn(&Path);
    let rows: [(&str, Build, &[SchemaStepOperation], Option<i32>); 4] = [
        ("reserve-12 fixture", |path| { std::fs::copy(fixture(), path).unwrap(); }, &[AuditRepair, StorageLayoutUpgrade, FormatStamp], None),
        ("healthy current estate", healthy_estate, &[AuditRepair, StorageLayoutUpgrade, SchemaOpen], None),
        ("estate whose ledger says 23", |path| {
            healthy_estate(path);
            raw_sql(path, &format!(r#"UPDATE "_storagekit_migrations" SET "version" = 23 WHERE "kit_id" = '{}'"#, schema::KIT_ID));
        }, &[AuditRepair, StorageLayoutUpgrade, LocusKitUpgrade, SchemaOpen], None),
        ("ledger-only file at 18", |path| raw_sql(path, &format!(
            r#"CREATE TABLE "_storagekit_migrations" ("kit_id" TEXT NOT NULL, "version" INTEGER NOT NULL, "applied_at" TEXT NOT NULL, PRIMARY KEY ("kit_id"));
               INSERT INTO "_storagekit_migrations" VALUES ('{}', 18, '2026-01-01T00:00:00Z');"#, schema::KIT_ID)),
         &[], Some(18)),
    ];
    for (name, build, expected, refused_at) in rows {
        let dir = tempfile::tempdir().unwrap();
        let record = EstateRecord::new("fixture", dir.path());
        build(&record.database_path());
        let (result, steps) = schema_step_operations(&record, NOW_MS);
        assert_eq!(steps, expected, "{name}: schema operations in order");
        match (result, refused_at) {
            (SchemaStepOutcome::Done, None) => {}
            (SchemaStepOutcome::UnsupportedSchema { found }, Some(version)) =>
                assert_eq!(found, version, "{name}: refused version"),
            (other, _) => panic!("{name}: unexpected result {other:?}"),
        }
    }
}
