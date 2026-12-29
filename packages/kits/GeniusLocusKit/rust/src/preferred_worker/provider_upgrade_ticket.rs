// preferred_worker/provider_upgrade_ticket.rs — ProviderUpgradeTicket, one owed provider upgrade.

use super::{ProviderUpgradeState, QualifiedWorkerProfile};
use crate::derivations::{DerivationIdentity, WorkKey};
use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub struct ProviderUpgradeTicket {
    pub id:String,pub work_key:WorkKey,pub previous_result_id:String,pub target_profile:QualifiedWorkerProfile,
    pub first_owed_at:i64,pub state:ProviderUpgradeState,
}
impl ProviderUpgradeTicket {
    pub fn new(work_key:WorkKey,previous_result_id:String,target_profile:QualifiedWorkerProfile,first_owed_at:i64)->Result<Self,String> {
        let identity=vec![work_key.digest().map_err(|e|e.to_string())?,target_profile.package_id.clone(),
            target_profile.provider_recipe_id.clone(),target_profile.quality_profile_id.clone(),
            target_profile.contract_version.to_string(),target_profile.language.clone()];
        let bytes=crate::derivations::DerivationIdentity::canonical_data(&identity).map_err(|e|e.to_string())?;
        let id=DerivationIdentity::digest("moot.provider-upgrade.v1",&bytes);
        Ok(Self {id,work_key,previous_result_id,target_profile,first_owed_at,state:ProviderUpgradeState::Pending})
    }
}
