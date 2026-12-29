//! Receiver configuration comes from the local deployment catalog, never
//! from synced provider registrations. Loading this file never opens weights.
use crate::derivation_receiver::{DerivationReceiverPolicies,LatticeReceiverProfile};
use crate::derivations::{DerivationAcceptancePolicy,FactDerivationAdapter};
use crate::lattice_suggestion_adapter::{LatticeScorePolicy,LatticeSuggestionAdapter};
use crate::preferred_worker::QualifiedWorkerProfile;
use fact_extraction_kit::FactShapeCatalog;
use serde::Deserialize;
use std::{collections::BTreeMap,path::Path};

mod derivation_receiver_contract;

pub use derivation_receiver_contract::DerivationReceiverContract;

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct LocalFile {
    language:String, catalog:Vec<QualifiedWorkerProfile>,
    #[serde(default)] receiver_contracts:Vec<DerivationReceiverContract>,
    #[serde(default)] allow_baseline_receiver_profiles:bool,
}
pub struct DerivationReceiverConfiguration {pub policies:DerivationReceiverPolicies}
impl DerivationReceiverConfiguration {
    pub fn load(directory:&Path)->Result<Option<Self>,String> {
        let bytes=match std::fs::read(directory.join("qualified-workers.json")) {
            Ok(bytes)=>bytes,
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),
            Err(e)=>return Err(e.to_string()),
        };
        Self::from_json(&bytes).map(Some)
    }
    pub fn from_json(bytes:&[u8])->Result<Self,String> {
        let file:LocalFile=serde_json::from_slice(bytes).map_err(|e|e.to_string())?;
        if file.language.is_empty(){return Err("missing receiver language".into());}
        let trusted:Vec<_>=file.catalog.into_iter().filter(|p|p.language==file.language
            && p.contract_version==1 && !p.package_id.is_empty() && !p.provider_recipe_id.is_empty()
            && !p.quality_profile_id.is_empty() && !p.shape_ids.is_empty()
            && (p.rank>0 || (p.rank==0 && file.allow_baseline_receiver_profiles))).collect();
        let mut accepted=Vec::new();let mut lattice=Vec::new();
        for profile in trusted.iter().filter(|p|p.task_id==FactDerivationAdapter::TASK_ID) {
            let rank=trusted.iter().filter(|p|p.task_id==profile.task_id && p.quality_profile_id==profile.quality_profile_id)
                .map(|p|p.rank).min().unwrap();
            accepted.push(DerivationAcceptancePolicy::new(&profile.task_id,FactDerivationAdapter::SEMANTIC_RECIPE_ID,
                FactDerivationAdapter::CATALOG_ID,FactDerivationAdapter::TARGET_POLICY_REVISION,
                BTreeMap::from([(profile.quality_profile_id.clone(),rank)])));
            accepted.push(DerivationAcceptancePolicy::new(&profile.task_id,FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID,
                FactShapeCatalog::CATALOG_ID,FactDerivationAdapter::typed_target_policy_revision(),
                BTreeMap::from([(profile.quality_profile_id.clone(),rank)])));
        }
        for contract in file.receiver_contracts {
            if contract.target_policy_revision.is_empty(){return Err("missing receiver policy revision".into());}
            let Some(rank)=trusted.iter().filter(|p|p.task_id==contract.task_id && p.quality_profile_id==contract.quality_profile_id)
                .map(|p|p.rank).min() else {continue};
            if contract.task_id=="fact-qualification" {
                if contract.semantic_recipe_id!="shape-classifier-v1" || contract.catalog_id!=FactShapeCatalog::CATALOG_ID {
                    return Err("unknown qualification contract".into());
                }
            } else if contract.task_id==LatticeSuggestionAdapter::TASK_ID {
                if contract.semantic_recipe_id!=LatticeSuggestionAdapter::SEMANTIC_RECIPE_ID {
                    return Err("unknown filing contract".into());
                }
                let catalog=lattice_lib::lattice_scoring::label_set(contract.lattice_depth.unwrap_or(1),&file.language)
                    .ok_or("invalid filing catalog")?;
                let threshold=contract.minimum_score.ok_or("missing filing threshold")?;
                if catalog.catalog_id!=contract.catalog_id || !threshold.is_finite() || !(0.0..=1.0).contains(&threshold) {
                    return Err("invalid filing receiver contract".into());
                }
                lattice.push(LatticeReceiverProfile {catalog,policy:LatticeScorePolicy {
                    catalog_id:contract.catalog_id.clone(),policy_revision:contract.target_policy_revision.clone(),
                    quality_ranks:BTreeMap::from([(contract.quality_profile_id.clone(),rank)]),
                    minimum_score_by_profile:BTreeMap::from([(contract.quality_profile_id.clone(),threshold)]),
                }});
            } else {return Err("unsupported explicit receiver task".into());}
            accepted.push(DerivationAcceptancePolicy::new(contract.task_id,contract.semantic_recipe_id,
                contract.catalog_id,contract.target_policy_revision,BTreeMap::from([(contract.quality_profile_id,rank)])));
        }
        let mut policies=DerivationReceiverPolicies::new(accepted,lattice);
        policies.trusted_profiles=Some(trusted);policies.language=Some(file.language);
        Ok(Self {policies})
    }
}
