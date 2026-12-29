// codechi:test zit
//! Unit tests: `extract_row_key` reads the declared primary key.

use super::*;
use crate::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    Storage, TableDeclaration, TypedValue,
};
use uuid::Uuid;

/// The same insert-key vectors as postgresInsertRowKeyFollowsRowIdRule in
/// Swift and postgres_insert_row_key_follows_row_id_rule in Rust. Swift SQLite's
/// extractRowKey is actor-private; its visibility is not widened for this test.
/// UUID forms decode at any key length; no-PK and single-PK fallbacks mint a
/// fresh key; an integer in a single key declared Int gives the
/// `integer_row_key` shared vectors; a composite key without a UUID first
/// column gives the `composite_row_key` shared vectors.
#[test]
fn sqlite_insert_row_key_follows_row_id_rule() {
    let text = "a1b2c3d4-e5f6-4789-8abc-def012345678";
    let key = Uuid::parse_str(text).expect("fixture UUID");
    let mut decoded_keys = Vec::new();
    for primary_key in [vec![], vec!["id".to_string()], vec!["a".to_string(), "b".to_string()]] {
        let column = primary_key.first().map(String::as_str).unwrap_or("row_id");
        let schema = SchemaDeclaration::new(
            "insert-key-test", 1,
            vec![TableDeclaration::new("items", vec![], primary_key.clone())],
        );
        for value in [
            TypedValue::Uuid(key),
            TypedValue::Text(text.into()),
            TypedValue::Text(text.to_uppercase()),
        ] {
            // Decoys catch a resolver choosing row_id or a later composite column.
            let mut values = BTreeMap::from([
                ("row_id".to_string(), TypedValue::Uuid(Uuid::nil())),
                ("b".to_string(), TypedValue::Uuid(Uuid::nil())),
            ]);
            values.insert(column.into(), value);
            decoded_keys.push(extract_row_key(Some(&schema), "items", &values));
        }
        if primary_key.len() == 1 {
            let values = BTreeMap::from([(column.into(), TypedValue::Text("abc".into()))]);
            assert_eq!(
                extract_row_key(Some(&schema), "items", &values),
                crate::row_key_derivation::deterministic_row_key("abc"),
            );
        }
        let fallbacks = match primary_key.len() {
            0 => vec![
                Some(TypedValue::Int(7)), Some(TypedValue::Text(String::new())),
                Some(TypedValue::Text("x".into())), Some(TypedValue::Null), None,
            ],
            1 => vec![Some(TypedValue::Float(1.5))],
            _ => vec![],
        };
        for value in fallbacks {
            let values = value.map(|v| BTreeMap::from([(column.into(), v)])).unwrap_or_default();
            let first = extract_row_key(Some(&schema), "items", &values);
            let second = extract_row_key(Some(&schema), "items", &values);
            assert_ne!(first, Uuid::nil(), "a minted key is non-nil");
            assert_ne!(second, Uuid::nil(), "a minted key is non-nil");
            assert_ne!(first, second, "{primary_key:?}, {values:?}: two minted keys differ");
        }
    }
    assert_eq!(decoded_keys, vec![key; 9], "no-PK, single-PK and composite-PK UUID forms use the value");
    // The declared type of a single key is the gate: only Int keys an
    // integer; other declared types (and an undeclared column) mint.
    for (column, value, expected) in [
        (ColumnDeclaration::int("id"), TypedValue::Int(0), Some("5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea")),
        (ColumnDeclaration::int("id"), TypedValue::Int(-1), Some("2506ca0c-6230-5fc6-bab0-735ca1f709a4")),
        (ColumnDeclaration::int("id"), TypedValue::Int(i64::MIN), Some("4a919fb4-3264-59f9-b57d-5c9439bb7213")),
        (ColumnDeclaration::bool_col("id"), TypedValue::Bool(true), None),
        (ColumnDeclaration::float("id"), TypedValue::Float(1.5), None),
        (ColumnDeclaration::bitmap("id"), TypedValue::Bitmap(7), None),
        (ColumnDeclaration::bitmap("id"), TypedValue::Int(7), None),
        (ColumnDeclaration::int("other"), TypedValue::Int(7), None),
    ] {
        let label = format!("{:?} key, {value:?}", column.column_type);
        let schema = SchemaDeclaration::new(
            "insert-key-test", 1,
            vec![TableDeclaration::new("items", vec![column], vec!["id".to_string()])],
        );
        let values = BTreeMap::from([("id".to_string(), value)]);
        let first = extract_row_key(Some(&schema), "items", &values);
        match expected {
            Some(vector) => assert_eq!(first.to_string(), vector, "{label}"),
            None => assert_ne!(first, extract_row_key(Some(&schema), "items", &values), "{label}: mints"),
        }
    }
    let schema = SchemaDeclaration::new(
        "insert-key-test", 1,
        vec![TableDeclaration::new("items", vec![], vec!["a".to_string(), "b".to_string()])],
    );
    let txt = |s: &str| TypedValue::Text(s.into());
    for (values, expected) in [
        (vec![("a", txt("a:b")), ("b", txt("c"))], "f034aecf-4a88-53b0-ab87-312a99011d76"),
        (vec![("a", txt("a")), ("b", txt("b:c"))], "7d3c3c19-8765-56ba-a329-ae829c64183d"),
        (vec![("a", TypedValue::Int(1)), ("b", txt("x"))], "85a52f05-7496-5151-9298-78a7e5fa6bdc"),
        (vec![("a", txt("1")), ("b", txt("x"))], "9fae755d-a925-57f5-a327-5aed0853fd63"),
        (vec![("a", txt("x"))], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        (vec![("a", txt("x")), ("b", TypedValue::Null)], "f472e2de-1167-5070-aee9-e2200579ab2c"),
    ] {
        let values: BTreeMap<String, TypedValue> =
            values.into_iter().map(|(column, value)| (column.to_string(), value)).collect();
        assert_eq!(
            extract_row_key(Some(&schema), "items", &values).to_string(),
            expected,
            "{values:?}: composite key"
        );
    }
}

/// Schema whose primary key column is named "id", not "row_id".
fn make_storage_with_non_row_id_pk() -> crate::test_scratch::Scratched<SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("extract_row_key_pk");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    let schema = SchemaDeclaration::new(
        "extract-row-key-test",
        1,
        vec![TableDeclaration::new(
            "docs",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label")],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}

#[test]
fn insert_returns_real_schema_pk_not_random_uuid() {
    let storage = make_storage_with_non_row_id_pk();
    let rs = Storage::row_store(&*storage);

    let real_id = Uuid::new_v4();
    let mut values = std::collections::BTreeMap::new();
    values.insert("id".into(), TypedValue::Uuid(real_id));
    values.insert("label".into(), TypedValue::Text("a".into()));

    let handle = rs.insert("docs", values).expect("insert");
    assert_eq!(
        handle.key, real_id,
        "insert must return the schema-declared PK value, not a random UUID"
    );
}

#[test]
fn upsert_returns_real_schema_pk_not_random_uuid() {
    let storage = make_storage_with_non_row_id_pk();
    let rs = Storage::row_store(&*storage);

    let real_id = Uuid::new_v4();
    let mut values = std::collections::BTreeMap::new();
    values.insert("id".into(), TypedValue::Uuid(real_id));
    values.insert("label".into(), TypedValue::Text("b".into()));

    let handle = rs
        .upsert("docs", values, &["id".to_string()])
        .expect("upsert");
    assert_eq!(
        handle.key, real_id,
        "upsert must return the schema-declared PK value, not a random UUID"
    );
}
