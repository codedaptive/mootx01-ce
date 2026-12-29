/// One relabeled mined pairwise rule, with the five standard metrics.
/// `antecedent` and `consequent` are the original string labels
/// (e.g. "room:study", "kind:prose"), not the raw packed Item indices.
#[derive(Debug, Clone, PartialEq)]
pub struct AssociationRuleResult {
    /// The antecedent label string (e.g. "room:study").
    pub antecedent: String,
    /// The consequent label string (e.g. "kind:prose").
    pub consequent: String,
    pub support: f64,
    pub confidence: f64,
    pub lift: f64,
    pub conviction: f64,
    pub leverage: f64,
    /// Drawer ids of up to `ASSOCIATION_EXEMPLAR_CAP` memories satisfying
    /// BOTH sides of the rule, in the recall frame's deterministic order.
    /// Follow-up addresses, not the full support set. Empty for
    /// dataset-mode rules (rows are not drawers).
    pub exemplar_drawer_ids: Vec<String>,
}
