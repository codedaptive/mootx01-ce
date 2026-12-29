//! `negation_count`: the number of negation cues in a token stream.

use super::bigram_matches::bigram_matches;
use super::lexicons::{NEGATION_BIGRAMS, NEGATION_TOKENS};

/// Count negation cues (bigrams consume their tokens).
pub(super) fn negation_count(tokens: &[String]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < tokens.len() {
        if bigram_matches(tokens, i, NEGATION_BIGRAMS) {
            count += 1;
            i += 2;
            continue;
        }
        if NEGATION_TOKENS.contains(&tokens[i].as_str()) {
            count += 1;
        }
        i += 1;
    }
    count
}
