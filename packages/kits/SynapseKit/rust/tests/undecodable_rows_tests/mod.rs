use crate::exact_key_fixtures::{fresh_store, put, raw_row, text};
use engram_lib::Engram;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use std::sync::Arc;
use synapsekit::{engine::metric::FloatMetric, SynapseKitError, VectorMatch, VectorPayload, VectorStore};
use uuid::Uuid;

type Served = Result<Vec<String>, String>;

fn served(found: Result<Vec<VectorMatch>, SynapseKitError>) -> Served {
    let mut items: Vec<String> =
        found.map_err(|e| format!("{e:?}"))?.into_iter().map(|hit| hit.item_id).collect();
    items.sort();
    Ok(items)
}

fn nearest(store: &VectorStore) -> Served {
    served(store.find_nearest(&Engram::new(1, 3, 5, 7), "m", 10))
}

fn nearest_float(store: &VectorStore, model: &str) -> Served {
    served(store.find_nearest_float(&[1.0, 0.0], model, 10, FloatMetric::Cosine))
}

fn publish_then_nearest(store: &VectorStore) -> Served {
    store.publish_resident_index().map_err(|e| format!("{e:?}"))?;
    nearest(store)
}

fn put_float(store: &VectorStore, item: &str, model: &str) {
    store
        .add_payload(item, 0, &VectorPayload::from_f32(&[1.0, 0.0]), model, "v1", 1_700_000_000_000)
        .expect("add float payload");
}

fn delete_row(rows: &dyn RowStore, id: Uuid) {
    let by_id = StoragePredicate::Eq(Column::new("vectors", "id"), TypedValue::Uuid(id));
    assert_eq!(rows.delete("vectors", &by_id).expect("delete raw row"), 1);
}

fn good() -> Served {
    Ok(vec!["good".to_string()])
}

#[test]
fn undecodable_rows_are_skipped_by_recovery() {
    let cases = [
        ("vector_index 4294967296", "vector_index", TypedValue::Int(4_294_967_296)),
        ("vector_index -1", "vector_index", TypedValue::Int(-1)),
        ("model_id as int", "model_id", TypedValue::Int(9)),
        ("item_id as int", "item_id", TypedValue::Int(9)),
    ];
    let mut outcomes = Vec::new();
    let mut expected = Vec::new();
    for (name, column, value) in cases {
        let (seed, storage) = fresh_store();
        put(&seed, "good", 0, "m", "v1");
        raw_row(&*storage.row_store(), &[(column, value.clone())], &[]);
        let store = VectorStore::open(Arc::clone(&storage)).expect("reopen");
        let first_read = nearest(&store);
        let observed = publish_then_nearest(&store);
        raw_row(&*storage.row_store(), &[("item_id", text("y")), (column, value)], &[]);
        let recovered = publish_then_nearest(&store);
        let resident: Vec<(String, u32, String)> = store
            .resident_snapshot_for_testing()
            .keys
            .into_iter()
            .map(|key| (key.item_id, key.vector_index, key.model_id))
            .collect();
        outcomes.push((name, first_read, observed, recovered, resident));
        expected.push((name, good(), good(), good(), vec![("good".to_string(), 0, "m".to_string())]));
    }
    assert_eq!(outcomes, expected);
}

#[test]
fn undecodable_float_rows_are_skipped_by_the_float_lane() {
    for (name, index, payload) in [
        ("index too large", 4_294_967_296, vec![0, 0, 0x80, 0x3F, 0, 0, 0, 0]),
        ("negative index", -1, vec![0, 0, 0x80, 0x3F, 0, 0, 0, 0]),
        ("wrong float32 length", 0, vec![0; 12]),
    ] {
        let (store, storage) = fresh_store();
        put_float(&store, "good", "m");
        raw_row(
            &*storage.row_store(),
            &[
                ("item_id", text("bad")),
                ("vector_index", TypedValue::Int(index)),
                ("kind", TypedValue::Int(1)),
                ("dim", TypedValue::Int(2)),
                ("payload", TypedValue::Blob(payload)),
            ],
            &[],
        );
        let store = VectorStore::open(Arc::clone(&storage)).expect("reopen");
        assert_eq!((nearest_float(&store, "m"), store.float_index_resident("m")), (good(), true), "{name}");
    }
}

#[test]
fn float32_rows_of_the_wrong_length_are_skipped_by_the_notification_path() {
    let (store, storage) = fresh_store();
    put_float(&store, "good", "m");
    assert_eq!(nearest_float(&store, "m"), good());
    store.publish_resident_index().expect("start the observer");
    raw_row(
        &*storage.row_store(),
        &[("kind", TypedValue::Int(1)), ("dim", TypedValue::Int(2)), ("payload", TypedValue::Blob(vec![0; 12]))],
        &[],
    );
    assert_eq!(nearest_float(&store, "m"), good());
}

