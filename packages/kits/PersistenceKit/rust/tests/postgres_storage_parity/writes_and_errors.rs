// codechi:test zit
//! Timestamp round trip, and the typed errors for duplicate keys, class 23 and append-only updates.

use persistence_kit::error::StorageError;
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, Storage, StoragePredicate};
use std::collections::BTreeMap;
use uuid::Uuid;
use super::support::*;

#[test]
fn postgres_timestamp_fixture_round_trips_and_the_server_agrees() {
    let Some(url) = url() else { return };
    let (storage, namespace) = open(&url);
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/timestamp_text_edges.tsv");
    let fixture = std::fs::read_to_string(path).expect("shared fixture");
    let rows: Vec<(i64, String, String)> = fixture
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<&str>>())
        // Writer rows only: a reader-only row (fourth column `read`) is
        // external text no writer prints.
        .filter(|f| f.get(3) != Some(&"read"))
        .map(|f| (f[0].parse().unwrap(), f[1].to_string(), f[2].to_string()))
        .collect();
    assert_eq!(rows.len(), 20);
    let rs = storage.row_store();
    for (ms, _, label) in &rows {
        rs.insert("ts_items", row(label, *ms)).expect("insert");
    }
    // Year 33658: stored clamped to the ceiling.
    rs.insert("ts_items", row("past-9999", 1_000_000_000_000_000)).expect("insert");

    let read = rs.query("ts_items", None, &[], None, None).expect("query");
    let by_label: BTreeMap<String, i64> = read
        .iter()
        .map(|r| match (r.get("label"), r.get("at")) {
            (Some(TypedValue::Text(l)), Some(TypedValue::Timestamp(ms))) => (l.clone(), *ms),
            other => panic!("row {other:?}"),
        })
        .collect();

    let mut client = postgres::Client::connect(&url, postgres::NoTls).expect("raw client");
    let sql = format!(
        "SELECT label, to_char(at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') FROM \"{namespace}\".ts_items"
    );
    let server: BTreeMap<String, String> = client
        .query(sql.as_str(), &[])
        .expect("server text")
        .iter()
        .map(|r| (r.get::<_, String>(0), r.get::<_, String>(1)))
        .collect();

    for (ms, text, label) in &rows {
        assert_eq!(by_label.get(label), Some(ms), "{label} read back");
        assert_eq!(server.get(label), Some(text), "{label} server text");
    }
    assert_eq!(by_label.get("past-9999"), Some(&253_402_300_799_999));
    assert_eq!(server.get("past-9999").map(String::as_str), Some("9999-12-31T23:59:59.999Z"));
}

#[test]
fn postgres_duplicate_insert_is_duplicate_key() {
    let Some(url) = url() else { return };
    let (storage, _) = open(&url);
    let rs = storage.row_store();
    rs.insert("ts_items", row("a", 1_700_000_000_000)).expect("first insert");
    match rs.insert("ts_items", row("a", 1_700_000_000_000)) {
        Err(StorageError::DuplicateKey { key, .. }) => assert_eq!(key, "(unique constraint)"),
        other => panic!("expected DuplicateKey, got {other:?}"),
    }
}

/// An integrity error with no typed variant (23502, NOT NULL) surfaces as
/// `BackendError` carrying the SQLSTATE, never the server message, which for
/// classes 22 and 23 can quote row values.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_class_23_error_text_withholds_the_server_message() {
    let Some(url) = url() else { return };
    let (storage, _) = open(&url);
    let mut m = BTreeMap::new();
    m.insert("label".to_string(), TypedValue::Text("no-time".into()));
    m.insert("at".to_string(), TypedValue::Null);
    match storage.row_store().insert("ts_items", m) {
        Err(StorageError::BackendError { underlying }) => {
            assert!(underlying.contains("SQLSTATE 23502"), "{underlying}");
            assert!(!underlying.contains("null value"), "{underlying}");
            assert!(!underlying.contains("no-time"), "{underlying}");
        }
        other => panic!("expected BackendError, got {other:?}"),
    }
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_append_only_update_is_append_only_violation() {
    let Some(url) = url() else { return };
    let (storage, _) = open(&url);
    let rs = storage.row_store();
    let id = Uuid::new_v4();
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Uuid(id));
    m.insert("note".to_string(), TypedValue::Text("first".into()));
    rs.insert("ledger", m).expect("insert");
    let mut set = BTreeMap::new();
    set.insert("note".to_string(), TypedValue::Text("changed".into()));
    let pred = StoragePredicate::Eq(Column::new("ledger", "id"), TypedValue::Uuid(id));
    match rs.update("ledger", set, &pred) {
        Err(StorageError::AppendOnlyViolation { table }) => assert_eq!(table, "ledger"),
        other => panic!("expected AppendOnlyViolation, got {other:?}"),
    }
}
