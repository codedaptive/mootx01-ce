//! `EstateCoordinator::accept_received`: the receiver acceptance.
//! Over 150 lines: one function whose gates share the decision state it commits; a cut needs a logic edit.

use crate::derivations::ReceiverAcceptanceStage as Stage;
use crate::{EstateCoordinator, EstateHandle, EstateMountState, GeniusLocusKitError};
use crate::derivations::{DerivationDisposition, DerivationResult, DerivationSourceSnapshot, DerivationStore, DerivationStoreError, ReceiverAcceptanceDecision};
use locus_kit::id_binding::text_id_eq;
use persistence_kit::{Column, IsolationLevel, RowStore, StorageError};
use std::collections::{BTreeMap, BTreeSet};
use super::received_kg_facts::received_kg_facts;
use super::snapshot::snapshot;
use super::validate_artifact::validate_artifact;
use super::{DerivationReceiverPolicies, received_fact_rows, ReceiveError, QualificationProof, validate_qualification_exclusions};

impl EstateCoordinator {
    /// The receiver acceptance. When the work key's acceptance pointer names a
    /// result that is gone and `restores_survivors` is set, the best surviving
    /// result is restored (`restore_best_survivor`) once the arriving result
    /// has passed its own validation and before its commit, so it is ranked
    /// against that survivor rather than replacing a pointer to nothing, and a
    /// result that never validates costs no restore. A `DerivationStoreError::Invalid`
    /// raised on the way (a stored row that does not read as a valid derivation,
    /// or an acceptance pointer that does not match the result it names) is
    /// `ReceiveError::Invalid`, kept apart from storage failures.
    ///
    /// The checks before the result read run in the Swift twin's order: the
    /// test-only fault hook, then the mount state (a quiesced or draining
    /// estate is `ReceiveError::Failure` with `EstateQuiesced`'s text; else
    /// the recall generation is bumped, as Swift `requireMounted` does), then
    /// a stale handle is `ReceiveError::Failure("estate not open")`.
    pub(super) fn accept_received(&self, handle: &EstateHandle, result_id: &str,
        policies: &DerivationReceiverPolicies, now_millis: i64, restores_survivors: bool) -> Result<DerivationDisposition,ReceiveError> {
        #[cfg(test)]
        if let Some(fault) = &self.receiver_acceptance_fault { fault(result_id)?; }
        if matches!(self.mount_state(handle), Some(EstateMountState::Quiesced | EstateMountState::Draining)) {
            return Err(GeniusLocusKitError::EstateQuiesced { estate_uuid: handle.estate_uuid }.to_string().into());
        }
        self.bump_recall_generation(handle);
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let storage = self.storages.get(handle).cloned().ok_or("estate not open")?;
        let store = DerivationStore::new(storage.clone());
        let result = match store.result(result_id) {
            Ok(Some(result)) => result,
            Ok(None) => return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Result, DerivationDisposition::Waiting))),
            Err(DerivationStoreError::Invalid(_)) => return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Result, DerivationDisposition::Invalid))),
            Err(error) => return Err(error.into()),
        };
        if result.artifact_refs.iter().map(|r|&r.artifact_id).collect::<BTreeSet<_>>().len() != result.artifact_refs.len() {
            return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Result, DerivationDisposition::Invalid).with_reason("duplicate artifact")));
        }
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let refused_by_policy = ReceiverAcceptanceDecision::new(Stage::Policy, DerivationDisposition::Refused);
        if result.work_key.source_revision.estate_id != estate_id { return Ok(self.decided(handle, refused_by_policy)); }
        let Some(mut policy) = policies.policy(&result) else { return Ok(self.decided(handle, refused_by_policy)); };
        if result.work_key.task_id == crate::derivations::FactDerivationAdapter::TASK_ID {
            // The receiver breaks equal-rank fact ties as the drain does: by this
            // device's active fact-extractor recipe, read from LocusKit's registry
            // (a mounted estate always carries its table; no active row, no tier).
            let active = locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(storage.clone())
                .active().map_err(|e|e.to_string())?.map(|row| row.recipe_id);
            policy = policy.with_active_provider_recipe(active);
        }
        let source_id = &result.work_key.source_revision.source_id;
        let source_row = storage.row_store().query("drawers",Some(&text_id_eq(Column::new("drawers","id"),source_id)),&[],Some(1),None)
            .map_err(|e|e.to_string())?.into_iter().next();
        let Some(source_row) = source_row else { return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Source, DerivationDisposition::Waiting))); };
        let Some(source) = snapshot(&result,source_id,&source_row) else {
            return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Source, DerivationDisposition::Invalid)));
        };
        if !source.eligible { return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Eligibility, DerivationDisposition::Refused))); }
        if !source.authorized { return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Authorization, DerivationDisposition::Refused))); }
        if source.revision != result.work_key.source_revision {
            return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::SourceRevision, DerivationDisposition::Stale)));
        }
        if store.accepted(&result.work_key)?.as_ref()
            .is_some_and(|r|r.result_id == result.result_id) {
            return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::AlreadyAccepted, DerivationDisposition::Retained)));
        }
        let lattice = policies.lattice.iter().find(|p|p.policy.catalog_id == result.work_key.catalog_id
            && p.policy.policy_revision == result.work_key.target_policy_revision
            && p.policy.quality_ranks.contains_key(&result.quality_profile_id));
        let validator = |result:&DerivationResult,artifacts:&BTreeMap<String,Vec<u8>>,
            source:&DerivationSourceSnapshot| Ok(validate_artifact(result,artifacts,source,lattice));
        let prepared = store.prepare(result_id,Some(&source),&policy,Some(&validator))?;
        if prepared.disposition != DerivationDisposition::Ready {
            let decision = ReceiverAcceptanceDecision::new(Stage::Prepare, prepared.disposition);
            return Ok(self.decided(handle, match prepared.reason { Some(reason) => decision.with_reason(reason), None => decision }));
        }
        let Some(prepared) = prepared.prepared else { return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::Prepare, DerivationDisposition::Invalid))); };
        if result.work_key.task_id == "fact-extraction" {
            if !received_fact_rows(&result,prepared.artifacts(),storage.row_store().as_ref())? {
                return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::FactRows, DerivationDisposition::Waiting)));
            }
            match validate_qualification_exclusions(&result,storage.row_store().as_ref(),source.text.len(),Some(policies))? {
                QualificationProof::Valid => {}
                QualificationProof::Waiting => return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::QualificationProof, DerivationDisposition::Waiting))),
                QualificationProof::Refused => return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::QualificationProof, DerivationDisposition::Refused))),
            }
        }
        let work_key_digest = result.work_key.digest()?;
        if restores_survivors && store.acceptance_is_dangling(&work_key_digest)? {
            self.restore_best_survivor(handle,&storage,&work_key_digest,Some(result_id),policies,now_millis)?;
        }
        let mut disposition = DerivationDisposition::Stale;
        // The stage that set `disposition`, with its reason.
        let mut decision = ReceiverAcceptanceDecision::new(Stage::SourceRecheck, DerivationDisposition::Stale);
        // Set when `commit` inside a transaction finds an invalid stored row
        // (an acceptance pointer it cannot read): the transaction's error type
        // carries only text, so the class is kept here.
        let mut invalid: Option<String> = None;
        if result.work_key.task_id != "fact-extraction" {
            let committed = storage.transaction(IsolationLevel::Serializable,&mut |transaction| {
                let rows = transaction.row_store();
                let row = rows.query("drawers",Some(&text_id_eq(Column::new("drawers","id"),source_id)),&[],Some(1),None)?
                    .into_iter().next();
                if let Some(current) = row.as_ref().and_then(|row|snapshot(&result,source_id,row)) {
                    disposition = DerivationStore::commit(&prepared,&current,rows.as_ref()).map_err(|e| {
                        if let DerivationStoreError::Invalid(reason) = &e { invalid = Some(reason.clone()); }
                        StorageError::InvalidQuery {detail:e.to_string()}
                    })?;
                    decision = ReceiverAcceptanceDecision::new(Stage::Commit, disposition);
                }
                Ok(())
            });
            if let Some(reason) = invalid { return Err(ReceiveError::Invalid(reason)); }
            committed.map_err(|e|e.to_string())?;
            return Ok(self.decided(handle, decision));
        }
        // A fact result commits through LocusKit, which refreshes in place every
        // stored row the result names whose marker or binding names another result
        // (CONVERGENCEKIT_SPEC I-14: a refresh syncs as a new audited version;
        // the peer's in-place refresh itself never arrives, since `kg_facts`,
        // bindings and canonical values sync append-only).
        // The artifact validated in `prepare`; one that still does not decode
        // here is an invalid stored row.
        let (facts,canonical) = received_kg_facts(prepared.artifacts()).map_err(ReceiveError::Invalid)?;
        let Some(content_kind) = result.work_key.source_revision.context_revision.strip_prefix("content-kind:")
            .and_then(|kind|kind.parse::<i64>().ok()) else {
            return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::ContentKind, DerivationDisposition::Invalid)));
        };
        let mut context = locus_kit::fact_derivation_binding::FactDerivationPublicationContext::new(&result.result_id,
            work_key_digest.clone(), result.work_key.source_revision.digest()?, content_kind);
        for fact in &facts {
            if let Some(value) = canonical.get(&fact.id) {
                context.canonical_values.insert(fact.id.clone(),
                    crate::derivations::FactDerivationAdapter::stored_canonical_value(value, fact.assertion_kind())?);
            }
        }
        let estate = self.estate_for(handle).map_err(|e|e.to_string())?;
        // This device's time stamps the HLC of a refresh's audit event; a
        // peer's `created_at` never moves this device's clock.
        let now = now_millis;
        let refreshed = {
            let mut accept = |rows: &dyn RowStore, _guard: &locus_kit::fact_derivation_binding::FactDerivationSourceGuard| {
                use locus_kit::{error::LocusKitError, fact_derivation_binding::FactDerivationPublicationDecision as Decision};
                let row = rows.query("drawers",Some(&text_id_eq(Column::new("drawers","id"),source_id)),&[],Some(1),None)
                    .map_err(|e|LocusKitError::InvalidContent(e.to_string()))?.into_iter().next();
                let Some(current) = row.as_ref().and_then(|row|snapshot(&result,source_id,row)) else {
                    disposition = DerivationDisposition::Stale;
                    decision = ReceiverAcceptanceDecision::new(Stage::SourceRecheck, disposition);
                    return Ok(Decision::RetainExisting);
                };
                if !received_fact_rows(&result,prepared.artifacts(),rows).map_err(|e| {
                    if let ReceiveError::Invalid(reason) = &e { invalid = Some(reason.clone()); }
                    LocusKitError::InvalidContent(e.into())
                })? {
                    disposition = DerivationDisposition::Waiting;
                    decision = ReceiverAcceptanceDecision::new(Stage::FactRows, disposition).with_reason("in transaction");
                    return Ok(Decision::RetainExisting);
                }
                disposition = DerivationStore::commit(&prepared,&current,rows).map_err(|e| {
                    if let DerivationStoreError::Invalid(reason) = &e { invalid = Some(reason.clone()); }
                    LocusKitError::InvalidContent(e.to_string())
                })?;
                decision = ReceiverAcceptanceDecision::new(Stage::Commit, disposition);
                Ok(if disposition == DerivationDisposition::Accepted { Decision::Publish } else { Decision::RetainExisting })
            };
            let refreshed = estate.refresh_transferred_facts(source_id,&facts,now,&context,&mut accept);
            if let Some(reason) = invalid.take() { return Err(ReceiveError::Invalid(reason)); }
            // The audit gate's refusal is a refused row, rolled back: the pass counts it and moves on.
            match refreshed {
                Ok(refreshed) => refreshed,
                Err(locus_kit::error::LocusKitError::InvalidContent(text))
                    if text.starts_with(&format!("{}: ", locus_kit::drawer_store::FACT_REFRESH_GATE_REFUSAL)) =>
                    return Ok(self.decided(handle, ReceiverAcceptanceDecision::new(Stage::RefreshGate, DerivationDisposition::Refused))),
                Err(e) => return Err(ReceiveError::Failure(e.to_string())),
            }
        };
        // LocusKit answers none when it finds no source row in its own transaction.
        Ok(self.decided(handle, if refreshed.is_none() {
            ReceiverAcceptanceDecision::new(Stage::SourceRecheck, DerivationDisposition::Stale).with_reason("no source row in the refresh")
        } else { decision }))
    }
}
