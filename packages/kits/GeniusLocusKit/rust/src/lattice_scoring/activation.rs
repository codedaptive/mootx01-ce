// lattice_scoring/activation.rs — the EstateCoordinator scorer activation and the review and
// apply verbs over the active scorer.

use super::{LatticeApplyDisposition, LatticeApplyRequest, LatticeApplyResult, LatticeScorerActivation,
    LatticeSuggestion, LatticeVerbError};
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    pub fn activate_lattice_scorer(&mut self, handle: &EstateHandle,
        activation: LatticeScorerActivation) -> Result<(), String> {
        self.estate_for(handle).map_err(|_| "estate not open".to_string())?;
        if activation.catalog.catalog_id != activation.policy.catalog_id
            || !activation.policy.quality_ranks.contains_key(activation.scorer.policy_profile_id())
            || !activation.policy.minimum_score_by_profile.get(activation.scorer.policy_profile_id())
                .is_some_and(|value| value.is_finite() && (0.0..=1.0).contains(value))
            || activation.scorer.label_limit() == 0 { return Err("invalid filing policy".into()); }
        // The scorer's package id is every filing envelope's `packageId`.
        crate::derivations::require_ascii_setting(activation.scorer.package_id(), "packageId").map_err(|e|e.to_string())?;
        // Its recipe and profile ids are every filing envelope's
        // `providerRecipeId` and `qualityProfileId`.
        crate::derivations::require_ascii_setting(activation.scorer.provider_recipe_id(), "providerRecipeId").map_err(|e|e.to_string())?;
        crate::derivations::require_ascii_setting(activation.scorer.policy_profile_id(), "policyProfileId").map_err(|e|e.to_string())?;
        // The policy's catalog id and revision are every filing work key's
        // `catalogId` and `targetPolicyRevision`.
        crate::derivations::require_ascii_setting(&activation.policy.catalog_id, "catalogId").map_err(|e|e.to_string())?;
        crate::derivations::require_ascii_setting(&activation.policy.policy_revision, "policyRevision").map_err(|e|e.to_string())?;
        self.lattice_scorers.insert(*handle, activation);
        Ok(())
    }
    pub fn review_active_lattice_scores(&self, handle: &EstateHandle,
        source_ids: &[String]) -> Result<Vec<LatticeSuggestion>, LatticeVerbError> {
        self.estate_for(handle)
            .map_err(|_| LatticeVerbError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let Some(activation) = self.lattice_scorers.get(handle) else { return Ok(Vec::new()); };
        self.review_lattice_scores(handle, source_ids, &activation.catalog, &activation.policy)
            .map_err(|reason| LatticeVerbError::Underlying { reason })
    }
    pub fn apply_active_lattice_scores(&self, handle: &EstateHandle,
        requests: &[LatticeApplyRequest], actor_id: &str, now_millis: i64)
        -> Result<Vec<LatticeApplyResult>, LatticeVerbError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.estate_for(handle)
            .map_err(|_| LatticeVerbError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let Some(activation) = self.lattice_scorers.get(handle) else {
            return Ok(requests.iter().map(|request|LatticeApplyResult {
                request:request.clone(), disposition:LatticeApplyDisposition::Refused }).collect());
        };
        // Checked here, ahead of apply_lattice_scores, so the blank-actor case is typed rather
        // than read back out of that verb's String error. Swift trims whitespacesAndNewlines;
        // `trim` drops Unicode whitespace.
        if actor_id.trim().is_empty() { return Err(LatticeVerbError::InvalidPolicy); }
        self.apply_lattice_scores(handle, requests, &activation.catalog,
            &activation.policy, actor_id, now_millis)
            .map_err(|reason| LatticeVerbError::Underlying { reason })
    }
}
