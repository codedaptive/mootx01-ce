// preferred_worker_control/provider_registration.rs — the EstateCoordinator provider registrations: the
// lattice and fact refreshes and the store write.

use crate::{coordinator::EstateCoordinator, handle::EstateHandle};
use crate::preferred_worker::{PreferredWorkerStore, ProviderRegistration, WorkerReadiness};

impl EstateCoordinator {
    pub fn refresh_lattice_provider_registration(&self,handle:&EstateHandle,scorer:&dyn lattice_lib::lattice_scoring::LatticeScorer,now:i64)->Result<(),String> {
        let Some(config)=self.preferred_worker_configurations.get(handle) else {return Ok(())};
        for profile in config.catalog.iter().filter(|p|p.task_id=="lattice-score" && p.package_id==scorer.package_id()
            && p.provider_recipe_id==scorer.provider_recipe_id() && p.quality_profile_id==scorer.policy_profile_id()
            && p.language==config.language && scorer.supported_languages().contains(&config.language)) {
            let digest=crate::derivations::DerivationIdentity::digest("moot.provider-registration.v1",
                format!("{}|{}|{}|{}",config.local_device_id,profile.task_id,scorer.package_id(),scorer.provider_recipe_id()).as_bytes());
            self.register_provider(handle,&ProviderRegistration {
                id:crate::derivations::DerivationIdentity::result_id(&digest).map_err(|e|e.to_string())?,
                device_id:config.local_device_id.clone(),task_id:profile.task_id.clone(),package_id:scorer.package_id().into(),
                provider_recipe_id:scorer.provider_recipe_id().into(),contract_version:profile.contract_version,
                quality_profile_id:profile.quality_profile_id.clone(),language_set:vec![config.language.clone()],
                shape_ids:profile.shape_ids.iter().cloned().collect(),authorized_scope_ref:config.authorized_scope_ref.clone(),
                resource_class:config.resource_class,readiness:WorkerReadiness::LazyReady,issued_at:now,
                expires_at:now.saturating_add(config.policy.registration_max_age_millis),
                record_revision:queuekit::HLC {physical_time:now,logical_count:0,node_id:0}},now)?;
        } Ok(())
    }

    pub fn refresh_fact_provider_registration(&self,handle:&EstateHandle,now:i64)->Result<(),String> {
        let Some(config)=self.preferred_worker_configurations.get(handle) else {return Ok(())};
        let Some(extractor)=self.fact_extractors.get(handle) else {return Ok(())};
        let Some(recipe)=self.fact_extractor_recipe_ids.get(handle) else {return Ok(())};
        let package=format!("{}@{}",extractor.spec().model_id,extractor.spec().model_version);
        for profile in config.catalog.iter().filter(|p|p.task_id=="fact-extraction" && p.package_id==package
            && p.provider_recipe_id==*recipe && p.language==config.language) {
            let digest=crate::derivations::DerivationIdentity::digest("moot.provider-registration.v1",
                format!("{}|{}|{}|{}",config.local_device_id,profile.task_id,package,recipe).as_bytes());
            let id=crate::derivations::DerivationIdentity::result_id(&digest).map_err(|e|e.to_string())?;
            self.register_provider(handle,&ProviderRegistration {id,device_id:config.local_device_id.clone(),
                task_id:profile.task_id.clone(),package_id:package.clone(),provider_recipe_id:recipe.clone(),
                contract_version:profile.contract_version,quality_profile_id:profile.quality_profile_id.clone(),
                language_set:vec![config.language.clone()],shape_ids:profile.shape_ids.iter().cloned().collect(),
                authorized_scope_ref:config.authorized_scope_ref.clone(),resource_class:config.resource_class,
                readiness:WorkerReadiness::LazyReady,issued_at:now,expires_at:now.saturating_add(config.policy.registration_max_age_millis),
                record_revision:queuekit::HLC {physical_time:now,logical_count:0,node_id:0}},now)?;
        } Ok(())
    }
    pub fn register_provider(&self,handle:&EstateHandle,registration:&ProviderRegistration,now:i64)->Result<(),String> {
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let storage=self.storages.get(handle).cloned().ok_or("estate not open")?;
        let policy=self.preferred_worker_configurations.get(handle).map(|config|config.policy.clone()).unwrap_or_default();
        PreferredWorkerStore::new(storage).register(registration,now,&policy)
    }
}
