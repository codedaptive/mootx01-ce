// reduction_signals/token_exact_rate.rs
//
// The `token_exact_rate` function.

use std::collections::BTreeSet;
use crate::query_precision::{distinctive_tokens, word_tokens};

/// Exact distinctive-token match rate: of the query's distinctive tokens, the
/// fraction present verbatim in the candidate's token set. 0 when the query
/// names no distinctive token, or either side is empty.
pub fn token_exact_rate(query: &str, candidate: &str) -> f64 {
    let distinctive = distinctive_tokens(query);
    if distinctive.is_empty() {
        return 0.0;
    }
    let candidate_tokens: BTreeSet<String> = word_tokens(candidate).into_iter().collect();
    if candidate_tokens.is_empty() {
        return 0.0;
    }
    let matched = distinctive
        .iter()
        .filter(|t| candidate_tokens.contains(*t))
        .count();
    matched as f64 / distinctive.len() as f64
}
