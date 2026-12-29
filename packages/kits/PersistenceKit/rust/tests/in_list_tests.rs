// codechi:test zit
// in_list_tests.rs
//
// The bounded IN-list helpers against a real SQLite file. The in-memory
// backend has no bound-variable ceiling, so only SQLite shows the failure
// the helpers exist to prevent: a statement with more than 32,766 bound
// variables is refused with "too many SQL variables".

use persistence_kit::{in_list_chunks, query_in_chunks, Column, Storage, StoragePredicate, TypedValue, IN_LIST_CHUNK_SIZE};
use std::collections::BTreeSet;
use crate::common::in_list::{key_column, key_values, seeded_storage, ROWS};

#[test]
fn chunks_are_bounded_and_cover_every_value() {
    let values = key_values(2 * IN_LIST_CHUNK_SIZE + 1);
    let sizes: Vec<usize> = in_list_chunks(&values).map(|c| c.len()).collect();
    assert_eq!(sizes, vec![IN_LIST_CHUNK_SIZE, IN_LIST_CHUNK_SIZE, 1]);
    assert_eq!(in_list_chunks(&[]).count(), 0);
}

#[test]
fn one_unbounded_in_list_is_refused_by_sqlite() {
    // The premise the helpers rest on. If SQLite's ceiling ever rises above
    // this list the helpers stay correct, but this guard says the reason to
    // chunk at this size needs revisiting.
    let storage = seeded_storage(0);
    let rows = storage.row_store();
    let result = rows.query(
        "items",
        Some(&StoragePredicate::In(key_column(), key_values(40_000))),
        &[],
        None,
        None,
    );
    let message = result.expect_err("40,000 bound variables must be refused").to_string();
    assert!(message.contains("too many SQL variables"), "unexpected error: {message}");
}

// slow: the coverage case must return 32,767 rows, the minimum beyond SQLite's variable ceiling.
#[test]
fn query_in_chunks_returns_every_row_past_the_variable_ceiling() {
    let storage = seeded_storage(ROWS);
    let rows = storage.row_store();
    for count in [0, 1, IN_LIST_CHUNK_SIZE, 2_000, ROWS] {
        let found =
            query_in_chunks(&*rows, "items", &key_column(), &key_values(count), None).expect("query");
        let keys: BTreeSet<String> = found
            .iter()
            .filter_map(|r| match r.get("key") {
                Some(TypedValue::Text(k)) => Some(k.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(found.len(), count, "row count for {count} values");
        assert_eq!(keys.len(), count, "distinct keys for {count} values");
    }
}

#[test]
fn query_in_chunks_applies_the_extra_predicate_to_every_chunk() {
    // 32,766 keys plus the predicate's one bound value make 32,767 variables,
    // the fewest that exceed SQLite's 32,766-variable ceiling in one statement.
    // An empty result also checks that the predicate filters every chunk.
    let count = ROWS - 1;
    let storage = seeded_storage(ROWS);
    let rows = storage.row_store();
    let extra = StoragePredicate::Eq(
        Column::new("items", "state"),
        TypedValue::Text("never".to_string()),
    );
    let found = query_in_chunks(&*rows, "items", &key_column(), &key_values(count), Some(&extra))
        .expect("query");
    assert!(found.is_empty());
}

