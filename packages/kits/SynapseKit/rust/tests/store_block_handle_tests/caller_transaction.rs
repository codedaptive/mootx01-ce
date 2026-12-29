// codechi:test rit
//! add_payloads into a caller's transaction routes by generation and rolls back.

use super::*;

fn float_input(item: &str, model: &str, floats: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput { payload: VectorPayload::from_f32(floats), ..input(item, model) }
}

/// The `generation` of each `vectors` row for `item_id`, read through `rows`.
fn generations(item_id: &str, rows: &Arc<dyn RowStore>) -> Vec<i64> {
    let predicate = StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(item_id.to_string()));
    rows.query("vectors", Some(&predicate), &[], None, None)
        .unwrap()
        .iter()
        .filter_map(|r| match r.get("generation") {
            Some(TypedValue::Int(g)) => Some(*g),
            _ => None,
        })
        .collect()
}

/// Serving rows for model-s and model-b at generation 0, then a building
/// shadow (generation 1) for model-b. Returns (base, wrapped) as `storages`.
fn seed_serving_and_shadow() -> (Arc<dyn Storage>, Arc<dyn Storage>) {
    let (base, wrapped) = storages();
    let seeder = VectorStore::new(wrapped.clone(), None);
    seeder.add_payloads(&[input("s0", "model-s"), input("b0", "model-b")]).unwrap();
    let shadow = seeder.begin_shadow_generation(&["model-b"]).unwrap();
    assert_eq!(shadow["model-b"], 1, "seed: model-b's first shadow must be generation 1");
    (base, wrapped)
}

/// `add_payloads_into` given a caller's open transaction writes every row
/// through that transaction's row store and routes each row by its model's
/// registry state, read while the block is open. A model with no shadow lands
/// at serving generation 0; a model with a building shadow lands at the shadow
/// generation 1. Both rows are visible inside the block and committed after
/// it, and the shadow row is not served before publish. The store is fresh,
/// so its generation caches are cold and the routing comes from the registry,
/// not from this process's own begin.
#[test]
fn add_payloads_into_caller_transaction_routes_by_generation() {
    let (base, wrapped) = seed_serving_and_shadow();
    let store = VectorStore::new(wrapped.clone(), None);
    let batch = [float_input("s1", "model-s", &[0.3, 0.2, 0.1]), float_input("b1", "model-b", &[0.3, 0.2, 0.1])];

    let mut serving_in_block = Vec::new();
    let mut shadow_in_block = Vec::new();
    with_transaction(
        wrapped.as_ref(),
        IsolationLevel::Serializable,
        |txn| {
            let rows = txn.row_store();
            store.add_payloads_into(&batch, &rows).map_err(|e| format!("{e:?}"))?;
            serving_in_block = generations("s1", &rows);
            shadow_in_block = generations("b1", &rows);
            Ok::<(), String>(())
        },
        |e| e.to_string(),
    )
    .unwrap();
    assert_eq!(serving_in_block, vec![0], "inside the block, model-s's row must be at serving generation 0");
    assert_eq!(shadow_in_block, vec![1], "inside the block, model-b's row must be at shadow generation 1");

    assert_eq!(generations("s1", &base.row_store()), vec![0], "committed model-s row must be at generation 0");
    assert_eq!(generations("b1", &base.row_store()), vec![1], "committed model-b row must be at generation 1");

    let served = store.find_nearest_float(&[0.3, 0.2, 0.1], "model-s", 10, FloatMetric::Cosine).unwrap();
    let mut served_ids: Vec<&str> = served.iter().map(|m| m.item_id.as_str()).collect();
    served_ids.sort();
    assert_eq!(served_ids, vec!["s0", "s1"], "model-s must serve s0 and the new s1");
    let unpublished = store.find_nearest_float(&[0.3, 0.2, 0.1], "model-b", 10, FloatMetric::Cosine).unwrap();
    let unpublished_ids: Vec<&str> = unpublished.iter().map(|m| m.item_id.as_str()).collect();
    assert_eq!(unpublished_ids, vec!["b0"], "before publish, model-b must serve only b0");
}

/// When the caller's block fails after `add_payloads_into`, the transaction
/// rolls back and neither the serving row nor the shadow row is in the table.
/// The rows were written through the block's handle, so they share its fate.
#[test]
fn add_payloads_into_caller_transaction_rolls_back() {
    let (base, wrapped) = seed_serving_and_shadow();
    let store = VectorStore::new(wrapped.clone(), None);
    let batch = [input("s1", "model-s"), input("b1", "model-b")];

    let result = with_transaction(
        wrapped.as_ref(),
        IsolationLevel::Serializable,
        |txn| {
            store.add_payloads_into(&batch, &txn.row_store()).map_err(|e| format!("{e:?}"))?;
            Err::<(), String>("abort block".to_string())
        },
        |e| e.to_string(),
    );
    assert_eq!(result, Err("abort block".to_string()));
    assert!(generations("s1", &base.row_store()).is_empty(), "a rolled-back block must leave no model-s row");
    assert!(generations("b1", &base.row_store()).is_empty(), "a rolled-back block must leave no model-b row");
}
