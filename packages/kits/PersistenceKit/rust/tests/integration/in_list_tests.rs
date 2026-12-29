// Chunked updates and deletes against a real SQLite database.
use crate::common::in_list::{key_column, key_values, seeded_storage, ROWS};
use persistence_kit::{delete_in_chunks, update_in_chunks, Column, Storage, StoragePredicate, TypedValue};
use std::collections::BTreeMap;

// slow: the pooled update/delete path must reach 32,767 rows, the minimum beyond SQLite's variable ceiling.
#[test]
fn update_and_delete_in_chunks_reach_every_chunk() {
    let storage = seeded_storage(ROWS);
    let rows = storage.row_store();
    let mut set = BTreeMap::new();
    set.insert("state".to_string(), TypedValue::Text("done".to_string()));
    let updated =
        update_in_chunks(&*rows, "items", &set, &key_column(), &key_values(ROWS), None).expect("update");
    assert_eq!(updated, ROWS);
    let done = StoragePredicate::Eq(Column::new("items", "state"), TypedValue::Text("done".to_string()));
    assert_eq!(rows.count("items", Some(&done)).expect("count"), ROWS);

    let deleted =
        delete_in_chunks(&*rows, "items", &key_column(), &key_values(ROWS), None).expect("delete");
    assert_eq!(deleted, ROWS);
    assert_eq!(rows.count("items", None).expect("count"), 0);
}
