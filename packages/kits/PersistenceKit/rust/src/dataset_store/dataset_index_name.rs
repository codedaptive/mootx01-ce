//! `dataset_index_name`: the name of a secondary index on a dataset column.

use uuid::Uuid;

/// Derive the index name for a secondary index on a dataset column.
///
/// Pattern: `dsi_<uuid-no-hyphens>_<column>`. Both parts are alphanumeric/
/// underscore — valid SQL identifier without quoting. The column name MUST
/// already be validated before calling this.
pub fn dataset_index_name(id: Uuid, column: &str) -> String {
    format!("dsi_{}_{}", id.as_simple(), column)
}
