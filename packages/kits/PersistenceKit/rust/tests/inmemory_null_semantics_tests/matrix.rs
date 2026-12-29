// codechi:test zit
//! The operator matrix, In with a Null member, and composition over UNKNOWN; each cell set runs on both stores.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Matrix: each operator x {absent column, stored Null, Null operand, non-null}
// ─────────────────────────────────────────────────────────────────

/// `Eq` with a non-null operand and with a `Null` operand.
fn eq_cells(c: &mut Cells) {
    let p = StoragePredicate::Eq(col("t"), text("x"));
    c.both("Eq(t, x)", p, &["val"], &["other"]);
    let p = StoragePredicate::Eq(col("t"), TypedValue::Null);
    c.both("Eq(t, Null)", p, &[], &[]);
}
on_both_stores!(row_store_matrix_eq, dataset_matrix_eq, eq_cells, ALL);

/// `Neq` with a non-null operand and with a `Null` operand.
fn neq_cells(c: &mut Cells) {
    let p = StoragePredicate::Neq(col("t"), text("x"));
    c.both("Neq(t, x)", p, &["other"], &["val"]);
    let p = StoragePredicate::Neq(col("t"), TypedValue::Null);
    c.both("Neq(t, Null)", p, &[], &[]);
}
on_both_stores!(row_store_matrix_neq, dataset_matrix_neq, neq_cells, ALL);

/// `Lt` with a non-null operand and with a `Null` operand.
fn lt_cells(c: &mut Cells) {
    let p = StoragePredicate::Lt(col("n"), TypedValue::Int(9));
    c.both("Lt(n, 9)", p, &["val"], &["other"]);
    let p = StoragePredicate::Lt(col("n"), TypedValue::Null);
    c.both("Lt(n, Null)", p, &[], &[]);
}
on_both_stores!(row_store_matrix_lt, dataset_matrix_lt, lt_cells, ALL);

/// `Lte` with a non-null operand and with a `Null` operand.
fn lte_cells(c: &mut Cells) {
    let p = StoragePredicate::Lte(col("n"), TypedValue::Int(5));
    c.both("Lte(n, 5)", p, &["val"], &["other"]);
    let p = StoragePredicate::Lte(col("n"), TypedValue::Null);
    c.both("Lte(n, Null)", p, &[], &[]);
}
on_both_stores!(row_store_matrix_lte, dataset_matrix_lte, lte_cells, ALL);

/// `Gt` with a non-null operand and with a `Null` operand.
fn gt_cells(c: &mut Cells) {
    let p = StoragePredicate::Gt(col("n"), TypedValue::Int(5));
    c.both("Gt(n, 5)", p, &["other"], &["val"]);
    let p = StoragePredicate::Gt(col("n"), TypedValue::Null);
    c.both("Gt(n, Null)", p, &[], &[]);
}
on_both_stores!(row_store_matrix_gt, dataset_matrix_gt, gt_cells, ALL);

/// `Gte` with a non-null operand and with a `Null` operand.
fn gte_cells(c: &mut Cells) {
    let p = StoragePredicate::Gte(col("n"), TypedValue::Int(9));
    c.both("Gte(n, 9)", p, &["other"], &["val"]);
    let p = StoragePredicate::Gte(col("n"), TypedValue::Null);
    c.both("Gte(n, Null)", p, &[], &[]);
}
on_both_stores!(row_store_matrix_gte, dataset_matrix_gte, gte_cells, ALL);

/// `In` with a non-null member, with only a `Null` member, and empty.
fn in_cells(c: &mut Cells) {
    let p = StoragePredicate::In(col("t"), vec![text("x")]);
    c.both("In(t, [x])", p, &["val"], &["other"]);
    let p = StoragePredicate::In(col("t"), vec![TypedValue::Null]);
    c.both("In(t, [Null])", p, &[], &[]);
    // An empty list is FALSE on every row, a NULL one included (SQLite
    // `x IN ()` is false; the SQLite compilers render it `1=0` and the
    // PostgreSQL compilers `FALSE`), so its `Not` matches every row, the
    // absent and stored-Null rows among them.
    let p = StoragePredicate::In(col("t"), Vec::new());
    c.both("In(t, [])", p, &[], ALL);
}
on_both_stores!(row_store_matrix_in, dataset_matrix_in, in_cells, ALL);

/// `LikePattern` with a literal pattern and with `%`, which matches every
/// non-null text but not a NULL one.
fn like_cells(c: &mut Cells) {
    c.both("Like(t, x)", like("x"), &["val"], &["other"]);
    c.both("Like(t, %)", like("%"), &["val", "other"], &[]);
}
on_both_stores!(row_store_matrix_like, dataset_matrix_like, like_cells, ALL);

/// `BitmaskAll` over `b`.
fn bitmask_all_cells(c: &mut Cells) {
    let p = StoragePredicate::BitmaskAll { column: col("b"), mask: 0b010 };
    c.both("BitmaskAll(b, 0b010)", p, &["val"], &["other"]);
}
on_both_stores!(
    row_store_matrix_bitmask_all,
    dataset_matrix_bitmask_all,
    bitmask_all_cells,
    ALL
);

/// `BitmaskAny` over `b`.
fn bitmask_any_cells(c: &mut Cells) {
    let p = StoragePredicate::BitmaskAny { column: col("b"), mask: 0b001 };
    c.both("BitmaskAny(b, 0b001)", p, &["other"], &["val"]);
}
on_both_stores!(
    row_store_matrix_bitmask_any,
    dataset_matrix_bitmask_any,
    bitmask_any_cells,
    ALL
);

