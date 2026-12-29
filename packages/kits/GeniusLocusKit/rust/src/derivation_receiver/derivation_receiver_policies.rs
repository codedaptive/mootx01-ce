//! `DerivationReceiverPolicies`: the policies a receiver accepts results under.

use crate::derivations::{DerivationAcceptancePolicy, DerivationOutcome, DerivationResult};
use super::LatticeReceiverProfile;

#[derive(Clone, Default)]
pub struct DerivationReceiverPolicies {
    pub accepted: Vec<DerivationAcceptancePolicy>, pub lattice: Vec<LatticeReceiverProfile>,
    pub trusted_profiles: Option<Vec<crate::preferred_worker::QualifiedWorkerProfile>>,
    pub language: Option<String>,
}
impl DerivationReceiverPolicies {
    pub fn new(accepted: Vec<DerivationAcceptancePolicy>, lattice: Vec<LatticeReceiverProfile>) -> Self {
        Self { accepted, lattice, trusted_profiles:None, language:None }
    }
    pub(super) fn policy(&self, result: &DerivationResult) -> Option<DerivationAcceptancePolicy> {
        let work = &result.work_key;
        if let Some(profiles)=&self.trusted_profiles {
            if !profiles.iter().any(|p|p.task_id==work.task_id && Some(p.language.as_str())==self.language.as_deref()
                && p.package_id==result.package_id && p.provider_recipe_id==result.provider_recipe_id
                && p.quality_profile_id==result.quality_profile_id && p.contract_version==1
                && result.artifact_refs.iter().all(|r|r.contract_version==p.contract_version)
                && result.coverage.requested_shape_ids.iter().all(|id|p.shape_ids.contains(id))) {return None;}
        }
        self.accepted.iter().find_map(|p| {
            if p.task_id != work.task_id || p.semantic_recipe_id != work.semantic_recipe_id
                || p.catalog_id != work.catalog_id || !p.quality_ranks.contains_key(&result.quality_profile_id) {return None;}
            let scoped = work.task_id == "fact-qualification" && result.coverage.reason.as_deref()
                .is_some_and(|reason| reason.starts_with("qualification-scope-v1:") || reason.starts_with("template-selection-v1:"));
            // A chunk must never occupy the base whole-source decision key.
            if !scoped && p.target_policy_revision == work.target_policy_revision {return Some(p.clone());}
            if work.task_id == "fact-qualification" && result.outcome == DerivationOutcome::FilteredNegative
                && result.coverage.scoped_qualification_policy_revision(&p.target_policy_revision).as_deref()
                    == Some(work.target_policy_revision.as_str()) {
                let mut scoped=p.clone();scoped.target_policy_revision=work.target_policy_revision.clone();return Some(scoped);
            }
            if work.task_id == "fact-qualification" && result.outcome == DerivationOutcome::CompleteEmpty
                && result.coverage.template_selection_policy_revision(&p.target_policy_revision).as_deref()==Some(work.target_policy_revision.as_str()) {
                let mut selected=p.clone();selected.target_policy_revision=work.target_policy_revision.clone();return Some(selected);
            }
            None
        })
    }
}
