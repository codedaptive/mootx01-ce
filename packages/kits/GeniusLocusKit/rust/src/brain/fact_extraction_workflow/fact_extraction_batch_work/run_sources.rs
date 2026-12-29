// `FactExtractionBatchWork::run_sources`: the per-source extraction loop. Over
// 150 lines: it is one function, and cutting it would be a logic edit.

use fact_extraction_kit::{
    next_fact_source_chunk, FactExtractionError as Error, FactExtractionOutcome as Outcome,
    FactExtractionRequest, FactGroundingValidator,
};
use locus_kit::drawer_operational::ContentKind;
use locus_kit::kg_fact::KGFact;

use super::FactExtractionBatchWork;
use crate::brain::fact_extraction_workflow::{failure, sequenced_stamp, stream, work_id, Progress, RestartScope};
use crate::brain::fact_extraction_duty::{
    candidate_semantic_key, distilled_fact_id, extraction_metadata, source_digest,
    FactExtractionBatchResult,
};
use crate::coordinator::GeniusLocusKitError;

impl FactExtractionBatchWork {
    pub(super) fn run_sources(&self) -> Result<FactExtractionBatchResult, GeniusLocusKitError> {
        let mut report = FactExtractionBatchResult {
            scanned_sources: self.drawers.len(),
            ..Default::default()
        };
        let now = self.now;
        for (index, drawer) in self.drawers.iter().enumerate() {
            if self.yield_gate.as_ref().is_some_and(crate::ForegroundGate::is_busy) {
                break;
            }
            self.check_cancellation()?;
            let checkpoint_stamp = sequenced_stamp(now, i32::try_from(index).unwrap_or(i32::MAX));
            let epoch = now as f64 / 1000.0;
            let upgrade=self.upgrades.get(&drawer.id);
            if let Some(ticket)=upgrade {if !self.upgrade_still_consented(ticket)? {report.deferred_sources+=1;continue}}
            let coordination=self.upgrade_contexts.get(&drawer.id).or(self.coordination.as_ref());
            // Checkpoint IDs are global across streams; the extraction cursor
            // must not reuse the row occupied by its upgrade ticket.
            let id=upgrade.map(|t|work_id(&format!("upgrade:{}",t.id))).unwrap_or_else(||work_id(&drawer.id));
            if let Some(ticket)=upgrade {
                let queue=crate::preferred_worker_control::ProviderUpgradeStore::new(self.checkpoints.clone());
                if queue.ticket(&ticket.id).map_err(failure)?.map_or(true,|t|t.state!=crate::preferred_worker::ProviderUpgradeState::Pending) {
                    report.skipped_sources+=1;continue;
                }
                if self.derivations.accepted(&ticket.work_key).map_err(failure)?.is_some_and(|accepted|
                    accepted.package_id==ticket.target_profile.package_id && accepted.provider_recipe_id==ticket.target_profile.provider_recipe_id
                        && accepted.quality_profile_id==ticket.target_profile.quality_profile_id) {
                    queue.finish(&ticket.id,crate::preferred_worker::ProviderUpgradeState::Accepted,now).map_err(failure)?;
                    report.skipped_sources+=1;continue;
                }
            }
            // Peer settle: a source whose peer result
            // this device already accepted is settled here by the duty, not by
            // the receiver, so the receiver's writes never echo. Upgrade
            // tickets are left to the upgrade path above.
            if upgrade.is_none() && !drawer.are_facts_extracted() && self.peer_result_settles(drawer) {
                if self.estate
                    .mark_fact_extraction_settled_at(&drawer.id, &drawer.content, &self.recipe_id, now)
                    .map_err(failure)? == Some(1)
                {
                    report.made_progress = true;
                }
                report.skipped_sources += 1;
                continue;
            }
            let previous = self.checkpoints.read(&id, &stream()).map_err(failure)?;
            let digest = source_digest(&drawer.content);
            let mut state = match &previous {
                Some(data) => serde_json::from_slice::<Progress>(data).map_err(failure)?,
                None => Progress::new(
                    drawer,
                    digest.clone(),
                    &self.recipe_id,
                    self.extractor.spec().maximum_input_characters,
                ),
            };
            if state.version != 1 {
                return Err(failure("unsupported fact checkpoint version"));
            }
            if state.source_digest != digest
                || state.recipe_id != self.recipe_id
                || state.content_kind != drawer.content_kind().raw_value()
                || matches!(state.outcome, Outcome::Completed | Outcome::CompletedEmpty)
            {
                state.restart(RestartScope::NewWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,false);
            }
            let typed_host=self.extractor.as_shaped().is_some();
            if typed_host != state.typed.is_some() {
                state.restart(RestartScope::NewWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,typed_host);
            }
            if let Some(typed)=&state.typed {
                if !typed.qualified_excluded_shapes.is_empty() || !typed.template_selections.is_empty() {
                    let current=match (self.qualifier.as_deref(),self.qualification_policy.as_ref()) {
                        (Some(qualifier),Some(policy))=> {
                            let base=crate::brain::fact_qualification_derivation::FactQualificationDerivation::work_key(
                                &self.estate_id,drawer,qualifier,policy,self.language_hint.as_deref());
                            crate::brain::fact_qualification_derivation::FactQualificationDerivation::checkpoint_exclusions_current(
                                &base,typed,&self.derivations).map_err(failure)?
                        },
                        _=>false,
                    };
                    if !current {
                        state.restart(RestartScope::SameWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,true);
                    }
                }
            }
            // A typed checkpoint staged under another template library (a
            // re-exported selector package) would fail the storage guard at
            // publish, which requires the payload's library (CONTRACT C15),
            // on every pass. It restarts at byte zero under the active library.
            // Settled checkpoints are left alone.
            if let Some(typed)=&state.typed {
                let active=self.extractor.template_library().map(|library|library.digest.as_str());
                if !state.outcome.is_terminal() && typed.candidates.iter().any(|item|item.canonical_value.template_payload.as_ref()
                    .is_some_and(|payload|Some(payload.library_digest.as_str())!=active)) {
                    state.restart(RestartScope::SameWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,true);
                }
            }
            // The partial-pass deferral comes before the upgrade and filtered-negative
            // steps, so a source at its partial-pass bound is deferred without
            // finishing an upgrade ticket or re-running a filtered-negative source.
            if state.partial_passes >= 2 {
                report.deferred_sources += 1;
                continue; // Remains partial debt until source/recipe changes; no shrinking retry loop.
            }
            if let Some(ticket)=upgrade {
                if state.outcome.is_terminal() || state.outcome==Outcome::FilteredNegative {
                    crate::preferred_worker_control::ProviderUpgradeStore::new(self.checkpoints.clone())
                        .finish(&ticket.id,crate::preferred_worker::ProviderUpgradeState::Rejected,now).map_err(failure)?;
                    report.deferred_sources+=1;continue;
                }
            }
            if state.outcome == Outcome::FilteredNegative {
                if let (Some(qualifier),Some(policy)) = (&self.qualifier,&self.qualification_policy) {
                    let work = crate::brain::fact_qualification_derivation::FactQualificationDerivation::work_key(
                        &self.estate_id,drawer,qualifier.as_ref(),policy,self.language_hint.as_deref());
                    if self.derivations.accepted(&work).map_err(failure)?
                        .is_some_and(|accepted| accepted.outcome == crate::derivations::DerivationOutcome::FilteredNegative) {
                        report.deferred_sources += 1; continue;
                    }
                }
                state.restart(RestartScope::SameWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,typed_host);
            }
            // Inference that spans runs (a source wider than one model window,
            // a staged checkpoint carried into a later run, or a typed
            // partial-pass retry that keeps its candidates) is pinned to the
            // access policy it began under. A run that reads another access
            // half or provenance, or finds output held with no pin (written
            // before the pin existed), restarts inference at byte zero, so no
            // fact inferred under one policy is published under another. The
            // partial-pass bound, the refusal count, the backoff, the lease and
            // the first-owed time carry over, so the restart neither re-infers
            // early, takes another worker's lease nor re-queues the source as
            // newly owed.
            let source_access=drawer.adjective_bitmap & !crate::derivations::STATE_FIELD_MASK;
            if state.holds_inference_output() && !state.outcome.is_terminal()
                && (state.source_access!=Some(source_access) || state.source_provenance!=Some(drawer.provenance)) {
                state.restart(RestartScope::SameWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,typed_host);
                state.reason=crate::derivations::FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION.into();
            }
            if !state.holds_inference_output() {
                state.source_access=Some(source_access); state.source_provenance=Some(drawer.provenance);
            }
            if state.outcome.is_terminal()
                || state.next_attempt_at > epoch
                || state.lease_until > epoch
            {
                // A checkpoint rejected but never marked (bit 29), such as one whose process
                // died between the checkpoint and the mark, is settled now, so it leaves the
                // debt instead of being re-read by every batch. Idempotent: Some(0) when the
                // bit is set.
                if upgrade.is_none() && state.outcome == Outcome::Rejected && !drawer.are_facts_extracted()
                    && self.estate
                        .mark_fact_extraction_rejected_at(&drawer.id, &drawer.content, &self.recipe_id, now)
                        .map_err(failure)? == Some(1)
                {
                    report.made_progress = true;
                }
                report.deferred_sources += 1;
                continue;
            }
            if let Some(coordination)=coordination {
                let first=*state.coordination_first_owed_at.get_or_insert(upgrade.map(|t|t.first_owed_at).unwrap_or(now));
                let work=if typed_host {crate::derivations::FactDerivationAdapter::typed_work_key(&self.estate_id,drawer)}
                    else {crate::derivations::FactDerivationAdapter::work_key(&self.estate_id,drawer)};
                let shapes=if typed_host {fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_string()).collect()}
                    else {std::collections::BTreeSet::from(["legacy.extract_all".to_string()])};
                let choice=coordination.admit_with_execution(&work,&shapes,first,now,Some((&format!("{}@{}",self.extractor.spec().model_id,self.extractor.spec().model_version),&self.recipe_id)),self.execution_request).map_err(failure)?;
                if choice.execution!=crate::preferred_worker::WorkerExecution::Local {
                    state.reason=choice.reason.into();
                    let payload=serde_json::to_vec(&state).map_err(failure)?;
                    self.checkpoints.compare_and_swap(&id,&stream(),previous.as_deref(),&payload,checkpoint_stamp).map_err(failure)?;
                    report.deferred_sources+=1; continue;
                }
            }
            let admission=self.resource_eligibility();
            if !admission.runnable() {
                state.reason=admission.reason.into();
                self.checkpoints.compare_and_swap(&id,&stream(),previous.as_deref(),&serde_json::to_vec(&state).map_err(failure)?,checkpoint_stamp).map_err(failure)?;
                report.deferred_sources+=1;continue;
            }
            state.lease_token = uuid::Uuid::new_v4().to_string();
            state.lease_until = epoch + self.source_lease_secs;
            let claim = serde_json::to_vec(&state).map_err(failure)?;
            if !self
                .checkpoints
                .compare_and_swap(&id, &stream(), previous.as_deref(), &claim, checkpoint_stamp)
                .map_err(failure)?
            {
                report.skipped_sources += 1;
                continue;
            }
            let mut resource_wait_reason:Option<&'static str>=None;
            let attempt = (|| -> Result<(), Error> {
                if matches!(
                    drawer.content_kind(),
                    ContentKind::FingerprintOnly | ContentKind::Dataset
                ) || drawer.content.trim().is_empty()
                {
                    state.outcome = Outcome::NotApplicable;
                    state.reason = "eligibility-v1: structural handle or no textual content".into();
                    report.inapplicable_sources += 1;
                } else if !state.ready_to_publish {
                    let chunk = next_fact_source_chunk(
                        &drawer.content,
                        state.next_start,
                        state.next_start_utf8_byte,
                        state.maximum_characters,
                    )
                    .ok_or_else(|| Error::InvalidRequest("invalid source continuation".into()))?;
                    let request = FactExtractionRequest {
                        source_id: drawer.id.clone(),
                        source_digest: digest.clone(),
                        source_text: chunk.text.clone(),
                        eligible_source_spans: vec![chunk.span.clone()],
                        maximum_facts: self.extractor.spec().maximum_facts_per_source,
                    };
                    let admission=self.resource_eligibility();
                    if !admission.runnable() {resource_wait_reason=Some(admission.reason);return Err(Error::Unavailable(admission.reason.into()));}
                    let route = crate::brain::fact_qualification_workflow::route(&self.estate_id,drawer,&chunk,
                        &request,self.extractor.as_ref(),self.qualifier.as_deref(),
                        self.qualification_policy.as_ref(),self.language_hint.as_deref(),
                        self.qualification_storage.clone(),now)?;
                    if route.filtered_negative {
                        state.outcome = Outcome::FilteredNegative;
                        state.reason = "qualified-negative".into();
                        state.attempts = 0; state.next_attempt_at = 0.0;
                        report.chunks_processed += 1;
                    } else {
                    // The floor applies here, at store time, to typed and untyped results alike.
                    let floored = route.shaped_result.as_ref()
                        .map(|result| fact_extraction_kit::apply_confidence_floor(self.confidence_floor, result));
                    // The fact budget is judged on the extractor's own output, before the floor:
                    // a chunk that filled its budget is subdivided whatever the floor later drops.
                    let (response, extracted_count, below_floor) = match &floored {
                        Some(result) => (result.response.clone(),
                            route.shaped_result.as_ref().map_or(0, |raw| raw.response.candidates.len()), 0),
                        None => {
                            let admission=self.resource_eligibility();
                            if !admission.runnable() {resource_wait_reason=Some(admission.reason);return Err(Error::Unavailable(admission.reason.into()));}
                            let extracted = self.extractor.extract(&request)?;
                            let (response, below_floor) = fact_extraction_kit::apply_confidence_floor_to_response(
                                self.confidence_floor, &extracted);
                            (response, extracted.candidates.len(), below_floor.len())
                        } };
                    if let Some(result)=&floored {
                        report.candidates_rejected += result.rejected_reasons.len();
                        state.rejected_candidates += result.rejected_reasons.len();
                        let typed=state.typed.as_mut().ok_or_else(||Error::InvalidRequest("shaped checkpoint missing".into()))?;
                        if let Some((key,coverage))=&route.template_selection {
                            typed.template_selections.insert(key.clone(),coverage.clone());
                        }
                        typed.append(result,&route.excluded_shape_ids,route.qualification_work_key.as_deref(),&request,&chunk,self.extractor.spec(),
                            self.extractor.template_library(),&crate::brain::fact_qualification_workflow::supported_shapes(self.extractor.as_ref()))?;
                    }
                    if extracted_count >= request.maximum_facts {
                        return Err(Error::NeedsSubdivision(
                            "response reached its fact budget".into(),
                        ));
                    }
                    // Counted only once the chunk is kept, so a subdivided chunk's halves do not count them twice.
                    report.candidates_rejected += below_floor;
                    state.rejected_candidates += below_floor;
                    let grounding = FactGroundingValidator::validate_chunk(
                        &response,
                        &request,
                        &chunk,
                        self.extractor.spec(),
                    );
                    report.candidates_rejected += grounding.rejected.len();
                    state.rejected_candidates += grounding.rejected.len();
                    if !grounding.rejected.is_empty() && grounding.accepted.is_empty() {
                        return Err(Error::MalformedResponse(
                            "all candidates rejected by source grounding".into(),
                        ));
                    }
                    if state.typed.is_none() {
                    for candidate in grounding.accepted {
                        let key =
                            candidate_semantic_key(&candidate, &digest, self.extractor.spec());
                        if !state.candidates.iter().any(|old| {
                            candidate_semantic_key(old, &digest, self.extractor.spec()) == key
                        }) {
                            state.candidates.push(candidate);
                        }
                    }
                    }
                    state.ready_to_publish = chunk.span.end_utf8_byte == drawer.content.len();
                    let overlap = if state.ready_to_publish {
                        0
                    } else {
                        FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS
                            .min(state.maximum_characters / 4)
                    };
                    let overlap_bytes: usize = chunk
                        .text
                        .chars()
                        .rev()
                        .take(overlap)
                        .map(char::len_utf8)
                        .sum();
                    state.next_start = chunk.span.end - overlap;
                    state.next_start_utf8_byte = chunk.span.end_utf8_byte - overlap_bytes;
                    state.attempts = 0;
                    state.malformed_attempts = 0;
                    state.next_attempt_at = 0.0;
                    state.outcome = Outcome::Partial;
                    state.reason.clear();
                    report.chunks_processed += 1;
                    }
                }
                Ok(())
            })();
            if let Err(error) = attempt {
                if let Some(reason)=resource_wait_reason {state.reason=reason.into();state.next_attempt_at=0.0;report.deferred_sources+=1;}
                else {
                    report.failed_sources += 1;
                    state.attempts += 1;
                    state.reason = error.to_string().chars().take(512).collect();
                    match error {
                        Error::NeedsSubdivision(_) if state.maximum_characters > 128 => {
                            state.maximum_characters = (state.maximum_characters / 2).max(128);
                            state.outcome = Outcome::NeedsSubdivision;
                            state.next_attempt_at = 0.0;
                        }
                        Error::NeedsSubdivision(_) | Error::InvalidRequest(_) => {
                            state.outcome = Outcome::Rejected;
                            report.rejected_sources += 1;
                        }
                        Error::MalformedResponse(_) => {
                            state.malformed_attempts += 1;
                            if state.malformed_attempts < 2 {
                                state.maximum_characters = state
                                    .maximum_characters
                                    .min((state.maximum_characters / 2).max(128));
                                state.outcome = Outcome::RetryScheduled;
                                state.next_attempt_at = epoch + 30.0;
                            } else {
                                state.outcome = Outcome::Rejected;
                                report.rejected_sources += 1;
                            }
                        }
                        Error::Unavailable(_) => {
                            state.outcome = Outcome::BlockedProvider;
                            state.next_attempt_at = epoch + 300.0;
                        }
                        _ => {
                            state.outcome = Outcome::RetryScheduled;
                            state.next_attempt_at = epoch
                                + (30.0 * 2_f64.powi((state.attempts - 1).min(7) as i32)).min(3600.0);
                        }
                    }
                }
            }
            // A rejected candidate does not make the remaining source text
            // unreachable. Aggregate all completely evaluated chunks first;
            // only an entirely survivor-free source settles as rejected.
            if state.ready_to_publish && state.outcome==Outcome::Partial
                && state.typed.as_ref().is_some_and(|typed|typed.candidates.is_empty()
                    && typed.coverage().validates(drawer.content.len(),crate::derivations::DerivationOutcome::CompleteEmpty)
                    && typed.rejection_reason_counts.as_ref().is_some_and(|counts|counts.values().any(|count|*count>0))) {
                state.outcome=Outcome::Rejected;
                state.reason="all source chunks evaluated; every proposed fact was rejected".into();
                report.rejected_sources+=1;
            }
            if state.ready_to_publish && state.outcome == Outcome::Partial && state.typed.as_ref().is_some_and(|typed|
                typed.candidates.is_empty() && !typed.coverage().validates(drawer.content.len(),crate::derivations::DerivationOutcome::CompleteEmpty)) {
                state.partial_passes += 1;state.ready_to_publish=false;state.next_start=0;state.next_start_utf8_byte=0;
                state.reason="incomplete model relation output; no facts yet; bounded recipe retry".into();
                state.next_attempt_at=epoch+300.0;
            }
            state.lease_until = 0.0;
            state.lease_token.clear();
            // Pin fact timestamps before publication so crash recovery produces
            // identical fact records even if the final checkpoint CAS is missed.
            if state.ready_to_publish && state.outcome == Outcome::Partial {
                state.facts_filed_at.get_or_insert(now);
            }
            let staged = serde_json::to_vec(&state).map_err(failure)?;
            if !self
                .checkpoints
                .compare_and_swap(&id, &stream(), Some(&claim), &staged, checkpoint_stamp)
                .map_err(failure)?
            {
                report.skipped_sources += 1;
                continue;
            }
            report.made_progress = true;
            // Every chunk except a filtered-negative one leaves an attempt
            // record, the one that publishes included (a finished chunk is
            // recorded as partial): the publication's staged result is
            // discarded unless it is accepted or filed, and fact coverage reads
            // the attempt records (never a discardable result) for a source
            // with no accepted completion.
            if state.outcome != Outcome::FilteredNegative {
                if typed_host {
                    crate::derivations::FactDerivationAdapter::record_typed_attempt(&self.estate_id,drawer,&self.recipe_id,
                        self.extractor.spec(),state.outcome,state.next_start_utf8_byte,&state.reason,&self.derivations,now).map_err(failure)?;
                } else {
                    crate::derivations::FactDerivationAdapter::record_attempt(&self.estate_id,drawer,&self.recipe_id,
                        self.extractor.spec(),state.outcome,state.next_start_utf8_byte,&state.reason,&self.derivations,now).map_err(failure)?;
                }
            }
            if upgrade.is_none() && state.outcome == Outcome::Rejected {
                // Rejected is settled for this recipe: bits 28 and 29 go on
                // together and the row leaves the debt. The reason stays in
                // the checkpoint row as the analysis corpus.
                self.estate
                    .mark_fact_extraction_rejected_at(&drawer.id, &drawer.content, &self.recipe_id, now)
                    .map_err(failure)?;
            }
            if state.ready_to_publish && state.outcome == Outcome::Partial {
                if let Some(ticket)=upgrade {if !self.upgrade_still_consented(ticket)? {report.deferred_sources+=1;continue}}
                let candidates: Vec<_> = state.typed.as_ref().map(|typed|typed.candidates.iter().map(|item|item.candidate.clone()).collect())
                    .unwrap_or_else(||state.candidates.clone());
                let filed_at=*state.facts_filed_at.get_or_insert(now);
                let facts: Vec<_> = candidates.iter().enumerate()
                    .map(|(index,candidate)| -> Result<KGFact,String> {
                        let mut key = candidate_semantic_key(candidate, &digest, self.extractor.spec());
                        if let Some(typed)=&state.typed { key.push('\0'); key.push_str(&crate::derivations::FactDerivationAdapter::canonical_identity(&typed.candidates[index].canonical_value)?); }
                        let judge_source = state.typed.as_ref().map_or(fact_extraction_kit::FactJudgeSource::Local,
                            |typed| typed.candidates[index].judge_source);
                        let metadata =
                            extraction_metadata(candidate, &digest, self.extractor.spec(), judge_source);
                        Ok(KGFact {
                            added_by: "distilled-fact-duty".into(),
                            evidence_quote: metadata.evidence_quote,
                            evidence_start: metadata.evidence_start,
                            evidence_end: metadata.evidence_end,
                            evidence_start_utf8_byte: metadata.evidence_start_utf8_byte,
                            evidence_end_utf8_byte: metadata.evidence_end_utf8_byte,
                            source_digest: metadata.source_digest,
                            extractor_provider_id: metadata.extractor_provider_id,
                            extractor_model_id: metadata.extractor_model_id,
                            extractor_model_version: metadata.extractor_model_version,
                            extraction_schema_version: metadata.extraction_schema_version,
                            search_projection: metadata.search_projection,
                            search_projection_version: metadata.search_projection_version,
                            operational_bitmap: metadata.operational_bitmap,
                            template_bitmap: state.typed.as_ref().map_or(0, |typed|
                                crate::derivations::FactDerivationAdapter::template_bitmap(&typed.candidates[index].canonical_value)),
                            ..KGFact::new(
                                distilled_fact_id(&drawer.id, &self.recipe_id, &key),
                                candidate.subject.clone(),
                                candidate.predicate.clone(),
                                candidate.object.clone(),
                                drawer.id.clone(),
                                filed_at,
                            )
                        })
                    })
                    .collect::<Result<Vec<_>,String>>().map_err(failure)?;
                let published=if let Some(typed)=&state.typed {
                    crate::derivations::FactDerivationAdapter::publish_typed_with_profile(&self.estate_id,drawer,&self.recipe_id,
                        self.extractor.spec(),self.extractor.template_library(),&facts,typed,&self.estate,&self.derivations,now,upgrade.map(|t|&t.target_profile),
                        Some(&|id: &str| self.record_undiscarded(id, now)))
                } else {
                    crate::derivations::FactDerivationAdapter::publish_with_profile(&self.estate_id,drawer,&self.recipe_id,
                        self.extractor.spec(),&facts,&self.estate,&self.derivations,now,upgrade.map(|t|&t.target_profile),
                        Some(&|id: &str| self.record_undiscarded(id, now)))
                };
                let published=match published {
                    Err(reason) if reason==crate::derivations::FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION => {
                        // The source's access policy or provenance changed
                        // while the model ran. This source's outcome only: its
                        // staged facts were inferred under the old policy, so
                        // they are dropped and the next pass re-runs inference
                        // from byte zero; the extraction debt stays (bit 28
                        // unset) and the rest of the batch carries on. A
                        // provider-upgrade ticket stays pending: the
                        // re-inference serves it. The partial-pass bound
                        // carries over.
                        let refusals=state.source_change_refusals.unwrap_or(0)+1;
                        state.restart(RestartScope::SameWork,drawer,&digest,&self.recipe_id,self.extractor.spec().maximum_input_characters,typed_host);
                        state.reason=reason;
                        state.source_change_refusals=Some(refusals);
                        // The first refusal re-infers on the next run; a source
                        // re-graded under every inference backs off as a failed
                        // attempt does (30 s doubling, capped at an hour), so
                        // its model spend stays bounded.
                        if refusals>1 { state.next_attempt_at=epoch+(30.0*2f64.powi((refusals-2).min(7) as i32)).min(3600.0); }
                        if let Some(hook)=&self.before_refusal_reset { hook(&drawer.id); }
                        if !self.checkpoints.compare_and_swap(&id,&stream(),Some(&staged),&serde_json::to_vec(&state).map_err(failure)?,checkpoint_stamp).map_err(failure)? {
                            report.skipped_sources+=1; continue;
                        }
                        report.refused_sources += 1;
                        continue;
                    }
                    other => other.map_err(failure)?,
                };
                if let Some(count)=published {
                    report.facts_filed += count;
                    state.source_change_refusals=None;
                    let complete=state.typed.as_ref().map_or(true,|typed|typed.coverage().validates(drawer.content.len(),
                        if facts.is_empty() {crate::derivations::DerivationOutcome::CompleteEmpty} else {crate::derivations::DerivationOutcome::CompleteWithResults}));
                    if !complete {
                        state.partial_passes+=1;state.ready_to_publish=false;state.next_start=0;state.next_start_utf8_byte=0;
                        state.reason="grounded partial facts saved; missing relations remain; bounded recipe retry".into();
                        state.next_attempt_at=epoch+300.0;
                        self.checkpoints.compare_and_swap(&id,&stream(),Some(&staged),&serde_json::to_vec(&state).map_err(failure)?,checkpoint_stamp).map_err(failure)?;
                        continue;
                    }
                    report.completed_sources += 1;
                    state.outcome = if facts.is_empty() {
                        Outcome::CompletedEmpty
                    } else {
                        Outcome::Completed
                    };
                    state.candidates.clear();
                    if let Some(typed)=state.typed.as_mut() {
                        let counts=typed.rejection_reason_counts.take();
                        *typed=crate::derivations::TypedFactProgress {rejection_reason_counts:counts,..Default::default()};
                    }
                    self.checkpoints
                        .compare_and_swap(
                            &id,
                            &stream(),
                            Some(&staged),
                            &serde_json::to_vec(&state).map_err(failure)?,
                            checkpoint_stamp,
                        )
                        .map_err(failure)?;
                } else {
                    report.skipped_sources += 1;
                    // Publish declined because the source predicate no
                    // longer matched (content edit, recipe deactivation, or
                    // the source is gone). If the source is now tombstoned
                    // — expunged since this batch was queued — its
                    // checkpoint is truly abandoned: the fact-extraction
                    // debt scan excludes tombstoned drawers, so no future
                    // pass will ever revisit it to clean up the retained
                    // GroundedFactCandidate evidence quotes in
                    // `state.candidates`. Delete the checkpoint outright
                    // rather than leaving it forever. A content-edit or
                    // recipe-inactive nil (the source is still alive) is
                    // left alone — a later pass can still legitimately
                    // settle it against fresh content or the newly active
                    // recipe.
                    if let Ok(Some(current)) = self.estate.get_drawer(&drawer.id) {
                        if current.tombstoned_at.is_some() {
                            let _ = self.checkpoints.delete(&id, &stream());
                        }
                    }
                }
            }
            if let Some(ticket)=upgrade {
                if matches!(state.outcome,Outcome::Completed|Outcome::CompletedEmpty) {
                    let replaced=self.derivations.accepted(&ticket.work_key).map_err(failure)?.is_some_and(|accepted|
                        accepted.package_id==ticket.target_profile.package_id && accepted.provider_recipe_id==ticket.target_profile.provider_recipe_id
                        && accepted.quality_profile_id==ticket.target_profile.quality_profile_id);
                    crate::preferred_worker_control::ProviderUpgradeStore::new(self.checkpoints.clone()).finish(&ticket.id,
                        if replaced {crate::preferred_worker::ProviderUpgradeState::Accepted}else{crate::preferred_worker::ProviderUpgradeState::Rejected},now).map_err(failure)?;
                } else if state.outcome.is_terminal() || state.outcome==Outcome::FilteredNegative {
                    crate::preferred_worker_control::ProviderUpgradeStore::new(self.checkpoints.clone())
                        .finish(&ticket.id,crate::preferred_worker::ProviderUpgradeState::Rejected,now).map_err(failure)?;
                }
            }
        }
        report.made_progress |= report.chunks_processed > 0
            || report.completed_sources > 0
            || report.inapplicable_sources > 0
            || self.traversed_forward;
        Ok(report)
    }
}
