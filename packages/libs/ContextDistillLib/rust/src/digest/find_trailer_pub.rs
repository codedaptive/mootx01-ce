//! `find_trailer_pub`: public entry to the trailer search.

use super::find_trailer::find_trailer;

/// Locate the trailer in `text`: the leftmost valid `(*[` candidate.
///
/// Pattern `(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$` (DOTALL) matches at most
/// once, at the end of the string. The leftmost start matches the oracle's
/// `re.search` and Swift `trailerRESearch`.
/// Returns `Some((match_start_cp, trailer_text))`, where `match_start_cp` is the
/// code-point index of the leading whitespace run. The raw trailer keeps that
/// run and ends at the closing `)`, excluding trailing whitespace.
/// Public wrapper around `find_trailer` for use by `scanners::scan_trailer_re`.
pub fn find_trailer_pub(text: &str) -> Option<(usize, String)> {
    find_trailer(text)
}
