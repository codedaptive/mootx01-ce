//! Generated-column and append-only table fixtures.

use persistence_kit::{Column, StorageError, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::{Factory, append_only_schema, generated_schema};

pub(super) fn generated_column_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&generated_schema()).expect("open");
    let rows = storage.row_store();

    let gen_row = |id: Uuid, flags: i64, name: &str| {
        let mut m = BTreeMap::new();
        m.insert("id".to_string(), TypedValue::Uuid(id));
        m.insert("flags".to_string(), TypedValue::Bitmap(flags));
        m.insert("name".to_string(), TypedValue::Text(name.into()));
        m
    };
    let by_id =
        |id: Uuid| StoragePredicate::Eq(Column::new("gen_items", "id"), TypedValue::Uuid(id));

    let id_a = Uuid::new_v4(); // 0xA5 = 1010_0101: low=0x5, high=0xA, bit7 set
    let id_b = Uuid::new_v4(); // 0x42 = 0100_0010: low=0x2, high=0x4, bit7 clear
    rows.insert("gen_items", gen_row(id_a, 0xA5, "a")).unwrap();
    rows.insert("gen_items", gen_row(id_b, 0x42, "b")).unwrap();

    let rows_a = rows
        .query("gen_items", Some(&by_id(id_a)), &[], None, None)
        .unwrap();
    assert_eq!(rows_a.len(), 1, "{backend}: generated row A present");
    assert_eq!(
        rows_a[0].get("low_nibble"),
        Some(&TypedValue::Int(0x5)),
        "{backend}: low_nibble of 0xA5"
    );
    assert_eq!(
        rows_a[0].get("high_nibble"),
        Some(&TypedValue::Int(0xA)),
        "{backend}: high_nibble of 0xA5"
    );
    assert_eq!(
        rows_a[0].get("has_bit7"),
        Some(&TypedValue::Bool(true)),
        "{backend}: has_bit7 of 0xA5"
    );

    let rows_b = rows
        .query("gen_items", Some(&by_id(id_b)), &[], None, None)
        .unwrap();
    assert_eq!(
        rows_b[0].get("low_nibble"),
        Some(&TypedValue::Int(0x2)),
        "{backend}: low_nibble of 0x42"
    );
    assert_eq!(
        rows_b[0].get("has_bit7"),
        Some(&TypedValue::Bool(false)),
        "{backend}: has_bit7 of 0x42"
    );

    let low_is_five = rows
        .count(
            "gen_items",
            Some(&StoragePredicate::Eq(
                Column::new("gen_items", "low_nibble"),
                TypedValue::Int(0x5),
            )),
        )
        .unwrap();
    assert_eq!(low_is_five, 1, "{backend}: filter on generated column");

    // Updating the source column recomputes the generated value.
    let mut upd = BTreeMap::new();
    upd.insert("flags".to_string(), TypedValue::Bitmap(0x0F));
    rows.update("gen_items", upd, &by_id(id_b)).unwrap();
    let rows_b2 = rows
        .query("gen_items", Some(&by_id(id_b)), &[], None, None)
        .unwrap();
    assert_eq!(
        rows_b2[0].get("low_nibble"),
        Some(&TypedValue::Int(0xF)),
        "{backend}: generated recomputed on update"
    );
    assert_eq!(
        rows_b2[0].get("has_bit7"),
        Some(&TypedValue::Bool(false)),
        "{backend}: bit7 clear after 0x0F"
    );

    storage.close().unwrap();
}

pub(super) fn append_only_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&append_only_schema()).expect("open");
    let rows = storage.row_store();

    let ledger_row = |id: Uuid, entry: &str, amount: i64| {
        let mut m = BTreeMap::new();
        m.insert("id".to_string(), TypedValue::Uuid(id));
        m.insert("entry".to_string(), TypedValue::Text(entry.into()));
        m.insert("amount".to_string(), TypedValue::Int(amount));
        m
    };
    let by_id = |id: Uuid| StoragePredicate::Eq(Column::new("ledger", "id"), TypedValue::Uuid(id));

    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    rows.insert("ledger", ledger_row(id1, "first", 100))
        .unwrap();
    rows.insert("ledger", ledger_row(id2, "second", 200))
        .unwrap();

    let mut upd = BTreeMap::new();
    upd.insert("amount".to_string(), TypedValue::Int(999));
    assert!(
        matches!(
            rows.update("ledger", upd, &by_id(id1)),
            Err(StorageError::AppendOnlyViolation { .. })
        ),
        "{backend}: UPDATE rejected on append-only table"
    );
    assert!(
        matches!(
            rows.delete("ledger", &by_id(id1)),
            Err(StorageError::AppendOnlyViolation { .. })
        ),
        "{backend}: DELETE rejected on append-only table"
    );

    assert_eq!(
        rows.count("ledger", None).unwrap(),
        2,
        "{backend}: append-only rows intact"
    );
    let first = rows
        .query("ledger", Some(&by_id(id1)), &[], None, None)
        .unwrap();
    assert_eq!(
        first[0].get("amount"),
        Some(&TypedValue::Int(100)),
        "{backend}: original value unchanged"
    );

    storage.close().unwrap();
}
