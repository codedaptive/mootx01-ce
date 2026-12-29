use super::AssociationRuleResult;

/// Output of the AssociationRules recipe.
#[derive(Debug, Clone, PartialEq)]
pub struct AssociationRulesOutput {
    /// Mined rules with string-relabeled antecedents and consequents,
    /// in ascending packed `(antecedent, consequent)` label-index order
    /// (deterministic within a call).
    pub rules: Vec<AssociationRuleResult>,
    /// Number of drawers the matrix was built from.
    pub drawer_count: usize,
    /// True if the unique label count exceeded 64 and was capped.
    pub label_overflow: bool,
}
