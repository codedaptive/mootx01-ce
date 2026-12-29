//! `mine_association_rules`: Mines pairwise association rules from a co-occurrence matrix.

use std::collections::HashMap;

use substrate_types::MatrixO;

use super::{AssociationRule, Item, MiningThresholds};

/// Mines pairwise association rules from a co-occurrence matrix.
///
/// Rules are emitted only for OBSERVED co-occurrences — the
/// off-diagonal cells `MatrixO` actually stores (the matrix drops
/// zero cells, so absent pairs have no observed support and yield no
/// rule regardless of thresholds).
///
/// - `matrix`: the co-occurrence matrix O. Read-only input; the
///   retained diagonal supplies single-item support.
/// - `active_row_count`: `N`, the number of active rows the matrix
///   was accumulated over. Injected by the caller — the engine never
///   derives it. `N <= 0` returns empty.
/// - `thresholds`: minimum support and confidence gates.
///
/// Returns rules sorted ascending on the packed
/// `(antecedent, consequent)` key. The pair is unique per rule, so
/// the order is total — no residual ties.
pub fn mine_association_rules(
    matrix: &MatrixO,
    active_row_count: i64,
    thresholds: MiningThresholds,
) -> Vec<AssociationRule> {
    // Two-pass over the same canonical scan, kept in one body so the
    // conformance-critical control flow (guard order, gate order,
    // emission order) reads top to bottom.
    // N <= 0: no population to measure support against.
    if active_row_count <= 0 {
        return Vec::new();
    }
    let n = active_row_count as f64;

    // Pass 1 — single-item support off the retained diagonal:
    // O[A,A] for every item the matrix has seen alone or with others.
    // (`apply_row` writes the diagonal on every row, so any item with
    // presence has a diagonal cell.)
    let mut single_support: HashMap<Item, i64> = HashMap::new();
    for (key, count) in matrix.entries() {
        if key.field_i == key.field_j && key.value_i == key.value_j {
            single_support.insert(Item::new(key.field_i, key.value_i), *count);
        }
    }

    // Pass 2 — emit rules from off-diagonal cells, in entry
    // (= packed-key) order.
    let mut rules: Vec<AssociationRule> = Vec::new();
    for (key, count) in matrix.entries() {
        let antecedent = Item::new(key.field_i, key.value_i);
        let consequent = Item::new(key.field_j, key.value_j);

        // The diagonal is support storage, not a rule: an A → A
        // self-rule has confidence ≡ 1 and is excluded.
        if antecedent == consequent {
            continue;
        }

        // O[A,A] == 0: the antecedent has no single-item support to
        // condition on. O[B,B] == 0: the consequent has no base rate
        // for lift/conviction. Either way, skip.
        let count_aa = match single_support.get(&antecedent) {
            Some(&c) if c > 0 => c,
            _ => continue,
        };
        let count_bb = match single_support.get(&consequent) {
            Some(&c) if c > 0 => c,
            _ => continue,
        };

        let count_ab = *count as f64;
        let support = count_ab / n;
        let confidence = count_ab / (count_aa as f64);

        // Threshold gates — below-threshold rules are dropped.
        if support < thresholds.min_support || confidence < thresholds.min_confidence {
            continue;
        }

        let lift = (count_ab * n) / ((count_aa as f64) * (count_bb as f64));
        let leverage = count_ab / n - ((count_aa as f64) / n) * ((count_bb as f64) / n);
        let conviction = if confidence == 1.0 {
            // The consequent never fails to follow the antecedent —
            // conviction's denominator is zero.
            f64::INFINITY
        } else {
            (1.0 - (count_bb as f64) / n) / (1.0 - confidence)
        };

        rules.push(AssociationRule {
            antecedent,
            consequent,
            support,
            confidence,
            lift,
            conviction,
            leverage,
        });
    }

    rules
}
