use crate::ConvergenceKitSchemaUpgrade;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{
    migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted,
};

pub fn upgrade_convergence_kit_schema(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<Vec<ConvergenceKitSchemaUpgrade>, SchemaMigrationError> {
    if admission.is_none() {
        return Err(SchemaMigrationError::NotAdmitted(SchemaUpgradeNotAdmitted));
    }
    let declaration = convergence_kit::fed_sync_schema_declaration();
    let stored = storage.current_schema_version_for(&declaration.kit_id)?;
    let reached = if stored == 0 || stored >= declaration.version {
        stored
    } else {
        migrate_schema(storage, &declaration, admission)?;
        declaration.version
    };
    Ok(vec![ConvergenceKitSchemaUpgrade {
        kit_id: declaration.kit_id,
        stored_version: stored,
        reached_version: reached,
    }])
}
