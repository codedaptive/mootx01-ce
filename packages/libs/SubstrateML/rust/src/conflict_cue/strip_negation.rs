//! `strip_negation`: a token stream with its negation cues removed.

use super::bigram_matches::bigram_matches;
use super::lexicons::{NEGATION_BIGRAMS, NEGATION_TOKENS};

/// Remove negation cues so the underlying-claim similarity is measured
/// without the negation depressing the overlap it evidences.
pub(super) fn strip_negation(tokens: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if bigram_matches(tokens, i, NEGATION_BIGRAMS) {
            i += 2;
            continue;
        }
        if NEGATION_TOKENS.contains(&tokens[i].as_str()) {
            i += 1;
            continue;
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    out
}
