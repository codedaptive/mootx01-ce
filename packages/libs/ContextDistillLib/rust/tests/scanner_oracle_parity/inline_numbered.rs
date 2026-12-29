// codechi:test zit
//! INLINE_NUMBERED_RE parity with the oracle.

use super::support::span;

use context_distill_lib::scanners::scan_inline_numbered_re;

// ---------------------------------------------------------------------------
// INLINE_NUMBERED_RE  `(?:^|\s)(?P<marker>\d+[.)]\s+)`
// ---------------------------------------------------------------------------

/// A numbered marker preceded by a leading space is one match.
///
/// Oracle: (0, 4) with groups [" 1. ", "1. "]. The whitespace anchor sits at
/// index 0, so the scanner must accept a match that starts at the first code point.
#[test]
fn r30_inline_numbered_leading_space_is_one_marker() {
    assert_eq!(
        scan_inline_numbered_re(" 1. foo"),
        vec![span(0, 4, &[" 1. ", "1. "])]
    );
}

/// Three numbered markers in one line, the first preceded by a space.
///
/// Oracle: (0, 4), (5, 9), (10, 14) with markers "1. ", "2. ", "3. ".
#[test]
fn r30_inline_numbered_three_markers_are_all_found() {
    assert_eq!(
        scan_inline_numbered_re(" 1. a 2. b 3. c"),
        vec![
            span(0, 4, &[" 1. ", "1. "]),
            span(5, 9, &[" 2. ", "2. "]),
            span(10, 14, &[" 3. ", "3. "]),
        ]
    );
}

/// Control: a marker at the very start of the string matches the oracle.
///
/// Oracle: (0, 3) with groups ["1. ", "1. "].
#[test]
fn r30_inline_numbered_start_of_string_control() {
    assert_eq!(scan_inline_numbered_re("1. foo"), vec![span(0, 3, &["1. ", "1. "])]);
}
