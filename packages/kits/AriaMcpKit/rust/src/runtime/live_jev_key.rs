use std::sync::Arc;

use super::FactChainPreferences;

/// The Jev key in force in `table`, read at each call: `None` when the switch
/// is off, unset or names nothing, when no key is set, or when the table
/// cannot be read, so a failure to read keeps text on the device. The Jev
/// judge reads it before each request.
pub fn live_jev_key(
    table: genius_locus_kit::estate_preference_table::EstatePreferenceTable,
) -> fact_extraction_kit_providers::JevKeySource {
    Arc::new(move || FactChainPreferences::read(&table).ok().and_then(|preferences| preferences.jev_key().ok().flatten()))
}
