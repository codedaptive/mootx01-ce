// codechi:test zit
//! PostgreSQL RowStore ordering under an ICU database collation.

use std::collections::BTreeMap;

use crate::common::{pg_base_url, TestDatabase};
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, ColumnType, EstateCacheConfig, EstateConfiguration,
    EstateEncryptionConfig, GeneratedColumn, GeneratedExpression, IsolationLevel, OrderClause,
    PostgresStorage, SchemaDeclaration, Storage, StorageRow, TableDeclaration, TypedValue,
};
use uuid::Uuid;

fn estate(db: &TestDatabase, columns: Vec<ColumnDeclaration>) -> PostgresStorage {
    estate_with_table(db, TableDeclaration::new("items", columns, vec!["id".to_string()]), EstateEncryptionConfig::plaintext())
}

fn estate_with_table(db: &TestDatabase, table: TableDeclaration, encryption: EstateEncryptionConfig) -> PostgresStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    config.encryption_config = encryption;
    let storage = PostgresStorage::new(config).expect("connect postgres");
    storage.open(&SchemaDeclaration::new(
        "PgTextOrderBytes",
        1,
        vec![table],
    )).expect("open schema");
    storage
}

fn ids(rows: &[StorageRow]) -> Vec<String> {
    rows.iter().map(|row| match row.get("id") {
        Some(TypedValue::Text(id)) => id.clone(),
        other => panic!("expected text id, got {other:?}"),
    }).collect()
}

// slow: live PostgreSQL test creates an ICU database and opens connections.
#[test]
fn live_text_order_by_is_byte_order_under_an_icu_locale() {
    let Some(base) = pg_base_url("live_text_order_by_is_byte_order_under_an_icu_locale") else { return };
    let db = TestDatabase::create_icu(&base);
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw client");
    let locale_order: String = client.query_one(
        "SELECT string_agg(x, ',' ORDER BY x) FROM (VALUES ('B'),('a'),('z'),('é')) t(x)", &[],
    ).expect("locale guard").get(0);
    assert_eq!(locale_order, "a,B,é,z", "database must have a discriminating ICU collation");

    let storage = estate(&db, vec![
        ColumnDeclaration::text("id"), ColumnDeclaration::text("label"), ColumnDeclaration::int("number"),
    ]);
    for label in ["B", "a", "z", "é"] {
        storage.row_store().insert("items", BTreeMap::from([
            ("id".to_string(), TypedValue::Text(label.to_string())),
            ("label".to_string(), TypedValue::Text(label.to_string())),
            ("number".to_string(), TypedValue::Int(1)),
        ])).expect("insert row");
    }

    let mut observed = Vec::new();
    for (direction, expected) in [
        (OrderClause::ascending(Column::new("items", "label")), vec!["B", "a", "z", "é"]),
        (OrderClause::descending(Column::new("items", "label")), vec!["é", "z", "a", "B"]),
    ] {
        let order = [direction];
        let rows = storage.row_store();
        let full = rows.query("items", None, &order, None, None).expect("query");
        let omitted = rows.query_projected("items", &["id"], None, &order, None, None).expect("project without label");
        assert!(omitted.iter().all(|row| row.get("label").is_none()));
        let included = rows.query_projected("items", &["id", "label"], None, &order, None, None).expect("project with label");
        let (lenient, skipped) = rows.query_skip_corrupt("items", None, &order, None, None).expect("lenient query");
        assert_eq!(skipped, 0);
        let mut transaction_ids = Vec::new();
        storage.transaction(IsolationLevel::ReadCommitted, &mut |tx| {
            transaction_ids = ids(&tx.row_store().query("items", None, &order, None, None)?);
            Ok(())
        }).expect("transaction query");
        for (route, actual) in [
            ("query", ids(&full)), ("project omitted", ids(&omitted)),
            ("project included", ids(&included)), ("skip corrupt", ids(&lenient)),
            ("transaction", transaction_ids),
        ] {
            observed.push((route, actual, expected.clone()));
        }
    }
    for (route, actual, expected) in observed {
        assert_eq!(actual, expected, "{route} must order text by UTF-8 bytes");
    }
}

