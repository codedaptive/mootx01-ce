// hmm_feature_extractor/is_year.rs
//
// The `is_year` function.

/// Returns true iff `token` is a 4-digit year string (all ASCII digits, length 4).
pub(super) fn is_year(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 4 && bytes.iter().all(|&b| b >= b'0' && b <= b'9')
}
