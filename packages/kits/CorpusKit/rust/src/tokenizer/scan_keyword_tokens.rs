// scan_keyword_tokens.rs: `scan_keyword_tokens`, the one keyword scan with original byte ranges.

use std::ops::Range;

/// The one scan behind `default_keyword_tokens` and `spanner::word_ranges`:
/// calls `f` once per token, in order, with the token's UTF-8 byte range in
/// `text` and the token itself.
///
/// Each original char is lowercased on its own with `char::to_lowercase`.
/// `str::to_lowercase` applies that same per-char mapping everywhere except a
/// word-final `Σ`, which it maps to `ς` where the per-char mapping gives `σ`.
/// The final-sigma fold below turns both into `σ`, so lowering char by char
/// keeps the same chars as lowering the whole string first, and lets each
/// lowered char be traced to the original one.
///
/// A range runs from the start of the original char whose lowercase gives the
/// token's first kept char to the end of the original char that gives its
/// last, so it covers original text, never lowered text.
///
/// Two ranges could share an original char only if one char's lowercase held
/// a kept char after a separator. The one such mapping the fixture covers is
/// `İ` (U+0130), which lowers to `i` + U+0307; U+0307 is a separator, so the
/// token ends at `İ` and the next starts after it. The fixture checks that
/// case, not every Unicode mapping.
pub(crate) fn scan_keyword_tokens(text: &str, mut f: impl FnMut(Range<usize>, String)) {
    let mut current = String::new();
    let mut start = 0;
    let mut end = 0;
    for (offset, c) in text.char_indices() {
        let next = offset + c.len_utf8();
        let mut visit = |lowered: char| {
            if lowered.is_alphabetic() || lowered.is_ascii_digit() {
                if current.is_empty() {
                    start = offset;
                }
                // Unicode case folding maps both Greek sigma forms to U+03C3.
                // Normalizing the contextual final form after lowercasing
                // preserves whole-string lowercase behavior while making the
                // canonical token bytes independent of the platform Unicode
                // engine.
                current.push(if lowered == '\u{03C2}' { '\u{03C3}' } else { lowered });
                end = next;
            } else if !current.is_empty() {
                f(start..end, std::mem::take(&mut current));
            }
        };
        // ASCII fast path: BM25 and every provider tokenize through here.
        if c.is_ascii() {
            visit(c.to_ascii_lowercase());
        } else {
            c.to_lowercase().for_each(visit);
        }
    }
    if !current.is_empty() {
        f(start..end, current);
    }
}
