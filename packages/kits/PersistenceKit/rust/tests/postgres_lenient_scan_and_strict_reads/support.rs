//! Shared setup for the lenient-scan suite: the open, the planted rows and the assertions.

use crate::common;
use common::TestDatabase;
use persistence_kit::audit_log::AuditEvent;
use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, PostgresStorage, Storage, StorageResult, StorageRow,
    ESTATE_SCHEMA_NAME,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// A database of this case's own on the scratch server (dropped when the
/// case ends), or `None` when PERSISTENCEKIT_PG_URL is unset. It derefs to
/// its connection URL.
pub(super) fn url() -> Option<TestDatabase> {
    TestDatabase::from_env("postgres_lenient_scan_and_strict_reads")
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "PostgresLenientScan",
        1,
        vec![TableDeclaration::new(
            "scan_items",
            vec![ColumnDeclaration::text("label"), ColumnDeclaration::fingerprint("fp").nullable()],
            vec!["label".to_string()],
        )],
    )
}

/// A storage on the case's own database, the estate schema's name, and a
/// raw client for the fixture SQL.
pub(super) fn open(url: &str, cache: bool) -> (PostgresStorage, String, postgres::Client) {
    let estate = Uuid::new_v4();
    let mut config = EstateConfiguration::new(
        estate,
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    if cache {
        config.cache_config = EstateCacheConfig::new(true, 1 << 20, 0);
    }
    let storage = PostgresStorage::new(config).expect("connect postgres");
    storage.open(&schema()).expect("open schema");
    let client = postgres::Client::connect(url, postgres::NoTls).expect("raw client");
    (storage, ESTATE_SCHEMA_NAME.to_string(), client)
}

/// Three rows, the middle one with a 2-byte fingerprint the strict reader
/// refuses.
pub(super) fn plant_three_rows_one_unreadable(client: &mut postgres::Client, ns: &str) {
    client
        .batch_execute(&format!(
            "INSERT INTO \"{ns}\".scan_items (label, fp) VALUES \
             ('r1', decode(repeat('00', 32), 'hex')), \
             ('r2', decode('0102', 'hex')), \
             ('r3', decode(repeat('11', 32), 'hex'))"
        ))
        .expect("plant rows");
}

pub(super) fn assert_two_readable_one_skipped(result: (Vec<StorageRow>, usize), label: &str) {
    let (rows, skipped) = result;
    let mut labels: Vec<String> = rows
        .iter()
        .filter_map(|r| match r.get("label") {
            Some(TypedValue::Text(s)) => Some(s.clone()),
            _ => None,
        })
        .collect();
    labels.sort();
    assert_eq!(labels, vec!["r1".to_string(), "r3".to_string()], "{label}: the readable rows");
    assert_eq!(skipped, 1, "{label}: the unreadable row is counted");
    eprintln!("{label}: rows {labels:?}, skipped {skipped}");
}

pub(super) fn assert_corrupt<T: std::fmt::Debug>(result: StorageResult<T>, table: &str, column: &str, label: &str) {
    match result {
        Err(StorageError::CorruptStoredValue { table: t, column: c, stored_text }) => {
            assert_eq!((t.as_str(), c.as_str()), (table, column), "{label}");
            assert!(stored_text.starts_with("postgres read failed: "), "{label}: {stored_text}");
            eprintln!("{label}: CorruptStoredValue {{ table: {t}, column: {c}, stored_text: {stored_text} }}");
        }
        other => panic!("{label}: expected CorruptStoredValue, got {other:?}"),
    }
}

pub(super) fn audit_event(row_id: Uuid) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id,
        hlc: HLC { physical_time: 1_000, logical_count: 0, node_id: 1 },
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 1,
        after_operational: 2,
        after_provenance: 3,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    }
}

/// The `label` values of `rows`, sorted, and the column names of every row,
/// which must be exactly `keys`. A projected read returns the named columns
/// and no others (PERSISTENCEKIT_SPEC I-3b).
pub(super) fn assert_labels_and_keys(rows: &[StorageRow], labels: &[&str], keys: &[&str], label: &str) {
    let mut got: Vec<String> = rows
        .iter()
        .map(|r| match r.get("label") {
            Some(TypedValue::Text(s)) => s.clone(),
            other => panic!("{label}: a row's label reads as {other:?}"),
        })
        .collect();
    got.sort();
    let want: Vec<String> = labels.iter().map(|s| s.to_string()).collect();
    assert_eq!(got, want, "{label}: the rows");
    let mut want_keys: Vec<&str> = keys.to_vec();
    want_keys.sort();
    for row in rows {
        let mut got_keys: Vec<&str> = row.values.keys().map(String::as_str).collect();
        got_keys.sort();
        assert_eq!(got_keys, want_keys, "{label}: each row carries exactly the named columns");
    }
}
