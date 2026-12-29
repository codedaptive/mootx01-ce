use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::path::Path;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};

use super::import_into::copy_missing;
use super::moved_values::read_values;
use super::{PreferenceTableMigrationError, PreferenceTableMigrationReport};

pub fn run(
    settings_dir: &Path,
    table: &EstatePreferenceTable,
    admission: Option<&SchemaUpgradeAdmission>,
    now_ms: i64,
    may_remove_from_settings: &mut dyn FnMut() -> bool,
) -> Result<PreferenceTableMigrationReport, PreferenceTableMigrationError> {
    require_schema_upgrade_admission(admission).map_err(PreferenceTableMigrationError::NotAdmitted)?;
    table.require_current_format()?;
    let values = read_values(settings_dir)?;
    let copied = copy_missing(table, &values, now_ms)?;
    let found: Vec<EstatePreferenceRow> = EstatePreferenceRow::MOVED_FROM_SETTINGS
        .iter()
        .map(|(row, _, _)| *row)
        .filter(|row| values.contains_key(row))
        .collect();
    if found.is_empty() {
        return Ok(PreferenceTableMigrationReport { copied, ..Default::default() });
    }
    if !may_remove_from_settings() {
        return Ok(PreferenceTableMigrationReport { found, copied, removed_from_settings: false });
    }
    let mut by_section: Vec<(&str, Vec<&str>)> = Vec::new();
    for (row, section, key) in EstatePreferenceRow::MOVED_FROM_SETTINGS {
        if !values.contains_key(&row) {
            continue;
        }
        match by_section.iter_mut().find(|(name, _)| *name == section) {
            Some((_, keys)) => keys.push(key),
            None => by_section.push((section, vec![key])),
        }
    }
    for (section, keys) in by_section {
        moot_product_identity::settings::remove_values(settings_dir, section, &keys)
            .map_err(PreferenceTableMigrationError::Unwritten)?;
    }
    Ok(PreferenceTableMigrationReport { found, copied, removed_from_settings: true })
}
