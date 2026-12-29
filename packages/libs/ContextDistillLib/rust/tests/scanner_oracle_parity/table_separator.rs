// codechi:test zit
//! TABLE_SEPARATOR_RE parity with the oracle.

use super::support::span;

use context_distill_lib::scanners::{scan_table_separator_re, ScannerMatch};

// ---------------------------------------------------------------------------
// TABLE_SEPARATOR_RE  `^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$`
// ---------------------------------------------------------------------------

/// A separator row with a trailing pipe is one match.
///
/// Oracle: (0, 9) with groups ["|---|---|"], the trailing pipe included in the match.
#[test]
fn r37_table_separator_trailing_pipe_is_one_match() {
    assert_eq!(
        scan_table_separator_re("|---|---|"),
        vec![span(0, 9, &["|---|---|"])]
    );
}

/// A padded separator row with a trailing pipe is one match.
///
/// Oracle: (0, 16) with groups [" | :---: | --- |"], including the trailing pipe.
#[test]
fn r37_table_separator_padded_trailing_pipe_is_one_match() {
    assert_eq!(
        scan_table_separator_re(" | :---: | --- |"),
        vec![span(0, 16, &[" | :---: | --- |"])]
    );
}

/// Control: a separator row with no leading or trailing pipe matches the oracle.
///
/// Oracle: (0, 7) with groups ["---|---"].
#[test]
fn r37_table_separator_no_outer_pipes_control() {
    assert_eq!(scan_table_separator_re("---|---"), vec![span(0, 7, &["---|---"])]);
}

/// Control: a short middle cell (`--`) is rejected, with no trailing pipe.
///
/// Oracle: no match.
#[test]
fn r37_table_separator_short_middle_cell_rejected_control() {
    assert_eq!(scan_table_separator_re("|---|--|---"), Vec::<ScannerMatch>::new());
}

/// Control: a short middle cell (`--`) is rejected, with a trailing pipe.
///
/// Oracle: no match. The cell check rejects the short middle cell before the
/// trailing pipe is reached.
#[test]
fn r37_table_separator_short_middle_cell_with_trailing_pipe_rejected_control() {
    assert_eq!(scan_table_separator_re("|---|--|---|"), Vec::<ScannerMatch>::new());
}
