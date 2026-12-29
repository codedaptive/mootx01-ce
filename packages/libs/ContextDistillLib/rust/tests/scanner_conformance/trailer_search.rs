// codechi:test zit
//! Trailer-search outcomes on long inputs: three non-matching shapes and one leftmost
//! match.

use super::support::assert_trailer_search_non_match;

use context_distill_lib::{digest::split_enrichment, scanners::scan_trailer_re};

#[test]
fn test_trailer_search_linear_repeated_invalid_openings() {
    let text = " (*[ ".repeat(8_000) + "x";
    assert_trailer_search_non_match(&text, &text[1..]);
}

#[test]
fn test_trailer_search_linear_long_whitespace_non_match() {
    let text = " ".repeat(40_000) + "x";
    assert_trailer_search_non_match(&text, "x");
}

#[test]
fn test_trailer_search_linear_valid_suffix_without_opening() {
    let text = " ".repeat(40_000) + "x ]*)";
    // A valid suffix forces the forward scan through the whitespace run, with no eligible opening.
    assert_trailer_search_non_match(&text, "x ]*)");
}

#[test]
fn test_trailer_search_linear_valid_leftmost_opening() {
    let text = " (*[ ".repeat(8_000) + "x ]*)";
    let matches = scan_trailer_re(&text);
    assert_eq!(matches.len(), 1);
    // 8,000 five-scalar openings + x + four-scalar close; the first leading
    // space starts the capture, and the final parenthesis ends it at 40,005.
    assert_eq!(matches[0].start_cp, 0);
    assert_eq!(matches[0].end_cp, 40_005);
    assert_eq!(matches[0].groups, vec![Some(text.clone()), Some(text.clone())]);
    assert_eq!(split_enrichment(&text), (String::new(), text[1..].to_string()));
}
