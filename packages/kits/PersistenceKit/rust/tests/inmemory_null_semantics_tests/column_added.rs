// codechi:test zit
//! A column added by a migration reads as NULL and is UNKNOWN for comparisons.

use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use super::*;

// ─────────────────────────────────────────────────────────────────
// A column added by a migration
// ─────────────────────────────────────────────────────────────────

/// A nullable column added by `AddColumn` is absent from every row written
/// before the migration, and each such row is UNKNOWN for a comparison on it.
/// A row written after it, holding an explicit Null, is UNKNOWN too.
#[test]
fn column_added_later_is_unknown_for_comparisons() {
    const ITEMS: &str = "items";
    let w = || Column::new(ITEMS, "w");
    let id_only = TableDeclaration::new(
        ITEMS,
        vec![ColumnDeclaration::text("id")],
        vec!["id".to_string()],
    );
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage
        .open(&SchemaDeclaration::new(KIT, 1, vec![id_only]))
        .expect("open schema at version 1");
    for id in ["r1", "r2"] {
        storage
            .row_store()
            .insert(ITEMS, BTreeMap::from([("id".to_string(), text(id))]))
            .expect("insert row before the migration");
    }
    let added = ColumnDeclaration::int("w").nullable();
    let version_2 = TableDeclaration::new(
        ITEMS,
        vec![ColumnDeclaration::text("id"), added.clone()],
        vec!["id".to_string()],
    );
    let migration = Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: ITEMS.to_string(),
            column: added,
        }],
    };
    inmemory_run_admitted_ladder(&storage, &SchemaDeclaration::new(KIT, 2, vec![version_2]).with_migrations(vec![migration]))
        .expect("migrate version 1 to version 2");
    storage
        .row_store()
        .insert(
            ITEMS,
            BTreeMap::from([
                ("id".to_string(), text("r3")),
                ("w".to_string(), TypedValue::Null),
            ]),
        )
        .expect("insert row with an explicit Null");

    let matched = |predicate: &StoragePredicate| -> Vec<String> {
        let mut ids: Vec<String> = storage
            .row_store()
            .query(ITEMS, Some(predicate), &[], None, None)
            .expect("query")
            .iter()
            .filter_map(|row| match row.get("id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            })
            .collect();
        ids.sort();
        ids
    };
    assert_eq!(
        matched(&StoragePredicate::IsNull(w())),
        sorted(&["r1", "r2", "r3"]),
        "the added column reads as NULL on every row"
    );
    assert_eq!(
        matched(&StoragePredicate::Neq(w(), TypedValue::Int(1))),
        Vec::<String>::new(),
        "neq on the absent column is UNKNOWN"
    );
    assert_eq!(
        matched(&StoragePredicate::Eq(w(), TypedValue::Null)),
        Vec::<String>::new(),
        "eq to NULL is UNKNOWN"
    );
    assert_eq!(
        matched(&StoragePredicate::Lt(w(), TypedValue::Int(1))),
        Vec::<String>::new(),
        "lt on the absent column is UNKNOWN"
    );
    assert_eq!(
        matched(&not(StoragePredicate::Eq(w(), TypedValue::Int(1)))),
        Vec::<String>::new(),
        "not over UNKNOWN is UNKNOWN"
    );
    assert_eq!(
        storage
            .row_store()
            .count(ITEMS, Some(&StoragePredicate::Neq(w(), TypedValue::Int(1))))
            .expect("count"),
        0,
        "count agrees with query"
    );
}
