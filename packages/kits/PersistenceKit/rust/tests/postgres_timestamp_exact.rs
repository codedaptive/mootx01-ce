// codechi:test zit
//! A timestamp written through PostgreSQL reads back as exactly the epoch
//! millisecond the timestamp codec gives the same instant, and as the same
//! value SQLite and InMemory read back (PERSISTENCEKIT_SPEC I-3). The writer
//! binds `ms * 1000` integer microseconds (`timestamp_param`) and the reader
//! (`read_value`) takes the floor of the stored microseconds, which is the
//! floor `parse_iso8601` applies to fraction digits past the millisecond.
//! A stored value outside 0001-9999 is refused; that is
//! tests/postgres_timestamp_range.rs.
//!
//! The cases cover the clamp bounds (0001-01-01 and 9999-12-31T23:59:59.999),
//! pre-1970 instants on both sides of a second boundary, leap days (including
//! century years that are and are not leap years), single-millisecond
//! fractions, a deterministic sweep across the whole range, and microsecond
//! text written by SQL, which must floor as the text codec floors it.
//!
//! Live only when PERSISTENCEKIT_PG_URL names a scratch server.

use crate::common;

use common::{ScratchDir, TestDatabase};
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::timestamp::{
    clamp_round_trip_ms, format_iso8601, parse_iso8601, MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS,
};
use persistence_kit::types::TypedValue;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, PostgresStorage, SqliteStorage, Storage, ESTATE_SCHEMA_NAME,
};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The table every backend in this file writes and reads.
const TABLE: &str = "timestamp_items";

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "PostgresTimestampExact",
        1,
        vec![TableDeclaration::new(
            TABLE,
            vec![ColumnDeclaration::int("id"), ColumnDeclaration::timestamp("at")],
            vec!["id".to_string()],
        )],
    )
}

/// The named instants: each is written as its codec text so the case list
/// reads as the dates it pins.
const NAMED: &[&str] = &[
    "0001-01-01T00:00:00.000Z",
    "0001-01-01T00:00:00.001Z",
    "0004-02-29T23:59:59.999Z",
    "1582-10-04T12:00:00.500Z",
    "1582-10-15T00:00:00.000Z",
    "1600-02-29T12:00:00.500Z",
    "1700-03-01T00:00:00.001Z",
    "1900-01-01T00:00:00.123Z",
    "1904-02-29T06:07:08.009Z",
    "1969-12-31T23:59:59.001Z",
    "1969-12-31T23:59:59.999Z",
    "1970-01-01T00:00:00.000Z",
    "1970-01-01T00:00:00.001Z",
    "2000-02-29T00:00:00.000Z",
    "2001-01-01T00:00:00.000Z",
    "2024-02-29T23:59:59.999Z",
    "2100-02-28T23:59:59.999Z",
    "2400-02-29T06:07:08.009Z",
    "5432-07-08T09:10:11.012Z",
    "9999-12-31T23:59:59.999Z",
];

/// Every case as epoch milliseconds: the named instants, then a deterministic
/// sweep of the whole clamp range (a 64-bit LCG, so a failure names the same
/// millisecond on every run), then values outside the clamp, which store as
/// the nearest bound.
fn cases() -> Vec<i64> {
    let mut out: Vec<i64> = NAMED
        .iter()
        .map(|text| parse_iso8601(text).unwrap_or_else(|| panic!("{text} parses")))
        .collect();
    let span = (MAX_ROUND_TRIP_MS - MIN_ROUND_TRIP_MS) as u64 + 1;
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..512 {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        out.push(MIN_ROUND_TRIP_MS + ((state >> 1) % span) as i64);
    }
    out.extend([MIN_ROUND_TRIP_MS - 1, MAX_ROUND_TRIP_MS + 1, i64::MIN / 2, i64::MAX / 2]);
    out
}

