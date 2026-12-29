// codechi:test zit
use super::decode_bound_statement::decode_bound_statement;
use super::decode_column_declaration::decode_column_declaration;
use super::decode_column_type::decode_column_type;
use super::decode_generated_column::decode_generated_column;
use super::decode_index_declaration::decode_index_declaration;
use super::decode_migration::decode_migration;
use super::decode_schema_declaration::decode_schema_declaration;
use super::decode_schema_operation::decode_schema_operation;
use super::decode_table_declaration::decode_table_declaration;
use super::decode_typed_value::decode_typed_value;
use super::hex_blob::HexBlob;
use super::storage_error_case::storage_error_case;
use crate::*;
use rusqlite::types::Value as SqlValue;
use serde_json::{json, Value};

const BOOLEANS: &str = "booleans are bitmap integers: use 0 or 1";

fn refused<T: std::fmt::Debug>(result: StorageResult<T>) -> String {
    match result {
        Err(StorageError::InvalidQuery { detail }) => detail,
        other => panic!("expected InvalidQuery, got {other:?}"),
    }
}

fn check_refusals<T: std::fmt::Debug>(decode: fn(&Value, &str) -> StorageResult<T>, rows: &[(Value, &str, &str)]) {
    for (input, key_path, text) in rows {
        let detail = refused(decode(input, "p"));
        assert!(detail.starts_with(&format!("{key_path}: ")), "{input}: {detail}");
        assert!(detail.contains(text), "{input}: {detail}");
    }
}

fn expr(kind: &str, left: GeneratedExpression, right: GeneratedExpression) -> GeneratedExpression {
    let (l, r) = (Box::new(left), Box::new(right));
    match kind {
        "bit_and" => GeneratedExpression::BitAnd(l, r),
        "bit_or" => GeneratedExpression::BitOr(l, r),
        "bit_xor" => GeneratedExpression::BitXor(l, r),
        "equal" => GeneratedExpression::Equal(l, r),
        _ => GeneratedExpression::NotEqual(l, r),
    }
}

#[test]
fn decode_column_type_rows() {
    let rows = [
        ("uuid", ColumnType::Uuid), ("bitmap", ColumnType::Bitmap), ("text", ColumnType::Text),
        ("timestamp", ColumnType::Timestamp), ("float", ColumnType::Float), ("int", ColumnType::Int),
        ("bool", ColumnType::Bool), ("blob", ColumnType::Blob), ("json", ColumnType::Json),
        ("hlc", ColumnType::Hlc), ("fingerprint", ColumnType::Fingerprint),
    ];
    for (name, expected) in rows {
        assert_eq!(decode_column_type(&json!(name), "p").unwrap(), expected, "{name}");
    }
    assert_eq!(
        refused(decode_column_type(&json!("varchar"), "schema.tables[0].columns[1].type")),
        "schema.tables[0].columns[1].type: unknown column type \"varchar\""
    );
    check_refusals(decode_column_type, &[(json!(1), "p", "expected a string")]);
}

#[test]
fn decode_typed_value_rows() {
    let uuid = "6f1c2c1e-8f43-4c6b-9a43-2a4f4f0e9b11";
    let rows = [
        (json!(null), TypedValue::Null),
        (json!({"int": -7}), TypedValue::Int(-7)),
        (json!({"bitmap": 5}), TypedValue::Bitmap(5)),
        (json!({"bool": 1}), TypedValue::Bool(true)),
        (json!({"bool": 0}), TypedValue::Bool(false)),
        (json!({"float": 1.5}), TypedValue::Float(1.5)),
        (json!({"text": "a"}), TypedValue::Text("a".into())),
        (json!({"blob": "00aBfF"}), TypedValue::Blob(vec![0x00, 0xab, 0xff])),
        (json!({"uuid": uuid}), TypedValue::Uuid(uuid::Uuid::parse_str(uuid).unwrap())),
        (json!({"timestamp": "2026-01-01T00:00:00Z"}), TypedValue::Timestamp(1_767_225_600_000)),
        (json!({"json": "{\"a\":1}"}), TypedValue::Json(b"{\"a\":1}".to_vec())),
    ];
    for (input, expected) in rows {
        assert_eq!(decode_typed_value(&input, "p").unwrap(), expected, "{input}");
    }
    check_refusals(decode_typed_value, &[
        (json!({"hlc": "x"}), "p", "unsupported default kind"),
        (json!({"fingerprint": "x"}), "p", "unsupported default kind"),
        (json!({"array": []}), "p", "unsupported default kind"),
        (json!({"bool": true}), "p.bool", BOOLEANS),
        (json!({"bool": 2}), "p.bool", "expected 0 or 1"),
        (json!({"int": 9_223_372_036_854_775_808u64}), "p.int", "i64"),
        (json!({"int": 1, "text": "a"}), "p", "exactly one key"),
        (json!({"uuid": "nope"}), "p.uuid", "UUID"),
        (json!({"timestamp": "2026-01-01"}), "p.timestamp", "ISO 8601"),
        (json!(3), "p", "expected an object"),
    ]);
}

