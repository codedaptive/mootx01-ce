use super::*;

pub(super) fn create_current_storage_layout(conn: &Connection) -> StorageResult<()> {
    for ddl in [MIGRATIONS_TABLE, BLOB_TABLE, AUDIT_TABLE, AUDIT_INDEX, AUDIT_CHRONO_INDEX] {
        conn.execute_batch(ddl).map_err(|e| StorageError::BackendError {
            underlying: format!("ddl: {e}"),
        })?;
    }
    stamp_storage_layout(conn)
}
