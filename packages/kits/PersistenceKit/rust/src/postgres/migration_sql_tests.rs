// codechi:test zit
//! The SQL each declared migration operation issues on PostgreSQL, against the shared fixture.

use super::*;
use crate::schema::{ColumnDeclaration, SchemaOperation};

/// label -> the fixture's statements in index order; `None` for 'error'.
fn fixture() -> Vec<(String, Option<Vec<String>>)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/postgres_migration_sql.tsv");
    let mut out: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for line in std::fs::read_to_string(path).expect("shared fixture").split('\n') {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 3, "fixture row has three fields: {line}");
        if out.last().map(|(l, _)| l.as_str()) != Some(f[0]) {
            out.push((f[0].to_string(), Some(Vec::new())));
        }
        let entry = &mut out.last_mut().unwrap().1;
        match f[2] {
            "error" => *entry = None,
            "-" => {}
            sql => {
                let statements = entry.as_mut().expect("statement after error");
                assert_eq!(f[1], statements.len().to_string(), "index order: {line}");
                statements.push(sql.replace("\\n", "\n"));
            }
        }
    }
    out
}

/// The table `rebuild_table` names: two non-nullable columns and one
/// nullable one. The other cases do not read the schema.
fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "MigrationSQL",
        2,
        vec![TableDeclaration::new(
            "mig_items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::text("note").nullable(),
            ],
            vec!["id".to_string()],
        )],
    )
}

/// The operation each fixture label names.
fn operation(label: &str) -> SchemaOperation {
    match label {
        "create_table" => SchemaOperation::CreateTable(
            TableDeclaration::new(
                "mig_new",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("label").with_default(TypedValue::Text("it's".into())),
                    ColumnDeclaration::int("score").nullable(),
                    ColumnDeclaration::bool_col("flag").with_default(TypedValue::Bool(true)),
                    // A timestamp default is NULL here.
                    ColumnDeclaration::timestamp("seen_at")
                        .nullable()
                        .with_default(TypedValue::Timestamp(0)),
                ],
                vec!["id".to_string()],
            )
            .append_only(),
        ),
        "drop_table" => SchemaOperation::DropTable { name: "mig_old".into() },
        "add_column" => SchemaOperation::AddColumn {
            table: "mig_items".into(),
            column: ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
        },
        "add_column_nullable" => SchemaOperation::AddColumn {
            table: "mig_items".into(),
            column: ColumnDeclaration::text("tag").nullable(),
        },
        // The bitmap factory carries a 0 default in both ports.
        "add_column_bitmap" => SchemaOperation::AddColumn {
            table: "mig_items".into(),
            column: ColumnDeclaration::bitmap("flags"),
        },
        "add_column_float" => SchemaOperation::AddColumn {
            table: "mig_items".into(),
            column: ColumnDeclaration::float("weight").with_default(TypedValue::Float(0.5)),
        },
        "drop_column" => SchemaOperation::DropColumn {
            table: "mig_items".into(),
            column_name: "note".into(),
        },
        "rename_column" => SchemaOperation::RenameColumn {
            table: "mig_items".into(),
            from: "note".into(),
            to: "remark".into(),
        },
        "add_index" => SchemaOperation::AddIndex(
            IndexDeclaration::new("idx_mig_items_name_note", "mig_items", vec!["name".into(), "note".into()])
                .unique(),
        ),
        "drop_index" => SchemaOperation::DropIndex { name: "idx_mig_old".into() },
        "custom" => SchemaOperation::Custom {
            sqlite: Some("UPDATE mig_items SET name = 'sqlite'".into()),
            postgresql: Some("UPDATE \"mig_items\" SET \"name\" = 'pg'".into()),
        },
        "custom_sqlite_only" => SchemaOperation::Custom {
            sqlite: Some("UPDATE mig_items SET name = 'sqlite'".into()),
            postgresql: None,
        },
        "rebuild_table" => SchemaOperation::RebuildTable { name: "mig_items".into() },
        "rebuild_table_undeclared" => SchemaOperation::RebuildTable { name: "mig_ghost".into() },
        other => panic!("fixture label without an operation: {other}"),
    }
}

/// Every one of the nine operations, as the fixture states it.
#[test]
fn every_operation_issues_the_swift_statements() {
    let rows = fixture();
    let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
    for kind in [
        "create_table", "drop_table", "add_column", "drop_column", "rename_column",
        "add_index", "drop_index", "custom", "rebuild_table",
    ] {
        assert!(labels.contains(&kind), "fixture covers {kind}");
    }
    for (label, expected) in &rows {
        let got = migration_operation_sql(&operation(label), &schema());
        match expected {
            Some(statements) => assert_eq!(&got.expect(label), statements, "{label}"),
            None => assert!(
                matches!(got, Err(StorageError::InvalidQuery { .. })),
                "{label}: an undeclared table is refused, got {got:?}"
            ),
        }
    }
}

/// The fresh-table DDL carries a declared default.
#[test]
fn create_table_emits_declared_defaults() {
    let decl = TableDeclaration::new(
        "t",
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::bitmap("flags")],
        vec!["id".to_string()],
    );
    assert_eq!(
        create_table_sql(&decl),
        "CREATE TABLE IF NOT EXISTS \"t\" (\n  \"id\" UUID NOT NULL,\n  \"flags\" BIGINT NOT NULL DEFAULT 0,\n  PRIMARY KEY (\"id\")\n)"
    );
}

/// JSON and JSONB decode to their text; a JSONB version other than 1 and
/// text that is not UTF-8 are errors, which `read_value` raises.
#[test]
fn json_text_decodes_json_and_jsonb() {
    use postgres::types::{FromSql, Type};
    assert_eq!(JsonText::from_sql(&Type::JSON, br#"{"a":1}"#).unwrap().0, r#"{"a":1}"#);
    assert_eq!(JsonText::from_sql(&Type::JSONB, b"\x01[1,2]").unwrap().0, "[1,2]");
    assert_eq!(JsonText::from_sql(&Type::TEXT, b"{}").unwrap().0, "{}");
    assert!(JsonText::from_sql(&Type::JSONB, b"\x02[1]").is_err());
    assert!(JsonText::from_sql(&Type::JSONB, b"").is_err());
    assert!(JsonText::from_sql(&Type::JSON, b"\xff").is_err());
    assert!(JsonText::accepts(&Type::JSONB) && JsonText::accepts(&Type::JSON));
    assert!(!JsonText::accepts(&Type::BYTEA) && !JsonText::accepts(&Type::INT8));
}
