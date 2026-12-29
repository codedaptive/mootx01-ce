// codechi:test zit
//! Indexed candidates match the scan; numeric update, delete and projection.

use super::*;

/// A numeric predicate is never answered from a text index. Its result, and
/// the result of an indexed text conjunct combined with it, match the scan.
#[test]
fn numeric_indexed_candidates_match_scan() {
    let mut failures = Vec::new();
    for (predicate, expected) in indexed_cases() {
        failures.extend(index_failures(indexed_store, INDEXED, predicate, &expected));
    }
    for (predicate, expected) in keyed_cases() {
        failures.extend(index_failures(keyed_store, KEYED, predicate, &expected));
    }
    assert!(
        failures.is_empty(),
        "{} check(s) differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `query`, `count`, `update` and `delete` by numeric predicates, and the
/// dataset `query_rows` projection. Mutation groups use fresh stores; the two
/// successful updates share one store and write different rows.
#[test]
fn numeric_mutations_and_projection() {
    let mut failures = Vec::new();
    let i = || col(NUMBERS, "i");
    let f = || col(NUMBERS, "f");
    let t = || col(NUMBERS, "t");

    let store = mutation_store();
    expect_tags(
        &mut failures,
        "query Eq(i, 5.0)",
        matched_tags(&store, &StoragePredicate::Eq(i(), float(5.0))),
        &["i5"],
    );
    expect_tags(
        &mut failures,
        "query Neq(i, 5.0)",
        matched_tags(&store, &StoragePredicate::Neq(i(), float(5.0))),
        &["big"],
    );
    let counted = store
        .row_store()
        .count(NUMBERS, Some(&StoragePredicate::Neq(i(), float(5.0))))
        .expect("count");
    expect_count(&mut failures, "count Neq(i, 5.0)", counted, 1);

    let store = mutation_store();
    let touched = store
        .row_store()
        .update(NUMBERS, set_t("u"), &StoragePredicate::Lt(f(), int(6)))
        .expect("update");
    expect_count(&mut failures, "update Lt(f, 6)", touched, 1);
    expect_tags(
        &mut failures,
        "t = u after update Lt(f, 6)",
        matched_tags(&store, &StoragePredicate::Eq(t(), text("u"))),
        &["f5"],
    );
    let touched = store
        .row_store()
        .update(NUMBERS, set_t("v"), &StoragePredicate::Eq(i(), float(5.0)))
        .expect("update");
    expect_count(&mut failures, "update Eq(i, 5.0)", touched, 1);
    expect_tags(
        &mut failures,
        "t = v after update Eq(i, 5.0)",
        matched_tags(&store, &StoragePredicate::Eq(t(), text("v"))),
        &["i5"],
    );

    let store = mutation_store();
    let touched = store
        .row_store()
        .update(NUMBERS, set_t("w"), &StoragePredicate::Neq(f(), nan()))
        .expect("update");
    expect_count(&mut failures, "update Neq(f, NaN)", touched, 0);

    let store = mutation_store();
    let removed = store
        .row_store()
        .delete(NUMBERS, &StoragePredicate::Gt(i(), float(TWO_POW_53)))
        .expect("delete");
    expect_count(&mut failures, "delete Gt(i, 2^53)", removed, 1);
    expect_tags(
        &mut failures,
        "all rows left after delete Gt(i, 2^53)",
        tags(store.row_store().query(NUMBERS, None, &[], None, None).expect("query all")),
        &["f5", "i5", "inull", "nan"],
    );

    let store = mutation_store();
    let removed = store
        .row_store()
        .delete(NUMBERS, &StoragePredicate::Neq(f(), nan()))
        .expect("delete");
    expect_count(&mut failures, "delete Neq(f, NaN)", removed, 0);
    expect_tags(
        &mut failures,
        "all rows left after delete Neq(f, NaN)",
        tags(store.row_store().query(NUMBERS, None, &[], None, None).expect("query all")),
        &["big", "f5", "i5", "inull", "nan"],
    );

    let dataset = dataset_probe(mutation_columns(), mutation_rows());
    expect_tags(
        &mut failures,
        "dataset query Eq(i, 5.0)",
        dataset.matching(&StoragePredicate::Eq(i(), float(5.0))),
        &["i5"],
    );
    expect_tags(
        &mut failures,
        "dataset query Neq(i, 5.0)",
        dataset.matching(&StoragePredicate::Neq(i(), float(5.0))),
        &["big"],
    );
    let projected = dataset
        .store
        .query_rows(
            dataset.id,
            Some(&StoragePredicate::Eq(i(), float(5.0))),
            &[],
            None,
            None,
            Some(&["tag".to_string()]),
        )
        .expect("query_rows");
    let shape: Vec<Vec<String>> = projected
        .iter()
        .map(|row| row.values.keys().cloned().collect())
        .collect();
    if shape != vec![vec!["tag".to_string()]] {
        failures.push(format!("projection: expected one row with only tag, got {shape:?}"));
    }
    expect_tags(&mut failures, "projected query_rows Eq(i, 5.0)", tags(projected), &["i5"]);

    assert!(
        failures.is_empty(),
        "{} check(s) differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
