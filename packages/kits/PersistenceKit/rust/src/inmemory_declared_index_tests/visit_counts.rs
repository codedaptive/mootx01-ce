// codechi:test zit
//! An indexed shape evaluates only its candidate rows.

use super::scan_helpers::{all_rows, count_counted, counted, ids, query_counted, query_rows, scan};
use super::support::{CORPUS, ITEMS, KIT, col, eq, item, items_store, text};
use crate::inmemory::InMemoryStorage;
use crate::predicate::StoragePredicate;
use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────
// Visit counts: an indexed shape evaluates its candidates only
// ─────────────────────────────────────────────────────────────────

#[test]
fn query_by_declared_index_evaluates_only_matching_rows() {
    let storage = items_store();
    let (rows, evaluated) = query_counted(&storage, &eq("source_id", text("s1")));
    assert_eq!(ids(&rows).len(), 2);
    assert_eq!(evaluated, 2, "Eq on a declared-index column evaluates its 2 candidates, not 8");
}

#[test]
fn count_by_declared_index_evaluates_only_matching_rows() {
    let storage = items_store();
    let (count, evaluated) = count_counted(&storage, ITEMS, &eq("source_id", text("s1")));
    assert_eq!(count, 2);
    assert_eq!(evaluated, 2, "count by a declared-index column evaluates 2 rows, not 8");
}

#[test]
fn update_by_declared_index_evaluates_only_matching_rows() {
    let storage = items_store();
    let (updated, evaluated) = counted(&storage, || {
        storage
            .row_store()
            .update(ITEMS, BTreeMap::from([("note".to_string(), text("x"))]), &eq("source_id", text("s1")))
            .expect("update")
    });
    assert_eq!(updated, 2);
    assert_eq!(evaluated, 2, "update by a declared-index column evaluates 2 rows, not 8");
}

#[test]
fn delete_by_declared_index_evaluates_only_matching_rows() {
    let storage = items_store();
    let (removed, evaluated) = counted(&storage, || {
        storage.row_store().delete(ITEMS, &eq("source_id", text("s1"))).expect("delete")
    });
    assert_eq!(removed, 2);
    assert_eq!(evaluated, 2, "delete by a declared-index column evaluates 2 rows, not 8");
}

#[test]
fn composite_index_second_column_evaluates_only_its_rows() {
    let storage = items_store();
    let (rows, evaluated) = query_counted(&storage, &eq("b", text("b1")));
    assert_eq!(rows.len(), 2);
    assert_eq!(evaluated, 2, "each column of a composite declared index is indexed on its own");
}

#[test]
fn in_list_on_declared_index_evaluates_only_listed_values() {
    let storage = items_store();
    let p = StoragePredicate::In(col(ITEMS, "source_id"), vec![text("s1"), text("s2")]);
    let (rows, evaluated) = query_counted(&storage, &p);
    assert_eq!(rows.len(), 4);
    assert_eq!(evaluated, 4);
}

#[test]
fn literal_on_declared_index_evaluates_only_its_rows() {
    let storage = items_store();
    let p = StoragePredicate::Literal(Box::new(eq("source_id", text("s3"))));
    let (rows, evaluated) = query_counted(&storage, &p);
    assert_eq!(rows.len(), 2);
    assert_eq!(evaluated, 2);
}

#[test]
fn and_with_non_indexed_then_indexed_conjunct_takes_the_indexed_candidates() {
    let storage = items_store();
    let p = StoragePredicate::And(vec![eq("note", text("n0")), eq("source_id", text("s1"))]);
    let (rows, evaluated) = query_counted(&storage, &p);
    assert_eq!(ids(&rows), vec!["i2".to_string()]);
    assert_eq!(evaluated, 2, "the first conjunct that yields candidates is the indexed one");

    let nested = StoragePredicate::And(vec![
        eq("note", text("n1")),
        StoragePredicate::And(vec![StoragePredicate::Gt(col(ITEMS, "n"), TypedValue::Int(0)), eq("b", text("b3"))]),
    ]);
    let (rows, evaluated) = query_counted(&storage, &nested);
    assert_eq!(rows.len(), 2);
    assert_eq!(evaluated, 2, "a nested And yields its indexed conjunct's candidates");
}

