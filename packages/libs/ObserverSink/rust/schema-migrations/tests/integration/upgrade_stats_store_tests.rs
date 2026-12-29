use super::{connection, control, indices, ledger, ledger_by_kit, seed_control, seed_database, TempDb};
use observer_sink::{ObserverSinkError, StatsStore};
use observer_sink_schema_migrations::{upgrade_stats_store, StatsStoreUpgrade, StatsStoreUpgradeError};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

fn current_store_upgrade_leaves_file_unchanged(control_table_present: bool) {
    let db = TempDb::new();
    let store = StatsStore::new(&db.0).unwrap();
    store.open().unwrap();
    store.close().unwrap();
    drop(store);
    if !control_table_present {
        connection(&db.0).execute_batch("DROP TABLE control").unwrap();
    }
    let before = std::fs::read(&db.0).unwrap();
    let admission = mint_schema_upgrade_admission();
    assert_eq!(upgrade_stats_store(&db.0, Some(&admission)).unwrap(), StatsStoreUpgrade { from_version: 7, to_version: 7 });
    assert_eq!(std::fs::read(&db.0).unwrap(), before);
}

#[test]
fn current_store_upgrade_leaves_file_unchanged_with_control_table() {
    current_store_upgrade_leaves_file_unchanged(true);
}

#[test]
fn current_store_upgrade_leaves_file_unchanged_without_control_table() {
    current_store_upgrade_leaves_file_unchanged(false);
}

fn old_store_open_refuses_without_changing_file(version: i32) {
    let db = TempDb::new();
    seed_database(&db.0, version);
    seed_control(&db.0, Some("0"), None);
    let before = std::fs::read(&db.0).unwrap();
    let store = StatsStore::new(&db.0).unwrap();
    assert_eq!(store.open(), Err(ObserverSinkError::MigrationRequired { stored: version, required: 7 }));
    store.close().unwrap();
    assert_eq!(std::fs::read(&db.0).unwrap(), before);
}

cases! {
    old_store_open_refuses_without_changing_file {
        old_store_open_refuses_without_changing_file_v1: (1),
        old_store_open_refuses_without_changing_file_v2: (2),
        old_store_open_refuses_without_changing_file_v3: (3),
        old_store_open_refuses_without_changing_file_v4: (4),
        old_store_open_refuses_without_changing_file_v5: (5),
        old_store_open_refuses_without_changing_file_v6: (6),
    }
}

#[test]
fn upgrade_without_admission_refuses_without_changing_file() {
    let db = TempDb::new();
    seed_database(&db.0, 6);
    seed_control(&db.0, Some("0"), None);
    let before = std::fs::read(&db.0).unwrap();
    match upgrade_stats_store(&db.0, None) {
        Err(StatsStoreUpgradeError::NotAdmitted(error)) => assert!(error.to_string().contains("run mootx01 upgrade")),
        other => panic!("expected not-admitted refusal, got {other:?}"),
    }
    assert_eq!(std::fs::read(&db.0).unwrap(), before);
}

#[test]
fn upgrade_stamp_failure_rolls_back_monitoring_step() {
    let db = TempDb::new();
    seed_database(&db.0, 6);
    seed_control(&db.0, Some("0"), Some("default"));
    connection(&db.0).execute_batch(
        "CREATE TRIGGER fail_stamp_u BEFORE UPDATE ON _storagekit_migrations WHEN NEW.kit_id = 'ObserverSink' BEGIN SELECT RAISE(ABORT, 'stamp refused'); END;
         CREATE TRIGGER fail_stamp_i BEFORE INSERT ON _storagekit_migrations WHEN NEW.kit_id = 'ObserverSink' BEGIN SELECT RAISE(ABORT, 'stamp refused'); END;"
    ).unwrap();
    let admission = mint_schema_upgrade_admission();
    match upgrade_stats_store(&db.0, Some(&admission)) {
        Err(StatsStoreUpgradeError::Storage(error)) => assert!(format!("{error:?}").contains("stamp refused")),
        other => panic!("expected stamp failure, got {other:?}"),
    }
    assert_eq!(ledger(&db.0), 6);
    assert_eq!(control(&db.0, "monitoring").as_deref(), Some("0"));
    assert_eq!(control(&db.0, "monitoring_source").as_deref(), Some("default"));
}

