//! Standard Apriori algorithm over `RowAttributeView` rows.
//!
//! Conformance-gated against the vectors in
//! `docs/engineering/substrate_reference/test-harness/vectors/apriori_mining.json`
//! and the inline tests below.
//!
//! `Item` is re-used from `association_rule_mining` — it is the shared
//! atom type for both engines.
//!
//! Algorithm outline:
//!   1. Convert each row to a HashSet<Item>.
//!   2. Find frequent 1-itemsets (support >= min_support).
//!   3. Join: generate size-k candidates from frequent (k-1)-itemsets
//!      that share a lexicographic prefix of length k-2 (Apriori join).
//!   4. Count candidate support with subset tests.
//!   5. Prune candidates below min_support.
//!   6. Repeat 3-5 until k > max_k or no new frequent itemsets.
//!   7. Extract rules from all frequent itemsets of size >= 2;
//!      each item can be the consequent.
//!   8. Filter by min_support, min_confidence, min_lift.
//!   9. Sort: lift DESC, confidence DESC, evidence_count DESC, antecedent ASC, consequent ASC.
//!
//! This root is over 150 lines only because of its inline tests.

mod apriori_join;
mod apriori_rule;
mod apriori_thresholds;
mod apriori_thresholds_impl;
mod mine_apriori_rules;

pub use apriori_rule::AprioriRule;
pub use apriori_thresholds::AprioriThresholds;
pub use mine_apriori_rules::mine_apriori_rules;

#[cfg(test)]
use crate::association_rule_mining::Item;

