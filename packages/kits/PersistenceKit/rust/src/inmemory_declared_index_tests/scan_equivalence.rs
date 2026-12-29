// codechi:test zit
//! Other shapes still scan, and every indexed shape returns what the scan returns.

use super::scan_helpers::{all_rows, count_counted, notice_lines, notices, query_counted, query_rows, scan};
use super::support::{ITEMS, Row, col, eq, items_store, text};
use crate::observer::StorageEvent;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;

// ─────────────────────────────────────────────────────────────────
// Still-scan pins: every other shape evaluates all rows
// ─────────────────────────────────────────────────────────────────

#[test]
fn other_shapes_on_an_indexed_column_still_scan() {
    let storage = items_store();
    let s1 = || eq("source_id", text("s1"));
    let shapes = vec![
        ("Or", StoragePredicate::Or(vec![s1()])),
        ("Not", StoragePredicate::Not(Box::new(s1()))),
        ("Neq", StoragePredicate::Neq(col(ITEMS, "source_id"), text("s1"))),
        ("Lt", StoragePredicate::Lt(col(ITEMS, "source_id"), text("s1"))),
        ("Eq Int", eq("source_id", TypedValue::Int(1))),
        ("Eq Null", eq("source_id", TypedValue::Null)),
        ("LikePattern", StoragePredicate::LikePattern(col(ITEMS, "source_id"), "s1%".to_string(), None)),
        ("In with Null", StoragePredicate::In(col(ITEMS, "source_id"), vec![text("s1"), TypedValue::Null])),
        ("IsNotNull", StoragePredicate::IsNotNull(col(ITEMS, "source_id"))),
        ("Eq non-indexed", eq("note", text("n0"))),
    ];
    for (name, p) in shapes {
        let (_, evaluated) = query_counted(&storage, &p);
        assert_eq!(evaluated, 8, "{name} scans every row");
        let (_, evaluated) = count_counted(&storage, ITEMS, &p);
        assert_eq!(evaluated, 8, "{name} count scans every row");
    }
}

// ─────────────────────────────────────────────────────────────────
// Equivalence with the scan
// ─────────────────────────────────────────────────────────────────

fn indexed_shapes() -> Vec<StoragePredicate> {
    vec![
        eq("source_id", text("s1")),
        eq("b", text("b1")),
        eq("a", text("a0")),
        eq("id", text("i3")),
        eq("source_id", text("none")),
        StoragePredicate::In(col(ITEMS, "source_id"), vec![text("s2"), text("s0")]),
        StoragePredicate::In(col(ITEMS, "source_id"), Vec::new()),
        StoragePredicate::Literal(Box::new(eq("a", text("a1")))),
        StoragePredicate::And(vec![eq("note", text("n0")), eq("source_id", text("s1"))]),
        StoragePredicate::And(vec![eq("a", text("a1")), eq("b", text("b3"))]),
    ]
}

#[test]
fn query_and_count_on_indexed_shapes_equal_the_scan() {
    let storage = items_store();
    let order = [OrderClause::ascending(col(ITEMS, "note"))];
    for p in indexed_shapes() {
        assert_eq!(query_rows(&storage, ITEMS, &p), query_rows(&storage, ITEMS, &scan(&p)), "query {p:?}");
        let page = |q: &StoragePredicate| -> Vec<Row> {
            storage
                .row_store()
                .query(ITEMS, Some(q), &order, Some(2), Some(1))
                .expect("paged query")
                .into_iter()
                .map(|row| row.values)
                .collect()
        };
        assert_eq!(page(&p), page(&scan(&p)), "ordered, limited, offset query {p:?}");
        let rows = storage.row_store();
        assert_eq!(rows.count(ITEMS, Some(&p)).expect("count"), rows.count(ITEMS, Some(&scan(&p))).expect("count"), "count {p:?}");
    }
}

#[test]
fn update_and_delete_on_indexed_shapes_equal_the_scan() {
    for p in indexed_shapes() {
        let indexed = items_store();
        let scanned = items_store();
        let indexed_rx = notices(&indexed, ITEMS, StorageEvent::Update);
        let scanned_rx = notices(&scanned, ITEMS, StorageEvent::Update);
        let set = BTreeMap::from([("note".to_string(), text("u"))]);
        let a = indexed.row_store().update(ITEMS, set.clone(), &p).expect("indexed update");
        let b = scanned.row_store().update(ITEMS, set, &scan(&p)).expect("scanned update");
        assert_eq!(a, b, "update count {p:?}");
        assert_eq!(notice_lines(&indexed_rx), notice_lines(&scanned_rx), "update notifications {p:?}");
        assert_eq!(all_rows(&indexed, ITEMS), all_rows(&scanned, ITEMS), "rows after update {p:?}");

        let indexed = items_store();
        let scanned = items_store();
        let indexed_rx = notices(&indexed, ITEMS, StorageEvent::Delete);
        let scanned_rx = notices(&scanned, ITEMS, StorageEvent::Delete);
        let a = indexed.row_store().delete(ITEMS, &p).expect("indexed delete");
        let b = scanned.row_store().delete(ITEMS, &scan(&p)).expect("scanned delete");
        assert_eq!(a, b, "delete count {p:?}");
        assert_eq!(notice_lines(&indexed_rx), notice_lines(&scanned_rx), "delete notifications {p:?}");
        assert_eq!(all_rows(&indexed, ITEMS), all_rows(&scanned, ITEMS), "rows after delete {p:?}");
    }
}
