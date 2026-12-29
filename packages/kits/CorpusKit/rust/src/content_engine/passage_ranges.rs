// passage_ranges.rs: `passage_ranges`, the token-budgeted passage ranges of standalone passages, with the passage key; it re-exports the key separator from `passage_key_separator.rs`.

#[cfg(feature = "standalone-passages")]
pub use super::passage_key_separator::PASSAGE_KEY_SEPARATOR;

/// Deterministic token-budgeted passage ranges over UTF-8 text. Token
/// boundaries follow the alphanumeric-run rule of `default_keyword_tokens`,
/// computed without lowercasing so byte offsets refer to the original text.
#[cfg(feature = "standalone-passages")]
pub fn passage_ranges(
    text: &str,
    window_tokens: usize,
    overlap_tokens: usize,
) -> Vec<(usize, usize)> {
    assert!(window_tokens > 0);
    assert!(overlap_tokens < window_tokens);
    let mut token_ranges: Vec<(usize, usize)> = Vec::new();
    let mut run_start: Option<usize> = None;
    let mut offset = 0usize;
    for ch in text.chars() {
        let width = ch.len_utf8();
        let is_token = ch.is_alphabetic() || ch.is_ascii_digit();
        if is_token {
            if run_start.is_none() {
                run_start = Some(offset);
            }
        } else if let Some(start) = run_start.take() {
            token_ranges.push((start, offset));
        }
        offset += width;
    }
    if let Some(start) = run_start {
        token_ranges.push((start, offset));
    }

    let mut out = Vec::new();
    let mut index = 0;
    while index < token_ranges.len() {
        let window_end = (index + window_tokens).min(token_ranges.len());
        let first = token_ranges[index];
        let last = token_ranges[window_end - 1];
        out.push((first.0, last.1 - first.0));
        if window_end == token_ranges.len() {
            break;
        }
        index += window_tokens - overlap_tokens;
    }
    out
}

#[cfg(feature = "standalone-passages")]
pub(super) fn passage_key(content_id: &str, revision: i64, utf8_start: usize, utf8_length: usize) -> String {
    format!(
        "{content_id}{sep}{revision}{sep}{utf8_start}{sep}{utf8_length}",
        sep = PASSAGE_KEY_SEPARATOR
    )
}
