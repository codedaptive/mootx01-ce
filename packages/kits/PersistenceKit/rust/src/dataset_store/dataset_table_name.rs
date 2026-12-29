//! `dataset_table_name`: the backing table name of a dataset.

use uuid::Uuid;

/// Derive the backing table name for a dataset UUID.
///
/// Pattern: `ds_` + UUID hex digits with hyphens stripped (lowercase). The
/// `ds_` prefix starts with a letter; all 32 hex digits are alphanumeric —
/// the whole name passes `validate_sql_identifier`, and every SQL site still quotes it.
pub fn dataset_table_name(id: Uuid) -> String {
    // `Uuid::as_simple()` formats as 32 lowercase hex digits with no hyphens.
    format!("ds_{}", id.as_simple())
}
