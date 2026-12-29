//! The inventory snapshot's lower bound on raw bytes.

use super::*;

pub(super) fn sqlite_snapshot_raw_lower_bound_bytes(
    connection: &Connection,
    table: &str,
    columns: &[(String, ColumnType)],
    encryption_config: &EstateEncryptionConfig,
) -> InventorySnapshotResult<usize> {
    let fields = columns.iter().map(|(name, column_type)| {
        let column = format!("\"{name}\"");
        let stored_bytes = format!("length(CAST({column} AS BLOB))");
        let storage_class = format!("typeof({column})");
        if encryption_config.uses_row_crypto()
            && protected_cols_for_table(table).contains(&name.as_str())
        {
            // AES-GCM envelopes are plaintext plus a fixed 12-byte nonce and
            // 16-byte tag. Subtracting 28 is a lower bound, never a final
            // decision, and keeps exact-fit encrypted rows eligible.
            format!(
                "CASE WHEN {column} IS NULL THEN 0 WHEN typeof({column}) = 'blob' THEN MAX({stored_bytes} - 28, 0) ELSE {stored_bytes} END"
            )
        } else {
            match column_type {
                // A declared SQLite type is advisory. These expressions are
                // typeof-aware so a corrupt TEXT/BLOB in a fixed-width column
                // is bounded before ValueRef can expose its full body.
                ColumnType::Uuid => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN {stored_bytes} + 2 WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
                // Canonical SQLite writes use the 24-byte millisecond UTC
                // ISO-8601 shape, while the smallest canonical snapshot form
                // is `s:0` (3 bytes). The 21-byte adjustment is the only
                // fixed representation allowance; longer corrupt text still
                // contributes enough raw bytes to block body acquisition.
                ColumnType::Timestamp => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN {stored_bytes} + 2 WHEN 'real' THEN 18 WHEN 'text' THEN MAX({stored_bytes} - 21, 0) ELSE {stored_bytes} END"
                ),
                ColumnType::Float => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN {stored_bytes} + 2 WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
                ColumnType::Bool => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN 3 WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
                ColumnType::Bitmap => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN {stored_bytes} + 2 WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
                ColumnType::Int => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN {stored_bytes} + 2 WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
                ColumnType::Hlc => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN CASE WHEN {column} < -8446744073709551616 THEN 21 WHEN {column} < 0 THEN 22 ELSE {stored_bytes} + 2 END WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
                // Variable declared types preserve a textual/blob body's raw
                // bytes or expand it on canonical encoding; raw is therefore
                // a safe acquisition lower bound. Wrong numeric classes are
                // decoded as their native TypedValue variants.
                ColumnType::Text | ColumnType::Blob | ColumnType::Json | ColumnType::Fingerprint => format!(
                    "CASE {storage_class} WHEN 'null' THEN 0 WHEN 'integer' THEN {stored_bytes} + 2 WHEN 'real' THEN 18 ELSE {stored_bytes} END"
                ),
            }
        }
    }).collect::<Vec<_>>().join(" + ");
    let query = format!("SELECT COALESCE(SUM({fields}), 0) FROM {}", quote_identifier(table));
    let total: i64 = connection
        .query_row(&query, [], |row| row.get(0))
        .map_err(|error| InventorySnapshotError::from(map_sql_err(error, table)))?;
    usize::try_from(total).map_err(|_| InventorySnapshotError::from(StorageError::BackendError {
        underlying: format!("inventory snapshot raw lower bound for {table} is outside usize"),
    }))
}
