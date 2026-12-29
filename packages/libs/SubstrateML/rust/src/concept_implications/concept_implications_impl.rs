//! Inherent impl of `ConceptImplications`: the bounded D-G canonical basis.

use std::collections::BTreeSet;
use crate::formal_concept_analysis::{FormalAttribute, FormalContext};

use super::context_closure_set::context_closure_set;
use super::has_more_pseudo_intents_after::has_more_pseudo_intents_after;
use super::is_dg_pseudo_intent::is_dg_pseudo_intent;
use super::next_combination::next_combination;
use super::sort_implications::sort_implications;
use super::sorted_vec::sorted_vec;
use super::{ConceptImplications, Implication};

impl ConceptImplications {
    /// Computes the bounded D-G canonical basis for `context`.
    ///
    /// Uses size-ordered pseudo-intent enumeration. Subsets of the attribute
    /// universe are tested in non-decreasing size order (lexicographic within
    /// each size) against the D-G pseudo-intent conditions. Sound implications
    /// are emitted and accumulated into the stem base for minimality checking
    /// of subsequent candidates.
    ///
    /// # Parameters
    ///
    /// - `context`: the fully-materialised `FormalContext`.
    /// - `max_implications`: maximum number of implications to emit. Set to
    ///   `usize::MAX` for uncapped enumeration.
    /// - `max_premise_size`: maximum premise size to emit. Larger subsets are
    ///   never enumerated, so no pseudo-intent with `|premise| > max_premise_size`
    ///   is produced.
    ///
    /// Returns an empty basis when the context has no rows or no attributes.
    pub fn compute(
        context: &FormalContext,
        max_implications: usize,
        max_premise_size: usize,
    ) -> ConceptImplications {
        let universe = context.attributes();
        let n = universe.len();

        if n == 0 || context.row_count() == 0 {
            return ConceptImplications { implications: Vec::new(), is_truncated: false };
        }

        // stem_base: every pseudo-intent found so far, with its conclusion. All
        // entries have |premise| <= max_premise_size, because larger subsets are
        // never generated.
        let mut stem_base: Vec<(BTreeSet<FormalAttribute>, BTreeSet<FormalAttribute>)> = Vec::new();
        let mut emitted: Vec<Implication> = Vec::new();
        let mut is_truncated = false;

        let cap_size = n.min(max_premise_size);

        // Size 0: test the empty set.
        {
            let premise = BTreeSet::new();
            let closure = context_closure_set(context, &premise);
            if !closure.is_empty() {
                // {} is a pseudo-intent (global attributes exist).
                let conclusion: BTreeSet<FormalAttribute> = closure.difference(&premise).cloned().collect();
                stem_base.push((premise.clone(), conclusion.clone()));

                if max_implications == 0 {
                    return ConceptImplications {
                        implications: Vec::new(),
                        is_truncated: true,
                    };
                }
                emitted.push(Implication {
                    premise: sorted_vec(&premise),
                    conclusion: sorted_vec(&conclusion),
                });
                if emitted.len() >= max_implications {
                    let has_next = has_more_pseudo_intents_after(
                        &[], 0, context, &stem_base, cap_size,
                    );
                    return ConceptImplications {
                        implications: sort_implications(emitted),
                        is_truncated: has_next,
                    };
                }
            }
        }

        // Sizes 1..cap_size.
        if cap_size == 0 {
            return ConceptImplications {
                implications: sort_implications(emitted),
                is_truncated: false,
            };
        }

        for size in 1..=cap_size {
            // Enumerate all C(n, size) combinations of attribute indices.
            let mut indices: Vec<usize> = (0..size).collect();
            loop {
                // Build premise set from current combination.
                let premise: BTreeSet<FormalAttribute> = indices.iter()
                    .map(|&i| universe[i].clone())
                    .collect();

                if is_dg_pseudo_intent(&premise, context, &stem_base) {
                    let closure = context_closure_set(context, &premise);
                    let conclusion: BTreeSet<FormalAttribute> = closure.difference(&premise).cloned().collect();
                    stem_base.push((premise.clone(), conclusion.clone()));

                    if max_implications == 0 {
                        is_truncated = true;
                        break;
                    }
                    emitted.push(Implication {
                        premise: sorted_vec(&premise),
                        conclusion: sorted_vec(&conclusion),
                    });
                    if emitted.len() >= max_implications {
                        let has_next = has_more_pseudo_intents_after(
                            &indices, size, context, &stem_base, cap_size,
                        );
                        return ConceptImplications {
                            implications: sort_implications(emitted),
                            is_truncated: has_next,
                        };
                    }
                }

                // Advance to next combination in lexicographic order.
                match next_combination(&mut indices, n) {
                    true => {}
                    false => break,
                }
            }
            if is_truncated { break; }
        }

        ConceptImplications {
            implications: sort_implications(emitted),
            is_truncated,
        }
    }
}
