// codechi:test zut
//! `ServeResidency::parse`: refused values that match no posture.

use super::support::assert_refused;

// ---------------------------------------------------------------------------
// Refusal lines. Each mirrors a Swift string in `ServeResidency.parse`
// (apps/mootx01/Sources/MootEstateOpen/ServeResidency.swift), with the raw
// value as the operator typed it (not lowercased) interpolated at the `{}`.
// The pieces are split exactly where the Swift string concatenations split so
// the two can be compared side by side.
// ---------------------------------------------------------------------------

/// The unrecognised branches of `ServeResidency.parse` in ServeResidency.swift.
fn not_recognised_line(raw: &str) -> String {
    format!(
        concat!(
            "mootx01 serve: MOOTX01_RESIDENCY='{}' is not recognised; ",
            "expected one of: disk, ram, ram:<N>mb, ram:<N>gb, ram:<N>%, ram:unbounded. ",
            "Falling back to ram-resident with the default 25% budget."
        ),
        raw
    )
}

// ---------------------------------------------------------------------------
// parse: refused values. Every refusal is ram-resident at the default 25%
// budget with a warning that names the raw value as typed.
// ---------------------------------------------------------------------------

#[test]
fn parse_refuses_an_unknown_unit_after_the_ram_prefix() {
    let raw = "ram:5tb";
    assert_refused(raw, not_recognised_line(raw));
}

#[test]
fn parse_refuses_a_word_that_is_not_a_posture() {
    let raw = "fast";
    assert_refused(raw, not_recognised_line(raw));
}

/// "ramx" is not "ram" and has no "ram:" prefix.
#[test]
fn parse_refuses_ram_followed_by_a_letter() {
    let raw = "ramx";
    assert_refused(raw, not_recognised_line(raw));
}

/// The warning carries the value as typed. The grammar is case-insensitive,
/// so the parser lowercases to match; the line must not.
#[test]
fn parse_refusal_names_the_raw_value_with_its_case_intact() {
    let raw = "RAM:5TB";
    assert_refused(raw, not_recognised_line(raw));
}
