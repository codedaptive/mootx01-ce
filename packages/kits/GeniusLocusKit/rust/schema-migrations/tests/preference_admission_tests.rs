use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use genius_locus_kit_migrations::{manifest_preference_fold, preference_table_migration};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

use crate::estate_format_write_log::CountingStorage;

const NOW: i64 = 1_790_000_000_000;
const REFUSAL: &str = "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade";
const UNSTAMPED: &str = "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped";

#[test]
fn preference_table_migration_run_refuses_before_settings_read() {
    for admitted in [false, true] {
        let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let (storage, log) = CountingStorage::wrap(base);
        let table = EstatePreferenceTable::new(Arc::clone(&storage));
        let dir = crate::scratch::ScratchDir::new("preference-admission");
        std::fs::write(dir.join("config.json"), b"not json").unwrap();
        let token = mint_schema_upgrade_admission();
        let read_error = preference_table_migration::moved_values(&dir, &table, admitted.then_some(&token)).unwrap_err();
        assert_eq!(read_error.to_string(), if admitted { UNSTAMPED } else { REFUSAL });
        let error = preference_table_migration::run(&dir, &table, admitted.then_some(&token), NOW, &mut || true).unwrap_err();
        assert!(error.to_string().contains(if admitted { UNSTAMPED } else { REFUSAL }), "{error}");
        assert_eq!(std::fs::read(dir.join("config.json")).unwrap(), b"not json");
        assert!(log.attempts().is_empty());
        if !admitted { assert!(log.tables_read().is_empty()); }
    }
}

#[test]
fn import_into_refuses_before_preference_reads() {
    for admitted in [false, true] {
        let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let (storage, log) = CountingStorage::wrap(base);
        let table = EstatePreferenceTable::new(Arc::clone(&storage));
        let token = mint_schema_upgrade_admission();
        let values = BTreeMap::from([(EstatePreferenceRow::RecallEffort, "high".to_string())]);
        let error = preference_table_migration::import_into(&table, admitted.then_some(&token), &values, NOW).unwrap_err();
        assert!(error.to_string().contains(if admitted { UNSTAMPED } else { REFUSAL }), "{error}");
        assert!(log.attempts().is_empty());
        assert!(!log.tables_read().iter().any(|table| table == "estate_preferences"));
        if !admitted { assert!(log.tables_read().is_empty()); }
    }
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    genius_locus_kit::estate_format::EstateFormatStore::new(Arc::clone(&storage))
        .stamp(genius_locus_kit::estate_format::EstateFormatVersion::CURRENT, NOW).unwrap();
    let table = EstatePreferenceTable::new(storage);
    let values = BTreeMap::from([(EstatePreferenceRow::RecallEffort, "high".to_string())]);
    assert_eq!(preference_table_migration::import_into(&table, Some(&mint_schema_upgrade_admission()), &values, NOW).unwrap(), vec![EstatePreferenceRow::RecallEffort]);
    assert_eq!(table.value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("high"));
}

#[test]
fn manifest_preference_fold_refuses_before_manifest_reads() {
    for admitted in [false, true] {
        let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let (storage, log) = CountingStorage::wrap(base);
        let table = EstatePreferenceTable::new(Arc::clone(&storage));
        let token = mint_schema_upgrade_admission();
        let error = manifest_preference_fold::run(storage.as_ref(), admitted.then_some(&token), &table, NOW).unwrap_err();
        assert!(error.to_string().contains(if admitted { UNSTAMPED } else { REFUSAL }), "{error}");
        assert!(log.attempts().is_empty());
        assert!(!log.tables_read().iter().any(|table| table == "manifest"));
        if !admitted { assert!(log.tables_read().is_empty()); }
    }
}
