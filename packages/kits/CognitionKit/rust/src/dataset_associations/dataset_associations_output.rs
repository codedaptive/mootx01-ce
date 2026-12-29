//! The dataset association-rule output type.

use crate::association_rules_recipe::AssociationRuleResult;

/// Output of the dataset association-rule mining.
#[derive(Debug, Clone, PartialEq)]
pub struct DatasetAssociationsOutput {
    /// Mined rules with "columnName:value" labels, in ascending packed
    /// (antecedent, consequent) label-index order (deterministic within a call).
    pub rules: Vec<AssociationRuleResult>,
    /// Number of rows the matrix was built from.
    pub row_count: usize,
    /// True if the distinct label count exceeded 64 and was capped.
    pub label_overflow: bool,
}
