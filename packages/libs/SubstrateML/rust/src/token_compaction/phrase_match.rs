// token_compaction/phrase_match.rs
//
// `phrase_match`: Longest phrase-table match at token position `i`.

use super::phrases::PHRASES;

/// Longest phrase-table match at token position `i`.
pub(super) fn phrase_match(cores: &[String], i: usize) -> Option<(usize, &'static [&'static str])> {
    let mut best: Option<(usize, &'static [&'static str])> = None;
    for (pattern, replacement) in PHRASES {
        let len = pattern.len();
        if i + len > cores.len() {
            continue;
        }
        if let Some((best_len, _)) = best {
            if len <= best_len {
                continue;
            }
        }
        let matched = (0..len).all(|k| cores[i + k] == pattern[k]);
        if matched {
            best = Some((len, *replacement));
        }
    }
    best
}
