// codechi:test zit
//! Unicode word-boundary controls for DATE_RE, REVISION_MARKER_RE and POLARITY_ONLY_RE.

use super::support::span;

use context_distill_lib::scanners::{
    scan_date_re, scan_polarity_only_re, scan_revision_marker_re, ScannerMatch,
};

// ---------------------------------------------------------------------------
// Unicode word-boundary controls (`\b` is Unicode-aware in Python str patterns)
// ---------------------------------------------------------------------------

/// DATE_RE: a year glued to an accented letter has no word boundary.
///
/// Oracle over "é2024 ok 2024": only the second "2024", at (9, 13).
#[test]
fn unicode_boundary_date_after_accented_letter_control() {
    assert_eq!(
        scan_date_re("\u{e9}2024 ok 2024"),
        vec![span(9, 13, &["2024"])]
    );
}

/// REVISION_MARKER_RE: "revised" preceded by an accented letter has no boundary.
///
/// Oracle over "érevised draft": no match.
#[test]
fn unicode_boundary_revision_marker_after_accented_letter_control() {
    assert_eq!(
        scan_revision_marker_re("\u{e9}revised draft"),
        Vec::<ScannerMatch>::new()
    );
}

/// POLARITY_ONLY_RE: "yes" followed by an accented letter has no word boundary.
///
/// Oracle over "yesé": no match.
#[test]
fn unicode_boundary_polarity_followed_by_accented_letter_control() {
    assert_eq!(
        scan_polarity_only_re("yes\u{e9}"),
        Vec::<ScannerMatch>::new()
    );
}
