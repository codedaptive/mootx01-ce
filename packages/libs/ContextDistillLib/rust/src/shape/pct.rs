//! Integer percentage with floor division.

/// Integer percentage with floor division.
///
/// Mirrors Python:
///   `def _pct(numerator, denominator):
///       return 0 if denominator <= 0 else numerator * 100 // denominator`
///
/// Python `//` is floor division. For non-negative numerator and positive
/// denominator (always the case here), floor division equals truncating
/// division, so Rust's `/` operator produces the same result.
#[inline]
pub(super) fn pct(numerator: i64, denominator: i64) -> i64 {
    if denominator <= 0 {
        0
    } else {
        numerator * 100 / denominator
    }
}
