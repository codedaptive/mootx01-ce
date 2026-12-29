//! Sound logical implications over a `FormalContext` via bounded
//! Duquenne–Guigues canonical basis enumeration.
//!
//! # Algorithm
//!
//! Size-ordered pseudo-intent enumeration (Ganter & Wille, "Formal Concept
//! Analysis: Mathematical Foundations", Chapter 7).
//! Conformance-gated on the vectors in
//! `docs/engineering/substrate_reference/test-harness/vectors/concept_implications.json`.
//!
//! A set P is a Duquenne–Guigues pseudo-intent iff:
//!   (1) closure_context(P) ≠ P  (P is not a concept intent / closed set)
//!   (2) For every D-G pseudo-intent Q with Q ⊊ P: Q'' ⊆ P
//!       (all conclusions from smaller pseudo-intents fit inside P)
//!
//! The algorithm enumerates all subsets of size 0..maxPremiseSize in
//! non-decreasing size order (lexicographic within each size). For each
//! subset P, conditions (1) and (2) are tested against the implication set
//! built so far. When P passes both conditions it is a pseudo-intent and
//! yields `Implication { premise: P, conclusion: closure(P) \ P }`.
//!
//! # Soundness
//!
//! Every emitted implication holds in the context: if a row carries every
//! attribute in `premise`, it carries every attribute in `conclusion`.
//! This follows because `conclusion = closure_context(premise) \ premise`,
//! and the closure operator returns exactly the attributes shared by every
//! row carrying `premise`.
//!
//! # Bounding
//!
//! Two caps limit the output:
//! - `max_implications`: hard cap on the number of emitted implications.
//!   When reached, `is_truncated = true`.
//! - `max_premise_size`: subsets larger than this are never generated, so no
//!   pseudo-intent with `|premise| > max_premise_size` is produced. The bound is
//!   not a terminator; it does not set `is_truncated` by itself.
//!
//! # Ordering contract
//!
//! The attribute universe is sorted by the `Ord` on `FormalAttribute`
//! (lexicographic over `(namespace, key, value)`). The combination
//! enumeration visits subsets in lexicographic order on the sorted universe.
//! Implication output is sorted: premise size ascending, lex premise,
//! lex conclusion.

//!
//! This root is over 150 lines only because of its inline tests.

mod concept_implications_impl;
mod context_closure_set;
mod has_more_pseudo_intents_after;
mod implication;
mod is_dg_pseudo_intent;
mod next_combination;
mod sort_implications;
mod sorted_vec;

pub use implication::Implication;

#[cfg(test)]
use crate::formal_concept_analysis::FormalAttribute;

// MARK: - Types

