// preferred_worker/qualified_worker_profile.rs — QualifiedWorkerProfile, one trusted task and
// language qualification.

use super::ProviderRegistration;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Trusted task/language qualification catalog entry; never an advertised rank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct QualifiedWorkerProfile {
    pub task_id:String, pub language:String, pub shape_ids:BTreeSet<String>,
    pub package_id:String, pub provider_recipe_id:String, pub contract_version:i64,
    pub quality_profile_id:String, pub rank:i64,
}
impl QualifiedWorkerProfile {
    pub(super) fn approves(&self,r:&ProviderRegistration,language:&str,shapes:&BTreeSet<String>)->bool {
        self.task_id==r.task_id && self.language==language && shapes.is_subset(&self.shape_ids)
            && self.package_id==r.package_id && self.provider_recipe_id==r.provider_recipe_id
            && self.contract_version==r.contract_version && self.quality_profile_id==r.quality_profile_id
    }
}
