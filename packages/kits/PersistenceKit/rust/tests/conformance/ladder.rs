//! Migration-ladder fixtures: the nine-operation hop and the short-ladder final stamp.

use persistence_kit::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation,
    StorageError, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use persistence_kit::{Storage, StorageResult};
use super::schema_open::drop_target;

/// One declared hop carrying all nine `SchemaOperation` cases, run on a
/// populated store (PERSISTENCEKIT_SPEC I-7). Version 1 holds `ops_items`
/// (with a column to rename, one to drop, a nullable `name` and a unique
/// index on it) and `ops_doomed`; the hop to version 2 creates `ops_new`,
/// drops `ops_doomed`, adds `score`, renames `note` to `remark`, drops
/// `legacy`, adds a unique index on `remark`, drops the old index, runs a
/// per-backend Custom statement and rebuilds `ops_items` to its declaration
/// (`name` now NOT NULL). Every backend reaches version 2, creates and drops
/// the tables, removes the dropped column, and backfills the added `score`
/// column with its default. InMemory applies rename, index, custom and rebuild
/// as no-ops (it keeps declarations, not DDL), so their effects are asserted on
/// durable backends only.
pub(crate) fn nine_operation_ladder_fixtures<S: Storage + ?Sized>(
    backend: &str, storage: &S, migrate: fn(&S, &SchemaDeclaration) -> StorageResult<()>,
) {
    let durable = backend != "InMemory";
    let kit = "ConformanceNineOperations";
    let ids = |n: &str| vec![n.to_string()];
    let schema_v1 = SchemaDeclaration::new(
        kit,
        1,
        vec![
            TableDeclaration::new(
                "ops_items",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("name").nullable(),
                    ColumnDeclaration::text("note").nullable(),
                    ColumnDeclaration::text("legacy").nullable(),
                ],
                ids("id"),
            ),
            TableDeclaration::new("ops_doomed", vec![ColumnDeclaration::uuid("id")], ids("id")),
        ],
    )
    .with_indices(vec![IndexDeclaration::new("idx_ops_items_name", "ops_items", vec!["name".into()]).unique()]);
    let ops_new = TableDeclaration::new(
        "ops_new",
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label")],
        ids("id"),
    );
    let remark_index =
        IndexDeclaration::new("idx_ops_items_remark", "ops_items", vec!["remark".into()]).unique();
    let schema_v2 = SchemaDeclaration::new(
        kit,
        2,
        vec![
            TableDeclaration::new(
                "ops_items",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("name"),
                    ColumnDeclaration::text("remark").nullable(),
                    ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
                ],
                ids("id"),
            ),
            ops_new.clone(),
        ],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![
            SchemaOperation::CreateTable(ops_new),
            SchemaOperation::DropTable { name: "ops_doomed".into() },
            SchemaOperation::AddColumn {
                table: "ops_items".into(),
                column: ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
            },
            SchemaOperation::RenameColumn {
                table: "ops_items".into(),
                from: "note".into(),
                to: "remark".into(),
            },
            SchemaOperation::DropColumn { table: "ops_items".into(), column_name: "legacy".into() },
            SchemaOperation::AddIndex(remark_index),
            SchemaOperation::DropIndex { name: "idx_ops_items_name".into() },
            // Repairs every NULL name before the rebuild makes it NOT NULL.
            SchemaOperation::Custom {
                sqlite: Some(r#"UPDATE "ops_items" SET "name" = 'custom'"#.into()),
                postgresql: Some(r#"UPDATE "ops_items" SET "name" = 'custom'"#.into()),
            },
            SchemaOperation::RebuildTable { name: "ops_items".into() },
        ],
    }]);

    storage.open(&schema_v1).expect("open at version 1");
    let kept = Uuid::new_v4();
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(kept));
    row.insert("name".into(), TypedValue::Null);
    row.insert("note".into(), TypedValue::Text("n1".into()));
    row.insert("legacy".into(), TypedValue::Text("old".into()));
    storage.row_store().insert("ops_items", row).expect("insert ops_items");
    let mut doomed: BTreeMap<String, TypedValue> = BTreeMap::new();
    doomed.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    storage.row_store().insert("ops_doomed", doomed).expect("insert ops_doomed");

    migrate(storage, &schema_v2).expect("the nine-operation hop");
    assert_eq!(storage.current_schema_version_for(kit).unwrap(), 2, "{backend}: version 2");

    // CreateTable / DropTable.
    let mut fresh: BTreeMap<String, TypedValue> = BTreeMap::new();
    fresh.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    fresh.insert("label".into(), TypedValue::Text("new".into()));
    storage.row_store().insert("ops_new", fresh).expect("ops_new exists");
    assert!(
        storage.row_store().query("ops_doomed", None, &[], None, None).is_err(),
        "{backend}: ops_doomed is dropped"
    );
    // DropColumn.
    let rows = storage.row_store().query("ops_items", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1, "{backend}: the row survives the hop");
    assert!(rows[0].get("legacy").is_none(), "{backend}: legacy is dropped");

    // AddColumn default: an existing row reads the declared default on every
    // backend. InMemory backfills as SQLite does (K-421).
    assert_eq!(rows[0].get("score"), Some(&TypedValue::Int(0)), "{backend}: score default");

    if durable {
        // RenameColumn, Custom.
        assert_eq!(rows[0].get("remark"), Some(&TypedValue::Text("n1".into())), "{backend}: note renamed");
        assert!(rows[0].get("note").is_none(), "{backend}: no note column");
        assert_eq!(rows[0].get("name"), Some(&TypedValue::Text("custom".into())), "{backend}: custom ran");
        let insert = |name: TypedValue, remark: &str| {
            let mut r: BTreeMap<String, TypedValue> = BTreeMap::new();
            r.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
            r.insert("name".into(), name);
            r.insert("remark".into(), TypedValue::Text(remark.into()));
            storage.row_store().insert("ops_items", r)
        };
        // DropIndex: a second 'custom' name is accepted.
        insert(TypedValue::Text("custom".into()), "n2").expect("the unique name index is dropped");
        // AddIndex: a duplicate remark is refused.
        assert!(
            matches!(insert(TypedValue::Text("other".into()), "n1"), Err(StorageError::DuplicateKey { .. })),
            "{backend}: the unique remark index exists"
        );
        // RebuildTable: name is NOT NULL now.
        assert!(insert(TypedValue::Null, "n3").is_err(), "{backend}: name is NOT NULL after the rebuild");
    }
    // A second migrate is a no-op.
    migrate(storage, &schema_v2).expect("second migrate is a no-op");
    assert_eq!(storage.current_schema_version_for(kit).unwrap(), 2);
    storage.close().unwrap();
}

