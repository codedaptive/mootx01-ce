// codechi:test zit
//! An indexable delete predicate evaluates only its candidate rows.

use super::scan_comparison::delete_counted;
use super::support::{KV, TF, eq, kv_store, numbered, termfreqs_store, text};
use super::table_fixtures::GRID;
use crate::predicate::StoragePredicate;
use crate::storage::Storage;
use crate::types::Column;

// ─────────────────────────────────────────────────────────────────
// Visit counts: an indexable predicate evaluates its candidates only
// ─────────────────────────────────────────────────────────────────

#[test]
fn t1_text_key_equality_delete_evaluates_only_the_matching_row() {
    let storage = kv_store(&numbered(8));
    let (removed, evaluated) = delete_counted(&storage, KV, &eq(KV, "id", text("k3")));
    assert_eq!(removed, 1);
    assert_eq!(
        evaluated, 1,
        "an equality on the primary key evaluates its one candidate, not all 8 rows"
    );
}

#[test]
fn t1_delete_sync_text_key_equality_evaluates_only_the_matching_row() {
    let storage = kv_store(&numbered(8));
    let before = storage.rows_evaluated();
    let removed = storage
        .row_store()
        .delete_sync(KV, &eq(KV, "id", text("k3")))
        .expect("delete_sync");
    let evaluated = storage.rows_evaluated() - before;
    assert_eq!(removed, 1);
    assert_eq!(
        evaluated, 1,
        "delete_sync takes the same candidates as delete: one row, not all 8"
    );
}

#[test]
fn t1b_composite_key_second_column_delete_evaluates_only_its_rows() {
    let storage = termfreqs_store(&GRID);
    let (removed, evaluated) = delete_counted(&storage, TF, &eq(TF, "item_id", text("i1")));
    assert_eq!(removed, 4);
    assert_eq!(
        evaluated, 4,
        "an equality on the second key column evaluates the 4 rows holding it, not all 8"
    );
}

#[test]
fn t1b_composite_key_and_of_two_key_columns_evaluates_at_most_two_rows() {
    let storage = termfreqs_store(&GRID);
    let (removed, _) = delete_counted(&storage, TF, &eq(TF, "item_id", text("i1")));
    assert_eq!(removed, 4);
    // Four rows remain, one per term, all with item_id i0. The term conjunct
    // names exactly one of them.
    let both = StoragePredicate::And(vec![
        eq(TF, "term", text("t0")),
        eq(TF, "item_id", text("i0")),
    ]);
    let (removed, evaluated) = delete_counted(&storage, TF, &both);
    assert_eq!(removed, 1);
    assert!(
        evaluated <= 2,
        "an And with two key-column equalities evaluates the candidates of one conjunct; \
         it evaluated {evaluated} of the 4 remaining rows"
    );
}

#[test]
fn t1c_in_list_delete_evaluates_only_the_listed_keys() {
    let storage = kv_store(&numbered(8));
    let predicate = StoragePredicate::In(Column::new(KV, "id"), vec![text("k1"), text("k2")]);
    let (removed, evaluated) = delete_counted(&storage, KV, &predicate);
    assert_eq!(removed, 2);
    assert_eq!(
        evaluated, 2,
        "an In on the primary key evaluates the rows of its two listed keys, not all 8"
    );
}

#[test]
fn t1c_literal_wrapped_equality_evaluates_only_its_key() {
    let storage = kv_store(&numbered(8));
    let predicate = StoragePredicate::Literal(Box::new(eq(KV, "id", text("k5"))));
    let (removed, evaluated) = delete_counted(&storage, KV, &predicate);
    assert_eq!(removed, 1);
    assert_eq!(
        evaluated, 1,
        "a Literal around an equality on the primary key evaluates its one candidate"
    );
}
