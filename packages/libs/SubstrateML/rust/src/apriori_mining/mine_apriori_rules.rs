//! `mine_apriori_rules`: Mines multi-antecedent association rules from row-replay data.
//! This file is over 150 lines because `mine_apriori_rules` alone is 159 lines:
//! its level-1 count, level-k join-and-prune and rule extraction all read one
//! frequent-itemset table and one set of row sets, so the engine stays whole.

use std::collections::{HashMap, HashSet};

use crate::association_rule_mining::Item;

use super::apriori_join::apriori_join;
use super::{AprioriRule, AprioriThresholds};

// MARK: - Engine

/// Mines multi-antecedent association rules from row-replay data.
///
/// Pure function: no estate, no clocks, no randomness.
///
/// - `rows`: each element is a sorted `Vec<Item>` representing one row's
///   categorical features (mirrors `RowAttributeView.attributes`).
/// - `thresholds`: min_support, min_confidence, min_lift, max_k gates.
///
/// Returns rules sorted by lift DESC, confidence DESC, evidence_count DESC,
/// antecedent ASC, consequent ASC.
pub fn mine_apriori_rules(
    rows: &[Vec<Item>],
    thresholds: &AprioriThresholds,
) -> Vec<AprioriRule> {
    if rows.is_empty() {
        return Vec::new();
    }

    let n = rows.len();
    let n_f64 = n as f64;

    // Convert each row to a HashSet<Item> for O(1) membership testing.
    let row_sets: Vec<HashSet<Item>> = rows
        .iter()
        .map(|row| row.iter().copied().collect())
        .collect();

    // --- Level 1: frequent single items ---

    let mut single_counts: HashMap<Item, usize> = HashMap::new();
    for row_set in &row_sets {
        for &item in row_set {
            *single_counts.entry(item).or_insert(0) += 1;
        }
    }

    // `all_frequent`: every frequent itemset → its row count.
    let mut all_frequent: HashMap<Vec<Item>, usize> = HashMap::new();
    let mut prev_level: Vec<Vec<Item>> = Vec::new();

    for (&item, &count) in &single_counts {
        let support = count as f64 / n_f64;
        if support >= thresholds.min_support {
            let key = vec![item];
            all_frequent.insert(key.clone(), count);
            prev_level.push(key);
        }
    }
    prev_level.sort();   // sort by Item's Ord (field, value) lexicographically

    // --- Levels 2..max_k: join, count, prune ---

    for _ in 2..=thresholds.max_k {
        if prev_level.is_empty() {
            break;
        }
        let candidates = apriori_join(&prev_level);
        if candidates.is_empty() {
            break;
        }

        let mut next_level: Vec<Vec<Item>> = Vec::new();
        for candidate in candidates {
            let candidate_set: HashSet<Item> = candidate.iter().copied().collect();
            let count = row_sets
                .iter()
                .filter(|rs| candidate_set.is_subset(rs))
                .count();
            let support = count as f64 / n_f64;
            if support >= thresholds.min_support {
                all_frequent.insert(candidate.clone(), count);
                next_level.push(candidate);
            }
        }
        next_level.sort();
        prev_level = next_level;
    }

    // --- Rule extraction ---
    //
    // Collect itemsets in canonical lexicographic order before iterating.
    // HashMap iteration order is not defined; sorting here keeps rule
    // generation order deterministic across hash layouts.

    let mut frequent_itemsets: Vec<&Vec<Item>> = all_frequent
        .keys()
        .filter(|k| k.len() >= 2)
        .collect();
    frequent_itemsets.sort();

    let mut rules: Vec<AprioriRule> = Vec::new();

    for itemset in frequent_itemsets {
        let ab_count = all_frequent[itemset];

        for consequent_idx in 0..itemset.len() {
            let consequent = itemset[consequent_idx];

            // Build antecedent (itemset without consequent, still sorted).
            let antecedent: Vec<Item> = itemset
                .iter()
                .enumerate()
                .filter_map(|(i, &it)| if i != consequent_idx { Some(it) } else { None })
                .collect();

            let a_count = match all_frequent.get(&antecedent) {
                Some(&c) if c > 0 => c,
                _ => continue,
            };

            let b_key = vec![consequent];
            let b_count = match all_frequent.get(&b_key) {
                Some(&c) if c > 0 => c,
                _ => continue,
            };

            let support = ab_count as f64 / n_f64;
            let confidence = ab_count as f64 / a_count as f64;
            // lift = P(A∪B) / (P(A) × P(B))
            let lift = (ab_count as f64 * n_f64)
                / (a_count as f64 * b_count as f64);

            if support < thresholds.min_support
                || confidence < thresholds.min_confidence
                || lift < thresholds.min_lift
            {
                continue;
            }

            let leverage = ab_count as f64 / n_f64
                - (a_count as f64 / n_f64) * (b_count as f64 / n_f64);
            let conviction = if confidence >= 1.0 {
                f64::INFINITY
            } else {
                (1.0 - b_count as f64 / n_f64) / (1.0 - confidence)
            };

            rules.push(AprioriRule {
                antecedent,
                consequent,
                support,
                confidence,
                lift,
                conviction,
                leverage,
                evidence_count: ab_count,
            });
        }
    }

    // Sort: lift DESC, confidence DESC, evidence_count DESC,
    // then lexicographic (antecedent ASC, consequent ASC).
    // The five-key total order guarantees identical output across runs.
    rules.sort_by(|a, b| {
        b.lift
            .partial_cmp(&a.lift)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                b.confidence
                    .partial_cmp(&a.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| b.evidence_count.cmp(&a.evidence_count))
            .then_with(|| a.antecedent.cmp(&b.antecedent))
            .then_with(|| a.consequent.cmp(&b.consequent))
    });

    rules
}