#[test]
fn upsert_on_declared_index_conflict_column_evaluates_at_most_the_matching_rows() {
    let storage = items_store();
    // The scan's hit: the first s1 row in storage order.
    let first_s1 = ids(&query_rows(&storage, ITEMS, &scan(&eq("source_id", text("s1")))))[0].clone();

    // No id: the hit is found by source_id alone.
    let mut write = item(1);
    write.remove("id");
    write.insert("source_id".to_string(), text("s1"));
    write.insert("note".to_string(), text("upserted"));
    let (_, evaluated) = counted(&storage, || {
        storage.row_store().upsert(ITEMS, write.clone(), &["source_id".to_string()]).expect("upsert hit")
    });
    assert!(evaluated <= 2, "a hit on a declared-index conflict column evaluates at most its 2 candidates: {evaluated}");
    let upserted = query_rows(&storage, ITEMS, &scan(&eq("note", text("upserted"))));
    assert_eq!(ids(&upserted), vec![first_s1], "the hit is the scan's hit");
    assert_eq!(all_rows(&storage, ITEMS).len(), 8, "a hit updates in place");

    // A miss evaluates no row.
    let mut miss = item(1);
    miss.insert("id".to_string(), text("i9"));
    miss.insert("source_id".to_string(), text("s9"));
    let (_, evaluated) = counted(&storage, || {
        storage.row_store().upsert(ITEMS, miss.clone(), &["source_id".to_string()]).expect("upsert miss")
    });
    assert_eq!(evaluated, 0, "a miss on a declared-index conflict column evaluates nothing, not 8");
    assert_eq!(all_rows(&storage, ITEMS).len(), 9);

    // The first conflict column is not indexed; the second is.
    let mut two = item(4);
    two.insert("note".to_string(), text("n0"));
    two.insert("source_id".to_string(), text("s2"));
    two.insert("n".to_string(), TypedValue::Int(99));
    let (_, evaluated) = counted(&storage, || {
        storage
            .row_store()
            .upsert(ITEMS, two.clone(), &["note".to_string(), "source_id".to_string()])
            .expect("upsert two columns")
    });
    assert!(evaluated <= 2, "the indexed second conflict column supplies the candidates: {evaluated}");
    assert_eq!(count_counted(&storage, ITEMS, &eq("n", TypedValue::Int(99))).0, 1);
}

#[test]
fn upsert_on_primary_key_conflict_evaluates_at_most_the_matching_row() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage
        .open(&SchemaDeclaration::new(
            KIT,
            1,
            vec![TableDeclaration::new(
                CORPUS,
                vec![ColumnDeclaration::text("source_id"), ColumnDeclaration::text("title")],
                vec!["source_id".to_string()],
            )],
        ))
        .expect("open corpus_metadata");
    let rows = storage.row_store();
    let row = |id: &str, title: &str| {
        BTreeMap::from([("source_id".to_string(), text(id)), ("title".to_string(), text(title))])
    };
    for i in 0..8 {
        rows.insert(CORPUS, row(&format!("m{i}"), "t")).expect("insert corpus row");
    }
    let conflict = ["source_id".to_string()];
    let (_, evaluated) = counted(&storage, || rows.upsert(CORPUS, row("m3", "new"), &conflict).expect("hit"));
    assert!(evaluated <= 1, "a primary-key conflict hit evaluates its one candidate: {evaluated}");
    let (_, evaluated) = counted(&storage, || rows.upsert(CORPUS, row("m9", "new"), &conflict).expect("miss"));
    assert_eq!(evaluated, 0, "a primary-key conflict miss evaluates nothing, not 8");
    assert_eq!(rows.count(CORPUS, None).expect("count"), 9);
    let titled = rows
        .query(CORPUS, Some(&StoragePredicate::Eq(col(CORPUS, "title"), text("new"))), &[], None, None)
        .expect("query");
    assert_eq!(titled.len(), 2, "m3 updated in place, m9 inserted");
}
