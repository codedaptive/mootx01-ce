//! Full-match tests of a trailer value against the date and quantity scanners.

use crate::scanners::{scan_date_re, scan_quantity_value_re, ScannerMatch};

/// Check whether `value` fully matches the DATE_RE pattern.
///
/// Uses `scan_date_re` (findall) and verifies the single result spans 0..n.
///
/// Mirrors Python: `DATE_RE.fullmatch(value)`.
pub(super) fn date_re_fullmatch(value: &str) -> bool {
    let n = value.chars().count();
    if n == 0 { return false; }
    let matches: Vec<ScannerMatch> = scan_date_re(value);
    matches.iter().any(|m| m.start_cp == 0 && m.end_cp == n)
}

/// Check whether `value` fully matches the QUANTITY_VALUE_RE pattern.
///
/// `scan_quantity_value_re` already has fullmatch semantics: it returns
/// a non-empty result only if the entire string matches.
///
/// Mirrors Python: `QUANTITY_VALUE_RE.fullmatch(value)`.
pub(super) fn quantity_value_re_fullmatch(value: &str) -> bool {
    !scan_quantity_value_re(value).is_empty()
}
