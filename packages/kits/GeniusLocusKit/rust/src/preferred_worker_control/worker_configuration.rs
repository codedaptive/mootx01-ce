// preferred_worker_control/worker_configuration.rs — the EstateCoordinator worker configuration, context
// and producer status.

use super::{PreferredWorkerConfiguration, PreferredWorkerContext};
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};
use crate::derivations::WorkKey;
use crate::estate_preference_table::EstateSettingKeys;
use crate::preferred_worker::{DeviceExecutionPreference, PreferredWorkerDecision, PreferredWorkerStore, WorkerExecution};
use std::collections::BTreeSet;

impl EstateCoordinator {
    pub(crate) fn worker_first_owed_at(&self,work:&WorkKey,checkpoints:&queuekit::QueueCheckpointStore,now:i64)->Result<i64,String> {
        let id=queuekit::JobId(work.digest().map_err(|e|e.to_string())?[..32].into());
        let stream=queuekit::StreamId("lattice-worker-wait".into());
        if let Some(previous)=checkpoints.read(&id,&stream).map_err(|e|e.to_string())? {
            return serde_json::from_slice(&previous).map_err(|e|e.to_string());
        }
        if checkpoints.compare_and_swap(&id,&stream,None,&serde_json::to_vec(&now).map_err(|e|e.to_string())?,
            queuekit::HLC {physical_time:now,logical_count:0,node_id:0}).map_err(|e|e.to_string())? {return Ok(now)}
        let previous=checkpoints.read(&id,&stream).map_err(|e|e.to_string())?.ok_or("worker wait checkpoint changed")?;
        serde_json::from_slice(&previous).map_err(|e|e.to_string())
    }
    pub fn clear_preferred_worker_configuration(&mut self,handle:&EstateHandle) {self.preferred_worker_configurations.remove(handle);}
    pub fn configure_preferred_worker(&mut self,handle:&EstateHandle,configuration:PreferredWorkerConfiguration)->Result<(),String> {
        self.estate_for_verb(handle).map_err(|e|e.to_string())?;
        if configuration.local_device_id.is_empty() || configuration.authorized_scope_ref.is_empty() || !configuration.policy.is_valid() {return Err("empty worker identity or scope".into());}
        // The device id is every envelope's `producerDeviceId`.
        crate::derivations::require_ascii_setting(&configuration.local_device_id,"localDeviceId").map_err(|e|e.to_string())?;
        self.preferred_worker_configurations.insert(*handle,configuration);
        self.duty_batch_ran(handle,crate::brain::duty_queue::DutyKind::FactExtraction);
        self.duty_batch_ran(handle,crate::brain::duty_queue::DutyKind::LatticeScore); Ok(())
    }
    pub fn preferred_worker_context(&self,handle:&EstateHandle,task_id:&str)->Result<Option<PreferredWorkerContext>,String> {
        let Some(configuration)=self.preferred_worker_configurations.get(handle).cloned() else {return Ok(None)};
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let storage=self.storages.get(handle).cloned().ok_or("estate not open")?;
        let over=self.worker_preference_table(handle)?
            .setting(&format!("{}{}.{task_id}",EstateSettingKeys::DEVICE_EXECUTION_PREFIX,configuration.local_device_id)).map_err(|e|e.to_string())?;
        let feature=self.feature_preference(handle,task_id)?;
        let device=over.map(|s|serde_json::from_str(&s)).transpose().map_err(|e|e.to_string())?.unwrap_or_else(||DeviceExecutionPreference::automatic(&configuration.local_device_id,task_id,configuration.resource_class));
        Ok(Some(PreferredWorkerContext {configuration,store:PreferredWorkerStore::new(storage),feature,device,local_execution_input:self.local_execution_input_providers.get(handle).cloned()}))
    }
    /// The preferred-worker decision for `work`; a stale handle fails with
    /// `EstateNotOpen` from the task gate's registry lookup.
    pub fn preferred_producer_status(&self,handle:&EstateHandle,work:&WorkKey,shapes:&BTreeSet<String>,first_owed_at:i64,now:i64)->Result<Option<PreferredWorkerDecision>,GeniusLocusKitError> {
        if !self.task_permitted(handle,&work.task_id)? {
            return Ok(Some(PreferredWorkerDecision {execution:WorkerExecution::Disabled,selected_device_id:None,
                registration_id:None,reason:"featureDisabled",reconsider_at:None}));
        }
        self.preferred_worker_context(handle,&work.task_id)
            .and_then(|context|context.map(|context|context.status(work,shapes,first_owed_at,now)).transpose())
            .map_err(|reason|GeniusLocusKitError::UnderlyingEstateFailure {reason})
    }
}
