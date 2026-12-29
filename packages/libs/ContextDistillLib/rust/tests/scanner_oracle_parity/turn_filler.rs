// codechi:test zit
//! TURN_FILLER_RE parity with the oracle.

use super::support::span;

use context_distill_lib::scanners::{scan_turn_filler_re, ScannerMatch};

// ---------------------------------------------------------------------------
// TURN_FILLER_RE  (IGNORECASE)  `^\s*(?:...|perfect|...)[.!\s]*$`
// ---------------------------------------------------------------------------

/// "perfectly" is not a turn filler.
///
/// The oracle's alternation lists `perfect`, not `perfectly`, and requires the
/// tail to reach end of string, so there is no match.
#[test]
fn r34_turn_filler_rejects_perfectly() {
    assert_eq!(scan_turn_filler_re("perfectly"), Vec::<ScannerMatch>::new());
}

/// "Perfectly." (with a trailing period) is not a turn filler.
///
/// Oracle: no match, as for `r34_turn_filler_rejects_perfectly`.
#[test]
fn r34_turn_filler_rejects_perfectly_with_period() {
    assert_eq!(scan_turn_filler_re("Perfectly."), Vec::<ScannerMatch>::new());
}

/// Control: "perfect" is a turn filler under the oracle.
///
/// Oracle: (0, 7) with groups ["perfect"].
#[test]
fn r34_turn_filler_perfect_is_a_filler_control() {
    assert_eq!(scan_turn_filler_re("perfect"), vec![span(0, 7, &["perfect"])]);
}

/// Control: "Perfect." with a trailing period is a turn filler under the oracle.
///
/// Oracle: (0, 8) with groups ["Perfect."].
#[test]
fn r34_turn_filler_perfect_with_period_is_a_filler_control() {
    assert_eq!(scan_turn_filler_re("Perfect."), vec![span(0, 8, &["Perfect."])]);
}
