// codechi:test rit
//! Hash-on-write: update and upsert hash the full merged row.

use persistence_kit::row_store::RowStore;
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, StoragePredicate};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;
use super::support_hash::*;

// ─────────────────────────────────────────────────────────────────
// Hash-on-write correctness for update and upsert
// ─────────────────────────────────────────────────────────────────

/// After inserting a row with all data columns, calling `update` with only a
/// subset of columns must produce a hash computed from the FULL merged row
/// (all data columns excluding `content_hash`), not just the SET dict.
#[test]
fn update_hashes_full_merged_row() {
    let storage = make_storage();
    open_hashable_schema(&storage);
    let (store, _rx) = make_merged_hash_store(&storage);

    let id = Uuid::new_v4();
    // Insert with all data columns.
    let mut insert_values = BTreeMap::new();
    insert_values.insert("id".to_string(), TypedValue::Uuid(id));
    insert_values.insert("title".to_string(), TypedValue::Text("original title".into()));
    insert_values.insert("body".to_string(), TypedValue::Text("original body".into()));
    insert_values.insert("flags".to_string(), TypedValue::Bitmap(0));
    store.insert("entries", insert_values).expect("insert");

    // Update only the "body" column.
    let mut update_values = BTreeMap::new();
    update_values.insert("body".to_string(), TypedValue::Text("updated body".into()));
    let predicate = StoragePredicate::Eq(
        Column { table: "entries".to_string(), name: "id".to_string() },
        TypedValue::Uuid(id),
    );
    store.update("entries", update_values, &predicate).expect("update");

    let rows = store.query("entries", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1);

    // Expected hash: all four data columns merged (content_hash excluded by impl).
    let mut full_values = BTreeMap::new();
    full_values.insert("id".to_string(), TypedValue::Uuid(id));
    full_values.insert("title".to_string(), TypedValue::Text("original title".into()));
    full_values.insert("body".to_string(), TypedValue::Text("updated body".into()));
    full_values.insert("flags".to_string(), TypedValue::Bitmap(0));
    let expected_hash = merged_row_hash("entries", id, &full_values);
    let expected_blob: Vec<u8> = expected_hash.bytes().to_vec();

    let stored = rows[0].values.get("content_hash")
        .expect("content_hash must be present after update");
    if let TypedValue::Blob(stored_bytes) = stored {
        assert_eq!(
            stored_bytes, &expected_blob,
            "content_hash after update must reflect full merged row, not just SET columns"
        );
    } else {
        panic!("content_hash has wrong type: {:?}", stored);
    }
}

/// Calling `upsert` on an already-existing row must hash the full merged row
/// (current state merged with incoming values, excluding `content_hash`),
/// not just the incoming values dict.
#[test]
fn upsert_on_existing_row_hashes_full_merged_row() {
    let storage = make_storage();
    open_hashable_schema(&storage);
    let (store, _rx) = make_merged_hash_store(&storage);

    let id = Uuid::new_v4();
    // Insert a full row.
    let mut insert_values = BTreeMap::new();
    insert_values.insert("id".to_string(), TypedValue::Uuid(id));
    insert_values.insert("title".to_string(), TypedValue::Text("initial title".into()));
    insert_values.insert("body".to_string(), TypedValue::Text("initial body".into()));
    insert_values.insert("flags".to_string(), TypedValue::Bitmap(7));
    store.insert("entries", insert_values).expect("insert");

    // Upsert with only id + title (conflict column + one updated column).
    let mut upsert_values = BTreeMap::new();
    upsert_values.insert("id".to_string(), TypedValue::Uuid(id));
    upsert_values.insert("title".to_string(), TypedValue::Text("revised title".into()));
    store
        .upsert("entries", upsert_values, &["id".to_string()])
        .expect("upsert");

    let rows = store.query("entries", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1);

    // Expected hash: all four data columns merged (content_hash excluded).
    let mut full_values = BTreeMap::new();
    full_values.insert("id".to_string(), TypedValue::Uuid(id));
    full_values.insert("title".to_string(), TypedValue::Text("revised title".into()));
    full_values.insert("body".to_string(), TypedValue::Text("initial body".into()));
    full_values.insert("flags".to_string(), TypedValue::Bitmap(7));
    let expected_hash = merged_row_hash("entries", id, &full_values);
    let expected_blob: Vec<u8> = expected_hash.bytes().to_vec();

    let stored = rows[0].values.get("content_hash")
        .expect("content_hash must be present after upsert");
    if let TypedValue::Blob(stored_bytes) = stored {
        assert_eq!(
            stored_bytes, &expected_blob,
            "content_hash after upsert must reflect full merged row, not just incoming values"
        );
    } else {
        panic!("content_hash has wrong type: {:?}", stored);
    }
}
