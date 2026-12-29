// sub_span_ranges.rs: `sub_span_ranges`, segmentation (cross-port identical).

/// Deterministic alphanumeric-run token-window sub-span ranges over UTF-8 text.
///
/// # Cross-port contract
///
/// The token boundary rule is:
/// - A scalar is in-token iff it is Unicode-alphabetic OR is an ASCII digit
///   (U+0030–U+0039, i.e. `char::is_ascii_digit()`).
/// - The same rule is used by `default_keyword_tokens` and by the `standalone-passages`
///   passage segmenter.
///
/// Each window spans from the UTF-8 start byte of its first token through
/// the UTF-8 end byte of its last token. Adjacent windows overlap by
/// `overlap_tokens` tokens. A text shorter than one full window produces a
/// single range covering all of its tokens.
///
/// Given identical (text, window_tokens, overlap_tokens), both ports return the same
/// (start, length) pairs.
///
/// # Parameters
/// - `text`: Source text (UTF-8).
/// - `window_tokens`: Token count per window. Clamped to at least 1.
/// - `overlap_tokens`: Token overlap between adjacent windows. Clamped to
///   `[0, window_tokens − 1]`.
///
/// # Returns
/// `Vec<(usize, usize)>` of `(utf8_start, utf8_length)` pairs. Empty when
/// `text` contains no alphanumeric tokens.
pub fn sub_span_ranges(
    text: &str,
    window_tokens: usize,
    overlap_tokens: usize,
) -> Vec<(usize, usize)> {
    let window = window_tokens.max(1);
    let overlap = overlap_tokens.min(window - 1);
    let stride = window - overlap;

    // Collect alphanumeric-run token byte ranges: (start, end) half-open.
    // Iterates over chars (not bytes) for Unicode correctness, tracking
    // the UTF-8 byte offset via char.len_utf8().
    let mut token_ranges: Vec<(usize, usize)> = Vec::new();
    let mut offset: usize = 0;
    let mut run_start: Option<usize> = None;

    for ch in text.chars() {
        // Alphabetic or ASCII digit: the cross-port token rule.
        let in_token = ch.is_alphabetic() || ch.is_ascii_digit();
        if in_token {
            if run_start.is_none() {
                run_start = Some(offset);
            }
        } else if let Some(start) = run_start.take() {
            token_ranges.push((start, offset));
        }
        offset += ch.len_utf8();
    }
    if let Some(start) = run_start {
        token_ranges.push((start, offset));
    }

    if token_ranges.is_empty() {
        return Vec::new();
    }

    // Build sliding token windows.
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut index: usize = 0;
    while index < token_ranges.len() {
        let window_end = (index + window).min(token_ranges.len());
        let (first_start, _) = token_ranges[index];
        let (_, last_end) = token_ranges[window_end - 1];
        out.push((first_start, last_end - first_start));
        if window_end == token_ranges.len() {
            break;
        }
        index += stride;
    }
    out
}
