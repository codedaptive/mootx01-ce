//! `postgres_snapshot_row_count` and `postgres_snapshot_rows`: the inventory snapshot's table reads.

use super::*;

pub(super) fn postgres_snapshot_row_count(
    client: &mut Client,
    table: &str,
    limits: InventorySnapshotLimits,
) -> InventorySnapshotResult<usize> {
    let scan_limit = i64::try_from(limits.max_rows_per_table().saturating_add(1)).map_err(|_| {
        InventorySnapshotError::from(StorageError::BackendError {
            underlying: "inventory snapshot row limit is outside PostgreSQL range".to_owned(),
        })
    })?;
    let row = client
        .query_one(
            &format!("SELECT COUNT(*) FROM (SELECT 1 FROM {} LIMIT $1) AS inventory_limit", quote_identifier(table)),
            &[&scan_limit],
        )
        .map_err(|error| InventorySnapshotError::from(map_pg_err(error, table)))?;
    let count: i64 = read_cell(&row, 0, table, "count").map_err(InventorySnapshotError::from)?;
    usize::try_from(count).map_err(|_| {
        InventorySnapshotError::from(StorageError::BackendError {
            underlying: format!("inventory snapshot count for {table} is outside usize"),
        })
    })
}

pub(super) fn postgres_snapshot_rows(
    client: &mut Client,
    encryption_config: &EstateEncryptionConfig,
    table: &str,
    columns: &[(String, ColumnType)],
    snapshot: &mut InventorySnapshotBuilder,
    push: fn(&mut InventorySnapshotBuilder, StorageRow) -> InventorySnapshotResult<()>,
) -> InventorySnapshotResult<()> {
    // query_raw streams rows from the pinned connection. The regular query()
    // path materializes every row before a byte-bound snapshot can reject it.
    // `read_value` decodes JSON and JSONB itself (`JsonText`), so the columns
    // are selected as stored.
    let select = columns.iter().map(|(name, _)| format!("\"{name}\"")).collect::<Vec<_>>().join(", ");
    let mut rows = client
        .query_raw(&format!("SELECT {select} FROM {}", quote_identifier(table)), std::iter::empty::<&str>())
        .map_err(|error| InventorySnapshotError::from(map_pg_err(error, table)))?;
    while let Some(row) = rows
        .next()
        .map_err(|error| InventorySnapshotError::from(map_pg_err(error, table)))?
    {
        let mut values = BTreeMap::new();
        for (index, (name, column_type)) in columns.iter().enumerate() {
            values.insert(
                name.clone(),
                read_value(&row, index, Some(*column_type), table, name)
                    .map_err(InventorySnapshotError::from)?,
            );
        }
        let values = decrypted_for_read(values, table, encryption_config, &AesGcmAeadProvider)
            .map_err(InventorySnapshotError::from)?;
        push(snapshot, StorageRow::new(values))?;
    }
    Ok(())
}
