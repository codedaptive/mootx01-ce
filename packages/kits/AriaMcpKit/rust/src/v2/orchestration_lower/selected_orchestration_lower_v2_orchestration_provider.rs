//! `V2OrchestrationProvider` for `SelectedOrchestrationLower`: the four typed
//! orchestration operations against the selected estate's lower kits, with the
//! default limit only they use.
//!
//! Over 150 lines on purpose: this is one trait impl block. Rust cannot spread
//! one impl across files, and splitting its methods would change the code.

use std::collections::{HashMap, HashSet};

use cognition_kit::{
    confirm_migration_discard, confirm_migration_promotion_by_id, migration_live::LiveRecipeSubstrate,
    run_grounded_synthesis_with_provenance_gate_and_scoring, run_migration_benchmark, OriginEntry, PlanInput,
};
use genius_locus_kit::{branches::BranchStatus, coordinator::FederatedReadRefusalReason, GeniusLocusKitError};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use neuron_kit::RecallFrameTuning;
use uuid::Uuid;

use crate::v2::orchestration::{
    V2ConfirmMigrationRequest, V2FederatedSearchData, V2FederatedSearchRequest, V2MigrationConfirmationData,
    V2MigrationData, V2OrchestrationFailure, V2OrchestrationProvider, V2RunMigrationRequest, V2SynthesisData,
    V2SynthesizeRequest,
};

use super::SelectedOrchestrationLower;

const DEFAULT_LIMIT: usize = 20;

