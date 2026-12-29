use crate::mark_vacuum_pending::{declaration, TABLE};
use crate::VacuumPendingError;
use persistence_kit::{Storage, StoragePredicate};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::sync::Arc;

pub fn vacuum_if_pending(
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<bool, VacuumPendingError> {
    require_schema_upgrade_admission(admission).map_err(VacuumPendingError::NotAdmitted)?;
    let schema = declaration();
    if storage.current_schema_version_for(&schema.kit_id)? == 0 {
        return Ok(false);
    }
    storage.open_existing(&schema)?;
    if storage.row_store().count(TABLE, None)? == 0 {
        return Ok(false);
    }
    storage.perform_maintenance(None, None).map_err(VacuumPendingError::Maintenance)?;
    storage.row_store().delete(TABLE, &StoragePredicate::IsTrue)?;
    Ok(true)
}
