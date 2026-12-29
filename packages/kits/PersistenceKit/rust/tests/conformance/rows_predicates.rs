//! Row and predicate fixtures.

use persistence_kit::{Column, OrderClause, OrderDirection, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::{Factory, test_schema};

pub(super) fn row_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");
    let rows = storage.row_store();

    for i in 0..10i64 {
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
        row.insert("flags".into(), TypedValue::Bitmap(i & 0x0F));
        row.insert("name".into(), TypedValue::Text(format!("item-{i}")));
        row.insert("count".into(), TypedValue::Int(i * 10));
        row.insert("created".into(), TypedValue::Timestamp(1_700_000_000 + i));
        row.insert("active".into(), TypedValue::Bool(i % 2 == 0));
        row.insert("score".into(), TypedValue::Float(i as f64 * 1.5));
        rows.insert("items", row).unwrap();
    }

    assert_eq!(
        rows.count("items", None).unwrap(),
        10,
        "{backend}: count after 10 inserts"
    );

    let active = rows
        .count(
            "items",
            Some(&StoragePredicate::Eq(
                Column::new("items", "active"),
                TypedValue::Bool(true),
            )),
        )
        .unwrap();
    assert_eq!(active, 5, "{backend}: active=true count");

    let ordered = rows
        .query(
            "items",
            None,
            &[OrderClause::new(
                Column::new("items", "count"),
                OrderDirection::Ascending,
            )],
            Some(3),
            None,
        )
        .unwrap();
    assert_eq!(ordered.len(), 3, "{backend}: limit honored");
    assert_eq!(
        ordered[0].get("count"),
        Some(&TypedValue::Int(0)),
        "{backend}: ascending order"
    );
    assert_eq!(
        ordered[2].get("count"),
        Some(&TypedValue::Int(20)),
        "{backend}: ascending tail"
    );

    storage.close().unwrap();
}

pub(super) fn predicate_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");
    let rows = storage.row_store();

    for bits in [0x01i64, 0x03, 0x07, 0x0F, 0x10, 0x80] {
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
        row.insert("flags".into(), TypedValue::Bitmap(bits));
        row.insert("name".into(), TypedValue::Text(format!("bits_{bits}")));
        row.insert("count".into(), TypedValue::Int(bits));
        row.insert("created".into(), TypedValue::Timestamp(1_700_000_000));
        rows.insert("items", row).unwrap();
    }

    let col = Column::new("items", "flags");
    let count_col = Column::new("items", "count");
    let c = |p: StoragePredicate| rows.count("items", Some(&p)).unwrap();

    assert_eq!(
        c(StoragePredicate::BitmaskAll {
            column: col.clone(),
            mask: 0x01
        }),
        4,
        "{backend}: bitmaskAll 0x01"
    );
    assert_eq!(
        c(StoragePredicate::BitmaskAll {
            column: col.clone(),
            mask: 0x07
        }),
        2,
        "{backend}: bitmaskAll 0x07"
    );
    assert_eq!(
        c(StoragePredicate::BitmaskAny {
            column: col.clone(),
            mask: 0x90
        }),
        2,
        "{backend}: bitmaskAny 0x90"
    );
    assert_eq!(
        c(StoragePredicate::BitmaskNone {
            column: col.clone(),
            mask: 0xF0
        }),
        4,
        "{backend}: bitmaskNone 0xF0"
    );
    assert_eq!(
        c(StoragePredicate::BitwiseEq {
            column: col.clone(),
            expected: 0x03,
            mask: 0x0F
        }),
        1,
        "{backend}: bitwiseEq 0x03"
    );

    assert_eq!(
        c(StoragePredicate::And(vec![
            StoragePredicate::BitmaskAll {
                column: col.clone(),
                mask: 0x01
            },
            StoragePredicate::BitmaskNone {
                column: col.clone(),
                mask: 0xF0
            },
        ])),
        4,
        "{backend}: AND combination"
    );
    assert_eq!(
        c(StoragePredicate::Or(vec![
            StoragePredicate::Eq(col.clone(), TypedValue::Bitmap(0x10)),
            StoragePredicate::Eq(col.clone(), TypedValue::Bitmap(0x80)),
        ])),
        2,
        "{backend}: OR combination"
    );
    assert_eq!(
        c(StoragePredicate::Not(Box::new(
            StoragePredicate::BitmaskAll {
                column: col.clone(),
                mask: 0x01
            }
        ))),
        2,
        "{backend}: NOT combination"
    );
    assert_eq!(
        c(StoragePredicate::Gt(count_col, TypedValue::Int(10))),
        3,
        "{backend}: count > 10"
    );
    assert_eq!(
        c(StoragePredicate::In(
            col,
            vec![TypedValue::Bitmap(0x01), TypedValue::Bitmap(0x80)]
        )),
        2,
        "{backend}: IN"
    );

    storage.close().unwrap();
}