#[test]
fn rows_with_a_non_integer_generation_are_skipped_by_the_notification_path() {
    for generation in [text("not an integer"), TypedValue::Float(0.5)] {
        let (store, storage) = fresh_store();
        raw_row(&*storage.row_store(), &[("generation", generation.clone())], &[]);
        put(&store, "good", 0, "m", "v1");
        store.publish_resident_index().expect("start the observer");
        raw_row(&*storage.row_store(), &[("generation", TypedValue::Int(1))], &[]);
        assert_eq!(publish_then_nearest(&store), good(), "generation={generation:?}");
    }
}

#[test]
fn malformed_serving_rows_are_skipped_by_the_notification_path() {
    let int8_without_scale = vec![
        ("kind", TypedValue::Int(2)),
        ("dim", TypedValue::Int(4)),
        ("payload", TypedValue::Blob(vec![1, 2, 3, 4])),
        ("scale", TypedValue::Null),
    ];
    let cases: [(&str, Vec<(&str, TypedValue)>, &[&str]); 4] = [
        ("kind 99", vec![("kind", TypedValue::Int(99))], &[]),
        ("int8 without scale", int8_without_scale, &[]),
        ("model_version missing", vec![], &["model_version"]),
        ("binary payload of 5 bytes", vec![("payload", TypedValue::Blob(vec![1; 5]))], &[]),
    ];
    let mut outcomes = Vec::new();
    let mut expected = Vec::new();
    for (name, cells, omitting) in cases {
        let (store, storage) = fresh_store();
        put(&store, "good", 0, "m", "v1");
        store.publish_resident_index().expect("start the observer");
        raw_row(&*storage.row_store(), &cells, omitting);
        outcomes.push((name, publish_then_nearest(&store), publish_then_nearest(&store)));
        expected.push((name, good(), good()));
    }
    assert_eq!(outcomes, expected);
}

#[test]
fn binary_rows_with_a_short_payload_are_skipped_by_build_and_recovery() {
    let (seed, storage) = fresh_store();
    put(&seed, "good", 0, "m", "v1");
    raw_row(&*storage.row_store(), &[("payload", TypedValue::Blob(vec![1; 5]))], &[]);
    let store = VectorStore::open(Arc::clone(&storage)).expect("reopen");
    let built = nearest(&store);
    let observed = publish_then_nearest(&store);
    raw_row(&*storage.row_store(), &[("item_id", text("y")), ("vector_index", TypedValue::Int(-1))], &[]);
    let recovered = publish_then_nearest(&store);
    assert_eq!((built, observed, recovered), (good(), good(), good()));
}

#[test]
fn vectors_for_item_omits_a_row_with_an_out_of_range_index() {
    let (store, storage) = fresh_store();
    raw_row(
        &*storage.row_store(),
        &[("item_id", text("bad")), ("vector_index", TypedValue::Int(4_294_967_296))],
        &[],
    );
    let found: Vec<u32> =
        store.vectors_for_item("bad").expect("read").into_iter().map(|vector| vector.vector_index).collect();
    assert_eq!(found, Vec::<u32>::new());
}

#[test]
fn deleting_an_undecodable_row_leaves_the_store_serving() {
    let mut outcomes = Vec::new();
    for (name, observed_insert) in [("inserted before the observer", false), ("inserted while observed", true)] {
        let (store, storage) = fresh_store();
        let rows = storage.row_store();
        put(&store, "good", 0, "m", "v1");
        put_float(&store, "good", "f");
        if observed_insert {
            store.publish_resident_index().expect("start the observer");
        }
        let id = Uuid::new_v4();
        raw_row(&*rows, &[("id", TypedValue::Uuid(id)), ("vector_index", TypedValue::Int(4_294_967_296))], &[]);
        let after_insert = publish_then_nearest(&store);
        let float_before = (nearest_float(&store, "f"), store.float_index_resident("f"));
        delete_row(&*rows, id);
        let after_delete = publish_then_nearest(&store);
        let float_dropped = !store.float_index_resident("f");
        let float_after = nearest_float(&store, "f");
        outcomes.push((name, after_insert, float_before, after_delete, float_dropped, float_after));
    }
    let serving = |name| (name, good(), (good(), true), good(), true, good());
    assert_eq!(outcomes, vec![serving("inserted before the observer"), serving("inserted while observed")]);
}
