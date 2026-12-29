// codechi:test zit
//! Schema recovery after a schema-cache miss.

use uuid::Uuid;
use persistence_kit::{Storage, TypedValue};
use persistence_kit::dataset_store::DatasetSchema;
use super::support::*;

// ---------------------------------------------------------------------------
// Schema recovery tests (cache-miss round-trip)
// ---------------------------------------------------------------------------
//
// These tests simulate process restart by creating TWO separate PostgresStorage
// instances over the same database (the database is the estate; each storage
// is minted with its own estate ID, as callers do) with independent in-process
// schema caches. Dataset created via storage1 (cache populated); queried via
// storage2 (cache empty → schema recovery path exercised).
//
// Same live gate as the rest of the suite (`pg_test_url`): they run only
// against a live server.

/// Schema recovery on query_rows cache miss.
///
/// Creates a dataset via storage1 (cache populated), then opens a second
/// storage over the same estate + DB (fresh empty cache), and calls
/// query_rows. Recovery must:
///   - derive the schema from information_schema
///   - project only user columns (no `__ds_pk` in results)
///   - return the correct row count
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn schema_recovery_query_rows_after_cache_miss() {
    let Some(url) = pg_test_url("schema_recovery_query_rows_after_cache_miss") else { return };

    let storage1 = make_storage(&url);
    let ds1 = storage1.dataset_store().expect("dataset_store() on storage1");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("name"), float_col("score")],
        primary_key_column: None,
    };
    ds1.create_dataset(id, &schema, &[]).expect("create_dataset");

    ds1.append_rows(id, &[
        row(&[("name", TypedValue::Text("Alice".to_string())), ("score", TypedValue::Float(1.0))]),
        row(&[("name", TypedValue::Text("Bob".to_string())),   ("score", TypedValue::Float(2.0))]),
    ]).expect("append_rows");

    // Simulate process restart: fresh storage over the same database, empty cache.
    let storage2 = make_storage(&url);
    let ds2 = storage2.dataset_store().expect("dataset_store() on storage2");

    // Recovery path: schema cache is empty; must derive from information_schema.
    let results = ds2.query_rows(id, None, &[], None, None, None)
        .expect("query_rows via recovered schema");

    assert_eq!(results.len(), 2, "expected 2 rows after schema recovery");

    for r in &results {
        // The synthetic `__ds_pk` column must NOT appear in the returned rows.
        assert!(
            !r.values.contains_key("__ds_pk"),
            "D8 recovery must exclude __ds_pk from results; got keys: {:?}",
            r.values.keys().collect::<Vec<_>>()
        );
        // User columns must be present.
        assert!(r.values.contains_key("name"), "expected 'name' column in recovered result");
        assert!(r.values.contains_key("score"), "expected 'score' column in recovered result");
    }

    ds1.drop_dataset(id).expect("drop_dataset");
}

/// Schema recovery on column_stats cache miss — f64 wire rule.
///
/// Verifies that MIN/MAX for a DOUBLE PRECISION column decode as
/// TypedValue::Float(f64) even when the schema is recovered from
/// information_schema rather than populated by create_dataset. Without a type hint,
/// read_value defaults to the integer path and returns TypedValue::Null for f64
/// aggregates.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn schema_recovery_column_stats_f64_after_cache_miss() {
    let Some(url) = pg_test_url("schema_recovery_column_stats_f64_after_cache_miss") else { return };

    let storage1 = make_storage(&url);
    let ds1 = storage1.dataset_store().expect("dataset_store() on storage1");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![float_col("value")],
        primary_key_column: None,
    };
    ds1.create_dataset(id, &schema, &[]).expect("create_dataset");

    ds1.append_rows(id, &[
        row(&[("value", TypedValue::Float(1.5))]),
        row(&[("value", TypedValue::Float(3.5))]),
    ]).expect("append_rows");

    // Simulate process restart.
    let storage2 = make_storage(&url);
    let ds2 = storage2.dataset_store().expect("dataset_store() on storage2");

    let stats = ds2.column_stats(id, "value")
        .expect("column_stats via recovered schema");

    assert_eq!(stats.count, 2, "expected count=2 after D8 recovery");

    // f64 wire rule: MIN/MAX must be TypedValue::Float, never Null or Int.
    match stats.min {
        TypedValue::Float(v) => assert!(
            (v - 1.5).abs() < 1e-10,
            "D8-recovered column_stats min should be 1.5, got {v}"
        ),
        other => panic!(
            "D8-recovered column_stats min for DOUBLE PRECISION must be TypedValue::Float, got {other:?}"
        ),
    }
    match stats.max {
        TypedValue::Float(v) => assert!(
            (v - 3.5).abs() < 1e-10,
            "D8-recovered column_stats max should be 3.5, got {v}"
        ),
        other => panic!(
            "D8-recovered column_stats max for DOUBLE PRECISION must be TypedValue::Float, got {other:?}"
        ),
    }

    ds1.drop_dataset(id).expect("drop_dataset");
}
