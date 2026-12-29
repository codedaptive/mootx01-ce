//! Setup for the index-against-scan checks: the declared-index and key-index stores and the comparison.

use super::*;

/// `indexed`: text primary key `tag`, nullable text `t` under a declared
/// index. Rows: `a` (t = x), `b` (t = y), `c` (t stored Null), `d` (t absent).
pub(super) fn declared_index_store() -> InMemoryStorage {
    let row = |tag: &str, t: Option<TypedValue>| {
        let mut row = BTreeMap::from([("tag".to_string(), text(tag))]);
        if let Some(t) = t {
            row.insert("t".to_string(), t);
        }
        row
    };
    open_store(
        TableDeclaration::new(
            INDEXED,
            vec![ColumnDeclaration::text("tag"), ColumnDeclaration::text("t").nullable()],
            vec!["tag".to_string()],
        ),
        vec![IndexDeclaration::new("idx_indexed_t", INDEXED, vec!["t".to_string()])],
        vec![
            row("a", Some(text("x"))),
            row("b", Some(text("y"))),
            row("c", Some(TypedValue::Null)),
            row("d", None),
        ],
    )
}

/// `keyed`: nullable text primary key `id`, and a text `tag` naming the row.
/// Rows: `k0`, `k1`, and `nullkey` whose key is stored as Null.
pub(super) fn key_index_store() -> InMemoryStorage {
    let row = |id: TypedValue, tag: &str| {
        BTreeMap::from([("id".to_string(), id), ("tag".to_string(), text(tag))])
    };
    open_store(
        TableDeclaration::new(
            KEYED,
            vec![ColumnDeclaration::text("id").nullable(), ColumnDeclaration::text("tag")],
            vec!["id".to_string()],
        ),
        Vec::new(),
        vec![
            row(text("k0"), "k0"),
            row(text("k1"), "k1"),
            row(TypedValue::Null, "nullkey"),
        ],
    )
}

/// Runs `predicate` and `Or([predicate])` (never answered from an index, so
/// the scan) on stores from `build`: query, count and delete must agree, and
/// the query must return exactly `expected`.
pub(super) fn assert_index_matches_scan(
    build: fn() -> InMemoryStorage,
    table: &str,
    predicate: StoragePredicate,
    expected: &[&str],
) {
    let scan = StoragePredicate::Or(vec![predicate.clone()]);
    let storage = build();
    let store = storage.row_store();
    let query = |p: &StoragePredicate| {
        let rows = store.query(table, Some(p), &[], None, None).expect("query");
        tags(rows.into_iter().map(|row| row.values))
    };
    let indexed_tags = query(&predicate);
    let scanned_tags = query(&scan);
    assert_eq!(indexed_tags, scanned_tags, "query: index vs scan on {predicate:?}");
    assert_eq!(
        store.count(table, Some(&predicate)).expect("count"),
        store.count(table, Some(&scan)).expect("count"),
        "count: index vs scan on {predicate:?}"
    );
    let indexed_removed = build().row_store().delete(table, &predicate).expect("delete");
    let scanned_removed = build().row_store().delete(table, &scan).expect("delete");
    assert_eq!(indexed_removed, scanned_removed, "delete: index vs scan on {predicate:?}");
    assert_eq!(indexed_tags, sorted(expected), "rows matched by {predicate:?}");
    assert_eq!(indexed_removed, expected.len(), "rows deleted by {predicate:?}");
}
