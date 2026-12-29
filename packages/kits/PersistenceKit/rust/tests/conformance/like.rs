//! LIKE fixtures: every vector matches the same rows on the row store and the dataset store.

use persistence_kit::{Column, ColumnDeclaration, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::like_support::{LIKE_ROWS, like_vectors, sorted_texts};
use super::support::{Factory, test_schema};

/// LIKE fixtures — every vector in `like_vectors` returns the same rows on the
/// row store and on the dataset store, on every backend.
pub(super) fn like_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");
    let rows = storage.row_store();
    for text in LIKE_ROWS {
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
        row.insert("flags".into(), TypedValue::Bitmap(0));
        row.insert("name".into(), TypedValue::Text((*text).into()));
        row.insert("count".into(), TypedValue::Int(0));
        row.insert("created".into(), TypedValue::Timestamp(1_700_000_000));
        rows.insert("items", row).unwrap();
    }

    let dataset = storage.dataset_store().expect("dataset_store()");
    let dataset_id = Uuid::new_v4();
    let dataset_schema = persistence_kit::dataset_store::DatasetSchema {
        columns: vec![ColumnDeclaration::text("name")],
        primary_key_column: None,
    };
    dataset.create_dataset(dataset_id, &dataset_schema, &[]).expect("create_dataset");
    let dataset_rows: Vec<BTreeMap<String, TypedValue>> = LIKE_ROWS
        .iter()
        .map(|t| BTreeMap::from([("name".to_string(), TypedValue::Text((*t).into()))]))
        .collect();
    dataset.append_rows(dataset_id, &dataset_rows).expect("append_rows");

    for (pattern, escape, expected) in like_vectors() {
        let mut expected: Vec<String> = expected.into_iter().map(String::from).collect();
        expected.sort();
        let predicate = StoragePredicate::LikePattern(Column::new("items", "name"), pattern.to_string(), escape);
        let forms = vec![("LikePattern", predicate)];
        for (form, predicate) in &forms {
            let got = rows.query("items", Some(predicate), &[], None, None).unwrap();
            assert_eq!(
                sorted_texts(&got, "name"),
                expected,
                "{backend}: row store {form} {pattern:?} escape {escape:?}"
            );
            let got = dataset
                .query_rows(dataset_id, Some(predicate), &[], None, None, None)
                .unwrap();
            assert_eq!(
                sorted_texts(&got, "name"),
                expected,
                "{backend}: dataset store {form} {pattern:?} escape {escape:?}"
            );
        }
    }

    // A substring search for a caller-supplied literal: escape_like_literal
    // keeps its `%` from acting as a wildcard.
    let contains_percent = StoragePredicate::LikePattern(
        Column::new("items", "name"),
        format!("%{}%", persistence_kit::escape_like_literal("%", '\\')),
        Some('\\'),
    );
    let got = rows.query("items", Some(&contains_percent), &[], None, None).unwrap();
    assert_eq!(sorted_texts(&got, "name"), vec!["100%", "a%c"], "{backend}: escaped substring");

    dataset.drop_dataset(dataset_id).unwrap();
    storage.close().unwrap();
}