fn upgrade_monitoring_arms(monitoring: Option<&str>, source: Option<&str>, expected_monitoring: Option<&str>, expected_source: Option<&str>) {
    let db = TempDb::new();
    seed_database(&db.0, 6);
    seed_control(&db.0, monitoring, source);
    let admission = mint_schema_upgrade_admission();
    assert_eq!(upgrade_stats_store(&db.0, Some(&admission)).unwrap(), StatsStoreUpgrade { from_version: 6, to_version: 7 });
    assert_eq!(ledger(&db.0), 7);
    assert_eq!(ledger_by_kit(&db.0, "persistence-kit-layout"), Some(1));
    assert_eq!(control(&db.0, "monitoring").as_deref(), expected_monitoring);
    assert_eq!(control(&db.0, "monitoring_source").as_deref(), expected_source);
    let store = StatsStore::new(&db.0).unwrap();
    store.open().unwrap();
    store.close().unwrap();
}

cases! {
    upgrade_monitoring_arms {
        upgrade_monitoring_arms_off_default: (Some("0"), Some("default"), Some("1"), Some("default")),
        upgrade_monitoring_arms_off_missing: (Some("0"), None, Some("0"), Some("unknown")),
        upgrade_monitoring_arms_on_missing: (Some("1"), None, Some("1"), Some("default")),
        upgrade_monitoring_arms_both_missing: (None, None, None, Some("default")),
        upgrade_monitoring_arms_off_user: (Some("0"), Some("user"), Some("0"), Some("user")),
        upgrade_monitoring_arms_off_unknown: (Some("0"), Some("unknown"), Some("0"), Some("unknown")),
        upgrade_monitoring_arms_on_default: (Some("1"), Some("default"), Some("1"), Some("default")),
        upgrade_monitoring_arms_on_user: (Some("1"), Some("user"), Some("1"), Some("user")),
    }
}

fn upgrade_earlier_schemas_preserves_indices_and_rows(version: i32) {
    let db = TempDb::new();
    seed_database(&db.0, version);
    if version == 5 {
        assert_eq!(indices(&db.0), vec!["idx_metric_samples_dropbox_name_ts", "idx_metric_samples_ts"]);
        connection(&db.0).execute_batch("INSERT INTO metric_samples VALUES ('6F1B6A2E-0C1D-4E5F-8A9B-0C1D2E3F4A5B', 'metric.alpha', 1.5, '{}', '2026-01-01T00:00:00.000Z', 'dropbox-a'), ('6F1B6A2E-0C1D-4E5F-8A9B-0C1D2E3F4A5C', 'metric.alpha', 2.5, '{}', '2026-01-01T00:01:00.000Z', 'dropbox-a')").unwrap();
    }
    let admission = mint_schema_upgrade_admission();
    assert_eq!(upgrade_stats_store(&db.0, Some(&admission)).unwrap(), StatsStoreUpgrade { from_version: version, to_version: 7 });
    assert_eq!(ledger(&db.0), 7);
    assert_eq!(indices(&db.0), vec!["idx_metric_samples_dropbox_name_ts", "idx_metric_samples_name_ts", "idx_metric_samples_ts"]);
    if version == 5 {
        let store = StatsStore::new(&db.0).unwrap();
        store.open().unwrap();
        assert_eq!(store.count_metrics().unwrap(), 2);
        let rows = store.query_metrics_by_names(&["metric.alpha"], None, None).unwrap();
        assert_eq!(rows.len(), 2);
        let mut values: Vec<_> = rows.iter().map(|row| row.value).collect();
        values.sort_by(f64::total_cmp);
        assert_eq!(values, vec![1.5, 2.5]);
        store.close().unwrap();
    }
}

cases! {
    upgrade_earlier_schemas_preserves_indices_and_rows {
        upgrade_earlier_schemas_preserves_indices_and_rows_v3: (3),
        upgrade_earlier_schemas_preserves_indices_and_rows_v4: (4),
        upgrade_earlier_schemas_preserves_indices_and_rows_v5: (5),
    }
}
