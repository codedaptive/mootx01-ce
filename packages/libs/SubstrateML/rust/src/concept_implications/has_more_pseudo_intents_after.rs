//! `has_more_pseudo_intents_after`: whether the capped enumeration left
//! pseudo-intents unvisited.

use std::collections::BTreeSet;
use crate::formal_concept_analysis::{FormalAttribute, FormalContext};

use super::is_dg_pseudo_intent::is_dg_pseudo_intent;
use super::next_combination::next_combination;

/// Checks whether any more pseudo-intents exist after the current position.
/// Called to decide `is_truncated` when the `max_implications` cap is reached.
pub(super) fn has_more_pseudo_intents_after(
    current_indices: &[usize],
    current_size: usize,
    context: &FormalContext,
    stem_base: &[(BTreeSet<FormalAttribute>, BTreeSet<FormalAttribute>)],
    cap_size: usize,
) -> bool {
    let n = context.attributes().len();
    let universe = context.attributes();

    // Continue within the current size.
    if current_size > 0 {
        let mut indices = current_indices.to_vec();
        while next_combination(&mut indices, n) {
            let premise: BTreeSet<FormalAttribute> = indices.iter()
                .map(|&i| universe[i].clone())
                .collect();
            if is_dg_pseudo_intent(&premise, context, stem_base) {
                return true;
            }
        }
    }

    // Check larger sizes.
    for next_size in (current_size + 1)..=cap_size {
        if next_size > n { break; }
        let mut indices: Vec<usize> = (0..next_size).collect();
        loop {
            let premise: BTreeSet<FormalAttribute> = indices.iter()
                .map(|&i| universe[i].clone())
                .collect();
            if is_dg_pseudo_intent(&premise, context, stem_base) {
                return true;
            }
            if !next_combination(&mut indices, n) { break; }
        }
    }
    false
}
