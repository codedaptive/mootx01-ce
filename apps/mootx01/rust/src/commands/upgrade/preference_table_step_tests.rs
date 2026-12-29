// codechi:test rit
//! The preference table step on fixture estates (never a live one): a
//! transient estate's own `config.json` moves into its table and the keys
//! leave the file, a second run is a no-op; a registered estate's shared file
//! keeps its keys while another registered estate's table lacks a moved row
//! (or its database is missing) and gives them up once every one holds them.

use super::*;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use genius_locus_kit::{EstateBackend, EstateRecord, EstateRecordKind};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};

mod support;
use support::*;

#[test]
fn a_transient_estate_moves_its_own_file_and_a_second_run_is_a_no_op() {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("fixture");
    std::fs::create_dir_all(&dir).unwrap();
    let record = EstateRecord::with("fixture", &dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
    std::fs::write(dir.join("config.json"),
        r#"{"daemon":{"stats_store":"/kept"},"recall":{"effort":"high"},"fact_extraction":{"judge":"on","selector_package":"/p"}}"#).unwrap();
    sqlite_table(&record.database_path()).ensure().unwrap();
    stamp(&record.database_path(), EstateFormatVersion::CURRENT);
    let no_catalog = || -> Result<Option<Vec<EstateRecord>>, StepCause> { panic!("a transient estate never reads the catalog") };
    assert!(run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, &dir, &no_catalog).is_ok());
    let table = sqlite_table(&record.database_path());
    assert_eq!(table.value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("high"));
    assert_eq!(table.value(EstatePreferenceRow::FactJudge).unwrap().as_deref(), Some("on"));
    let left: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("config.json")).unwrap()).unwrap();
    assert_eq!(left, serde_json::json!({"daemon":{"stats_store":"/kept"},"fact_extraction":{"selector_package":"/p"}}));
    let before = std::fs::read(dir.join("config.json")).unwrap();
    assert!(run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, &dir, &no_catalog).is_ok());
    assert_eq!(std::fs::read(dir.join("config.json")).unwrap(), before);
}

