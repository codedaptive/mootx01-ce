//! `exact_integer`: a JSON number read as a whole 64-bit integer.

use serde_json::Value;

/// `value` as an `i64` when it is an integer in range, or a floating-point
/// number with no fraction inside the `i64` range (`1.0` is 1); `None` for a
/// fraction, an out-of-range number or anything that is not a number. This
/// is Swift's `JSONValue.integerValue` (`Int64(exactly:)` for a double), so
/// both ports accept the same `iterations`.
pub(super) fn exact_integer(value: &Value) -> Option<i64> {
    // 2^63 is exactly representable as f64; i64's range is [-2^63, 2^63).
    const BOUND: f64 = 9_223_372_036_854_775_808.0;
    if let Some(integer) = value.as_i64() {
        return Some(integer);
    }
    let number = value.as_f64()?;
    // A whole number inside the range converts exactly.
    (number.fract() == 0.0 && (-BOUND..BOUND).contains(&number)).then(|| number as i64)
}

#[cfg(test)] #[path = "exact_integer_tests.rs"] mod tests;
