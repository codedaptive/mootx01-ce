//! Shared setup for the storage parity suite: the gate, the opens and the rows.

use crate::common;
use common::TestDatabase;
use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage, ESTATE_SCHEMA_NAME};
use std::collections::BTreeMap;
use uuid::Uuid;

/// A database of this case's own on the scratch server (dropped when the
/// case ends), or `None` when PERSISTENCEKIT_PG_URL is unset. It derefs to
/// its connection URL.
pub(super) fn url() -> Option<TestDatabase> {
    TestDatabase::from_env("postgres_storage_parity")
}

/// A storage on the case's own database, and the estate schema's name
/// (`ESTATE_SCHEMA_NAME`) for raw server statements.
pub(super) fn open(url: &str) -> (PostgresStorage, String) {
    let estate = Uuid::new_v4();
    let storage = PostgresStorage::new(EstateConfiguration::new(
        estate,
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres");
    let schema = SchemaDeclaration::new(
        "PostgresStorageParity",
        1,
        vec![
            TableDeclaration::new(
                "ts_items",
                vec![ColumnDeclaration::text("label"), ColumnDeclaration::timestamp("at")],
                vec!["label".to_string()],
            ),
            TableDeclaration::new(
                "ledger",
                vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note")],
                vec!["id".to_string()],
            )
            .append_only(),
        ],
    );
    storage.open(&schema).expect("open schema");
    (storage, ESTATE_SCHEMA_NAME.to_string())
}

pub(super) fn row(label: &str, ms: i64) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("label".to_string(), TypedValue::Text(label.to_string()));
    m.insert("at".to_string(), TypedValue::Timestamp(ms));
    m
}

/// A storage on the case's own database opened at `schema`, and the estate
/// schema's name (`ESTATE_SCHEMA_NAME`) for raw server statements.
pub(super) fn open_with(url: &str, schema: &SchemaDeclaration) -> (PostgresStorage, String) {
    let estate = Uuid::new_v4();
    let storage = PostgresStorage::new(EstateConfiguration::new(
        estate,
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres");
    storage.open(schema).expect("open schema");
    (storage, ESTATE_SCHEMA_NAME.to_string())
}

pub(super) fn ladder_table(cols: Vec<ColumnDeclaration>) -> Vec<TableDeclaration> {
    vec![TableDeclaration::new("hop_items", cols, vec!["id".to_string()])]
}

/// A fresh estate with rows a, b, c in `midstream_items` and the view
/// `midstream_scan`, whose WHERE clause raises on row c after a and b are
/// sent. The message is the append-only trigger's text (P0001), so the
/// mapped error is the typed `AppendOnlyViolation`.
pub(super) fn open_midstream(url: &str) -> PostgresStorage {
    let schema = SchemaDeclaration::new(
        "PostgresStreamedError",
        1,
        vec![TableDeclaration::new(
            "midstream_items",
            vec![ColumnDeclaration::text("label")],
            vec!["label".to_string()],
        )],
    );
    let (storage, namespace) = open_with(url, &schema);
    for label in ["a", "b", "c"] {
        let mut m = BTreeMap::new();
        m.insert("label".to_string(), TypedValue::Text(label.into()));
        storage.row_store().insert("midstream_items", m).expect("insert");
    }
    let mut client = postgres::Client::connect(url, postgres::NoTls).expect("raw client");
    client
        .batch_execute(&format!(
            "CREATE FUNCTION \"{namespace}\".midstream_check(label text) RETURNS boolean LANGUAGE plpgsql AS $$ \
             BEGIN IF label = 'c' THEN RAISE EXCEPTION 'table midstream_items is append-only'; END IF; RETURN true; END $$; \
             CREATE VIEW \"{namespace}\".midstream_scan AS SELECT label FROM \"{namespace}\".midstream_items \
             WHERE \"{namespace}\".midstream_check(label)"
        ))
        .expect("raw function and view");
    storage
}

pub(super) fn is_midstream_append_only<T: std::fmt::Debug>(result: &Result<T, StorageError>) -> bool {
    matches!(result, Err(StorageError::AppendOnlyViolation { table }) if table == "midstream_items")
}
