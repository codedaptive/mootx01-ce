use super::*;

impl SqliteStorage {
    pub fn open_atomically(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        schema.validate_table_names()?;
        self.transaction(IsolationLevel::ReadCommitted, &mut |_| {
            let stored = self.current_schema_version_for(&schema.kit_id)?;
            if stored > schema.version {
                return Err(StorageError::SchemaMismatch { expected: schema.version, actual: stored });
            }
            self.open(schema)
        })
    }
}
