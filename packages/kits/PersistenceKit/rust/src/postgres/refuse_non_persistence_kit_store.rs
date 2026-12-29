use super::*;

pub fn refuse_non_persistence_kit_store(client: &mut Client) -> StorageResult<bool> {
    if has_no_tables(client)? {
        return Ok(false);
    }
    if estate_base_table_exists(client, "_storagekit_meta")?
        || estate_base_table_exists(client, "_storagekit_audit")?
    {
        return Ok(true);
    }
    Err(StorageError::NotAPersistenceKitStore { location: format!("schema {ESTATE_SCHEMA_NAME}") })
}
