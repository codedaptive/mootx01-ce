use crate::error::{StorageError, StorageResult};
use crate::schema::SchemaDeclaration;

pub fn refuse_kit_version_conflict(
    schema: &SchemaDeclaration,
    stored: Option<i32>,
    declared_table_exists: impl FnOnce() -> StorageResult<bool>,
) -> StorageResult<()> {
    match stored {
        Some(actual) if actual > schema.version => {
            Err(StorageError::SchemaMismatch { expected: schema.version, actual })
        }
        None if declared_table_exists()? => Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: schema.kit_id.clone(),
            stored_version: 0,
            declared_version: schema.version,
        }),
        _ => Ok(()),
    }
}