/// A ladder that ends below the declared version still records the declared
/// version (PERSISTENCEKIT_SPEC I-7, final stamp): the store opens at 1, the
/// one hop goes 1 -> 2, the declaration is 3, and the kit reads 3 with the
/// hop's column present.
pub(crate) fn short_ladder_stamp_fixtures<S: Storage + ?Sized>(
    backend: &str, storage: &S, migrate: fn(&S, &SchemaDeclaration) -> StorageResult<()>,
) {
    let kit = "ConformanceShortLadder";
    let table = |cols: Vec<ColumnDeclaration>| {
        TableDeclaration::new("short_items", cols, vec!["id".to_string()])
    };
    let v1 = SchemaDeclaration::new(kit, 1, vec![table(vec![ColumnDeclaration::uuid("id")])]);
    let v3 = SchemaDeclaration::new(
        kit,
        3,
        vec![table(vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note").nullable()])],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: "short_items".into(),
            column: ColumnDeclaration::text("note").nullable(),
        }],
    }]);
    storage.open(&v1).expect("open at 1");
    migrate(storage, &v3).expect("migrate to 3");
    assert_eq!(storage.current_schema_version_for(kit).unwrap(), 3, "{backend}: the declared version is recorded");
    assert!(storage.current_schema_version().unwrap() >= 3, "{backend}: the global key is at least 3");
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    row.insert("note".into(), TypedValue::Text("added".into()));
    storage.row_store().insert("short_items", row).expect("the hop's column exists");
    storage.close().unwrap();
}

pub(crate) fn populated_drop_fixtures<S: Storage + ?Sized>(
    backend: &str, storage: &S, migrate: fn(&S, &SchemaDeclaration) -> StorageResult<()>,
) {
    let schema_v2 = drop_target();
    let schema_v1 = SchemaDeclaration::new(
        "ConformanceFreshDropColumn",
        1,
        vec![TableDeclaration::new(
            "shed_items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::text("note").nullable(),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema_v1).expect("open at version 1");
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    row.insert("name".into(), TypedValue::Text("kept".into()));
    row.insert("note".into(), TypedValue::Text("gone".into()));
    storage.row_store().insert("shed_items", row).expect("insert");
    migrate(storage, &schema_v2).expect("ladder to version 2");
    assert_eq!(
        storage.current_schema_version_for("ConformanceFreshDropColumn").unwrap(),
        2
    );
    let rows = storage
        .row_store()
        .query("shed_items", None, &[], None, None)
        .expect("query");
    assert_eq!(rows.len(), 1, "{backend}: the row survives the drop");
    assert_eq!(rows[0].get("name"), Some(&TypedValue::Text("kept".into())));
    assert!(
        rows[0].get("note").is_none(),
        "{backend}: the dropped column no longer reads back"
    );
    migrate(storage, &schema_v2).expect("second replay is a no-op");
    storage.close().unwrap();
}