#[test]
fn decode_column_declaration_rows() {
    let full = decode_column_declaration(
        &json!({"name": "flags", "type": "bitmap", "nullable": 1, "default": {"bitmap": 0}, "role": "created_hlc"}),
        "p",
    )
    .unwrap();
    assert_eq!(
        (full.name.as_str(), full.column_type, full.nullable, full.default_value, full.role),
        ("flags", ColumnType::Bitmap, true, Some(TypedValue::Bitmap(0)), Some(ColumnRole::CreatedHlc))
    );
    let bare = decode_column_declaration(&json!({"name": "id", "type": "int", "role": "tombstoned_hlc"}), "p").unwrap();
    assert_eq!(
        (bare.name.as_str(), bare.column_type, bare.nullable, bare.default_value, bare.role),
        ("id", ColumnType::Int, false, None, Some(ColumnRole::TombstonedHlc))
    );
    check_refusals(decode_column_declaration, &[
        (json!({"name": "a", "type": "int", "nullable": true}), "p.nullable", BOOLEANS),
        (json!({"name": "a", "type": "int", "nullable": 2}), "p.nullable", "expected 0 or 1"),
        (json!({"name": "a", "type": "int", "extra": 1}), "p.extra", "unknown key"),
        (json!({"name": "a", "type": "int", "role": "x"}), "p.role", "unknown column role"),
        (json!({"type": "int"}), "p.name", "missing"),
        (json!({"name": "a", "type": "varchar"}), "p.type", "unknown column type \"varchar\""),
    ]);
}

#[test]
fn decode_generated_column_rows() {
    let column = || GeneratedExpression::Column("flags".into());
    let literal = || GeneratedExpression::Literal(1);
    for kind in ["bit_and", "bit_or", "bit_xor", "equal", "not_equal"] {
        let input = json!({"name": "g", "type": "int", "expression": {kind: [{"column": "flags"}, {"literal": 1}]}});
        let expected = GeneratedColumn::new("g", ColumnType::Int, expr(kind, column(), literal()));
        assert_eq!(decode_generated_column(&input, "p").unwrap(), expected, "{kind}");
    }
    let shifts = [
        ("shift_right", GeneratedExpression::ShiftRight(Box::new(column()), 63)),
        ("shift_left", GeneratedExpression::ShiftLeft(Box::new(column()), 0)),
    ];
    for (kind, expression) in shifts {
        let bits = if kind == "shift_right" { 63 } else { 0 };
        let input = json!({"name": "g", "type": "bitmap", "expression": {kind: [{"column": "flags"}, bits]}});
        let expected = GeneratedColumn::new("g", ColumnType::Bitmap, expression);
        assert_eq!(decode_generated_column(&input, "p").unwrap(), expected, "{kind}");
    }
    let shift = |bits: Value| json!({"name": "g", "type": "int", "expression": {"shift_left": [{"column": "a"}, bits]}});
    check_refusals(decode_generated_column, &[
        (shift(json!(64)), "p.expression.shift_left[1]", "0 to 63"),
        (shift(json!(-1)), "p.expression.shift_left[1]", "0 to 63"),
        (json!({"name": "g", "type": "int", "expression": {"bit_and": [{"literal": 1}]}}), "p.expression.bit_and", "two"),
        (json!({"name": "g", "type": "int", "expression": {"modulo": []}}), "p.expression", "unknown expression kind"),
        (json!({"name": "g", "type": "int", "expression": {"bit_or": [{"literal": true}, {"literal": 1}]}}),
            "p.expression.bit_or[0].literal", BOOLEANS),
    ]);
}

