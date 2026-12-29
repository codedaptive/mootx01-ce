// preferred_worker_control/provider_upgrades.rs — the EstateCoordinator bounded provider-upgrade batch,
// count, context and finish.

use super::{PreferredWorkerContext, ProviderUpgradeStore};
use crate::{coordinator::EstateCoordinator, handle::EstateHandle};
use crate::derivations::WorkKey;
use crate::preferred_worker::{provider_upgrade_target, ProviderUpgradeMode, ProviderUpgradeState, ProviderUpgradeTicket};

// prepare_provider_upgrade_batch, provider_upgrade_owed_count and finish_provider_upgrade fail
// first with "estate not open" on a stale handle (closed or never opened), the literal the
// receiver verbs use, and mount no queue.
impl EstateCoordinator {
    pub fn prepare_provider_upgrade_batch(&self,handle:&EstateHandle,task_id:&str,limit:usize,now:i64)->Result<Vec<ProviderUpgradeTicket>,String> {
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let feature=self.feature_preference(handle,task_id)?;
        feature.upgrade_policy.validate(task_id,&uuid::Uuid::from_bytes(handle.estate_uuid).to_string())?;
        if !feature.enabled || feature.upgrade_policy.mode!=ProviderUpgradeMode::SelectedSources {return Ok(vec![])}
        let Some(config)=self.preferred_worker_configurations.get(handle) else {return Ok(vec![])};
        let storage=self.storages.get(handle).cloned().ok_or("estate not open")?;
        let queue=ProviderUpgradeStore::new(self.fact_checkpoints(handle).map_err(|e|e.to_string())?);
        let derivations=crate::derivations::DerivationStore::new(storage);
        let mut tickets=vec![];
        for work in queue.slice(&feature.upgrade_policy,task_id,limit,now)? {
            if !self.provider_upgrade_source_is_current(handle,&work)? {continue}
            let Some(accepted)=derivations.accepted(&work).map_err(|e|e.to_string())? else {continue};
            let Some(target)=provider_upgrade_target(&accepted,config,&feature) else {continue};
            let desired=ProviderUpgradeTicket::new(work,accepted.result_id,target,now)?;
            let ticket=queue.enqueue(&desired,now)?;
            if ticket.state==ProviderUpgradeState::Pending {tickets.push(ticket)}
        }Ok(tickets)
    }
    pub fn provider_upgrade_owed_count(&self,handle:&EstateHandle,task_id:&str)->Result<usize,String> {
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let feature=self.feature_preference(handle,task_id)?;
        feature.upgrade_policy.validate(task_id,&uuid::Uuid::from_bytes(handle.estate_uuid).to_string())?;
        if !feature.enabled || feature.upgrade_policy.mode!=ProviderUpgradeMode::SelectedSources {return Ok(0)}
        let Some(config)=self.preferred_worker_configurations.get(handle) else {return Ok(0)};
        let storage=self.storages.get(handle).cloned().ok_or("estate not open")?;
        let queue=ProviderUpgradeStore::new(self.fact_checkpoints(handle).map_err(|e|e.to_string())?);
        let derivations=crate::derivations::DerivationStore::new(storage);let mut count=0;
        for work in &feature.upgrade_policy.work_keys {
            if !self.provider_upgrade_source_is_current(handle,work)? {continue}
            let Some(accepted)=derivations.accepted(work).map_err(|e|e.to_string())? else {continue};
            let Some(target)=provider_upgrade_target(&accepted,config,&feature) else {continue};
            let desired=ProviderUpgradeTicket::new(work.clone(),accepted.result_id,target,0)?;
            if queue.ticket(&desired.id)?.map_or(true,|t|t.state==ProviderUpgradeState::Pending) {count+=1}
        }Ok(count)
    }
    pub fn provider_upgrade_context(&self,handle:&EstateHandle,ticket:&ProviderUpgradeTicket)->Result<Option<PreferredWorkerContext>,String> {
        let feature=self.feature_preference(handle,&ticket.work_key.task_id)?;
        if !feature.enabled || feature.upgrade_policy.mode!=ProviderUpgradeMode::SelectedSources
            || !feature.upgrade_policy.work_keys.contains(&ticket.work_key) || !self.provider_upgrade_source_is_current(handle,&ticket.work_key)? {return Ok(None)}
        let Some(mut context)=self.preferred_worker_context(handle,&ticket.work_key.task_id)? else {return Ok(None)};
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let storage=self.storages.get(handle).cloned().ok_or("estate not open")?;
        let Some(accepted)=crate::derivations::DerivationStore::new(storage).accepted(&ticket.work_key).map_err(|e|e.to_string())? else {return Ok(None)};
        let Some(target)=provider_upgrade_target(&accepted,&context.configuration,&feature) else {return Ok(None)};
        if target!=ticket.target_profile {return Ok(None)}
        let queue=ProviderUpgradeStore::new(self.fact_checkpoints(handle).map_err(|e|e.to_string())?);
        if queue.ticket(&ticket.id)?.map_or(true,|t|t.state!=ProviderUpgradeState::Pending) {return Ok(None)}
        context.configuration.catalog=vec![target.clone()];context.feature.desired_quality_profile=Some(target.quality_profile_id);
        Ok(Some(context))
    }
    pub fn finish_provider_upgrade(&self,handle:&EstateHandle,ticket:&ProviderUpgradeTicket,state:ProviderUpgradeState,now:i64)->Result<(),String> {
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        if state==ProviderUpgradeState::Accepted {
            let storage=self.storages.get(handle).cloned().ok_or("estate not open")?;
            let accepted=crate::derivations::DerivationStore::new(storage).accepted(&ticket.work_key).map_err(|e|e.to_string())?
                .ok_or("upgrade replacement has not been accepted")?;
            if accepted.package_id!=ticket.target_profile.package_id || accepted.provider_recipe_id!=ticket.target_profile.provider_recipe_id
                || accepted.quality_profile_id!=ticket.target_profile.quality_profile_id {return Err("upgrade replacement has not been accepted".into())}
        }
        ProviderUpgradeStore::new(self.fact_checkpoints(handle).map_err(|e|e.to_string())?).finish(&ticket.id,state,now)
    }
    pub fn provider_upgrade_source_is_current(&self,handle:&EstateHandle,work:&WorkKey)->Result<bool,String> {
        let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        if work.source_revision.estate_id!=estate_id {return Ok(false)}
        let estate=self.estate_for_verb(handle).map_err(|e|e.to_string())?;
        let sources=estate.get_drawers(&[work.source_revision.source_id.as_str()]).map_err(|e|e.to_string())?;
        // Every upgrade task first requires a fact-extraction source (live;
        // active cluster or superseded), then its own revision check.
        let Some(source)=sources.first().filter(|source|source.is_fact_extraction_source()) else {return Ok(false)};
        if work.task_id=="lattice-score" {
            return Ok(crate::lattice_suggestion_adapter::LatticeSuggestionAdapter::eligible(source.adjective_bitmap,source.tombstoned_at.is_some())
                && crate::lattice_suggestion_adapter::LatticeSuggestionAdapter::source_revision(&estate_id,source)==work.source_revision);
        }
        // A fact-extraction selection is current only as one of the two keys
        // this build files for the source now (the legacy or the typed key):
        // a key for edited content, or under a typed revision this build does
        // not file, names work no producer here can redo.
        if work.task_id==crate::derivations::FactDerivationAdapter::TASK_ID {
            return Ok(*work==crate::derivations::FactDerivationAdapter::work_key(&estate_id,source)
                || *work==crate::derivations::FactDerivationAdapter::typed_work_key(&estate_id,source));
        }
        Ok(crate::derivations::FactDerivationAdapter::source_revision(&estate_id,source)==work.source_revision)
    }
}
