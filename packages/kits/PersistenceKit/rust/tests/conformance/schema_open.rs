//! Schema-open fixtures: plain open, idempotent AddColumn and DropColumn on a fresh open, multi-kit reads.

use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::conformance_support::{Factory, test_schema};

pub(super) fn schema_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");
    assert_eq!(
        storage.current_schema_version().unwrap(),
        1,
        "{backend}: schema version after open"
    );
    storage.close().unwrap();
}

pub(super) fn fresh_open_add_column_idempotent_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    let schema_v2 = SchemaDeclaration::new(
        "ConformanceFreshAddColumn",
        2,
        vec![TableDeclaration::new(
            "fresh_items",
            // Latest schema already carries the column the migration adds.
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::text("note").nullable(),
            ],
            vec!["id".to_string()],
        )],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: "fresh_items".to_string(),
            column: ColumnDeclaration::text("note").nullable(),
        }],
    }]);
    // Direct open on a brand-new store — must succeed, not throw "duplicate column".
    storage.open(&schema_v2).expect("fresh open with addColumn migration must succeed");
    assert_eq!(
        storage.current_schema_version_for("ConformanceFreshAddColumn").unwrap(),
        2,
        "{backend}: fresh open with addColumn migration reaches version 2"
    );
    storage.close().unwrap();
}

pub(super) fn fresh_open_drop_column_idempotent_fixtures(backend: &str, factory: &Factory) {
    let schema_v2 = drop_target();
    let fresh = factory();
    fresh
        .open(&schema_v2)
        .expect("fresh open with DropColumn migration must succeed");
    assert_eq!(
        fresh.current_schema_version_for("ConformanceFreshDropColumn").unwrap(),
        2,
        "{backend}: fresh open with DropColumn migration reaches version 2"
    );
    fresh.close().unwrap();
}

pub(super) fn drop_target() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ConformanceFreshDropColumn",
        2,
        vec![TableDeclaration::new(
            "shed_items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")],
            vec!["id".to_string()],
        )],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropColumn {
            table: "shed_items".to_string(),
            column_name: "note".to_string(),
        }],
    }])
}

/// Two kits on one storage: after kit B opens, kit A's rows still read back
/// with their typed values. A backend that kept only the last declaration
/// would read kit A's table with no column list or types.
pub(super) fn multi_kit_read_fixtures(backend: &str, factory: &Factory) {
    let a = SchemaDeclaration::new(
        "ConformanceReadKitA",
        1,
        vec![TableDeclaration::new(
            "mk_a_items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label"), ColumnDeclaration::timestamp("at")],
            vec!["id".to_string()],
        )],
    );
    let b = SchemaDeclaration::new(
        "ConformanceReadKitB",
        1,
        vec![TableDeclaration::new(
            "mk_b_items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::int("count")],
            vec!["id".to_string()],
        )],
    );
    let storage = factory();
    storage.open(&a).expect("open kit A");
    let id = Uuid::new_v4();
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(id));
    row.insert("label".into(), TypedValue::Text("kept".into()));
    row.insert("at".into(), TypedValue::Timestamp(1_700_000_000_123));
    storage.row_store().insert("mk_a_items", row).expect("insert kit A");
    storage.open(&b).expect("open kit B");
    let rows = storage.row_store().query("mk_a_items", None, &[], None, None).expect("query kit A after kit B");
    assert_eq!(rows.len(), 1, "{backend}: kit A's row");
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Uuid(id)), "{backend}: id");
    assert_eq!(rows[0].get("label"), Some(&TypedValue::Text("kept".into())), "{backend}: label");
    assert_eq!(rows[0].get("at"), Some(&TypedValue::Timestamp(1_700_000_000_123)), "{backend}: at");
    storage.close().unwrap();
}
