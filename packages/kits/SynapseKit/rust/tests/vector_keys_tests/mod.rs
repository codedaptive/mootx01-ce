use crate::exact_key_fixtures::{fresh_store, keys, put, raw_row, text};
use persistence_kit::TypedValue;
use synapsekit::SynapseKitError;

#[test]
fn vector_keys_finds_every_generation_of_one_model_position_and_version() {
    let (store, storage) = fresh_store();
    put(&store, "a", 0, "m", "v1");
    put(&store, "b", 1, "m", "v1");
    put(&store, "c", 0, "m", "v2");
    put(&store, "d", 0, "m2", "v1");
    assert_eq!(store.begin_shadow_generation(&["m"]).expect("begin")["m"], 1);
    put(&store, "e", 0, "m", "v1");
    put(&store, "a", 0, "m", "v1");
    store.publish_shadow_generation(&["m"]).expect("publish");
    assert_eq!(store.begin_shadow_generation(&["m"]).expect("begin")["m"], 2);
    put(&store, "f", 0, "m", "v1");
    let cases: [(&str, (&str, u32, &str), &[(&str, u32, &str)]); 6] = [
        (
            "superseded, serving and building shadow rows",
            ("m", 0, "v1"),
            &[("a", 0, "m"), ("e", 0, "m"), ("f", 0, "m")],
        ),
        ("other vector index", ("m", 1, "v1"), &[("b", 1, "m")]),
        ("other model version", ("m", 0, "v2"), &[("c", 0, "m")]),
        ("other model", ("m2", 0, "v1"), &[("d", 0, "m2")]),
        ("no rows at the index", ("m", 2, "v1"), &[]),
        ("unknown model", ("nope", 0, "v1"), &[]),
    ];
    for (name, (model, index, version), expected) in cases {
        let found = store.vector_keys(model, index, version, &*storage.row_store()).expect(name);
        assert_eq!(found, keys(expected), "{name}");
    }
}

#[test]
fn vector_keys_refuses_a_row_with_a_valid_item_id_it_cannot_decode() {
    let (store, storage) = fresh_store();
    let rows = storage.row_store();
    raw_row(&*rows, &[("vector_index", TypedValue::Float(0.0))], &[]);
    let found = store.vector_keys("m", 0, "v1", &*rows);
    assert!(matches!(found, Err(SynapseKitError::DecodingFailure(_))), "vector_index as float: {found:?}");
}

#[test]
fn vector_keys_skips_a_row_whose_item_id_is_missing_or_not_text() {
    let cases: [(&str, &[(&str, TypedValue)], &[&str]); 2] =
        [("item_id as int", &[("item_id", TypedValue::Int(7))], &[]), ("item_id missing", &[], &["item_id"])];
    for (name, cells, omitting) in cases {
        let (store, storage) = fresh_store();
        let rows = storage.row_store();
        raw_row(&*rows, cells, omitting);
        raw_row(&*rows, &[("item_id", text("ok"))], &[]);
        let found = store.vector_keys("m", 0, "v1", &*rows).expect(name);
        assert_eq!(found, keys(&[("ok", 0, "m")]), "{name}");
    }
}
