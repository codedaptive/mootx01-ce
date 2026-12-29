use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::collections::BTreeMap;
use std::path::Path;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};

use super::PreferenceTableMigrationError;

pub fn moved_values(
    settings_dir: &Path,
    table: &EstatePreferenceTable,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<BTreeMap<EstatePreferenceRow, String>, PreferenceTableMigrationError> {
    require_schema_upgrade_admission(admission).map_err(PreferenceTableMigrationError::NotAdmitted)?;
    table.require_current_format()?;
    read_values(settings_dir)
}

pub(super) fn read_values(settings_dir: &Path) -> Result<BTreeMap<EstatePreferenceRow, String>, PreferenceTableMigrationError> {
    let bytes = match std::fs::read(settings_dir.join("config.json")) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(_) => return Err(PreferenceTableMigrationError::Unreadable),
    };
    if !fact_extraction_kit::json_is_well_formed(&bytes) {
        return Err(PreferenceTableMigrationError::NotAnObject);
    }
    let root: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| PreferenceTableMigrationError::NotAnObject)?;
    if fact_extraction_kit::json_has_duplicate_keys(&bytes) {
        return Err(PreferenceTableMigrationError::RepeatsAKey);
    }
    let root = root.as_object().ok_or(PreferenceTableMigrationError::NotAnObject)?;
    let mut values = BTreeMap::new();
    for (row, section, key) in EstatePreferenceRow::MOVED_FROM_SETTINGS {
        let Some(raw_section) = root.get(section) else { continue };
        let section_object = raw_section
            .as_object()
            .ok_or_else(|| PreferenceTableMigrationError::SectionNotAnObject(section.to_string()))?;
        let Some(raw) = section_object.get(key) else { continue };
        let text = raw.as_str().ok_or_else(|| PreferenceTableMigrationError::NotAString(row.as_str().to_string()))?;
        values.insert(row, text.to_string());
    }
    Ok(values)
}
