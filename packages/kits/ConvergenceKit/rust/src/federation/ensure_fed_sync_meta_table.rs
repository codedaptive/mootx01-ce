use super::*;

pub(super) fn ensure_fed_sync_meta_table(storage: &dyn Storage) -> StorageResult<()> {
    storage.open(&fed_sync_schema_declaration())
}
