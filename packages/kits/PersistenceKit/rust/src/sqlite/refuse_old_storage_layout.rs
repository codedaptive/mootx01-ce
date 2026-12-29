use super::*;

pub(super) fn refuse_old_storage_layout(conn: &Connection, config: &EstateConfiguration) -> StorageResult<()> {
    if !refuse_non_persistence_kit_store(conn, config)? {
        return Ok(());
    }
    require_current_storage_layout(conn)
}