#[test]
fn decode_table_declaration_rows() {
    let input = json!({
        "name": "events", "columns": [{"name": "id", "type": "int"}, {"name": "label", "type": "text"}],
        "primary_key": ["id"], "unique_constraints": [["label"]], "append_only": 1, "hashable": 1,
        "generated_columns": [{"name": "g", "type": "int", "expression": {"literal": 2}}]
    });
    let table = decode_table_declaration(&input, "p").unwrap();
    let names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!((table.name.as_str(), names, table.primary_key.clone()), ("events", vec!["id", "label"], vec!["id".to_string()]));
    assert_eq!(table.unique_constraints, vec![vec!["label".to_string()]]);
    assert_eq!(table.generated_columns, vec![GeneratedColumn::new("g", ColumnType::Int, GeneratedExpression::Literal(2))]);
    assert_eq!((table.append_only, table.hashable), (true, true));
    let bare = decode_table_declaration(&json!({"name": "t", "columns": [], "primary_key": []}), "p").unwrap();
    assert_eq!((bare.unique_constraints.len(), bare.generated_columns.len(), bare.append_only, bare.hashable), (0, 0, false, false));
    check_refusals(decode_table_declaration, &[
        (json!({"name": "t", "columns": [], "primary_key": [], "append_only": true}), "p.append_only", BOOLEANS),
        (json!({"name": "t", "columns": []}), "p.primary_key", "missing"),
        (json!({"name": "t", "columns": [{"name": "a", "type": "varchar"}], "primary_key": []}), "p.columns[0].type", "varchar"),
        (json!({"name": "t", "columns": [], "primary_key": [1]}), "p.primary_key[0]", "expected a string"),
    ]);
}

#[test]
fn decode_index_declaration_rows() {
    let input = json!({"name": "i", "table": "t", "columns": ["a", "b"], "unique": 1, "collation": "byte_order"});
    let index = decode_index_declaration(&input, "p").unwrap();
    assert_eq!(
        (index.name.as_str(), index.table.as_str(), index.columns.clone(), index.unique, index.collation, index.predicate.is_none()),
        ("i", "t", vec!["a".to_string(), "b".to_string()], true, Some(IndexCollation::ByteOrder), true)
    );
    let bare = decode_index_declaration(&json!({"name": "i", "table": "t", "columns": ["a"]}), "p").unwrap();
    assert_eq!((bare.unique, bare.collation), (false, None));
    check_refusals(decode_index_declaration, &[
        (json!({"name": "i", "table": "t", "columns": ["a"], "predicate": {}}), "p.predicate", "unknown key"),
        (json!({"name": "i", "table": "t", "columns": ["a"], "collation": "nocase"}), "p.collation", "unknown collation"),
        (json!({"name": "i", "table": "t", "columns": ["a"], "unique": true}), "p.unique", BOOLEANS),
    ]);
}

