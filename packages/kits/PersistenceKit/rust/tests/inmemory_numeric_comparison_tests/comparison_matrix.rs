// codechi:test zit
//! The golden-pair and NaN comparison matrices, and In with a NaN member or an empty list.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Matrix: golden pairs and NaN
// ─────────────────────────────────────────────────────────────────

/// Every golden pair, with the stored value on either side, through every
/// operator and `In`, on both stores, each with its `Not`.
#[test]
fn exact_numeric_comparison_matrix() {
    let mut cells = Cells::default();
    for golden_pair in golden() {
        let directions = [
            (golden_pair.lhs.clone(), golden_pair.rhs.clone(), golden_pair.order),
            (golden_pair.rhs.clone(), golden_pair.lhs.clone(), golden_pair.order.reverse()),
        ];
        for (stored, operand, order) in directions {
            let (row_probe, dataset) = single_value_probes(&stored);
            for probe in [&row_probe as &dyn Probe, &dataset as &dyn Probe] {
                for op in OPS {
                    let label = format!("{op:?}(x, {operand:?}) with x = {stored:?}");
                    let holds: &[&str] = if op.holds(order) { &["stored"] } else { &[] };
                    let fails: &[&str] = if op.holds(order) { &[] } else { &["stored"] };
                    cells.check(probe, &label, op.predicate(&operand), holds);
                    cells.check(probe, &format!("Not({label})"), not(op.predicate(&operand)), fails);
                }
            }
        }
    }
    cells.finish();
}

/// A NaN operand, of either sign, matches no row through any operator, and
/// neither does its `Not`. Against 1.0 the NaN rows are UNKNOWN while the
/// equal rows compare. The S-233 composition holds around the NaN leaves.
#[test]
fn nan_comparison_matrix() {
    let mut cells = Cells::default();
    let columns = || vec![ColumnDeclaration::text("tag"), ColumnDeclaration::float("x").nullable()];
    let row_probe = RowProbe {
        table: NUMBERS,
        storage: open_table(numbers_table(columns()), Vec::new(), nan_rows()),
    };
    let dataset = dataset_probe(columns(), nan_rows());
    let mut every_row: Vec<&str> = NAN_ROWS.iter().map(|(tag, _)| *tag).collect();
    every_row.extend(["absent", "int_one", "null", "one"]);
    let every: &[&str] = &every_row;
    let none: &[&str] = &[];
    let eq_nan = || Op::Eq.predicate(&nan());
    for probe in [&row_probe as &dyn Probe, &dataset as &dyn Probe] {
        for operand in nan_operands() {
            for op in OPS {
                let label = format!("{op:?}(x, {})", float_bits(&operand));
                cells.check(probe, &label, op.predicate(&operand), none);
                cells.check(probe, &format!("Not({label})"), not(op.predicate(&operand)), none);
            }
        }
        for op in OPS {
            let label = format!("{op:?}(x, 1.0)");
            let equal: &[&str] = if op.holds(Ordering::Equal) { &["int_one", "one"] } else { &[] };
            let unequal: &[&str] = if op.holds(Ordering::Equal) { &[] } else { &["int_one", "one"] };
            cells.check(probe, &label, op.predicate(&float(1.0)), equal);
            cells.check(probe, &format!("Not({label})"), not(op.predicate(&float(1.0))), unequal);
        }
        cells.check(probe, "Literal(Eq(x, NaN))", StoragePredicate::Literal(Box::new(eq_nan())), none);
        cells.check(probe, "Not(Literal(Eq(x, NaN)))", not(StoragePredicate::Literal(Box::new(eq_nan()))), none);
        cells.check(probe, "Not(Not(Eq(x, NaN)))", not(not(eq_nan())), none);
        cells.check(
            probe,
            "And(Eq(x, NaN), IsTrue)",
            StoragePredicate::And(vec![eq_nan(), StoragePredicate::IsTrue]),
            none,
        );
        cells.check(
            probe,
            "Not(And(Eq(x, NaN), IsTrue))",
            not(StoragePredicate::And(vec![eq_nan(), StoragePredicate::IsTrue])),
            none,
        );
        cells.check(
            probe,
            "Or(Eq(x, NaN), IsFalse)",
            StoragePredicate::Or(vec![eq_nan(), StoragePredicate::IsFalse]),
            none,
        );
        cells.check(
            probe,
            "Not(Or(Eq(x, NaN), IsFalse))",
            not(StoragePredicate::Or(vec![eq_nan(), StoragePredicate::IsFalse])),
            none,
        );
        // A FALSE conjunct decides the And, so its Not is TRUE on every row.
        cells.check(
            probe,
            "And(Eq(x, NaN), IsFalse)",
            StoragePredicate::And(vec![eq_nan(), StoragePredicate::IsFalse]),
            none,
        );
        cells.check(
            probe,
            "Not(And(Eq(x, NaN), IsFalse))",
            not(StoragePredicate::And(vec![eq_nan(), StoragePredicate::IsFalse])),
            every,
        );
        // A TRUE disjunct decides the Or.
        cells.check(
            probe,
            "Or(Eq(x, NaN), IsTrue)",
            StoragePredicate::Or(vec![eq_nan(), StoragePredicate::IsTrue]),
            every,
        );
        // A NaN is not NULL: IS NULL is FALSE and IS NOT NULL TRUE on every NaN row.
        let null_rows: &[&str] = &["absent", "null"];
        let non_null: Vec<&str> = every
            .iter()
            .copied()
            .filter(|tag| !null_rows.contains(tag))
            .collect();
        cells.check(probe, "IsNull(x)", StoragePredicate::IsNull(col(NUMBERS, "x")), null_rows);
        cells.check(probe, "IsNotNull(x)", StoragePredicate::IsNotNull(col(NUMBERS, "x")), &non_null);
        cells.check(probe, "Not(IsNull(x))", not(StoragePredicate::IsNull(col(NUMBERS, "x"))), &non_null);
        cells.check(probe, "Not(IsNotNull(x))", not(StoragePredicate::IsNotNull(col(NUMBERS, "x"))), null_rows);
    }
    cells.finish();
}

