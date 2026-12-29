//! `scan_trailer_re`: the scanner for Python `TRAILER_RE`.

use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 1. TRAILER_RE
//
// Python: re.compile(r"(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$", re.DOTALL)
//
// Shares the digest module's trailer matching logic (`find_trailer`) with split_enrichment.
// On the corpus originals (without trailers), this returns 0 matches.

/// Scanner for TRAILER_RE.
///
/// Python pattern: `(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$` (re.DOTALL)
///
/// Finds the grammar-v1 enrichment trailer at the end of a distilled
/// record.  On the plain `original` fields in the 509-row corpus, this
/// pattern produces 0 matches (trailers are not present in the source
/// text). This scanner and `split_enrichment` share the digest trailer helper.
///
/// Returns the single leftmost-start match the oracle's `re.search` finds,
/// anchored to the end of the string. `groups[0]` is the full match, which includes the trailing
/// whitespace after the trailer.  `groups[1]` is the raw oracle capture of
/// group 1: it keeps the leading whitespace run and ends at the closing
/// `]*)`, as the Python oracle and Swift `trailerRESearch` do (K-653).
pub fn scan_trailer_re(text: &str) -> Vec<ScannerMatch> {
    // Delegate to the same logic used by digest::split_enrichment.
    let chars = to_chars(text);
    match crate::digest::find_trailer_pub(text) {
        None => Vec::new(),
        Some((ws_start, trailer_text)) => {
            // The full match extends to end of string (including \s*).
            let full_end = chars.len();
            let full_text: String = chars[ws_start..full_end].iter().collect();
            // group 0 = full match. group 1 = the raw oracle capture: leading
            // whitespace kept, no trailing whitespace. Not trimmed (K-653).
            vec![ScannerMatch {
                start_cp: ws_start,
                end_cp: full_end,
                groups: vec![Some(full_text), Some(trailer_text)],
            }]
        }
    }
}