#[test]
fn decode_schema_operation_rows() {
    let table = TableDeclaration::new("t", vec![ColumnDeclaration::int("id")], vec!["id".into()]);
    let rows = [
        (json!({"op": "create_table", "table": {"name": "t", "columns": [{"name": "id", "type": "int"}], "primary_key": ["id"]}}),
            SchemaOperation::CreateTable(table)),
        (json!({"op": "drop_table", "name": "t"}), SchemaOperation::DropTable { name: "t".into() }),
        (json!({"op": "add_column", "table": "t", "column": {"name": "c", "type": "text", "nullable": 1}}),
            SchemaOperation::AddColumn { table: "t".into(), column: ColumnDeclaration::text("c").nullable() }),
        (json!({"op": "drop_column", "table": "t", "column_name": "c"}),
            SchemaOperation::DropColumn { table: "t".into(), column_name: "c".into() }),
        (json!({"op": "rename_column", "table": "t", "from": "a", "to": "b"}),
            SchemaOperation::RenameColumn { table: "t".into(), from: "a".into(), to: "b".into() }),
        (json!({"op": "add_index", "index": {"name": "i", "table": "t", "columns": ["a"]}}),
            SchemaOperation::AddIndex(IndexDeclaration::new("i", "t", vec!["a".into()]))),
        (json!({"op": "drop_index", "name": "i"}), SchemaOperation::DropIndex { name: "i".into() }),
        (json!({"op": "custom", "sqlite": "SELECT 1"}), SchemaOperation::Custom { sqlite: Some("SELECT 1".into()), postgresql: None }),
        (json!({"op": "rebuild_table", "name": "t"}), SchemaOperation::RebuildTable { name: "t".into() }),
    ];
    for (input, expected) in rows {
        assert_eq!(format!("{:?}", decode_schema_operation(&input, "p").unwrap()), format!("{expected:?}"), "{input}");
    }
    check_refusals(decode_schema_operation, &[
        (json!({"op": "truncate"}), "p.op", "unknown operation"),
        (json!({"op": "drop_table", "name": "t", "table": "t"}), "p.table", "unknown key"),
        (json!({"name": "t"}), "p.op", "missing"),
    ]);
}

#[test]
fn decode_migration_rows() {
    let input = json!({"from_version": 1, "to_version": 2, "operations": [{"op": "drop_table", "name": "t"}]});
    let expected = Migration { from_version: 1, to_version: 2, operations: vec![SchemaOperation::DropTable { name: "t".into() }] };
    assert_eq!(format!("{:?}", decode_migration(&input, "p").unwrap()), format!("{expected:?}"));
    check_refusals(decode_migration, &[
        (json!({"from_version": 2_147_483_648i64, "to_version": 2, "operations": []}), "p.from_version", "i32"),
        (json!({"from_version": 1, "to_version": 2}), "p.operations", "missing"),
        (json!({"from_version": 1, "to_version": 2.5, "operations": []}), "p.to_version", "integer"),
    ]);
}

#[test]
fn decode_schema_declaration_rows() {
    let bare = decode_schema_declaration(&json!({"kit_id": "TestKit", "version": 3}), "schema").unwrap();
    let expected = SchemaDeclaration::new("TestKit", 3, Vec::new());
    assert_eq!(format!("{bare:?}"), format!("{expected:?}"));
    let full = decode_schema_declaration(&json!({"kit_id": "K", "version": 1,
        "tables": [{"name": "t", "columns": [], "primary_key": []}],
        "indices": [{"name": "i", "table": "t", "columns": ["a"]}],
        "migrations": [{"from_version": 0, "to_version": 1, "operations": []}]}), "schema").unwrap();
    assert_eq!((full.tables.len(), full.indices.len(), full.migrations.len()), (1, 1, 1));
    check_refusals(decode_schema_declaration, &[
        (json!({"kit_id": "K", "version": 1, "extra": 0}), "p.extra", "unknown key"),
        (json!({"version": 1}), "p.kit_id", "missing"),
        (json!({"kit_id": "K", "version": 1, "tables": [{"name": "t", "columns": [{"name": "a", "type": "varchar"}], "primary_key": []}]}),
            "p.tables[0].columns[0].type", "unknown column type \"varchar\""),
    ]);
}

