//! Raw storage reads the non-reissue tests assert on: the registry row and an item's generations.

use super::*;

/// The `vector_generations` registry row for `model_id`, read from storage, as
/// `(serving_generation, shadow_generation, shadow_state)`. A NULL column reads
/// as `None`; `None` overall when no registry row exists.
pub(super) fn registry_row(
    storage: &Arc<dyn Storage>,
    model_id: &str,
) -> Option<(i64, Option<i64>, Option<String>)> {
    let predicate = StoragePredicate::Eq(
        Column::new("vector_generations", "model_id"),
        TypedValue::Text(model_id.to_string()),
    );
    let rows = storage
        .row_store()
        .query("vector_generations", Some(&predicate), &[], None, None)
        .expect("query vector_generations table");
    let row = rows.first()?;
    let serving = match row.get("serving_generation") {
        Some(TypedValue::Int(g)) => *g,
        _ => return None,
    };
    let shadow = match row.get("shadow_generation") {
        Some(TypedValue::Int(g)) => Some(*g),
        _ => None,
    };
    let state = match row.get("shadow_state") {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    };
    Some((serving, shadow, state))
}

/// The sorted generation of every `vectors` row for (`model_id`, `item_id`),
/// read straight from the table, bypassing the serving-generation filter.
pub(super) fn raw_generations_for_item(storage: &Arc<dyn Storage>, model_id: &str, item_id: &str) -> Vec<i64> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("vectors", "model_id"),
            TypedValue::Text(model_id.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("vectors", "item_id"),
            TypedValue::Text(item_id.to_string()),
        ),
    ]);
    let rows = storage
        .row_store()
        .query("vectors", Some(&predicate), &[], None, None)
        .expect("query vectors table");
    let mut gens: Vec<i64> = rows
        .iter()
        .filter_map(|row| match row.get("generation") {
            Some(TypedValue::Int(g)) => Some(*g),
            _ => None,
        })
        .collect();
    gens.sort_unstable();
    gens
}
