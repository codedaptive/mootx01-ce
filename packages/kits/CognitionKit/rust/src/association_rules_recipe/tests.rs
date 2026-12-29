// AssociationRules and AprioriRules recipe tests, one file per subject under
// `tests/`. The shared estate fixtures live in `../support.rs`.

// CK-AR-1, 2, 5: rule mining over an estate, and determinism.
mod rule_mining;
// CK-AR-3, OV: canonical label names and the label cap.
mod labels;
// CK-AR-6: exemplar drawer ids per rule.
mod exemplars;
// CK-AP-1, 2, 3: the AprioriRules recipe.
mod apriori_rules;
