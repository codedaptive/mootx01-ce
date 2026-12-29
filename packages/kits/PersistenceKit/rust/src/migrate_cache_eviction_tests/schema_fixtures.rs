//! Schema fixtures: the `items` declarations at v1, v2 and a broken v3, the drop-note hop, the seed row and its key predicate.

use super::*;

pub(super) const KIT_ID: &str = "migrate-evict";

/// `items` with a key, a value and a nullable `note` that a later hop drops.
/// `note` is neither the key nor indexed, so SQLite's DROP COLUMN accepts it.
pub(super) fn items_table(with_note: bool) -> TableDeclaration {
    let mut columns = vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")];
    if with_note {
        columns.push(ColumnDeclaration::text("note").nullable());
    }
    TableDeclaration::new("items", columns, vec!["id".to_string()])
}

pub(super) fn items_v1() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 1, vec![items_table(true)])
}

pub(super) fn drop_note_hop() -> Migration {
    Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropColumn {
            table: "items".to_string(),
            column_name: "note".to_string(),
        }],
    }
}

/// Version 2: `note` dropped by the 1 -> 2 hop.
pub(super) fn items_v2() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 2, vec![items_table(false)])
        .with_migrations(vec![drop_note_hop()])
}

/// Version 3 whose second hop cannot apply: `no_such_table` is not declared, so
/// the 2 -> 3 AddColumn fails after the 1 -> 2 DropColumn has run.
pub(super) fn items_v3_broken() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 3, vec![items_table(false)]).with_migrations(vec![
        drop_note_hop(),
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::AddColumn {
                table: "no_such_table".to_string(),
                column: ColumnDeclaration::text("x").nullable(),
            }],
        },
    ])
}

pub(super) fn seed_row(id: Uuid) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text("kept".to_string())),
        ("note".to_string(), TypedValue::Text("stale-note".to_string())),
    ])
}

pub(super) fn id_predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))
}

/// Row `id` as read through `rows`. Panics unless exactly one row answers.
pub(super) fn read_row(rows: &dyn RowStore, id: Uuid) -> StorageRow {
    let mut found = rows
        .query("items", Some(&id_predicate(id)), &[], None, None)
        .expect("query by id");
    assert_eq!(found.len(), 1, "row {id} is present exactly once");
    found.remove(0)
}
