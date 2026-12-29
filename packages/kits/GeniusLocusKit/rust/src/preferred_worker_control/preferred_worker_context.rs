// preferred_worker_control/preferred_worker_context.rs — PreferredWorkerContext, one task's selection inputs,
// and its status and admission reads.

use super::PreferredWorkerConfiguration;
use crate::derivations::WorkKey;
use crate::local_execution_eligibility::{local_execution_admission, LocalExecutionInputProvider, LocalExecutionRequest};
use crate::preferred_worker::{preferred_producer, DeviceExecutionPreference, FeaturePreference,
    PreferredWorkerDecision, PreferredWorkerStore, WorkerExecution};
use std::collections::BTreeSet;

pub struct PreferredWorkerContext {
    pub configuration:PreferredWorkerConfiguration, pub store:PreferredWorkerStore,
    pub feature:FeaturePreference, pub device:DeviceExecutionPreference,
    pub local_execution_input:Option<LocalExecutionInputProvider>,
}
impl PreferredWorkerContext {
    pub fn status(&self,work:&WorkKey,shapes:&BTreeSet<String>,first_owed_at:i64,now:i64)->Result<PreferredWorkerDecision,String> {
        self.status_with_execution(work,shapes,first_owed_at,now,LocalExecutionRequest::BackgroundBatch)
    }
    pub fn status_with_execution(&self,work:&WorkKey,shapes:&BTreeSet<String>,first_owed_at:i64,now:i64,request:LocalExecutionRequest)->Result<PreferredWorkerDecision,String> {
        let choice=preferred_producer(work,&self.configuration.language,shapes,&self.configuration.authorized_scope_ref,
            &self.configuration.local_device_id,&self.feature,&self.device,&self.store.registrations(&work.task_id)?,
            &self.store.claims(work)?,&self.configuration.catalog,first_owed_at,now,&self.configuration.policy);
        if choice.execution!=WorkerExecution::Local {return Ok(choice)}
        let eligibility=local_execution_admission(self.local_execution_input.as_ref().map(|source|source()),request,self.device.mode);
        if !eligibility.runnable() {return Ok(PreferredWorkerDecision {execution:WorkerExecution::WaitingResource,reason:eligibility.reason,reconsider_at:None,..choice})}
        Ok(choice)
    }
    /// Existing QueueKit leases retain local exclusion. Eventual claims reduce
    /// duplicates, without asserting distributed exactly-once execution.
    pub fn admit(&self,work:&WorkKey,shapes:&BTreeSet<String>,first_owed_at:i64,now:i64,active:Option<(&str,&str)>)->Result<PreferredWorkerDecision,String> {
        self.admit_with_execution(work,shapes,first_owed_at,now,active,LocalExecutionRequest::BackgroundBatch)
    }
    pub fn admit_with_execution(&self,work:&WorkKey,shapes:&BTreeSet<String>,first_owed_at:i64,now:i64,active:Option<(&str,&str)>,request:LocalExecutionRequest)->Result<PreferredWorkerDecision,String> {
        let choice=self.status_with_execution(work,shapes,first_owed_at,now,request)?;
        if choice.execution==WorkerExecution::Local {
            if let Some((package,recipe))=active {
                if !self.store.registrations(&work.task_id)?.iter().any(|r|Some(r.id.as_str())==choice.registration_id.as_deref() && r.package_id==package && r.provider_recipe_id==recipe) {
                    return Ok(PreferredWorkerDecision {execution:WorkerExecution::Unavailable,reason:"activeProviderMismatch",..choice});
                }
            }
        }
        if choice.execution==WorkerExecution::Local && self.store.claim(work,&choice,
            &self.configuration.local_device_id,now,&self.configuration.policy)?.is_none() {
            return Ok(PreferredWorkerDecision {execution:WorkerExecution::Deferred,selected_device_id:None,
                registration_id:None,reason:"claimChanged",reconsider_at:Some(now.saturating_add(self.configuration.policy.claim_duration_millis))});
        }
        Ok(choice)
    }
}
