use super::*;
use crate::storage_layout::{STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION};

pub(super) fn stamp_storage_layout(client: &mut Client) -> StorageResult<()> {
    record_kit_version(client, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION)
}
