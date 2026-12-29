use crate::exact_key_fixtures::{fresh_store, keys, put, raw_row, text};
use persistence_kit::{with_transaction, IsolationLevel, TypedValue};
use std::collections::BTreeSet;
use synapsekit::{SynapseKitError, VectorExactKey};

fn ids(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn vector_positions_finds_every_generation_of_the_named_items() {
    let (store, storage) = fresh_store();
    put(&store, "a", 0, "m", "v1");
    put(&store, "b", 0, "m", "v1");
    put(&store, "a", 0, "m2", "v1");
    put(&store, "z", 0, "m", "v1");
    assert_eq!(store.begin_shadow_generation(&["m"]).expect("begin")["m"], 1);
    put(&store, "a", 0, "m", "v1");
    put(&store, "c", 2, "m", "v1");
    store.publish_shadow_generation(&["m"]).expect("publish");
    assert_eq!(store.begin_shadow_generation(&["m"]).expect("begin")["m"], 2);
    put(&store, "d", 0, "m", "v1");
    let all: &[(&str, u32, &str)] = &[("a", 0, "m"), ("a", 0, "m2"), ("b", 0, "m"), ("c", 2, "m"), ("d", 0, "m")];
    let cases: [(&str, &[&str], &[(&str, u32, &str)]); 7] = [
        ("superseded and serving rows of one position collapse", &["a"], &[("a", 0, "m"), ("a", 0, "m2")]),
        ("superseded generation", &["b"], &[("b", 0, "m")]),
        ("serving generation", &["c"], &[("c", 2, "m")]),
        ("building shadow generation", &["d"], &[("d", 0, "m")]),
        ("duplicate and unsorted ids", &["d", "b", "a", "b", "c"], all),
        ("empty input", &[], &[]),
        ("unknown item", &["missing"], &[]),
    ];
    for (name, items, expected) in cases {
        let found = store.vector_positions(&ids(items), &*storage.row_store()).expect(name);
        assert_eq!(found, keys(expected), "{name}");
    }
}

#[test]
fn vector_positions_reads_past_one_in_list_chunk() {
    let (store, storage) = fresh_store();
    let rows = storage.row_store();
    let names: Vec<String> = (0..1000).map(|i| format!("item-{i:04}")).collect();
    for name in &names {
        raw_row(&*rows, &[("item_id", text(name))], &[]);
    }
    let expected: BTreeSet<VectorExactKey> =
        (0..1000).map(|i| VectorExactKey::new(format!("item-{i:04}"), 0, "m")).collect();
    assert_eq!(store.vector_positions(&names, &*rows).expect("read"), expected);
}

#[test]
fn vector_positions_decodes_only_well_formed_rows() {
    let cases: [(&str, Vec<(&str, TypedValue)>, &[&str], Option<VectorExactKey>); 6] = [
        ("vector_index 4294967295", vec![("vector_index", TypedValue::Int(4_294_967_295))], &[], Some(VectorExactKey::new("x", 4_294_967_295, "m"))),
        ("vector_index 4294967296", vec![("vector_index", TypedValue::Int(4_294_967_296))], &[], None),
        ("negative vector_index", vec![("vector_index", TypedValue::Int(-1))], &[], None),
        ("vector_index as text", vec![("vector_index", text("0"))], &[], None),
        ("model_id as int", vec![("model_id", TypedValue::Int(9))], &[], None),
        ("model_id missing", vec![], &["model_id"], None),
    ];
    for (name, cells, omitting, expected) in cases {
        let (store, storage) = fresh_store();
        let rows = storage.row_store();
        raw_row(&*rows, &cells, omitting);
        let found = store.vector_positions(&ids(&["x"]), &*rows);
        match expected {
            Some(key) => assert_eq!(found.expect(name), BTreeSet::from([key]), "{name}"),
            None => assert!(matches!(found, Err(SynapseKitError::DecodingFailure(_))), "{name}: {found:?}"),
        }
    }
}

#[test]
fn vector_positions_sees_rows_staged_in_the_callers_transaction() {
    let (store, storage) = fresh_store();
    let mut seen = BTreeSet::new();
    with_transaction(
        &*storage,
        IsolationLevel::ReadCommitted,
        |txn| {
            let rows = txn.row_store();
            raw_row(&*rows, &[("item_id", text("t")), ("vector_index", TypedValue::Int(3))], &[]);
            seen = store.vector_positions(&ids(&["t"]), &*rows)?;
            Ok(())
        },
        |e| SynapseKitError::StoreUnavailable(e.to_string()),
    )
    .expect("transaction");
    assert_eq!(seen, keys(&[("t", 3, "m")]));
}
