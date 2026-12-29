use super::*;
use crate::storage_layout::{storage_layout_refusal, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION};

pub(super) fn require_current_storage_layout(client: &mut Client) -> StorageResult<()> {
    let layout = read_meta_version_if_present(client, &format!("schema_version:{STORAGE_LAYOUT_KIT_ID}"))?;
    if layout < STORAGE_LAYOUT_VERSION {
        return Err(storage_layout_refusal(layout));
    }
    Ok(())
}
