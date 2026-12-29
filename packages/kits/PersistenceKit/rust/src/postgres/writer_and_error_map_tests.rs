// codechi:test zit
//! The PostgreSQL timestamp writer and error mapping, without a server.

use super::*;
use crate::timestamp::{MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};

/// Every instant of the shared fixture binds as itself (it is inside the
/// clamp), and prints the fixture text in chrono's proleptic calendar.
#[test]
fn timestamp_param_matches_the_shared_fixture() {
    let fixture = include_str!("../../../Tests/Conformance/timestamp_text_edges.tsv");
    let mut rows = 0;
    // Writer rows only: a reader-only row (fourth column `read`) is
    // external text no writer prints.
    for line in fixture.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.get(3) == Some(&"read") {
            continue;
        }
        let ms: i64 = f[0].parse().unwrap();
        let dt = timestamp_param(ms);
        assert_eq!(dt.timestamp_millis(), ms, "{}", f[2]);
        assert_eq!(dt.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(), f[1], "{}", f[2]);
        rows += 1;
    }
    assert_eq!(rows, 20);
}

/// Out-of-range instants clamp as the SQLite writer does: below year 1 to
/// the floor, above year 9999 to the ceiling, never to the epoch.
#[test]
fn timestamp_param_clamps_like_sqlite() {
    assert_eq!(timestamp_param(MAX_ROUND_TRIP_MS + 1).timestamp_millis(), MAX_ROUND_TRIP_MS);
    assert_eq!(timestamp_param(i64::MAX).timestamp_millis(), MAX_ROUND_TRIP_MS);
    assert_eq!(timestamp_param(MIN_ROUND_TRIP_MS - 1).timestamp_millis(), MIN_ROUND_TRIP_MS);
    assert_eq!(timestamp_param(i64::MIN).timestamp_millis(), MIN_ROUND_TRIP_MS);
    // Year 10000 is past the ceiling.
    assert_eq!(timestamp_param(253_402_300_800_000).timestamp_millis(), MAX_ROUND_TRIP_MS);
}

/// NULL binds into a parameter of any type, writing no bytes: TEXT,
/// UUID and BYTEA included, which a typed `Option<i64>` is refused for.
#[test]
fn null_param_accepts_every_parameter_type() {
    use postgres::types::{IsNull, Type};
    let param = to_param(&TypedValue::Null);
    for ty in [Type::TEXT, Type::UUID, Type::BYTEA, Type::INT8, Type::TIMESTAMPTZ, Type::JSONB] {
        let mut out = postgres::types::private::BytesMut::new();
        match param.to_sql_checked(&ty, &mut out) {
            Ok(IsNull::Yes) => assert!(out.is_empty(), "{ty}"),
            Ok(IsNull::No) => panic!("NULL into {ty} wrote a value"),
            Err(e) => panic!("NULL into {ty}: {e}"),
        }
    }
}

#[test]
fn typed_pg_error_maps_by_sqlstate() {
    match typed_pg_error(Some(&SqlState::UNIQUE_VIOLATION), "localised text", "t") {
        Some(StorageError::DuplicateKey { table, key }) => {
            assert_eq!(table, "t");
            assert_eq!(key, "(unique constraint)");
        }
        other => panic!("expected DuplicateKey, got {other:?}"),
    }
    match typed_pg_error(Some(&SqlState::RAISE_EXCEPTION), "table ledger is append-only", "label") {
        Some(StorageError::AppendOnlyViolation { table }) => assert_eq!(table, "ledger"),
        other => panic!("expected AppendOnlyViolation, got {other:?}"),
    }
    // A raise_exception that is not our trigger stays a backend error,
    // even when it mentions "append-only".
    assert!(typed_pg_error(Some(&SqlState::RAISE_EXCEPTION), "some other raise", "t").is_none());
    assert!(typed_pg_error(Some(&SqlState::RAISE_EXCEPTION), "append-only rows are kept", "t").is_none());
    // Message text alone does not map: the SQLSTATE decides.
    assert!(typed_pg_error(Some(&SqlState::SYNTAX_ERROR), "duplicate key value", "t").is_none());
    assert!(typed_pg_error(None, "duplicate key value violates unique constraint", "t").is_none());
}

#[test]
fn server_error_text_withholds_22_and_23() {
    let rows = [
        (
            "22001",
            "value too long for type character varying(3): 'secret'",
            "SQLSTATE 22001 (message withheld: it can quote row values)",
        ),
        (
            "23505",
            "duplicate key value violates unique constraint \"t_pkey\"",
            "SQLSTATE 23505 (message withheld: it can quote row values)",
        ),
        ("3D000", "database \"estate\" does not exist", "database \"estate\" does not exist"),
        (
            "28P01",
            "password authentication failed for user \"moot\"",
            "password authentication failed for user \"moot\"",
        ),
        ("02000", "no data", "no data"),
        ("", "server closed", "server closed"),
    ];
    for (code, message, expected) in rows {
        assert_eq!(server_error_text(code, message), expected, "SQLSTATE {code:?}");
    }
}
