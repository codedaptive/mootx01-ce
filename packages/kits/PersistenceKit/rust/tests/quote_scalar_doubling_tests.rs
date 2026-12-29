// codechi:test zit
//! The public quoters `quote_string_literal` and `quote_identifier` double
//! each quote, including a quote followed by a combining mark (U+0301) and a
//! quote beside an astral scalar (U+1F600), on the SPEC I-21a shared vector
//! set. Every SQL string literal the
//! backends write goes through `quote_string_literal`: the literal predicate
//! rendering, and on SQLite and PostgreSQL a text column default and a literal
//! predicate round-trip byte for byte. PostgreSQL cases run only when
//! PERSISTENCEKIT_PG_URL names a scratch server.

use crate::common;

use std::collections::BTreeMap;

use common::{ScratchDir, TestDatabase};
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{quote_identifier, quote_string_literal, PostgresStorage, Storage, StoragePredicate as P};
use uuid::Uuid;

/// The last three are the vectors a grapheme-based quoter gets wrong; the
/// first three are regression vectors for the plain cases.
const VALUES: [&str; 6] = ["it's", "end'", "a''b", "it'\u{301}s", "'\u{301}\u{302}x", "x'\u{301}"];

/// The public quoters on the SPEC I-21a shared vector set, compared as bytes
/// so the output is held to the exact byte sequence.
#[test]
fn quote_string_literal_doubles_every_single_quote() {
    let cases: [(&str, &str); 11] = [
        ("", "''"),
        ("plain", "'plain'"),
        ("it's", "'it''s'"),
        ("end'", "'end'''"),
        ("a''b", "'a''''b'"),
        ("it'\u{301}s", "'it''\u{301}s'"),
        ("'\u{301}\u{302}x", "'''\u{301}\u{302}x'"),
        ("x'\u{301}", "'x''\u{301}'"),
        // A double quote is not special inside a string literal.
        ("a\"\u{301}b", "'a\"\u{301}b'"),
        // A quote beside an astral scalar (four UTF-8 bytes, two UTF-16 units).
        ("'\u{1F600}", "'''\u{1F600}'"),
        ("\u{1F600}'", "'\u{1F600}'''"),
    ];
    for (input, expected) in cases {
        assert_eq!(quote_string_literal(input).as_bytes(), expected.as_bytes(), "input {input:?}");
    }
}

#[test]
fn quote_identifier_doubles_every_double_quote() {
    let cases: [(&str, &str); 10] = [
        ("t", "\"t\""),
        ("a\"b", "\"a\"\"b\""),
        ("end\"", "\"end\"\"\""),
        ("a\"\"b", "\"a\"\"\"\"b\""),
        ("q\"\u{301}t", "\"q\"\"\u{301}t\""),
        ("x\"\u{301}", "\"x\"\"\u{301}\""),
        // A single quote is not special inside an identifier.
        ("it'\u{301}s", "\"it'\u{301}s\""),
        // An empty identifier is two wrapping quotes.
        ("", "\"\""),
        // A double quote beside an astral scalar.
        ("\"\u{1F600}", "\"\"\"\u{1F600}\""),
        ("\u{1F600}\"", "\"\u{1F600}\"\"\""),
    ];
    for (input, expected) in cases {
        assert_eq!(quote_identifier(input).as_bytes(), expected.as_bytes(), "input {input:?}");
    }
}

#[test]
fn literal_rendering_doubles_every_quote() {
    let expected = ["'it''s'", "'end'''", "'a''''b'", "'it''\u{301}s'", "'''\u{301}\u{302}x'", "'x''\u{301}'"];
    for (value, literal) in VALUES.iter().zip(expected) {
        let sql = P::Eq(Column::new("t", "name"), TypedValue::Text((*value).into())).literal_sql().unwrap();
        assert_eq!(sql.as_bytes(), format!("\"name\" = {literal}").as_bytes(), "value {value:?}");
    }
}

