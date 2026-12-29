use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use substrate_ml::apriori_mining::AprioriThresholds;

use crate::capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
use crate::error::{RecipeRunError, SubstrateError};

use super::AprioriRulesOutput;

/// Run the AprioriRules recipe: read the estate's audit log, build
/// `RowAttributeView` rows from the audit entries, and mine multi-
/// antecedent association rules via the Apriori algorithm.
///
/// The estate audit log is read and mined by the Apriori engine in SubstrateML
/// (`mine_apriori_rules`).
///
/// Capability gate: `AssociationRuleMining` is verified before any estate
/// touch (spec B-5 (§ 7), § 9 I-3).
pub fn run_apriori_rules(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    thresholds: AprioriThresholds,
) -> Result<AprioriRulesOutput, RecipeRunError> {
    // B-5: verify capability before any estate touch.
    verify_capabilities(
        &[NeuronKitCapability::AssociationRuleMining],
        &shipped_capabilities(),
    )
    .map_err(|e| SubstrateError::new("capability_gate", format!("{e:?}")))?;

    // Delegates to EstateCoordinator::mine_apriori_rules, which replays the
    // estate's audit log into RowAttributeView rows.
    let rules = coord
        .mine_apriori_rules(handle, thresholds)
        .map_err(|e| SubstrateError::new("mine_apriori_rules", format!("{e:?}")))?;

    Ok(AprioriRulesOutput { rules })
}
