//! Setup: SQLite's exact INTEGER against REAL golden pairs, and the NaN rows and operands.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Golden pairs: SQLite's exact INTEGER against REAL comparison
// ─────────────────────────────────────────────────────────────────

/// One golden pair: `lhs` orders `order` against `rhs`.
pub(super) struct Pair {
    pub(super) lhs: TypedValue,
    pub(super) rhs: TypedValue,
    pub(super) order: Ordering,
}

pub(super) fn pair(lhs: TypedValue, rhs: TypedValue, order: Ordering) -> Pair {
    Pair { lhs, rhs, order }
}

/// The golden pairs: an INTEGER against a REAL by exact value, around 2^53
/// and 2^63, at the infinities, and with signed zero.
pub(super) fn golden() -> Vec<Pair> {
    let two_63 = 9_223_372_036_854_775_808.0_f64;
    // 2^63 - 1024: the f64 just below 2^63 (spacing 1024 in [2^62, 2^63)).
    let below_two_63 = f64::from_bits(0x43DF_FFFF_FFFF_FFFF);
    // -(2^63 + 2048): the f64 just below -2^63 (spacing 2048 in [2^63, 2^64)).
    let below_neg_two_63 = f64::from_bits(0xC3E0_0000_0000_0001);
    vec![
        pair(int(9_007_199_254_740_993), float(TWO_POW_53), Ordering::Greater),
        pair(int(9_007_199_254_740_991), float(TWO_POW_53), Ordering::Less),
        pair(int(9_007_199_254_740_992), float(TWO_POW_53), Ordering::Equal),
        pair(int(i64::MAX), float(two_63), Ordering::Less),
        pair(int(i64::MIN), float(-two_63), Ordering::Equal),
        pair(int(i64::MIN + 1), float(-two_63), Ordering::Greater),
        pair(int(i64::MAX), float(below_two_63), Ordering::Greater),
        pair(int(i64::MIN), float(below_neg_two_63), Ordering::Greater),
        pair(int(-9_007_199_254_740_993), float(-TWO_POW_53), Ordering::Less),
        pair(int(1), float(1.0), Ordering::Equal),
        pair(int(1), float(1.5), Ordering::Less),
        pair(int(-1), float(-1.5), Ordering::Greater),
        pair(int(0), float(-0.0), Ordering::Equal),
        pair(int(0), float(0.0), Ordering::Equal),
        pair(int(i64::MAX), float(f64::INFINITY), Ordering::Less),
        pair(int(i64::MIN), float(f64::NEG_INFINITY), Ordering::Greater),
        pair(int((1 << 62) + 1), float(4_611_686_018_427_387_904.0), Ordering::Greater),
        // The f64 just above 1.0 (one ulp, 2^-52 above it).
        pair(int(1), float(f64::from_bits(0x3FF0_0000_0000_0001)), Ordering::Less),
        pair(int(9_007_199_254_740_994), float(9_007_199_254_740_994.0), Ordering::Equal),
    ]
}

/// The NaN bit patterns the matrix runs, each with its row tag: quiet NaNs
/// of both signs and with extra payload bits, and a positive signalling NaN.
pub(super) const NAN_ROWS: [(&str, u64); 5] = [
    ("nan_7ff8", 0x7FF8_0000_0000_0000),
    ("nan_fff8", 0xFFF8_0000_0000_0000),
    ("nan_7ff8_01", 0x7FF8_0000_0000_0001),
    ("nan_fff8_ab", 0xFFF8_0000_0000_00AB),
    ("snan_7ff0_01", 0x7FF0_0000_0000_0001),
];

/// Every NaN pattern as a value, for the operand role.
pub(super) fn nan_operands() -> Vec<TypedValue> {
    NAN_ROWS
        .iter()
        .map(|(_, bits)| float(f64::from_bits(*bits)))
        .collect()
}

/// The fixture for the NaN matrix: each NaN pattern stored in `x` (the row
/// role), a float, an int equal to that float, an explicit Null and an absent
/// column.
pub(super) fn nan_rows() -> Vec<Row> {
    let mut rows: Vec<Row> = NAN_ROWS
        .iter()
        .map(|(tag, bits)| row(tag, &[("x", float(f64::from_bits(*bits)))]))
        .collect();
    rows.extend([
        row("one", &[("x", float(1.0))]),
        row("int_one", &[("x", int(1))]),
        row("null", &[("x", TypedValue::Null)]),
        row("absent", &[]),
    ]);
    rows
}
