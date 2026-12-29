// preferred_worker_control/local_execution.rs — the EstateCoordinator local-execution controls: the
// input provider, the eligibility read and the local worker choices.

use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};
use crate::local_execution_eligibility::{local_execution_admission, DutyEligibility, LocalExecutionInputProvider,
    LocalExecutionReport, LocalExecutionRequest};
use crate::preferred_worker::{DeviceExecutionMode, QualifiedWorkerProfile};
use std::collections::BTreeSet;

impl EstateCoordinator {
    pub fn set_local_execution_input_provider(&mut self,handle:&EstateHandle,provider:Option<LocalExecutionInputProvider>)->Result<(),String> {
        self.estate_for_verb(handle).map_err(|e|e.to_string())?;
        if let Some(provider)=provider {self.local_execution_input_providers.insert(*handle,provider);}
        else {self.local_execution_input_providers.remove(handle);} Ok(())
    }
    /// Whether `task_id` may run locally now; a stale handle fails with
    /// `EstateNotOpen` from the task gate's registry lookup.
    pub fn local_execution_eligibility(&self,handle:&EstateHandle,task_id:&str,request:LocalExecutionRequest)->Result<LocalExecutionReport,GeniusLocusKitError> {
        if !self.task_permitted(handle,task_id)? {return Ok(LocalExecutionReport {eligibility:DutyEligibility::Disabled,reason:"featureDisabled",maximum_sources:0})}
        let context=self.preferred_worker_context(handle,task_id).map_err(|reason|GeniusLocusKitError::UnderlyingEstateFailure {reason})?;
        Ok(local_execution_admission(self.local_execution_input_providers.get(handle).map(|source|source()),request,
            context.map(|c|c.device.mode).unwrap_or(DeviceExecutionMode::Auto)))
    }
    pub fn local_worker_choices(&self,handle:&EstateHandle,task_id:&str)->Result<Vec<QualifiedWorkerProfile>,String> {
        let Some(config)=self.preferred_worker_configurations.get(handle) else {return Ok(vec![])};
        let context=self.preferred_worker_context(handle,task_id)?;
        if config.resource_class>context.map(|c|c.device.local_budget).unwrap_or(config.resource_class) {return Ok(vec![])}
        let (package,recipe,quality,shapes):(String,String,Option<String>,BTreeSet<String>)=if task_id=="fact-extraction" {
            let (Some(extractor),Some(recipe))=(self.fact_extractors.get(handle),self.fact_extractor_recipe_ids.get(handle)) else {return Ok(vec![])};
            (format!("{}@{}",extractor.spec().model_id,extractor.spec().model_version),recipe.clone(),None,
                if extractor.as_shaped().is_some() {fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_string()).collect()}
                else {["legacy.extract_all".into()].into()})
        } else if task_id=="lattice-score" {
            let Some(active)=self.lattice_scorers.get(handle) else {return Ok(vec![])};
            if !active.scorer.supported_languages().contains(&config.language) {return Ok(vec![])}
            (active.scorer.package_id().into(),active.scorer.provider_recipe_id().into(),Some(active.scorer.policy_profile_id().into()),["fdc.filing".into()].into())
        } else {return Ok(vec![])};
        let mut choices:Vec<_>=config.catalog.iter().filter(|p|p.contract_version>0 && !p.quality_profile_id.is_empty() && p.task_id==task_id && p.language==config.language
            && p.package_id==package && p.provider_recipe_id==recipe && shapes.is_subset(&p.shape_ids)
            && quality.as_ref().map_or(true,|q|q==&p.quality_profile_id)).cloned().collect();
        choices.sort_by(|a,b|b.rank.cmp(&a.rank).then_with(||a.quality_profile_id.cmp(&b.quality_profile_id)));Ok(choices)
    }
}
