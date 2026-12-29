// codechi:test zit
//! Controls: upsert conflict search, nested arrays, explicit NULL, LIKE and bitmask keep their stored comparison.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Controls: the stored comparison that must not move
// ─────────────────────────────────────────────────────────────────

/// Upsert conflict search keeps the stored comparison: an Int 1 and a Float
/// 1.0 are separate rows, not a conflict.
#[test]
fn mixed_numeric_upsert_keeps_stored_equality() {
    let storage = open_table(
        TableDeclaration::new(
            UPSERTS,
            vec![ColumnDeclaration::text("tag"), ColumnDeclaration::int("n").nullable()],
            vec!["tag".to_string()],
        ),
        Vec::new(),
        Vec::new(),
    );
    let store = storage.row_store();
    let conflict = vec!["n".to_string()];
    store
        .upsert(UPSERTS, row_of(&[("tag", text("a")), ("n", int(1))]), &conflict)
        .expect("upsert Int 1");
    store
        .upsert(UPSERTS, row_of(&[("tag", text("b")), ("n", float(1.0))]), &conflict)
        .expect("upsert Float 1.0");
    assert_eq!(
        store.count(UPSERTS, None).expect("count"),
        2,
        "an Int 1 and a Float 1.0 stay separate rows"
    );
    assert_eq!(
        tags(store.query(UPSERTS, None, &[], None, None).expect("query")),
        sorted(&["a", "b"]),
        "both rows are present"
    );
}

/// The nested array comparison keeps the stored one: an Int 1 inside an array
/// is not equal to a Float 1.0 inside one, and a NaN inside an array is not
/// normalised to UNKNOWN the way a top-level NaN is.
#[test]
fn nested_numeric_arrays_keep_stored_comparison() {
    let rows = || {
        vec![
            row("ints", &[("arr", TypedValue::Array(vec![int(1)]))]),
            row("floats", &[("arr", TypedValue::Array(vec![float(1.0)]))]),
            row("nan", &[("arr", TypedValue::Array(vec![nan()]))]),
        ]
    };
    let columns = || vec![ColumnDeclaration::text("tag"), ColumnDeclaration::text("arr").nullable()];
    let row_probe = RowProbe {
        table: ARRAYS,
        storage: open_table(
            TableDeclaration::new(ARRAYS, columns(), vec!["tag".to_string()]),
            Vec::new(),
            rows(),
        ),
    };
    let dataset = dataset_probe(columns(), rows());
    let arr = || col(ARRAYS, "arr");
    let cases: Vec<(StoragePredicate, Vec<&str>, Vec<&str>)> = vec![
        (
            StoragePredicate::Eq(arr(), TypedValue::Array(vec![int(1)])),
            vec!["ints"],
            vec!["floats", "nan"],
        ),
        (
            StoragePredicate::Neq(arr(), TypedValue::Array(vec![int(1)])),
            vec!["floats", "nan"],
            vec!["ints"],
        ),
        (
            StoragePredicate::Eq(arr(), TypedValue::Array(vec![float(1.0)])),
            vec!["floats"],
            vec!["ints", "nan"],
        ),
        (
            StoragePredicate::Neq(arr(), TypedValue::Array(vec![float(1.0)])),
            vec!["ints", "nan"],
            vec!["floats"],
        ),
        (
            StoragePredicate::Eq(arr(), TypedValue::Array(vec![nan()])),
            Vec::new(),
            vec!["floats", "ints", "nan"],
        ),
        (
            StoragePredicate::Neq(arr(), TypedValue::Array(vec![nan()])),
            vec!["floats", "ints", "nan"],
            Vec::new(),
        ),
    ];
    let mut cells = Cells::default();
    for probe in [&row_probe as &dyn Probe, &dataset as &dyn Probe] {
        for (predicate, matched, unmatched) in &cases {
            cells.check(probe, &format!("{predicate:?}"), predicate.clone(), matched);
            cells.check(probe, &format!("Not({predicate:?})"), not(predicate.clone()), unmatched);
        }
    }
    cells.finish();
}

/// The explicit NULL, LIKE and bitmask leaves keep their answers beside a NaN
/// column: a NaN is not NULL to `IsNull`, and the leaves on other columns do
/// not read it.
#[test]
fn nan_leaves_explicit_null_like_and_bitmask_unchanged() {
    let rows = || {
        vec![
            row("nan_row", &[("f", nan()), ("t", text("x")), ("b", TypedValue::Bitmap(0b110))]),
            row("null_row", &[("f", TypedValue::Null), ("t", TypedValue::Null), ("b", TypedValue::Null)]),
            row("plain", &[("f", float(1.0)), ("t", text("y")), ("b", TypedValue::Bitmap(0b001))]),
            row("absent", &[]),
        ]
    };
    let columns = || {
        vec![
            ColumnDeclaration::text("tag"),
            ColumnDeclaration::float("f").nullable(),
            ColumnDeclaration::text("t").nullable(),
            ColumnDeclaration::bitmap("b").nullable(),
        ]
    };
    let row_probe = RowProbe {
        table: LEAVES,
        storage: open_table(
            TableDeclaration::new(LEAVES, columns(), vec!["tag".to_string()]),
            Vec::new(),
            rows(),
        ),
    };
    let dataset = dataset_probe(columns(), rows());
    let f = || col(LEAVES, "f");
    let t = || col(LEAVES, "t");
    let b = || col(LEAVES, "b");
    let none: Vec<&str> = Vec::new();
    let cases: Vec<(StoragePredicate, Vec<&str>, Vec<&str>)> = vec![
        (StoragePredicate::Eq(t(), TypedValue::Null), none.clone(), none.clone()),
        (StoragePredicate::Neq(t(), TypedValue::Null), none.clone(), none.clone()),
        (StoragePredicate::Eq(f(), TypedValue::Null), none.clone(), none.clone()),
        (StoragePredicate::In(t(), vec![TypedValue::Null]), none.clone(), none.clone()),
        (
            StoragePredicate::IsNull(f()),
            vec!["absent", "null_row"],
            vec!["nan_row", "plain"],
        ),
        (
            StoragePredicate::IsNotNull(f()),
            vec!["nan_row", "plain"],
            vec!["absent", "null_row"],
        ),
        (
            StoragePredicate::LikePattern(t(), "x".to_string(), None),
            vec!["nan_row"],
            vec!["plain"],
        ),
        (
            StoragePredicate::LikePattern(t(), "%".to_string(), None),
            vec!["nan_row", "plain"],
            none.clone(),
        ),
        (
            StoragePredicate::BitmaskAll { column: b(), mask: 0b010 },
            vec!["nan_row"],
            vec!["plain"],
        ),
        (
            StoragePredicate::BitmaskAny { column: b(), mask: 0b001 },
            vec!["plain"],
            vec!["nan_row"],
        ),
        (
            StoragePredicate::BitmaskNone { column: b(), mask: 0b001 },
            vec!["nan_row"],
            vec!["plain"],
        ),
    ];
    let mut cells = Cells::default();
    for probe in [&row_probe as &dyn Probe, &dataset as &dyn Probe] {
        for (predicate, matched, unmatched) in &cases {
            cells.check(probe, &format!("{predicate:?}"), predicate.clone(), matched);
            cells.check(probe, &format!("Not({predicate:?})"), not(predicate.clone()), unmatched);
        }
    }
    cells.finish();
}