#[test]
fn decode_bound_statement_rows() {
    let input = json!({"sql": "INSERT", "params": [null, 7, -1.25, "text", {"blob": "00ABff"}]});
    let statement = decode_bound_statement(&input, "p").unwrap();
    assert_eq!(statement.sql, "INSERT");
    assert_eq!(statement.params, vec![
        SqlValue::Null, SqlValue::Integer(7), SqlValue::Real(-1.25), SqlValue::Text("text".into()),
        SqlValue::Blob(vec![0x00, 0xab, 0xff]),
    ]);
    assert_eq!(decode_bound_statement(&json!({"sql": "SELECT 1"}), "p").unwrap().params, Vec::<SqlValue>::new());
    check_refusals(decode_bound_statement, &[
        (json!({"sql": "S", "params": [true]}), "p.params[0]", BOOLEANS),
        (json!({"sql": "S", "params": [18_446_744_073_709_551_615u64]}), "p.params[0]", "i64"),
        (json!({"sql": "S", "params": [{"blob": "abc"}]}), "p.params[0].blob", "odd"),
        (json!({"sql": "S", "params": [[1]]}), "p.params[0]", "expected"),
        (json!({"sql": "S", "params": [{"blob": "00", "text": "a"}]}), "p.params[0].text", "unknown key"),
        (json!({"params": []}), "p.sql", "missing"),
    ]);
}

#[test]
fn storage_error_case_rows() {
    let text = || String::from("x");
    let rows = [
        (StorageError::BackendUnavailable { reason: text() }, "BackendUnavailable"),
        (StorageError::SchemaMismatch { expected: 1, actual: 2 }, "SchemaMismatch"),
        (StorageError::MigrationFailed { version: 1, reason: text() }, "MigrationFailed"),
        (StorageError::ConstraintViolation { detail: text() }, "ConstraintViolation"),
        (StorageError::PoolExhausted { timeout_secs: 1.0 }, "PoolExhausted"),
        (StorageError::TransactionConflict { detail: text() }, "TransactionConflict"),
        (StorageError::TransactionEnded { detail: text() }, "TransactionEnded"),
        (StorageError::TypeMismatch { column: text(), expected: ColumnType::Int, actual: text() }, "TypeMismatch"),
        (StorageError::RowNotFound { table: text(), key: text() }, "RowNotFound"),
        (StorageError::DuplicateKey { table: text(), key: text() }, "DuplicateKey"),
        (StorageError::InvalidQuery { detail: text() }, "InvalidQuery"),
        (StorageError::AppendOnlyViolation { table: text() }, "AppendOnlyViolation"),
        (StorageError::BackendError { underlying: text() }, "BackendError"),
        (StorageError::CorruptStoredValue { table: text(), column: text(), stored_text: text() }, "CorruptStoredValue"),
        (StorageError::InvalidConfiguration { reason: text() }, "InvalidConfiguration"),
        (StorageError::FeatureGated { feature: text() }, "FeatureGated"),
        (StorageError::InvalidIdentifier { name: text() }, "InvalidIdentifier"),
        (StorageError::UndeclaredColumn { table: text(), column: text() }, "UndeclaredColumn"),
        (StorageError::NotAPersistenceKitStore { location: text() }, "NotAPersistenceKitStore"),
        (StorageError::SqliteInitializeFailed { rc: 1 }, "SqliteInitializeFailed"),
        (
            StorageError::StorageLayoutRequiresMigration { stored_version: 0, current_version: 1 },
            "StorageLayoutRequiresMigration",
        ),
        (
            StorageError::FrozenSchemaRequiresMigration { kit_id: text(), stored_version: 0, declared_version: 1 },
            "FrozenSchemaRequiresMigration",
        ),
    ];
    for (error, case) in rows {
        assert_eq!(storage_error_case(&error), case);
    }
}

#[test]
fn hex_blob_rows() {
    assert_eq!(HexBlob::encode(&[0x00, 0xab, 0xff]), "00abff");
    assert_eq!(HexBlob::decode("00ABff", "p").unwrap(), vec![0x00, 0xab, 0xff]);
    let every_byte: Vec<u8> = (0..=255).collect();
    assert_eq!(HexBlob::decode(&HexBlob::encode(&every_byte), "p").unwrap(), every_byte);
    for (text, reason) in [("0", "odd"), ("0g", "hex digit"), ("+f", "hex digit"), ("é", "hex digit")] {
        let detail = refused(HexBlob::decode(text, "p.blob"));
        assert!(detail.starts_with("p.blob: ") && detail.contains(reason), "{text}: {detail}");
    }
}
