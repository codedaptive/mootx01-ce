use genius_locus_kit::estate_format::EstateFormatStore;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use persistence_kit::Storage;

use genius_locus_kit::estate_preference_table::{EstatePreferenceTable, EstateSettingKeys};

use super::ManifestPreferenceFoldReport;

use crate::PreferenceTableMigrationError;

pub fn run(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
    table: &EstatePreferenceTable,
    now_ms: i64,
) -> Result<ManifestPreferenceFoldReport, PreferenceTableMigrationError> {
    require_schema_upgrade_admission(admission).map_err(PreferenceTableMigrationError::NotAdmitted)?;
    EstateFormatStore::require_current_on(storage)?;
    let held = locus_kit::manifest_rows::values(storage, &EstateSettingKeys::contains)
        .map_err(|e| PreferenceTableMigrationError::Storage(format!("estate manifest read failed: {e}")))?;
    if held.is_empty() {
        return Ok(ManifestPreferenceFoldReport::default());
    }
    let found: Vec<String> = held.keys().cloned().collect();
    let fact_extraction = format!("{}{}", EstateSettingKeys::FEATURE_PREFERENCE_PREFIX, genius_locus_kit::derivations::FactDerivationAdapter::TASK_ID);
    let mut to_copy: Vec<(String, String)> = Vec::new();
    for (key, value) in &held {
        if *key == fact_extraction {
            continue;
        }
        let present = table.holds_row(key).map_err(|e| PreferenceTableMigrationError::Storage(format!("preference table read failed: {e}")))?;
        if !present {
            to_copy.push((key.clone(), value.clone()));
        }
    }
    if !to_copy.is_empty() {
        table.write(&to_copy, now_ms).map_err(|e| PreferenceTableMigrationError::Storage(format!("preference table write failed: {e}")))?;
    }
    locus_kit::manifest_rows::remove(storage, &found).map_err(|e| PreferenceTableMigrationError::Storage(format!("estate manifest removal failed: {e}")))?;
    Ok(ManifestPreferenceFoldReport { found, copied: to_copy.into_iter().map(|(key, _)| key).collect() })
}
