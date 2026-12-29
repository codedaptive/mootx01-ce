use std::collections::BTreeMap;

use observer_sink::StatsStoreSchema;
use persistence_kit::{
    Column, RowStore, StorageError, StoragePredicate, StorageTransaction, TypedValue,
};

use crate::monitoring_migration_arm::MonitoringMigrationArm;

pub(crate) fn apply_monitoring_step(tx: &dyn StorageTransaction) -> Result<(), StorageError> {
    let rs = tx.row_store();
    let monitoring = read_control(rs.as_ref(), StatsStoreSchema::MONITORING_KEY)?;
    let source = read_control(rs.as_ref(), StatsStoreSchema::MONITORING_SOURCE_KEY)?;
    let (key, value) =
        match MonitoringMigrationArm::select(monitoring.as_deref(), source.as_deref()) {
            Some(MonitoringMigrationArm::FlipOn) => (StatsStoreSchema::MONITORING_KEY, "1"),
            Some(MonitoringMigrationArm::MarkUnknown) => {
                (StatsStoreSchema::MONITORING_SOURCE_KEY, "unknown")
            }
            Some(MonitoringMigrationArm::MarkDefault) => {
                (StatsStoreSchema::MONITORING_SOURCE_KEY, "default")
            }
            None => return Ok(()),
        };
    let mut row = BTreeMap::new();
    row.insert(StatsStoreSchema::KEY_COLUMN.to_string(), TypedValue::Text(key.to_string()));
    row.insert(
        StatsStoreSchema::CONTROL_VALUE_COLUMN.to_string(),
        TypedValue::Text(value.to_string()),
    );
    rs.upsert(StatsStoreSchema::CONTROL_TABLE, row, &[StatsStoreSchema::KEY_COLUMN.to_string()])?;
    Ok(())
}

fn read_control(rs: &dyn RowStore, key: &str) -> Result<Option<String>, StorageError> {
    let predicate = StoragePredicate::Eq(
        Column {
            table: StatsStoreSchema::CONTROL_TABLE.to_string(),
            name: StatsStoreSchema::KEY_COLUMN.to_string(),
        },
        TypedValue::Text(key.to_string()),
    );
    let rows = rs.query(StatsStoreSchema::CONTROL_TABLE, Some(&predicate), &[], Some(1), None)?;
    Ok(rows.first().and_then(|row| match row.values.get(StatsStoreSchema::CONTROL_VALUE_COLUMN) {
        Some(TypedValue::Text(v)) => Some(v.clone()),
        _ => None,
    }))
}
