// token_compaction/estimate_token_count.rs
//
// `estimate_token_count`: Approximate BPE token count (§6).

/// Approximate BPE token count (§6). Integer fixed-point blend:
/// est = (3*B + 16*W + 12) / 24, B = UTF-8 bytes, W = words.
pub fn estimate_token_count(text: &str) -> i64 {
    let word_count = text.split_whitespace().count() as i64;
    if word_count == 0 {
        return 0;
    }
    let bytes = text.len() as i64;
    (3 * bytes + 16 * word_count + 12) / 24
}
