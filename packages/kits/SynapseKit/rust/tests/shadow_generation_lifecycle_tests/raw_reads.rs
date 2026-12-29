//! Raw storage reads the lifecycle tests assert on: generation counts, the registry, graph rows.

use super::*;

/// Query the vectors table for one model and return:
///   - the number of DISTINCT generation values present on disk
///   - the total row count across all generations
///
/// Bypasses VectorStore's serving-generation filter so the counts reflect the
/// physical table state, not what would be served to queries.
pub(super) fn raw_generation_stats(storage: &Arc<dyn Storage>, model_id: &str) -> (usize, usize) {
    let predicate = StoragePredicate::Eq(
        Column::new("vectors", "model_id"),
        TypedValue::Text(model_id.to_string()),
    );
    let rows = storage
        .row_store()
        .query("vectors", Some(&predicate), &[], None, None)
        .expect("query vectors table");
    let total = rows.len();
    let mut gens = std::collections::HashSet::new();
    for row in &rows {
        if let Some(TypedValue::Int(g)) = row.get("generation") {
            gens.insert(*g);
        }
    }
    (gens.len(), total)
}

/// Problems with a float result set, measured against the post-publish serving
/// set: both `new-*` rows returned, no `old-*` row returned, and every match
/// reporting generation 1. An empty vector means the result set is correct.
/// Problems are collected rather than asserted one at a time so that a single
/// run reports every violated condition.
pub(super) fn serving_set_problems(label: &str, results: &[VectorMatch]) -> Vec<String> {
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();
    let gens: Vec<i64> = results.iter().map(|r| r.generation).collect();
    let mut problems = Vec::new();
    if !(ids.contains(&"new-0") && ids.contains(&"new-1")) {
        problems.push(format!(
            "{label}: new-0 and new-1 (serving generation 1) must be returned. \
             ids={ids:?} generations={gens:?}"
        ));
    }
    if ids.iter().any(|id| id.starts_with("old-")) {
        problems.push(format!(
            "{label}: pre-publish old-* rows (generation 0) returned after publish + reopen. \
             ids={ids:?} generations={gens:?}"
        ));
    }
    if gens.iter().any(|&g| g != 1) {
        problems.push(format!(
            "{label}: every VectorMatch.generation must be 1 (the serving generation). \
             ids={ids:?} generations={gens:?}"
        ));
    }
    problems
}

/// The generation a result set reports for `item_id`, or `None` when the item
/// is not in the result set.
pub(super) fn served_generation(results: &[VectorMatch], item_id: &str) -> Option<i64> {
    results
        .iter()
        .find(|r| r.item_id == item_id)
        .map(|r| r.generation)
}

/// The generation of every `vectors` row for (`model_id`, `item_id`), sorted.
/// Queries the table directly, bypassing the store's serving-generation
/// predicate, so the check observes the generation each row was written at.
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

/// The `vector_generations` registry row for `model_id`, read from storage, as
/// `(shadow_generation, shadow_state)`. `None` when no registry row exists.
pub(super) fn registry_shadow(storage: &Arc<dyn Storage>, model_id: &str) -> Option<(i64, String)> {
    let predicate = StoragePredicate::Eq(
        Column::new("vector_generations", "model_id"),
        TypedValue::Text(model_id.to_string()),
    );
    let rows = storage
        .row_store()
        .query("vector_generations", Some(&predicate), &[], None, None)
        .expect("query vector_generations table");
    let row = rows.first()?;
    match (row.get("shadow_generation"), row.get("shadow_state")) {
        (Some(TypedValue::Int(sg)), Some(TypedValue::Text(state))) => Some((*sg, state.clone())),
        _ => None,
    }
}

/// The sorted generations of every `hnsw_graph` row for `model_id`, read
/// straight from the table.
pub(super) fn raw_hnsw_graph_generations(storage: &Arc<dyn Storage>, model_id: &str) -> Vec<i64> {
    let predicate = StoragePredicate::Eq(
        Column::new("hnsw_graph", "model_id"),
        TypedValue::Text(model_id.to_string()),
    );
    let rows = storage
        .row_store()
        .query("hnsw_graph", Some(&predicate), &[], None, None)
        .expect("query hnsw_graph table");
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
