//! `dataset_sort_cmp`: the total dataset sort order (PERSISTENCEKIT_SPEC I-26).

use std::cmp::Ordering;
use crate::types::TypedValue;

/// Three-way comparison of two TypedValues in the dataset sort order
/// (PERSISTENCEKIT_SPEC I-26). `Equal` only when they are the same value.
///
/// Used for the PK pre-sort in every backend's `append_rows`, and by the
/// InMemory backend for `query_rows` ORDER BY and `column_stats` min/max.
/// Both ports sort the shared fixture `Tests/Conformance/dataset_sort_order.tsv`
/// to the same order.
///
/// Why total: `sort_by` with a comparator that is not a total order may
/// panic (Rust 1.81+) and otherwise gives an order that depends on the input.
/// NaN (unordered against every number), values of different types, and a
/// lossy `i64 as f64` cast (2^53 + 1 casts to 2^53) each broke that before.
///
/// The rule:
/// 1. NULL sorts first.
/// 2. Different types order by type rank, the `TypedValue` declaration order
///    with Int and Float sharing one numeric rank: null, bool, int|float,
///    bitmap, text, blob, uuid, timestamp, json, hlc, fingerprint, array.
/// 3. Within a rank: numbers by exact value across Int and Float (no cast);
///    NaN after every number, +inf included, NaNs among themselves by their
///    bit pattern as `u64`; equal numbers order Int first, then -0.0, then
///    any other Float. Bool false before true; Bitmap as i64; Text by UTF-8
///    bytes (SQLite BINARY collation); Blob and Json by bytes; Uuid by its 16
///    bytes; Timestamp as i64; Hlc by `Ord for HLC` (physical, logical,
///    node); Fingerprint by block0..block3; Array element by element with
///    this order, then the shorter first.
///
/// SQLite and PostgreSQL dataset `query_rows` ORDER BY runs in SQL with the
/// database's own ordering; this function does not govern it.
pub(crate) fn dataset_sort_cmp(a: &TypedValue, b: &TypedValue) -> Ordering {
    use TypedValue::*;
    let rank = dataset_sort_rank(a).cmp(&dataset_sort_rank(b));
    if rank != Ordering::Equal {
        return rank;
    }
    match (a, b) {
        (Null, Null) => Ordering::Equal,
        (Bool(x), Bool(y)) => x.cmp(y),
        (Int(x), Int(y)) => x.cmp(y),
        (Int(x), Float(y)) => cmp_int_to_float(*x, *y),
        (Float(x), Int(y)) => cmp_int_to_float(*y, *x).reverse(),
        (Float(x), Float(y)) => cmp_floats(*x, *y),
        (Bitmap(x), Bitmap(y)) => x.cmp(y),
        // `String`'s Ord is byte-lexicographic over UTF-8.
        (Text(x), Text(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Blob(x), Blob(y)) | (Json(x), Json(y)) => x.cmp(y),
        (Uuid(x), Uuid(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Timestamp(x), Timestamp(y)) => x.cmp(y),
        (Hlc(x), Hlc(y)) => x.cmp(y),
        (Fingerprint(x), Fingerprint(y)) => x
            .block0
            .cmp(&y.block0)
            .then(x.block1.cmp(&y.block1))
            .then(x.block2.cmp(&y.block2))
            .then(x.block3.cmp(&y.block3)),
        (Array(xs), Array(ys)) => {
            for (x, y) in xs.iter().zip(ys.iter()) {
                let c = dataset_sort_cmp(x, y);
                if c != Ordering::Equal {
                    return c;
                }
            }
            xs.len().cmp(&ys.len())
        }
        // Unreachable: equal ranks name the same variant, or Int and Float,
        // and every such pair has an arm above. Equal, never a panic.
        _ => Ordering::Equal,
    }
}

/// Type rank of the dataset sort order: declaration order, with Int and
/// Float sharing the numeric rank so numbers interleave by value.
fn dataset_sort_rank(v: &TypedValue) -> u8 {
    use TypedValue::*;
    match v {
        Null => 0,
        Bool(_) => 1,
        Int(_) | Float(_) => 2,
        Bitmap(_) => 3,
        Text(_) => 4,
        Blob(_) => 5,
        Uuid(_) => 6,
        Timestamp(_) => 7,
        Json(_) => 8,
        Hlc(_) => 9,
        Fingerprint(_) => 10,
        Array(_) => 11,
    }
}

/// Floats: by value; NaN after every number, NaNs by bit pattern; -0.0 before
/// +0.0 (equal by value, ordered so the two stay distinct values). Not
/// `f64::total_cmp`, which puts a negative NaN before -inf.
fn cmp_floats(x: f64, y: f64) -> Ordering {
    match (x.is_nan(), y.is_nan()) {
        (true, true) => return x.to_bits().cmp(&y.to_bits()),
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    if x < y {
        Ordering::Less
    } else if x > y {
        Ordering::Greater
    } else {
        // Equal by value: only ±0.0 can differ in bits; -0.0 first.
        y.is_sign_negative().cmp(&x.is_sign_negative())
    }
}

/// Int against Float by exact value, with no lossy `i64 as f64` cast.
/// Equal values order the Int first.
fn cmp_int_to_float(i: i64, f: f64) -> Ordering {
    if f.is_nan() {
        return Ordering::Less;
    }
    // 2^63 is the first f64 above i64::MAX; -2^63 is i64::MIN exactly.
    if f >= 9_223_372_036_854_775_808.0 {
        return Ordering::Less;
    }
    if f < -9_223_372_036_854_775_808.0 {
        return Ordering::Greater;
    }
    let whole = f.trunc();
    // In range by the two guards above (-2^63 <= whole < 2^63), so the cast
    // is exact.
    let whole_int = whole as i64;
    if i != whole_int {
        return i.cmp(&whole_int);
    }
    if f > whole {
        Ordering::Less
    } else if f < whole {
        Ordering::Greater
    } else {
        Ordering::Less
    }
}
