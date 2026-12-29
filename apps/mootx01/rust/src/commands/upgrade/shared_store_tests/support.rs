//! Fixtures shared by the tests in `shared_store_tests`.

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use std::sync::Arc;

pub(super) const FILED_AT: i64 = 1_700_000_000;

/// The `model_id` of every row in the `vectors` table, in storage order.
pub(super) fn surviving_model_ids(storage: &Arc<dyn Storage>) -> Vec<String> {
    storage
        .row_store()
        .query_projected("vectors", &["model_id"], Some(&StoragePredicate::IsTrue), &[], None, None)
        .expect("query vectors")
        .iter()
        .filter_map(|row| match row.get("model_id") {
            Some(TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect()
}
