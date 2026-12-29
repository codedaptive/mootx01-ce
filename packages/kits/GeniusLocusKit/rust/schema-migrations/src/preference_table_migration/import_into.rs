use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::collections::BTreeMap;
use super::PreferenceTableMigrationError;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};

pub fn import_into(
    table: &EstatePreferenceTable,
    admission: Option<&SchemaUpgradeAdmission>,
    values: &BTreeMap<EstatePreferenceRow, String>,
    now_ms: i64,
) -> Result<Vec<EstatePreferenceRow>, PreferenceTableMigrationError> {
    require_schema_upgrade_admission(admission).map_err(PreferenceTableMigrationError::NotAdmitted)?;
    table.require_current_format()?;
    copy_missing(table, values, now_ms)
}

pub(super) fn copy_missing(
    table: &EstatePreferenceTable,
    values: &BTreeMap<EstatePreferenceRow, String>,
    now_ms: i64,
) -> Result<Vec<EstatePreferenceRow>, PreferenceTableMigrationError> {
    if table.settings_imported()? {
        return Ok(Vec::new());
    }
    let held = table.values()?;
    let copied: Vec<EstatePreferenceRow> = EstatePreferenceRow::MOVED_FROM_SETTINGS
        .iter()
        .map(|(row, _, _)| *row)
        .filter(|row| values.contains_key(row) && !held.contains_key(row))
        .collect();
    let mut rows: Vec<_> = copied.iter().map(|row| (row.as_str().to_owned(), values[row].clone())).collect();
    rows.push((EstatePreferenceTable::SETTINGS_IMPORTED_KEY.into(), "1".into()));
    table.write(&rows, now_ms)?;
    Ok(copied)
}
