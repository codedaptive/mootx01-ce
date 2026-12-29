//! Inherent impl of `ConflictRuleRegistry`: construction, lookup and the v0.1
//! registry.

use std::collections::BTreeMap;

use super::{normalize, ConflictCardinality, ConflictRule, ConflictRuleRegistry};

impl ConflictRuleRegistry {
    pub fn new(rules: Vec<ConflictRule>) -> Self {
        let mut map = BTreeMap::new();
        for rule in rules {
            map.insert(normalize::dimension_key(rule.dimension), rule);
        }
        Self { by_dimension: map }
    }

    pub fn rule_for_dimension(&self, dimension: &str) -> Option<&ConflictRule> {
        self.by_dimension.get(&normalize::dimension_key(dimension))
    }

    /// The v0.1 registry (SUBSTRATEML_SPEC §5.27, Registered dimensions).
    pub fn v01() -> Self {
        Self::new(vec![
            ConflictRule {
                rule_id: "dim.person.employer",
                version: 1,
                dimension: "employer",
                cardinality: ConflictCardinality::Single,
                normalize: normalize::employer,
            },
            ConflictRule {
                rule_id: "dim.person.city",
                version: 1,
                dimension: "city",
                cardinality: ConflictCardinality::Single,
                normalize: normalize::city,
            },
            ConflictRule {
                rule_id: "dim.person.role",
                version: 1,
                dimension: "role",
                cardinality: ConflictCardinality::Single,
                normalize: normalize::role,
            },
            ConflictRule {
                rule_id: "dim.person.primary_language",
                version: 1,
                dimension: "primary language",
                cardinality: ConflictCardinality::Single,
                normalize: normalize::primary_language,
            },
            ConflictRule {
                rule_id: "dim.decision.launch_date",
                version: 1,
                dimension: "decision:launch_date",
                cardinality: ConflictCardinality::Single,
                normalize: normalize::launch_date,
            },
            ConflictRule {
                rule_id: "dim.decision.budget_ceiling",
                version: 1,
                dimension: "decision:budget_ceiling",
                cardinality: ConflictCardinality::Single,
                normalize: normalize::budget_ceiling,
            },
        ])
    }
}