// slow: live PostgreSQL test creates an ICU database and opens connections.
#[test]
fn live_non_text_order_by_runs_under_an_icu_locale() {
    let Some(base) = pg_base_url("live_non_text_order_by_runs_under_an_icu_locale") else { return };
    let db = TestDatabase::create_icu(&base);
    let storage = estate(&db, vec![
        ColumnDeclaration::text("id"), ColumnDeclaration::int("i"), ColumnDeclaration::float("f"),
        ColumnDeclaration::bool_col("b"), ColumnDeclaration::uuid("u"),
        ColumnDeclaration::timestamp("t"), ColumnDeclaration::blob("bytes"), ColumnDeclaration::json("j"),
    ]);
    for (id, i, f, b, u, t, bytes, json) in [
        ("high", 2, 2.5, true, Uuid::from_u128(2), 2_000, vec![2], b"2".to_vec()),
        ("low", 1, 1.5, false, Uuid::from_u128(1), 1_000, vec![1], b"1".to_vec()),
    ] {
        storage.row_store().insert("items", BTreeMap::from([
            ("id".to_string(), TypedValue::Text(id.to_string())),
            ("i".to_string(), TypedValue::Int(i)), ("f".to_string(), TypedValue::Float(f)),
            ("b".to_string(), TypedValue::Bool(b)), ("u".to_string(), TypedValue::Uuid(u)),
            ("t".to_string(), TypedValue::Timestamp(t)), ("bytes".to_string(), TypedValue::Blob(bytes)),
            ("j".to_string(), TypedValue::Json(json)),
        ])).expect("insert non-text values");
    }
    for column in ["i", "f", "b", "u", "t", "bytes", "j"] {
        let rows = storage.row_store().query(
            "items", None, &[OrderClause::ascending(Column::new("items", column))], None, None,
        ).unwrap_or_else(|e| panic!("ORDER BY {column} failed: {e}"));
        assert_eq!(ids(&rows), vec!["low", "high"], "ORDER BY {column}");
    }
}

mod additional {
    use super::*;

    // slow: live PostgreSQL test creates an ICU database and opens connections.
    #[test]
    fn live_protected_text_order_by_is_stored_value_order_under_an_icu_locale() {
        let Some(base) = pg_base_url("live_protected_text_order_by_is_stored_value_order_under_an_icu_locale") else { return };
        let db = TestDatabase::create_icu(&base);
        let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw client");
        let locale_order: String = client.query_one(
            "SELECT string_agg(x, ',' ORDER BY x) FROM (VALUES ('B'),('a'),('z'),('é')) t(x)", &[],
        ).expect("locale guard").get(0);
        assert_eq!(locale_order, "a,B,é,z", "database must have a discriminating ICU collation");

        let encryption = EstateEncryptionConfig::row_encryption();
        let key_id = encryption.key_identifier.clone().expect("row encryption key identifier");
        let storage = estate_with_table(&db, TableDeclaration::new(
            "drawers", vec![
                ColumnDeclaration::text("id"), ColumnDeclaration::text("content"),
                ColumnDeclaration::text("subject").nullable(), ColumnDeclaration::text("ssc_facts").nullable(),
                ColumnDeclaration::text("keyID").nullable(),
            ], vec!["id".into()],
        ), encryption);

        // content is a Mode 2 protected column. SQL seeds stored values directly;
        // the store seals real writes, while ordering has no protection branch.
        for label in ["B", "a", "z", "é"] {
            client.execute(&format!(
                "INSERT INTO \"{}\".\"drawers\" (\"id\",\"content\",\"keyID\") VALUES ($1,$1,$2)",
                persistence_kit::ESTATE_SCHEMA_NAME,
            ), &[&label, &key_id]).expect("seed stored value");
        }

        for (order, direction, expected) in [
            (OrderClause::ascending(Column::new("drawers", "content")), "ASC", vec!["B", "a", "z", "é"]),
            (OrderClause::descending(Column::new("drawers", "content")), "DESC", vec!["é", "z", "a", "B"]),
        ] {
            let rows = storage.row_store().query_projected(
                "drawers", &["id"], None, &[order], None, None,
            ).expect("order protected column");
            let raw_ids: Vec<String> = client.query(&format!(
                "SELECT \"id\" FROM \"{}\".\"drawers\" ORDER BY \"content\" COLLATE \"C\" {direction}",
                persistence_kit::ESTATE_SCHEMA_NAME,
            ), &[]).expect("raw byte order").iter().map(|row| row.get(0)).collect();
            assert_eq!(ids(&rows), expected, "{direction} stored-value byte order");
            assert_eq!(ids(&rows), raw_ids, "{direction} matches raw C collation");
            assert!(rows.iter().all(|row| row.get("content").is_none() && row.get("keyID").is_none()));
        }
    }

