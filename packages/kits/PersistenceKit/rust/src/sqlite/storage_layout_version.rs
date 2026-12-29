use super::*;
use crate::storage_layout::STORAGE_LAYOUT_KIT_ID;

pub fn storage_layout_version(conn: &Connection) -> StorageResult<i32> {
    if !main_base_table_exists(conn, "_storagekit_migrations")? {
        return Ok(0);
    }
    Ok(sqlite_ledger_row_version(conn, STORAGE_LAYOUT_KIT_ID)?.unwrap_or(0))
}
