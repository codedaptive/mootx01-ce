use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, Migration, SchemaDeclaration,
    SchemaLedgerVersion, SchemaOperation, SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common::ScratchDir;

fn row(values: &[(&str, TypedValue)]) -> BTreeMap<String, TypedValue> {
    values.iter().map(|(column, value)| (column.to_string(), value.clone())).collect()
}

#[test]
fn reopen_at_same_declared_version_keeps_rows_and_ledger_without_remigrate() {
    let dir = ScratchDir::new("pk-reopen-same-version");
    let configuration = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    );
    let key = vec!["id".to_string()];
    let original_table = TableDeclaration::new(
        "records",
        vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("title"),
            ColumnDeclaration::int("amount"),
            ColumnDeclaration::blob("payload"),
        ],
        key.clone(),
    );
    let current_table = TableDeclaration::new(
        "records",
        vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("title"),
            ColumnDeclaration::int("amount"),
            ColumnDeclaration::blob("payload"),
            ColumnDeclaration::text("note").nullable(),
        ],
        key.clone(),
    );
    let marker_table = TableDeclaration::new(
        "migration_marker",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("runs")],
        key,
    );
    let version_one = SchemaDeclaration::new("ReopenKit", 1, vec![original_table, marker_table.clone()]);
    let version_two = SchemaDeclaration::new("ReopenKit", 2, vec![current_table, marker_table])
        .with_migrations(vec![
            Migration { from_version: 0, to_version: 1, operations: vec![] },
            Migration {
                from_version: 1,
                to_version: 2,
                operations: vec![
                    SchemaOperation::Custom {
                        sqlite: Some("UPDATE migration_marker SET runs = runs + 1 WHERE id = 'hop'".into()),
                        postgresql: None,
                    },
                    SchemaOperation::AddColumn {
                        table: "records".into(),
                        column: ColumnDeclaration::text("note").nullable(),
                    },
                ],
            },
        ]);

    {
        let storage = SqliteStorage::new(configuration.clone()).expect("first storage");
        storage.open(&version_one).expect("open at version 1");
        storage
            .row_store()
            .insert("migration_marker", row(&[("id", TypedValue::Text("hop".into())), ("runs", TypedValue::Int(0))]))
            .expect("insert marker");
        crate::admitted::sqlite(&storage, &version_two).expect("migrate to version 2");
        storage
            .row_store()
            .insert(
                "records",
                row(&[
                    ("id", TypedValue::Text("a".into())),
                    ("title", TypedValue::Text("alpha".into())),
                    ("amount", TypedValue::Int(-17)),
                    ("payload", TypedValue::Blob(vec![0x00, 0x80, 0xff])),
                    ("note", TypedValue::Text("first".into())),
                ]),
            )
            .expect("insert a");
        storage
            .row_store()
            .insert(
                "records",
                row(&[
                    ("id", TypedValue::Text("b".into())),
                    ("title", TypedValue::Text("beta".into())),
                    ("amount", TypedValue::Int(2048)),
                    ("payload", TypedValue::Blob(vec![0xff, 0x00, 0x01, 0x7f])),
                    ("note", TypedValue::Text("second".into())),
                ]),
            )
            .expect("insert b");
        storage.close().expect("close first storage");
    }

    let reopened = SqliteStorage::new(configuration).expect("reopened storage");
    reopened.open(&version_two).expect("reopen at version 2");
    assert_eq!(
        reopened.schema_ledger_version_for("ReopenKit").expect("ledger version"),
        SchemaLedgerVersion::Version(2)
    );
    assert_eq!(reopened.current_schema_version_for("ReopenKit").expect("current version"), 2);

    let rows = reopened.row_store().query("records", None, &[], None, None).expect("query records");
    assert_eq!(rows.len(), 2);
    let find = |id: &str| {
        rows.iter()
            .find(|r| r.get("id") == Some(&TypedValue::Text(id.into())))
            .unwrap_or_else(|| panic!("row {id} is present"))
    };
    let a = find("a");
    assert_eq!(a.get("title"), Some(&TypedValue::Text("alpha".into())));
    assert_eq!(a.get("amount"), Some(&TypedValue::Int(-17)));
    assert_eq!(a.get("payload"), Some(&TypedValue::Blob(vec![0x00, 0x80, 0xff])));
    assert_eq!(a.get("note"), Some(&TypedValue::Text("first".into())));
    let b = find("b");
    assert_eq!(b.get("title"), Some(&TypedValue::Text("beta".into())));
    assert_eq!(b.get("amount"), Some(&TypedValue::Int(2048)));
    assert_eq!(b.get("payload"), Some(&TypedValue::Blob(vec![0xff, 0x00, 0x01, 0x7f])));
    assert_eq!(b.get("note"), Some(&TypedValue::Text("second".into())));

    let markers = reopened.row_store().query("migration_marker", None, &[], None, None).expect("query markers");
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].get("runs"), Some(&TypedValue::Int(1)));
    reopened.close().expect("close reopened storage");
}