    // slow: live PostgreSQL test creates an ICU database and opens connections.
    #[test]
    fn live_generated_text_order_by_is_byte_order_under_an_icu_locale() {
        let Some(base) = pg_base_url("live_generated_text_order_by_is_byte_order_under_an_icu_locale") else { return };
        let db = TestDatabase::create_icu(&base);
        let table = TableDeclaration::new(
            "items", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("label")], vec!["id".into()],
        ).with_generated_columns(vec![GeneratedColumn::new(
            "generated_label", ColumnType::Text, GeneratedExpression::Column("label".into()),
        )]);
        let storage = estate_with_table(&db, table, EstateEncryptionConfig::plaintext());
        for label in ["B", "a", "z", "é"] {
            storage.row_store().insert("items", BTreeMap::from([
                ("id".into(), TypedValue::Text(label.into())),
                ("label".into(), TypedValue::Text(label.into())),
            ])).expect("insert generated row");
        }
        for (order, expected) in [
            (OrderClause::ascending(Column::new("items", "generated_label")), vec!["B", "a", "z", "é"]),
            (OrderClause::descending(Column::new("items", "generated_label")), vec!["é", "z", "a", "B"]),
        ] {
            let rows = storage.row_store().query("items", None, &[order], None, None).expect("order generated text");
            assert_eq!(ids(&rows), expected);
        }
    }

    // slow: live PostgreSQL test creates an ICU database and opens connections.
    #[test]
    fn live_undeclared_text_column_order_by_keeps_the_database_collation() {
        let Some(base) = pg_base_url("live_undeclared_text_column_order_by_keeps_the_database_collation") else { return };
        let db = TestDatabase::create_icu(&base);
        let storage = estate(&db, vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("label")]);
        let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw client");
        client.batch_execute("ALTER TABLE moot.items ADD COLUMN \"extra\" TEXT").expect("add undeclared column");
        for label in ["B", "a", "z", "é"] {
            storage.row_store().insert("items", BTreeMap::from([
                ("id".into(), TypedValue::Text(label.into())),
                ("label".into(), TypedValue::Text(label.into())),
            ])).expect("insert row");
            client.execute("UPDATE moot.items SET \"extra\" = $1 WHERE \"id\" = $1", &[&label]).expect("set extra");
        }
        let rows = storage.row_store().query(
            "items", None, &[OrderClause::ascending(Column::new("items", "extra"))], None, None,
        ).expect("order undeclared column");
        assert_eq!(ids(&rows), vec!["a", "B", "é", "z"]);
    }

    // slow: live PostgreSQL test creates an ICU database and opens connections.
    #[test]
    fn live_undeclared_table_order_by_runs_under_an_icu_locale() {
        let Some(base) = pg_base_url("live_undeclared_table_order_by_runs_under_an_icu_locale") else { return };
        let db = TestDatabase::create_icu(&base);
        let storage = estate(&db, vec![ColumnDeclaration::text("id")]);
        let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw client");
        client.batch_execute("CREATE TABLE moot.raw_items (number BIGINT, label TEXT)").expect("create undeclared table");
        for column in ["number", "label"] {
            let rows = storage.row_store().query(
                "raw_items", None, &[OrderClause::ascending(Column::new("raw_items", column))], None, None,
            ).unwrap_or_else(|error| panic!("ordering undeclared table by {column}: {error}"));
            assert_eq!(rows.len(), 0);
        }
    }
}