// MARK: - Inline conformance tests

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-12;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < EPS
    }

    /// Helper: build a row as a sorted Vec<Item>.
    fn row(pairs: &[(u8, u8)]) -> Vec<Item> {
        let mut items: Vec<Item> = pairs.iter().map(|&(f, v)| Item::new(f, v)).collect();
        items.sort();
        items
    }

    #[test]
    fn single_row() {
        let rules = mine_apriori_rules(&[row(&[(0, 1), (0, 2)])], &AprioriThresholds::new(0.1, 0.1, 1.0, 2));
        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn nothing_frequent() {
        let rows: Vec<_> = (1..=5).map(|i| row(&[(0, i)])).collect();
        assert!(mine_apriori_rules(&rows, &AprioriThresholds::new(0.5, 0.0, 1.0, 2)).is_empty());
    }

    #[test]
    fn lift_threshold() {
        let rows = vec![row(&[(0, 1)]), row(&[(0, 1)]), row(&[(0, 2)]), row(&[(0, 2)])];
        assert!(mine_apriori_rules(&rows, &AprioriThresholds::new(0.4, 0.5, 1.0, 2)).is_empty());
    }

    #[test]
    fn max_k_2_matches_arm() {
        let rows = vec![row(&[(0, 1), (0, 2)]); 4];
        let rules = mine_apriori_rules(&rows, &AprioriThresholds::new(0.1, 0.1, 1.0, 2));
        assert_eq!(rules.len(), 2);
        for r in rules {
            assert!(near(r.support, 1.0));
            assert!(near(r.confidence, 1.0));
            assert!(near(r.lift, 1.0));
            assert_eq!(r.evidence_count, 4);
        }
    }

    #[test]
    fn max_k_3_two_item_antecedent() {
        let rows = vec![row(&[(0, 1), (0, 2), (0, 3)]), row(&[(0, 1), (0, 2), (0, 3)]),
            row(&[(0, 1), (0, 2), (0, 3)]), row(&[(0, 1), (0, 2)]), row(&[(0, 1), (0, 2)])];
        let rules = mine_apriori_rules(&rows, &AprioriThresholds::new(0.5, 0.5, 1.0, 3));
        let pairs: Vec<_> = rules.iter().filter(|r| r.antecedent.len() == 2).collect();
        assert_eq!(pairs.len(), 3);
        let ab_to_c = pairs.iter().find(|r| r.antecedent == vec![Item::new(0, 1), Item::new(0, 2)] && r.consequent == Item::new(0, 3));
        assert!(ab_to_c.is_some());
        if let Some(r) = ab_to_c {
            assert!(near(r.support, 0.6));
            assert!(near(r.confidence, 0.6));
            assert_eq!(r.evidence_count, 3);
        }
    }

    #[test]
    fn sort_order() {
        let rows = vec![row(&[(0, 1), (0, 2)]), row(&[(0, 1), (0, 2)]), row(&[(0, 1), (0, 2)]),
            row(&[(0, 3), (0, 4)]), row(&[(0, 3), (0, 4)]), row(&[(0, 3), (0, 4)])];
        let rules = mine_apriori_rules(&rows, &AprioriThresholds::new(0.4, 0.5, 1.0, 2));
        assert_eq!(rules.len(), 4);
        for pair in rules.windows(2) {
            assert!(pair[0].lift >= pair[1].lift - EPS);
            if near(pair[0].lift, pair[1].lift) { assert!(pair[0].confidence >= pair[1].confidence - EPS); }
        }
    }

    #[test]
    fn deterministic_across_calls() {
        let rows = vec![row(&[(0, 1), (0, 2), (0, 3)]); 3];
        let thresholds = AprioriThresholds::new(0.5, 0.5, 1.0, 2);
        let r1 = mine_apriori_rules(&rows, &thresholds);
        let r2 = mine_apriori_rules(&rows, &thresholds);
        assert_eq!(r1.len(), r2.len());
        for (a, b) in r1.iter().zip(&r2) {
            assert_eq!(a.antecedent, b.antecedent);
            assert_eq!(a.consequent, b.consequent);
        }
    }

    #[test]
    fn lexicographic_tie_break_order() {
        let rows = vec![row(&[(0, 1), (0, 2), (0, 3)]); 3];
        let thresholds = AprioriThresholds::new(0.5, 0.5, 1.0, 2);
        let rules = mine_apriori_rules(&rows, &thresholds);
        assert_eq!(rules.len(), 6);
        for (r, (a, b)) in rules.iter().zip([(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)]) {
            assert_eq!(r.antecedent, vec![Item::new(0, a)]);
            assert_eq!(r.consequent, Item::new(0, b));
        }
        let r2 = mine_apriori_rules(&rows, &thresholds);
        for (a, b) in rules.iter().zip(&r2) {
            assert_eq!(a.antecedent, b.antecedent);
            assert_eq!(a.consequent, b.consequent);
        }
    }

    #[test]
    fn public_init_max_k_below_floor_clamped_to_two() {
        assert_eq!(AprioriThresholds::new(0.1, 0.5, 1.0, 1).max_k, 2);
    }

    // --- am-001 ---

    #[test]
    fn am_001_empty_rows_returns_empty_rules() {
        let thresholds = AprioriThresholds::new(0.5, 0.5, 1.0, 2);
        let rules = mine_apriori_rules(&[], &thresholds);
        assert!(rules.is_empty(), "expected no rules for empty input");
    }

    // --- am-002 ---
    //
    // Dataset (N=5):
    //   Rows 0-2: A=(0,1), B=(0,2)
    //   Row  3:   A=(0,1), C=(0,3)
    //   Row  4:   C=(0,3)
    //
    // With min_support=0.5:
    //   {A}: 4, {B}: 3, {C}: 2 (not frequent)
    //   {A,B}: 3 → two pairwise rules
    //
    // Expected (am-002):
    //   B→A: conf=1.0, lift=1.25, conv=+inf, leverage=0.12, evidence=3
    //   A→B: conf=0.75, lift=1.25, conv=1.6,  leverage=0.12, evidence=3
    //   Sort: same lift + evidence → conf DESC: B→A first

    #[test]
    fn am_002_basic_pairwise_rules() {
        let rows = vec![
            row(&[(0, 1), (0, 2)]),
            row(&[(0, 1), (0, 2)]),
            row(&[(0, 1), (0, 2)]),
            row(&[(0, 1), (0, 3)]),
            row(&[(0, 3)]),
        ];
        let thresholds = AprioriThresholds::new(0.5, 0.5, 1.0, 2);
        let rules = mine_apriori_rules(&rows, &thresholds);

        assert_eq!(rules.len(), 2, "expected exactly 2 rules");

        // Rule 0: B=(0,2) → A=(0,1)
        let r0 = &rules[0];
        assert_eq!(r0.antecedent, vec![Item::new(0, 2)]);
        assert_eq!(r0.consequent, Item::new(0, 1));
        assert!(near(r0.support, 0.6),       "support mismatch: {}", r0.support);
        assert!(near(r0.confidence, 1.0),    "confidence mismatch: {}", r0.confidence);
        assert!(near(r0.lift, 1.25),         "lift mismatch: {}", r0.lift);
        assert!(near(r0.leverage, 0.12),     "leverage mismatch: {}", r0.leverage);
        assert!(r0.conviction.is_infinite(), "conviction should be +inf");
        assert_eq!(r0.evidence_count, 3);

        // Rule 1: A=(0,1) → B=(0,2)
        let r1 = &rules[1];
        assert_eq!(r1.antecedent, vec![Item::new(0, 1)]);
        assert_eq!(r1.consequent, Item::new(0, 2));
        assert!(near(r1.support, 0.6),    "support mismatch: {}", r1.support);
        assert!(near(r1.confidence, 0.75),"confidence mismatch: {}", r1.confidence);
        assert!(near(r1.lift, 1.25),      "lift mismatch: {}", r1.lift);
        assert!(near(r1.leverage, 0.12),  "leverage mismatch: {}", r1.leverage);
        assert!(near(r1.conviction, 1.6), "conviction mismatch: {}", r1.conviction);
        assert_eq!(r1.evidence_count, 3);
    }
}
