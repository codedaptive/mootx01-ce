use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
// The ARM engine lives in SubstrateML, not NeuronKit.
use substrate_ml::association_rule_mining::{mine_association_rules, MiningThresholds};
use substrate_types::MatrixO;

use crate::capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
use crate::error::{RecipeRunError, SubstrateError};

use super::association_labels::{build_label_table, drawer_field_values, drawer_labels};
use super::{AssociationRuleResult, AssociationRulesOutput, ASSOCIATION_EXEMPLAR_CAP};

/// Run the AssociationRules recipe: recall drawers via `frame`, build a
/// MatrixO from their field-value co-occurrence, and mine pairwise rules.
pub fn run_association_rules(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    thresholds: MiningThresholds,
    now: i64,
) -> Result<AssociationRulesOutput, RecipeRunError> {
    // B-5: verify capability before any estate touch.
    verify_capabilities(
        &[NeuronKitCapability::AssociationRuleMining],
        &shipped_capabilities(),
    )
    .map_err(|e| SubstrateError::new("capability_gate", format!("{e:?}")))?;

    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let drawer_count = drawers.len();

    if drawer_count == 0 {
        return Ok(AssociationRulesOutput {
            rules: vec![],
            drawer_count: 0,
            label_overflow: false,
        });
    }

    let (labels, label_overflow) = build_label_table(&drawers);

    let mut matrix = MatrixO::new();
    for drawer in &drawers {
        let field_values = drawer_field_values(drawer, &labels);
        matrix.apply_row(1, &field_values);
    }

    let raw_rules = mine_association_rules(&matrix, drawer_count as i64, thresholds);

    // Relabel Item field indices to label strings and attach exemplar drawer
    // ids. The engine aggregates rows into a matrix and cannot say which
    // drawers support a rule, so each rule takes the first
    // ASSOCIATION_EXEMPLAR_CAP drawers in recall order whose labels contain
    // both sides.
    let drawer_label_sets: Vec<(String, std::collections::BTreeSet<String>)> = drawers
        .iter()
        .map(|d| (d.id.clone(), drawer_labels(d).into_iter().collect()))
        .collect();
    let rules: Vec<AssociationRuleResult> = raw_rules
        .into_iter()
        .filter_map(|rule| {
            let ai = rule.antecedent.field as usize;
            let ci = rule.consequent.field as usize;
            if ai < labels.len() && ci < labels.len() {
                let ant_label = &labels[ai];
                let con_label = &labels[ci];
                let exemplar_drawer_ids: Vec<String> = drawer_label_sets
                    .iter()
                    .filter(|(_, set)| set.contains(ant_label) && set.contains(con_label))
                    .take(ASSOCIATION_EXEMPLAR_CAP)
                    .map(|(id, _)| id.clone())
                    .collect();
                Some(AssociationRuleResult {
                    antecedent: ant_label.clone(),
                    consequent: con_label.clone(),
                    support: rule.support,
                    confidence: rule.confidence,
                    lift: rule.lift,
                    conviction: rule.conviction,
                    leverage: rule.leverage,
                    exemplar_drawer_ids,
                })
            } else {
                None
            }
        })
        .collect();

    Ok(AssociationRulesOutput {
        rules,
        drawer_count,
        label_overflow,
    })
}