/// Write every case through `storage`, then read them all back by id.
fn write_and_read(storage: &dyn Storage, cases: &[i64]) -> Vec<TypedValue> {
    storage.open(&schema()).expect("open");
    for (i, ms) in cases.iter().enumerate() {
        storage
            .row_store()
            .insert(
                TABLE,
                BTreeMap::from([
                    ("id".to_string(), TypedValue::Int(i as i64)),
                    ("at".to_string(), TypedValue::Timestamp(*ms)),
                ]),
            )
            .expect("insert");
    }
    let mut rows = storage.row_store().query(TABLE, None, &[], None, None).expect("query");
    rows.sort_by_key(|row| match row.get("id") {
        Some(TypedValue::Int(id)) => *id,
        other => panic!("id column read back as {other:?}"),
    });
    assert_eq!(rows.len(), cases.len(), "every case reads back");
    rows.iter().map(|row| row.get("at").cloned().expect("at column present")).collect()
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

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_timestamp_reads_back_the_codec_millisecond_across_the_range() {
    let Some(db) = TestDatabase::from_env("postgres_timestamp_reads_back_the_codec_millisecond_across_the_range")
    else {
        return;
    };
    let cases = cases();
    let postgres = postgres_storage(db.url());
    let from_postgres = write_and_read(&postgres, &cases);
    postgres.close().unwrap();

    let dir = ScratchDir::new("postgres-timestamp-exact");
    let sqlite = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    ))
    .expect("open sqlite storage");
    let from_sqlite = write_and_read(&sqlite, &cases);
    sqlite.close().unwrap();

    let in_memory = InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory));
    let from_in_memory = write_and_read(&in_memory, &cases);

    for (i, ms) in cases.iter().enumerate() {
        let stored = clamp_round_trip_ms(*ms);
        let text = format_iso8601(stored);
        // The codec's own round trip for the instant: text, then back.
        assert_eq!(parse_iso8601(&text), Some(stored), "case {i}: codec round trip of {text}");
        assert_eq!(
            from_postgres[i],
            TypedValue::Timestamp(stored),
            "case {i} ({ms} ms): PostgreSQL reads back the codec millisecond of {text}"
        );
        assert_eq!(from_postgres[i], from_sqlite[i], "case {i} ({text}): PostgreSQL and SQLite agree");
        // InMemory keeps the written value; within the clamp that is the
        // stored millisecond, and outside it the backends that store clamp.
        if (MIN_ROUND_TRIP_MS..=MAX_ROUND_TRIP_MS).contains(ms) {
            assert_eq!(from_postgres[i], from_in_memory[i], "case {i} ({text}): PostgreSQL and InMemory agree");
        }
    }
}

/// Microsecond values written by SQL, not by the kit, read back floored to
/// the millisecond: the instant `parse_iso8601` reads from the same text, so
/// a row a foreign writer stored reads the same in both ports.
#[test]
fn postgres_timestamp_floors_foreign_microseconds_as_the_text_codec_does() {
    let Some(db) = TestDatabase::from_env("postgres_timestamp_floors_foreign_microseconds_as_the_text_codec_does")
    else {
        return;
    };
    let texts = [
        "2024-02-29T12:34:56.789999Z",
        "2024-02-29T12:34:56.789001Z",
        "1969-12-31T23:59:59.999999Z",
        "1969-12-31T23:59:59.000001Z",
        "0001-01-01T00:00:00.000999Z",
        "9999-12-31T23:59:59.999999Z",
    ];
    let postgres = postgres_storage(db.url());
    postgres.open(&schema()).expect("open");
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("connect");
    for (i, text) in texts.iter().enumerate() {
        client
            .execute(
                &format!("INSERT INTO \"{ESTATE_SCHEMA_NAME}\".\"{TABLE}\" (\"id\", \"at\") VALUES ($1, $2::text::timestamptz)"),
                &[&(i as i64), text],
            )
            .expect("foreign insert");
    }
    let mut rows = postgres.row_store().query(TABLE, None, &[], None, None).expect("query");
    rows.sort_by_key(|row| match row.get("id") {
        Some(TypedValue::Int(id)) => *id,
        other => panic!("id column read back as {other:?}"),
    });
    for (i, text) in texts.iter().enumerate() {
        let expected = parse_iso8601(text).unwrap_or_else(|| panic!("{text} parses"));
        assert_eq!(
            rows[i].get("at"),
            Some(&TypedValue::Timestamp(expected)),
            "{text}: PostgreSQL floors to the millisecond parse_iso8601 reads"
        );
    }
    postgres.close().unwrap();
}
