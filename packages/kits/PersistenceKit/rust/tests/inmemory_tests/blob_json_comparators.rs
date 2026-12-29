// codechi:test zit
//! Comparator coverage for blob and json values (Eq, Neq, In).

use super::*;

// ----- Comparator coverage for blob/json/fingerprint/array -----
//
// compare_typed_values orders these TypedValue variants for the ordering predicates
// (.Lt/.Gt) and the sort path. Equality predicates use PartialEq on the same values.

#[test]
fn blob_eq_matches_identical_bytes() {
    let s = comparator_storage();
    let rows = s.row_store();
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    let payload: Vec<u8> = vec![0xDE, 0xAD, 0xBE, 0xEF];
    let other:   Vec<u8> = vec![0x00, 0x01, 0x02, 0x03];

    let mut r1 = BTreeMap::new();
    r1.insert("id".into(), TypedValue::Uuid(id1));
    r1.insert("blob_col".into(), TypedValue::Blob(payload.clone()));
    rows.insert("items", r1).expect("insert");

    let mut r2 = BTreeMap::new();
    r2.insert("id".into(), TypedValue::Uuid(id2));
    r2.insert("blob_col".into(), TypedValue::Blob(other));
    rows.insert("items", r2).expect("insert");

    let results = rows
        .query(
            "items",
            Some(&StoragePredicate::Eq(
                Column::new("items", "blob_col"),
                TypedValue::Blob(payload.clone()),
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(results.len(), 1, "blob .Eq must match the row with identical bytes");
    assert_eq!(results[0].get("id"), Some(&TypedValue::Uuid(id1)));
}

#[test]
fn blob_neq_false_for_equal_bytes() {
    let s = comparator_storage();
    let rows = s.row_store();
    let payload: Vec<u8> = vec![0x01, 0x02, 0x03];
    let mut r = BTreeMap::new();
    r.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    r.insert("blob_col".into(), TypedValue::Blob(payload.clone()));
    rows.insert("items", r).expect("insert");

    let count = rows
        .count(
            "items",
            Some(&StoragePredicate::Neq(
                Column::new("items", "blob_col"),
                TypedValue::Blob(payload.clone()),
            )),
        )
        .expect("count");
    assert_eq!(count, 0, "blob .Neq against identical bytes must not match");
}

#[test]
fn blob_in_matches_membership() {
    let s = comparator_storage();
    let rows = s.row_store();
    let a: Vec<u8> = vec![0x01];
    let b: Vec<u8> = vec![0x02];
    let c: Vec<u8> = vec![0x03];
    let (id_a, id_b, id_c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    for (id, blob) in [(id_a, a.clone()), (id_b, b.clone()), (id_c, c.clone())] {
        let mut r = BTreeMap::new();
        r.insert("id".into(), TypedValue::Uuid(id));
        r.insert("blob_col".into(), TypedValue::Blob(blob));
        rows.insert("items", r).expect("insert");
    }

    let results = rows
        .query(
            "items",
            Some(&StoragePredicate::In(
                Column::new("items", "blob_col"),
                vec![TypedValue::Blob(a.clone()), TypedValue::Blob(c.clone())],
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(results.len(), 2, "blob .In must match the rows in the set");
    let ids: Vec<_> = results.iter().map(|r| r.get("id").cloned().unwrap()).collect();
    assert!(ids.contains(&TypedValue::Uuid(id_a)));
    assert!(ids.contains(&TypedValue::Uuid(id_c)));
    assert!(!ids.contains(&TypedValue::Uuid(id_b)));
}

#[test]
fn json_eq_matches_identical_bytes() {
    let s = comparator_storage();
    let rows = s.row_store();
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    let p1: Vec<u8> = br#"{"key":"value"}"#.to_vec();
    let p2: Vec<u8> = br#"{"key":"other"}"#.to_vec();

    let mut r1 = BTreeMap::new();
    r1.insert("id".into(), TypedValue::Uuid(id1));
    r1.insert("json_col".into(), TypedValue::Json(p1.clone()));
    rows.insert("items", r1).expect("insert");

    let mut r2 = BTreeMap::new();
    r2.insert("id".into(), TypedValue::Uuid(id2));
    r2.insert("json_col".into(), TypedValue::Json(p2));
    rows.insert("items", r2).expect("insert");

    let results = rows
        .query(
            "items",
            Some(&StoragePredicate::Eq(
                Column::new("items", "json_col"),
                TypedValue::Json(p1.clone()),
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(results.len(), 1, "json .Eq must match the row with identical bytes");
    assert_eq!(results[0].get("id"), Some(&TypedValue::Uuid(id1)));
}

#[test]
fn json_in_matches_membership() {
    let s = comparator_storage();
    let rows = s.row_store();
    let a: Vec<u8> = br#"{"n":1}"#.to_vec();
    let b: Vec<u8> = br#"{"n":2}"#.to_vec();
    let c: Vec<u8> = br#"{"n":3}"#.to_vec();
    let (id_a, id_b, id_c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    for (id, json) in [(id_a, a.clone()), (id_b, b.clone()), (id_c, c.clone())] {
        let mut r = BTreeMap::new();
        r.insert("id".into(), TypedValue::Uuid(id));
        r.insert("json_col".into(), TypedValue::Json(json));
        rows.insert("items", r).expect("insert");
    }

    let results = rows
        .query(
            "items",
            Some(&StoragePredicate::In(
                Column::new("items", "json_col"),
                vec![TypedValue::Json(a.clone()), TypedValue::Json(b.clone())],
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(results.len(), 2, "json .In must match the rows in the set");
    let ids: Vec<_> = results.iter().map(|r| r.get("id").cloned().unwrap()).collect();
    assert!(ids.contains(&TypedValue::Uuid(id_a)));
    assert!(ids.contains(&TypedValue::Uuid(id_b)));
    assert!(!ids.contains(&TypedValue::Uuid(id_c)));
}
