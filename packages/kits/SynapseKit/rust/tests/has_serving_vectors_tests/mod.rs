use crate::exact_key_fixtures::{fresh_store, put, raw_row, text};
use persistence_kit::TypedValue::{Float, Int, Uuid};
use uuid::Uuid as RowId;

#[test]
fn has_serving_vectors_answers_from_decodable_serving_rows() {
    let (store, storage) = fresh_store();
    assert!(!store.has_serving_vectors("serving").unwrap());
    put(&store, "x", 0, "serving", "v1");
    put(&store, "x", 0, "retired", "v1");
    store.begin_shadow_generation(&["retired", "building"]).unwrap();
    put(&store, "x", 0, "building", "v1");
    store.publish_shadow_generation(&["retired"]).unwrap();

    let rows = storage.row_store();
    raw_row(&*rows, &[("model_id", text("bad-key")), ("vector_index", Int(4_294_967_296))], &[]);
    raw_row(&*rows, &[
        ("model_id", text("bad-payload")), ("kind", Int(2)), ("dim", Int(300)), ("scale", Float(1.0)),
    ], &[]);
    for id in 1..=256 {
        raw_row(&*rows, &[
            ("id", Uuid(RowId::from_u128(id))), ("model_id", text("mixed")),
            ("item_id", text(&format!("bad-{id}"))), ("vector_index", Int(-1)),
        ], &[]);
    }
    raw_row(&*rows, &[("id", Uuid(RowId::from_u128(257))), ("model_id", text("mixed"))], &[]);

    for (model, expected) in [
        ("serving", true),
        ("retired", false),
        ("building", false),
        ("bad-key", false),
        ("bad-payload", false),
        ("mixed", true),
        ("other", false),
    ] {
        assert_eq!(store.has_serving_vectors(model).expect(model), expected, "{model}");
    }
}
