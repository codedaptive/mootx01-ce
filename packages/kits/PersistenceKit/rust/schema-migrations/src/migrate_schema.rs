mod impl_ladder_for_sqlite_schema_write;

use crate::estate::Estate;
use crate::ladder::Ladder;
use crate::{require_schema_upgrade_admission, SchemaMigrationError, SchemaUpgradeAdmission};
use persistence_kit::schema_migrations_seam::{
    inmemory_run_admitted_ladder, schema_ladder_backend, PostgresSchemaWrite, SchemaLadderBackend,
    SqliteSchemaWrite,
};
use persistence_kit::{SchemaDeclaration, Storage, StorageError};

pub fn migrate_schema(
    storage: &dyn Storage,
    schema: &SchemaDeclaration,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<(), SchemaMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let base = storage.schema_ladder_base().ok_or_else(|| StorageError::FeatureGated {
        feature: "migrateSchema".to_string(),
    })?;
    match schema_ladder_backend(&base) {
        SchemaLadderBackend::Sqlite(sqlite) => {
            SqliteSchemaWrite::run_ladder(sqlite, schema, |turn| turn.migrate(schema))?
        }
        SchemaLadderBackend::Postgres(postgres) => {
            PostgresSchemaWrite::run_ladder(postgres, schema, |turn| Estate::Kit(turn).migrate(schema))?
        }
        SchemaLadderBackend::InMemory(memory) => inmemory_run_admitted_ladder(memory, schema)?,
    }
    Ok(())
}
