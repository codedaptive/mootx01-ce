use super::*;
use crate::storage_layout::{STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION};

pub fn stamp_storage_layout(conn: &Connection) -> StorageResult<()> {
    if sqlite_ledger_row_version(conn, STORAGE_LAYOUT_KIT_ID)?.unwrap_or(0) >= STORAGE_LAYOUT_VERSION {
        return Ok(());
    }
    record_ledger_version(conn, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION)
}
