// `EstateCoordinator::prepare_fact_extraction_selection`: the one seam every
// fact-extraction batch is prepared through.

use queuekit::StreamId;

use super::FactExtractionBatchWork;
use crate::brain::fact_extraction_workflow::{failure, stamp, work_id, Sweep};
use crate::local_execution_eligibility::*;
use crate::{
    coordinator::{EstateCoordinator, GeniusLocusKitError, VerbDispatchError},
    handle::EstateHandle,
};

impl EstateCoordinator {
    pub(super) fn prepare_fact_extraction_selection(&self,handle:&EstateHandle,limit:usize,now:i64,request:LocalExecutionRequest,selection:Option<&[String]>)
        ->Result<Option<FactExtractionBatchWork>,GeniusLocusKitError> {
        let limit=if request==LocalExecutionRequest::ForegroundSingleSource {limit.min(1)}else{limit};
        // The gate comes first: it resolves the handle (a stale one is
        // `EstateNotOpen`) and answers a quiesced estate, so a refused gate
        // returns no batch on a quiesced estate too (GENIUSLOCUSKIT_SPEC
        // § FACT_EXTRACTION_DUTY, The gate (off by default)).
        if !self.fact_extraction_permitted(handle)? {return Ok(None)}
        let Some(extractor) = self.fact_extractors.get(handle).cloned() else {
            return Ok(None);
        };
        let Some(recipe_id) = self.fact_extractor_recipe_ids.get(handle).cloned() else {
            return Ok(None);
        };
        if limit == 0 {
            return Ok(None);
        }
        // A permitted batch writes (provider registration, checkpoints, facts),
        // so a quiesced or draining estate is refused here, before the first write.
        let estate = self.estate_for_verb(handle).map_err(|e| match e {
            VerbDispatchError::EstateNotOpen { estate_uuid } => GeniusLocusKitError::EstateNotOpen { estate_uuid },
            VerbDispatchError::EstateQuiesced { estate_uuid } => GeniusLocusKitError::EstateQuiesced { estate_uuid },
            other => failure(other),
        })?;
        self.refresh_fact_provider_registration(handle,now).map_err(failure)?;
        // Read once per batch, before the lease, so a floor the user sets applies from the next batch.
        // An unset floor takes the extractor's default (a judge package's `default_cut`), then the default.
        let confidence_floor = self.stored_fact_confidence_floor(handle).map_err(failure)?
            .or_else(|| extractor.default_confidence_floor())
            .unwrap_or(fact_extraction_kit::DEFAULT_CONFIDENCE_FLOOR);
        let checkpoints = self.fact_checkpoints(handle)?;
        let Some(lease) = checkpoints
            .acquire_drain_lease(&crate::brain::duty_queue::DutyKind::FactExtraction.stream_id())
            .map_err(failure)?
        else {
            return Ok(None);
        };
        if checkpoints.is_persistent() {
            if let Some((queue, _)) = self.dreaming_queues.borrow().get(handle) {
                queue
                    .reclaim_in_flight_for_stream(
                        &crate::brain::duty_queue::DutyKind::FactExtraction.stream_id(),
                    )
                    .map_err(failure)?;
            }
        }
        let (drawers,traversed_forward)=if let Some(ids)=selection {
            let refs=ids.iter().map(String::as_str).collect::<Vec<_>>();
            (estate.get_drawers(&refs).map_err(failure)?.into_iter().filter(|source|!source.are_facts_extracted()).collect(),false)
        } else {
        let cursor_id = work_id("sweep");
        let cursor_stream = StreamId("fact-extraction-sweep".into());
        let previous = checkpoints
            .read(&cursor_id, &cursor_stream)
            .map_err(failure)?;
        let cursor = previous
            .as_ref()
            .map(|data| serde_json::from_slice::<Sweep>(data))
            .transpose()
            .map_err(failure)?;
        let after = cursor.as_ref().filter(|cursor| cursor.recipe_id.as_deref() == Some(recipe_id.as_str()))
            .and_then(|cursor| cursor.after_source_id.as_deref());
        let mut drawers = estate
            .fact_extraction_debt_batch(limit, after)
            .map_err(failure)?;
        let wrapped = drawers.is_empty() && after.is_some();
        if wrapped {
            drawers = estate
                .fact_extraction_debt_batch(limit, None)
                .map_err(failure)?;
        }
        let cursor = Sweep {
            after_source_id: drawers.last().map(|drawer| drawer.id.clone()),
            recipe_id: Some(recipe_id.clone()),
        };
        checkpoints
            .compare_and_swap(
                &cursor_id,
                &cursor_stream,
                previous.as_deref(),
                &serde_json::to_vec(&cursor).map_err(failure)?,
                stamp(now),
            )
            .map_err(failure)?;
        let traversed_forward = !wrapped && !drawers.is_empty();
        (drawers,traversed_forward)
        };
        let mut upgrades=std::collections::BTreeMap::new();
        let mut upgrade_contexts=std::collections::BTreeMap::new();
        let mut upgrade_sources=vec![];
        for ticket in if selection.is_none() {self.prepare_provider_upgrade_batch(handle,"fact-extraction",limit,now).map_err(failure)?} else {vec![]} {
            let sources=estate.get_drawers(&[ticket.work_key.source_revision.source_id.as_str()]).map_err(failure)?;
            let Some(source)=sources.into_iter().next() else {continue};
            let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
            let work=if extractor.as_shaped().is_some() {crate::derivations::FactDerivationAdapter::typed_work_key(&estate_id,&source)}
                else {crate::derivations::FactDerivationAdapter::work_key(&estate_id,&source)};
            if work!=ticket.work_key {continue}
            let Some(context)=self.provider_upgrade_context(handle,&ticket).map_err(failure)? else {continue};
            upgrades.insert(source.id.clone(),ticket);upgrade_contexts.insert(source.id.clone(),context);upgrade_sources.push(source);
        }
        upgrade_sources.extend(drawers.into_iter().filter(|source|!upgrades.contains_key(&source.id)));
        let drawers=upgrade_sources.into_iter().take(limit).collect();
        // The batch this returns writes checkpoints and facts bits the audit
        // log does not carry, so the census takes its next count fresh. It
        // is marked here, where every batch is born, rather than by each
        // caller: the resident cycle, the drain and the compatibility entry
        // all prepare through this one seam.
        self.duty_batch_ran(handle, crate::brain::duty_queue::DutyKind::FactExtraction);
        Ok(Some(FactExtractionBatchWork { upgrades,upgrade_contexts,before_refusal_reset:None,
            cancellation: fact_extraction_kit::FactBatchCancellation::new(),
            yield_gate: None,
            drawers,
            extractor,
            recipe_id,
            qualifier: self.fact_qualifiers.get(handle).cloned(),
            qualification_policy: self.fact_qualification_policies.get(handle).cloned(),
            language_hint: self.fact_qualification_languages.get(handle).cloned(),
            qualification_storage: self.storages.get(handle).cloned()
                .ok_or(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })?,
            checkpoints,
            estate: estate.clone(),
            coordination: self.preferred_worker_context(handle,"fact-extraction").map_err(failure)?,
            execution_request:request, local_execution_input:self.local_execution_input_providers.get(handle).cloned(),
            local_mode:self.preferred_worker_context(handle,"fact-extraction").map_err(failure)?.map(|c|c.device.mode).unwrap_or(crate::preferred_worker::DeviceExecutionMode::Auto),
            derivations: crate::derivations::DerivationStore::new(self.storages.get(handle).cloned()
                .ok_or(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })?),
            estate_id: uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),
            now,
            traversed_forward,
            _lease: lease,
            source_lease_secs: self.duty_limits(handle).fact_source_lease_seconds as f64,
            confidence_floor,
        }))
    }
}
