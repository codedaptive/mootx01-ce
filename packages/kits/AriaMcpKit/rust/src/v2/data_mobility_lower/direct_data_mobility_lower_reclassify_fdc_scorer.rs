//! `impl DirectDataMobilityLower`: the learned-scorer reclassify run.

use locus_kit::drawer_operational::ContentKind;

use crate::estate_registry::OpenEstate;
use crate::v2::data_mobility::{
    V2DataMobilityAdmission, V2FdcReclassifyChange, V2ReclassifyFdcLowerError, V2ReclassifyFdcReport,
    V2ReclassifyFdcRequest, V2ScoredRefusal,
};

use super::admit_served_drawers::admit_served_drawers;
use super::DirectDataMobilityLower;

impl<'a> DirectDataMobilityLower<'a> {
    pub(super) fn reclassify_fdc_scorer(
        &self, open: &OpenEstate, admission: &V2DataMobilityAdmission,
        request: &V2ReclassifyFdcRequest,
    ) -> Result<V2ReclassifyFdcReport, V2ReclassifyFdcLowerError> {
        use genius_locus_kit::lattice_scoring::{LatticeApplyDisposition, LatticeApplyRequest};
        use std::collections::BTreeSet;
        if request.limit.is_some_and(|limit| limit > 500) {
            return Err(V2ReclassifyFdcLowerError::Refused(V2ScoredRefusal::InvalidLimit));
        }
        let candidates = open.coord.lock().unwrap().all_drawers(&open.handle)
            .map_err(|error| format!("all_drawers: {error:?}"))?.into_iter().filter(|drawer| {
                drawer.tombstoned_at.is_none() && drawer.is_currently_believed()
                    && drawer.content_kind() != ContentKind::Dataset
                    && drawer.adjective_sensitivity().raw_value()
                        <= self.maximum_sensitivity.raw_value()
            });
        let visible = admit_served_drawers(open, self.grant, admission.now_millis, candidates,
            request.limit.unwrap_or(500).min(500)).map_err(|()| "coordinator lock poisoned".to_owned())?;
        let ids: BTreeSet<_> = visible.iter().map(|drawer| drawer.id.clone()).collect();
        if request.apply && (request.selections.is_empty() || request.selections.len() > 25
            || request.selections.iter().any(|selection| !ids.contains(&selection.source_id))) {
            return Err(V2ReclassifyFdcLowerError::Refused(V2ScoredRefusal::InvalidSelection));
        }
        let source_ids: Vec<_> = visible.iter().map(|drawer| drawer.id.clone()).collect();
        let coord = open.coord.lock().unwrap();
        let suggestions = coord.review_active_lattice_scores(&open.handle, &source_ids)
            .map_err(|error| format!("review_active_lattice_scores: {error:?}"))?;
        let selected: BTreeSet<_> = request.selections.iter().map(|selection|
            (selection.source_id.clone(), selection.result_id.clone(),
             selection.source_revision_digest.clone())).collect();
        let reviewed: Vec<_> = suggestions.into_iter().filter(|suggestion| !request.apply
            || selected.contains(&(suggestion.source_id.clone(), suggestion.result_id.clone(),
                suggestion.source_revision_digest.clone()))).collect();
        let applied = if request.apply {
            let applications: Vec<_> = request.selections.iter().map(|selection| LatticeApplyRequest {
                result_id: selection.result_id.clone(), source_id: selection.source_id.clone(),
                expected_source_revision_digest: selection.source_revision_digest.clone(),
            }).collect();
            coord.apply_active_lattice_scores(&open.handle, &applications,
                self.registry.server_identity.as_str(), admission.now_millis)
                .map_err(|error| format!("apply_active_lattice_scores: {error:?}"))?.iter().filter(|result|
                    result.disposition == LatticeApplyDisposition::Applied).count()
        } else { 0 };
        let count = reviewed.len();
        let changes = reviewed.into_iter().take(25).map(|suggestion| V2FdcReclassifyChange {
            id: suggestion.source_id, old_code: suggestion.current_code,
            new_code: suggestion.suggested_code, old_qid: None, new_qid: None,
            result_id: Some(suggestion.result_id),
            source_revision_digest: Some(suggestion.source_revision_digest),
            raw_score: Some(suggestion.raw_score), package_id: Some(suggestion.package_id),
            policy_profile_id: Some(suggestion.policy_profile_id),
        }).collect::<Vec<_>>();
        Ok(V2ReclassifyFdcReport {
            applied: request.apply, mode: "scorer".into(), estate_id: open.estate_id,
            estate_name: open.estate_name.clone(),
            fdc_data_version: "learned-fdc-v1".into(),
            fdc_recalculation_version: "learned-fdc-v1".into(),
            limit: request.limit.map(|value| value as u64),
            scanned: source_ids.len() as u64, unchanged: 0, empty_content: 0,
            candidates: count as u64, updated: applied as u64,
            would_update: if request.apply { 0 } else { count as u64 },
            unclassified_after: 0,
            skipped_non_candidate_changes: request.selections.len().saturating_sub(applied) as u64,
            floor_stamp: "skipped: learned scorer does not set deterministic floor".into(),
            estate_recalced_data_version_before: None,
            estate_recalced_data_version_after: None,
            changes_omitted: count.saturating_sub(changes.len()) as u64, changes,
        })
    }
}
