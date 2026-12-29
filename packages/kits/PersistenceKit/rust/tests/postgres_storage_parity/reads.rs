// codechi:test rit
//! Fingerprint, array and JSON reads, refused binds, read errors and undeclared columns.

use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use std::collections::BTreeMap;
use super::support::*;

/// SPEC B-21, live: a fingerprint binds as its 32 wire bytes and reads back
/// through `from_wire_bytes` as the same `Fingerprint`; an array binds as its
/// JSON text into a TEXT column and reads back as that text. A NULL
/// fingerprint reads as `Null`.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_fingerprint_and_array_read_back() {
    let Some(url) = url() else { return };
    use substrate_types::fingerprint256::Fingerprint256;
    let schema = SchemaDeclaration::new(
        "PostgresBindReadBack",
        1,
        vec![TableDeclaration::new(
            "bind_items",
            vec![
                ColumnDeclaration::text("label"),
                ColumnDeclaration::fingerprint("fp").nullable(),
                ColumnDeclaration::text("arr").nullable(),
            ],
            vec!["label".to_string()],
        )],
    );
    let (storage, _) = open_with(&url, &schema);
    let fp = Fingerprint256::new(0x0123_4567_89AB_CDEF, 1, u64::MAX, 0x8000_0000_0000_0000);
    let mut m = BTreeMap::new();
    m.insert("label".to_string(), TypedValue::Text("both".into()));
    m.insert("fp".to_string(), TypedValue::Fingerprint(fp));
    m.insert(
        "arr".to_string(),
        TypedValue::Array(vec![
            TypedValue::Int(1),
            TypedValue::Text("a\"b".into()),
            TypedValue::Null,
            TypedValue::Bool(true),
        ]),
    );
    storage.row_store().insert("bind_items", m).expect("insert");
    let mut n = BTreeMap::new();
    n.insert("label".to_string(), TypedValue::Text("none".into()));
    n.insert("fp".to_string(), TypedValue::Null);
    storage.row_store().insert("bind_items", n).expect("insert null");
    let rows = storage.row_store().query("bind_items", None, &[], None, None).expect("query");
    let by = |label: &str| {
        rows.iter()
            .find(|r| r.get("label") == Some(&TypedValue::Text(label.into())))
            .expect(label)
            .clone()
    };
    assert_eq!(by("both").get("fp"), Some(&TypedValue::Fingerprint(fp)));
    assert_eq!(by("both").get("arr"), Some(&TypedValue::Text(r#"[1,"a\"b",null,true]"#.into())));
    assert_eq!(by("none").get("fp"), Some(&TypedValue::Null));
}

/// A JSONB column reads as `Json` carrying the server's text, and a NULL one
/// as `Null`. The values are written by a raw client, so the read is checked
/// apart from this port's own JSON bind
/// (`postgres_json_writes_through_the_row_store_and_reads_back`).
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_jsonb_reads_as_json_and_null() {
    let Some(url) = url() else { return };
    let schema = SchemaDeclaration::new(
        "PostgresJsonRead",
        1,
        vec![TableDeclaration::new(
            "json_items",
            vec![ColumnDeclaration::text("label"), ColumnDeclaration::json("doc").nullable()],
            vec!["label".to_string()],
        )],
    );
    let (storage, namespace) = open_with(&url, &schema);
    let mut client = postgres::Client::connect(&url, postgres::NoTls).expect("raw client");
    client
        .batch_execute(&format!(
            "INSERT INTO \"{namespace}\".json_items (label, doc) VALUES ('set', '{{\"a\":1}}'::jsonb), ('unset', NULL)"
        ))
        .expect("raw insert");
    let rows = storage.row_store().query("json_items", None, &[], None, None).expect("query");
    let doc = |label: &str| {
        rows.iter()
            .find(|r| r.get("label") == Some(&TypedValue::Text(label.into())))
            .and_then(|r| r.get("doc").cloned())
    };
    assert_eq!(doc("set"), Some(TypedValue::Json(br#"{"a": 1}"#.to_vec())));
    assert_eq!(doc("unset"), Some(TypedValue::Null));
}

/// SPEC B-21, live: a `Json` value written through the row store binds as
/// JSONB (`JsonParam`) and reads back as the server's text; JSON bytes that
/// are not UTF-8 are refused before the statement runs and nothing is stored.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_json_writes_through_the_row_store_and_reads_back() {
    let Some(url) = url() else { return };
    let schema = SchemaDeclaration::new(
        "PostgresJsonWrite",
        1,
        vec![TableDeclaration::new(
            "json_writes",
            vec![ColumnDeclaration::text("label"), ColumnDeclaration::json("doc")],
            vec!["label".to_string()],
        )],
    );
    let (storage, _) = open_with(&url, &schema);
    let mut m = BTreeMap::new();
    m.insert("label".to_string(), TypedValue::Text("set".into()));
    m.insert("doc".to_string(), TypedValue::Json("{\"k\":\"\u{e9}\",\"n\":[1,2]}".as_bytes().to_vec()));
    storage.row_store().insert("json_writes", m).expect("a JSON write succeeds");
    let mut bad = BTreeMap::new();
    bad.insert("label".to_string(), TypedValue::Text("bad".into()));
    bad.insert("doc".to_string(), TypedValue::Json(vec![0x7b, 0xff, 0x7d]));
    let refused = storage.row_store().insert("json_writes", bad).expect_err("bytes that are not UTF-8 never bind");
    let rows = storage.row_store().query("json_writes", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1, "the refused row is not stored");
    // JSONB stores the parsed value; the server's text spaces each separator.
    assert_eq!(rows[0].get("doc"), Some(&TypedValue::Json("{\"k\": \"\u{e9}\", \"n\": [1, 2]}".as_bytes().to_vec())));
    eprintln!("postgres_json_writes_through_the_row_store_and_reads_back: {:?}; refused: {refused}", rows[0].get("doc"));
}

/// SPEC B-21 and B-2c, live: JSON bytes that are not UTF-8 are refused before
/// the statement runs, and inside a block the refusal ends the block: the
/// next write raises `TransactionEnded`, so does the block, and nothing is
/// stored.
#[test]
fn postgres_refused_json_bind_ends_the_transaction_block() {
    let Some(url) = url() else { return };
    use persistence_kit::IsolationLevel;
    let schema = SchemaDeclaration::new(
        "PostgresJsonBindTxn",
        1,
        vec![TableDeclaration::new(
            "json_txn",
            vec![ColumnDeclaration::text("label"), ColumnDeclaration::json("doc")],
            vec!["label".to_string()],
        )],
    );
    let (storage, _) = open_with(&url, &schema);
    let doc = |label: &str, bytes: Vec<u8>| {
        let mut m = BTreeMap::new();
        m.insert("label".to_string(), TypedValue::Text(label.into()));
        m.insert("doc".to_string(), TypedValue::Json(bytes));
        m
    };
    let result = storage.transaction(IsolationLevel::ReadCommitted, &mut |txn| {
        let refused = txn.row_store().insert("json_txn", doc("bad", vec![0x7b, 0xff, 0x7d]));
        assert!(refused.is_err(), "JSON that is not UTF-8 must not bind");
        let after = txn.row_store().insert("json_txn", doc("after", b"{}".to_vec()));
        assert!(
            matches!(after, Err(StorageError::TransactionEnded { .. })),
            "a write after the refused bind must raise TransactionEnded, got {after:?}"
        );
        eprintln!("postgres_refused_json_bind_ends_the_transaction_block: next write {after:?}");
        Ok(())
    });
    assert!(matches!(result, Err(StorageError::TransactionEnded { .. })), "the block ends: {result:?}");
    let rows = storage.row_store().query("json_txn", None, &[], None, None).expect("query");
    assert!(rows.is_empty(), "nothing is stored");
}

/// A stored value the declared type cannot decode raises `CorruptStoredValue`
/// naming the table and column; it never reads as `Null`, which a nullable
/// timestamp would take as "not set". The column is changed to TEXT under the
/// declaration's TIMESTAMPTZ by a raw client.
#[test]
fn postgres_read_error_raises_and_never_reads_as_null() {
    let Some(url) = url() else { return };
    let (storage, namespace) = open(&url);
    storage.row_store().insert("ts_items", row("a", 1_700_000_000_000)).expect("insert");
    let mut client = postgres::Client::connect(&url, postgres::NoTls).expect("raw client");
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{namespace}\".ts_items ALTER COLUMN at TYPE text USING at::text"
        ))
        .expect("retype the column");
    match storage.row_store().query("ts_items", None, &[], None, None) {
        Err(StorageError::CorruptStoredValue { table, column, stored_text }) => {
            assert_eq!((table.as_str(), column.as_str()), ("ts_items", "at"));
            assert!(!stored_text.contains("2023"), "the value is not echoed: {stored_text}");
            eprintln!("postgres_read_error_raises: CorruptStoredValue {{ table: {table}, column: {column}, stored_text: {stored_text} }}");
        }
        other => panic!("expected CorruptStoredValue, got {other:?}"),
    }
}

/// A physical TEXT column the declaration does not carry (a column a
/// hop never dropped on an estate an older binary stamped, the CorpusKit
/// `composition_policy` shape, or one a newer binary added) stays out of the
/// read. `query` selects the declared columns, so the strict reader never
/// sees it and every declared value reads back.
#[test]
fn postgres_undeclared_column_is_not_read() {
    let Some(url) = url() else { return };
    let (storage, namespace) = open(&url);
    storage.row_store().insert("ts_items", row("a", 1_700_000_000_000)).expect("insert");
    let mut client = postgres::Client::connect(&url, postgres::NoTls).expect("raw client");
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{namespace}\".ts_items ADD COLUMN composition_policy TEXT DEFAULT 'legacy'"
        ))
        .expect("add an undeclared column");
    let rows = storage.row_store().query("ts_items", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("label"), Some(&TypedValue::Text("a".into())));
    assert_eq!(rows[0].get("at"), Some(&TypedValue::Timestamp(1_700_000_000_000)));
    assert!(rows[0].get("composition_policy").is_none(), "the undeclared column is not read");
    // Inside a transaction block too.
    storage
        .transaction(persistence_kit::IsolationLevel::ReadCommitted, &mut |tx| {
            let rows = tx.row_store().query("ts_items", None, &[], None, None)?;
            assert_eq!(rows.len(), 1);
            assert!(rows[0].get("composition_policy").is_none());
            Ok(())
        })
        .expect("transaction read");
}
