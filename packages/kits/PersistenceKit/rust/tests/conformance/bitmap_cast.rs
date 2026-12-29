use std::collections::BTreeMap;

use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::{Column, ColumnDeclaration, SchemaDeclaration, Storage, StoragePredicate as P, TableDeclaration, TypedValue as V};
use uuid::Uuid;

use super::like_support::sorted_texts;

pub fn bitmap_cast(storage: &dyn Storage) {
    let columns = vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("b").nullable()];
    storage.open(&SchemaDeclaration::new("BitmapCast", 1, vec![
        TableDeclaration::new("cells", columns.clone(), vec!["id".into()]),
    ])).unwrap();
    let rows: Vec<BTreeMap<String, V>> = [
        ("neg", Some(V::Text("  -12abc".into()))),
        ("abc", Some(V::Text("abc".into()))),
        ("seven", Some(V::Text("7xyz".into()))),
        ("hex", Some(V::Text("0x1A".into()))),
        ("blob", Some(V::Blob(vec![0x35]))),
        ("posfloat", Some(V::Float(3.9))),
        ("negfloat", Some(V::Float(-1.9))),
        ("huge", Some(V::Float(1e20))),
        ("integer", Some(V::Int(6))),
        ("null", Some(V::Null)),
        ("absent", None),
    ].into_iter().map(|(id, value)| {
        let mut row = BTreeMap::from([("id".to_string(), V::Text(id.into()))]);
        if let Some(value) = value { row.insert("b".into(), value); }
        row
    }).collect();
    for row in &rows { storage.row_store().insert("cells", row.clone()).unwrap(); }
    let dataset = storage.dataset_store().unwrap();
    let dataset_id = Uuid::new_v4();
    dataset.create_dataset(dataset_id, &DatasetSchema { columns, primary_key_column: None }, &[]).unwrap();
    dataset.append_rows(dataset_id, &rows).unwrap();
    let col = Column::new("cells", "b");
    for (predicate, expected) in [
        (P::BitmaskAll { column: col.clone(), mask: 4 }, vec!["blob", "huge", "integer", "neg", "negfloat", "seven"]),
        (P::BitmaskAny { column: col.clone(), mask: 2 }, vec!["huge", "integer", "negfloat", "posfloat", "seven"]),
        (P::BitmaskNone { column: col.clone(), mask: 4 }, vec!["abc", "hex", "posfloat"]),
        (P::BitwiseEq { column: col, expected: 5, mask: 7 }, vec!["blob"]),
    ] {
        let row_hits = storage.row_store().query("cells", Some(&predicate), &[], None, None).unwrap();
        assert_eq!(sorted_texts(&row_hits, "id"), expected, "row store {predicate:?}");
        let dataset_hits = dataset.query_rows(dataset_id, Some(&predicate), &[], None, None, None).unwrap();
        assert_eq!(sorted_texts(&dataset_hits, "id"), expected, "dataset store {predicate:?}");
    }
    dataset.drop_dataset(dataset_id).unwrap();
    storage.close().unwrap();
}
