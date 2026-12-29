//! `all_table_counts`: every user table's row count.

use std::path::Path;

use super::ee_all_table_counts;
use crate::StorageResult;

/// Every user table (name → TOTAL row count), enumerated from `sqlite_master`.
pub fn all_table_counts(
    path: &Path,
    key: Option<&[u8]>,
) -> StorageResult<std::collections::BTreeMap<String, i64>> {
    ee_all_table_counts(path, key).map_err(crate::encryption::estate_encryption_error)
}
