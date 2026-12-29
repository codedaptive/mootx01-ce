use persistence_kit::{PostgresStorage, SchemaDeclaration, SqliteStorage, StorageError, StorageResult};
use persistence_kit_schema_migrations::{migrate_schema, mint_schema_upgrade_admission, SchemaMigrationError};

fn storage_error(error: SchemaMigrationError) -> StorageError {
    match error {
        SchemaMigrationError::Storage(error) => error,
        SchemaMigrationError::NotAdmitted(error) => panic!("minted admission refused: {error}"),
    }
}

pub(crate) fn sqlite(storage: &SqliteStorage, schema: &SchemaDeclaration) -> StorageResult<()> {
    migrate_schema(storage, schema, Some(&mint_schema_upgrade_admission())).map_err(storage_error)
}

pub(crate) fn pg(storage: &PostgresStorage, schema: &SchemaDeclaration) -> StorageResult<()> {
    migrate_schema(storage, schema, Some(&mint_schema_upgrade_admission())).map_err(storage_error)
}