#[test]
fn the_step_folds_a_fixture_estates_manifest_settings_once() {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    use locus_kit::drawer_store::DrawerStore;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("fixture");
    std::fs::create_dir_all(&dir).unwrap();
    let record = EstateRecord::with("fixture", &dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
    {
        let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(
            record.database_path().to_str().unwrap(), 0, None, 5.0).unwrap();
        store.set_meta("consolidation", "off").unwrap();
        store.set_meta("fact_confidence_floor", "0.35").unwrap();
        store.set_meta("feature_preference.lattice-score", r#"{"enabled":false}"#).unwrap();
        store.set_meta("lane_weights", r#"{"bm25":2.0}"#).unwrap();
    }
    stamp(&record.database_path(), EstateFormatVersion::CURRENT);
    let no_catalog = || -> Result<Option<Vec<EstateRecord>>, StepCause> { panic!("a transient estate never reads the catalog") };
    assert!(run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, &dir, &no_catalog).is_ok());
    let table = sqlite_table(&record.database_path());
    assert_eq!(table.setting("consolidation").unwrap().as_deref(), Some("off"));
    assert_eq!(table.setting("fact_confidence_floor").unwrap().as_deref(), Some("0.35"));
    assert_eq!(table.setting("feature_preference.lattice-score").unwrap().as_deref(), Some(r#"{"enabled":false}"#));
    let bare = persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: record.database_path().display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap();
    use persistence_kit::Storage;
    let manifest = locus_kit::manifest_rows::values(&bare, &|_| true).unwrap();
    for key in ["consolidation", "fact_confidence_floor", "feature_preference.lattice-score"] {
        assert!(!manifest.contains_key(key), "{key} left the manifest");
    }
    assert_eq!(manifest.get("lane_weights").map(String::as_str), Some(r#"{"bm25":2.0}"#));
    let rows_before = bare.row_store().query(EstatePreferenceTable::TABLE_NAME, None, &[], None, None).unwrap();
    assert!(run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, &dir, &no_catalog).is_ok());
    let rows_after = bare.row_store().query(EstatePreferenceTable::TABLE_NAME, None, &[], None, None).unwrap();
    assert_eq!(format!("{rows_before:?}"), format!("{rows_after:?}"), "a second run changes nothing");
}

#[test]
fn a_fold_the_estate_refuses_fails_the_step_with_the_folds_typed_error() {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    use locus_kit::drawer_store::DrawerStore;
    use persistence_kit::{ColumnDeclaration as C, SchemaDeclaration, Storage, TableDeclaration};
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("fixture");
    std::fs::create_dir_all(&dir).unwrap();
    let record = EstateRecord::with("fixture", &dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
    {
        let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(
            record.database_path().to_str().unwrap(), 0, None, 5.0).unwrap();
        store.set_meta("consolidation", "off").unwrap();
    }
    stamp(&record.database_path(), EstateFormatVersion::CURRENT);
    let later = persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: record.database_path().display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap();
    later.open(&SchemaDeclaration::new(EstatePreferenceTable::KIT_ID, 2, vec![TableDeclaration::new(
        EstatePreferenceTable::TABLE_NAME,
        vec![C::text("key"), C::text("value"), C::text("keyID").nullable(), C::text("updated_at")],
        vec!["key".into()],
    )])).unwrap();
    drop(later);
    let no_catalog = || -> Result<Option<Vec<EstateRecord>>, StepCause> { panic!("a transient estate never reads the catalog") };
    let failure = run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, &dir, &no_catalog).unwrap_err();
    let StepCause::Owner { cause, .. } = &failure else { panic!("the fold's typed error is the owner cause: {failure:?}") };
    assert!(matches!(cause.as_ref().as_any().downcast_ref::<genius_locus_kit_migrations::PreferenceTableMigrationError>(),
        Some(genius_locus_kit_migrations::PreferenceTableMigrationError::Storage(reason)) if reason.starts_with("preference table ")),
        "the table's refusal, not a format refusal: {failure:?}");
    let bare = persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: record.database_path().display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap();
    let manifest = locus_kit::manifest_rows::values(&bare, &|_| true).unwrap();
    assert_eq!(manifest.get("consolidation").map(String::as_str), Some("off"), "the manifest keeps the row");
}

#[test]
fn the_manifest_fold_lines_are_the_swift_steps() {
    use genius_locus_kit_migrations::ManifestPreferenceFoldReport;
    assert_eq!(manifest_fold_line(&ManifestPreferenceFoldReport::default()),
        "  ✓ preference table: nothing to move from the estate manifest");
    assert_eq!(manifest_fold_line(&ManifestPreferenceFoldReport {
        found: vec!["consolidation".into(), "maintenance".into()], copied: vec!["consolidation".into()] }),
        "  ✓ preference table: 1 of 2 estate manifest setting(s) copied, all 2 removed from the manifest (consolidation, maintenance)");
}

#[test]
fn one_run_imports_every_registered_estate_once_and_the_keys_wait_for_a_missing_one() {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let root = tempfile::tempdir().unwrap();
    let settings = root.path().join("config");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(settings.join("config.json"), r#"{"recall":{"effort":"medium"}}"#).unwrap();
    let missing = registered(root.path(), "missing", false);
    let alpha = registered(root.path(), "alpha", true);
    let beta = registered(root.path(), "beta", true);
    let records = vec![missing.clone(), alpha.clone(), beta.clone()];
    let catalog = || Ok(Some(records.clone()));
    assert!(run_preference_table_migration_in(&alpha, &admission, 1_700_000_000_123, &settings, &catalog).is_ok());
    for record in [&alpha, &beta] {
        assert_eq!(sqlite_table(&record.database_path()).value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("medium"));
    }
    assert!(std::fs::read_to_string(settings.join("config.json")).unwrap().contains("medium"));
    sqlite_table(&beta.database_path()).remove(EstatePreferenceRow::RecallEffort).unwrap();
    assert!(run_preference_table_migration_in(&alpha, &admission, 1_700_000_000_123, &settings, &catalog).is_ok());
    assert_eq!(sqlite_table(&beta.database_path()).value(EstatePreferenceRow::RecallEffort).unwrap(), None);
    sqlite_table(&missing.database_path()).ensure().unwrap();
    stamp(&missing.database_path(), EstateFormatVersion::V1_18);
    let failure = run_preference_table_migration_in(&alpha, &admission, 1_700_000_000_123, &settings, &catalog).unwrap_err();
    assert!(matches!(&failure, StepCause::Refused(StepRefusal::EstateNeedsUpgrade { name, .. }) if name == "missing"));
    assert_eq!(failure.to_string(), "estate missing needs upgrade: estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped; run mootx01 upgrade");
    assert!(!failure.rerun_can_clear());
    assert_eq!(sqlite_table(&missing.database_path()).value(EstatePreferenceRow::RecallEffort).unwrap(), None);
    assert!(std::fs::read_to_string(settings.join("config.json")).unwrap().contains("medium"));
    stamp(&missing.database_path(), EstateFormatVersion::CURRENT);
    assert!(run_preference_table_migration_in(&alpha, &admission, 1_700_000_000_123, &settings, &catalog).is_ok());
    assert_eq!(sqlite_table(&missing.database_path()).value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("medium"));
    let left: serde_json::Value = serde_json::from_slice(&std::fs::read(settings.join("config.json")).unwrap()).unwrap();
    assert_eq!(left, serde_json::json!({}));
    std::fs::write(settings.join("config.json"), r#"{"recall":{"effort":"low"}}"#).unwrap();
    let alpha_table = sqlite_table(&alpha.database_path());
    assert_eq!(import_into_other_registered_estates(&alpha, &alpha_table, None, &settings, &admission, 0).unwrap(), vec!["(catalog unreadable)".to_string()]);
    let transient = EstateRecord::with("t", &root.path().join("t"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    assert!(import_into_other_registered_estates(&transient, &alpha_table, Some(&records), &settings, &admission, 0).unwrap().is_empty());
    assert!(import_into_other_registered_estates(&alpha, &alpha_table, Some(&records), &settings, &admission, 0).unwrap().is_empty());
    assert_eq!(sqlite_table(&beta.database_path()).value(EstatePreferenceRow::RecallEffort).unwrap(), None);
    assert_eq!(sqlite_table(&missing.database_path()).value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("medium"));
}

#[test]
fn a_sibling_estate_that_does_not_open_fails_the_step_and_keeps_the_keys() {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let root = tempfile::tempdir().unwrap();
    let settings = root.path().join("config");
    std::fs::create_dir_all(&settings).unwrap();
    let contents = br#"{"recall":{"effort":"medium"}}"#;
    std::fs::write(settings.join("config.json"), contents).unwrap();
    let alpha = registered(root.path(), "alpha", true);
    let broken = registered(root.path(), "broken", false);
    unopenable_estate::write_unopenable_estate(&broken.database_path());
    let records = vec![alpha.clone(), broken.clone()];
    let failure = run_preference_table_migration_in(&alpha, &admission, 1_700_000_000_123, &settings, &|| Ok(Some(records.clone()))).unwrap_err();
    assert!(matches!(failure, StepCause::Owner { .. }), "the sibling's owner cause, not a wait: {failure:?}");
    assert_eq!(std::fs::read(settings.join("config.json")).unwrap(), contents, "the shared keys stay");
}
