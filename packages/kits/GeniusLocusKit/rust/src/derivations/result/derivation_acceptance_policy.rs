// derivation_acceptance_policy.rs: the receiver's local acceptance policy.

use std::collections::BTreeMap;

/// Rank comes from the receiver's approved local catalog, never from a producer.
#[derive(Clone, Debug)]
pub struct DerivationAcceptancePolicy {
    pub task_id: String,
    pub semantic_recipe_id: String,
    pub catalog_id: String,
    pub target_policy_revision: String,
    pub quality_ranks: BTreeMap<String, i64>,
    /// This device's active fact-extractor recipe (LocusKit's active
    /// `fact_extractor_models` row), or none. Between results of equal rank and
    /// completeness, the one whose `provider_recipe_id` is this recipe is
    /// selected (`DerivationStore::commit`). Local policy: never read from a
    /// producer, never synced.
    pub active_provider_recipe_id: Option<String>,
}

impl DerivationAcceptancePolicy {
    pub fn new(task_id: impl Into<String>, semantic_recipe_id: impl Into<String>, catalog_id: impl Into<String>,
        target_policy_revision: impl Into<String>, quality_ranks: BTreeMap<String, i64>) -> Self {
        Self { task_id: task_id.into(), semantic_recipe_id: semantic_recipe_id.into(), catalog_id: catalog_id.into(),
            target_policy_revision: target_policy_revision.into(), quality_ranks, active_provider_recipe_id: None }
    }
    /// This policy with `recipe_id` as the active recipe (none removes it).
    pub fn with_active_provider_recipe(mut self, recipe_id: Option<String>) -> Self {
        self.active_provider_recipe_id = recipe_id;
        self
    }
}
