//! `scan_word_re`: the scanner for Python `WORD_RE`.

use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

/// True if `c` is in `[A-Za-z0-9]` (ASCII alphanumeric).
#[inline]
fn is_ascii_alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
}

// 5. WORD_RE
// Python: re.compile(r"[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*")

/// Scanner for WORD_RE.
///
/// Python pattern: `[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*`
///
/// Matches sequences of ASCII alphanumeric characters optionally
/// extended by single-quote `'` or hyphen `-` followed by more
/// alphanumeric chars.  This is the primary word tokeniser.
///
/// Examples: "hello", "it's", "well-known", "don't", "U.S.A" → "U"
///
/// No capturing groups.
pub fn scan_word_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !is_ascii_alnum(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        // Consume [A-Za-z0-9]+
        while i < chars.len() && is_ascii_alnum(chars[i]) {
            i += 1;
        }
        // Try to extend with (['-][A-Za-z0-9]+)*
        loop {
            if i >= chars.len() {
                break;
            }
            let sep = chars[i];
            if sep != '\'' && sep != '-' {
                break;
            }
            // Peek: the next char must be ASCII alnum for the extension
            if i + 1 >= chars.len() || !is_ascii_alnum(chars[i + 1]) {
                break;
            }
            i += 1; // consume ' or -
            while i < chars.len() && is_ascii_alnum(chars[i]) {
                i += 1;
            }
        }
        results.push(ScannerMatch::new(start, i, &chars));
    }
    results
}
