use crate::SynapseKitDeclarationUpgrade;
use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};

pub(crate) fn upgrade_declaration(
    storage: &dyn Storage,
    schema: &SchemaDeclaration,
    admission: &SchemaUpgradeAdmission,
) -> Result<SynapseKitDeclarationUpgrade, SchemaMigrationError> {
    let stored = storage.current_schema_version_for(&schema.kit_id)?;
    let unchanged = SynapseKitDeclarationUpgrade {
        kit_id: schema.kit_id.clone(),
        stored_version: stored,
        reached_version: stored,
    };
    if stored == schema.version {
        return Ok(unchanged);
    }
    if stored == 0 && !any_declared_table_exists(storage, schema)? {
        return Ok(unchanged);
    }
    migrate_schema(storage, schema, Some(admission))?;
    Ok(SynapseKitDeclarationUpgrade {
        reached_version: storage.current_schema_version_for(&schema.kit_id)?,
        ..unchanged
    })
}

fn any_declared_table_exists(storage: &dyn Storage, schema: &SchemaDeclaration) -> Result<bool, SchemaMigrationError> {
    for table in &schema.tables {
        if storage.table_exists(&table.name)? {
            return Ok(true);
        }
    }
    Ok(false)
}