impl V2OrchestrationProvider for SelectedOrchestrationLower<'_> {
    fn synthesize(
        &self,
        request: V2SynthesizeRequest,
        selected_estate_id: Uuid,
        now_millis: i64,
    ) -> Result<V2SynthesisData, V2OrchestrationFailure> {
        let handle = self.selected(selected_estate_id)?;
        let mut filter_chain = Self::filter(request.filter.as_deref())?;
        // Wing scope composes with the filter exactly as the recall
        // operations compose theirs (recall_lens::scoped_filter): the chain
        // is AND-evaluated, so the wing narrows the candidate pool.
        if let Some(wing) = request.wing.as_deref() {
            filter_chain.push(Filter::InWing(wing.to_owned()));
        }
        let limit = request.limit.unwrap_or(DEFAULT_LIMIT);
        let mut frame = RecallFrame::new(filter_chain);
        frame.hydration_level = HydrationLevel::Structured;
        frame.ordering = Ordering::ByEventTimeDesc;
        frame.limit = Some(limit);
        let cues = request.query.as_deref().map(Self::grounding_terms).unwrap_or_default();
        // A caller who SENT a cue must never receive an unscoped estate
        // digest: answering from the whole estate returns something that reads
        // like an answer to the question asked, which is worse than a refusal.
        if request.query.is_some() && cues.is_empty() {
            return Err(V2OrchestrationFailure::InvalidCue);
        }
        let coordinator = self.registry.default.coord.lock().map_err(|_| V2OrchestrationFailure::EstateUnavailable)?;
        let node_names = Self::node_names(&coordinator, &handle)?;
        let output = run_grounded_synthesis_with_provenance_gate_and_scoring(
            &coordinator,
            &handle,
            frame,
            RecallFrameTuning::default(),
            now_millis,
            &node_names,
            &cues,
            request.query.as_ref().map(|_| limit),
            request.query.as_deref(),
            genius_locus_kit::recall::GLKRecallScoring::MatrixAware,
        )
        .map_err(|_| V2OrchestrationFailure::LowerUnavailable)?;
        let ids: Vec<_> = output.ranked_ids.iter().map(String::as_str).collect();
        let rows = coordinator
            .get_drawers(&handle, &ids)
            .map_err(|_| V2OrchestrationFailure::LowerUnavailable)?;
        let mut rows_by_id = HashMap::with_capacity(rows.len());
        for row in &rows {
            if rows_by_id.insert(row.id.as_str(), row).is_some() {
                return Err(V2OrchestrationFailure::LowerUnavailable);
            }
        }
        let results = output
            .ranked_ids
            .iter()
            .map(|id| {
                rows_by_id
                    .get(id.as_str())
                    .ok_or(V2OrchestrationFailure::LowerUnavailable)
                    .and_then(|row| Self::compact_memory(row))
            })
            .collect::<Result<Vec<_>, V2OrchestrationFailure>>()?;
        Ok(V2SynthesisData {
            summary: output.context.summary,
            cues: (!cues.is_empty()).then_some(cues),
            results,
        })
    }

    fn run_migration(
        &self,
        request: V2RunMigrationRequest,
        selected_estate_id: Uuid,
        now_millis: i64,
    ) -> Result<V2MigrationData, V2OrchestrationFailure> {
        let handle = self.selected(selected_estate_id)?;
        let mut contents = HashSet::new();
        if request
            .entries
            .iter()
            .filter(|entry| !entry.content.trim().is_empty())
            .any(|entry| !contents.insert(entry.content.clone()))
        {
            return Err(V2OrchestrationFailure::LowerUnavailable);
        }
        let plans = request
            .plans
            .iter()
            .map(|plan| {
                Ok(PlanInput {
                    name: plan.name.clone(),
                    room: plan.room.clone(),
                    lattice_code: plan.lattice_code.clone(),
                    embedding_model_id: plan.embedding_model_id.clone(),
                    sensitivity: Self::sensitivity(plan.sensitivity.as_deref())?,
                })
            })
            .collect::<Result<Vec<_>, V2OrchestrationFailure>>()?;
        let origin = request
            .entries
            .iter()
            .map(|entry| OriginEntry { id: entry.id.clone(), content: entry.content.clone() })
            .collect::<Vec<_>>();
        let mut coordinator = self.registry.default.coord.lock().map_err(|_| V2OrchestrationFailure::EstateUnavailable)?;
        // The run evaluates the plans and marks each disqualified branch. It never
        // promotes a branch and never discards one. A discard-only confirmation
        // releases the marked candidates.
        let mut substrate = LiveRecipeSubstrate::new(&mut coordinator, handle, now_millis);
        let report = run_migration_benchmark(&mut substrate, &plans, &origin, now_millis)
            .map_err(|_| V2OrchestrationFailure::LowerUnavailable)?;
        drop(substrate);
        let reports = Self::migration_reports(&coordinator, &report, &origin, now_millis)?;
        Self::migration_data(report, reports)
    }

    fn confirm_migration(
        &self,
        request: V2ConfirmMigrationRequest,
        selected_estate_id: Uuid,
        now_millis: i64,
    ) -> Result<V2MigrationConfirmationData, V2OrchestrationFailure> {
        let handle = self.selected(selected_estate_id)?;
        let mut coordinator = self.registry.default.coord.lock().map_err(|_| V2OrchestrationFailure::EstateUnavailable)?;
        // No winner named: release the disqualified candidates the caller lists.
        // Nothing is promoted, so there is no winner to pre-check.
        let Some(winner_branch_id) = request.winner_branch_id else {
            let outcomes = confirm_migration_discard(&mut coordinator, &request.discard_branch_ids, now_millis)
                .map_err(Self::confirmation_failure)?;
            return Ok(Self::confirmed_data(None, Self::discard_outcomes(outcomes)));
        };
        match coordinator.branch_handle_for(winner_branch_id).map(|branch| branch.status()) {
            Some(BranchStatus::Active) => {}
            Some(BranchStatus::Discarded) => return Err(V2OrchestrationFailure::DisqualifiedBranch),
            Some(BranchStatus::Won | BranchStatus::Merged) => return Err(V2OrchestrationFailure::TerminalBranch),
            None => return Err(V2OrchestrationFailure::UnknownBranch),
        }
        // A disqualified winner is still Active here. CognitionKit's promotion
        // refuses it with a silent-concept-loss error, which is classified as
        // DisqualifiedBranch rather than TerminalBranch. The wire answer for
        // either class is the fixed opaque orchestration_unavailable refusal.
        let outcomes = confirm_migration_promotion_by_id(
            &mut coordinator,
            winner_branch_id,
            &request.discard_branch_ids,
            &handle,
            now_millis,
        )
        .map_err(Self::confirmation_failure)?;
        if !matches!(
            coordinator.branch_handle_for(winner_branch_id).map(|branch| branch.status()),
            Some(BranchStatus::Won)
        ) {
            return Err(V2OrchestrationFailure::LowerUnavailable);
        }
        // Promotion is already complete. CognitionKit lists one outcome per
        // distinct id, sorted by id text, which for canonical UUIDs is the same as
        // byte order. A later cleanup failure is reported in its own receipt entry
        // and never erases the verified winner identity.
        Ok(Self::confirmed_data(Some(winner_branch_id), Self::discard_outcomes(outcomes)))
    }

    fn federated_search(
        &self,
        request: V2FederatedSearchRequest,
        selected_estate_id: Uuid,
        now_millis: i64,
    ) -> Result<V2FederatedSearchData, V2OrchestrationFailure> {
        if request.requester_estate_id.is_some_and(|estate_id| estate_id != selected_estate_id) {
            return Err(V2OrchestrationFailure::EstateUnavailable);
        }
        let requester_handle = self.selected(selected_estate_id)?;
        let mut frame = RecallFrame::new(Self::filter(request.filter.as_deref())?);
        frame.hydration_level = match request.hydration_level.as_deref() {
            None | Some("full") => HydrationLevel::Full,
            Some("structured") => HydrationLevel::Structured,
            Some("bitmapOnly") => HydrationLevel::BitmapOnly,
            Some(_) => return Err(V2OrchestrationFailure::LowerUnavailable),
        };
        frame.ordering = match request.ordering.as_deref() {
            None | Some("byEventTimeDesc") => Ordering::ByEventTimeDesc,
            Some("byEventTimeAsc") => Ordering::ByEventTimeAsc,
            Some(_) => return Err(V2OrchestrationFailure::LowerUnavailable),
        };
        frame.limit = Some(request.limit.unwrap_or(DEFAULT_LIMIT));
        let candidates = self.registered_peer_handles(requester_handle);
        if candidates.len() > 1 {
            return Err(V2OrchestrationFailure::FederatedAggregationRequired);
        }

        let mut coordinator = self.registry.default.coord.lock().map_err(|_| V2OrchestrationFailure::EstateUnavailable)?;
        let Some(source_handle) = candidates.into_iter().next() else {
            return Err(V2OrchestrationFailure::FederatedAccessUnavailable);
        };
        let result = match coordinator.federated_recall(
            frame,
            &source_handle,
            &requester_handle,
            now_millis as f64,
            now_millis,
        ) {
            Ok(result) => result,
            Err(GeniusLocusKitError::CrossEstateReadRefused {
                reason:
                    FederatedReadRefusalReason::NoActiveGrant
                    | FederatedReadRefusalReason::GrantExpired
                    | FederatedReadRefusalReason::GrantRevoked,
                ..
            }) => return Err(V2OrchestrationFailure::FederatedAccessUnavailable),
            Err(_) => return Err(V2OrchestrationFailure::LowerUnavailable),
        };
        crate::v2::report_withheld::record(result.withheld_by_sensitivity);
        let results = result
            .drawers
            .iter()
            .map(Self::compact_memory)
            .collect::<Result<Vec<_>, V2OrchestrationFailure>>()?;
        Ok(V2FederatedSearchData {
            source_estate_id: Uuid::from_bytes(result.source_handle.estate_uuid),
            requester_estate_id: Uuid::from_bytes(result.requester_handle.estate_uuid),
            grant_id: result.grant.id,
            results,
        })
    }
}
