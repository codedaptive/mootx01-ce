// codechi:test zit
//! A TIMESTAMPTZ read from PostgreSQL is accepted only inside the codec's
//! round-trip range, [`MIN_ROUND_TRIP_MS`, `MAX_ROUND_TRIP_MS`]
//! (0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z) after the
//! microseconds are floored to the millisecond (PERSISTENCEKIT_SPEC I-3). A
//! stored value outside it, PostgreSQL's `infinity` and `-infinity` included,
//! raises `CorruptStoredValue` naming the table, the column and the stored
//! value; it is never clamped. Every read path refuses it the same way: the
//! row reader, the lenient scan (skipped and counted, I-3b) and the inventory
//! snapshot. The values are written by SQL, since the kit writers clamp to
//! the range and cannot store them.
//!
//! Live only when PERSISTENCEKIT_PG_URL names a scratch server.

use crate::common;

use common::TestDatabase;
use persistence_kit::error::StorageError;
use persistence_kit::inventory_snapshot::{InventorySnapshotError, InventorySnapshotLimits};
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::timestamp::{MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};
use persistence_kit::types::TypedValue;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage, ESTATE_SCHEMA_NAME};
use uuid::Uuid;

/// The refused values: the SQL that stores each, and the value its stored
/// text names. The raw value is PostgreSQL's own, microseconds since
/// 2000-01-01T00:00:00Z, with i64::MAX and i64::MIN named as the server
/// names them.
const REFUSED: &[(&str, &str)] = &[
    ("'infinity'::timestamptz", "infinity"),
    ("'-infinity'::timestamptz", "-infinity"),
    // 10000-01-01T00:00:00Z: one millisecond past the ceiling. chrono reads
    // it (its range ends in year 262142), so only the range check refuses it.
    ("make_timestamptz(10000, 1, 1, 0, 0, 0, 'UTC')", "252455616000000000 microseconds since 2000-01-01T00:00:00Z"),
    // One microsecond before 0001-01-01T00:00:00Z floors to the millisecond
    // before the floor.
    (
        "'0001-01-01T00:00:00Z'::timestamptz - interval '1 microsecond'",
        "-63082281600000001 microseconds since 2000-01-01T00:00:00Z",
    ),
];

/// The stored text for a refused value `value`.
fn text(value: &str) -> String {
    format!("postgres read failed: timestamp {value} is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z")
}

fn schema(table: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        "PostgresTimestampRange",
        1,
        vec![
            TableDeclaration::new(
                table,
                vec![ColumnDeclaration::int("id"), ColumnDeclaration::timestamp("at")],
                vec!["id".to_string()],
            ),
            TableDeclaration::new("nodes", vec![ColumnDeclaration::int("id")], vec!["id".to_string()]),
        ],
    )
}

fn postgres_storage(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage")
}

/// Runs static, test-owned SQL against the estate schema.
fn execute(client: &mut postgres::Client, sql: &str) {
    client.batch_execute(sql).unwrap_or_else(|error| panic!("{sql}: {error}"));
}

/// The two bounds read back as themselves; each refused value raises
/// `CorruptStoredValue` naming the table, the column and the value, and the
/// lenient scan skips and counts its row.
#[test]
fn postgres_timestamp_read_refuses_a_value_outside_the_range() {
    let Some(db) = TestDatabase::from_env("postgres_timestamp_read_refuses_a_value_outside_the_range") else {
        return;
    };
    let table = "timestamp_range_items";
    let qualified = format!("\"{ESTATE_SCHEMA_NAME}\".\"{table}\"");
    let storage = postgres_storage(db.url());
    storage.open(&schema(table)).expect("open");
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("connect");

    // The bounds: the floor, and the last microsecond of 9999, which floors
    // to the ceiling millisecond.
    execute(
        &mut client,
        &format!(
            "INSERT INTO {qualified} (\"id\", \"at\") VALUES \
             (0, '0001-01-01T00:00:00Z'::timestamptz), (1, '9999-12-31T23:59:59.999999Z'::timestamptz)"
        ),
    );
    let mut rows = storage.row_store().query(table, None, &[], None, None).expect("the bounds read");
    rows.sort_by_key(|row| match row.get("id") {
        Some(TypedValue::Int(id)) => *id,
        other => panic!("id column read back as {other:?}"),
    });
    assert_eq!(rows[0].get("at"), Some(&TypedValue::Timestamp(MIN_ROUND_TRIP_MS)), "the floor reads");
    assert_eq!(rows[1].get("at"), Some(&TypedValue::Timestamp(MAX_ROUND_TRIP_MS)), "the ceiling reads");
    execute(&mut client, &format!("DELETE FROM {qualified}"));

    for (sql, value) in REFUSED {
        execute(&mut client, &format!("INSERT INTO {qualified} (\"id\", \"at\") VALUES (7, {sql})"));
        let error = storage.row_store().query(table, None, &[], None, None).expect_err("refused");
        assert_eq!(
            error,
            StorageError::CorruptStoredValue {
                table: table.to_owned(),
                column: "at".to_owned(),
                stored_text: text(value),
            },
            "{sql}: the row read refuses it"
        );
        let (scanned, skipped) =
            storage.row_store().query_skip_corrupt(table, None, &[], None, None).expect("lenient scan");
        assert!(scanned.is_empty() && skipped == 1, "{sql}: the lenient scan skips the row");
        execute(&mut client, &format!("DELETE FROM {qualified}"));
    }
    storage.close().unwrap();
}

/// The inventory snapshot reads through `read_value` and raises the same error.
#[test]
fn postgres_timestamp_snapshot_refuses_a_value_outside_the_range() {
    let Some(db) = TestDatabase::from_env("postgres_timestamp_snapshot_refuses_a_value_outside_the_range") else {
        return;
    };
    let qualified = format!("\"{ESTATE_SCHEMA_NAME}\".\"drawers\"");
    let storage = postgres_storage(db.url());
    storage.open(&schema("drawers")).expect("open");
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("connect");
    for (sql, value) in REFUSED {
        execute(&mut client, &format!("INSERT INTO {qualified} (\"id\", \"at\") VALUES (7, {sql})"));
        let error = storage
            .capture_inventory_snapshot(InventorySnapshotLimits::production())
            .expect_err("refused");
        assert_eq!(
            error,
            InventorySnapshotError::Storage(StorageError::CorruptStoredValue {
                table: "drawers".to_owned(),
                column: "at".to_owned(),
                stored_text: text(value),
            }),
            "{sql}: the snapshot refuses it"
        );
        execute(&mut client, &format!("DELETE FROM {qualified}"));
    }
    storage.close().unwrap();
}
