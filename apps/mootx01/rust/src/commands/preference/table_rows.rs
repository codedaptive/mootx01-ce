//! commands/preference/table_rows.rs — the preferences-table row a key names, and one row's
//! value in the open estate (shared by `validate` and `apply`).

use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::PREFERENCE_TABLE_KEYS;

/// The table row `key` names, with its values, or `None`.
pub(super) fn table_key(key: &str) -> Option<(EstatePreferenceRow, &'static [&'static str])> {
    PREFERENCE_TABLE_KEYS.iter().copied().find(|(row, _)| row.as_str() == key)
}

/// One preferences-table row of the open estate, `None` when unset.
pub(super) fn table_value(coordinator: &EstateCoordinator, handle: &EstateHandle, row: EstatePreferenceRow) -> Result<Option<String>, String> {
    coordinator.preference_table(handle).map_err(|e| format!("could not read '{}': {e:?}", row.as_str()))?
        .value(row).map_err(|e| format!("could not read '{}': {e:?}", row.as_str()))
}
