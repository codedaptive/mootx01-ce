// codechi:test zit
use std::collections::BTreeMap;

use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use uuid::Uuid;

struct TempDb {
    path: String,
}
impl TempDb {
    fn new() -> Self {
        let name = format!("rebuild_table_{}.db", Uuid::new_v4().simple());
        TempDb { path: std::env::temp_dir().join(name).to_string_lossy().into_owned() }
    }
}
impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in &["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", self.path, suffix));
        }
    }
}

fn notes(when_nullable: bool) -> TableDeclaration {
    let when = if when_nullable {
        ColumnDeclaration::timestamp("when").nullable()
    } else {
        ColumnDeclaration::timestamp("when")
    };
    TableDeclaration {
        name: "notes".to_string(),
        columns: vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body"), when],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}

fn body_index() -> IndexDeclaration {
    let mut index = IndexDeclaration::new("idx_notes_body", "notes", vec!["body".to_string()]);
    index.unique = true;
    index
}

fn row(id: &str, body: &str, when: Option<&str>) -> BTreeMap<String, TypedValue> {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text(id.to_string()));
    values.insert("body".to_string(), TypedValue::Text(body.to_string()));
    if let Some(when) = when {
        values.insert("when".to_string(), TypedValue::Text(when.to_string()));
    }
    values
}

#[test]
fn rebuild_carries_rows_holds_the_constraint_restores_the_index_and_repeats_as_a_no_op() {
    let db = TempDb::new();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.path.clone(), busy_timeout_secs: 5.0 },
    );
    let storage = SqliteStorage::new(config).expect("sqlite storage");
    let v1 = SchemaDeclaration::new("RebuildKit", 1, vec![notes(true)]).with_indices(vec![body_index()]);
    storage.open(&v1).expect("open v1");
    let store = storage.row_store();
    store.insert("notes", row("a", "first", Some("2024-01-01T00:00:00Z"))).expect("a");
    store.insert("notes", row("b", "second", Some("2024-06-01T00:00:00Z"))).expect("b");
    store.insert("notes", row("c", "third", None)).expect("c");

    let repair = "UPDATE \"notes\" SET \"when\" = '2000-01-01T00:00:00Z' WHERE \"when\" IS NULL";
    let v2 = SchemaDeclaration::new("RebuildKit", 2, vec![notes(false)])
        .with_indices(vec![body_index()])
        .with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![
                SchemaOperation::Custom { sqlite: Some(repair.to_string()), postgresql: Some(repair.to_string()) },
                SchemaOperation::RebuildTable { name: "notes".to_string() },
            ],
        }]);
    crate::admitted::sqlite(&storage, &v2).expect("migrate to v2");
    assert_eq!(storage.current_schema_version_for("RebuildKit").expect("version"), 2);

    let rows = store.query("notes", None, &[], None, None).expect("rows");
    assert_eq!(rows.len(), 3);
    let a = rows.iter().find(|r| r.get("id") == Some(&TypedValue::Text("a".into()))).expect("a");
    assert_eq!(a.get("body"), Some(&TypedValue::Text("first".into())));
    let c = rows.iter().find(|r| r.get("id") == Some(&TypedValue::Text("c".into()))).expect("c");
    assert!(!matches!(c.get("when"), None | Some(TypedValue::Null)), "the repaired row carries a value: {c:?}");

    assert!(store.insert("notes", row("d", "fourth", None)).is_err(), "NULL when must be refused");
    assert!(store.insert("notes", row("e", "first", Some("2024-01-01T00:00:00Z"))).is_err(), "duplicate body must be refused");

    let v3 = SchemaDeclaration::new("RebuildKit", 3, vec![notes(false)])
        .with_indices(vec![body_index()])
        .with_migrations(vec![Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::RebuildTable { name: "notes".to_string() }],
        }]);
    crate::admitted::sqlite(&storage, &v3).expect("migrate to v3");
    assert_eq!(store.count("notes", None).expect("count"), 3);
}
