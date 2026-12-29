use crate::exact_key_fixtures::{fresh_store, put, raw_row, text};
use persistence_kit::{with_transaction, IsolationLevel, TypedValue::{Float, Int, Uuid}};
use synapsekit::SynapseKitError;
use uuid::Uuid as RowId;

#[test]
fn delete_undecodable_vectors_deletes_only_undecodable_rows_of_the_named_items() {
    let (store, storage) = fresh_store();
    let rows = storage.row_store();
    let mut items: Vec<String> = (0..1000).rev().map(|i| format!("item-{i:04}")).collect();
    items.push("item-0000".into());
    for (item, generation, column, value) in [
        ("item-0000", 0, "vector_index", Int(4_294_967_296)),
        ("item-0000", 3, "vector_index", Int(-1)),
        ("item-0001", 0, "vector_index", text("0")),
        ("item-0002", 3, "vector_index", Float(1.0)),
        ("item-0003", 0, "model_id", Int(7)),
    ] {
        raw_row(&*rows, &[("item_id", text(item)), ("generation", Int(generation)), (column, value)], &[]);
    }
    raw_row(&*rows, &[("item_id", text("item-0999")), ("generation", Int(3))], &["model_id"]);
    for (id, item, index, generation) in [
        (1, "item-0000", 0, 0),
        (2, "item-0999", 4_294_967_295, 3),
        (3, "other", -1, 0),
        (4, "other", 0, 3),
    ] {
        raw_row(&*rows, &[
            ("id", Uuid(RowId::from_u128(id))), ("item_id", text(item)),
            ("vector_index", Int(index)), ("generation", Int(generation)),
        ], &[]);
    }
    assert_eq!(store.delete_undecodable_vectors(&items, &*rows).unwrap(), 6);
    let remaining = rows.query("vectors", None, &[], None, None).unwrap();
    let mut ids: Vec<_> = remaining.iter().map(|row| match row.get("id") {
        Some(Uuid(id)) => id.as_u128(),
        other => panic!("unexpected row id: {other:?}"),
    }).collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 3, 4]);
}

#[test]
fn delete_undecodable_vectors_of_no_items_deletes_nothing() {
    let (store, storage) = fresh_store();
    let rows = storage.row_store();
    raw_row(&*rows, &[("vector_index", Int(-1))], &[]);
    assert_eq!(store.delete_undecodable_vectors(&[], &*rows).unwrap(), 0);
    assert_eq!(rows.query("vectors", None, &[], None, None).unwrap().len(), 1);
}

#[test]
fn delete_undecodable_vectors_sees_rows_staged_in_the_callers_transaction() {
    let (store, storage) = fresh_store();
    put(&store, "x", 0, "m", "v1");
    with_transaction(
        &*storage,
        IsolationLevel::ReadCommitted,
        |txn| {
            let rows = txn.row_store();
            raw_row(&*rows, &[("vector_index", Int(-1))], &[]);
            assert_eq!(store.delete_undecodable_vectors(&["x".into()], &*rows)?, 1);
            Ok(())
        },
        |e| SynapseKitError::StoreUnavailable(e.to_string()),
    ).unwrap();
    let remaining = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].get("vector_index"), Some(&Int(0)));
}
