//! The dataset association-rule mining entry point.

use std::collections::{BTreeSet, HashMap};

use substrate_ml::association_rule_mining::{mine_association_rules, MiningThresholds};
use substrate_types::MatrixO;

use crate::association_rules_recipe::AssociationRuleResult;

use super::DatasetAssociationsOutput;

/// MatrixO field indices are 6 bits (< 64). Same cap as `association_rules_recipe`.
const MAX_FIELD_COUNT: usize = 64;

/// Run association-rule mining across categorical columns of one dataset.
///
/// - `rows`: Each row is a map of columnName → value. Null values must be
///   excluded by the caller (missing keys contribute no label).
/// - `thresholds`: Minimum support and confidence gates for rule emission.
///   `MiningThresholds::new(0.0, 0.0)` returns all rules.
pub fn run_dataset_associations(
    rows: &[HashMap<String, String>],
    thresholds: MiningThresholds,
) -> DatasetAssociationsOutput {
    if rows.is_empty() {
        return DatasetAssociationsOutput {
            rules: vec![],
            row_count: 0,
            label_overflow: false,
        };
    }

    // 1. Build per-call sorted label vocabulary from all (column, value) pairs.
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for row in rows {
        for (col, val) in row {
            // Label format "columnName:value", as in association_rules_recipe.
            seen.insert(format!("{}:{}", col, val));
        }
    }
    let all_labels: Vec<String> = seen.into_iter().collect();
    let label_overflow = all_labels.len() > MAX_FIELD_COUNT;
    let labels: Vec<String> = if label_overflow {
        all_labels.into_iter().take(MAX_FIELD_COUNT).collect()
    } else {
        all_labels
    };

    // 2. Build MatrixO: each row contributes presence items for its column labels.
    let mut matrix = MatrixO::new();
    for row in rows {
        let mut field_values: Vec<(u8, u8)> = Vec::new();
        for (col, val) in row {
            let label = format!("{}:{}", col, val);
            // Linear scan is fine: at most 64 labels.
            if let Some(idx) = labels.iter().position(|l| l == &label) {
                field_values.push((idx as u8, 1u8));
            }
        }
        matrix.apply_row(1, &field_values);
    }

    // 3. Mine pairwise association rules (engine owns all metric computation).
    let raw_rules = mine_association_rules(&matrix, rows.len() as i64, thresholds);

    // 4. Relabel packed item indices back to "columnName:value" strings.
    let rules: Vec<AssociationRuleResult> = raw_rules
        .into_iter()
        .filter_map(|rule| {
            let ai = rule.antecedent.field as usize;
            let ci = rule.consequent.field as usize;
            if ai < labels.len() && ci < labels.len() {
                Some(AssociationRuleResult {
                    antecedent: labels[ai].clone(),
                    consequent: labels[ci].clone(),
                    support: rule.support,
                    confidence: rule.confidence,
                    lift: rule.lift,
                    conviction: rule.conviction,
                    leverage: rule.leverage,
                    // Dataset rows are not drawers and carry no drawer
                    // identity — exemplars are an estate-mode concept.
                    exemplar_drawer_ids: vec![],
                })
            } else {
                None
            }
        })
        .collect();

    DatasetAssociationsOutput {
        rules,
        row_count: rows.len(),
        label_overflow,
    }
}
