// codechi:test zit
//! Predicates and projections over a dataset.

use uuid::Uuid;
use persistence_kit::{Column, Storage, TypedValue};
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::predicate::StoragePredicate;
use super::support::*;

/// Predicate filtering: query with a value equality predicate.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn predicate_filters_by_value() {
    let Some(url) = pg_test_url("predicate_filters_by_value") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("tag"), int_col("n")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[("tag", TypedValue::Text("x".to_string())), ("n", TypedValue::Int(1))]),
        row(&[("tag", TypedValue::Text("y".to_string())), ("n", TypedValue::Int(2))]),
        row(&[("tag", TypedValue::Text("x".to_string())), ("n", TypedValue::Int(3))]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    // Filter: tag = "x"
    let table_name = format!("ds_{}", id.as_simple());
    let pred = StoragePredicate::Eq(
        Column { table: table_name, name: "tag".to_string() },
        TypedValue::Text("x".to_string()),
    );
    let result = ds.query_rows(id, Some(&pred), &[], None, None, None).expect("query_rows");
    assert_eq!(result.len(), 2, "expect 2 rows with tag=x");

    ds.drop_dataset(id).expect("drop_dataset");
}

/// Column projection: query with columns=[\"tag\"] should return only the
/// requested column, not the full row.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn projection_returns_subset_of_columns() {
    let Some(url) = pg_test_url("projection_returns_subset_of_columns") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("name"), int_col("age"), float_col("score")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[
            ("name", TypedValue::Text("Alice".to_string())),
            ("age", TypedValue::Int(30)),
            ("score", TypedValue::Float(9.5)),
        ]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    let columns = vec!["name".to_string()];
    let result = ds.query_rows(id, None, &[], None, None, Some(&columns)).expect("query_rows");
    assert_eq!(result.len(), 1);
    let r = &result[0];
    assert!(r.values.contains_key("name"), "expected 'name' column in result");
    assert!(!r.values.contains_key("age"), "'age' should not appear in projected result");
    assert!(!r.values.contains_key("score"), "'score' should not appear in projected result");

    ds.drop_dataset(id).expect("drop_dataset");
}

/// An empty dataset projection returns every user column, as `None` does.
#[test]
fn empty_projection_returns_every_column_postgres() {
    let Some(url) = pg_test_url("empty_projection_returns_every_column_postgres") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("name"), int_col("age"), float_col("score")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");
    let expected = row(&[
        ("name", TypedValue::Text("Alice".to_string())),
        ("age", TypedValue::Int(30)),
        ("score", TypedValue::Float(9.5)),
    ]);
    ds.append_rows(id, &[expected.clone()]).expect("append_rows");

    let projections: [Option<&[String]>; 2] = [None, Some(&[])];
    for columns in projections {
        let rows = ds.query_rows(id, None, &[], None, None, columns).expect("query_rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].values, expected, "None and an empty projection return every user column");
    }
    ds.drop_dataset(id).expect("drop_dataset");
}
