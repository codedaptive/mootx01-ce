// delta_feature_extractor/swift_double_description.rs
//
// `swift_double_description`: an f64 in Swift's `Double.description` form.

use super::decimal_layout::decimal_layout;
use super::swift_shortest_digits::swift_shortest_digits;

/// Formats an f64 the way Swift's `Double.description` does. The shared conformance
/// table compares numerical terminal values as strings, so both ports must emit the
/// same bytes.
///
/// Rust's `Display` never uses exponent form and drops the ".0" on integral values.
/// Rust's `Debug` switches to exponent form at 1e16 and below 1e-4, which does not
/// match the 2^53 cutoff, so `Debug` alone cannot be used across the whole range. Its
/// exponent form also lacks the exponent sign and two-digit minimum.
///
/// The shortest digits are not enough on their own either. On an exact tie, where the
/// exact value is midway between two shortest candidates, Rust's shortest form keeps the
/// upper candidate and Swift keeps the even last digit. `1000000000000000.25` is such a
/// tie: Swift prints `1000000000000000.2` and `Debug` prints `1000000000000000.3`. The
/// tie is resolved before the layout is chosen, so it applies to both layouts.
///
/// Rule: NaN gives "nan"; +inf and -inf give "inf" and "-inf"; 0 and -0 give "0.0" and
/// "-0.0". Otherwise the digits are the shortest round-trip digits, and when two of that
/// length are equally near the exact value the even last digit is used. For
/// 1e-4 <= |x| <= 2^53 the output is decimal with ".0" on integral values. Otherwise it
/// is exponent form: the mantissa digits, then e+NN or e-NN (sign always, at least two
/// digits).
pub(super) fn swift_double_description(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    let a = x.abs();
    if a == 0.0 {
        return format!("{sign}0.0");
    }
    let (digits, exp) = swift_shortest_digits(a);
    if (1e-4..=9007199254740992.0).contains(&a) {
        return format!("{sign}{}", decimal_layout(&digits, exp));
    }
    let mantissa = match digits.split_at(1) {
        (first, "") => first.to_string(),
        (first, rest) => format!("{first}.{rest}"),
    };
    let exp_sign = if exp < 0 { '-' } else { '+' };
    format!("{sign}{mantissa}e{exp_sign}{:0>2}", exp.unsigned_abs())
}
