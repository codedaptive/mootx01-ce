use genius_locus_kit::hydration::historical_migration_schema;
use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};

pub(crate) fn record_historical_composite(
    storage: &dyn Storage,
    frozen: SchemaDeclaration,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<(), SchemaMigrationError> {
    let composite = historical_migration_schema(frozen);
    if storage.current_schema_version_for(&composite.kit_id)? < composite.version {
        migrate_schema(storage, &composite, admission)?;
    }
    Ok(())
}