// ─────────────────────────────────────────────────────────────────
// In: a match beats UNKNOWN; an empty list is FALSE even for NaN
// ─────────────────────────────────────────────────────────────────

/// `In` over a numeric column. A matching member makes it TRUE whatever a NaN
/// or Null member does. Otherwise a NaN or Null member, or a NaN column,
/// makes it UNKNOWN. An empty list is FALSE on every row, a NaN one included.
#[test]
fn numeric_in_preserves_unknown() {
    let mut cells = Cells::default();
    let columns = || vec![ColumnDeclaration::text("tag"), ColumnDeclaration::float("x").nullable()];
    let rows = || {
        vec![
            row("one", &[("x", float(1.0))]),
            row("two", &[("x", float(2.0))]),
            row("nan", &[("x", nan())]),
            row("int_one", &[("x", int(1))]),
            row("null", &[("x", TypedValue::Null)]),
            row("absent", &[]),
        ]
    };
    let row_probe = RowProbe {
        table: NUMBERS,
        storage: open_table(numbers_table(columns()), Vec::new(), rows()),
    };
    let dataset = dataset_probe(columns(), rows());
    let every: Vec<&str> = vec!["absent", "int_one", "nan", "null", "one", "two"];
    let cases: Vec<(Vec<TypedValue>, Vec<&str>, Vec<&str>)> = vec![
        (vec![nan(), float(1.0)], vec!["int_one", "one"], Vec::new()),
        (vec![neg_nan(), int(2)], vec!["two"], Vec::new()),
        (vec![float(2.0), TypedValue::Null], vec!["two"], Vec::new()),
        (vec![float(3.0)], Vec::new(), vec!["int_one", "one", "two"]),
        (Vec::new(), Vec::new(), every),
        (vec![nan()], Vec::new(), Vec::new()),
        (vec![TypedValue::Null, int(1)], vec!["int_one", "one"], Vec::new()),
        (vec![nan(), TypedValue::Null], Vec::new(), Vec::new()),
        (nan_operands(), Vec::new(), Vec::new()),
    ];
    for probe in [&row_probe as &dyn Probe, &dataset as &dyn Probe] {
        for (members, matched, unmatched) in &cases {
            let label = format!("In(x, {members:?})");
            let predicate = StoragePredicate::In(col(NUMBERS, "x"), members.clone());
            cells.check(probe, &label, predicate.clone(), matched);
            cells.check(probe, &format!("Not({label})"), not(predicate), unmatched);
        }
    }
    cells.finish();
}
