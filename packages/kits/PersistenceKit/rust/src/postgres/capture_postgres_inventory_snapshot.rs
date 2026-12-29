//! `capture_postgres_inventory_snapshot` and its raw byte lower bound.

use super::*;

pub(super) fn capture_postgres_inventory_snapshot(
    client: &mut Client,
    schema: Option<&SchemaDeclaration>,
    encryption_config: &EstateEncryptionConfig,
    limits: InventorySnapshotLimits,
) -> InventorySnapshotResult<InventorySnapshot> {
    let drawer_count = postgres_snapshot_row_count(client, INVENTORY_SNAPSHOT_DRAWERS_TABLE, limits)?;
    let node_count = postgres_snapshot_row_count(client, INVENTORY_SNAPSHOT_NODES_TABLE, limits)?;
    let mut snapshot = InventorySnapshotBuilder::new(limits, drawer_count, node_count)?;
    let drawer_columns = inventory_snapshot_columns(schema, INVENTORY_SNAPSHOT_DRAWERS_TABLE)?;
    let node_columns = inventory_snapshot_columns(schema, INVENTORY_SNAPSHOT_NODES_TABLE)?;
    // The lower-bound query reads only stored lengths. It does not reject an
    // exact-fit canonical row; uncertain expansions are checked exactly while
    // the bounded row stream below is decoded and retained.
    let drawer_preflight = postgres_snapshot_raw_lower_bound_bytes(
        client,
        INVENTORY_SNAPSHOT_DRAWERS_TABLE,
        &drawer_columns,
        encryption_config,
    )?;
    let node_preflight = postgres_snapshot_raw_lower_bound_bytes(
        client,
        INVENTORY_SNAPSHOT_NODES_TABLE,
        &node_columns,
        encryption_config,
    )?;
    if drawer_preflight
        .checked_add(node_preflight)
        .filter(|total| *total <= limits.max_serialized_bytes())
        .is_none()
    {
        return Err(InventorySnapshotError::ByteLimitExceeded {
            limit: limits.max_serialized_bytes(),
        });
    }
    postgres_snapshot_rows(
        client,
        encryption_config,
        INVENTORY_SNAPSHOT_DRAWERS_TABLE,
        &drawer_columns,
        &mut snapshot,
        InventorySnapshotBuilder::push_drawer,
    )?;
    postgres_snapshot_rows(
        client,
        encryption_config,
        INVENTORY_SNAPSHOT_NODES_TABLE,
        &node_columns,
        &mut snapshot,
        InventorySnapshotBuilder::push_node,
    )?;
    Ok(snapshot.finish())
}

fn postgres_snapshot_raw_lower_bound_bytes(
    client: &mut Client,
    table: &str,
    columns: &[(String, ColumnType)],
    encryption_config: &EstateEncryptionConfig,
) -> InventorySnapshotResult<usize> {
    let fields = columns.iter().map(|(name, column_type)| {
        let column = format!("\"{name}\"");
        let stored_bytes = match column_type {
            ColumnType::Text => format!("octet_length({column})"),
            ColumnType::Blob | ColumnType::Fingerprint => format!("octet_length({column})"),
            ColumnType::Json => format!("octet_length({column}::text)"),
            _ => "0".to_owned(),
        };
        if encryption_config.uses_row_crypto()
            && protected_cols_for_table(table).contains(&name.as_str())
        {
            // The shared AES-GCM envelope is plaintext plus nonce and tag.
            // This is a lower bound only; exact decoded bytes decide retention.
            format!("CASE WHEN {column} IS NULL THEN 0 ELSE GREATEST({stored_bytes} - 28, 0) END")
        } else {
            match column_type {
                ColumnType::Uuid => format!("CASE WHEN {column} IS NULL THEN 0 ELSE 38 END"),
                ColumnType::Float => format!("CASE WHEN {column} IS NULL THEN 0 ELSE 18 END"),
                ColumnType::Bool => format!("CASE WHEN {column} IS NULL THEN 0 ELSE 3 END"),
                ColumnType::Text | ColumnType::Blob | ColumnType::Json | ColumnType::Fingerprint => {
                    format!("COALESCE({stored_bytes}, 0)")
                }
                ColumnType::Bitmap | ColumnType::Int | ColumnType::Timestamp | ColumnType::Hlc => {
                    format!("CASE WHEN {column} IS NULL THEN 0 ELSE 1 END")
                }
            }
        }
    }).collect::<Vec<_>>().join(" + ");
    let query = format!("SELECT COALESCE(SUM(({fields})::bigint), 0)::bigint FROM {}", quote_identifier(table));
    let row = client
        .query_one(&query, &[])
        .map_err(|error| InventorySnapshotError::from(map_pg_err(error, table)))?;
    let total: i64 = row
        .try_get(0)
        .map_err(|error| InventorySnapshotError::from(map_pg_err(error, table)))?;
    usize::try_from(total).map_err(|_| InventorySnapshotError::from(StorageError::BackendError {
        underlying: format!("inventory snapshot raw lower bound for {table} is outside usize"),
    }))
}
