//! `Implication`: one sound premise-to-conclusion implication.

use crate::formal_concept_analysis::FormalAttribute;

/// One sound logical implication: every row carrying all attributes in
/// `premise` also carries all attributes in `conclusion`.
///
/// `premise` and `conclusion` are disjoint: `conclusion` is
/// `closure_context(premise) \ premise`. Both are stored as sorted
/// `Vec<FormalAttribute>` for deterministic output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implication {
    /// The premise attribute set (sorted ascending).
    pub premise: Vec<FormalAttribute>,
    /// The conclusion: `closure(premise) \ premise` (sorted ascending).
    pub conclusion: Vec<FormalAttribute>,
}
