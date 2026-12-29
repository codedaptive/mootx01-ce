// codechi:test zit
//! Bitmask, LIKE and trivially short-circuited predicates.

use super::*;

#[test]
fn bitmask_predicates() {
    let s = make_storage();
    let rows = s.row_store();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "a", 0b0101, 1))
        .unwrap();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "b", 0b1010, 2))
        .unwrap();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "c", 0b1111, 3))
        .unwrap();

    let p_all = StoragePredicate::BitmaskAll {
        column: Column::new("drawers", "flags"),
        mask: 0b0011,
    };
    let res_all = rows
        .query("drawers", Some(&p_all), &[], None, None)
        .unwrap();
    assert_eq!(res_all.len(), 1);
    assert_eq!(
        res_all[0].get("content"),
        Some(&TypedValue::Text("c".into()))
    );

    let p_any = StoragePredicate::BitmaskAny {
        column: Column::new("drawers", "flags"),
        mask: 0b0001,
    };
    let res_any = rows
        .query("drawers", Some(&p_any), &[], None, None)
        .unwrap();
    assert_eq!(res_any.len(), 2);
}

#[test]
fn like_pattern_filters() {
    let s = make_storage();
    let rows = s.row_store();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "alpha-doc", 0, 1))
        .unwrap();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "beta-doc", 0, 2))
        .unwrap();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "gamma-doc", 0, 3))
        .unwrap();

    let predicate =
        StoragePredicate::LikePattern(Column::new("drawers", "content"), "%alpha%".to_string(), None);
    let results = rows
        .query("drawers", Some(&predicate), &[], None, None)
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].get("content"),
        Some(&TypedValue::Text("alpha-doc".into()))
    );
}

#[test]
fn predicate_all_short_circuits_trivial_cases() {
    // Empty list -> IsTrue (matches everything).
    let p = StoragePredicate::all(vec![]);
    assert!(matches!(p, StoragePredicate::IsTrue));
    // With IsFalse anywhere -> IsFalse.
    let p2 = StoragePredicate::all(vec![StoragePredicate::IsTrue, StoragePredicate::IsFalse]);
    assert!(matches!(p2, StoragePredicate::IsFalse));
}
