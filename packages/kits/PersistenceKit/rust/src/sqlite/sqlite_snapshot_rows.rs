//! The inventory snapshot's rows of a table.

use super::*;

pub(super) fn sqlite_snapshot_rows(
    inner: &mut Inner,
    encryption_config: &EstateEncryptionConfig,
    table: &str,
    columns: &[(String, ColumnType)],
    snapshot: &mut InventorySnapshotBuilder,
    push: fn(&mut InventorySnapshotBuilder, StorageRow) -> InventorySnapshotResult<()>,
) -> InventorySnapshotResult<()> {
    let mut statement = inner
        .conn
        .prepare(&format!(
            "SELECT {} FROM {}",
            columns.iter().map(|(name, _)| format!("\"{name}\"")).collect::<Vec<_>>().join(", "),
            quote_identifier(table)
        ))
        .map_err(|error| InventorySnapshotError::from(map_sql_err(error, table)))?;
    let mut rows = statement
        .query([])
        .map_err(|error| InventorySnapshotError::from(map_sql_err(error, table)))?;
    while let Some(row) = rows
        .next()
        .map_err(|error| InventorySnapshotError::from(map_sql_err(error, table)))?
    {
        let mut values = BTreeMap::new();
        for (index, (name, column_type)) in columns.iter().enumerate() {
            let value_ref = row
                .get_ref(index)
                .map_err(|error| InventorySnapshotError::from(map_sql_err(error, table)))?;
            values.insert(
                name.clone(),
                read_value(value_ref, Some(*column_type), table, name).map_err(InventorySnapshotError::from)?,
            );
        }
        let values = decrypted_for_read(values, table, encryption_config, &AesGcmAeadProvider)
            .map_err(InventorySnapshotError::from)?;
        push(snapshot, StorageRow::new(values))?;
    }
    Ok(())
}
