//! The expected-match builder the scanner parity tests share.

use context_distill_lib::scanners::ScannerMatch;

/// Build an expected match: a span plus the full-match and group texts.
pub(super) fn span(start_cp: usize, end_cp: usize, groups: &[&str]) -> ScannerMatch {
    ScannerMatch {
        start_cp,
        end_cp,
        groups: groups.iter().map(|g| Some((*g).to_string())).collect(),
    }
}
