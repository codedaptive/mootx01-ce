// codechi:test zit
//! C-collation text ordering and column statistics.

use uuid::Uuid;
use persistence_kit::{Column, Storage, TypedValue};
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::predicate::{OrderClause, OrderDirection};
use super::support::*;

/// C-collation byte-order TEXT ordering.
///
/// Fixture: ["É", "a", "Z"]
/// Expected ORDER BY ASC: ["Z", "a", "É"]  (byte values: 0x5A, 0x61, 0xC3 0x89)
///
/// This verifies COLLATE "C" is in effect — standard C locale uses byte order,
/// which puts uppercase ASCII before lowercase, and all ASCII before multi-byte UTF-8.
#[test]
fn c_collation_text_ordering_byte_order() {
    let Some(url) = pg_test_url("c_collation_text_ordering_byte_order") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("word")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[("word", TypedValue::Text("É".to_string()))]),
        row(&[("word", TypedValue::Text("a".to_string()))]),
        row(&[("word", TypedValue::Text("Z".to_string()))]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    let col = Column { table: format!("ds_{}", id.as_simple()), name: "word".to_string() };
    let order = vec![OrderClause { column: col, direction: OrderDirection::Ascending }];
    let result = ds.query_rows(id, None, &order, None, None, None).expect("query_rows");

    assert_eq!(result.len(), 3);
    // COLLATE "C" byte order: 'Z' (0x5A) < 'a' (0x61) < 'É' (0xC3 0x89)
    assert_eq!(result[0].values["word"], TypedValue::Text("Z".to_string()));
    assert_eq!(result[1].values["word"], TypedValue::Text("a".to_string()));
    assert_eq!(result[2].values["word"], TypedValue::Text("É".to_string()));

    ds.drop_dataset(id).expect("drop_dataset");
}

/// C-collation: ASCII range byte order.
///
/// Fixture: ["apple", "Banana", "Cherry", "date"]
/// Expected ORDER BY ASC: ["Banana", "Cherry", "apple", "date"]
/// (uppercase 'B', 'C' (0x42, 0x43) < lowercase 'a', 'd' (0x61, 0x64))
#[test]
fn c_collation_text_ordering_ascii_range() {
    let Some(url) = pg_test_url("c_collation_text_ordering_ascii_range") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("fruit")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[("fruit", TypedValue::Text("apple".to_string()))]),
        row(&[("fruit", TypedValue::Text("Banana".to_string()))]),
        row(&[("fruit", TypedValue::Text("Cherry".to_string()))]),
        row(&[("fruit", TypedValue::Text("date".to_string()))]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    let col = Column { table: format!("ds_{}", id.as_simple()), name: "fruit".to_string() };
    let order = vec![OrderClause { column: col, direction: OrderDirection::Ascending }];
    let result = ds.query_rows(id, None, &order, None, None, None).expect("query_rows");

    assert_eq!(result.len(), 4);
    assert_eq!(result[0].values["fruit"], TypedValue::Text("Banana".to_string()));
    assert_eq!(result[1].values["fruit"], TypedValue::Text("Cherry".to_string()));
    assert_eq!(result[2].values["fruit"], TypedValue::Text("apple".to_string()));
    assert_eq!(result[3].values["fruit"], TypedValue::Text("date".to_string()));

    ds.drop_dataset(id).expect("drop_dataset");
}

/// column_stats float column: verifies f64 wire rule.
///
/// MIN/MAX for a FLOAT (DOUBLE PRECISION) column must decode as
/// TypedValue::Float(f64) — never f32.
#[test]
fn column_stats_float_column_f64_wire() {
    let Some(url) = pg_test_url("column_stats_float_column_f64_wire") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![float_col("score")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[("score", TypedValue::Float(1.5))]),
        row(&[("score", TypedValue::Float(3.5))]),
        row(&[("score", TypedValue::Float(2.71))]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    let stats = ds.column_stats(id, "score").expect("column_stats");
    assert_eq!(stats.count, 3);
    assert_eq!(stats.null_count, 0);
    // Min/max must be TypedValue::Float (f64), not TypedValue::Int or anything else.
    match stats.min {
        TypedValue::Float(v) => assert!((v - 1.5).abs() < 1e-10, "min should be 1.5, got {v}"),
        other => panic!("column_stats min for FLOAT column should be TypedValue::Float, got {other:?}"),
    }
    match stats.max {
        TypedValue::Float(v) => assert!((v - 3.5).abs() < 1e-10, "max should be 3.5, got {v}"),
        other => panic!("column_stats max for FLOAT column should be TypedValue::Float, got {other:?}"),
    }

    ds.drop_dataset(id).expect("drop_dataset");
}

/// column_stats for an empty dataset: count=0, null_count=0, min/max=Null.
#[test]
fn column_stats_empty_dataset() {
    let Some(url) = pg_test_url("column_stats_empty_dataset") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![int_col("val")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let stats = ds.column_stats(id, "val").expect("column_stats on empty");
    assert_eq!(stats.count, 0);
    assert_eq!(stats.null_count, 0);
    assert_eq!(stats.min, TypedValue::Null);
    assert_eq!(stats.max, TypedValue::Null);

    ds.drop_dataset(id).expect("drop_dataset");
}

/// column_stats: all-null column has count=0, null_count=N.
#[test]
fn column_stats_all_nulls() {
    let Some(url) = pg_test_url("column_stats_all_nulls") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("anchor"), text_col("optional")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[("anchor", TypedValue::Text("a".to_string())), ("optional", TypedValue::Null)]),
        row(&[("anchor", TypedValue::Text("b".to_string())), ("optional", TypedValue::Null)]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    let stats = ds.column_stats(id, "optional").expect("column_stats all-null");
    assert_eq!(stats.count, 0, "COUNT of non-null should be 0");
    assert_eq!(stats.null_count, 2, "null_count should be 2");
    assert_eq!(stats.min, TypedValue::Null);
    assert_eq!(stats.max, TypedValue::Null);

    ds.drop_dataset(id).expect("drop_dataset");
}
