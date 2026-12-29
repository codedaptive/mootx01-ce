// word_class_table/bundled_table_version.rs — bundled_table_version, the bundled table's version.

use super::{WordClassTable, BUNDLED_TABLE_JSON};

/// Returns the bundled table's version, or an empty string if its bytes cannot decode.
pub fn bundled_table_version() -> String {
    serde_json::from_slice::<WordClassTable>(BUNDLED_TABLE_JSON)
        .map(|table| table.table_version)
        .unwrap_or_default()
}
