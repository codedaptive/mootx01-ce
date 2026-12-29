//! Setup for the SQLite nesting tests: the SQLite fixture and the migration hop ladders.

use super::*;

pub(super) fn sqlite_fixture() -> Fixture {
    fixture(Backend::Sqlite)
}

pub(super) fn hop_v1() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "foreign-write-gate-hop",
        1,
        vec![TableDeclaration::new(
            "hop_items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// v2 adds `hop_items.extra`; with `failing`, a second operation in the same
/// hop then fails.
pub(super) fn hop_v2(failing: bool) -> SchemaDeclaration {
    use persistence_kit::{Migration, SchemaOperation};
    let mut ops = vec![SchemaOperation::AddColumn {
        table: "hop_items".into(),
        column: ColumnDeclaration::text("extra"),
    }];
    if failing {
        ops.push(SchemaOperation::Custom {
            sqlite: Some("INSERT INTO no_such_table VALUES (1)".into()),
            postgresql: None,
        });
    }
    SchemaDeclaration::new(
        "foreign-write-gate-hop",
        2,
        vec![TableDeclaration::new(
            "hop_items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val"), ColumnDeclaration::text("extra")],
            vec!["id".to_string()],
        )],
    )
    .with_migrations(vec![Migration { from_version: 1, to_version: 2, operations: ops }])
}

pub(super) fn has_extra_column(storage: &dyn Storage) -> bool {
    storage
        .row_store()
        .insert(
            "hop_items",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("val".to_string(), TypedValue::Text("probe".into())),
                ("extra".to_string(), TypedValue::Text("x".into())),
            ]),
        )
        .is_ok()
}
