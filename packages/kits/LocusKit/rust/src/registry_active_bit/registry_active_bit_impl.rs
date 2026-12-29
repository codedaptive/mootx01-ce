use crate::error::LocusKitError;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::RowStore;
use std::collections::BTreeMap;
use super::RegistryActiveBit;

const ACTIVE_COLUMN: &str = "is_active";

impl RegistryActiveBit {
    /// Clears `flag` on every row of `table` that carries it.
    pub(crate) fn demote(store: &dyn RowStore, table: &str, key: &str, flag: i64) -> Result<(), LocusKitError> {
        let carriers = store
            .query_projected(
                table,
                &[key, ACTIVE_COLUMN],
                Some(&StoragePredicate::BitmaskAll { column: Column::new(table, ACTIVE_COLUMN), mask: flag }),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        for row in &carriers {
            let Some(TypedValue::Text(id)) = row.get(key) else { continue };
            write_bitmap(store, table, key, id, stored_bitmap(row.get(ACTIVE_COLUMN)) & !flag)?;
        }
        Ok(())
    }

    /// Makes the row whose `key` is `id` the one row carrying `flag`: clears
    /// it everywhere, then sets it on that row. `InvalidContent` when no row
    /// has `id`.
    pub(crate) fn activate(store: &dyn RowStore, table: &str, key: &str, id: &str, flag: i64) -> Result<(), LocusKitError> {
        let target = store
            .query_projected(
                table,
                &[key, ACTIVE_COLUMN],
                Some(&StoragePredicate::Eq(Column::new(table, key), TypedValue::Text(id.to_string()))),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let Some(target) = target.first() else {
            return Err(LocusKitError::InvalidContent(format!("{table} has no row for {key} {id}")));
        };
        Self::demote(store, table, key, flag)?;
        // The flag is set over whatever the read held, so the demote above
        // cannot make this value stale.
        write_bitmap(store, table, key, id, stored_bitmap(target.get(ACTIVE_COLUMN)) | flag)
    }
}

fn write_bitmap(store: &dyn RowStore, table: &str, key: &str, id: &str, bitmap: i64) -> Result<(), LocusKitError> {
    let values = BTreeMap::from([(ACTIVE_COLUMN.to_string(), TypedValue::Int(bitmap))]);
    store
        .update(table, values, &StoragePredicate::Eq(Column::new(table, key), TypedValue::Text(id.to_string())))
        .map_err(LocusKitError::Storage)?;
    Ok(())
}

/// The stored bitmap in whichever integer form the backend returns it.
fn stored_bitmap(value: Option<&TypedValue>) -> i64 {
    match value {
        Some(TypedValue::Int(v)) | Some(TypedValue::Bitmap(v)) => *v,
        _ => 0,
    }
}
