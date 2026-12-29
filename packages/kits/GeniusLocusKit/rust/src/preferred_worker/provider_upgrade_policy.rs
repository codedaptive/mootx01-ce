// preferred_worker/provider_upgrade_policy.rs — ProviderUpgradePolicy, the bounded upgrade selection.

use super::ProviderUpgradeMode;
use crate::derivations::WorkKey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub struct ProviderUpgradePolicy {
    pub mode: ProviderUpgradeMode, pub work_keys: Vec<WorkKey>, pub maximum_sources_per_batch: usize,
}
impl Default for ProviderUpgradePolicy {
    fn default()->Self {Self {mode:ProviderUpgradeMode::Disabled,work_keys:vec![],maximum_sources_per_batch:1}}
}
impl ProviderUpgradePolicy {
    pub fn validate(&self,task_id:&str,estate_id:&str)->Result<(),String> {
        if !(1..=32).contains(&self.maximum_sources_per_batch) || self.work_keys.len()>128
            || (self.mode==ProviderUpgradeMode::SelectedSources && self.work_keys.is_empty()) {return Err("invalid bounded provider upgrade policy".into())}
        let mut identities=BTreeSet::new();
        for work in &self.work_keys {
            if work.task_id!=task_id || work.source_revision.estate_id!=estate_id
                || work.source_revision.source_id.is_empty() || work.source_revision.content_digest.is_empty()
                || work.semantic_recipe_id.is_empty() || work.catalog_id.is_empty() || work.target_policy_revision.is_empty()
                || !identities.insert(work.digest().map_err(|e|e.to_string())?) {return Err("invalid bounded provider upgrade policy".into())}
        } Ok(())
    }
}
