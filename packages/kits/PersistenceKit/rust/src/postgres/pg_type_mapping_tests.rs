// codechi:test zit
//! The information_schema data_type to `ColumnType` mapping (`pg_type_to_column_type`), without a server.

use super::pg_type_to_column_type;
use crate::ColumnType;

#[test]
fn text_maps_to_text() {
    assert_eq!(pg_type_to_column_type("text"), Some(ColumnType::Text));
}

#[test]
fn uuid_maps_to_uuid() {
    assert_eq!(pg_type_to_column_type("uuid"), Some(ColumnType::Uuid));
}

#[test]
fn bigint_maps_to_int() {
    // Covers Int, Bitmap, and Hlc — information_schema cannot distinguish them.
    // Returning ColumnType::Int is the correct wire choice for dataset columns.
    assert_eq!(pg_type_to_column_type("bigint"), Some(ColumnType::Int));
}

#[test]
fn timestamp_with_time_zone_maps_to_timestamp() {
    assert_eq!(
        pg_type_to_column_type("timestamp with time zone"),
        Some(ColumnType::Timestamp)
    );
}

#[test]
fn double_precision_maps_to_float() {
    assert_eq!(pg_type_to_column_type("double precision"), Some(ColumnType::Float));
}

#[test]
fn boolean_maps_to_bool() {
    assert_eq!(pg_type_to_column_type("boolean"), Some(ColumnType::Bool));
}

#[test]
fn bytea_maps_to_blob() {
    // Covers Blob and Fingerprint — information_schema cannot distinguish them.
    assert_eq!(pg_type_to_column_type("bytea"), Some(ColumnType::Blob));
}

#[test]
fn jsonb_maps_to_json() {
    assert_eq!(pg_type_to_column_type("jsonb"), Some(ColumnType::Json));
}

#[test]
fn unknown_type_returns_none() {
    // Unrecognised strings must return None so the caller can fail closed.
    assert_eq!(pg_type_to_column_type("integer"), None);
    assert_eq!(pg_type_to_column_type("numeric"), None);
    assert_eq!(pg_type_to_column_type("character varying"), None);
    assert_eq!(pg_type_to_column_type(""), None);
}

/// Coverage of all ColumnTypes against their information_schema.data_type strings.
///
/// Verifies that `pg_type_to_column_type` maps the catalog string to the
/// expected ColumnType for every type that `pg_dataset_type_sql` can emit.
///
/// Note: the information_schema.data_type string differs from the DDL fragment
/// emitted by `pg_dataset_type_sql` — e.g. DDL uses "TIMESTAMPTZ" but the
/// catalog stores "timestamp with time zone"; DDL uses "TEXT COLLATE \"C\"" but
/// the catalog stores "text". They are not the same strings; this test maps
/// the catalog strings, not the DDL fragments.
///
/// Mapping limits: Bitmap/Hlc both map to "bigint" → Int; Fingerprint maps
/// to "bytea" → Blob. These are the documented limits (acceptable — DDL is
/// only emitted by this codebase).
#[test]
fn round_trip_all_column_types() {
    // (original ColumnType, expected round-trip result, information_schema data_type string)
    let cases: &[(ColumnType, ColumnType, &str)] = &[
        (ColumnType::Text,        ColumnType::Text,      "text"),
        (ColumnType::Uuid,        ColumnType::Uuid,      "uuid"),
        (ColumnType::Int,         ColumnType::Int,       "bigint"),
        (ColumnType::Bitmap,      ColumnType::Int,       "bigint"),  // limit: maps to Int
        (ColumnType::Hlc,         ColumnType::Int,       "bigint"),  // limit: maps to Int
        (ColumnType::Timestamp,   ColumnType::Timestamp, "timestamp with time zone"),
        (ColumnType::Float,       ColumnType::Float,     "double precision"),
        (ColumnType::Bool,        ColumnType::Bool,      "boolean"),
        (ColumnType::Blob,        ColumnType::Blob,      "bytea"),
        (ColumnType::Fingerprint, ColumnType::Blob,      "bytea"),   // limit: maps to Blob
        (ColumnType::Json,        ColumnType::Json,      "jsonb"),
    ];

    for (original, expected_rt, data_type_str) in cases {
        let rt = pg_type_to_column_type(data_type_str);
        assert_eq!(
            rt,
            Some(*expected_rt),
            "pg_type_to_column_type({:?}) should be {:?} (for ColumnType::{:?})",
            data_type_str, expected_rt, original
        );
    }
}
