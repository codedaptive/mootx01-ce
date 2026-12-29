//! `row_predicate`: the predicate for one logical vector row.

use super::*;

/// The `vectors` row at one logical position, every generation.
pub(super) fn row_predicate(item_id: &str, vector_index: u32, model_id: &str) -> StoragePredicate {
    StoragePredicate::all(vec![
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(item_id.to_string())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(vector_index as i64)),
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(model_id.to_string())),
    ])
}
