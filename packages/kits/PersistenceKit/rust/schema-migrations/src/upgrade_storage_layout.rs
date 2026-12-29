use crate::current_layout_report::current_layout_report;
use crate::layout_hop_target::LayoutHopTarget;
use crate::{
    require_schema_upgrade_admission, SchemaMigrationError, SchemaUpgradeAdmission, StorageLayoutUpgradeReport,
};
use persistence_kit::schema_migrations_seam::{schema_ladder_backend, SchemaLadderBackend};
use persistence_kit::{Storage, StorageError, StorageResult, STORAGE_LAYOUT_VERSION};

pub fn upgrade_storage_layout(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<StorageLayoutUpgradeReport, SchemaMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let base = storage.schema_ladder_base().ok_or_else(|| StorageError::FeatureGated {
        feature: "migrateSchema".to_string(),
    })?;
    Ok(match schema_ladder_backend(&base) {
        SchemaLadderBackend::Sqlite(sqlite) => bring_layout_current(sqlite)?,
        SchemaLadderBackend::Postgres(postgres) => bring_layout_current(postgres)?,
        SchemaLadderBackend::InMemory(_) => current_layout_report(),
    })
}

fn bring_layout_current<T: LayoutHopTarget>(target: &T) -> StorageResult<StorageLayoutUpgradeReport> {
    let stored = target.stored_layout_version()?;
    if stored >= STORAGE_LAYOUT_VERSION {
        return Ok(current_layout_report());
    }
    target.run_layout_hop(stored)
}
