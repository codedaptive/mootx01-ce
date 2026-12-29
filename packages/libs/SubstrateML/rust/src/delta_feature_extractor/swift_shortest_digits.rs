// delta_feature_extractor/swift_shortest_digits.rs
//
// `swift_shortest_digits`: shortest round-trip digits with Swift's tie rule.

use super::split_lower_exp::split_lower_exp;

/// Shortest round-trip digits of a finite, positive `a`: the digit string with no trailing
/// zeros, and the exponent `exp` such that the value is `d1.d2...dn x 10^exp`.
///
/// `{:e}` gives the shortest round-trip digits, but keeps the upper candidate on an exact
/// tie. The correctly rounded string with the same digit count (`{:.*e}`) is the nearest
/// candidate, and Rust rounds exact ties to even, so it is Swift's answer whenever it
/// round-trips. It can fail to round-trip only at an exact power of two, where the gap
/// below is half the gap above: the nearest candidate can then lie outside the narrow
/// side while a farther candidate on the wide side still round-trips. In that case the
/// shortest string is the nearest round-tripping candidate, and it is kept.
pub(super) fn swift_shortest_digits(a: f64) -> (String, i32) {
    let (shortest, shortest_exp) = split_lower_exp(&format!("{a:e}"));
    let nearest = format!("{:.*e}", shortest.len() - 1, a);
    if nearest.parse::<f64>().is_ok_and(|back| back == a) {
        return split_lower_exp(&nearest);
    }
    (shortest, shortest_exp)
}
