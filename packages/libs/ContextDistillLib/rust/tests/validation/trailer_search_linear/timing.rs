//! One time-bound test per long input shape.

use super::support::assert_trailer_search_under_bound;

/// Measures: wall-clock time of scan_trailer_re and split_enrichment on repeated invalid openings (40,001 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
#[test]
fn test_trailer_search_linear_timing_repeated_invalid_openings() {
    let text = " (*[ ".repeat(8_000) + "x";
    assert_trailer_search_under_bound(&text, "repeated invalid openings");
}

/// Measures: wall-clock time of scan_trailer_re and split_enrichment on a long whitespace run with no match (40,001 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
#[test]
fn test_trailer_search_linear_timing_long_whitespace_non_match() {
    let text = " ".repeat(40_000) + "x";
    assert_trailer_search_under_bound(&text, "long whitespace non-match");
}

/// Measures: wall-clock time of scan_trailer_re and split_enrichment on a valid suffix without an opening (40,005 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
#[test]
fn test_trailer_search_linear_timing_valid_suffix_without_opening() {
    let text = " ".repeat(40_000) + "x ]*)";
    assert_trailer_search_under_bound(&text, "valid suffix without opening");
}

/// Measures: wall-clock time of scan_trailer_re and split_enrichment on a valid trailer with a leftmost opening (40,005 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
#[test]
fn test_trailer_search_linear_timing_valid_leftmost_opening() {
    let text = " (*[ ".repeat(8_000) + "x ]*)";
    assert_trailer_search_under_bound(&text, "valid leftmost opening");
}
