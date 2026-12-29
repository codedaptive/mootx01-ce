use std::path::Path;

use genius_locus_kit::estate_database_classifier::sqlite_file;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{continue_estate_upgrade, maintenance_registry, StepCause};

pub(crate) fn matrix_records_upgrade_in(
    estate: &Path,
    admission: &SchemaUpgradeAdmission,
    now_ms: i64,
) -> Result<Vec<String>, StepCause> {
    let new_database = sqlite_file(estate).map_err(|e| {
        StepCause::owner_display(e)
            .context("GeniusLocusKit estate_database_classifier::sqlite_file: estate database classification")
    })?;
    let grant_unreadable_ids = match new_database {
        Some(_) => Vec::new(),
        None => continue_estate_upgrade(estate, admission, now_ms)?,
    };
    drop(maintenance_registry(&estate.display().to_string(), now_ms)?);
    Ok(grant_unreadable_ids)
}
