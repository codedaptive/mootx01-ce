// capped_text.rs: `capped_text`, the record byte cap on a scalar boundary.

/// The longest prefix of `text` that is at most `max_bytes` long and ends on
/// a scalar boundary. Both ports step back from the cap to the nearest boundary, so the
/// same bytes reach the segmenter.
pub fn capped_text(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut cut = max_bytes;
    while cut > 0 && !text.is_char_boundary(cut) {
        cut -= 1;
    }
    &text[..cut]
}
