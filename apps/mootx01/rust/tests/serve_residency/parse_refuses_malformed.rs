// codechi:test zut
//! `ServeResidency::parse`: refused malformed percentage, mebibyte and gibibyte values.

use super::support::assert_refused;

// ---------------------------------------------------------------------------
// Refusal lines. Each mirrors a Swift string in `ServeResidency.parse`
// (apps/mootx01/Sources/MootEstateOpen/ServeResidency.swift), with the raw
// value as the operator typed it (not lowercased) interpolated at the `{}`.
// The pieces are split exactly where the Swift string concatenations split so
// the two can be compared side by side.
// ---------------------------------------------------------------------------

/// The percentage branch of `ServeResidency.parse` in ServeResidency.swift.
fn malformed_percentage_line(raw: &str) -> String {
    format!(
        concat!(
            "mootx01 serve: MOOTX01_RESIDENCY='{}' has a malformed percentage ",
            "(must be a positive integer from 1 to 100); ",
            "falling back to ram-resident with the default 25% budget."
        ),
        raw
    )
}

/// The mebibyte branch of `ServeResidency.parse` in ServeResidency.swift.
fn malformed_mebibyte_line(raw: &str) -> String {
    format!(
        concat!(
            "mootx01 serve: MOOTX01_RESIDENCY='{}' has a malformed mebibyte value ",
            "(must be a positive integer); ",
            "falling back to ram-resident with the default 25% budget."
        ),
        raw
    )
}

/// The gibibyte branch of `ServeResidency.parse` in ServeResidency.swift.
fn malformed_gibibyte_line(raw: &str) -> String {
    format!(
        concat!(
            "mootx01 serve: MOOTX01_RESIDENCY='{}' has a malformed gibibyte value ",
            "(must be a positive integer); ",
            "falling back to ram-resident with the default 25% budget."
        ),
        raw
    )
}

// ---------------------------------------------------------------------------
// parse: refused values. Every refusal is ram-resident at the default 25%
// budget with a warning that names the raw value as typed.
// ---------------------------------------------------------------------------

/// 2^63 bytes fits in u64 but exceeds `Int.max`. Swift refuses it, so Rust
/// must refuse it too: both ports agree on the bound, not on the width of the
/// integer that happens to hold the product.
#[test]
fn parse_refuses_a_mebibyte_product_of_two_to_the_63() {
    let raw = "ram:8796093022208mb";
    assert_refused(raw, malformed_mebibyte_line(raw));
}

/// Same bound for gibibytes: 8589934592 * 2^30 = 2^63.
#[test]
fn parse_refuses_a_gibibyte_product_of_two_to_the_63() {
    let raw = "ram:8589934592gb";
    assert_refused(raw, malformed_gibibyte_line(raw));
}

#[test]
fn parse_refuses_zero_percent() {
    let raw = "ram:0%";
    assert_refused(raw, malformed_percentage_line(raw));
}

#[test]
fn parse_refuses_101_percent() {
    let raw = "ram:101%";
    assert_refused(raw, malformed_percentage_line(raw));
}

#[test]
fn parse_refuses_a_non_numeric_percentage() {
    let raw = "ram:x%";
    assert_refused(raw, malformed_percentage_line(raw));
}

#[test]
fn parse_refuses_zero_mebibytes() {
    let raw = "ram:0mb";
    assert_refused(raw, malformed_mebibyte_line(raw));
}

#[test]
fn parse_refuses_negative_mebibytes() {
    let raw = "ram:-1mb";
    assert_refused(raw, malformed_mebibyte_line(raw));
}

#[test]
fn parse_refuses_zero_gibibytes() {
    let raw = "ram:0gb";
    assert_refused(raw, malformed_gibibyte_line(raw));
}
