use substrate_ml::apriori_mining::AprioriRule;

/// Output of the AprioriRules recipe. Rules are the engine's `AprioriRule`
/// values, unchanged, so callers can inspect all five metrics and the full
/// multi-item antecedent.
#[derive(Debug, Clone, PartialEq)]
pub struct AprioriRulesOutput {
    /// Mined rules sorted by lift DESC, confidence DESC, evidence_count DESC.
    pub rules: Vec<AprioriRule>,
}
