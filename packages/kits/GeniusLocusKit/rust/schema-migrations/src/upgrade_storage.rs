use crate::{admit_migration_chain, require_schema_upgrade_admission, AdmittedEstate, MigrationChainError};
use persistence_kit::Storage;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::sync::Arc;

pub fn upgrade_storage(
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<AdmittedEstate, MigrationChainError> {
    require_schema_upgrade_admission(admission)?;
    let admission = admit_migration_chain(storage.as_ref(), true)?;
    Ok(AdmittedEstate { admission })
}