/// Sound logical implications over a `FormalContext` via bounded
/// Duquenne–Guigues canonical basis enumeration.
///
/// The basis is *sound*: every emitted implication holds universally.
/// The basis may be *incomplete* when bounding caps bind
/// (`is_truncated == true`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConceptImplications {
    /// Emitted implications, sorted for determinism.
    pub implications: Vec<Implication>,
    /// True when the `max_implications` cap terminated enumeration early.
    pub is_truncated: bool,
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formal_concept_analysis::FormalContext;
    // HashSet is test-only (premise/conclusion set comparisons below);
    // importing it at module scope would warn on non-test builds.
    use std::collections::HashSet;

    fn a() -> FormalAttribute { FormalAttribute::new("t", "k", "a") }
    fn b() -> FormalAttribute { FormalAttribute::new("t", "k", "b") }
    fn c() -> FormalAttribute { FormalAttribute::new("t", "k", "c") }

    #[test]
    fn soundness_on_three_singleton_context() {
        let rows: Vec<HashSet<FormalAttribute>> = vec![vec![a()].into_iter().collect(), vec![b()].into_iter().collect(), vec![c()].into_iter().collect()];
        let ctx = FormalContext::new(&[vec![a()], vec![b()], vec![c()]]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        for imp in &result.implications {
            let premise: HashSet<_> = imp.premise.iter().cloned().collect();
            let conclusion: HashSet<_> = imp.conclusion.iter().cloned().collect();
            for row in &rows {
                if premise.is_subset(row) { assert!(conclusion.is_subset(row)); }
            }
        }
    }

    #[test]
    fn hand_verified_two_disjoint_pairs() {
        let d = FormalAttribute::new("t", "k", "d");
        let ctx = FormalContext::new(&[vec![a(), b()], vec![c(), d.clone()]]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert!(!result.is_truncated);
        assert_eq!(result.implications.len(), 4);
        let premises: Vec<_> = result.implications.iter().map(|i| i.premise.clone()).collect();
        for x in [a(), b(), c(), d.clone()] { assert!(premises.contains(&vec![x])); }
        for (left, right) in [(a(), b()), (b(), a()), (c(), d.clone()), (d, c())] {
            let imp = result.implications.iter().find(|i| i.premise.as_slice() == std::slice::from_ref(&left));
            assert_eq!(imp.map(|i| &i.conclusion), Some(&vec![right]));
        }
    }

    #[test]
    fn global_attributes_produce_empty_premise_implication() {
        let ctx = FormalContext::new(&[vec![a(), b(), c()], vec![a(), b(), c()]]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert_eq!(result.implications.len(), 1);
        assert!(!result.is_truncated);
        assert!(result.implications[0].premise.is_empty());
        assert_eq!(result.implications[0].conclusion, vec![a(), b(), c()]);
    }

    #[test]
    fn max_premise_size_allows_size_1_premises() {
        let ctx = FormalContext::new(&[vec![a()], vec![b(), c()]]);
        let result = ConceptImplications::compute(&ctx, 100, 1);
        assert_eq!(result.implications.len(), 2);
        assert!(!result.is_truncated);
    }

    #[test]
    fn single_row_context_has_one_implication() {
        let ctx = FormalContext::new(&[vec![a(), b()]]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert_eq!(result.implications.len(), 1);
        assert!(!result.is_truncated);
        assert!(result.implications[0].premise.is_empty());
        assert_eq!(result.implications[0].conclusion, vec![a(), b()]);
    }

    #[test]
    fn single_attribute_global_implication() {
        let ctx = FormalContext::new(&[vec![a()], vec![a()]]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert_eq!(result.implications.len(), 1);
        assert!(!result.is_truncated);
        assert!(result.implications[0].premise.is_empty());
        assert_eq!(result.implications[0].conclusion, vec![a()]);
    }

    #[test]
    fn determinism_input_order_independent() {
        let ctx1 = FormalContext::new(&[vec![a()], vec![b(), c()]]);
        let ctx2 = FormalContext::new(&[vec![b(), c()], vec![a()]]);
        let r1 = ConceptImplications::compute(&ctx1, 100, 100);
        let r2 = ConceptImplications::compute(&ctx2, 100, 100);
        assert_eq!(r1.implications.len(), r2.implications.len());
        assert_eq!(r1.is_truncated, r2.is_truncated);
        for (l, r) in r1.implications.iter().zip(&r2.implications) {
            assert_eq!(l.premise, r.premise);
            assert_eq!(l.conclusion, r.conclusion);
        }
    }

    // ci-001: empty context.
    #[test]
    fn ci001_empty_context() {
        let ctx = FormalContext::new(&[]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert!(result.implications.is_empty());
        assert!(!result.is_truncated);
    }

    // ci-002: two-row context. Row0:{a}, Row1:{b,c}. D-G basis: {b}->{c}, {c}->{b}.
    #[test]
    fn ci002_two_row_three_attribute() {
        let ctx = FormalContext::new(&[
            vec![a()],
            vec![b(), c()],
        ]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert!(!result.is_truncated);
        assert_eq!(result.implications.len(), 2);
        // {b} -> {c}
        assert_eq!(result.implications[0].premise, vec![b()]);
        assert_eq!(result.implications[0].conclusion, vec![c()]);
        // {c} -> {b}
        assert_eq!(result.implications[1].premise, vec![c()]);
        assert_eq!(result.implications[1].conclusion, vec![b()]);
    }

    // ci-003: three singletons, maxImplications=2. Truncated.
    #[test]
    fn ci003_cap_truncation() {
        let ctx = FormalContext::new(&[
            vec![a()],
            vec![b()],
            vec![c()],
        ]);
        let result = ConceptImplications::compute(&ctx, 2, 100);
        assert!(result.is_truncated);
        assert_eq!(result.implications.len(), 2);
        // First two implications in size-lex order: {a,b}->{c}, {a,c}->{b}.
        assert_eq!(result.implications[0].premise, vec![a(), b()]);
        assert_eq!(result.implications[0].conclusion, vec![c()]);
        assert_eq!(result.implications[1].premise, vec![a(), c()]);
        assert_eq!(result.implications[1].conclusion, vec![b()]);
    }

    // ci-004: global attribute. Row0:{a,b}, Row1:{b,c}. D-G basis: {}->{b}.
    #[test]
    fn ci004_global_attribute() {
        let ctx = FormalContext::new(&[
            vec![a(), b()],
            vec![b(), c()],
        ]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        assert!(!result.is_truncated);
        assert_eq!(result.implications.len(), 1);
        assert_eq!(result.implications[0].premise, Vec::<FormalAttribute>::new());
        assert_eq!(result.implications[0].conclusion, vec![b()]);
    }

    // Soundness: for every emitted implication (premise -> conclusion),
    // every row that carries all of premise also carries all of conclusion.
    #[test]
    fn soundness_holds_for_every_row() {
        let ctx = FormalContext::new(&[
            vec![a()],
            vec![b(), c()],
        ]);
        let result = ConceptImplications::compute(&ctx, 100, 100);
        let rows: Vec<std::collections::HashSet<FormalAttribute>> = vec![
            vec![a()].into_iter().collect(),
            vec![b(), c()].into_iter().collect(),
        ];
        for impl_ in &result.implications {
            let premise_set: HashSet<FormalAttribute> = impl_.premise.iter().cloned().collect();
            let conclusion_set: HashSet<FormalAttribute> = impl_.conclusion.iter().cloned().collect();
            for row in &rows {
                if premise_set.is_subset(row) {
                    assert!(
                        conclusion_set.is_subset(row),
                        "Soundness violation: row {:?} satisfies premise {:?} but not conclusion {:?}",
                        row, impl_.premise, impl_.conclusion
                    );
                }
            }
        }
    }

    // Determinism: two runs produce identical output.
    #[test]
    fn determinism() {
        let ctx = FormalContext::new(&[
            vec![a()],
            vec![b(), c()],
        ]);
        let first = ConceptImplications::compute(&ctx, 100, 100);
        let second = ConceptImplications::compute(&ctx, 100, 100);
        assert_eq!(first, second);
    }

    // maxPremiseSize filter: three singletons context with maxPremiseSize=1.
    // All D-G implications have size-2 premises -> none emitted, not truncated.
    #[test]
    fn max_premise_size_filters() {
        let ctx = FormalContext::new(&[
            vec![a()],
            vec![b()],
            vec![c()],
        ]);
        let result = ConceptImplications::compute(&ctx, 100, 1);
        assert!(result.implications.is_empty());
        assert!(!result.is_truncated);
    }

    // maxImplications=0: truncated when pseudo-intents exist.
    #[test]
    fn max_implications_zero_truncates() {
        let ctx = FormalContext::new(&[
            vec![a()],
            vec![b(), c()],
        ]);
        let result = ConceptImplications::compute(&ctx, 0, 100);
        assert!(result.implications.is_empty());
        assert!(result.is_truncated);
    }
}
