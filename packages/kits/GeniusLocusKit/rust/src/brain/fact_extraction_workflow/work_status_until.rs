use fact_extraction_kit::FactExtractionOutcome as Outcome;
use locus_kit::drawer::Drawer;
use queuekit::QueueCheckpointStore;

use super::{failure, stream, FactExtractionWorkStatus, Progress};
use crate::brain::fact_extraction_duty::source_digest;
use crate::local_execution_eligibility::*;
use crate::{
    coordinator::{EstateCoordinator, GeniusLocusKitError, VerbDispatchError},
    handle::EstateHandle,
};

impl EstateCoordinator {
    pub(crate) fn fact_extraction_work_status_until(
        &self, handle: &EstateHandle, now: i64, should_continue: &dyn Fn() -> bool,
    ) -> Result<Option<FactExtractionWorkStatus>, GeniusLocusKitError> {
        let estate=self.estate_for_verb(handle).map_err(|e| match e {
            VerbDispatchError::EstateNotOpen {estate_uuid}=>GeniusLocusKitError::EstateNotOpen {estate_uuid},
            other=>failure(other),
        })?;
        let recipe_id=self.fact_extractor_recipe_ids.get(handle);
        let mut status=FactExtractionWorkStatus {runnable:estate.count_fact_extraction_debt().map_err(failure)?,
            extractor_registered:recipe_id.is_some(),rejected:estate.count_fact_extraction_rejected().map_err(failure)?,
            ..Default::default()};
        if !self.fact_extraction_permitted(handle)? {
            status.disabled=status.runnable;status.runnable=0;status.worker_reason=Some("featureDisabled".into());return Ok(Some(status))
        }
        status.upgrades_owed=self.provider_upgrade_owed_count(handle,"fact-extraction").map_err(failure)?;
        let context=self.preferred_worker_context(handle,"fact-extraction").map_err(failure)?;
        let mut states=std::collections::BTreeMap::<String,Progress>::new();
        let mut excluded=std::collections::BTreeSet::new();
        let checkpoints=self.dreaming_queues.borrow().get(handle)
            .map(|(queue,_)|QueueCheckpointStore::new(queue)).transpose().map_err(failure)?;
        let mut excluded_in_debt=0usize;
        if let Some(checkpoints)=checkpoints {
            let mut candidates=Vec::new();
            for payload in checkpoints.payloads(&stream()).map_err(failure)? {
                if !should_continue() { return Ok(None); }
                let state:Progress=serde_json::from_slice(&payload).map_err(failure)?;
                if state.outcome==Outcome::Completed || recipe_id.is_some_and(|recipe|recipe!=&state.recipe_id) {continue}
                candidates.push(state);
            }
            let source_ids:Vec<&str>=candidates.iter().map(|state|state.source_id.as_str()).collect();
            let sources:std::collections::HashMap<String,Drawer>=estate.get_drawers(&source_ids).map_err(failure)?
                .into_iter().map(|drawer|(drawer.id.clone(),drawer)).collect();
            for state in candidates {
                if !should_continue() { return Ok(None); }
                let Some(source)=sources.get(&state.source_id) else {continue};
                if !source.is_fact_extraction_source()
                    || source_digest(&source.content)!=state.source_digest || source.content_kind().raw_value()!=state.content_kind {continue}
                if state.outcome==Outcome::CompletedEmpty || (state.ready_to_publish && state.candidates.is_empty() && source.are_facts_extracted()) {
                    status.completed_empty+=1;
                }
                if source.are_facts_extracted() {continue}
                let epoch=now as f64/1000.0;
                let mut excluded_here=false;
                if state.lease_until>epoch {status.in_flight+=1;excluded_here=true;}
                else if state.outcome==Outcome::NotApplicable {status.not_applicable+=1;excluded_here=true;}
                else if state.outcome==Outcome::Rejected {excluded_here=true;}
                else if state.partial_passes>=2 {status.blocked+=1;excluded_here=true;}
                else if state.next_attempt_at>epoch {
                    if state.outcome==Outcome::BlockedProvider {
                        status.blocked+=1;
                        if status.blocked_reason.is_none() && !state.reason.is_empty() { status.blocked_reason=Some(state.reason.clone()); }
                    }
                    else {
                        status.retrying+=1;
                        if status.next_retry_at.map_or(true,|at|state.next_attempt_at<at) {status.next_retry_at=Some(state.next_attempt_at);}
                    }
                    excluded_here=true;
                }
                if excluded_here && excluded.insert(source.id.clone()) && !source.content.is_empty() {excluded_in_debt+=1;}
                if (state.next_start>0 || state.partial_passes>0) && !state.outcome.is_terminal() {status.partial+=1;}
                states.insert(source.id.clone(),state);
            }
        }
        let debt_count=status.runnable;
        status.runnable=status.runnable.saturating_sub(excluded.len());
        let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let Some(context)=context else {
            let owed=debt_count.saturating_sub(excluded_in_debt);
            if owed==0 {return Ok(Some(status))}
            if !should_continue() { return Ok(None); }
            if !status.extractor_registered {status.blocked+=owed;status.runnable=status.runnable.saturating_sub(owed);}
            else {
                let eligibility=self.local_execution_eligibility(handle,"fact-extraction",LocalExecutionRequest::BackgroundBatch)?;
                if !eligibility.runnable() {
                    status.waiting_resource+=owed;status.runnable=status.runnable.saturating_sub(owed);
                    if status.worker_reason.is_none() {status.worker_reason=Some(eligibility.reason.into());}
                }
            }
            return Ok(Some(status))
        };
        let mut cursor:Option<String>=None;
        loop {
            let pending=estate.fact_extraction_debt_batch(256,cursor.as_deref()).map_err(failure)?;
            if pending.is_empty() {break}
            cursor=pending.last().map(|s|s.id.clone());
            for source in &pending {
                if excluded.contains(&source.id) { continue; }
                if !should_continue() { return Ok(None); }
                let typed=self.fact_extractors.get(handle).map(|extractor|extractor.as_shaped().is_some())
                    .unwrap_or_else(||!context.configuration.catalog.iter().any(|p|p.task_id=="fact-extraction" && p.shape_ids.contains("legacy.extract_all")));
                let work=if typed {crate::derivations::FactDerivationAdapter::typed_work_key(&estate_id,source)}
                    else {crate::derivations::FactDerivationAdapter::work_key(&estate_id,source)};
                let shapes=if typed {fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_string()).collect()}
                    else {std::collections::BTreeSet::from(["legacy.extract_all".to_string()])};
                let first=states.get(&source.id).and_then(|s|s.coordination_first_owed_at).unwrap_or(now);
                let choice=context.status(&work,&shapes,first,now).map_err(failure)?;
                if status.worker_reason.is_none() {status.selected_device_id=choice.selected_device_id;status.worker_reason=Some(choice.reason.into());}
                use crate::preferred_worker::WorkerExecution;
                let held=match choice.execution {
                    WorkerExecution::WaitingResource=>{status.waiting_resource+=1;true},
                    WorkerExecution::Deferred=>{status.deferred+=1;true},
                    WorkerExecution::Disabled=>{status.disabled+=1;true},
                    WorkerExecution::Unavailable=>{status.blocked+=1;true},
                    WorkerExecution::Local if !status.extractor_registered=>{status.blocked+=1;true},
                    WorkerExecution::Local=>false,
                };
                if held {status.runnable=status.runnable.saturating_sub(1);}
            }
        }
        Ok(Some(status))
    }
}
