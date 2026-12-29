use crate::error::{StorageError, StorageResult};
use crate::schema::SchemaDeclaration;
use std::cmp::Ordering;

pub(crate) fn require_declared_kit_version(schema: &SchemaDeclaration, stored: i32) -> StorageResult<()> {
    match stored.cmp(&schema.version) {
        Ordering::Equal => Ok(()),
        Ordering::Greater => Err(StorageError::SchemaMismatch { expected: schema.version, actual: stored }),
        Ordering::Less => Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: schema.kit_id.clone(),
            stored_version: stored,
            declared_version: schema.version,
        }),
    }
}
