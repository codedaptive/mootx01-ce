//! `is_dg_pseudo_intent`: the D-G pseudo-intent test against the stem base.

use std::collections::BTreeSet;
use crate::formal_concept_analysis::{FormalAttribute, FormalContext};

use super::context_closure_set::context_closure_set;

// MARK: - Internal helpers

/// Tests whether `premise` is a D-G pseudo-intent w.r.t. the context
/// and the current stem base.
///
/// Conditions:
///   (1) closure_context(premise) ≠ premise  (not closed)
///   (2) For every (p, q) in stem_base where p ⊊ premise: q ⊆ premise
pub(super) fn is_dg_pseudo_intent(
    premise: &BTreeSet<FormalAttribute>,
    context: &FormalContext,
    stem_base: &[(BTreeSet<FormalAttribute>, BTreeSet<FormalAttribute>)],
) -> bool {
    // Condition (1): not closed.
    let closure = context_closure_set(context, premise);
    if closure == *premise {
        return false;
    }

    // Condition (2): all conclusions of strict-subset pseudo-intents are in premise.
    for (p, q) in stem_base {
        if p.len() < premise.len() && p.is_subset(premise) && !q.is_subset(premise) {
            return false;
        }
    }
    true
}
