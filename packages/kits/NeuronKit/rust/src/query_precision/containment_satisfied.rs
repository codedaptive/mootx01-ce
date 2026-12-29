// query_precision/containment_satisfied.rs
//
// The `containment_satisfied` function.

use std::collections::BTreeSet;

use super::{word_tokens, distinctive_tokens};

/// Whether at least one of `candidate_contents` satisfies the distinctive-token
/// containment gate for `query`. Returns `true` when:
///   - the query has no distinctive tokens (gate does not apply), OR
///   - at least one candidate's content contains at least one distinctive token
///     from the query (i.e. `token_exact_rate` for that candidate > 0).
///
/// When this returns `false`, the recall set is a confident non-match.
pub fn containment_satisfied(query: &str, candidate_contents: &[&str]) -> bool {
    let distinctive = distinctive_tokens(query);
    if distinctive.is_empty() {
        return true;
    }
    for content in candidate_contents {
        let tokens: BTreeSet<String> = word_tokens(content).into_iter().collect();
        // Any match where at least one distinctive token is present passes.
        if distinctive.iter().any(|t| tokens.contains(t)) {
            return true;
        }
    }
    false
}
