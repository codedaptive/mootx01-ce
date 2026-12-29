//! Setup for the candidate checks: the indexed and keyed cases and the index-against-scan failure collector.

use super::*;

/// Predicates over `indexed`, each with the tags it must match.
pub(super) fn indexed_cases() -> Vec<(StoragePredicate, Vec<&'static str>)> {
    let t = |value: &str| StoragePredicate::Eq(col(INDEXED, "t"), text(value));
    let i = || col(INDEXED, "i");
    let f = || col(INDEXED, "f");
    vec![
        (
            StoragePredicate::And(vec![t("x"), StoragePredicate::Eq(i(), float(5.0))]),
            vec!["a"],
        ),
        (StoragePredicate::Eq(i(), float(5.0)), vec!["a", "c", "d"]),
        (
            StoragePredicate::In(i(), vec![float(5.0), int(9)]),
            vec!["a", "b", "c", "d"],
        ),
        (
            StoragePredicate::And(vec![t("x"), StoragePredicate::Lt(i(), float(9.5))]),
            vec!["a", "b"],
        ),
        (
            StoragePredicate::And(vec![t("x"), StoragePredicate::Neq(i(), float(5.0))]),
            vec!["b"],
        ),
        (
            StoragePredicate::And(vec![t("x"), StoragePredicate::Eq(f(), nan())]),
            Vec::new(),
        ),
        (
            StoragePredicate::And(vec![
                t("y"),
                StoragePredicate::In(i(), vec![float(5.0), TypedValue::Null]),
            ]),
            vec!["c"],
        ),
        (StoragePredicate::Eq(f(), float(5.0)), vec!["b"]),
        (
            StoragePredicate::And(vec![t("x"), StoragePredicate::Eq(i(), TypedValue::Null)]),
            Vec::new(),
        ),
        (t("x"), vec!["a", "b"]),
    ]
}

/// Predicates over `keyed`, each with the tags it must match.
pub(super) fn keyed_cases() -> Vec<(StoragePredicate, Vec<&'static str>)> {
    let id = || col(KEYED, "id");
    vec![
        (StoragePredicate::Eq(id(), float(2.0)), vec!["two"]),
        (
            StoragePredicate::In(id(), vec![float(5.0), TypedValue::Null]),
            vec!["five"],
        ),
        (
            StoragePredicate::In(id(), vec![neg_nan(), int(2)]),
            vec!["two"],
        ),
        (StoragePredicate::Lt(id(), float(3.0)), vec!["two"]),
        (StoragePredicate::Eq(id(), nan()), Vec::new()),
    ]
}

/// The failures of `predicate` on a fresh `build` store, against its forced
/// scan `Or([predicate])`: query, count and delete must agree with each other,
/// and the query must return `expected`.
pub(super) fn index_failures(
    build: fn() -> InMemoryStorage,
    table: &str,
    predicate: StoragePredicate,
    expected: &[&str],
) -> Vec<String> {
    let scan = StoragePredicate::Or(vec![predicate.clone()]);
    let expected = sorted(expected);
    let storage = build();
    let store = storage.row_store();
    let indexed = tags(store.query(table, Some(&predicate), &[], None, None).expect("query"));
    let scanned = tags(store.query(table, Some(&scan), &[], None, None).expect("query scan"));
    let counted = store.count(table, Some(&predicate)).expect("count");
    let counted_scan = store.count(table, Some(&scan)).expect("count scan");
    let deleted = build().row_store().delete(table, &predicate).expect("delete");
    let deleted_scan = build().row_store().delete(table, &scan).expect("delete scan");
    let mut failures = Vec::new();
    if indexed != expected {
        failures.push(format!("query {predicate:?}: expected {expected:?}, got {indexed:?}"));
    }
    if scanned != indexed {
        failures.push(format!("query {predicate:?}: index {indexed:?} vs scan {scanned:?}"));
    }
    if counted != expected.len() || counted_scan != expected.len() {
        failures.push(format!(
            "count {predicate:?}: expected {}, index {counted}, scan {counted_scan}",
            expected.len()
        ));
    }
    if deleted != expected.len() || deleted_scan != expected.len() {
        failures.push(format!(
            "delete {predicate:?}: expected {}, index {deleted}, scan {deleted_scan}",
            expected.len()
        ));
    }
    failures
}
