//! `span_rows_predicate`: the serving-generation span rows of one item under one model.

use super::*;

/// The serving-generation span rows of one item under one model.
pub(super) fn span_rows_predicate(item_id: &str, model_id: &str, generation: i64) -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("vectors", "item_id"),
            TypedValue::Text(item_id.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("vectors", "model_id"),
            TypedValue::Text(model_id.to_string()),
        ),
        StoragePredicate::Eq(Column::new("vectors", "kind"), TypedValue::Int(VectorKind::Int8.raw())),
        StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(generation)),
    ])
}
