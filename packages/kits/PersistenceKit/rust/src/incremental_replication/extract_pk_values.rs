//! Primary-key helper: pull the declared primary-key columns out of a row's values.

use crate::types::TypedValue;
use std::collections::BTreeMap;

/// Pull the declared primary-key columns out of a row's values.
///
/// Returns `None` when any declared PK column is absent — the caller must treat
/// that as a failure rather than reconciling on a partial key, since a partial
/// key cannot distinguish two rows and would license deleting the wrong one.
pub(super) fn extract_pk_values(
    values: &BTreeMap<String, TypedValue>,
    columns: &[String],
) -> Option<BTreeMap<String, TypedValue>> {
    let mut out: BTreeMap<String, TypedValue> = BTreeMap::new();
    for col in columns {
        out.insert(col.clone(), values.get(col)?.clone());
    }
    Some(out)
}
