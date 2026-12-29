use locus_kit::error::LocusKitError;
use locus_kit_schema_migrations::{repair_locus_kit_access_fields, upgrade_locus_kit_schema, LocusKitSchemaUpgradeError};
use persistence_kit::StorageError;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use uuid::Uuid;
use crate::support::ScriptedStorage;

#[test]
fn upgrade_locus_kit_schema_refusal_and_noop_rows() {
    let resolver = |_: &str| Uuid::nil();
    let admission = mint_schema_upgrade_admission();
    for (version, empty, admitted, target, outcome, calls) in [
        (25, false, false, 25, "admission", vec![]),
        (25, false, true, 25, "current", vec!["version:LocusKit"]),
        (0, true, true, 25, "fresh", vec!["version:LocusKit", "has_no_tables"]),
        (0, false, true, 25, "zero", vec!["version:LocusKit", "has_no_tables"]),
        (10, false, true, 25, "postgres", vec!["version:LocusKit", "configuration"]),
        (15, false, true, 25, "unsupported", vec!["version:LocusKit"]),
        (25, false, true, 18, "target", vec![]),
        (24, false, true, 25, "no ladder base", vec!["version:LocusKit"]),
    ] {
        let mut storage = ScriptedStorage::new(version, empty);
        if outcome == "postgres" {
            storage.config.backend = persistence_kit::BackendConfiguration::Postgresql {
                connection_string: String::new(), pool_size: 1,
                connection_timeout_secs: 5.0, idle_timeout_secs: 30.0,
            };
        }
        let result = upgrade_locus_kit_schema(&storage, admitted.then_some(&admission), &resolver, target);
        match outcome {
            "admission" => {
                let error = result.unwrap_err();
                assert!(matches!(error, LocusKitSchemaUpgradeError::NotAdmitted(_)));
                assert!(error.to_string().contains("mootx01 upgrade"));
            }
            "current" | "fresh" => {
                let report = result.unwrap();
                assert_eq!(report.stored_version, version);
                assert_eq!(report.reached_version, version);
                assert!(report.hops_applied.is_empty());
                assert!(report.identity_backfill.is_none());
            }
            "zero" | "unsupported" | "target" | "postgres" => {
                let expected = match outcome {
                    "postgres" => "LocusKit schema 10 cannot be upgraded on PostgreSQL: migrateSchema does not join the upgrade transaction",
                    "zero" => "LocusKit schema 0 has no upgrade path",
                    "unsupported" => "LocusKit schema 15 has no upgrade path",
                    _ => "LocusKit schema upgrade target 18 is not a ladder version",
                };
                assert!(matches!(result, Err(LocusKitSchemaUpgradeError::LocusKit(LocusKitError::NotSupported(ref detail))) if detail == expected));
            }
            "no ladder base" => assert_eq!(result.unwrap_err(), LocusKitSchemaUpgradeError::LocusKit(
                LocusKitError::Storage(StorageError::FeatureGated { feature: "migrateSchema".into() }))),
            _ => unreachable!(),
        }
        assert_eq!(storage.calls(), calls, "case={outcome}");
    }
}

#[test]
fn repair_locus_kit_access_fields_requires_admission() {
    let storage = ScriptedStorage::new(25, false);
    let error = repair_locus_kit_access_fields(&storage, None, 0).unwrap_err();
    assert!(matches!(error, LocusKitSchemaUpgradeError::NotAdmitted(_)));
    assert!(error.to_string().contains("mootx01 upgrade"));
    assert!(storage.calls().is_empty());
}
