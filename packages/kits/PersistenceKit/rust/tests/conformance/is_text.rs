use std::collections::BTreeMap;

use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::{
    Column, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage, StorageError, StoragePredicate as P,
    TableDeclaration, TypedValue as V,
};
use uuid::Uuid;

use super::like_support::sorted_texts;

pub fn is_text(backend: &str, storage: &dyn Storage) {
    let columns = vec![
        ColumnDeclaration::text("id"), ColumnDeclaration::text("s").nullable(),
        ColumnDeclaration::int("n").nullable(), ColumnDeclaration::uuid("u").nullable(),
        ColumnDeclaration::timestamp("ts").nullable(),
    ];
    storage.open(&SchemaDeclaration::new("TextPredicate", 1, vec![
        TableDeclaration::new("cells", columns.clone(), vec!["id".into()]),
    ])).unwrap();
    let mut cells = vec![
        ("text", Some(V::Text("hello".into()))),
        ("empty", Some(V::Text(String::new()))),
        ("null", Some(V::Null)),
        ("absent", None),
    ];
    if backend != "PostgreSQL" {
        cells.push(("blob", Some(V::Blob(vec![0x35]))));
    }
    let rows: Vec<BTreeMap<String, V>> = cells.into_iter().map(|(id, value)| {
        let mut row = BTreeMap::from([("id".to_string(), V::Text(id.into()))]);
        let (u, ts) = if id == "text" {
            (V::Uuid(Uuid::from_u128(1)), V::Timestamp(1_700_000_000_000))
        } else {
            (V::Null, V::Null)
        };
        if let Some(value) = value { row.extend([("s".into(), value), ("u".into(), u), ("ts".into(), ts)]); }
        row
    }).collect();
    for row in &rows { storage.row_store().insert("cells", row.clone()).unwrap(); }
    let dataset = storage.dataset_store().unwrap();
    let dataset_id = Uuid::new_v4();
    dataset.create_dataset(dataset_id, &DatasetSchema { columns, primary_key_column: None }, &[]).unwrap();
    dataset.append_rows(dataset_id, &rows).unwrap();
    let text = P::IsText(Column::new("cells", "s"));
    let uuid = P::IsText(Column::new("cells", "u"));
    let timestamp = P::IsText(Column::new("cells", "ts"));
    let (other, rest) = if backend == "PostgreSQL" {
        (vec!["absent", "null"], vec!["absent", "empty", "null"])
    } else {
        (vec!["absent", "blob", "null"], vec!["absent", "blob", "empty", "null"])
    };
    for (predicate, expected) in [
        (text.clone(), vec!["empty", "text"]),
        (P::Not(Box::new(text.clone())), other),
        (uuid.clone(), vec!["text"]),
        (P::Not(Box::new(uuid)), rest.clone()),
        (timestamp.clone(), vec!["text"]),
        (P::Not(Box::new(timestamp)), rest),
    ] {
        let row_hits = storage.row_store().query("cells", Some(&predicate), &[], None, None).unwrap();
        assert_eq!(sorted_texts(&row_hits, "id"), expected, "{backend}: row store {predicate:?}");
        let dataset_hits = dataset.query_rows(dataset_id, Some(&predicate), &[], None, None, None).unwrap();
        assert_eq!(sorted_texts(&dataset_hits, "id"), expected, "{backend}: dataset store {predicate:?}");
    }
    let missing = P::IsText(Column::new("cells", "missing"));
    let wrong = P::IsText(Column::new("cells", "n"));
    let refusals = [
        ("cells", missing.clone(), "missing", false),
        ("cells", P::And(vec![P::IsTrue, missing.clone()]), "missing", false),
        ("cells", P::Not(Box::new(missing)), "missing", false),
        ("cells", wrong.clone(), "n", true),
        ("cells", P::And(vec![P::IsTrue, wrong.clone()]), "n", true),
        ("cells", P::Not(Box::new(wrong)), "n", true),
        ("nowhere", text, "s", false),
    ];
    let refusal = |table: &str, column: &str, mismatch: bool, actual: &str| if mismatch {
        StorageError::TypeMismatch { column: column.into(), expected: ColumnType::Text, actual: actual.into() }
    } else {
        StorageError::UndeclaredColumn { table: table.into(), column: column.into() }
    };
    for (table, predicate, column, mismatch) in refusals {
        let error = storage.row_store().count(table, Some(&predicate)).unwrap_err();
        assert_eq!(error, refusal(table, column, mismatch, "int"), "{backend}: row store {predicate:?} on {table}");
        if table != "cells" { continue; }
        let error = dataset.query_rows(dataset_id, Some(&predicate), &[], None, None, None).unwrap_err();
        let actual = if backend == "SQLite" { "INTEGER" } else { "int" };
        let expected = refusal(&dataset_table_name(dataset_id), column, mismatch, actual);
        assert_eq!(error, expected, "{backend}: dataset store {predicate:?}");
    }
    dataset.drop_dataset(dataset_id).unwrap();
    storage.close().unwrap();
}
