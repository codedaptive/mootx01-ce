// codechi:test zit
//! Row CRUD: insert, query by predicate, ordering, pagination, upsert, update, delete and the empty projection.

use super::*;

#[test]
fn insert_and_query_roundtrip() {
    let s = make_storage();
    let rows = s.row_store();
    let id = Uuid::new_v4();
    let handle = rows
        .insert("drawers", drawer_row(id, "hello", 0b1010, 5))
        .unwrap();
    assert_eq!(handle.key, id);

    let results = rows.query("drawers", None, &[], None, None).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].get("content"),
        Some(&TypedValue::Text("hello".into()))
    );
}

#[test]
fn predicate_filters_rows() {
    let s = make_storage();
    let rows = s.row_store();
    for (i, content) in ["alpha", "beta", "gamma", "delta"].iter().enumerate() {
        rows.insert(
            "drawers",
            drawer_row(Uuid::new_v4(), content, 0, i as i64 + 1),
        )
        .unwrap();
    }
    let predicate = StoragePredicate::Gt(Column::new("drawers", "priority"), TypedValue::Int(2));
    let results = rows
        .query("drawers", Some(&predicate), &[], None, None)
        .unwrap();
    assert_eq!(results.len(), 2);
}

#[test]
fn order_by_priority_ascending() {
    let s = make_storage();
    let rows = s.row_store();
    for (i, name) in ["z", "a", "m"].iter().enumerate() {
        rows.insert("drawers", drawer_row(Uuid::new_v4(), name, 0, 3 - i as i64))
            .unwrap();
    }
    let order = vec![OrderClause::new(
        Column::new("drawers", "priority"),
        OrderDirection::Ascending,
    )];
    let results = rows.query("drawers", None, &order, None, None).unwrap();
    assert_eq!(results.len(), 3);
    let priorities: Vec<i64> = results
        .iter()
        .filter_map(|r| match r.get("priority") {
            Some(TypedValue::Int(p)) => Some(*p),
            _ => None,
        })
        .collect();
    assert_eq!(priorities, vec![1, 2, 3]);
}

#[test]
fn limit_and_offset_paginates() {
    let s = make_storage();
    let rows = s.row_store();
    for i in 0..10 {
        rows.insert(
            "drawers",
            drawer_row(Uuid::new_v4(), &format!("doc-{}", i), 0, i),
        )
        .unwrap();
    }
    let order = vec![OrderClause::new(
        Column::new("drawers", "priority"),
        OrderDirection::Ascending,
    )];
    let page = rows
        .query("drawers", None, &order, Some(3), Some(2))
        .unwrap();
    assert_eq!(page.len(), 3);
    let priorities: Vec<i64> = page
        .iter()
        .filter_map(|r| match r.get("priority") {
            Some(TypedValue::Int(p)) => Some(*p),
            _ => None,
        })
        .collect();
    assert_eq!(priorities, vec![2, 3, 4]);
}

#[test]
fn upsert_updates_on_conflict() {
    let s = make_storage();
    let rows = s.row_store();
    let id = Uuid::new_v4();
    rows.upsert(
        "drawers",
        drawer_row(id, "first", 0, 1),
        &["id".to_string()],
    )
    .unwrap();
    rows.upsert(
        "drawers",
        drawer_row(id, "second", 0, 2),
        &["id".to_string()],
    )
    .unwrap();
    let results = rows.query("drawers", None, &[], None, None).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].get("content"),
        Some(&TypedValue::Text("second".into()))
    );
}

#[test]
fn update_predicate_modifies_matching() {
    let s = make_storage();
    let rows = s.row_store();
    for i in 0..5 {
        rows.insert(
            "drawers",
            drawer_row(Uuid::new_v4(), &format!("d-{}", i), 0, i),
        )
        .unwrap();
    }
    let predicate = StoragePredicate::Gte(Column::new("drawers", "priority"), TypedValue::Int(3));
    let mut updates = BTreeMap::new();
    updates.insert("flags".to_string(), TypedValue::Bitmap(0xFF));
    let changed = rows.update("drawers", updates, &predicate).unwrap();
    assert_eq!(changed, 2);
    let high_priority = rows
        .query("drawers", Some(&predicate), &[], None, None)
        .unwrap();
    for r in high_priority {
        assert_eq!(r.get("flags"), Some(&TypedValue::Bitmap(0xFF)));
    }
}

#[test]
fn delete_removes_matching_rows() {
    let s = make_storage();
    let rows = s.row_store();
    for i in 0..5 {
        rows.insert(
            "drawers",
            drawer_row(Uuid::new_v4(), &format!("d-{}", i), 0, i),
        )
        .unwrap();
    }
    let predicate = StoragePredicate::Lt(Column::new("drawers", "priority"), TypedValue::Int(2));
    let removed = rows.delete("drawers", &predicate).unwrap();
    assert_eq!(removed, 2);
    let remaining = rows.count("drawers", None).unwrap();
    assert_eq!(remaining, 3);
}

/// S-171: an empty projection list is a full read, as `None` is. The in-memory
/// store's `query_projected` override answers an empty list with its full-row
/// `query`, before any declaration check, so every column comes back. The check
/// pins the rule that the SQLite and PostgreSQL stores also follow.
#[test]
fn projected_read_with_empty_columns_returns_full_rows() {
    let s = make_storage();
    let rows = s.row_store();
    let id = Uuid::new_v4();
    rows.insert("drawers", drawer_row(id, "body", 0b1, 7)).expect("insert");
    let read = rows
        .query_projected("drawers", &[], None, &[], None, None)
        .expect("empty projection");
    assert_eq!(read.len(), 1, "the one row comes back");
    let mut keys: Vec<&str> = read[0].values.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["content", "flags", "id", "priority"],
        "an empty projection returns every column, as a full read does"
    );
    assert_eq!(read[0].get("content"), Some(&TypedValue::Text("body".into())));
    assert_eq!(read[0].get("priority"), Some(&TypedValue::Int(7)));
}
