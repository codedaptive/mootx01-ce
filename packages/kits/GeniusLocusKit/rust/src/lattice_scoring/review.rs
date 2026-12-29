// lattice_scoring/review.rs — EstateCoordinator::review_lattice_scores, the current-source
// review of accepted filing scores.

use super::derivation_checks::{artifact_valid, policy_for_derivation};
use super::LatticeSuggestion;
use crate::{EstateCoordinator, EstateHandle};
use crate::derivations::{DerivationDisposition, DerivationOutcome, DerivationSourceSnapshot, DerivationStore};
use crate::lattice_suggestion_adapter::{LatticeScorePolicy, LatticeSuggestionAdapter as A};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScoreResult};

impl EstateCoordinator {
    pub fn review_lattice_scores(&self, handle: &EstateHandle, source_ids: &[String],
        catalog: &LatticeLabelCatalog, policy: &LatticeScorePolicy) -> Result<Vec<LatticeSuggestion>, String> {
        if catalog.catalog_id != policy.catalog_id { return Err("invalid filing policy".into()); }
        let storage = self.inventory_snapshot_storage(handle).map_err(|e|e.to_string())?;
        let estate = self.estate_for(handle).map_err(|e|e.to_string())?;
        let derivations = DerivationStore::new(storage);
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let mut suggestions = Vec::new();
        let ids: Vec<_> = source_ids.iter().map(String::as_str).collect();
        for source in estate.get_drawers(&ids).map_err(|e|e.to_string())? {
            if !A::eligible(source.adjective_bitmap, source.tombstoned_at.is_some()) { continue; }
            let revision = A::source_revision(&estate_id, &source);
            let work = A::work_key(revision.clone(), policy);
            let Some(accepted) = derivations.accepted(&work).map_err(|e|e.to_string())? else { continue; };
            if accepted.outcome != DerivationOutcome::CompleteWithResults { continue; }
            let snapshot = DerivationSourceSnapshot::new(revision.clone(), &source.content, true, true);
            let prepared = derivations.prepare(&accepted.result_id, Some(&snapshot),
                &policy_for_derivation(policy), Some(&|result, artifacts, source| {
                    Ok(artifact_valid(result, artifacts, source, catalog, policy))
                })).map_err(|e|e.to_string())?;
            if prepared.disposition != DerivationDisposition::Ready { continue; }
            let Some(bytes) = prepared.prepared.as_ref()
                .and_then(|prepared| prepared.artifacts().get(A::ARTIFACT_ID)) else { continue; };
            let Ok(score) = crate::derivations::received_json::from_slice::<LatticeScoreResult>(bytes) else { continue; };
            let Some(best) = score.scores.first() else { continue; };
            suggestions.push(LatticeSuggestion { result_id: accepted.result_id,
                source_id: source.id, source_revision_digest: revision.digest().map_err(|e|e.to_string())?,
                work_key_digest: work.digest().map_err(|e|e.to_string())?,
                current_code: source.udc_code, suggested_code: best.code.clone(),
                raw_score: best.raw_score, package_id: score.package_id,
                catalog_id: score.catalog_id, policy_profile_id: score.policy_profile_id });
        }
        Ok(suggestions)
    }
}
