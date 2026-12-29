use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};

pub(crate) fn migrate_unrecorded_schema(
    storage: &dyn Storage,
    schema: &SchemaDeclaration,
    held_at: i32,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<(), SchemaMigrationError> {
    if storage.current_schema_version_for(&schema.kit_id)? == 0 {
        for table in &schema.tables {
            if storage.table_exists(&table.name)? {
                let held = SchemaDeclaration::new(&schema.kit_id, held_at, vec![]);
                migrate_schema(storage, &held, admission)?;
                break;
            }
        }
    }
    migrate_schema(storage, schema, admission)
}
