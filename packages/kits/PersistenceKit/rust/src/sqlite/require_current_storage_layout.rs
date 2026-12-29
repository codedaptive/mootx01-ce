use super::*;
use crate::storage_layout::{storage_layout_refusal, STORAGE_LAYOUT_VERSION};

pub(super) fn require_current_storage_layout(conn: &Connection) -> StorageResult<()> {
    let layout = storage_layout_version(conn)?;
    if layout < STORAGE_LAYOUT_VERSION {
        return Err(storage_layout_refusal(layout));
    }
    Ok(())
}