fn defaults_schema(table: &str, kit: &str) -> SchemaDeclaration {
    let mut columns = vec![ColumnDeclaration::text("id")];
    for (index, value) in VALUES.iter().enumerate() {
        columns.push(ColumnDeclaration::text(format!("d{index}")).with_default(TypedValue::Text((*value).into())));
    }
    SchemaDeclaration::new(kit, 1, vec![TableDeclaration::new(table, columns, vec!["id".to_string()])])
}

fn literals_schema(table: &str, kit: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(kit, 1, vec![TableDeclaration::new(
        table,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("name")],
        vec!["id".to_string()],
    )])
}

/// Insert a row naming only `id` and check every default reads back byte
/// for byte.
fn check_defaults<S: Storage>(storage: &S, table: &str) {
    let rows = storage.row_store();
    rows.insert(table, BTreeMap::from([("id".to_string(), TypedValue::Text("only".into()))])).unwrap();
    let read = rows.query(table, None, &[], None, None).unwrap();
    let row = read.first().expect("one row");
    for (index, value) in VALUES.iter().enumerate() {
        match row.get(&format!("d{index}")) {
            Some(TypedValue::Text(stored)) => assert_eq!(stored.as_bytes(), value.as_bytes(), "value {value:?}"),
            other => panic!("d{index} is not text: {other:?}"),
        }
    }
}

/// Insert one row per value and check a literal predicate selects exactly it.
fn check_literals<S: Storage>(storage: &S, table: &str) {
    let rows = storage.row_store();
    for (index, value) in VALUES.iter().enumerate() {
        rows.insert(table, BTreeMap::from([
            ("id".to_string(), TypedValue::Text(format!("r{index}"))),
            ("name".to_string(), TypedValue::Text((*value).into())),
        ])).unwrap();
    }
    for (index, value) in VALUES.iter().enumerate() {
        let predicate = P::Literal(Box::new(P::Eq(Column::new(table, "name"), TypedValue::Text((*value).into()))));
        let found: Vec<Option<TypedValue>> = rows.query(table, Some(&predicate), &[], None, None).unwrap()
            .iter().map(|r| r.get("id").cloned()).collect();
        assert_eq!(found, vec![Some(TypedValue::Text(format!("r{index}")))], "value {value:?}");
    }
}

fn sqlite(dir: &ScratchDir, name: &str) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: dir.file(name), busy_timeout_secs: 5.0 },
    )).unwrap()
}

fn postgres(db: &TestDatabase) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    )).expect("construct postgres storage")
}

#[test]
fn sqlite_text_default_is_stored_byte_for_byte() {
    let dir = ScratchDir::new("quote_default");
    let storage = sqlite(&dir, "estate.db");
    storage.open(&defaults_schema("t", "QuoteDefault")).unwrap();
    check_defaults(&storage, "t");
    storage.close().unwrap();
}

#[test]
fn sqlite_literal_predicate_selects_each_value() {
    let dir = ScratchDir::new("quote_literal");
    let storage = sqlite(&dir, "estate.db");
    storage.open(&literals_schema("t", "QuoteLiteral")).unwrap();
    check_literals(&storage, "t");
    storage.close().unwrap();
}

#[test]
fn postgres_text_default_is_stored_byte_for_byte() {
    let Some(db) = TestDatabase::from_env("postgres_text_default_is_stored_byte_for_byte") else { return };
    let storage = postgres(&db);
    storage.open(&defaults_schema("quote_defaults", "PGQuoteDefault")).unwrap();
    check_defaults(&storage, "quote_defaults");
    storage.close().unwrap();
}

#[test]
fn postgres_literal_predicate_selects_each_value() {
    let Some(db) = TestDatabase::from_env("postgres_literal_predicate_selects_each_value") else { return };
    let storage = postgres(&db);
    storage.open(&literals_schema("quote_literals", "PGQuoteLiteral")).unwrap();
    check_literals(&storage, "quote_literals");
    storage.close().unwrap();
}