/// `BitmaskNone` over `b`: UNKNOWN, not TRUE, on a NULL column.
fn bitmask_none_cells(c: &mut Cells) {
    let p = StoragePredicate::BitmaskNone { column: col("b"), mask: 0b001 };
    c.both("BitmaskNone(b, 0b001)", p, &["val"], &["other"]);
}
on_both_stores!(
    row_store_matrix_bitmask_none,
    dataset_matrix_bitmask_none,
    bitmask_none_cells,
    ALL
);

/// `BitwiseEq` over `b`.
fn bitwise_eq_cells(c: &mut Cells) {
    // val: 0b110 & 0b011 == 0b010; other: 0b001 & 0b011 == 0b001.
    let p = StoragePredicate::BitwiseEq {
        column: col("b"),
        expected: 0b010,
        mask: 0b011,
    };
    c.both("BitwiseEq(b, 0b010, 0b011)", p, &["val"], &["other"]);
}
on_both_stores!(
    row_store_matrix_bitwise_eq,
    dataset_matrix_bitwise_eq,
    bitwise_eq_cells,
    ALL
);

fn null_test_cells(c: &mut Cells) {
    let p = StoragePredicate::IsNull(col("t"));
    c.both("IsNull(t)", p, &["absent", "null"], &["val", "other"]);
    let p = StoragePredicate::IsNotNull(col("t"));
    c.both("IsNotNull(t)", p, &["val", "other"], &["absent", "null"]);
    let p = StoragePredicate::IsText(col("t"));
    c.both("IsText(t) text column", p, &["val", "other"], &["absent", "null"]);
}
on_both_stores!(
    row_store_matrix_is_null,
    dataset_matrix_is_null,
    null_test_cells,
    ALL
);

// ─────────────────────────────────────────────────────────────────
// In with a Null member
// ─────────────────────────────────────────────────────────────────

/// A Null member never matches; on a non-null column that no non-null member
/// equals, it makes the `In` UNKNOWN, so the `Not` matches nothing either.
fn in_with_null_cells(c: &mut Cells) {
    let p = StoragePredicate::In(col("t"), vec![TypedValue::Null, text("x")]);
    c.both("In(t, [Null, x])", p, &["val"], &[]);
    let p = StoragePredicate::In(col("t"), vec![text("y"), TypedValue::Null]);
    c.only("Not(In(t, [y, Null]))", not(p), &[]);
}
on_both_stores!(
    row_store_in_with_null,
    dataset_in_with_null,
    in_with_null_cells,
    ALL
);

// ─────────────────────────────────────────────────────────────────
// Composition over UNKNOWN (rows `absent` and `null` only)
// ─────────────────────────────────────────────────────────────────

/// `Not`, `Or` and `And` on the `absent` and `null` rows only, where every
/// comparison, `LikePattern` and bitmask leaf, and every `In` over a
/// non-empty list, is UNKNOWN and `IsNull` is TRUE.
fn composition_cells(c: &mut Cells) {
    let eq_x = || StoragePredicate::Eq(col("t"), text("x"));
    let is_null = || StoragePredicate::IsNull(col("t"));
    let is_not_null = || StoragePredicate::IsNotNull(col("t"));

    // Not over an UNKNOWN leaf is UNKNOWN.
    c.only("Not(Eq(t, x))", not(eq_x()), &[]);
    c.only("Not(Neq(t, x))", not(StoragePredicate::Neq(col("t"), text("x"))), &[]);
    c.only("Not(In(t, [x]))", not(StoragePredicate::In(col("t"), vec![text("x")])), &[]);
    c.only("Not(Like(t, x))", not(like("x")), &[]);
    c.only(
        "Not(BitmaskAny(b, 0b001))",
        not(StoragePredicate::BitmaskAny { column: col("b"), mask: 0b001 }),
        &[],
    );
    c.only(
        "Not(BitmaskNone(b, 0b001))",
        not(StoragePredicate::BitmaskNone { column: col("b"), mask: 0b001 }),
        &[],
    );
    c.only(
        "Not(Literal(Eq(t, x)))",
        not(StoragePredicate::Literal(Box::new(eq_x()))),
        &[],
    );
    c.only("Not(Not(Eq(t, x)))", not(not(eq_x())), &[]);

    // Or: TRUE if any operand is TRUE, else UNKNOWN if any is UNKNOWN.
    c.only(
        "Or(Eq(t, x), IsNull(t))",
        StoragePredicate::Or(vec![eq_x(), is_null()]),
        UNKNOWN_ROWS,
    );
    c.only(
        "Or(IsNull(t), Neq(t, x))",
        StoragePredicate::Or(vec![is_null(), StoragePredicate::Neq(col("t"), text("x"))]),
        UNKNOWN_ROWS,
    );
    c.only(
        "Not(Or(Eq(t, x), IsNotNull(t)))",
        not(StoragePredicate::Or(vec![eq_x(), is_not_null()])),
        &[],
    );

    // And: FALSE if any operand is FALSE, else UNKNOWN if any is UNKNOWN.
    c.only(
        "Not(And(IsNotNull(t), Eq(t, x)))",
        not(StoragePredicate::And(vec![is_not_null(), eq_x()])),
        UNKNOWN_ROWS,
    );
    c.only(
        "Not(And(IsNull(t), Eq(t, x)))",
        not(StoragePredicate::And(vec![is_null(), eq_x()])),
        &[],
    );

    // Empty And is TRUE; empty Or is FALSE.
    c.only("And([])", StoragePredicate::And(Vec::new()), UNKNOWN_ROWS);
    c.only("Or([])", StoragePredicate::Or(Vec::new()), &[]);
}
on_both_stores!(
    row_store_composition,
    dataset_composition,
    composition_cells,
    UNKNOWN_ROWS
);
