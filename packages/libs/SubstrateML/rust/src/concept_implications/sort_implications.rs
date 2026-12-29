//! `sort_implications`: the basis's deterministic output order.

use super::Implication;

/// Sorts a vector of `Implication` for deterministic output.
///
/// Order: premise size ascending, lex premise, lex conclusion.
pub(super) fn sort_implications(mut implications: Vec<Implication>) -> Vec<Implication> {
    implications.sort_by(|a, b| {
        a.premise.len().cmp(&b.premise.len())
            .then_with(|| a.premise.cmp(&b.premise))
            .then_with(|| a.conclusion.cmp(&b.conclusion))
    });
    implications
}
