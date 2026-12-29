// codechi:test zit
//! Unit tests of the canonical serialized length and the builder's byte boundary.

use super::*;
use super::serialized_storage_values_bytes::serialized_typed_value_bytes;
use crate::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;

#[test]
fn array_framing_has_four_bytes_for_empty_and_nested_values() {
    assert_eq!(serialized_typed_value_bytes(&TypedValue::Array(vec![])), 4);
    assert_eq!(
        serialized_storage_values_bytes(&BTreeMap::from([(
            "a".to_owned(),
            TypedValue::Array(vec![]),
        )])),
        6,
        "a=a:[]"
    );
    assert_eq!(
        serialized_typed_value_bytes(&TypedValue::Array(vec![TypedValue::Array(vec![])])),
        8
    );
    assert_eq!(
        serialized_storage_values_bytes(&BTreeMap::from([(
            "a".to_owned(),
            TypedValue::Array(vec![TypedValue::Array(vec![])]),
        )])),
        10,
        "a=a:[a:[]]"
    );
}

#[test]
fn exact_typed_blob_and_nested_array_boundary_is_accepted_then_rejected() {
    let row = StorageRow::new(BTreeMap::from([
        ("b".to_owned(), TypedValue::Blob(vec![0x00, 0xff])),
        ("j".to_owned(), TypedValue::Json(br#"{"ok":true}"#.to_vec())),
        (
            "a".to_owned(),
            TypedValue::Array(vec![TypedValue::Array(vec![]), TypedValue::Int(-7)]),
        ),
    ]));
    assert_eq!(serialized_typed_value_bytes(&TypedValue::Blob(vec![0x00, 0xff])), 8);
    let exact = serialized_storage_row_bytes(&row);
    let mut exact_builder = InventorySnapshotBuilder::new(
        InventorySnapshotLimits::new(1, exact).unwrap(),
        1,
        0,
    )
    .unwrap();
    exact_builder.push_drawer(row.clone()).unwrap();
    assert_eq!(exact_builder.finish().serialized_row_bytes(), exact);

    let mut one_byte_short = InventorySnapshotBuilder::new(
        InventorySnapshotLimits::new(1, exact - 1).unwrap(),
        1,
        0,
    )
    .unwrap();
    assert!(matches!(
        one_byte_short.push_drawer(row),
        Err(InventorySnapshotError::ByteLimitExceeded { limit }) if limit == exact - 1
    ));
}
