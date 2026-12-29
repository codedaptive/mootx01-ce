// preferred_worker_control/provider_upgrade_store.rs — ProviderUpgradeStore, upgrade tickets and cursors in
// local QueueKit checkpoints.

use crate::derivations::WorkKey;
use crate::preferred_worker::{ProviderUpgradePolicy, ProviderUpgradeState, ProviderUpgradeTicket};

/// Local opaque QueueKit checkpoints; no schema or transport additions.
pub struct ProviderUpgradeStore {checkpoints:queuekit::QueueCheckpointStore}
impl ProviderUpgradeStore {
    pub fn new(checkpoints:queuekit::QueueCheckpointStore)->Self {Self {checkpoints}}
    fn stream()->queuekit::StreamId {queuekit::StreamId("provider-upgrades-v1".into())}
    pub fn ticket(&self,id:&str)->Result<Option<ProviderUpgradeTicket>,String> {
        self.checkpoints.read(&queuekit::JobId(id.chars().take(32).collect()),&Self::stream()).map_err(|e|e.to_string())?
            .map(|bytes|serde_json::from_slice(&bytes).map_err(|e|e.to_string())).transpose()
    }
    pub fn enqueue(&self,ticket:&ProviderUpgradeTicket,now:i64)->Result<ProviderUpgradeTicket,String> {
        self.checkpoints.compare_and_swap(&queuekit::JobId(ticket.id.chars().take(32).collect()),&Self::stream(),None,
            &serde_json::to_vec(ticket).map_err(|e|e.to_string())?,queuekit::HLC {physical_time:now,logical_count:0,node_id:0}).map_err(|e|e.to_string())?;
        let key=queuekit::JobId(ticket.id.chars().take(32).collect());
        let previous=self.checkpoints.read(&key,&Self::stream()).map_err(|e|e.to_string())?.ok_or("provider upgrade checkpoint disappeared")?;
        let stored:ProviderUpgradeTicket=serde_json::from_slice(&previous).map_err(|e|e.to_string())?;
        if stored.id!=ticket.id {return Err("provider upgrade checkpoint identity changed".into())}
        if stored.state==ProviderUpgradeState::Pending && stored.target_profile!=ticket.target_profile {
            let updated=ProviderUpgradeTicket::new(stored.work_key.clone(),stored.previous_result_id.clone(),ticket.target_profile.clone(),stored.first_owed_at)?;
            self.checkpoints.compare_and_swap(&key,&Self::stream(),Some(&previous),&serde_json::to_vec(&updated).map_err(|e|e.to_string())?,
                queuekit::HLC {physical_time:now,logical_count:0,node_id:0}).map_err(|e|e.to_string())?;
            return Ok(self.ticket(&ticket.id)?.unwrap_or(stored));
        } Ok(stored)
    }
    pub fn finish(&self,id:&str,state:ProviderUpgradeState,now:i64)->Result<(),String> {
        if state==ProviderUpgradeState::Pending {return Err("upgrade finish requires terminal state".into())}
        let key=queuekit::JobId(id.chars().take(32).collect());
        let Some(previous)=self.checkpoints.read(&key,&Self::stream()).map_err(|e|e.to_string())? else {return Ok(())};
        let mut ticket:ProviderUpgradeTicket=serde_json::from_slice(&previous).map_err(|e|e.to_string())?;
        if ticket.id!=id {return Err("provider upgrade identity mismatch".into())}
        if ticket.state!=ProviderUpgradeState::Pending {return Ok(())} ticket.state=state;
        self.checkpoints.compare_and_swap(&key,&Self::stream(),Some(&previous),&serde_json::to_vec(&ticket).map_err(|e|e.to_string())?,
            queuekit::HLC {physical_time:now,logical_count:0,node_id:0}).map_err(|e|e.to_string())?;Ok(())
    }
    pub(super) fn slice(&self,policy:&ProviderUpgradePolicy,task_id:&str,limit:usize,now:i64)->Result<Vec<WorkKey>,String> {
        if policy.work_keys.is_empty() || limit==0 {return Ok(vec![])}
        let digest=crate::derivations::DerivationIdentity::digest("moot.provider-upgrade-cursor.v1",task_id.as_bytes());
        let id=queuekit::JobId(digest[..32].into());let stream=queuekit::StreamId("provider-upgrade-cursors-v1".into());
        let previous=self.checkpoints.read(&id,&stream).map_err(|e|e.to_string())?;
        let offset=previous.as_ref().map(|bytes|serde_json::from_slice::<usize>(bytes)).transpose().map_err(|e|e.to_string())?.unwrap_or(0)%policy.work_keys.len();
        let count=limit.min(policy.maximum_sources_per_batch).min(policy.work_keys.len());
        let selected=(0..count).map(|i|policy.work_keys[(offset+i)%policy.work_keys.len()].clone()).collect();
        self.checkpoints.compare_and_swap(&id,&stream,previous.as_deref(),&serde_json::to_vec(&((offset+count)%policy.work_keys.len())).map_err(|e|e.to_string())?,
            queuekit::HLC {physical_time:now,logical_count:0,node_id:0}).map_err(|e|e.to_string())?;Ok(selected)
    }
}
